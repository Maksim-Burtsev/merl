import contextlib
import json
import os
import re
import shlex
import shutil
import subprocess
import tempfile
import time
import unicodedata

POLL = 0.01
SIZE = (250, 50)
ANSWER_WITHIN = 200
STATUS = re.compile(r"^(.*?)  (\d+):(\d+)  \[\w+\](.*)$")
CLOCK = re.compile(r"\s+\d\d:\d\d\s*$")
NOTES = {"read-only", "no auto-reload", "nowrap", "Tab", "Spaces: 4"}
SEARCHING = "searching\u2026"
LISTED = re.compile(r": via .*, (\d+) (?:declarations|implementations)(?:, no compile commands)?$")
TITLE = re.compile(r"\u250c[^\u2500\u2510]*: via ")
FILES = re.compile(r"\u250cFiles \(")
TAG = re.compile(r"\s*(recently opened|file results)$")
ROW = re.compile(r"^ +(\d+)  ")
SHELL_FUNCTION = re.compile(r"\s*(?:function\s+([^\s(){}]+)|([\w.:-]+)\s*\(\s*\))")
SAID = (("no definition", "no answer"), ("no language server", "no server"), (" exited", "died"),
        ("no TypeScript for ", "died"), (" failed", "failed"), ("not in the build", "failed"),
        ("no word", "no word"), ("deleted", "deleted"))
COUNTED = ("jump", "list", "no answer", "failed", "no server", "deleted", "dropped", "died")
OUT_OF_REACH = "the bench places a cursor only after printable ASCII and tabs"
UNSCORED = ("out of the bench's reach", "on its own declaration")
WRONG = ("both answer, elsewhere", "only merl answers")
DELAYS = (0.2, 0.5, 1, 2)
IN_WORKTREE = 20
KILL_TURNS = ("before the kill", "the next d", "d again")


def status(screen):
    lines = screen.rstrip("\n").split("\n")
    m = STATUS.match(lines[-1])
    if not m:
        return None
    parts = [p.strip() for p in CLOCK.sub("", m.group(4)).split("  ")]
    said = "  ".join(p for p in parts if p and p not in NOTES)
    return m.group(1).removesuffix(" \u25cf"), int(m.group(2)), int(m.group(3)), said


def outcome(said):
    if LISTED.search(said):
        return "list"
    if ": via " in said:
        return "jump"
    return next((name for text, name in SAID if text in said), "unread")


def width(text):
    return sum(0 if unicodedata.combining(c) else 2 if unicodedata.east_asian_width(c) in "WF" else 1 for c in text)


def at_column(line, column):
    shown = 0
    for i, c in enumerate(line):
        if shown >= column and width(c):
            return i
        shown += width(c)
    return len(line)


def cells(screen, title):
    lines = screen.split("\n")
    at = next(((i, width(l[:m.start()]), width(l[:l.find("\u2510", m.start())])) for i, l in enumerate(lines)
               if (m := title.search(l)) and "\u2510" in l[m.start():]), None)
    out = []
    for l in lines[at[0] + 1:] if at else []:
        x = at_column(l, at[1])
        if l[x:x + 1] != "\u2502":
            break
        out.append(l[x + 1:at_column(l, at[2])].rstrip())
    return out


def listed(screen):
    rows, file = [], None
    for cell in cells(screen, TITLE):
        if m := ROW.match(cell):
            if file:
                rows.append((file, int(m.group(1)) - 1))
        elif cell[:1] not in ("", " ", ">"):
            file = cell
    return rows


def offered(screen, query):
    found = cells(screen, FILES)
    return [TAG.sub("", c) for c in found[1:]] if found[:1] == ["> " + query] else []


def plain(text):
    return all(" " <= c <= "~" for c in text)


def placeable(text):
    return plain(text.replace("\t", " "))


def shown(text):
    return len(text) + 3 * text.count("\t")


def source_line(path, line):
    try:
        return open(path, encoding="utf-8", errors="replace").read().split("\n")[line].rstrip("\r")
    except (OSError, IndexError):
        return None


def covers(place, cursor):
    end = place[3] if len(place) > 3 else place[1:3]
    return place[:2] == cursor[:2] and place[2] <= cursor[2] and cursor[1:] <= end


def word_at(here, col):
    at = min(col, len(here))
    spans = list(re.finditer(rb"\w+", here))
    m = next((s for s in spans if s.start() <= at < s.end()), None)
    return m or next((s for s in spans if s.end() == at), None)


def at_shell_names(places, top, cursor):
    here = (source_line(os.path.join(top, cursor[0]), cursor[1]) or "").encode()
    word = word_at(here, cursor[2])
    out = []
    for p in places:
        path, line, col, end = p
        text = (source_line(os.path.join(top, path), line) or "").encode()
        answer = text[col:end[1] if end[0] == line else None].decode("utf-8", "replace")
        m = SHELL_FUNCTION.match(answer)
        if word and m and re.search(rf"\b{word[0].decode()}\b", m[m.lastindex]):
            start = len(answer[:m.start(m.lastindex)].encode())
            width = len(m[m.lastindex].encode())
            p = (path, line, col + start, (line, col + start + width))
        out.append(p)
    return out


def by_merl_s_rule(places, cursor):
    kept, own = [], False
    for p in places:
        if covers(p, cursor):
            own = True
        elif not any(k[:2] == p[:2] for k in kept):
            kept.append(tuple(p[:3]))
    files = [k[0] for k in kept]
    kept.sort(key=lambda k: (files.index(k[0]), k[1]))
    return kept, own and not kept


