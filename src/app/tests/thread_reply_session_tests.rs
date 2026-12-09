use crate::app::*;
use crate::model::ThreadReply;
use crate::model::comment::CommentLifecycleState;

fn session() -> ReviewSession {
    ReviewSession::new(
        PathBuf::from("/repo"),
        "abc1234".to_string(),
        None,
        SessionDiffSource::PullRequest,
    )
}

#[test]
fn should_carry_unlocked_replies_to_new_head_when_all_files_changed() {
    // given a previous session with a draft and a submitted reply
    let mut previous = session();
    let draft = ThreadReply::new("PRRT_1", "Draft.", "Claude", false);
    let mut submitted = ThreadReply::new("PRRT_1", "Sent.", "Claude", false);
    submitted.comment.lifecycle_state = CommentLifecycleState::Submitted;
    previous.thread_replies.push(draft.clone());
    previous.thread_replies.push(submitted);

    // when carrying forward onto a new head where every file changed
    let carried = App::reviewed_state_carried_forward(&previous, session(), &[], &[]);

    // then only the unlocked draft survives
    assert_eq!(carried.thread_replies, vec![draft]);
}

#[test]
fn should_merge_external_reply_added_while_open() {
    // given a reply added locally and another added externally
    let base = session();
    let mut current = base.clone();
    let mut latest = base.clone();
    let reply_a = ThreadReply::new("PRRT_1", "A", "Claude", false);
    let reply_b = ThreadReply::new("PRRT_2", "B", "Claude", true);
    current.thread_replies.push(reply_a.clone());
    latest.thread_replies.push(reply_b.clone());

    // when
    let changed = App::merge_external_session_changes(&mut current, &base, &latest);

    // then both replies are kept and the external one is counted
    assert_eq!(changed, 1);
    assert_eq!(current.thread_replies, vec![reply_a, reply_b]);
}
