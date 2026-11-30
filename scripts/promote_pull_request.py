# /// script
# requires-python = ">=3.13"
# dependencies = []
# ///
"""Promote a ruff-dev PR at the revision approved by the dispatcher."""

from __future__ import annotations

import argparse
import json
import os
import re
import subprocess
from typing import Any
from urllib.parse import quote, urlencode

SOURCE = "astral-sh/ruff-dev"
SOURCE_ID = 1478517682
UPSTREAM = "astral-sh/ruff"
UPSTREAM_ID = 523043277
BOT_ID = 305554984
LABEL = "bot:promote"


def api(
    repository: str,
    endpoint: str,
    *,
    method: str = "GET",
    data: dict[str, Any] | None = None,
    paginate: bool = False,
) -> Any:
    command = ["gh", "api", "--method", method, f"repos/{repository}/{endpoint}"]
    if paginate:
        command.extend(["--paginate", "--slurp"])
    if data is not None:
        command.extend(["--input", "-"])
    token = os.environ["SOURCE_TOKEN" if repository == SOURCE else "UPSTREAM_TOKEN"]
    result = subprocess.check_output(
        command,
        input=json.dumps(data).encode() if data is not None else None,
        env={**os.environ, "GH_TOKEN": token},
    )
    response = json.loads(result)
    if paginate:
        return [item for page in response for item in page]
    return response


def approved_source(
    number: int, sha: str, trigger: str, promoter: str
) -> tuple[dict[str, Any], int]:
    pull = api(SOURCE, f"pulls/{number}")
    if not (
        pull["state"] == "open"
        and pull["base"]["repo"]["id"] == SOURCE_ID
        and pull["base"]["ref"] == "main"
        and pull["head"]["repo"] is not None
        and pull["head"]["repo"]["id"] == SOURCE_ID
        and pull["head"]["sha"] == sha
        and pull["head"]["ref"] != "main"
    ):
        raise ValueError(
            "The source PR is no longer eligible at the approved revision."
        )

    # A removed label or a return to draft revokes the corresponding approval.
    events = api(SOURCE, f"issues/{number}/events?per_page=100", paginate=True)
    if trigger == "labeled":
        if not any(label["name"] == LABEL for label in pull["labels"]):
            raise ValueError("The promotion label is no longer present.")
        relevant = [
            event
            for event in events
            if event["event"] in ("labeled", "unlabeled")
            and event["label"]["name"] == LABEL
        ]
    elif trigger == "ready_for_review" and not pull["draft"]:
        relevant = [
            event
            for event in events
            if event["event"] in ("ready_for_review", "convert_to_draft")
        ]
    else:
        raise ValueError("A draft PR needs an explicit promotion label.")

    approval = relevant[-1] if relevant else None
    if not (
        approval
        and approval["event"] == trigger
        and approval["actor"]
        and approval["actor"]["type"] == "User"
        and approval["actor"]["login"] == promoter
    ):
        raise ValueError("The dispatched approval is no longer current.")

    permission = api(UPSTREAM, f"collaborators/{quote(promoter, safe='')}/permission")
    if permission["permission"] not in ("admin", "maintain", "write"):
        raise ValueError("Promotion requires write access to astral-sh/ruff.")
    return pull, approval["id"]


def verify_upstream(pull: dict[str, Any], branch: str, sha: str, link: str) -> None:
    if not (
        pull["state"] == "open"
        and pull["base"]["repo"]["id"] == UPSTREAM_ID
        and pull["base"]["ref"] == "main"
        and pull["head"]["repo"]["id"] == UPSTREAM_ID
        and pull["head"]["ref"] == branch
        and pull["head"]["sha"] == sha
        and pull["user"]["id"] == BOT_ID
        and link in (pull["body"] or "")
    ):
        raise ValueError("An upstream PR exists but does not match this promotion.")


