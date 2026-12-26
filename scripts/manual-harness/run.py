"""手動検証用の成果物を実行単位で管理する。"""
import os
from pathlib import Path
import shutil
import signal
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts"))
from cargo_scope import run_isolated


def run(mode, paths):
    if mode not in ("check", "run") or len(paths) > (1 if mode == "run" else 0):
        raise SystemExit("usage: run.py check | run [Markdown path]")
    command = ["cargo", mode, "--manifest-path", "tools/manual-harness/Cargo.toml", "--locked"]
    if paths:
        command.extend(["--", *paths])
    env = os.environ.copy()
    output = None
    keep = False
    interrupted = []

    # run ディレクトリの作成と回収の途中でも二度目のシグナルで処理を打ち切らない。
    def record(number, _frame):
        interrupted.append(number)

    signals = (signal.SIGINT, signal.SIGTERM, signal.SIGHUP)
    handlers = {sig: signal.signal(sig, record) for sig in signals}
    try:
        if mode == "run":
            directory = Path(env.get("KMM_MANUAL_HARNESS_OUTPUT_ROOT", "tmp/manual-harness"))
            directory.mkdir(parents=True, exist_ok=True)
            output = Path(tempfile.mkdtemp(prefix="run.", dir=directory))
            env["KMM_MANUAL_HARNESS_OUTPUT"] = str(output / "index.html")
        if interrupted:
            return 128 + interrupted[0]
        status = run_isolated(command, ROOT, env, prefix="kmm-manual-harness-target.")
        if status == 0 and output is not None:
            if not (output / "index.html").stat().st_size:
                raise RuntimeError("manual harness produced an empty document")
            keep = not interrupted
        return 128 + interrupted[0] if interrupted else status
    finally:
        if output is not None and not keep:
            shutil.rmtree(output)
        for sig, handler in handlers.items():
            signal.signal(sig, handler)


if __name__ == "__main__":
    sys.exit(run(sys.argv[1], sys.argv[2:]))
