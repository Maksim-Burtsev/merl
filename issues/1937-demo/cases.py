#!/usr/bin/env python3
"""cases.py MERL [CASE...]: plays every rule of the issue on a small branch in tmux, with `review_whole_file = true` in the
config of a throwaway home, and says ok or BAD for each. About a minute. --prototype leaves the setting out:
merl refuses one it does not know. Needs tmux; macOS or Linux."""
import atexit, os, re, shutil, subprocess, sys, tempfile, time
from concurrent.futures import ThreadPoolExecutor

SETTING = "review_whole_file = true\n"
if "--prototype" in sys.argv:
    sys.argv.remove("--prototype")
    SETTING = ""
MERL = os.path.abspath(sys.argv.pop(1))
WORK = tempfile.mkdtemp(prefix="cases-")
atexit.register(shutil.rmtree, WORK, True)
os.makedirs(WORK + "/bin")
with open(WORK + "/bin/pbcopy", "w") as f:
    f.write("#!/bin/sh\ncat >/dev/null\n")
os.chmod(WORK + "/bin/pbcopy", 0o755)


def sh(cwd, *a):
    subprocess.run(a, cwd=cwd, check=True, capture_output=True)


def repo(name):
    """A small branch with one file of each kind: changed, added, deleted, renamed, renamed and changed, Markdown."""
    d = f"{WORK}/{name}/shop"
    shutil.rmtree(f"{WORK}/{name}", ignore_errors=True)
    os.makedirs(d)
    w = lambda f, s: open(f"{d}/{f}", "w").write(s)
    sh(d, "git", "init", "-q", "-b", "main")
    for k, v in (("user.name", "x"), ("user.email", "x@example.com"), ("core.hooksPath", "/dev/null")):
        sh(d, "git", "config", k, v)
    body = [f"line_{i} = {i}" for i in range(1, 61)]
    w("a_changed.py", "\n".join(body) + "\n")
    w("b_deleted.py", "def gone():\n    return 1\n")
    w("c_renamed.py", "def same():\n    return 2\n\n\ndef also_same():\n    return 3\n")
    w("e_moved.py", "\n".join(f"moved_{i} = {i}" for i in range(1, 31)) + "\n")
    w("readme.md", "# Title\n\nOld words here.\n")
    w("t.csv", "a,b\n1,2\n")
    w("t.jsonl", '{"a": 1}\n')
    w("helper.py", "def helper():\n    return 7\n")
    w("f_calls.py", "x = 1\n")
    w("uv.lock", "\n".join(f"[[package]]\nname = 'p{i}'" for i in range(20)) + "\n")
    sh(d, "git", "add", "-A"), sh(d, "git", "commit", "-qm", "base"), sh(d, "git", "switch", "-qc", "feat")
    new = body[:]
    new[9] = "line_10 = helper()"
    del new[19:23]
    new.insert(30, "inserted = 1")
    new = ["from helper import helper", *new[:-2]]
    w("a_changed.py", "\n".join(new) + "\n")
    os.remove(f"{d}/b_deleted.py")
    os.rename(f"{d}/c_renamed.py", f"{d}/c_new_name.py")
    w("d_added.py", "def fresh():\n    return 4\n")
    w("f_calls.py", "from d_added import fresh\n\nx = fresh()\n")
    s = open(f"{d}/e_moved.py").read().replace("moved_5 = 5", "moved_5 = 55")
    os.remove(f"{d}/e_moved.py")
    w("e_moved_here.py", s)
    w("readme.md", "# Title\n\nNew words here.\n")
    w("t.csv", "a,b\n1,2\n3,4\n")
    w("uv.lock", "\n".join(f"[[package]]\nname = 'q{i}'" for i in range(24)) + "\n")
    w("t.jsonl", '{"a": 1}\n{"a": 2}\n')
    sh(d, "git", "add", "-A"), sh(d, "git", "commit", "-qm", "feat")
    return d


