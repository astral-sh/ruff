"""Exercise promotion without publishing branches or pull requests."""

from __future__ import annotations

import unittest
from copy import deepcopy
from unittest.mock import patch

from scripts import promote_pull_request as promotion

SHA = "a" * 40
BRANCH = "alice/topic"
PROMOTER = "alice"
SOURCE = promotion.SOURCE
UPSTREAM = promotion.UPSTREAM


class PromotionTests(unittest.TestCase):
    def setUp(self):
        repo = {"id": promotion.SOURCE_ID}
        self.source = {
            "state": "open",
            "draft": False,
            "base": {"repo": repo, "ref": "main"},
            "head": {"repo": repo, "ref": BRANCH, "sha": SHA},
            "title": "Fix parser",
            "body": "See #12 and astral-sh/ruff#15.",
            "labels": [{"name": "bug"}, {"name": "priority:medium"}],
        }
        self.events = [
            {
                "id": 7,
                "event": "ready_for_review",
                "actor": {"type": "User", "login": PROMOTER},
            }
        ]
        self.permission = "write"
        self.ref = None
        self.upstream = None
        self.comments = []
        self.writes = []
        self.after_branch_creation = None
        self.after_comment = None
        mock = patch.object(promotion, "api", side_effect=self.api)
        mock.start()
        self.addCleanup(mock.stop)

    def api(self, repository, endpoint, *, method="GET", data=None, paginate=False):
        if method != "GET":
            self.writes.append((repository, endpoint, data))
        if repository == SOURCE:
            if endpoint == "pulls/1" and method == "GET":
                return deepcopy(self.source)
            if endpoint == "issues/1/events?per_page=100":
                return deepcopy(self.events)
            if endpoint == "issues/1/comments?per_page=100":
                return self.comments
            if endpoint == "issues/1/comments" and method == "POST":
                self.comments.append({"user": {"login": "github-actions[bot]"}, **data})
                if self.after_comment:
                    self.after_comment()
                return {}
            if endpoint == "pulls/1" and method == "PATCH":
                self.source.update(data)
                return self.source
        if repository == UPSTREAM:
            if endpoint == "collaborators/alice/permission":
                return {"permission": self.permission}
            if endpoint.startswith("pulls?"):
                return [deepcopy(self.upstream)] if self.upstream else []
            if endpoint == f"git/matching-refs/heads/{BRANCH}":
                return [self.ref] if self.ref else []
            if endpoint == "git/refs" and method == "POST":
                self.assertIsNone(self.ref)
                self.ref = {"ref": data["ref"], "object": {"sha": data["sha"]}}
                if self.after_branch_creation:
                    self.after_branch_creation()
                return self.ref
            if endpoint == f"git/ref/heads/{BRANCH}":
                return self.ref
            if endpoint == "pulls" and method == "POST":
                self.assertIsNone(self.upstream)
                repo = {"id": promotion.UPSTREAM_ID}
                self.upstream = {
                    "number": 22,
                    "state": "open",
                    "base": {"repo": repo, "ref": data["base"]},
                    "head": {
                        "repo": repo,
                        "ref": data["head"],
                        "sha": self.ref["object"]["sha"],
                    },
                    "user": {"id": promotion.BOT_ID},
                    "title": data["title"],
                    "body": data["body"],
                }
                return deepcopy(self.upstream)
            if endpoint == "pulls/22":
                return deepcopy(self.upstream)
            if endpoint == "issues/22/labels" and method == "POST":
                return []
        self.fail(f"Unexpected request: {method} {repository}/{endpoint}")

    def run_promotion(self, trigger="ready_for_review"):
        return promotion.promote(1, SHA, trigger, PROMOTER)

    def test_ready_for_review(self):
        url = self.run_promotion()
        self.assertEqual(url, "https://github.com/astral-sh/ruff/pull/22")
        self.assertEqual(
            self.ref, {"ref": f"refs/heads/{BRANCH}", "object": {"sha": SHA}}
        )
        self.assertEqual(self.upstream["title"], "Fix parser")
        self.assertEqual(
            self.upstream["body"],
            "See astral-sh/ruff-dev#12 and astral-sh/ruff#15.\n\n"
            "Promoted from https://github.com/astral-sh/ruff-dev/pull/1.",
        )
        self.assertIn((UPSTREAM, "issues/22/labels", {"labels": ["bug"]}), self.writes)
        self.assertEqual(self.comments[0]["body"], f"Promoted to {url}.")
        self.assertEqual(self.source["state"], "closed")

    def test_explicit_label_on_draft(self):
        self.source["draft"] = True
        self.source["labels"].extend(
            [{"name": promotion.LABEL}, {"name": "no-test"}, {"name": "no-build"}]
        )
        self.events.append(
            {
                "id": 8,
                "event": "labeled",
                "label": {"name": promotion.LABEL},
                "actor": {"type": "User", "login": PROMOTER},
            }
        )
        self.run_promotion("labeled")
        self.assertIn((UPSTREAM, "issues/22/labels", {"labels": ["bug"]}), self.writes)

    def test_ineligible_source_never_writes(self):
        original = deepcopy(self.source)
        for field, value in [
            ("state", "closed"),
            ("draft", True),
            ("head", {**original["head"], "sha": "b" * 40}),
            ("head", {**original["head"], "repo": {"id": 55}}),
            ("base", {**original["base"], "ref": "parent"}),
        ]:
            with self.subTest(field=field, value=value):
                self.source = {**original, field: value}
                with self.assertRaises(ValueError):
                    self.run_promotion()
                self.assertFalse(self.writes)

    def test_rejects_unauthorized_or_revoked_approval(self):
        self.permission = "read"
        with self.assertRaisesRegex(ValueError, "write access"):
            self.run_promotion()
        self.permission = "write"
        self.events.append({"id": 8, "event": "convert_to_draft"})
        with self.assertRaisesRegex(ValueError, "no longer current"):
            self.run_promotion()
        self.assertFalse(self.writes)

    def test_branch_collision(self):
        self.ref = {"ref": f"refs/heads/{BRANCH}", "object": {"sha": "b" * 40}}
        with self.assertRaisesRegex(ValueError, "different commit"):
            self.run_promotion()
        self.assertFalse(self.writes)

    def test_source_changes_before_upstream_pr(self):
        def update_head():
            self.source["head"]["sha"] = "b" * 40

        self.after_branch_creation = update_head
        with self.assertRaisesRegex(ValueError, "approved revision"):
            self.run_promotion()
        self.assertIsNone(self.upstream)
        self.assertEqual(self.source["state"], "open")

    def test_retry_after_interrupted_close(self):
        def interrupt():
            raise RuntimeError("interrupted")

        self.after_comment = interrupt
        with self.assertRaisesRegex(RuntimeError, "interrupted"):
            self.run_promotion()
        self.after_comment = None
        self.run_promotion()
        endpoints = [endpoint for _, endpoint, _ in self.writes]
        self.assertEqual(endpoints.count("git/refs"), 1)
        self.assertEqual(endpoints.count("pulls"), 1)
        self.assertEqual(len(self.comments), 1)
        self.assertEqual(self.source["state"], "closed")

    def test_upstream_pr_owned_by_someone_else(self):
        self.run_promotion()
        self.source["state"] = "open"
        self.upstream["user"] = {"id": 123}
        self.writes.clear()
        with self.assertRaisesRegex(ValueError, "does not match"):
            self.run_promotion()
        self.assertFalse(self.writes)

    def test_changed_approval_does_not_close_source(self):
        def replace_approval():
            self.events.append({**self.events[0], "id": 9})

        self.after_comment = replace_approval
        with self.assertRaisesRegex(ValueError, "approval changed"):
            self.run_promotion()
        self.assertEqual(self.source["state"], "open")

    def test_upstream_head_moves_before_closing(self):
        def update_upstream():
            self.upstream["head"]["sha"] = "b" * 40

        self.after_comment = update_upstream
        with self.assertRaisesRegex(ValueError, "does not match"):
            self.run_promotion()
        self.assertEqual(self.source["state"], "open")