def compare(row, got, referee):
    if not row.get("placed"):
        said = row.get("said") or "the status line never showed the cursor"
        return ("out of the bench's reach" if said == OUT_OF_REACH else "not placed"), said
    want, own = by_merl_s_rule(referee, (row["file"], row["line"], row["col"]))
    if own:
        return "on its own declaration", "merl asks for implementations, the referees were not asked"
    what = row.get("outcome", "unread")
    if not want and not got:
        return ("same", "") if what == "no answer" else ("another outcome", f"merl: {what}")
    if not got:
        return "only the referee answers", f"merl: {what}"
    if not want:
        return "only merl answers", f"merl: {what}"
    if what == "jump" and len(want) == 1:
        (path, line, col), (w_path, w_line, w_col) = got[0], want[0]
        if path != w_path:
            return "both answer, elsewhere", "another file"
        if line != w_line:
            return "both answer, elsewhere", "another line of the file"
        if col is not None and w_col is not None and col != w_col:
            return "both answer, elsewhere", "the line, another column"
        return "same", ""
    if what == "jump":
        return "both answer, elsewhere", "a jump where the referee has several places"
    if len(want) == 1:
        return "both answer, elsewhere", "a list where the referee has one place"
    seen, wanted = {g[:2] for g in got}, {w[:2] for w in want}
    if row.get("listed") == len(want) and seen <= wanted and (seen == wanted or len(seen) < len(wanted)):
        return "same", ""
    if row.get("listed") != len(want):
        return "both answer, elsewhere", "a list of another length"
    if {g[0] for g in got} <= {w[0] for w in want}:
        return "both answer, elsewhere", "a list of other lines of the files"
    return "both answer, elsewhere", "a list of other files"


def counted(path):
    try:
        lines = open(path, encoding="utf-8").read().split("\n")
    except OSError:
        return []
    rows = [dict(zip(lines[0].split("\t"), l.split("\t"))) for l in lines[1:] if l]
    return [{"outcome": r.get("outcome"), "server": r.get("server"),
             "wait_ms": int(r["wait_ms"]) if r.get("wait_ms", "").isdigit() else None} for r in rows]


def witnessed(presses, rows):
    if not presses:
        return "merl was pressed on no cursor"
    seen = [p for p in presses if p["outcome"] in COUNTED]
    with_unread = [p for p in presses if p["outcome"] in (*COUNTED, "unread")]
    if len(rows) == len(with_unread):
        seen = with_unread
    if len(seen) != len(rows):
        return f"the count file has {len(rows)} rows for {len(seen)} presses seen on screen"
    differ = 0
    for p, r in zip(seen, rows):
        p["wait_ms"] = r["wait_ms"]
        if p["outcome"] == "unread":
            p["outcome"] = f"unread, counted as {r['outcome']}"
        else:
            differ += p["outcome"] != r["outcome"]
    return f"the count file names another outcome on {differ} of {len(rows)} presses" if differ else ""


class Scripted:
    def __init__(self, *calls):
        self.calls, self.sent, self.last = list(calls), [], ""

    def keys(self, *keys):
        self.sent.append(keys)

    def type(self, text):
        self.sent.append((text,))

    def screen(self):
        return self.last

    def until(self, done, within):
        call = self.calls.pop(0)
        for screen in [call] * 3 if isinstance(call, str) else call:
            self.last = screen
            if done(status(screen), screen):
                return screen
        return None


