"""一時ビルドの寿命と、割り込みを受けたプロセス群の終了確認を共有する。"""
import os
from pathlib import Path
import shutil
import signal
import subprocess
import sys
import tempfile
import time


def live_group(group, ps):
    # 終了済みの子孫を PID 1 が回収しない環境でも、ゾンビは待機対象にしない。
    try:
        os.killpg(group, 0)
    except ProcessLookupError:
        return False
    except PermissionError:
        # macOS ではゾンビだけのグループに対する存在確認が EPERM になる。
        pass
    states = subprocess.check_output([ps, "-A", "-o", "pgid=", "-o", "stat="], text=True, start_new_session=True)
    if not states.strip():
        raise RuntimeError("Cannot verify process groups")
    for line in states.splitlines():
        pgid, state = line.split()
        if int(pgid) == group and not state.startswith("Z"):
            return True
    return False


def run_isolated(command, cwd, env, *, prefix="dev-cargo-"):
    ps, lsof = shutil.which("ps"), shutil.which("lsof")
    if not ps or not lsof:
        raise SystemExit("dev-cargo requires ps and lsof for temporary output cleanup")
    # guard が転送した中断も、Cargo と同じグループの子孫まで届ける。
    group = None
    interrupted = []

    def forward(number, _frame):
        interrupted.append(number)
        if group is not None:
            try:
                os.killpg(group, number)
            except ProcessLookupError:
                pass

    handlers = {n: signal.signal(n, forward) for n in (signal.SIGINT, signal.SIGTERM, signal.SIGHUP)}
    try:
        directory = Path(tempfile.mkdtemp(prefix=prefix)).resolve()
        entry = directory.stat()
        env.update(CARGO_TARGET_DIR=str(directory), CARGO_BUILD_TARGET_DIR=str(directory),
                   CARGO_BUILD_BUILD_DIR=str(directory))
        try:
            child = subprocess.Popen(command, cwd=cwd, env=env, start_new_session=True)
        except OSError:
            directory.rmdir()
            raise
        # リーダーの終了後も、子孫が残っている間はグループ単位で中断する。
        group = child.pid
        if interrupted:
            forward(interrupted.pop(0), None)
        status = child.wait()
        # Cargo 本体の終了後も build.rs やテストが処理を続ける場合がある。
        while live_group(group, ps):
            time.sleep(0.05)
        group = None
        if status < 0:
            status = 128 - status
        current = directory.lstat()
        if (current.st_dev, current.st_ino) != (entry.st_dev, entry.st_ino):
            raise RuntimeError(f"Temporary target changed: {directory}")
        check = subprocess.run([lsof, "-t", "+D", str(directory)], capture_output=True, start_new_session=True)
        if check.returncode != 1 or check.stdout or check.stderr:
            print(f"Temporary target still in use or unverified: {directory}", file=sys.stderr)
            return status or 1
        shutil.rmtree(directory)
        return 128 + interrupted[0] if interrupted else status
    finally:
        for number, handler in handlers.items():
            signal.signal(number, handler)
