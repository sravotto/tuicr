#!/usr/bin/env python3
# A failing reply mutation deletes the pending review and leaves the reply a local draft. Thread replies (task 5).
import json

from e2e import Scenario, pr_comment, scenario


@scenario
def main(s: Scenario) -> None:
    slug = "gh:octo/demo/pr/1"
    pr_comment(s.pr_open("thread_replies"), "inline note").quit()
    s.cli("review", "add", "--session", slug, "--reply-to", "PRRT_3", "--username", "agent", "Added.")
    tui = s.pr_open("thread_replies", keep=True, env={"E2E_REPLY_FAIL": "1"})
    # Submit refuses replies until the review threads load.
    tui.wait_for("↳ @agent reply draft")
    tui.cmd("submit comment").wait_for("Replies: 1").keys("y")
    tui.wait_for("rolled back", 15)
    deletes = [c["argv"] for c in tui.forge_calls(lambda c: c["method"] == "DELETE")]
    assert deletes and all("repos/octo/demo/pulls/1/reviews/1001" in argv for argv in deletes), deletes
    assert tui.forge_count(r"reviews/1001/events") == 0, "the review was published"
    replies = [c for c in json.loads(s.cli("review", "comments", "--session", slug)) if c["kind"] == "thread_reply"]
    assert [r["lifecycle_state"] for r in replies] == ["local_draft"], replies
    tui.quit()
