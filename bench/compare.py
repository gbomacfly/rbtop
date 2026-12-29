#!/usr/bin/env python3
"""Compares the idle load of two rbtop binaries and fails if the new one needs more.

CPU time varies by 20 % and more on shared machines, so this counts what hardly
varies instead. Both binaries run at the same time and see the same system:

  instructions  executed in user space, per update (valgrind)
  syscalls      per update (strace); the work of the kernel, mostly reading /proc
  wakeups       per second, at the default update interval

usage: compare.py OLD NEW [--limit PERCENT]     Linux, needs valgrind and strace
Exit code 1 if a value rose by more than the limit (default: 10).
"""
import argparse
import fcntl
import glob
import os
import pty
import re
import select
import shutil
import signal
import struct
import sys
import tempfile
import termios
import time

COLS, ROWS = 160, 45
FRAME = b"\x1b[?2026l"  # rbtop ends each frame with it
UPDATES = 120
IDLE_S = 30


class Run:
    """One rbtop in a pseudo terminal. Without the clock, each frame is an update."""

    def __init__(self, exe, update_ms, wrapper=()):
        self.home = tempfile.mkdtemp(prefix="rbtop-compare-")
        os.makedirs(self.home + "/.config/rbtop")
        with open(self.home + "/.config/rbtop/rbtop.cfg", "w") as f:
            f.write(f'update_ms="{update_ms}"\ndraw_clock=""\nshow_gpu="false"\n')
        self.out = self.home + "/count"
        self.frames, self.tail, self.quitting = 0, b"", False
        argv = [a.replace("OUT", self.out) for a in wrapper] + [os.path.abspath(exe)]
        env = {"HOME": self.home, "PATH": os.environ["PATH"], "TERM": "xterm-256color", "LANG": "C.UTF-8"}
        self.pid, self.fd = pty.fork()
        if self.pid == 0:
            fcntl.ioctl(0, termios.TIOCSWINSZ, struct.pack("HHHH", ROWS, COLS, 0, 0))
            os.execvpe(argv[0], argv, env)

    def read(self):
        """False once rbtop has ended."""
        try:
            data = os.read(self.fd, 1 << 16)
        except OSError:
            return False
        joined = self.tail + data
        self.frames += joined.count(FRAME)
        self.tail = joined[-(len(FRAME) - 1):]
        return bool(data)

    def quit(self):
        if not self.quitting:
            self.quitting = True
            self.at_quit = self.frames
            os.write(self.fd, b"q")

    def wakeups(self):
        n = 0
        for path in glob.glob(f"/proc/{self.pid}/task/*/status"):
            with open(path) as f:
                n += int(re.search(r"^voluntary_ctxt_switches:\s*(\d+)", f.read(), re.M)[1])
        return n

    def result(self):
        with open(self.out) as f:
            return f.read()

    def close(self):
        shutil.rmtree(self.home, ignore_errors=True)


def drive(runs, seconds, stop_at=None):
    """Reads the output of all runs, for a time or until each has made its updates."""
    end, open_runs = time.time() + seconds, list(runs)
    while open_runs and time.time() < end:
        ready = select.select([r.fd for r in open_runs], [], [], 0.2)[0]
        for r in list(open_runs):
            if r.fd in ready and not r.read():
                open_runs.remove(r)
            elif stop_at and r.frames >= stop_at:
                r.quit()
    if stop_at and open_runs:
        for r in open_runs:
            os.kill(r.pid, signal.SIGKILL)
        sys.exit("rbtop did not finish in time")


def per_update(exes, wrapper, parse):
    runs = [Run(e, 100, wrapper) for e in exes]
    drive(runs, 180, UPDATES)
    values = []
    for r in runs:
        _, status = os.waitpid(r.pid, 0)
        if status:
            sys.exit(f"rbtop failed (status {status})")
        values.append(parse(r.result()) / r.at_quit)
        r.close()
    return values


def instructions(text):
    return int(re.search(r"I\s+refs:\s*([\d,]+)", text)[1].replace(",", ""))


def syscalls(text):
    # % time, seconds, usecs/call, calls, [errors], "total"
    return int(re.search(r"^\s*100\.00\s+\S+\s+\S+\s+(\d+).*total$", text, re.M)[1])


def wakeups(exes):
    runs = [Run(e, 2500) for e in exes]
    drive(runs, 5)
    before = [r.wakeups() for r in runs]
    t = time.time()
    drive(runs, IDLE_S)
    after, t = [r.wakeups() for r in runs], time.time() - t
    for r in runs:
        r.quit()
        os.waitpid(r.pid, 0)
        r.close()
    return [(b - a) / t for a, b in zip(before, after)]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("old")
    ap.add_argument("new")
    ap.add_argument("--limit", type=float, default=10, metavar="PERCENT")
    a = ap.parse_args()
    exes = [a.old, a.new]
    rows = [
        # name, (old, new), increase that is always fine
        ("instructions per update", per_update(exes, ["valgrind", "--tool=cachegrind", "--cache-sim=no", "--cachegrind-out-file=/dev/null", "--log-file=OUT"], instructions), 0),
        ("syscalls per update", per_update(exes, ["strace", "-f", "-c", "-o", "OUT"], syscalls), 5),
        ("wakeups per second", wakeups(exes), 0.3),
    ]
    lines, bad = ["| | old | new | change |", "|---|---:|---:|---:|"], False
    for name, (old, new), slack in rows:
        change = (new / old - 1) * 100
        over = change > a.limit and new - old > slack
        bad |= over
        digits = 2 if new < 100 else 0
        lines.append(f"| {name} | {old:,.{digits}f} | {new:,.{digits}f} | {change:+.1f} %{' **too much**' if over else ''} |")
    print("\n".join(lines))
    if os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(os.environ["GITHUB_STEP_SUMMARY"], "a") as f:
            f.write("### Idle load compared with the last release\n\n" + "\n".join(lines) + "\n")
    if bad:
        sys.exit(f"\nThe idle load rose by more than {a.limit:g} %.")


main()
