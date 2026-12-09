#!/usr/bin/env python3
# Reply drafts render inside their GitHub thread box, forcing a resolved thread visible; a reply to an unknown thread
# lists at the top as not found. Thread replies feature (task 6).
import re

from e2e import Scenario, pr_comment, scenario


@scenario
def main(s: Scenario) -> None:
    # A saved comment keeps the PR session on disk so the CLI replies land in it.
    pr_comment(s.pr_open("thread_replies"), "local note").quit()

    def reply(thread: str, body: str, *flags: str) -> None:
        s.cli(
            "review", "add", "--session", "gh:octo/demo/pr/1", "--reply-to", thread, *flags, "--username", "agent", body
        )

    reply("PRRT_1", "Fixed.\nSecond line.", "--resolve")
    reply("PRRT_2", "Ack on resolved.")
    tui = s.pr_open("thread_replies", keep=True)
    tui.wait_for("remote open thread: please reword", 20)
    tui.expect("↳ @agent reply draft · resolve on post").expect("Second line.")
    # PRRT_2 is resolved, so the default `:comments unresolved` hides it; its draft forces it visible.
    tui.expect("remote resolved thread: fine now").expect("Ack on resolved.")
    rows = tui.screen().splitlines()
    header = next(i for i, r in enumerate(rows) if re.search(r"↳ @agent reply draft ─", r))
    assert "Ack on resolved." in rows[header + 1], rows[header : header + 2]

    reply("PRRT_9", "Orphan reply.")
    tui.wait_for("reply draft · thread PRRT_9 not found", 15).expect("Orphan reply.")
    tui.quit()
