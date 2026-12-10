#!/usr/bin/env python3
# The comment navigator marks a GitHub thread that has an unposted reply draft with `✎` where the author dot goes;
# untouched threads keep their author dot. Thread replies feature (navigator marker).
from e2e import Scenario, pr_comment, scenario


@scenario
def main(s: Scenario) -> None:
    # A saved comment keeps the PR session on disk so the CLI reply lands in it.
    pr_comment(s.pr_open("thread_replies"), "local note").quit()
    s.cli("review", "add", "--session", "gh:octo/demo/pr/1", "--reply-to", "PRRT_1", "--username", "agent", "Fixed.")
    tui = s.pr_open("thread_replies", keep=True)
    tui.wait_for("↳ @agent reply draft", 20)
    tui.expect("R ✎ README.md:2")
    # `:comments all` shows the untouched outdated thread, which keeps its author dot.
    tui.cmd("comments all").wait_for("R ● src/greet.rs:1", 15)
    tui.reject("R ✎ src/greet.rs:1")
    tui.quit()