def selftest():
    bar = "src/a.py  12:5  [code]  read-only  {}" + " " * 40 + "14:32\n"
    assert status("code\n" + bar.format("searching… pyright is loading")) == (
        "src/a.py", 12, 5, "searching… pyright is loading"), "the status line gives the place and what merl said"
    assert status("code\nsrc/a.py ●  1:1  [code]\n") == ("src/a.py", 1, 1, ""), "a bar with nothing said"
    assert status("code\n\n") is None, "a screen with no status line"
    said = {"get: via pyright": "jump", "get: via pyright, 4 declarations": "list", "get: no definition": "no answer",
            "get: via clangd, 2 declarations, no compile commands": "list", "get: via clangd, no compile commands": "jump",
            "pyright exited": "died", "no TypeScript for typescript-language-server": "died",
            "no TypeScript for typescript\u2026": "died", "get: pyright failed": "failed",
            "err: not in the build (//go:build pprof)": "failed",
            "no language server for Go": "no server", "no word": "no word", "deleted": "deleted", "saved": "unread"}
    assert {s: outcome(s) for s in said} == said, "what merl said names the outcome its count file names"
    rows = (">", "src/a.py", "   7  def get(self):", "  19  def get(a, b,", "          c):", "/lib/b.pyi",
            "   3  def get(): ...")
    picker = ("│ tree │13 ┌get: via pyright, 3 declarations (3/3)┐\n"
              + "".join(f"│ tree │{14 + i} │{r:<38}│\n" for i, r in enumerate(rows))
              + "│ tree │21 └" + "─" * 38 + "┘\n│ tree │22   12  not a row\n")
    assert listed(picker) == [("src/a.py", 6), ("src/a.py", 18), ("/lib/b.pyi", 2)], \
        "merl right-aligns a list's line numbers and indents a wrapped line: neither is a file"
    assert listed(picker.replace("│ tree │18 ", "│ 😀ee │18 ")) == listed(picker), \
        "tmux prints a wide character as one: the box is found by its screen column"
    assert listed("no list\n") == []
    files = ("│ tree │  ┌Files (3/90)────────────────────┐\n"
             "│ tree │  │> src/r.rs                      │\n"
             "│ tree │  │src/rust.rs     recently opened │\n"
             "│ tree │  │src/r.rs           file results │\n"
             "│ tree │  │src/razor.rs                    │\n"
             "│ tree │  └────────────────────────────────┘\n")
    assert offered(files, "src/r.rs") == ["src/rust.rs", "src/r.rs", "src/razor.rs"], "the rows of the files picker"
    assert offered(files, "src/r.r") == [], "rows drawn before the whole path is typed are not read"
    long = ("│ tree │13066     exitFullscreen(): Promise<void>;\n"
            "│ tree │13067 ┌Files (2/101)───────────────────┐ requests that the element\n"
            "│ tree │13068 │> src/r.rs                      │ring the screen.\n"
            "│ tree │      │src/rust.rs     recently opened │ previous call.\n"
            "│ tree │13069 │src/r.rs           file results │\n"
            "│ tree │13070 └────────────────────────────────┘ */\n")
    assert offered(long, "src/r.rs") == ["src/rust.rs", "src/r.rs"], \
        "a row ends at the box's border, whatever code a 5-digit gutter and a long line draw beside it (#1768)"
    with tempfile.TemporaryDirectory() as top:
        os.makedirs(os.path.join(top, "src"))
        for name, text in (("r.rs", "fn r() {}\n"), ("b.py", "x\n\ny = get(1)\n"), ("t.go", "\tx := r()\n")):
            with open(os.path.join(top, "src", name), "w") as f:
                f.write(text)
        at = "fn r() {}\nsrc/r.rs  1:4  [code]\n"
        pane = Scripted(files, at)
        assert place(pane, top, ("src/r.rs", 0, 3)) == "" and pane.sent[2:] == [
            ("-N", "1", "Down"), ("Enter",), (":",), ("1",), ("Enter",), ("-N", "3", "Right")], \
            "nucleo ranks src/rust.rs above the typed src/r.rs: the bench goes down to it, then to the line and column"
        first = files.replace("│ tree │  │src/rust.rs     recently opened │\n", "")
        pane = Scripted([first, files, files, files], at)
        assert place(pane, top, ("src/r.rs", 0, 3)) == "" and pane.sent[2] == ("-N", "1", "Down"), \
            "the rows are read once three polls agree"
        pane = Scripted(files.replace("src/r.rs           file", "src/rr.rs          file"))
        assert place(pane, top, ("src/r.rs", 0, 3)) == "the picker did not show the file"
        pane = Scripted(files.replace("src/r.rs", "src/t.go"), "\tx := r()\nsrc/t.go  1:10  [code]  Tab\n")
        assert place(pane, top, ("src/t.go", 0, 6)) == "" and pane.sent[-1] == ("-N", "6", "Right"), \
            "merl draws a tab four wide: the status line counts it so, the cursor moves over it once"
        got = press(Scripted("x\nsrc/t.go  1:10  [code]  Tab  r: via gopls\n"), top)
        assert got["places"] == [[os.path.join(top, "src/t.go"), 0, 6]], "and a jump's column is read back so"
        got = press(Scripted("x\nsrc/t.go  2:10  [code]  Tab  r: via gopls\n"), top, inserted="src/t.go")
        assert got["places"] == [[os.path.join(top, "src/t.go"), 1, 6]], \
            "from the line on disk, one up in a file with a line inserted unsaved at its top"
        got = press(Scripted("x\nnowhere/gone.go  3:5  [code]  r: via gopls\n"), top)
        assert got["places"] == [[os.path.join(top, "nowhere/gone.go"), 2, None]], \
            "a jump to a file the bench cannot read keeps its line and no column"
        got = press(Scripted("x\nsrc/b.py  3:5  [code]  get: via pyright\n"), top)
        assert {k: got[k] for k in ("outcome", "said", "places", "listed")} == {"outcome": "jump", "said": (
            "get: via pyright"), "places": [[os.path.join(top, "src/b.py"), 2, 4]], "listed": None}, \
            "a jump is read off the status line"
        pane = Scripted(picker + "src/b.py  3:5  [code]  get: via pyright, 3 declarations\n")
        got = press(pane, top)
        assert (got["outcome"], got["listed"], len(got["places"]), pane.sent[-1]) == ("list", 3, 3, ("Escape",)), \
            "a list is read off its rows and closed"
        half = "x\nsrc/b.py  3:5  [code]  get: via pyright, 3\n"
        whole = picker + "src/b.py  3:5  [code]  get: via pyright, 3 declarations\n"
        got = press(Scripted([half, whole, whole, whole]), top)
        assert (got["outcome"], got["listed"], len(got["places"])) == ("list", 3, 3), \
            "a status line tmux caught half drawn is read only once it stays the same (#1775)"
        assert press(Scripted(half), top)["outcome"] == "jump", "one that stays so is merl's answer, a jump"
        box = whole.split("\n")
        drawn = lambda n: "\n".join(box[:n]) + "\n" + box[-2] + "\n"
        for first in ([drawn(1), drawn(4), drawn(7)], ["x\n" + box[-2] + "\n"] * 2 + [drawn(1)]):
            got = press(Scripted([*first, whole, whole, whole]), top)
            assert (got["listed"], len(got["places"])) == (3, 3), "a box is read once its title and rows stay the same"
        pane = Scripted([half, whole, whole, whole])
        until = pane.until
        pane.until = lambda done, within: until(lambda s, screen: time.sleep(0.05) or done(s, screen), within)
        begun = time.monotonic()
        assert press(pane, top)["seen_us"] < 0.75 * (time.monotonic() - begun) * 1e6, \
            "the answer is timed at the first of the polls that agree"
        assert pressing(Scripted(), top, [("src/r.rs", 0, 3)], 0, -1) == ([], []), "a cursor after the deadline"
        pane = Scripted("x\nsrc/b.py  3:5  [code]\n", "x\nsrc/b.py  3:5  [code]  get: via pyright\n")
        got = pressed_after(pane, top, ("src/b.py", 3, 5, ""), time.monotonic() - 0.1, 0.3)
        assert got["outcome"] == "jump" and 0.3 <= got["pressed_s"] < 1 and pane.sent == [("d",)], \
            "d is pressed once merl shows the cursor it was started on, at its delay after start"
        assert pressed_after(Scripted("x\nsrc/b.py  1:1  [code]\n"), top, ("src/b.py", 3, 5, ""), 0, 0) == {
            "said": "the status line showed another line"}, "a start that never shows the cursor presses nothing"
        started = []

        @contextlib.contextmanager
        def started_on(job, lang, merl, home, meter, *args):
            started.append(args)
            yield Scripted("\tx := r()\nsrc/t.go  1:10  [code]  Tab\n", "x\nsrc/r.rs  1:4  [code]  r: via gopls\n"), \
                time.monotonic() - 9, None, []

        real, globals()["session"] = session, started_on
        try:
            rows = early({"top": top}, "go", "merl", top, None, [(("src/t.go", 0, 6), [("src/r.rs", 0, 3)])])[0]
        finally:
            globals()["session"] = real
        assert started == [("src/t.go:1:7",)] * len(DELAYS) and [r["outcome"] for r in rows] == ["jump"] * len(
            DELAYS), "merl starts at the tab's one character and is pressed once it shows the cursor four columns on"
        b, r = os.path.join(top, "src", "b.py"), os.path.join(top, "src", "r.rs")
        pane = Scripted("x\nsrc/b.py ●  4:5  [code]\n", "x\nsrc/b.py ●  2:1  [code]  get: via pyright\n",
                        "x\nsrc/b.py  2:1  [code]  reloaded\n", "x\nsrc/b.py  2:1  [code]  reloaded\n")
        at, want, got = inserted(pane, top, ("src/b.py", 2, 4), [("src/b.py", 0, 0, (0, 1))])
        assert (at, want, got["places"], pane.sent[:5]) == (
            ("src/b.py", 3, 4), [("src/b.py", 1, 0, (1, 1))], [[b, 1, 0]],
            [(":",), ("1",), ("Enter", "Enter", "Enter", "Escape"), (":",), ("4",)]), \
            "a line goes in above the file's first and d is pressed on the moved cursor, for the moved place"
        assert open(b).read() == "x\n\ny = get(1)\n" and os.access(b, os.W_OK), "the file is left as it was"
        pane = Scripted("x\nsrc/t.go ●  2:10  [code]  Tab\n", "x\nsrc/t.go ●  2:10  [code]  Tab  r: via gopls\n",
                        "x\nsrc/t.go  2:10  [code]  reloaded\n", "x\nsrc/t.go  2:10  [code]  reloaded\n")
        got = inserted(pane, top, ("src/t.go", 0, 6), [("src/t.go", 0, 6)])[2]
        assert got["places"] == [[os.path.join(top, "src/t.go"), 1, 6]], \
            "a jump merl shows on line 2 of a tab-indented file with a line inserted unsaved reads line 1 on disk"
        pane = Scripted("x\nsrc/b.py ●  4:5  [code]\n", "x\nsrc/b.py ●  2:1  [code]  get: via pyright\n",
                        "x\nsrc/b.py  2:1  [code]  reloaded\n", "x\nsrc/b.py  2:1  [code]  reloaded\n")
        until, pressing_now = pane.until, iter([False, True, False, False])

        def saving(done, within):
            if next(pressing_now):
                os.chmod(b, 0o644)
                with open(b, "w") as f:
                    f.write("\nx\n\ny = get(1)\n")
            return until(done, within)

        pane.until = saving
        assert inserted(pane, top, ("src/b.py", 2, 4), [("src/b.py", 0, 0)])[2] == {
            "said": "merl saved the line, unsaved no more"} and open(b).read() == "x\n\ny = get(1)\n", \
            "a line merl saved after all is no unsaved line, and the file is written back"
        seen, pane = [], Scripted("x\nsrc/r.rs  2:4  [code]  r: via rust-analyzer\n")
        until = pane.until
        pane.until = lambda done, within: seen.append(open(r).read()) or until(done, within)
        at, want, got = rewritten(pane, top, ("src/b.py", 2, 4),
                                  [("src/b.py", 2, 0, (2, 5)), ("src/r.rs", 0, 3, (0, 4))])
        assert (at, want, got["places"], seen) == (
            ("src/b.py", 2, 4), [("src/b.py", 2, 0, (2, 5)), ("src/r.rs", 1, 3, (1, 4))], [[r, 1, 3]],
            ["\nfn r() {}\n"]), "d is pressed while the file it lands in has a line above its first, and only " \
                                "that file's places move"
        assert open(r).read() == "fn r() {}\n", "and is written back after"
        assert target(("a.py", 4, 0), [("a.py", 4, 0, (4, 3)), ("b.py", 1, 4)]) == ("b.py", 1, 4), \
            "the one place merl keeps"
        firsts = [(("a.py", 4, 0), [("b.py", 0, 0)]), (("a.py", 5, 0), [("a.py", 0, 0)])]
        own, other = (("a.py", 6, 0), [("a.py", 2, 4)]), (("a.py", 7, 0), [("b.py", 3, 0)])
        assert editable(firsts + [own, other, (("a.py", 8, 0), [("/lib/c.pyi", 3, 0)])]) == ([own], [other]), \
            "a place on a file's first line may be the file itself, which no line above moves; one outside is not ours"
    with tempfile.TemporaryDirectory() as d:
        main = os.path.join(os.path.realpath(d), "main")
        git = ["git", "-c", "user.name=b", "-c", "user.email=b@b", "-c", "commit.gpgsign=false", "-C", main]
        os.makedirs(main)
        subprocess.run([*git, "init", "-q"], check=True)
        with open(os.path.join(main, "a.py"), "w") as f:
            f.write("x = 1\n")
        subprocess.run([*git, "add", "a.py"], check=True)
        subprocess.run([*git, "commit", "-q", "--no-verify", "-m", "a"], check=True)
        for _ in range(2):
            top = fresh_worktree(main)
        assert top == main + "-worktree" and os.path.isfile(os.path.join(top, ".git")) and open(
            os.path.join(top, "a.py")).read() == "x = 1\n", "a worktree of the project's head, made anew each run"
    tree = subprocess.Popen(["sh", "-c", "sleep 30 & sh -c 'sleep 30; :' & wait"], stderr=subprocess.DEVNULL)
    time.sleep(0.2)
    assert kill_below(tree.pid) == 3 and tree.wait(5) == 0, \
        "every process below merl is killed, a server's own children too, merl is not"
    row = {"file": "a.py", "line": 4, "col": 0, "placed": True, "outcome": "jump"}
    judge = lambda got, want, **more: compare({**row, **more}, got, want)
    assert judge([("b.py", 1, 4)], [("a.py", 4, 0), ("b.py", 1, 4), ("b.py", 1, 9)])[0] == "same", \
        "merl drops an answer that is the cursor itself and a second one on a line"
    word = [("a.py", 4, 0, (4, 3))]
    assert [judge([("a.py", 4, None)], word, col=c)[0] for c in (10, 2, 3)] == [
        "same", "on its own declaration", "on its own declaration"], \
        "a place on the cursor's line is the cursor only when its range covers it, its end included (#1739)"
    assert judge([("b.py", 1, None)], [("b.py", 1, 4)])[0] == "same", "a column the screen cannot give is not compared"
    assert judge([("b.py", 1, 5)], [("b.py", 1, 4)])[1] == "the line, another column"
    assert judge([("b.py", 2, 4)], [("b.py", 1, 4)])[1] == "another line of the file"
    assert judge([("c.py", 1, 4)], [("b.py", 1, 4)])[1] == "another file"
    assert judge([], [("a.py", 4, 0)], outcome="no answer")[0] == "on its own declaration"
    assert judge([], [], outcome="no answer")[0] == "same"
    assert [judge([], [], outcome=o) for o in ("died", "unread, counted as jump")] == [
        ("another outcome", "merl: died"), ("another outcome", "merl: unread, counted as jump")], \
        "where the referee has no answer only merl's no definition is the same"
    assert judge([], [("b.py", 1, 4)], outcome="died") == ("only the referee answers", "merl: died")
    assert judge([("b.py", 1, 4)], [])[0] == "only merl answers"
    assert judge([("b.py", 1, 4)], [("b.py", 1, 4), ("b.py", 5, 0)])[1] == "a jump where the referee has several places"
    two = [("b.py", 1, 4), ("b.py", 5, 0)]
    assert judge([("b.py", 1, None), ("b.py", 5, None)], two, outcome="list", listed=2)[0] == "same"
    assert judge([("b.py", 1, None)], two, outcome="list", listed=2)[0] == "same", "a list longer than the screen"
    assert judge([("b.py", 1, None), ("b.py", 6, None)], two, outcome="list", listed=2)[1] == \
        "a list of other lines of the files"
    assert judge([("b.py", 1, None), ("c.py", 5, None)], two, outcome="list", listed=2)[1] == "a list of other files"
    assert judge([("b.py", 1, None), ("b.py", 5, None)], two, outcome="list", listed=3)[1] == \
        "a list of another length"
    bar = ("a.py", 5, 3, "")
    assert [misplaced(s, bar) for s in (None, ("b.py", 5, 3, ""), ("a.py", 1, 3, ""), ("a.py", 5, 1, ""),
                                        ("a.py", 5, 3, "saved"))] == [
        "no place", "another file", "another line", "another column", "a message"]
    assert judge([("b.py", 1, None), ("b.py", 5, None)], two[:1], outcome="list", listed=2)[1] == \
        "a list where the referee has one place"
    assert [compare({"file": "a.py", "line": 4, "said": s}, [], two)[0] in UNSCORED for s in (
        None, "not played", "the picker did not show the file", OUT_OF_REACH)] == [False, False, False, True], \
        "a cursor merl was not pressed on counts against it, but for the bench's own limit"
    presses = [{"outcome": "jump"}, {"outcome": "no word"}, {"outcome": "list"}]
    rows = [{"outcome": "jump", "server": "pyright", "wait_ms": 12}, {"outcome": "list", "server": "pyright", "wait_ms": 3}]
    assert witnessed(presses, rows) == "" and [p.get("wait_ms") for p in presses] == [12, None, 3], \
        "the count file's rows are the presses in order, but for a press on no word"
    assert witnessed(presses, rows[:1]) == "the count file has 1 rows for 2 presses seen on screen"
    assert witnessed(presses, rows[::-1]) == "the count file names another outcome on 2 of 2 presses"
    assert witnessed([], []) == "merl was pressed on no cursor", "a merl that was never pressed is no witness"
    presses = [{"outcome": "jump"}, {"outcome": "unread"}, {"outcome": "list"}]
    rows = [{"outcome": "jump", "wait_ms": 12}, {"outcome": "jump", "wait_ms": 5}, {"outcome": "list", "wait_ms": 3}]
    assert witnessed(presses, rows) == "" and [(p["outcome"], p["wait_ms"]) for p in presses] == [
        ("jump", 12), ("unread, counted as jump", 5), ("list", 3)], \
        "a press merl counted but the screen did not say keeps its time and what the count file says it did"
    unread = {"file": "a.py", "outcome": "unread", "first": presses[1], "again": {"seen_us": 70000}}
    assert {k: timed(unread)[k] for k in ("outcome", "first_us", "again_us")} == {
        "outcome": "unread, counted as jump", "first_us": 5000, "again_us": 70000}, \
        "a row takes its first press's outcome as the count file names it, and merl's time where it has one"
    presses = [{"outcome": "jump"}, {"outcome": "unread"}, {"outcome": "list"}]
    assert witnessed(presses, rows[::2]) == "" and presses[1] == {"outcome": "unread"}, "one it did not count"
    assert witnessed(presses, rows[:1]) == "the count file has 1 rows for 2 presses seen on screen"
    here = os.path.dirname(os.path.abspath(__file__))
    d_count = open(os.path.join(here, "..", "..", "src", "d_count.rs")).read()
    assert tuple(re.findall(r'Self::\w+ => "([^"]+)",', d_count)) == COUNTED, "the bench counts merl's outcomes"
    head = re.search(r'const HEAD: &str = "(.*)";', d_count)
    with tempfile.TemporaryDirectory() as d:
        for name, columns in (("merl", head.group(1).split("\\t")), ("moved", ["more", *head.group(1).split("\\t")])):
            with open(os.path.join(d, name), "w") as f:
                f.write("\t".join(columns) + "\n" + "\t".join(
                    {"outcome": "jump", "server": "pyright", "wait_ms": "7"}.get(c, "x") for c in columns) + "\n")
            assert counted(os.path.join(d, name)) == [{"outcome": "jump", "server": "pyright", "wait_ms": 7}], \
                f"the count file is read by its header's names ({name})"
    sleeper = subprocess.Popen(["sleep", "30"])
    start = " ".join(subprocess.run(["ps", "-p", str(sleeper.pid), "-o", "lstart="], capture_output=True,
                                    text=True).stdout.split())
    assert outlived({os.getpid(): "Thu Jan  1 00:00:00 1970"}) == [], "a pid now held by another process"
    assert outlived({sleeper.pid: start}) == [sleeper.pid] and sleeper.wait(5) == -9, "a survivor is counted and killed"


