use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::Terminal;
use ratatui::backend::TestBackend;

use crate::app::tests::render_perf_tests::{app_with, file};
use crate::app::*;
use crate::forge::remote_comments::{RemoteCommentSide, RemoteReviewComment, RemoteReviewThread};
use crate::forge::traits::{ForgeRepository, PrSessionKey};
use crate::handler::handle_key;
use crate::model::ThreadReply;
use crate::model::comment::CommentLifecycleState;

struct TestReviewsDir {
    _dir: tempfile::TempDir,
}

impl TestReviewsDir {
    fn new() -> Self {
        let dir = tempfile::tempdir().expect("failed to create test reviews dir");
        crate::persistence::storage::set_test_reviews_dir(Some(dir.path().to_path_buf()));
        Self { _dir: dir }
    }
}

impl Drop for TestReviewsDir {
    fn drop(&mut self) {
        crate::persistence::storage::set_test_reviews_dir(None);
    }
}

fn pr_source(repository: ForgeRepository) -> PullRequestDiffSource {
    PullRequestDiffSource {
        key: PrSessionKey::new(repository, 1, "head"),
        base_sha: "base".into(),
        title: String::new(),
        url: String::new(),
        head_ref_name: String::new(),
        base_ref_name: String::new(),
        state: "OPEN".into(),
        closed: false,
        merged: false,
    }
}

/// A GitHub PR app with thread `T1` on `a.rs:2`, focused on the diff.
fn github_app() -> (TestReviewsDir, App) {
    let reviews = TestReviewsDir::new();
    let mut app = app_with(vec![file("a.rs", 5)]);
    let source = pr_source(ForgeRepository::github("github.com", "o", "r"));
    app.session.pr_session_key = Some(source.key.clone());
    app.diff_source = DiffSource::PullRequest(Box::new(source));
    app.forge_review_threads = vec![RemoteReviewThread {
        id: "T1".to_string(),
        path: "a.rs".to_string(),
        line: Some(2),
        side: RemoteCommentSide::Right,
        is_resolved: false,
        is_outdated: false,
        comments: vec![RemoteReviewComment {
            id: "C1".to_string(),
            author: Some("bob".to_string()),
            body: "root".to_string(),
            ..Default::default()
        }],
    }];
    app.focused_panel = FocusedPanel::Diff;
    app.rebuild_annotations();
    (reviews, app)
}

fn push_reply(app: &mut App, thread_id: &str, content: &str) {
    app.session
        .thread_replies
        .push(ThreadReply::new(thread_id, content, "agent", false));
    app.rebuild_annotations();
}

/// Put the diff cursor on the first annotation matching `pred`.
fn cursor_on(app: &mut App, pred: impl Fn(&AnnotatedLine) -> bool) {
    app.diff_state.cursor_line = app
        .line_annotations
        .iter()
        .position(pred)
        .expect("annotation present");
}

fn on_thread(annotation: &AnnotatedLine) -> bool {
    matches!(annotation, AnnotatedLine::RemoteThreadLine { .. })
}

fn on_reply(annotation: &AnnotatedLine) -> bool {
    matches!(annotation, AnnotatedLine::ThreadReplyLine { .. })
}

fn on_unplaced(annotation: &AnnotatedLine) -> bool {
    matches!(annotation, AnnotatedLine::UnplacedReplyLine { .. })
}

