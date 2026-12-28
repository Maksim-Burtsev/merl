#!/usr/bin/env python3
"""same.py MERL REPO BASE [SIZE] [PAGES]: opens every changed file in ordinary merl and in --review after p, presses the same
keys in both and compares the screens, colours and cursor included, without the clock and the list on the left. The branch
must have no uncommitted changes: ordinary merl marks those, --review after p does not. --prototype as in cases.py."""
import atexit, os, re, shutil, subprocess, sys, tempfile, time
from concurrent.futures import ThreadPoolExecutor

SETTING = "review_whole_file = true\n"
if "--prototype" in sys.argv:
    sys.argv.remove("--prototype")
    SETTING = ""
MERL = os.path.abspath(sys.argv.pop(1))
W = tempfile.mkdtemp(prefix="same-")
atexit.register(shutil.rmtree, W, True)
os.makedirs(W + "/bin")
with open(W + "/bin/pbcopy", "w") as f:
    f.write("#!/bin/sh\ncat >/dev/null\n")
os.chmod(W + "/bin/pbcopy", 0o755)
repo, base = sys.argv[1:3]
cols, rows = map(int, (sys.argv[3] if len(sys.argv) > 3 else "132x38").split("x"))
limit = int(sys.argv[4]) if len(sys.argv) > 4 else 12
CLOCK = re.compile(r"\d\d:\d\d(?=\s*$)")
RENDERED = (".md", ".csv", ".tsv", ".jsonl", ".mmd", ".svg", ".png", ".gif", ".webp", ".cast")


class Merl:
    def __init__(self, tag, args):
        self.sock = f"same-{os.getpid()}-{tag}"
        self.home = tempfile.mkdtemp(prefix="home-", dir=W)
        os.makedirs(self.home + "/.config/merl")
        with open(self.home + "/.config/merl/config.toml", "w") as f:
            f.write(SETTING)
        self.t("new-session", "-d", "-x", str(cols), "-y", str(rows), "-c", repo,
               f"env HOME={self.home} COLORTERM=truecolor PATH={W}/bin:$PATH {MERL} -t ayu-mirage {args}")
        self.t("set", "-g", "status", "off")
        self.t("set", "-g", "escape-time", "0")

    def t(self, *a):
        return subprocess.run(["tmux", "-L", self.sock, "-f", "/dev/null", *a], capture_output=True, text=True).stdout

    def key(self, *ks):
        for k in ks:
            self.t("send-keys", "-t", "0", *(["-l", k[1:]] if k[0] == "=" else [k]))
            time.sleep(0.04)

    def see(self):
        lines = self.t("capture-pane", "-p", "-e", "-N", "-t", "0").split("\n")
        lines = [CLOCK.sub("", re.sub(r"\x1b\[[0-9;]*m\s*$", "", l)) for l in lines]
        return lines, self.t("display", "-p", "-t", "0", "#{cursor_x},#{cursor_y},#{cursor_flag}").strip()

    def wait(self, text, secs=8):
        end = time.monotonic() + secs
        while text not in self.t("capture-pane", "-p", "-t", "0"):
            if time.monotonic() > end:
                raise RuntimeError(f"no {text!r}: " + self.t("capture-pane", "-p", "-t", "0").strip().split("\n")[-1])
            time.sleep(0.03)

    def close(self):
        self.t("kill-server")
        shutil.rmtree(self.home, ignore_errors=True)


def play(job):
    n, f = job
    a, b = Merl(f"o{n}", f"'{f}'"), Merl(f"r{n}", f"'{f}' --review -b {base}")
    same, diff = 0, []
    try:
        a.wait("[code]"), b.wait("[code]")
        a.key("t"), b.key("t")
        time.sleep(0.3)
        red = b.see() != a.see()
        b.key("p")
        steps = [["C-Home"]] + [["NPage"]] * limit + [["C-End"], ["C-u"], ["C-u"], ["PPage"], ["C-Home"], ["w"], ["C-d"], ["Right"] * 5, ["w"]]
        last = None
        for ks in steps:
            a.key(*ks), b.key(*ks)
            end = time.monotonic() + 2
            while True:
                x, y = a.see(), b.see()
                if x == y or time.monotonic() > end:
                    break
                time.sleep(0.05)
            if x == last and ks == ["NPage"]:
                continue
            last = x
            if x == y:
                same += 1
            else:
                diff.append((ks, [(i, p, q) for i, (p, q) in enumerate(zip(x[0], y[0])) if p != q][:2], x[1], y[1]))
        return f, red, same, diff, None
    except Exception as e:
        return f, None, same, diff, str(e)
    finally:
        a.close(), b.close()


files = subprocess.run(["git", "-C", repo, "diff", "--name-only", "-M", "--diff-filter=AMR", base], capture_output=True, text=True).stdout.split("\n")
files = [f for f in files if f and not f.endswith(RENDERED)]
total = wrong = 0
with ThreadPoolExecutor(5) as pool:
    for f, red, same, diff, err in pool.map(play, enumerate(files)):
        total, wrong = total + same + len(diff), wrong + len(diff)
        print(f"{'ERR ' + err if err else 'ok ' if not diff else 'DIFF'} {f}: {same} the same, {len(diff)} not; before p the screens differed: {red}")
        for ks, rows_, ca, cb in diff[:2]:
            print("    ", ks[0], ca, cb, *[f"\n       {i}: {p!r}\n          {q!r}" for i, p, q in rows_])
print(f"{len(files)} files, {total} screens of {cols}x{rows}, {wrong} differ, {total * cols * rows:,} cells")
sys.exit(wrong > 0)