class Pane:
    def __init__(self, sock):
        self.sock = sock

    def tmux(self, *args):
        return subprocess.run(["tmux", "-L", self.sock, "-f", "/dev/null", *args], capture_output=True, text=True,
                              check=True).stdout

    def keys(self, *keys):
        self.tmux("send-keys", "-t", "0", *keys)

    def type(self, text):
        self.tmux("send-keys", "-t", "0", "-l", "--", text)

    def screen(self):
        return self.tmux("capture-pane", "-p", "-t", "0")

    def until(self, done, within):
        end = time.monotonic() + within
        while True:
            screen = self.screen()
            if done(status(screen), screen):
                return screen
            if time.monotonic() > end or self.dead():
                return None
            time.sleep(POLL)

    def dead(self):
        return self.tmux("display", "-p", "-t", "0", "#{pane_dead}").strip() == "1"

    def close(self):
        subprocess.run(["tmux", "-L", self.sock, "-f", "/dev/null", "kill-server"], capture_output=True)


def ahead(top, cursor):
    text = source_line(os.path.join(top, cursor[0]), cursor[1])
    before = None if text is None else text.encode()[:cursor[2]].decode(errors="ignore")
    return before if before is not None and placeable(before) and plain(cursor[0]) else None


def place(pane, top, cursor):
    file, line, _ = cursor
    before = ahead(top, cursor)
    if before is None:
        return OUT_OF_REACH
    pane.keys("o")
    pane.type(file)
    seen = []

    def settled(_, screen):
        seen.append(offered(screen, file))
        return file in seen[-1] and seen[-3:] == seen[-1:] * 3

    if not pane.until(settled, 10):
        pane.keys("Escape", "Escape")
        return "the picker did not show the file"
    if seen[-1].index(file):
        pane.keys("-N", str(seen[-1].index(file)), "Down")
    pane.keys("Enter")
    return goto(pane, file, line + 1, before)