def branch(name, before, after):
    """A branch of a case's own files: `before` on main, `after` on feat."""
    d = f"{WORK}/{name}/shop"
    os.makedirs(d)
    sh(d, "git", "init", "-q", "-b", "main")
    for k, v in (("user.name", "x"), ("user.email", "x@example.com"), ("core.hooksPath", "/dev/null")):
        sh(d, "git", "config", k, v)
    for files in (before, after):
        for f, text in files.items():
            with open(f"{d}/{f}", "w") as out:
                out.write(text)
        sh(d, "git", "add", "-A"), sh(d, "git", "commit", "-qm", "x")
        if files is before:
            sh(d, "git", "switch", "-qc", "feat")
    return d


class Merl:
    def __init__(self, name, size=(100, 30), project=None, args=("--review", "-b", "main"), config=""):
        self.dir = project or repo(name)
        self.size = size
        self.sock = f"case-{name}-{os.getpid()}"
        self.home = tempfile.mkdtemp(prefix="home-", dir=WORK)
        os.makedirs(self.home + "/.config/merl")
        with open(self.home + "/.config/merl/config.toml", "w") as f:
            f.write(SETTING + config)
        self.t("new-session", "-d", "-x", str(size[0]), "-y", str(size[1]), "-c", self.dir,
               f"env HOME={self.home} PATH={WORK}/bin:$PATH {MERL} {' '.join(args)}")
        end = time.monotonic() + 10
        while not re.search(r"\[(code|tree|preview)\]", "\n".join(self.screen())) and time.monotonic() < end:
            time.sleep(0.05)
        self.settle()

    def t(self, *a):
        return subprocess.run(["tmux", "-L", self.sock, "-f", "/dev/null", *a], capture_output=True, text=True).stdout

    def keys(self, *ks):
        for k in ks:
            self.t("send-keys", "-t", "0", *(["-l", k[1:]] if k.startswith("=") else [k]))
            time.sleep(0.16)
        time.sleep(0.25)
        return self.settle()

    def settle(self):
        """Until nothing has been redrawn for a third of a second."""
        last, since, end = None, time.monotonic(), time.monotonic() + 3
        while time.monotonic() < end and time.monotonic() - since < 0.33:
            now = self.t("capture-pane", "-p", "-e", "-t", "0")
            if now != last:
                last, since = now, time.monotonic()
            time.sleep(0.05)
        return self

    def screen(self):
        return self.t("capture-pane", "-p", "-t", "0").split("\n")

    def bar(self):
        return next(l for l in reversed(self.screen()) if l.strip()).strip()

    def cursor(self):
        x, y = self.t("display", "-p", "-t", "0", "#{cursor_x},#{cursor_y}").strip().split(",")
        return int(x), int(y)

    def has(self, text):
        return any(text in l for l in self.screen())

    def row(self, text):
        return next((i for i, l in enumerate(self.screen()) if text in l), None)

    def __enter__(self):
        return self

    def __exit__(self, *_):
        self.close()

    def bars(self):
        """A change bar is drawn somewhere in the code."""
        return "\u258e" in self.t("capture-pane", "-p", "-t", "0")

    def line(self):
        """The text of the row the cursor is on."""
        return self.screen()[self.cursor()[1]]

    def close(self):
        self.t("kill-server")
        shutil.rmtree(self.home, ignore_errors=True)


CASES = {}


def case(f):
    CASES[f.__name__] = f
    return f


def enter(m, downs):
    return m.keys("Tab", *["Down"] * downs, "Enter")


def same(what, got, want):
    return (("ok  " if got == want else "BAD ") + what, got if got == want else (got, "wanted", want))


def off(m):
    """Nothing of the review is on screen: no words in the status line, no bars, no tint."""
    raw = m.t("capture-pane", "-p", "-e", "-t", "0")
    return not any(w in m.bar() for w in ("hunk", "viewed", "diff")) and "\u258e" not in raw and "\u2581" not in raw


def hunk(m):
    got = re.search(r"hunk (\d+)/", m.bar())
    return int(got[1]) if got else None


@case
def on_a_deletion(m):
    m.keys("t", "c", "c")
    was = (hunk(m), m.cursor(), m.has("line_20 = 20"))
    m.keys("p"); gone = (off(m), m.cursor()[1], m.has("line_20 = 20"))
    m.keys("p"); return [same("p hides, on the same row", gone, (True, was[1][1], False)), same("p p is exactly where it was", (hunk(m), m.cursor(), m.has("line_20 = 20")), was)]


