import datetime
import pathlib
import tempfile
import unittest

import forum

TEMPLATE = "# Agent forum\n\n---\n\n<!-- Entries start below this line. -->\n"
DEPLOY_BODY = "agent: AGT-001\nworktree: task-001-x\nbranch: task/task-001-x"
STAMP_PATTERN = r"\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}[+-]\d{2}:\d{2}"


class ValidateTests(unittest.TestCase):
    def test_agent_may_post_status(self):
        self.assertEqual(forum.validate("AGT-001", "task-001-x", "STATUS", "TASK-001"), [])

    def test_agent_may_not_deploy(self):
        self.assertTrue(forum.validate("AGT-001", "task-001-x", "DEPLOY", None))

    def test_coordinator_must_use_main(self):
        self.assertTrue(forum.validate("COORD", "task-001-x", "DEPLOY", "TASK-001"))

    def test_coordinator_may_not_post_status(self):
        self.assertTrue(forum.validate("COORD", "main", "STATUS", None))

    def test_coordinator_may_open_waves(self):
        self.assertEqual(forum.validate("COORD", "main", "WAVE-OPEN", None), [])

    def test_agent_may_not_use_main_worktree(self):
        self.assertTrue(forum.validate("AGT-001", "main", "CLAIM", "TASK-001"))

    def test_bad_agent_id(self):
        self.assertTrue(forum.validate("AGT-1", "task-001-x", "CLAIM", "TASK-001"))

    def test_bad_item_id(self):
        self.assertTrue(forum.validate("AGT-001", "task-001-x", "CLAIM", "T-1"))

    def test_unknown_type(self):
        self.assertTrue(forum.validate("AGT-001", "task-001-x", "CHAT", None))


class FormatTests(unittest.TestCase):
    def test_header_matches_contract(self):
        header = forum.format_header("2026-12-02T14:05:00+01:00", "AGT-001",
                                     "task-001-x", "CLAIM", "TASK-001")
        self.assertEqual(header, "## 2026-12-02T14:05:00+01:00 | AGT-001 | task-001-x | CLAIM TASK-001")
        self.assertIsNotNone(forum.HEADER.fullmatch(header))

    def test_header_without_item(self):
        header = forum.format_header("2026-12-02T14:05:00+01:00", "COORD", "main", "WAVE-CLOSE", None)
        self.assertEqual(header, "## 2026-12-02T14:05:00+01:00 | COORD | main | WAVE-CLOSE")

    def test_deployment_fields(self):
        self.assertEqual(forum.deployment_fields(DEPLOY_BODY.splitlines())["agent"], "AGT-001")


class PostTests(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.root = pathlib.Path(self._tmp.name)
        (self.root / "docs" / "agents").mkdir(parents=True)
        (self.root / forum.TEMPLATE_RELPATH).write_text(TEMPLATE, encoding="utf-8")

    def tearDown(self):
        self._tmp.cleanup()

    def forum_text(self):
        return (self.root / forum.FORUM_RELPATH).read_text(encoding="utf-8")

    def test_post_creates_forum_and_appends_valid_header(self):
        header = forum.post(self.root, "AGT-001", "task-001-x", "STATUS", "TASK-001", "Started.")
        self.assertRegex(header, rf"^## {STAMP_PATTERN} \| AGT-001 \| task-001-x \| STATUS TASK-001$")
        stamp = header.split(" ")[1]
        datetime.datetime.fromisoformat(stamp)
        self.assertIn(header, self.forum_text())
        self.assertEqual(forum.lint(self.root), [])

    def test_invalid_entry_is_rejected_and_not_written(self):
        with self.assertRaises(forum.ForumError):
            forum.post(self.root, "AGT-001", "main", "STATUS", None, "x")
        self.assertFalse((self.root / forum.FORUM_RELPATH).exists())

    def test_deploy_needs_body_fields(self):
        with self.assertRaises(forum.ForumError):
            forum.post(self.root, "COORD", "main", "DEPLOY", "TASK-001", "agent: AGT-001")

    def test_find_deploy_agent(self):
        forum.post(self.root, "COORD", "main", "DEPLOY", "TASK-001", DEPLOY_BODY)
        self.assertEqual(forum.find_deploy_agent(self.root, "task-001-x"), "AGT-001")
        self.assertIsNone(forum.find_deploy_agent(self.root, "task-999-y"))


class LintTests(unittest.TestCase):
    def test_missing_forum_is_clean(self):
        with tempfile.TemporaryDirectory() as tmp:
            self.assertEqual(forum.lint(pathlib.Path(tmp)), [])

    def test_malformed_header_is_reported(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = pathlib.Path(tmp)
            (root / forum.FORUM_RELPATH).parent.mkdir(parents=True)
            (root / forum.FORUM_RELPATH).write_text("## not a header\n", encoding="utf-8")
            self.assertEqual(len(forum.lint(root)), 1)


if __name__ == "__main__":
    unittest.main()