def goto(pane, file, line, before):
    want = (file, line, shown(before) + 1, "")
    pane.keys(":")
    pane.type(str(line))
    pane.keys("Enter")
    if before:
        pane.keys("-N", str(len(before)), "Right")
    if pane.until(lambda s, _: s == want, 10):
        return ""
    seen = status(pane.screen())
    pane.keys("Escape", "Escape")
    return "the status line showed " + misplaced(seen, want)


def misplaced(seen, want):
    if not seen:
        return "no place"
    return next((what for i, what in enumerate(("another file", "another line", "another column", "a message"))
                 if seen[i] != want[i]), "the cursor too late")


def press(pane, top, inserted=None):
    begun = time.monotonic()
    pane.keys("d")
    seen = []

    def answered(s, screen):
        seen.append(((s, bool(TITLE.search(screen)), listed(screen)), time.monotonic()))
        return s and s[3] and not s[3].startswith(SEARCHING) and [k for k, _ in seen[-3:]] == [seen[-1][0]] * 3 and (
            outcome(s[3]) != "list" or TITLE.search(screen))

    screen = pane.until(answered, ANSWER_WITHIN)
    took = int(((seen[-3][1] if screen else time.monotonic()) - begun) * 1e6)
    if screen is None:
        return {"outcome": "unread", "said": "no answer on the screen", "seen_us": took, "places": []}
    path, line, col, said = status(screen)
    what, places, rows = outcome(said), [], None
    if what == "jump":
        full = path if os.path.isabs(path) else os.path.join(top, path)
        shift = int(inserted is not None and full == os.path.join(top, inserted))
        text = "" if line - 1 < shift else source_line(full, line - 1 - shift)
        column = None if text is None else next(
            (i for i in range(len(text) + 1) if shown(text[:i]) == col - 1 and placeable(text[:i])), None)
        places = [[full, line - 1, column]]
    elif what == "list":
        rows = int(LISTED.search(said).group(1))
        places = [[f if os.path.isabs(f) else os.path.join(top, f), l, None] for f, l in listed(screen)]
        pane.keys("Escape")
    return {"outcome": what, "said": said, "seen_us": took, "places": places, "listed": rows}