@case
def c_and_C_come_back(m):
    m.keys("t", "c", "c"); at = hunk(m)
    m.keys("p", "c"); fwd = (hunk(m), m.has("line_22 = 22"))
    m.keys("C", "p", "C"); return [same("p, c: next change, whole diff", fwd, (at + 1, True)), same("p, C: previous change", hunk(m), at - 1)]


@case
def reading_does_not_move_the_walk(m):
    m.keys("t", "c"); at = hunk(m)
    m.keys("p", "C-End", "c"); down = hunk(m)
    m.keys("C", "p", "C-Home", "c"); return [same("p at 2, read to the end, c", down, at + 1), same("p at 2, read to the top, c", hunk(m), at + 1)]


@case
def p_where_you_read(m):
    m.keys("t", "p", "C-d", "C-d"); row = m.cursor()[1]; line = m.bar().split()[1]
    m.keys("p"); return [same("p after reading: diff here, same line and row", (m.bar().split()[1], m.cursor()[1], hunk(m) is not None), (line, row, True))]


def shown(m):
    return m.bar().split()[0]


@case
def p_read_p_then_c(m):
    m.keys("t", "c"); at = hunk(m)
    m.keys("p", *["Down"] * 24, "p"); here = (off(m), hunk(m))
    m.keys("c"); return [same("p at 2, read past 3 and 4, p: the diff is here", here, (False, 4)), same("c: nothing skipped", hunk(m), at + 1)]


@case
def p_p_then_scroll_then_c(m):
    m.keys("t", "c", "p", "p", *["Down"] * 24); here = hunk(m)
    m.keys("c"); return [("scrolled with the diff on to", here), same("p p and nothing read between: c goes from the cursor, as today", hunk(m), here + 1)]


@case
def p_three_times(m):
    m.keys("t", "c"); at = hunk(m)
    m.keys("p", *["Down"] * 24, "p", "p", *["Down"] * 5); plain = off(m)
    m.keys("c"); return [same("plain again", plain, True), same("c: still the change after the first p", hunk(m), at + 1)]


@case
def back_up_with_p(m):
    m.keys("t", "c", "c", "c"); at = hunk(m)
    m.keys("p", "C-Home", "p", "C"); return [same("p at 4, up to the top, p, C: the change before", hunk(m), at - 1)]


@case
def jumps_stay_plain(m):
    m.keys("t", "c"); at = hunk(m)
    m.keys("p", "C-e", "=d_added.py", "Enter"); there = (shown(m), off(m))
    m.keys("["); back = (shown(m), off(m))
    m.keys("c"); return [same("Ctrl+E to another changed file", there, ("d_added.py", True)), same("[", back, ("a_changed.py", True)), same("c", hunk(m), at + 1)]


@case
def d_into_a_changed_file(m):
    m.keys("t")
    for _ in range(18):
        if shown(m) == "f_calls.py":
            break
        m.keys("c")
    m.keys("p", "C-End", "Up", "End", "Left", "Left", "Left", "d"); there = (shown(m), off(m), m.has("def fresh"))
    m.keys("["); return [same("d into another changed file stays plain", there, ("d_added.py", True, True)), same("[", (shown(m), off(m)), ("f_calls.py", True))]


@case
def p_in_the_other_file(m):
    m.keys("t", "c", "p", "C-e", "=d_added.py", "Enter", "p"); there = (shown(m), off(m))
    m.keys("c"); return [same("p there: its diff", there, ("d_added.py", False)), same("c: the change where p was pressed first", (shown(m), hunk(m)), ("a_changed.py", 2))]


@case
def panel_on_the_same_file(m):
    m.keys("c", "p", "Tab", "Enter"); return [same("Enter in the panel on the open file: the diff", (shown(m), off(m)), ("a_changed.py", False))]


@case
def left_for_the_panel(m):
    m.keys("p"); enter(m, 4); there = (shown(m) != "a_changed.py", off(m))
    m.keys("["); return [same("another file from the panel, then [: both with the diff", (there, shown(m), off(m)), ((True, False), "a_changed.py", False))]


@case
def c_returns_to_the_press(m):
    m.keys("t", "c", *["Down"] * 24); here = hunk(m)
    m.keys("p", "C-e", "=helper.py", "Enter", "c"); return [("p pressed at", here), same("c from another file: the change where p was pressed", (shown(m), hunk(m)), ("a_changed.py", here))]


