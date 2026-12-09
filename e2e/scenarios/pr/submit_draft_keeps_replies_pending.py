#!/usr/bin/env python3
# :submit draft with a reply leaves the review pending: no events POST, no resolve, reply locked as pushed_draft.
# Thread replies (task 5).
import json

from e2e import Scenario, pr_comment, scenario


@scenario
def main(s: Scenario) -> None:
    slug = "gh:octo/demo/pr/1"
    pr_comment(s.pr_open("thread_replies"), "inline note").quit()
    s.cli("review", "add", "--session", slug, "--reply-to", "PRRT_3", "--resolve", "--username", "agent", "Added.")
    tui = s.pr_open("thread_replies", keep=True)
    # Submit refuses replies until the review threads load.
    tui.wait_for("↳ @agent reply draft")
    tui.cmd("submit draft").wait_for("Push pending GitHub review").expect("Replies: 1").keys("y")
    tui.wait_for("Pushed pending GitHub review #1001", 15)
    tui.forge_expect("addPullRequestReviewThreadReply")
    assert tui.forge_count(r"reviews/1001/events") == 0, "the draft review was published"
    assert tui.forge_count("resolveReviewThread") == 0, "a draft resolved its thread"
    replies = [c for c in json.loads(s.cli("review", "comments", "--session", slug)) if c["kind"] == "thread_reply"]
    assert [r["lifecycle_state"] for r in replies] == ["pushed_draft"], replies
    tui.quit()