def pressing(pane, top, cursors, begun, deadline):
    rows, presses = [], []
    for file, line, col in cursors:
        if time.monotonic() > deadline:
            break
        row = {"file": file, "line": line, "col": col, "places": []}
        for turn in ("first", "again"):
            why = place(pane, top, (file, line, col)) and place(pane, top, (file, line, col))
            if why:
                row.setdefault("said", why)
                break
            pressed = press(pane, top)
            presses.append(pressed)
            if turn == "first":
                row.update(pressed, placed=True, since_start_us=int((time.monotonic() - begun) * 1e6))
            row[turn] = pressed
        rows.append(row)
    return rows, presses


def timed(row):
    if "first" in row:
        row["outcome"] = row["first"]["outcome"]
    for turn in ("first", "again"):
        wait = row.get(turn, {}).get("wait_ms")
        row[turn + "_us"] = wait * 1000 if wait is not None else row.get(turn, {}).get("seen_us")
    return row


def outlived(below):
    left = []
    for pid, start in below.items():
        now = subprocess.run(["ps", "-p", str(pid), "-o", "lstart="], capture_output=True, text=True).stdout.split()
        if now and " ".join(now) == start:
            left.append(pid)
            try:
                os.kill(pid, 9)
            except OSError:
                pass
    return left