@case
def last_change_then_next_file(m):
    m.keys("t", "c", "c", "c", "c"); f = m.bar().split()[0]; n = hunk(m)
    m.keys("p", "c"); return [("at", (f, n)), same("p on the last change, c: next file, with its diff", (m.bar().split()[0] != f, hunk(m) is not None or "folded" in m.bar() or "viewed" in m.bar()), (True, True)), ("bar", m.bar())]


@case
def first_change_then_C(m):
    m.keys("t", "p", "C"); return [same("p on the first change of the review, C", (hunk(m), "first hunk" in m.bar()), (1, True))]


@case
def next_file_has_its_diff(m):
    m.keys("t", "p"); a = off(m)
    enter(m.keys("t"), 3); return [same("the plain file, then another from the panel", (a, off(m)), (True, False)), ("bar", m.bar())]


@case
def back_by_panel(m):
    m.keys("p"); f = m.bar().split()[0]
    enter(m, 3); other = m.bar().split()[0]
    m.keys("Tab", *["Up"] * 9, "Enter"); return [same("left plain, opened again from the panel: with the diff", (m.bar().split()[0], other != f, off(m)), (f, True, False))]


@case
def d_and_back(m):
    m.keys("t", "c", "p", "End", "Left", "Left", "Left", "d"); there = m.bar().split()[0]
    m.keys("["); back = (m.bar().split()[0], off(m))
    m.keys("c"); return [same("d, [ : still plain", (there, *back), ("helper.py", "a_changed.py", True)), same("c", hunk(m), 3)]


@case
def c_from_another_file(m):
    m.keys("t", "c", "p", "C-e", "=helper.py", "Enter"); there = m.bar().split()[0]
    m.keys("c"); return [same("c from another file: the change left, with the diff", (there, m.bar().split()[0], hunk(m), m.has("line_10 = 10")), ("helper.py", "a_changed.py", 2, True))]


@case
def note_while_plain(m):
    m.keys("t", "c"); at = hunk(m)
    m.keys("p", "C-d", "a", "=check this one"); typing = m.has("check this one")
    m.keys("Escape"); after = (m.has("check this one"), "note added" in m.bar())
    m.keys("Down"); clean = off(m)
    kept = "check this one" in open(m.dir + "/.git/merl/notes/feat").read()
    m.keys("c"); walk = hunk(m)
    m.keys("C", "p", "C-d", "p"); return [same("the note is typed under the line", typing, True), same("Esc: the file is clean again", after, (False, True)), same("clean", clean, True),
                                          same("saved for the agent", kept, True), same("c goes on, nothing skipped", walk, at + 1), same("shown in the review", m.has("check this one"), True)]


@case
def notes_leave_with_the_diff(m):
    m.keys("t", "c", "Up", "a", "=on the old line", "Escape", "Down", "Down", "Down", "a", "=on a kept line", "Escape")
    on = (m.has("on the old line"), m.has("on a kept line"))
    m.keys("p"); hid = (m.has("on the old line"), m.has("on a kept line"), m.has(", changed"))
    m.keys("p"); return [same("in the diff", on, (True, True)), same("p", hid, (False, False, False)), same("p again", (m.has("on the old line"), m.has("on a kept line")), (True, True))]


@case
def undo_a_note_while_plain(m):
    m.keys("t", "c", "p", "a", "=typo", "Escape", "C-z"); left = open(m.dir + "/.git/merl/notes/feat").read() if os.path.exists(m.dir + "/.git/merl/notes/feat") else ""
    return [same("Ctrl+Z takes the note back and says so", ("typo" in left, "note removed" in m.bar()), (False, True))]


@case
def agent_answers_while_plain(m):
    m.keys("t", "c", "c", "c", *["Down"] * 14, "a", "=why", "Escape", "C", "C", "C", "p")
    f = m.dir + "/.git/merl/notes/feat"
    s = open(f).read().rstrip("\n"); open(f, "w").write(s + "\nagent: because of the import\n"); time.sleep(1.5)
    quiet = (m.has("because of the import"), off(m))
    seen = []
    for _ in range(6):
        m.keys("c"); seen.append((hunk(m), m.has("because of the import")))
    return [same("the answer waits", quiet, (False, True)), ("c, c, c", seen)]


