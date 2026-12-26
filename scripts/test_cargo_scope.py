"""ビルド本体の終了後も子孫への中断と出力の回収を保証する。"""
import os
from pathlib import Path
import signal
import subprocess
import sys
import tempfile
import time
import unittest

from cargo_scope import run_isolated


def run_probe():
    leader = [sys.executable, "-B", __file__, "leader"]
    return run_isolated(leader, Path.cwd(), os.environ.copy())


def wait_for_interrupt():
    def on_signal(number, frame):
        Path("received").write_text(str(number))
        sys.exit(0)

    signal.signal(signal.SIGTERM, on_signal)
    leader = os.getpgrp()
    end = time.monotonic() + 20
    while time.monotonic() < end:
        try:
            os.kill(leader, 0)
        except ProcessLookupError:
            Path("ready").touch()
            break
        time.sleep(0.02)
    while not Path("finish").exists() and time.monotonic() < end:
        time.sleep(0.02)


class CargoScopeTests(unittest.TestCase):
    def test_signal_after_leader_exit(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            runner = subprocess.Popen(
                [sys.executable, "-B", str(Path(__file__).resolve()), "probe"],
                cwd=root, env=dict(os.environ, TMPDIR=tmp), start_new_session=True,
            )
            try:
                end = time.monotonic() + 10
                while not (root / "ready").exists() and time.monotonic() < end:
                    self.assertIsNone(runner.poll())
                    time.sleep(0.02)
                self.assertTrue((root / "ready").exists())
                self.assertEqual(len(list(root.glob("dev-cargo-*"))), 1)
                runner.send_signal(signal.SIGTERM)
                self.assertEqual(runner.wait(timeout=5), 128 + signal.SIGTERM)
                self.assertEqual((root / "received").read_text(), str(signal.SIGTERM))
                self.assertEqual(list(root.glob("dev-cargo-*")), [])
            finally:
                (root / "finish").touch()
                runner.wait(timeout=25)


if __name__ == "__main__":
    if sys.argv[1:] == ["probe"]:
        sys.exit(run_probe())
    elif sys.argv[1:] == ["leader"]:
        subprocess.Popen([sys.executable, "-B", __file__, "worker"])
    elif sys.argv[1:] == ["worker"]:
        wait_for_interrupt()
    else:
        unittest.main()