def config(job, lang, home):
    shutil.rmtree(home, ignore_errors=True)
    os.makedirs(os.path.join(home, ".config", "merl"))
    os.makedirs(os.path.join(home, "bin"))
    with open(os.path.join(home, ".config", "merl", "config.toml"), "w") as f:
        f.write(f"language_servers = true\n[servers]\n{lang} = {json.dumps(' '.join(job['cmd']))}\n")
    pbcopy = os.path.join(home, "bin", "pbcopy")
    with open(pbcopy, "w") as f:
        f.write("#!/bin/sh\ncat >/dev/null\n")
    os.chmod(pbcopy, 0o755)
    env = dict(job["env"])
    env.update(HOME=home, PATH=os.path.join(home, "bin") + ":" + env.get("PATH", ""), TERM="xterm-256color",
               COLORTERM="truecolor")
    return env


def serves(merl, env, job):
    done = subprocess.run([merl, "--servers"], cwd=job["top"], env=env, capture_output=True, text=True)
    if done.returncode:
        raise RuntimeError(f"`merl --servers` exited {done.returncode}: {done.stderr.strip()}")
    return job["cmd"][0] in done.stdout.split()


@contextlib.contextmanager
def session(job, lang, merl, home, meter, *args):
    env = config(job, lang, home)
    pane = Pane(f"lspbench{os.getpid()}")
    command = "exec env -i %s %s 2>>%s" % (" ".join(f"{k}={shlex.quote(v)}" for k, v in env.items()),
                                           shlex.join([merl, *args]), shlex.quote(job["log"]))
    begun = time.monotonic()
    meters, left = None, []
    try:
        pane.tmux("start-server", ";", "set", "-g", "remain-on-exit", "on", ";", "set", "-g", "status", "off", ";",
                  "set", "-g", "default-shell", "/bin/sh", ";", "new-session", "-d", "-x", str(SIZE[0]), "-y",
                  str(SIZE[1]), "-c", job["top"], command)
        meters = meter(int(pane.tmux("display", "-p", "-t", "0", "#{pane_pid}")))
        pane.until(lambda _, screen: "┌" in screen, 30)
        yield pane, begun, meters, left
        for _ in range(3):
            pane.keys("Escape")
            pane.keys("q")
            if pane.until(lambda *_: pane.dead(), 5):
                break
    finally:
        if meters:
            meters.stop()
        pane.close()
        time.sleep(1)
        left += outlived(meters.below if meters else {})


def play(job, lang, merl, home, meter, minutes):
    if not serves(merl, config(job, lang, home), job):
        return None
    with session(job, lang, merl, home, meter) as (pane, begun, meters, left):
        rows, presses = pressing(pane, job["top"], job["cursors"], begun, begun + minutes * 60)
    witness = witnessed(presses, counted(os.path.join(home, ".local", "state", "merl", "d.tsv")))
    with open(job["out"], "w") as out:
        for row in rows:
            out.write(json.dumps(timed(row)) + "\n")
    return {"servers_kb": meters.servers, "client_kb": meters.client, "servers": meters.most_servers,
            "witness": witness, "left": len(left)}


def pressed_after(pane, top, at, begun, delay):
    if not pane.until(lambda s, _: s == at, 10):
        return {"said": "the status line showed " + misplaced(status(pane.screen()), at)}
    time.sleep(max(0.0, begun + delay - time.monotonic()))
    pressed_s = time.monotonic() - begun
    return {**press(pane, top), "placed": True, "pressed_s": pressed_s}


