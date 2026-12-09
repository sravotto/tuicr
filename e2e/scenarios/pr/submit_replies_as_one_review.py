#!/usr/bin/env python3
# :submit comment with a thread reply posts one GitHub review: pending create, reply mutation, one events POST (the
# only notifying call), then the resolve mutation. Thread replies feature (task 5).
import json

from e2e import Scenario, pr_comment, scenario


@scenario
def main(s: Scenario) -> None:
    # A saved comment keeps the PR session on disk so the CLI reply lands in it.
    pr_comment(s.pr_open("thread_replies"), "inline note").quit()
    s.cli(
        "review",
        "add",
        "--session",
        "gh:octo/demo/pr/1",
        "--reply-to",
        "PRRT_3",
        "--resolve",
        "--username",
        "agent",
        "Added.",
    )
    tui = s.pr_open("thread_replies", keep=True)
    # Submit refuses replies until the review threads load.
    tui.wait_for("↳ @agent reply draft")
    tui.cmd("submit comment").wait_for("Submit review to GitHub").expect("Inline: 1").expect("Replies: 1")
    tui.expect("src/greet.rs:1 .*@carol .*add a test for the error path.*resolve on post")
    tui.keys("y").wait_for("Submitted GitHub review #1001", 15)
    tui.wait_forge_log("resolveReviewThread")
    writes = [
        c
        for c in tui.forge_calls(lambda c: c["tool"] == "gh")
        if c["method"] in ("POST", "DELETE") or any("mutation" in a for a in c["argv"])
    ]
    steps = []
    for c in writes:
        text = " ".join(c["argv"])
        if "addPullRequestReviewThreadReply" in text:
            assert "threadId=PRRT_3" in c["argv"], c["argv"]
            assert "reviewId=PRR_1001" in c["argv"], c["argv"]
            steps.append("reply")
        elif "resolveReviewThread" in text:
            assert "threadId=PRRT_3" in c["argv"], c["argv"]
            steps.append("resolve")
        elif "repos/octo/demo/pulls/1/reviews/1001/events" in c["argv"]:
            assert json.loads(c["stdin"])["event"] == "COMMENT", c["stdin"]
            steps.append("events")
        elif "repos/octo/demo/pulls/1/reviews" in c["argv"] and c["method"] == "POST":
            assert "event" not in json.loads(c["stdin"]), c["stdin"]
            steps.append("create")
        else:
            steps.append(text)
    assert steps == ["create", "reply", "events", "resolve"], steps
    tui.quit()
