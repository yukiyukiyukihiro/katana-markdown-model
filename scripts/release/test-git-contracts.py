"""Verify release and push checks against disposable Git repositories."""

import subprocess
import tempfile
import unittest
from pathlib import Path

SCRIPTS = Path(__file__).resolve().parents[1]
CLEANUP = SCRIPTS / "release" / "cleanup-after-release.sh"
CONTRACT = SCRIPTS / "hooks" / "validate-issue-and-dependency-contract.sh"


class RepositoryChecks(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.repo = Path(folder.name)
        self.git("init", "-q", "-b", "master")
        self.git("config", "user.name", "Release tests")
        self.git("config", "user.email", "release@example.invalid")
        self.git("config", "commit.gpgsign", "false")
        self.git("commit", "--allow-empty", "-qm", "base #1")

    def git(self, *args):
        return subprocess.check_output(["git", *args], cwd=self.repo, text=True).strip()

    def script(self, *args):
        return subprocess.run(["bash", *args], cwd=self.repo, capture_output=True, text=True)

    def test_missing_comparison_base_fails(self):
        self.git("switch", "-qc", "release/v0.2.6")
        result = self.script(CONTRACT)
        self.assertNotEqual(result.returncode, 0)
        self.assertNotIn("Skipping", result.stdout)

    def test_missing_remote_history_does_not_authorize_cleanup(self):
        self.git("branch", "release/v0.1.0")
        self.git("update-ref", "refs/remotes/origin/release/v0.1.1", "HEAD")
        result = self.script(CLEANUP, "--skip-pull", "--apply")
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(self.git("rev-parse", "release/v0.1.0"), self.git("rev-parse", "HEAD"))

    def test_local_cleanup_does_not_select_remote_branches(self):
        self.git("update-ref", "refs/remotes/origin/master", "HEAD")
        remote = "refs/remotes/origin/release/v0.1.2"
        self.git("update-ref", remote, "HEAD")
        preview = self.script(CLEANUP, "--skip-pull")
        self.assertEqual(preview.returncode, 0, preview.stderr)
        self.assertIn("would delete remote branch: origin/release/v0.1.2", preview.stdout)
        local = self.script(CLEANUP, "--skip-pull", "--local-only", "--apply")
        self.assertEqual(local.returncode, 0, local.stderr)
        self.assertEqual(self.git("rev-parse", remote), self.git("rev-parse", "HEAD"))

    def test_dirty_working_tree_is_rejected_before_switching(self):
        self.git("switch", "-qc", "release/v0.1.2")
        (self.repo / "untouched.txt").write_text("keep")
        result = self.script(CLEANUP, "--skip-pull", "--apply")
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(self.git("branch", "--show-current"), "release/v0.1.2")
        self.assertEqual((self.repo / "untouched.txt").read_text(), "keep")

    def test_dry_run_and_apply_distinguish_merged_and_unmerged(self):
        self.git("update-ref", "refs/remotes/origin/master", "HEAD")
        self.git("branch", "release/v0.1.0")
        self.git("switch", "-qc", "release/v0.1.1")
        self.git("commit", "--allow-empty", "-qm", "unpublished #2")
        self.git("switch", "-q", "master")
        preview = self.script(CLEANUP, "--skip-pull")
        self.assertEqual(preview.returncode, 0, preview.stderr)
        self.assertIn("would delete local branch: release/v0.1.0", preview.stdout)
        self.assertNotIn("release/v0.1.1", preview.stdout)
        self.assertIn("release/v0.1.0", self.git("branch", "--list"))
        result = self.script(CLEANUP, "--skip-pull", "--apply")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertNotIn("release/v0.1.0", self.git("branch", "--list"))
        self.assertIn("release/v0.1.1", self.git("branch", "--list"))


if __name__ == "__main__":
    unittest.main()
