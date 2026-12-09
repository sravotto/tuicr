#!/usr/bin/env python3
# `c` on a GitHub thread composes a reply draft inside its box; `t` toggles resolve on post, `i` edits and `dd` deletes
# the draft. Thread replies feature (task 7).
import json

from e2e import Scenario, scenario


@scenario
def main(s: Scenario) -> None:
    slug = "gh:octo/demo/pr/1"
    tui = s.pr_open("thread_replies")
    tui.wait_for("remote open thread: please reword", 20)
    tui.cursor_on("remote open thread: please reword")
    tui.keys("c").wait_for("^ COMMENT ").expect("↳ reply")
    tui.type("On it.").keys("Enter")
    tui.wait_for("↳ @user reply draft").wait_for("^ NORMAL ")

    tui.cursor_on(r"│  On it\.")
    tui.keys("t").wait_for("Resolve on post: on").expect("↳ @user reply draft · resolve on post")

    tui.keys("i").wait_for("^ COMMENT ")
    tui.type(" Done.").keys("Enter")
    tui.wait_for(r"On it\. Done\.").wait_for("^ NORMAL ")
    replies = json.loads(s.cli("review", "comments", "--session", slug))
    assert [(r["kind"], r["thread_id"], r["content"], r["resolve_on_post"]) for r in replies] == [
        ("thread_reply", "PRRT_1", "On it. Done.", True)
    ], replies

    tui.cursor_on(r"│  On it\. Done\.")
    tui.keys("d", "d").wait_for("Reply deleted").wait_gone(r"On it\.")
    tui.save()
    assert json.loads(s.cli("review", "comments", "--session", slug)) == [], "deleted reply still listed"
    tui.quit()