@case
def edit_while_plain(m):
    m.keys("t", "c", "p", "C-Home", "Enter", "=one", "Enter", "=two", "Enter", "=three", "Enter", "Escape", "C-s"); clean = off(m)
    m.keys("c"); return [same("three lines typed on top, still plain", clean, True), same("c: the next change after the press, not one off", (m.has("line_20 = 20"), m.cursor()[1] == m.row("line_20 = 20")), (True, True)), ("bar", m.bar())]


@case
def agent_writes_while_plain(m):
    m.keys("t", "c", "p", "C-d"); p = m.dir + "/a_changed.py"
    s = open(p).read(); open(p, "w").write("agent = 1\nwrote = 2\nthis = 3\n" + s); time.sleep(1.5)
    clean = off(m); m.keys("c")
    return [same("the agent wrote on top, still plain", clean, True), same("c: the next change after the press", (m.has("line_20 = 20"), m.cursor()[1] == m.row("line_20 = 20")), (True, True)), ("bar", m.bar())]


@case
def new_file(m):
    m.keys("t")
    for _ in range(14):
        if m.bar().startswith("d_added.py"):
            break
        m.keys("c")
    on = off(m); m.keys("p"); return [same("a new file: green, then plain", (on, off(m), m.has("def fresh")), (False, True, True))]


@case
def deleted_file(m):
    m.keys("t")
    for _ in range(14):
        if m.has("def gone"):
            break
        m.keys("c")
    m.keys("p"); return [same("a deleted file stays", (m.has("def gone"), "file deleted" in m.bar()), (True, True))]


@case
def renamed(m):
    m.keys("t"); out = []
    for _ in range(16):
        f = m.bar().split()[0]
        if f in ("c_new_name.py", "e_moved_here.py"):
            y = m.cursor()[1]; m.keys("p"); plain = (off(m), m.has("renamed") or m.has("\u2192"), m.has("def same") or m.has("moved_5 = 55"))
            y2 = m.cursor()[1]; m.keys("p"); out.append(same(f, plain, (True, False, True))); out.append((f + " rows", (y, y2, m.cursor()[1])))
        m.keys("c")
    return out


@case
def generated_file(m):
    m.keys("t")
    for _ in range(18):
        if m.bar().startswith("uv.lock"):
            break
        m.keys("c")
    card = m.has("Load diff"); m.keys("p"); plain = (off(m), m.has("name = 'q0'"), m.has("Load diff"))
    m.keys("p"); return [same("the card, p: the file, p: the card", (card, plain, m.has("Load diff")), (True, (True, True, False), True)), ("bar", m.bar())]


@case
def rendered_files(m):
    m.keys("t"); out = []
    for _ in range(18):
        if m.bar().startswith(("readme.md", "t.csv", "t.jsonl")):
            m.keys("p"); out.append((m.bar().split()[0], "[preview]" in m.bar())); m.keys("p")
        m.keys("c")
    return [same("Markdown, CSV, JSONL render as today", sorted(set(out)), [("readme.md", True), ("t.csv", True), ("t.jsonl", True)])]


@case
def fold_wrap_select(m):
    m.keys("t", "c", "p", "w", "w", "v", "v"); m.keys("p"); a = hunk(m)
    m.keys("p", "f"); b = m.bar(); m.keys("p"); return [same("wrap, select, p: the diff is back", a is not None, True), ("f while plain", b), same("then p", hunk(m) is not None, True)]


@case
def viewed_mark(m):
    m.keys("t", "p", "m", "Down"); a = off(m); m.keys("p"); return [same("m while plain keeps the file plain", a, True), ("bar", m.bar())]


@case
def second_note_on_a_line(m):
    m.keys("t", "c", "a", "=first note", "Escape", "p", "a", "=second note", "Escape")
    f = open(m.dir + "/.git/merl/notes/feat").read()
    m.keys("p"); return [same("a second note on a line whose note is hidden: both kept", ("first note" in f, "second note" in f), (True, True)), same("both shown with the diff", (m.has("first note"), m.has("second note")), (True, True))]