def early(job, lang, merl, home, meter, agreed):
    rows, left = [], []
    for delay in DELAYS:
        for (file, line, col), want in agreed[:2]:
            before = ahead(job["top"], (file, line, col))
            at = (file, line + 1, shown(before) + 1, "")
            with session(job, lang, merl, home, meter, f"{file}:{at[1]}:{len(before) + 1}") as (pane, begun, _, gone):
                got = pressed_after(pane, job["top"], at, begun, delay)
            rows.append({"play": f"d {delay} s after start", "file": file, "line": line, "col": col, "want": want,
                         **got})
            left += gone
    return rows, job["top"], left


def moved(places, file):
    return [(f, l + 1, c, *[(e[0] + 1, e[1]) for e in end]) if f == file else (f, l, c, *end)
            for f, l, c, *end in places]


def target(cursor, want):
    return by_merl_s_rule(want, cursor)[0][0]


def reload(pane):
    pane.keys("Escape", "C-r")
    pane.until(lambda s, _: s and "reloaded" in s[3], 5)


def inserted(pane, top, cursor, want):
    file, line, _ = cursor
    path = os.path.join(top, file)
    mode, text = os.stat(path).st_mode, open(path, "rb").read()
    os.chmod(path, 0o444)
    pane.keys(":")
    pane.type("1")
    pane.keys("Enter", "Enter", "Enter", "Escape")
    why = goto(pane, file, line + 2, ahead(top, cursor))
    got = {"said": why} if why else {**press(pane, top, inserted=file), "placed": True}
    reload(pane)
    os.chmod(path, mode)
    reload(pane)
    if open(path, "rb").read() != text:
        got = {"said": "merl saved the line, unsaved no more"}
        with open(path, "wb") as f:
            f.write(text)
    return (file, line + 1, cursor[2]), moved(want, file), got


def rewritten(pane, top, cursor, want):
    there = target(cursor, want)[0]
    path = os.path.join(top, there)
    text = open(path, "rb").read()
    with open(path, "wb") as f:
        f.write(b"\n" + text)
    time.sleep(1)
    got = {**press(pane, top), "placed": True}
    with open(path, "wb") as f:
        f.write(text)
    time.sleep(1)
    return cursor, moved(want, there), got


def editable(agreed):
    movable = [(a, target(*a)) for a in agreed if target(*a)[1]]
    own = [a for a, (file, _, _) in movable if file == a[0][0]][:3]
    return own, [a for a, (file, _, _) in movable if file != a[0][0] and not os.path.isabs(file)][:3]


def edited(job, lang, merl, home, meter, agreed):
    top, rows = job["top"], []
    own, other = editable(agreed)
    edits = [("a line inserted unsaved", inserted, a) for a in own] + [
        ("a file rewritten on disk", rewritten, a) for a in other]
    with session(job, lang, merl, home, meter) as (pane, _, _, left):
        for label, edit, (cursor, want) in edits:
            why = place(pane, top, cursor)
            if not why:
                press(pane, top)
                why = place(pane, top, cursor)
            at, want, got = (cursor, want, {"said": why}) if why else edit(pane, top, cursor, want)
            rows.append({"play": label, "file": at[0], "line": at[1], "col": at[2], "want": want, **got})
    return rows, top, left


def kill_below(pid):
    kids = {}
    for row in subprocess.run(["ps", "-A", "-o", "pid=,ppid=,comm="], capture_output=True,
                              text=True).stdout.strip().split("\n"):
        p, parent, command = row.split(None, 2)
        kids.setdefault(int(parent), []).append((int(p), os.path.basename(command)))
    todo, killed = [pid], []
    while todo:
        for p, command in kids.get(todo.pop(), []):
            todo.append(p)
            if command != "git":
                killed.append(p)
    for p in killed:
        with contextlib.suppress(OSError):
            os.kill(p, 9)
    return len(killed)


def killed(job, lang, merl, home, meter, agreed):
    (cursor, want), top, rows = agreed[0], job["top"], []
    with session(job, lang, merl, home, meter) as (pane, _, meters, left):
        for turn in KILL_TURNS:
            row = {"play": f"server killed: {turn}", "turn": turn, "file": cursor[0], "line": cursor[1],
                   "col": cursor[2], "want": want}
            if turn == KILL_TURNS[1]:
                row["killed"] = kill_below(meters.pid)
                time.sleep(1)
                row["alive"] = not pane.dead()
            why = place(pane, top, cursor)
            rows.append({**row, **({"said": why} if why else {**press(pane, top), "placed": True})})
    return rows, top, left


def fresh_worktree(main):
    top = main + "-worktree"
    shutil.rmtree(top, ignore_errors=True)
    subprocess.run(["git", "-C", main, "worktree", "prune"], check=True)
    subprocess.run(["git", "-C", main, "worktree", "add", "-q", "--detach", top], check=True, capture_output=True)
    return os.path.realpath(top)


def worktree(job, lang, merl, home, meter, agreed):
    top = fresh_worktree(job["top"])
    with session({**job, "top": top}, lang, merl, home, meter) as (pane, begun, _, left):
        rows, _ = pressing(pane, top, [c for c, _ in agreed[:IN_WORKTREE]], begun, begun + 600)
    return [{**r, "play": "a fresh git worktree", "want": want} for r, (_, want) in zip(rows, agreed)], top, left


PLAYS = {"early": early, "edited": edited, "killed": killed, "worktree": worktree}