def promote(number: int, sha: str, trigger: str, promoter: str) -> str:
    if number <= 0 or not re.fullmatch(r"[0-9a-f]{40}", sha):
        raise ValueError("Expected a positive PR number and a full commit SHA.")
    source, approval_id = approved_source(number, sha, trigger, promoter)
    branch = source["head"]["ref"]
    link = f"Promoted from https://github.com/{SOURCE}/pull/{number}."

    def recheck() -> dict[str, Any]:
        current, current_id = approved_source(number, sha, trigger, promoter)
        if current_id != approval_id or current["head"]["ref"] != branch:
            raise ValueError("The source branch or approval changed during promotion.")
        return current

    query = urlencode({"state": "all", "head": f"astral-sh:{branch}", "per_page": 100})
    # Both repositories have the same owner. Only upstream branches count.
    existing = [
        pull
        for pull in api(UPSTREAM, f"pulls?{query}", paginate=True)
        if pull["head"]["repo"] and pull["head"]["repo"]["id"] == UPSTREAM_ID
    ]
    if len(existing) > 1:
        raise ValueError("Multiple upstream PRs already use the source branch.")
    if existing:
        upstream = existing[0]
        verify_upstream(upstream, branch, sha, link)
    else:
        ref = f"refs/heads/{branch}"
        refs = api(UPSTREAM, f"git/matching-refs/heads/{quote(branch)}")
        matching = next((item for item in refs if item["ref"] == ref), None)
        if matching and matching["object"]["sha"] != sha:
            raise ValueError(
                "The upstream branch already points to a different commit."
            )
        if not matching:
            recheck()
            # The public fork shares Git objects with Ruff. Create only, never
            # update an existing ref or check out the proposed revision.
            api(UPSTREAM, "git/refs", method="POST", data={"ref": ref, "sha": sha})

        source = recheck()
        upstream_ref = api(UPSTREAM, f"git/ref/heads/{quote(branch)}")
        if upstream_ref["object"]["sha"] != sha:
            raise ValueError("The upstream branch changed before PR creation.")

        # Bare issue references in the description belong to the source repository.
        body = re.sub(r"(?<![\w/])(#\d+)(?!\w)", rf"{SOURCE}\1", source["body"] or "")
        upstream = api(
            UPSTREAM,
            "pulls",
            method="POST",
            data={
                "head": branch,
                "base": "main",
                "title": source["title"],
                "body": f"{body}\n\n{link}".lstrip("\n"),
            },
        )
        verify_upstream(upstream, branch, sha, link)

    upstream_number = upstream["number"]
    url = f"https://github.com/{UPSTREAM}/pull/{upstream_number}"
    source = recheck()
    verify_upstream(api(UPSTREAM, f"pulls/{upstream_number}"), branch, sha, link)

    # Leave automation and triage controls behind on the source PR.
    labels = [
        label["name"]
        for label in source["labels"]
        if label["name"] not in ("no-build", "no-test")
        and not label["name"].startswith(
            ("bot:", "priority:", "size:", "risk:", "severity:")
        )
    ]
    if labels:
        api(
            UPSTREAM,
            f"issues/{upstream_number}/labels",
            method="POST",
            data={"labels": labels},
        )

    message = f"Promoted to {url}."
    comments = api(SOURCE, f"issues/{number}/comments?per_page=100", paginate=True)
    if not any(
        comment["user"]["login"] == "github-actions[bot]" and comment["body"] == message
        for comment in comments
    ):
        api(SOURCE, f"issues/{number}/comments", method="POST", data={"body": message})
    recheck()
    verify_upstream(api(UPSTREAM, f"pulls/{upstream_number}"), branch, sha, link)
    api(SOURCE, f"pulls/{number}", method="PATCH", data={"state": "closed"})
    return url


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--pull-request", type=int, required=True)
    parser.add_argument("--head-sha", required=True)
    parser.add_argument(
        "--trigger", choices=("ready_for_review", "labeled"), required=True
    )
    parser.add_argument("--promoter", required=True)
    args = parser.parse_args()
    url = promote(args.pull_request, args.head_sha, args.trigger, args.promoter)
    print(f"Promoted {SOURCE}#{args.pull_request} to {url}")


if __name__ == "__main__":
    main()