@case
def p_outside_the_review(m):
    m.keys("t", "c", "p", "C-e", "=helper.py", "Enter", "p"); say = "no preview for .py" in m.bar()
    m.keys("["); return [same("p in a file the review doesn't have: as today, and the diff stays hidden", (say, shown(m), off(m)), (True, "a_changed.py", True))]


@case
def rendered_while_plain(m):
    m.keys("t", "c", "p", "C-e", "=readme.md", "Enter"); a = off(m)
    m.keys("p"); b = "[preview]" in m.bar(); m.keys("p"); c = ("[code]" in m.bar(), off(m))
    m.keys("c"); return [same("Markdown while the diff is hidden: plain source, rendered, plain source", (a, b, c), (True, True, (True, True))), same("c: the change where p was pressed", (shown(m), hunk(m)), ("a_changed.py", 2))]


def five():
    """120 lines, and the same with changes at 2, 10, 40, 70 and 100."""
    body = [f"line_{i} = {i}" for i in range(1, 121)]
    new = body[:]
    for n, l in enumerate((2, 10, 40, 70, 100), 1):
        new[l - 1] = f"line_{l} = 'n{n}'"
    return "\n".join(body) + "\n", "\n".join(new) + "\n"


OLD, NEW = five()
THREE = ({"a.py": OLD, "b.py": OLD, "z.py": "z = 1\n"}, {"a.py": NEW, "b.py": NEW, "z.py": "z = 2\n"})


def own(name, files, **k):
    return Merl(name, project=branch(name, *files), **k)


@case
def enter_on_the_open_file(m):
    with own("enter-open", THREE) as w:
        w.keys("c", "p", "C-End", "Tab", "Enter"); shown_again = w.bars()
        w.keys("c"); return [same("p at 2, read to the end, Enter in the list on the open file: the diff", shown_again, True), same("c: nothing skipped", (shown(w), hunk(w)), ("a.py", 3))]


@case
def enter_on_a_file_opened_by_name(m):
    with own("enter-named", THREE) as w:
        w.keys("p", "C-e", "=b.py", "Enter", "C-End", "Tab", "Enter"); there = (shown(w), w.bars())
        w.keys("c"); return [same("Enter in the list on b.py, opened by name: its diff", there, ("b.py", True)), same("c: back to the change left, as today", (shown(w), hunk(w)), ("a.py", 1))]


def tall():
    base = [f"line_{i} = {i}" for i in range(1, 61)]
    new = base[:10] + [f"added_{i} = {i}" for i in range(1, 81)] + base[10:]
    new[-3] = "line_58 = 'second'"
    text = lambda l: "\n".join(l) + "\n"
    return {"a.py": text(base), "z.py": "z = 1\n"}, {"a.py": text(new), "z.py": "z = 2\n"}


@case
def past_a_tall_change(m):
    walks = []
    for name in ("tall-c", "tall-p"):
        with own(name, tall()) as w:
            w.keys("t")
            if name == "tall-p":
                w.keys("p", *["C-d"] * 8, "p")
            walks.append([w.keys("c").bar().split("  ")[:2] for _ in range(7)])
    return [same("p on a change taller than the screen, read past it, p: c walks it as without p", walks[1], walks[0])]


@case
def past_an_answer(m):
    out = []
    for back in ((), ("p",)):
        with own(f"answer{len(back)}", THREE) as w:
            w.keys("t", *["Down"] * 24, "a", "=why", "Escape", "C-Home"); f = w.dir + "/.git/merl/notes/feat"
            s = open(f).read().rstrip("\n"); open(f, "w").write(s + "\nagent: because of the cache\n"); time.sleep(1.5)
            w.keys("c", "c", "p", "C-d", "C-d", *back, "c"); out.append(same("an answer after the change p was pressed on" + (", p again" if back else "") + ": c stops at it", w.has("because of the cache"), True))
    return out


@case
def branch_switch(m):
    with own("switch", THREE) as w:
        w.keys("t", "p", "C-End"); sh(w.dir, "git", "switch", "-qc", "feat2"); time.sleep(1.8); w.settle(); back = (w.bars(), hunk(w))
        w.keys("c"); return [same("another branch checked out: the diff is drawn again", back, (True, 5)), same("c: nothing skipped", (shown(w), hunk(w)), ("a.py", 2))]