fn key(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

fn press(app: &mut App, keys: &str) {
    for c in keys.chars() {
        handle_key(app, key(KeyCode::Char(c)));
    }
}

fn message(app: &App) -> String {
    app.message
        .as_ref()
        .map(|m| m.content.clone())
        .unwrap_or_default()
}

#[test]
fn should_start_reply_on_thread_row() {
    let (_reviews, mut app) = github_app();
    cursor_on(&mut app, on_thread);

    press(&mut app, "c");

    assert_eq!(app.input_mode, InputMode::Comment);
    assert_eq!(app.comment_reply_thread.as_deref(), Some("T1"));
    assert_eq!(app.editing_comment_id, None);
    assert!(!app.comment_is_file_level && !app.comment_is_review_level);
}

#[test]
fn should_refuse_reply_on_unsupported_forge() {
    let (_reviews, mut app) = github_app();
    app.diff_source = DiffSource::PullRequest(Box::new(pr_source(ForgeRepository::gitlab(
        "gitlab.com",
        "o",
        "r",
    ))));
    cursor_on(&mut app, on_thread);

    press(&mut app, "c");

    assert_eq!(app.input_mode, InputMode::Normal);
    assert_eq!(app.comment_reply_thread, None);
    assert!(message(&app).contains("Move cursor to a diff line"));
}

#[test]
fn should_save_new_reply_with_configured_author() {
    let (_reviews, mut app) = github_app();
    app.username = "me".to_string();
    app.enter_reply_mode("T1".to_string());
    app.comment_buffer = "On it.".to_string();

    app.save_comment();

    assert_eq!(app.input_mode, InputMode::Normal);
    assert_eq!(app.comment_reply_thread, None);
    let replies = &app.session.thread_replies;
    assert_eq!(replies.len(), 1);
    assert_eq!(replies[0].thread_id, "T1");
    assert_eq!(replies[0].comment.content, "On it.");
    assert_eq!(replies[0].comment.author, "me");
    assert!(!replies[0].resolve_on_post);
    assert!(app.line_annotations.iter().any(on_reply));
}

#[test]
fn should_edit_existing_reply() {
    let (_reviews, mut app) = github_app();
    push_reply(&mut app, "T1", "On it.");
    cursor_on(&mut app, on_reply);

    press(&mut app, "i");
    assert_eq!(app.input_mode, InputMode::Comment);
    assert_eq!(app.comment_buffer, "On it.");
    assert_eq!(app.comment_reply_thread.as_deref(), Some("T1"));
    assert_eq!(
        app.editing_comment_id.as_deref(),
        Some(app.session.thread_replies[0].comment.id.as_str())
    );
    app.comment_buffer = "On it. Done.".to_string();
    app.save_comment();

    assert_eq!(app.session.thread_replies.len(), 1);
    assert_eq!(
        app.session.thread_replies[0].comment.content,
        "On it. Done."
    );
    assert_eq!(app.session.thread_replies[0].comment.author, "agent");
    assert_eq!(message(&app), "Reply updated");
}

#[test]
fn should_delete_unlocked_reply() {
    let (_reviews, mut app) = github_app();
    push_reply(&mut app, "T1", "On it.");
    cursor_on(&mut app, on_reply);

    press(&mut app, "dd");

    assert!(app.session.thread_replies.is_empty());
    assert_eq!(message(&app), "Reply deleted");
    assert!(!app.line_annotations.iter().any(on_reply));
}

#[test]
fn should_keep_locked_reply_read_only() {
    let (_reviews, mut app) = github_app();
    push_reply(&mut app, "T1", "On it.");
    cursor_on(&mut app, on_reply);
    // locked after the annotation was built, as a submit landing would
    app.session.thread_replies[0].comment.lifecycle_state = CommentLifecycleState::Submitted;

    press(&mut app, "i");
    assert_eq!(app.input_mode, InputMode::Normal);
    assert!(message(&app).contains("read only"));
    press(&mut app, "dd");
    assert_eq!(app.session.thread_replies.len(), 1);
    assert!(message(&app).contains("read only"));
    assert_eq!(app.toggle_reply_resolve_at_cursor(), None);
    assert!(!app.session.thread_replies[0].resolve_on_post);
}

#[test]
fn should_toggle_resolve_on_post() {
    let (_reviews, mut app) = github_app();
    push_reply(&mut app, "T1", "On it.");
    cursor_on(&mut app, on_reply);

    press(&mut app, "t");
    assert!(app.session.thread_replies[0].resolve_on_post);
    assert_eq!(message(&app), "Resolve on post: on");
    assert_eq!(app.toggle_reply_resolve_at_cursor(), Some(false));
    assert!(!app.session.thread_replies[0].resolve_on_post);

    cursor_on(&mut app, on_thread);
    press(&mut app, "t");
    assert_eq!(message(&app), "No reply draft at cursor");
}

#[test]
fn should_cancel_reply_without_saving() {
    let (_reviews, mut app) = github_app();
    cursor_on(&mut app, on_thread);
    press(&mut app, "c");
    press(&mut app, "draft");

    handle_key(&mut app, key(KeyCode::Esc));

    assert_eq!(app.input_mode, InputMode::Normal);
    assert_eq!(app.comment_reply_thread, None);
    assert!(app.session.thread_replies.is_empty());
}

#[test]
fn should_delete_unplaced_reply() {
    let (_reviews, mut app) = github_app();
    push_reply(&mut app, "GONE", "Orphan.");
    cursor_on(&mut app, on_unplaced);

    press(&mut app, "dd");

    assert!(app.session.thread_replies.is_empty());
    assert!(!app.line_annotations.iter().any(on_unplaced));
}

#[test]
fn should_toggle_resolve_on_unplaced_reply() {
    let (_reviews, mut app) = github_app();
    push_reply(&mut app, "GONE", "Orphan.");
    cursor_on(&mut app, on_unplaced);

    assert_eq!(app.toggle_reply_resolve_at_cursor(), Some(true));
    assert!(app.session.thread_replies[0].resolve_on_post);
    press(&mut app, "i");
    assert_eq!(app.input_mode, InputMode::Comment);
    assert_eq!(app.comment_reply_thread.as_deref(), Some("GONE"));
}

#[test]
fn should_reach_unplaced_reply_from_comment_navigator() {
    let (_reviews, mut app) = github_app();
    push_reply(&mut app, "GONE", "Orphan.");

    let items = app.build_comment_navigator_items();

    let item = items
        .iter()
        .find(|item| item.key == CommentNavigatorKey::UnplacedReply { reply_idx: 0 })
        .expect("navigator lists the unplaced reply");
    assert!(on_unplaced(&app.line_annotations[item.target_annotation]));
}

/// Rendered rows of the diff pane, trimmed of the cursor gutter.
fn render_rows(app: &mut App, mode: DiffViewMode) -> Vec<String> {
    app.diff_view_mode = mode;
    app.show_file_list = false;
    let mut terminal = Terminal::new(TestBackend::new(100, 40)).unwrap();
    terminal
        .draw(|frame| crate::ui::render(frame, app))
        .unwrap();
    let buffer = terminal.backend().buffer();
    (0..buffer.area.height)
        .map(|y| {
            (0..buffer.area.width)
                .map(|x| buffer[(x, y)].symbol())
                .collect::<String>()
        })
        .collect()
}

#[test]
fn should_draw_reply_editor_inside_thread_box() {
    for mode in [DiffViewMode::Unified, DiffViewMode::SideBySide] {
        let (_reviews, mut app) = github_app();
        cursor_on(&mut app, on_thread);
        press(&mut app, "c");
        press(&mut app, "typed");

        let rows = render_rows(&mut app, mode);

        let root = rows
            .iter()
            .position(|row| row.contains("│  root"))
            .unwrap_or_else(|| panic!("{mode:?}: thread drawn\n{}", rows.join("\n")));
        assert!(
            rows[root + 1].contains("├── ↳ reply"),
            "{mode:?}: {rows:#?}"
        );
        assert!(!rows[root + 1].contains("Tab/S-Tab:type"), "{mode:?}");
        assert!(rows[root + 2].contains("typed"), "{mode:?}");
        assert!(rows[root + 3].contains("╰"), "{mode:?}");
        // the thread's own footer row is replaced by the editor
        let (_, len, replaced) = app
            .comment_input_annotation_offset
            .unwrap_or_else(|| panic!("{mode:?}: editor geometry"));
        assert_eq!((len, replaced), (3, 1), "{mode:?}");
    }
}

#[test]
fn should_draw_reply_editor_in_place_of_edited_reply() {
    for mode in [DiffViewMode::Unified, DiffViewMode::SideBySide] {
        let (_reviews, mut app) = github_app();
        push_reply(&mut app, "T1", "first");
        push_reply(&mut app, "T1", "second");
        cursor_on(&mut app, on_reply);
        press(&mut app, "i");
        press(&mut app, "X");

        let rows = render_rows(&mut app, mode);

        let editor = rows
            .iter()
            .position(|row| row.contains("├── ↳ reply"))
            .unwrap_or_else(|| panic!("{mode:?}: editor drawn\n{}", rows.join("\n")));
        assert!(rows[editor + 1].contains("firstX"), "{mode:?}: {rows:#?}");
        assert!(
            rows[editor + 2].contains("↳ @agent reply draft"),
            "{mode:?}"
        );
        assert!(rows[editor + 3].contains("second"), "{mode:?}");
        assert!(
            !rows.iter().any(|row| row.contains("│  first ")),
            "{mode:?}"
        );
        // header + body of the edited reply replaced by header + body
        let (_, len, replaced) = app.comment_input_annotation_offset.unwrap();
        assert_eq!((len, replaced), (2, 2), "{mode:?}");
    }
}

#[test]
fn should_draw_reply_editor_in_place_of_unplaced_reply() {
    let (_reviews, mut app) = github_app();
    push_reply(&mut app, "GONE", "orphan");
    cursor_on(&mut app, on_unplaced);
    press(&mut app, "iX");

    let rows = render_rows(&mut app, DiffViewMode::Unified);

    let editor = rows
        .iter()
        .position(|row| row.contains("╭── ↳ reply"))
        .unwrap_or_else(|| panic!("editor drawn\n{}", rows.join("\n")));
    assert!(rows[editor + 1].contains("orphanX"), "{rows:#?}");
    assert!(!rows.iter().any(|row| row.contains("not found")));
    assert_eq!(
        app.comment_input_annotation_offset
            .map(|(_, len, replaced)| (len, replaced)),
        Some((3, 3))
    );
}

#[test]
fn should_label_unplaced_reply_neutrally_while_threads_load() {
    let (_reviews, mut app) = github_app();
    push_reply(&mut app, "GONE", "orphan");
    app.forge_review_threads_loading = true;
    app.rebuild_annotations();

    let rows = render_rows(&mut app, DiffViewMode::Unified);

    assert!(
        rows.iter()
            .any(|row| row.contains("reply draft · thread GONE")),
        "{rows:#?}"
    );
    assert!(
        !rows.iter().any(|row| row.contains("not found")),
        "{rows:#?}"
    );
}

#[test]
fn should_save_line_comment_after_reload_interrupts_reply() {
    let (_reviews, mut app) = github_app();
    cursor_on(&mut app, on_thread);
    press(&mut app, "c");
    assert_eq!(app.comment_reply_thread.as_deref(), Some("T1"));
    // A PR or local reload forces Normal mode without `exit_comment_mode`.
    app.input_mode = InputMode::Normal;
    cursor_on(&mut app, |annotation| {
        matches!(annotation, AnnotatedLine::DiffLine { .. })
    });

    press(&mut app, "c");
    app.comment_buffer = "note".to_string();
    app.save_comment();

    assert!(app.session.thread_replies.is_empty());
    let review = &app.session.files[std::path::Path::new("a.rs")];
    assert_eq!(review.line_comments.values().flatten().count(), 1);
}
