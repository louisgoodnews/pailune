import pathlib
import subprocess
import tempfile
import unittest

import worktrees

TEMPLATE = "# Agent forum\n\n<!-- Entries start below this line. -->\n"
DEPLOY = ("## 2026-12-02T14:00:00+01:00 | COORD | main | DEPLOY TASK-001\n\n"
          "agent: AGT-001\nworktree: task-001-x\nbranch: task/task-001-x\n")


def git(cwd: pathlib.Path, *args: str) -> None:
    subprocess.run(
        ["git", "-c", "user.name=Test", "-c", "user.email=test@example.com", *args],
        cwd=cwd, check=True, capture_output=True, text=True,
    )


def commit_file(cwd: pathlib.Path, name: str) -> None:
    (cwd / name).write_text(name + "\n", encoding="utf-8")
    git(cwd, "add", "-A")
    git(cwd, "commit", "-q", "-m", f"Add {name}")


class RemoveMergedTests(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.root = pathlib.Path(self._tmp.name)
        git(self.root, "init", "-q", "-b", "main")
        commit_file(self.root, "README.md")
        (self.root / "docs" / "agents").mkdir(parents=True)
        (self.root / "docs" / "agents" / "FORUM.template.md").write_text(TEMPLATE, encoding="utf-8")
        (self.root / "docs" / "agents" / "FORUM.md").write_text(TEMPLATE + "\n" + DEPLOY,
                                                                encoding="utf-8")
        (self.root / "worktrees").mkdir()
        git(self.root, "worktree", "add", "-q", "worktrees/task-001-x",
            "-b", "task/task-001-x", "main")
        self.worktree = self.root / "worktrees" / "task-001-x"

    def tearDown(self):
        self._tmp.cleanup()

    def merge_worktree_work(self):
        commit_file(self.worktree, "feature.txt")
        git(self.root, "merge", "-q", "--ff-only", "task/task-001-x")

    def test_merged_worktree_is_removed_and_recorded(self):
        self.merge_worktree_work()
        self.assertEqual(worktrees.remove_merged(self.root, "main", dry_run=False), 1)
        self.assertFalse(self.worktree.exists())
        branch = subprocess.run(["git", "branch", "--list", "task/task-001-x"],
                                cwd=self.root, capture_output=True, text=True).stdout
        self.assertEqual(branch.strip(), "")
        forum_text = (self.root / "docs" / "agents" / "FORUM.md").read_text(encoding="utf-8")
        self.assertIn("| task-001-x | REMOVED", forum_text)

    def test_dirty_worktree_is_kept(self):
        self.merge_worktree_work()
        (self.worktree / "scratch.txt").write_text("unsaved\n", encoding="utf-8")
        self.assertEqual(worktrees.remove_merged(self.root, "main", dry_run=False), 0)
        self.assertTrue(self.worktree.exists())

    def test_unmerged_branch_is_kept(self):
        commit_file(self.worktree, "feature.txt")
        self.assertEqual(worktrees.remove_merged(self.root, "main", dry_run=False), 0)
        self.assertTrue(self.worktree.exists())

    def test_dry_run_removes_nothing(self):
        self.merge_worktree_work()
        self.assertEqual(worktrees.remove_merged(self.root, "main", dry_run=True), 1)
        self.assertTrue(self.worktree.exists())


if __name__ == "__main__":
    unittest.main()
