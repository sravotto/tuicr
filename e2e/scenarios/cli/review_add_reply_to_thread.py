#!/usr/bin/env python3
# `tuicr review add --reply-to` drafts a GitHub thread reply; it lists with kind/thread_id and rejects file targets.
import json

from e2e import Scenario, scenario


@scenario
def main(s: Scenario) -> None:
    tui = s.pr_open()
    slug = "gh:octo/demo/pr/1"
    s.cli("review", "add", "--session", slug, "--reply-to", "PRRT_1", "--resolve", "--username", "agent", "Fixed.")
    comments = json.loads(s.cli("review", "comments", "--session", slug))
    assert len(comments) == 1, comments
    reply = comments[0]
    assert reply["kind"] == "thread_reply", reply
    assert reply["thread_id"] == "PRRT_1", reply
    assert reply["resolve_on_post"] is True, reply
    assert reply["location"] is None, reply
    assert reply["author"] == "agent", reply
    r = s.cli_result("review", "add", "--session", slug, "--reply-to", "PRRT_1", "--target-file", "README.md", "x")
    assert r.rc != 0, f"--reply-to with --target-file was accepted: {r.out}"
    assert "cannot be used with" in r.out, r.out
    tui.quit()
