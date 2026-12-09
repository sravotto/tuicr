#!/usr/bin/env python3
# The export lists unresolved threads even when outdated, prints each thread id, and shows unposted reply drafts
# under their thread (CR/CRLF stay inside the item).
from e2e import TUICR_BIN, Scenario, pr_comment, scenario


@scenario
def main(s: Scenario) -> None:
    # A saved comment keeps the PR session on disk (an empty one is deleted on quit) so the CLI reply is resumed.
    pr_comment(s.pr_open("thread_replies"), "local note").quit()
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
        "Fixed.\r\nSecond line.",
    )
    out, err = s.dir / "stdout.txt", s.dir / "stderr.txt"
    tui = s.start_cmd(
        ["sh", "-c", f"exec '{TUICR_BIN}' --no-update-check --stdout pr 1 >'{out}' 2>'{err}'"],
        cwd=s.dir / "repo",
        env={"E2E_VARIANT": "thread_replies"},
        keep=True,
    )
    tui.wait_for("PR Description", 20)
    # The draft forces its outdated thread visible once the threads load; exporting earlier misses the thread.
    tui.wait_for("↳ @agent reply draft")
    tui.cmd("clip")
    tui.wait_exit()
    raw = out.read_bytes()
    text = raw.decode("utf-8", errors="replace")
    print(text)
    item = [
        "`src/greet.rs:1` @carol (outdated) - add a test for the error path",
        "   <https://github.com/octo/demo/pull/1#discussion_r3>",
        "   thread: PRRT_3",
        "   - @agent (draft, resolve on post) - Fixed.",
        "     Second line.",
    ]
    assert "\n".join(item) + "\n" in text, "outdated thread with reply draft not exported:\n" + text
    assert b"\r" not in raw, "export contains raw CR"
    assert "PRRT_2" not in text, "resolved thread exported"