@case
def its_file_leaves_the_review(m):
    out = []
    for name, how in (("put back as on main", ("git", "checkout", "-q", "main", "--", "a.py")), ("renamed", ("git", "mv", "a.py", "new_a.py"))):
        with own("left-" + how[1], THREE) as w:
            w.keys("t", "p", "C-e", "=b.py", "Enter", "C-End"); sh(w.dir, *how); time.sleep(1.8); w.settle()
            w.keys("c"); out.append(same(f"p in a.py, b.py read, a.py {name}, c: the first change of b.py", (shown(w), hunk(w)), ("b.py", 1)))
    return out


def two_places():
    body = [f"line_{i} = {i}" for i in range(1, 161)]
    new = body[:]
    for n, l in enumerate((60, 70, 80, 120), 1):
        new[l - 1] = f"line_{l} = 'n{n}'"
    text = lambda l: "\n".join(l) + "\n"
    agent = [l for i, l in enumerate(new, 1) if not 5 <= i <= 34]
    agent[-1] = "line_160 = 'the agent was here'"
    return ({"a.py": text(body), "z.py": "z = 1\n"}, {"a.py": text(new), "z.py": "z = 2\n"}), text(agent)


@case
def agent_writes_in_two_places(m):
    out = []
    for name, away, want in (("open", ("C-d",), "line_70 = 'n2'"), ("closed", ("C-e", "=z.py", "Enter"), "line_60 = 'n1'")):
        files, agent = two_places()
        with own("two-" + name, files) as w:
            w.keys("t", "p", *away); open(w.dir + "/a.py", "w").write(agent); time.sleep(1.8); w.settle()
            w.keys("c"); out.append(same(f"p at line 60, its file {name}, the agent writes in two places, c", want in w.line(), True))
    return out


@case
def the_walk_is_elsewhere(m):
    with own("elsewhere", THREE) as w:
        w.keys("t", "c", "C-e", "=b.py", "Enter", *["Down"] * 12, "p", "C-d", "c"); return [same("c to 2 in a.py, b.py by name, p there, c: back to the change left, as today", (shown(w), hunk(w)), ("a.py", 2))]


def methods():
    def text(old):
        out = ["import os", "", ""]
        for i in range(1, 5):
            out += [f"def work_{i}(x):", f"    a = x + {i}", *([f"    log('start {i}')", f"    b = a * {i}"] if old else [f"    b = a * {i + 100}"]), f"    c = b - {i}", "    return c", "", ""]
        return "\n".join(out) + "\n"
    return {"a.py": text(True), "z.py": "z = 1\n"}, {"a.py": text(False), "z.py": "z = 2\n"}


@case
def note_on_several_lines(m):
    with own("lines", methods()) as w:
        w.keys("t", "p", "Up", "Up", "Home", *["S-Down"] * 4, "a", "=why drop the log", "Escape", "p", "C-Home")
        return [same("a note on a method that lost lines comes back under its last line", (w.row("why drop the log") == w.row("c = b - 1") + 1 if w.has("why drop the log") else None, w.has(", changed")), (True, False))]


@case
def note_not_saved(m):
    d = m.dir + "/.git/merl/notes"
    os.makedirs(d, exist_ok=True); os.chmod(d, 0o500)
    try:
        m.keys("t", "c", "p", "a", "=lost", "Escape"); return [same("a note that can't be written says so", ("notes not saved" in m.bar(), "note added" in m.bar()), (True, False))]
    finally:
        os.chmod(d, 0o700)


def removed():
    old = "def gone_helper(x):\n    return x\n\n\ndef kept(x):\n    return gone_helper(x) + 1\n\n\ndef last(x):\n    return kept(x)\n"
    new = "def kept(x):\n    return x + 1\n\n\ndef last(x):\n    return kept(x)\n"
    b = "from a import {0}\n\n\ndef use():\n    return {1}\n"
    return {"a.py": old, "b.py": b.format("gone_helper", "gone_helper(2)")}, {"a.py": new, "b.py": b.format("kept", "kept(2) + gone_helper(1)")}


