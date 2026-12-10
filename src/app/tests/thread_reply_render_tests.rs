use crate::app::tests::render_perf_tests::{app_with, file};
use crate::app::*;
use crate::forge::remote_comments::{
    PrCommentsVisibility, RemoteCommentSide, RemoteReviewComment, RemoteReviewThread,
};
use crate::model::ThreadReply;
use crate::model::comment::CommentLifecycleState;

fn thread(id: &str, path: &str, line: Option<u32>, is_resolved: bool) -> RemoteReviewThread {
    RemoteReviewThread {
        id: id.to_string(),
        path: path.to_string(),
        line,
        side: RemoteCommentSide::Right,
        is_resolved,
        is_outdated: false,
        comments: vec![RemoteReviewComment {
            id: format!("{id}-root"),
            author: Some("bob".to_string()),
            body: "root".to_string(),
            ..Default::default()
        }],
    }
}

fn thread_rows(app: &App, thread_idx: usize) -> Vec<AnnotatedLine> {
    app.line_annotations
        .iter()
        .filter(|annotation| match annotation {
            AnnotatedLine::RemoteThreadLine { thread_idx: t, .. }
            | AnnotatedLine::ThreadReplyLine { thread_idx: t, .. } => *t == thread_idx,
            _ => false,
        })
        .cloned()
        .collect()
}

#[test]
fn should_force_hidden_thread_with_reply_visible() {
    // given a resolved thread, hidden by the default `unresolved` view
    let mut app = app_with(vec![file("a.rs", 5)]);
    app.forge_review_threads = vec![thread("T1", "a.rs", Some(2), true)];
    assert_eq!(
        app.thread_render_decision(&app.forge_review_threads[0]),
        None
    );

    // a locked reply is not a draft and does not force it
    let mut locked = ThreadReply::new("T1", "sent", "agent", false);
    locked.comment.lifecycle_state = CommentLifecycleState::Submitted;
    app.session.thread_replies.push(locked);
    assert_eq!(
        app.thread_render_decision(&app.forge_review_threads[0]),
        None
    );

    // when a draft exists, it shows muted under every visibility
    app.session
        .thread_replies
        .push(ThreadReply::new("T1", "draft", "agent", false));
    for visibility in [
        PrCommentsVisibility::Unresolved,
        PrCommentsVisibility::Hide,
        PrCommentsVisibility::All,
    ] {
        app.session.remote_comments_visibility = visibility;
        assert_eq!(
            app.thread_render_decision(&app.forge_review_threads[0]),
            Some(true),
            "{visibility:?}"
        );
        app.rebuild_annotations();
        assert!(!thread_rows(&app, 0).is_empty(), "{visibility:?}");
        assert_eq!(app.total_lines(), app.line_annotations.len());
    }

    // an active thread with a draft is not muted, even under `hide`
    app.forge_review_threads[0].is_resolved = false;
    app.session.remote_comments_visibility = PrCommentsVisibility::Hide;
    assert_eq!(
        app.thread_render_decision(&app.forge_review_threads[0]),
        Some(false)
    );
}

#[test]
fn should_annotate_reply_rows() {
    // given a draft on another thread first, so the reply index is absolute
    let mut app = app_with(vec![file("a.rs", 5)]);
    app.forge_review_threads = vec![thread("T1", "a.rs", Some(2), false)];
    app.session
        .thread_replies
        .push(ThreadReply::new("OTHER", "x", "agent", false));
    app.session
        .thread_replies
        .push(ThreadReply::new("T1", "first\nsecond", "agent", true));

    // when
    app.rebuild_annotations();

    // then root header + body, reply header + two body rows, footer owned by the reply
    let root = AnnotatedLine::RemoteThreadLine {
        thread_idx: 0,
        comment_idx: 0,
    };
    let reply = AnnotatedLine::ThreadReplyLine {
        thread_idx: 0,
        reply_idx: 1,
    };
    assert_eq!(
        thread_rows(&app, 0),
        vec![
            root.clone(),
            root,
            reply.clone(),
            reply.clone(),
            reply.clone(),
            reply
        ]
    );
    assert_eq!(app.total_lines(), app.line_annotations.len());
}

#[test]
fn should_list_unplaced_reply_for_missing_thread() {
    // given replies to a missing thread, a thread on a file outside the diff,
    // a line-less thread, a placed thread, and a locked reply to a missing one
    let mut app = app_with(vec![file("a.rs", 5)]);
    app.forge_review_threads = vec![
        thread("PLACED", "a.rs", Some(2), false),
        thread("OTHER_FILE", "b.rs", Some(2), false),
        thread("NO_LINE", "a.rs", None, false),
    ];
    for id in ["GONE", "OTHER_FILE", "NO_LINE", "PLACED"] {
        app.session.thread_replies.push(ThreadReply::new(
            id,
            format!("reply to {id}"),
            "agent",
            false,
        ));
    }
    let mut locked = ThreadReply::new("GONE", "sent", "agent", false);
    locked.comment.lifecycle_state = CommentLifecycleState::PushedDraft;
    app.session.thread_replies.push(locked);

    // when
    app.rebuild_annotations();

    // then
    assert_eq!(app.unplaced_thread_replies(), vec![0, 1, 2]);
    assert!(app.has_review_section_content());
    let unplaced: Vec<usize> = app
        .line_annotations
        .iter()
        .filter_map(|annotation| match annotation {
            AnnotatedLine::UnplacedReplyLine { reply_idx } => Some(*reply_idx),
            _ => None,
        })
        .collect();
    assert_eq!(unplaced, vec![0, 0, 0, 1, 1, 1, 2, 2, 2]);
    // the placed reply renders in its thread instead
    assert!(
        app.line_annotations
            .contains(&AnnotatedLine::ThreadReplyLine {
                thread_idx: 0,
                reply_idx: 3,
            })
    );
    assert_eq!(app.total_lines(), app.line_annotations.len());
}

#[test]
fn should_flag_navigator_row_of_thread_with_reply_draft() {
    // given two threads, a draft on T1 and only a posted reply on T2
    let mut app = app_with(vec![file("a.rs", 5)]);
    app.forge_review_threads = vec![
        thread("T1", "a.rs", Some(2), false),
        thread("T2", "a.rs", Some(4), false),
    ];
    app.session
        .thread_replies
        .push(ThreadReply::new("T1", "draft", "agent", false));
    let mut posted = ThreadReply::new("T2", "sent", "agent", false);
    posted.comment.lifecycle_state = CommentLifecycleState::Submitted;
    app.session.thread_replies.push(posted);

    // when
    app.rebuild_annotations();
    let flags: Vec<_> = app
        .build_comment_navigator_items()
        .into_iter()
        .filter_map(|item| match item.kind {
            CommentNavigatorKind::Remote { reply_drafted, .. } => Some((item.line, reply_drafted)),
            _ => None,
        })
        .collect();

    // then only the thread with an unposted draft is flagged
    assert_eq!(flags, vec![(Some(2), true), (Some(4), false)]);
}