@case
def finds_what_ordinary_merl_finds(m):
    d, out = branch("finds", *removed()), []
    for key, more in (("u", []), ("s", ["=gone_helper"]), ("D", ["=kept"]), ("d", [])):
        seen = []
        for way, args in (("p", ("b.py", "--review", "-b", "main")), ("ordinary", ("b.py",))):
            with Merl(f"finds-{key}-{way}", project=d, args=args) as w:
                w.keys("t", *(["p"] if way == "p" else []), "/", "=gone_helper", "Enter", "Escape", key, *more); time.sleep(0.8); w.settle()
                seen.append(([l.rstrip() for l in w.screen()[:-3]], w.bars()))
        out.append(same(f"{key}: the same as in merl without a review", seen[0], seen[1]))
    return out


def classes():
    def text(old):
        out = ["import os", ""]
        for c in range(1, 4):
            out += [f"class Thing{c}:", f"    name = 'thing {c}'", ""]
            for i in range(1, 7):
                out += [f"    def method_{c}_{i}(self, x):", f"        a = x + {i}"]
                if i % 2 == 0:
                    out += [f"        old_{k} = a * {k}" for k in range(6)] if old else [f"        new_{c}_{i} = a"]
                out += [f"        b = a - {i}", f"        d = b * {i}", "        return b", ""]
        return "\n".join(out) + "\n"
    return {"a.py": text(True), "z.py": "z = 1\n"}, {"a.py": text(False), "z.py": "z = 2\n"}


@case
def row_under_a_pinned_header(m):
    moved = []
    with own("classes", classes()) as w:
        w.keys("t")
        for _ in range(9):
            at, row = int(w.bar().split()[1].split(":")[0]), w.cursor()[1]
            w.keys("p"); plain = w.cursor()[1]
            w.keys("p"); back = w.cursor()[1]
            if at > row and (plain, back) != (row, row):
                moved.append((at, row, plain, back))
            w.keys("c")
    return [same("p and p keep the row at every change of a file with classes (line, row, after p, after p p)", moved, [])]


@case
def typed_then_the_agent_wrote(m):
    with own("typed", THREE, config="autosave_delay_ms = 60000\n") as w:
        w.keys("t", "p", "Enter", "=mine "); open(w.dir + "/a.py", "w").write("agent = 1\n" + NEW); time.sleep(1.5); w.settle()
        w.keys("Escape", "p"); rows = {k: next((l for l in w.screen() if k in l), "") for k in ("line_1 = 1", "mine")}
        return [same("unsaved text and a write from outside, p, p: the bars are of the text on the screen", ("\u258e" in rows["line_1 = 1"], "\u258e" in rows["mine"]), (False, True))]


def stops(m, *before):
    seen = []
    for _ in range(40):
        seen.append(m.bar().split("  ")[0] + "#" + str(hunk(m)))
        m.keys(*before, "c")
        if "last hunk" in m.bar():
            break
    return seen


def walk(tag, m, *before):
    ref = Merl(f"{tag}{m.size[0]}", size=m.size); ref.keys("t"); want = stops(ref); ref.close()
    m.keys("t"); return [same("the same stops as with c alone: " + " ".join(before), stops(m, *before), want), ("stops", len(want))]


@case
def whole_walk(m):
    return walk("ref_a", m, "p", "C-d")


@case
def whole_walk_back_with_p(m):
    return walk("ref_b", m, "p", "C-d", "p")


def play(job):
    name, size = job
    m = Merl(f"{name}-{size[0]}", size=size)
    try:
        return job, CASES[name](m), None
    except Exception as e:
        return job, [], f"{type(e).__name__}: {e} | {m.bar() if m.screen() else 'dead'}"
    finally:
        m.close()


want = sys.argv[1:] or list(CASES)
jobs = [(n, (100, 30)) for n in CASES if n in want]
if not sys.argv[1:]:
    jobs += [(n, (80, 24)) for n in ("on_a_deletion", "note_while_plain", "whole_walk", "p_read_p_then_c")]
bad = 0
with ThreadPoolExecutor(8) as pool:
    for (name, size), rows, err in pool.map(play, jobs):
        wrong = bool(err) or any(k.startswith("BAD") for k, _ in rows)
        bad += wrong
        print(f"\n[{size[0]}] {name}" + (f"   ERROR {err}" if err else ""))
        for k, v in rows:
            print(f"   {k}: {v}")
print(f"\n{len(jobs)} plays, {bad} bad")
sys.exit(bad > 0)
