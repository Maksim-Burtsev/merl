use super::*;
use TextLine::{Deleted, File};

const REPO: &str = "\
class OrderRepository:
    def get(self, order_id):
        return self.db.get(order_id)

    def get_order_with_items(self, order_id):
        order = self.get(order_id)
        return order
";

const SERVICE: &str = "\
from app.repositories.orders import OrderRepository


class OrderService:
    def __init__(self, repo: OrderRepository):
        self.repo = repo

    def show(self, order_id):
        self.total(order_id)
        return self.repo.get_order_with_items(order_id)

    def total(self, order_id):
        return self.repo.get(order_id)


def fmt(order):
    return str(order)


def show_all(orders):
    return [fmt(o) for o in orders]
";

pub(super) fn orders_review(tag: &str) -> (PathBuf, App) {
    let dir = std::env::temp_dir().join(format!("merl-440-{tag}-{}", std::process::id()));
    drop(std::fs::remove_dir_all(&dir));
    std::fs::create_dir_all(dir.join("app/repositories")).unwrap();
    std::fs::create_dir_all(dir.join("app/services")).unwrap();
    let git = |args: &[&str]| {
        let out = std::process::Command::new("git")
            .arg("-C")
            .arg(&dir)
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}");
    };
    git(&["init", "-q", "-b", "main"]);
    git(&["config", "user.email", "t@t"]);
    git(&["config", "user.name", "t"]);
    let write = |name: &str, text: &str| std::fs::write(dir.join(name), text).unwrap();
    write("app/repositories/orders.py", REPO);
    write("app/services/orders.py", SERVICE);
    write("app/legacy.py", "def get(key):\n    return key\n");
    git(&["add", "."]);
    git(&["commit", "-q", "-m", "base"]);
    git(&["switch", "-q", "-c", "feature"]);
    write(
        "app/repositories/orders.py",
        &REPO
            .lines()
            .take(3)
            .map(|l| format!("{l}\n"))
            .collect::<String>(),
    );
    write(
        "app/services/orders.py",
        &SERVICE
            .replace("        self.total(order_id)\n", "")
            .replace(
                "self.repo.get_order_with_items(order_id)",
                "self.base_repo.get(Order, order_id, load=[\"items\"])",
            )
            .lines()
            .take(12)
            .map(|l| format!("{l}\n"))
            .collect::<String>(),
    );
    write("app/format.py", "def fmt(order):\n    return repr(order)\n");
    std::fs::remove_file(dir.join("app/legacy.py")).unwrap();
    git(&["add", "-A"]);
    git(&["commit", "-q", "-m", "work"]);
    let review = git::Review::open(&dir, None, None).unwrap();
    let (_, files) = crate::tree::build(&dir, false);
    let mut a = App::new(dir.clone(), Tree::default(), files, Buffer::empty(), None);
    a.start_review(review);
    use_roots(&mut a, Kind::Python, &[]);
    (dir, a)
}

pub(super) fn on_deleted(a: &mut App, file: &Path, line: &str, word: &str) {
    a.jump_to(file, 1);
    while !a.line_str().contains(line) || a.deleted.is_none() {
        assert!(a.next_line(a.at()).is_some(), "no deleted `{line}`");
        press(a, KeyCode::Down, KeyModifiers::NONE);
    }
    a.col = a.line_str().find(word).unwrap();
}

fn rows(a: &mut App) -> Vec<String> {
    let p = a.picker.as_mut().expect("a picker");
    p.settle();
    p.window(50)
        .0
        .iter()
        .map(|r| r.item.label.clone())
        .collect()
}

#[test]
fn d_on_a_deleted_call_lands_on_the_deleted_definition() {
    let (dir, mut a) = orders_review("d-deleted");
    let service = dir.join("app/services/orders.py");
    on_deleted(
        &mut a,
        &service,
        "get_order_with_items",
        "get_order_with_items",
    );
    let from = a.at();
    assert_eq!(from, Deleted(8, 1));
    press(&mut a, KeyCode::Char('d'), KeyModifiers::NONE);
    assert_eq!(
        a.buf.path.as_deref(),
        Some(&*dir.join("app/repositories/orders.py"))
    );
    assert_eq!(
        a.at(),
        Deleted(3, 1),
        "the deleted definition, red: {}",
        a.message
    );
    assert_eq!(
        a.line_str(),
        "    def get_order_with_items(self, order_id):"
    );
    assert_eq!(a.line_str().get(a.col..a.col + 3).unwrap(), "get");
    assert_eq!(
        a.message,
        "get_order_with_items \u{2192} OrderRepository.get_order_with_items (via self.repo: \
         OrderRepository)"
    );
    press(&mut a, KeyCode::Char('['), KeyModifiers::NONE);
    assert_eq!(
        (a.buf.path.as_deref(), a.at()),
        (Some(&*service), from),
        "`[` goes back to the call"
    );
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn d_prefers_the_branch_over_a_deleted_namesake() {
    let (dir, mut a) = orders_review("d-branch");
    let repo = dir.join("app/repositories/orders.py");
    a.jump_to(&dir.join("app/services/orders.py"), 12);
    a.col = a.line_str().rfind("get").unwrap();
    press(&mut a, KeyCode::Char('d'), KeyModifiers::NONE);
    assert_eq!(
        (a.buf.path.as_deref(), a.at()),
        (Some(&*repo), File(1)),
        "the branch's `get`, though the deleted `app/legacy.py` declares one too: {}",
        a.message
    );
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn d_on_a_deleted_line_answers_from_the_base() {
    let (dir, mut a) = orders_review("d-base");
    let repo = dir.join("app/repositories/orders.py");
    on_deleted(&mut a, &repo, "order = self.get", "get(");
    press(&mut a, KeyCode::Char('d'), KeyModifiers::NONE);
    assert_eq!(
        (a.at(), a.picker.is_none()),
        (File(1), true),
        "`self.get` on the repository's deleted line: {}",
        a.message
    );
    let service = dir.join("app/services/orders.py");
    on_deleted(&mut a, &service, "[fmt(o)", "fmt");
    press(&mut a, KeyCode::Char('d'), KeyModifiers::NONE);
    assert_eq!(
        (a.buf.path.as_deref(), a.line_str()),
        (Some(&*service), "def fmt(order):"),
        "the call of `fmt` is deleted with it, and the branch's `fmt` in `app/format.py` says \
         `repr`: the answer is the `fmt` the call called: {}",
        a.message
    );
    assert!(a.deleted.is_some());
    on_deleted(&mut a, &service, "self.total", "total");
    press(&mut a, KeyCode::Char('d'), KeyModifiers::NONE);
    assert_eq!(
        (a.buf.path.as_deref(), a.at(), a.line_str()),
        (Some(&*service), File(10), "    def total(self, order_id):"),
        "`self.total` on a deleted line: the method under the block, on its line of the file: {}",
        a.message
    );
    on_deleted(&mut a, &repo, "return order", "order");
    press(&mut a, KeyCode::Char('d'), KeyModifiers::NONE);
    assert_eq!(
        a.at(),
        Deleted(3, 2),
        "`order` is bound by the deleted line above it, in the block deleted with it: {}",
        a.message
    );
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn s_lists_deleted_lines_and_enter_lands_on_one() {
    let (dir, mut a) = orders_review("s-deleted");
    a.jump_to(&dir.join("app/services/orders.py"), 1);
    press(&mut a, KeyCode::Char('s'), KeyModifiers::NONE);
    typed(&mut a, "get_order_with_items");
    a.settle_search();
    assert_eq!(
        rows(&mut a),
        [
            "app/services/orders.py:10: return self.repo.get_order_with_items(order_id)",
            "app/repositories/orders.py:5: def get_order_with_items(self, order_id):",
        ],
        "deleted lines numbered as the base had them"
    );
    assert!(a.picker.as_ref().unwrap().current().unwrap().deleted);
    press(&mut a, KeyCode::Down, KeyModifiers::NONE);
    press(&mut a, KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(
        (a.buf.path.as_deref(), a.at()),
        (
            Some(&*dir.join("app/repositories/orders.py")),
            Deleted(3, 1)
        ),
        "Enter lands on the deleted line"
    );
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn s_keeps_its_row_apart_from_a_deleted_line_of_the_same_number() {
    let (dir, mut a) = orders_review("s-same-number");
    a.jump_to(&dir.join("app/services/orders.py"), 1);
    press(&mut a, KeyCode::Char('s'), KeyModifiers::NONE);
    typed(&mut a, "self");
    a.settle_search();
    let row = "app/services/orders.py:9: ";
    while !a
        .picker
        .as_ref()
        .unwrap()
        .current()
        .unwrap()
        .label
        .starts_with(row)
        || a.picker.as_ref().unwrap().current().unwrap().deleted
    {
        press(&mut a, KeyCode::Down, KeyModifiers::NONE);
    }
    typed(&mut a, ".");
    a.settle_search();
    let cur = a.picker.as_ref().unwrap().current().unwrap();
    assert!(
        cur.label.starts_with(row) && !cur.deleted,
        "the row stays, not the deleted line 9 drawn above it: {}",
        cur.label
    );
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn u_and_capital_d_list_deleted_lines() {
    let (dir, mut a) = orders_review("u-deleted");
    let repo = dir.join("app/repositories/orders.py");
    a.jump_to(&repo, 2);
    a.col = a.line_str().find("get").unwrap();
    press(&mut a, KeyCode::Char('u'), KeyModifiers::NONE);
    let listed = rows(&mut a);
    let has = |row: &str| listed.iter().any(|r| r.contains(row));
    for row in [
        "app/repositories/orders.py:2: def get(self, order_id):",
        "app/repositories/orders.py:6: order = self.get(order_id)",
        "app/services/orders.py:12: return self.repo.get(order_id)",
    ] {
        assert!(has(row), "{row} in {listed:#?}");
    }
    let legacy = listed
        .iter()
        .position(|r| r.contains("app/legacy.py:1: def get(key):"))
        .expect("the deleted declaration");
    let title = &a.picker.as_ref().unwrap().title;
    let declarations: usize = title
        .split_once(": ")
        .and_then(|(_, counts)| counts.split_once(" declaration"))
        .map_or(0, |(n, _)| n.parse().unwrap());
    assert!(legacy < declarations, "{title}: {listed:#?}");
    press(&mut a, KeyCode::Esc, KeyModifiers::NONE);

    on_deleted(
        &mut a,
        &dir.join("app/services/orders.py"),
        "get_order_with_items",
        "get_order_with_items",
    );
    press(&mut a, KeyCode::Char('u'), KeyModifiers::NONE);
    assert_eq!(
        rows(&mut a).len(),
        2,
        "from the deleted call, its uses: both deleted: {}",
        a.message
    );
    press(&mut a, KeyCode::Esc, KeyModifiers::NONE);

    press(&mut a, KeyCode::Char('D'), KeyModifiers::NONE);
    let listed = rows(&mut a);
    assert!(
        listed.iter().any(|r| r.starts_with("get_order_with_items")
            && r.ends_with("app/repositories/orders.py:5")),
        "{listed:#?}"
    );
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn a_deleted_row_carries_a_red_mark() {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    use ratatui::style::Color;
    let (dir, mut a) = orders_review("s-red");
    a.show_tree = false;
    a.jump_to(&dir.join("app/services/orders.py"), 1);
    press(&mut a, KeyCode::Char('s'), KeyModifiers::NONE);
    typed(&mut a, "self.total");
    a.settle_search();
    a.picker.as_mut().unwrap().settle();
    let theme = crate::theme::load(crate::theme::DEFAULT).unwrap();
    let mut t = Terminal::new(TestBackend::new(90, 12)).unwrap();
    t.draw(|f| crate::ui::draw(f, &mut a, &theme)).unwrap();
    let buf = t.backend().buffer();
    let label = "  9  self.total(order_id)";
    let (x, y) = (0..buf.area.height)
        .find_map(|y| {
            let text: String = (0..buf.area.width).map(|x| buf[(x, y)].symbol()).collect();
            let at = text.find(label)?;
            Some((
                u16::try_from(text.get(..at).unwrap().chars().count()).unwrap(),
                y,
            ))
        })
        .expect("the deleted row");
    assert_eq!(
        (buf[(x - 1, y)].symbol(), buf[(x - 1, y)].fg),
        ("\u{258e}", Color::Red),
        "the gutter's mark, red"
    );
    assert_eq!(buf[(x, y)].bg, theme.selection, "selected");
    drop(std::fs::remove_dir_all(dir));
}

const LOADS: &str = "\
class Repo:
    def load(self, key):
        row = self.db.get(key)
        if row is None:
            raise KeyError(key)
        return row

    def fetch(self, key):
        return self.db.fetch(key)
";

const SERVES: &str = "\
from app.repo import Repo


class Service:
    def __init__(self, repo: Repo):
        self.repo = repo

    def show(self, key):
        return self.repo.load(key)

    def list(self, key):
        return self.repo.fetch(key)
";

fn moves_review(tag: &str) -> (PathBuf, App) {
    let dir = std::env::temp_dir().join(format!("merl-440-{tag}-{}", std::process::id()));
    drop(std::fs::remove_dir_all(&dir));
    std::fs::create_dir_all(dir.join("app")).unwrap();
    let git = |args: &[&str]| {
        let out = std::process::Command::new("git")
            .arg("-C")
            .arg(&dir)
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}");
    };
    git(&["init", "-q", "-b", "main"]);
    git(&["config", "user.email", "t@t"]);
    git(&["config", "user.name", "t"]);
    let write = |name: &str, text: &str| std::fs::write(dir.join(name), text).unwrap();
    write("app/repo.py", LOADS);
    write("app/service.py", SERVES);
    git(&["add", "."]);
    git(&["commit", "-q", "-m", "base"]);
    git(&["switch", "-q", "-c", "feature"]);
    write(
        "app/loading.py",
        "class Loading:\n    def load(self, key):\n        row = self.db.get(key)\n        \
         if row is None:\n            raise KeyError(key)\n        return row\n",
    );
    write(
        "app/repo.py",
        "from app.loading import Loading\n\n\nclass Repo(Loading):\n    pass\n",
    );
    write(
        "app/cache.py",
        "class Cache:\n    def fetch(self, key):\n        return None\n",
    );
    write(
        "app/service.py",
        &SERVES
            .replace("self.repo.load(key)", "self.repo.load(key) or {}")
            .replace("self.repo.fetch(key)", "self.repo.db.fetch(key)"),
    );
    git(&["add", "-A"]);
    git(&["commit", "-q", "-m", "work"]);
    let review = git::Review::open(&dir, None, None).unwrap();
    let (_, files) = crate::tree::build(&dir, false);
    let mut a = App::new(dir.clone(), Tree::default(), files, Buffer::empty(), None);
    a.start_review(review);
    use_roots(&mut a, Kind::Python, &[]);
    (dir, a)
}

#[test]
fn d_on_a_deleted_call_follows_a_move_and_skips_a_namesake() {
    let (dir, mut a) = moves_review("d-moves");
    let service = dir.join("app/service.py");
    on_deleted(&mut a, &service, "self.repo.load", "load");
    press(&mut a, KeyCode::Char('d'), KeyModifiers::NONE);
    assert_eq!(
        (a.buf.path.as_deref(), a.at()),
        (Some(&*dir.join("app/loading.py")), File(1)),
        "a method moved unchanged opens on its live copy: {}",
        a.message
    );
    on_deleted(&mut a, &service, "self.repo.fetch", "fetch");
    press(&mut a, KeyCode::Char('d'), KeyModifiers::NONE);
    assert_eq!(
        a.buf.path.as_deref(),
        Some(&*dir.join("app/repo.py")),
        "a deleted method opens on its red line, not on the branch's namesake: {}",
        a.message
    );
    assert_eq!(a.line_str(), "    def fetch(self, key):");
    assert!(a.deleted.is_some());
    drop(std::fs::remove_dir_all(dir));
}

fn repo_review(
    tag: &str,
    base: &[(&str, &str)],
    branch: &[(&str, Option<&str>)],
) -> (PathBuf, App) {
    let dir = std::env::temp_dir().join(format!("merl-440-{tag}-{}", std::process::id()));
    drop(std::fs::remove_dir_all(&dir));
    std::fs::create_dir_all(&dir).unwrap();
    let git = |args: &[&str]| {
        let out = std::process::Command::new("git")
            .arg("-C")
            .arg(&dir)
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}");
    };
    git(&["init", "-q", "-b", "main"]);
    git(&["config", "user.email", "t@t"]);
    git(&["config", "user.name", "t"]);
    let write = |name: &str, text: &str| {
        let p = dir.join(name);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    };
    for (name, text) in base {
        write(name, text);
    }
    git(&["add", "."]);
    git(&["commit", "-q", "-m", "base"]);
    git(&["switch", "-q", "-c", "feature"]);
    for (name, text) in branch {
        match text {
            Some(text) => write(name, text),
            None => std::fs::remove_file(dir.join(name)).unwrap(),
        }
    }
    git(&["add", "-A"]);
    git(&["commit", "-q", "-m", "work"]);
    let review = git::Review::open(&dir, None, None).unwrap();
    let (_, files) = crate::tree::build(&dir, false);
    let mut a = App::new(dir.clone(), Tree::default(), files, Buffer::empty(), None);
    a.start_review(review);
    use_roots(&mut a, Kind::Python, &[]);
    (dir, a)
}

#[test]
fn d_on_a_deleted_markdown_link_follows_it() {
    let (dir, mut a) = repo_review(
        "d-md",
        &[
            (
                "README.md",
                "# T\n\nSee [guide](docs/guide.md) here.\n\nEnd.\n",
            ),
            ("docs/guide.md", "# Guide\n\ntext\n"),
        ],
        &[("README.md", Some("# T\n\nNothing.\n\nEnd.\n"))],
    );
    on_deleted(&mut a, &dir.join("README.md"), "See", "docs/guide");
    press(&mut a, KeyCode::Char('d'), KeyModifiers::NONE);
    assert_eq!(
        a.buf.path.as_deref(),
        Some(&*dir.join("docs/guide.md")),
        "follows the link, as on any line: {}",
        a.message
    );
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn a_rule_that_answers_none_keeps_it_in_a_review() {
    let timer = "class Timer\n{\n    public void Delay(int ms)\n    {\n    }\n}\n";
    let run = "class Run\n{\n    void Go()\n    {\n        Task.Delay(5);\n    }\n}\n";
    let (dir, mut a) = repo_review(
        "d-cs-none",
        &[("Timer.cs", timer), ("Run.cs", run)],
        &[("Timer.cs", Some("class Timer\n{\n}\n"))],
    );
    use_roots(&mut a, Kind::CSharp, &[]);
    a.jump_to(&dir.join("Run.cs"), 5);
    a.col = a.line_str().find("Delay").unwrap();
    press(&mut a, KeyCode::Char('d'), KeyModifiers::NONE);
    assert_eq!(
        (a.buf.path.as_deref(), a.message.as_str()),
        (Some(&*dir.join("Run.cs")), "no definition for Delay"),
        "`Task.Delay` is outside the project, not the `Timer.Delay` the branch deleted"
    );
    drop(std::fs::remove_dir_all(dir));
}

fn cs_review_d(
    tag: &str,
    base: &[(&str, &str)],
    branch: (&str, Option<&str>),
    at: (&str, usize, &str),
) -> (PathBuf, App) {
    let (dir, mut a) = repo_review(tag, base, &[branch]);
    use_roots(&mut a, Kind::CSharp, &[]);
    let (file, line, word) = at;
    a.jump_to(&dir.join(file), line);
    a.col = a.line_str().find(word).unwrap();
    press(&mut a, KeyCode::Char('d'), KeyModifiers::NONE);
    (dir, a)
}

fn cs_deleted_d(
    tag: &str,
    base: &[(&str, &str)],
    branch: (&str, Option<&str>),
    at: (&str, usize, &str),
) {
    let (dir, a) = cs_review_d(tag, base, branch, at);
    let ((deleted, _), (file, _, word)) = (branch, at);
    assert_eq!(
        (a.buf.path.as_deref(), a.message.as_str()),
        (
            Some(&*dir.join(file)),
            &*format!("no definition for {word}")
        ),
        "the namesake {deleted} lost is one the rules of #349 and #360 drop"
    );
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn a_deleted_property_is_no_type_in_a_type_position() {
    let order = "class Order\n{\n    public Task Task { get; set; }\n}\n";
    let run = "using static System.Math;\nclass Run\n{\n    Task Go()\n    {\n        return null;\n    }\n}\n";
    cs_deleted_d(
        "d-cs-type",
        &[("Order.cs", order), ("Run.cs", run)],
        ("Order.cs", Some("class Order\n{\n}\n")),
        ("Run.cs", 4, "Task"),
    );
}

#[test]
fn a_deleted_overload_that_cannot_take_the_call_is_dropped() {
    let go = "    bool Go(Run x)\n    {\n        return Same(x, x);\n    }\n}\n";
    let same = "    bool Same(Run other)\n    {\n        return true;\n    }\n\n";
    cs_deleted_d(
        "d-cs-arity",
        &[("Run.cs", &format!("class Run\n{{\n{same}{go}"))],
        ("Run.cs", Some(&format!("class Run\n{{\n{go}"))),
        ("Run.cs", 5, "Same"),
    );
}

#[test]
fn a_deleted_namesake_in_an_unseen_project_is_dropped() {
    let project = "<Project Sdk=\"Microsoft.NET.Sdk\"></Project>\n";
    let helper = "static class Helper\n{\n    public static int Twice(int x) => x * 2;\n}\n";
    let page = "using static System.Math;\nclass Page\n{\n    int Go()\n    {\n        return Twice(1);\n    }\n}\n";
    cs_deleted_d(
        "d-cs-sight",
        &[
            ("Api/Api.csproj", project),
            ("Api/Helper.cs", helper),
            ("App/App.csproj", project),
            ("App/Page.cs", page),
        ],
        ("Api/Helper.cs", Some("static class Helper\n{\n}\n")),
        ("App/Page.cs", 6, "Twice"),
    );
}

#[test]
fn a_deleted_member_of_a_class_outside_the_walk_is_dropped() {
    let helper = "static class Helper\n{\n    public static int Twice(int x) => x * 2;\n}\n";
    let page = "class Page\n{\n    int Go()\n    {\n        return Twice(1);\n    }\n}\n";
    cs_deleted_d(
        "d-cs-walk",
        &[("Helper.cs", helper), ("Page.cs", page)],
        ("Helper.cs", None),
        ("Page.cs", 5, "Twice"),
    );
}

#[test]
fn a_deleted_private_member_of_another_class_is_dropped() {
    let helper = "static class Helper\n{\n    static int Twice(int x) => x * 2;\n}\n";
    let page = "using static System.Math;\nclass Page\n{\n    int Go()\n    {\n        return Twice(1);\n    }\n}\n";
    cs_deleted_d(
        "d-cs-private",
        &[("Helper.cs", helper), ("Page.cs", page)],
        ("Helper.cs", Some("static class Helper\n{\n}\n")),
        ("Page.cs", 6, "Twice"),
    );
}

#[test]
fn a_deleted_constructor_folds_into_its_deleted_class() {
    let widget = "class Widget\n{\n    public Widget()\n    {\n    }\n\n    public static int Make() => 1;\n}\n";
    let page = "using static System.Math;\nclass Page\n{\n    int Go()\n    {\n        return Widget.Make();\n    }\n}\n";
    let (dir, a) = cs_review_d(
        "d-cs-fold",
        &[("Widget.cs", widget), ("Page.cs", page)],
        ("Widget.cs", None),
        ("Page.cs", 6, "Widget"),
    );
    assert_eq!(
        (a.buf.path.as_deref(), a.line_str(), a.picker.is_none()),
        (Some(&*dir.join("Widget.cs")), "class Widget", true),
        "one jump to the deleted class, its constructor folded in: {}",
        a.message
    );
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn a_deleted_local_of_the_cursors_method_is_kept_when_lines_above_moved() {
    let go = "    int Go()\n    {\n        int total = 0;\n        return total;\n    }\n}\n";
    let (dir, a) = cs_review_d(
        "d-cs-local",
        &[(
            "Run.cs",
            &format!("class Run\n{{\n    void Old()\n    {{\n    }}\n\n{go}"),
        )],
        (
            "Run.cs",
            Some(&format!(
                "class Run\n{{\n{}",
                go.replace("        int total = 0;\n", "")
            )),
        ),
        ("Run.cs", 5, "total"),
    );
    assert_eq!(
        (a.line_str(), a.deleted.is_some()),
        ("        int total = 0;", true),
        "the deleted declaration, as master offered it: {}",
        a.message
    );
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn d_from_a_branch_line_opens_a_deleted_definition_when_the_branch_has_none() {
    let (dir, mut a) = repo_review(
        "d-fallback",
        &[
            ("lib.py", "def legacy_total(x):\n    return x\n"),
            ("main.py", "def run():\n    return 1\n"),
        ],
        &[
            ("lib.py", Some("X = 1\n")),
            ("main.py", Some("def run():\n    return legacy_total(1)\n")),
        ],
    );
    a.jump_to(&dir.join("main.py"), 2);
    a.col = a.line_str().find("legacy_total").unwrap();
    press(&mut a, KeyCode::Char('d'), KeyModifiers::NONE);
    assert_eq!(
        a.buf.path.as_deref(),
        Some(&*dir.join("lib.py")),
        "only the branch's deleted code declares it: {}",
        a.message
    );
    assert_eq!(a.line_str(), "def legacy_total(x):");
    assert!(a.deleted.is_some());
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn d_from_a_deleted_line_saves_unsaved_edits_first() {
    let (dir, mut a) = orders_review("d-unsaved");
    let service = dir.join("app/services/orders.py");
    on_deleted(&mut a, &service, "self.total(order_id)", "total");
    let total = a
        .buf
        .lines
        .iter()
        .position(|l| l.contains("def total"))
        .unwrap();
    a.buf.lines.insert(total, String::new());
    a.dirty = true;
    press(&mut a, KeyCode::Char('d'), KeyModifiers::NONE);
    assert_eq!(
        a.line_str(),
        "    def total(self, order_id):",
        "saved first, on the line the definition is on now: {}",
        a.message
    );
    assert!(!a.dirty);

    on_deleted(
        &mut a,
        &service,
        "get_order_with_items",
        "get_order_with_items",
    );
    let from = a.at();
    (a.dirty, a.conflict) = (true, true);
    press(&mut a, KeyCode::Char('d'), KeyModifiers::NONE);
    assert_eq!(
        (a.buf.path.as_deref(), a.at()),
        (Some(&*service), from),
        "edits that cannot be saved: the cursor stays"
    );
    assert!(
        !a.message.contains('\u{2192}'),
        "no resolution: {}",
        a.message
    );
    (a.dirty, a.conflict) = (false, false);
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn each_worktree_keeps_its_own_base_and_an_edit_leaves_it_alone() {
    let (dir, a) = repo_review(
        "base-tree",
        &[
            ("svc.py", "X = 1\n"),
            ("keep.py", "def keep():\n    pass\n"),
        ],
        &[("svc.py", Some("X = 2\n"))],
    );
    let base = a.review.as_ref().unwrap().base_tree(&dir).unwrap();
    std::fs::write(dir.join("keep.py"), "def edited():\n    pass\n").unwrap();
    assert_eq!(
        std::fs::read_to_string(base.join("keep.py")).unwrap(),
        "def keep():\n    pass\n",
        "a file the branch left alone is a copy: an edit in place does not reach the base"
    );
    assert_eq!(
        std::fs::read_to_string(base.join("svc.py")).unwrap(),
        "X = 1\n"
    );
    let wt = dir.with_extension("wt");
    drop(std::fs::remove_dir_all(&wt));
    let git = |at: &Path, args: &[&str]| {
        let out = std::process::Command::new("git")
            .arg("-C")
            .arg(at)
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}");
    };
    git(
        &dir,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "other",
            wt.to_str().unwrap(),
            "main",
        ],
    );
    std::fs::write(wt.join("svc.py"), "X = 3\n").unwrap();
    git(&wt, &["commit", "-qam", "base 2"]);
    git(&wt, &["branch", "base2"]);
    std::fs::write(wt.join("svc.py"), "X = 4\n").unwrap();
    git(&wt, &["commit", "-qam", "other"]);
    let other = git::Review::open(&wt, None, Some("base2")).unwrap();
    assert_ne!(
        other.merge_base,
        a.review.as_ref().unwrap().merge_base,
        "another merge base: a commit of its own under the other branch"
    );
    let theirs = other.base_tree(&wt).unwrap();
    assert!(
        base.join("keep.py").exists() && theirs.join("svc.py").exists(),
        "another worktree's review does not remove this one's base"
    );
    drop(std::fs::remove_dir_all(&wt));
    drop(std::fs::remove_dir_all(dir));
}

const HELPER: &str = "def helper(x):\n    y = x + 1\n    return y\n";

#[test]
fn d_follows_a_move_into_a_spaced_name_past_the_next_deleted_function() {
    let (dir, mut a) = repo_review(
        "d-move-space",
        &[
            ("svc.py", &format!("{HELPER}def other():\n    return 0\n")),
            (
                "main.py",
                "from svc import helper\n\n\ndef run():\n    helper(1)\n    return 2\n",
            ),
        ],
        &[
            ("svc.py", Some("X = 1\n")),
            ("main.py", Some("def run():\n    return 2\n")),
            ("my mod.py", Some(HELPER)),
        ],
    );
    on_deleted(&mut a, &dir.join("main.py"), "helper(1)", "helper");
    press(&mut a, KeyCode::Char('d'), KeyModifiers::NONE);
    assert_eq!(
        (a.buf.path.as_deref(), a.at()),
        (Some(&*dir.join("my mod.py")), File(0)),
        "the live copy, past the function deleted under it: {}",
        a.message
    );
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn a_two_line_block_is_no_move() {
    let short = "def helper(x):\n    return x\n";
    let (dir, mut a) = repo_review(
        "d-move-short",
        &[
            ("svc.py", short),
            (
                "main.py",
                "from svc import helper\n\n\ndef run():\n    helper(1)\n    return 2\n",
            ),
        ],
        &[
            ("svc.py", Some("X = 1\n")),
            ("main.py", Some("def run():\n    return 2\n")),
            ("other.py", Some(short)),
        ],
    );
    on_deleted(&mut a, &dir.join("main.py"), "helper(1)", "helper");
    press(&mut a, KeyCode::Char('d'), KeyModifiers::NONE);
    assert_eq!(
        a.buf.path.as_deref(),
        Some(&*dir.join("svc.py")),
        "two lines alike are no move: {}",
        a.message
    );
    assert!(a.deleted.is_some());
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn a_moved_definition_counts_its_closing_line() {
    let helper = "def helper(x)\n  x\nend\n";
    let (dir, mut a) = repo_review(
        "d-move-closer",
        &[
            ("svc.rb", helper),
            ("main.rb", "def run\n  helper(1)\n  2\nend\n"),
        ],
        &[
            ("svc.rb", Some("X = 1\n")),
            ("main.rb", Some("def run\n  2\nend\n")),
            ("other.rb", Some(helper)),
        ],
    );
    on_deleted(&mut a, &dir.join("main.rb"), "helper(1)", "helper");
    press(&mut a, KeyCode::Char('d'), KeyModifiers::NONE);
    assert_eq!(
        (a.buf.path.as_deref(), a.line, a.deleted),
        (Some(&*dir.join("other.rb")), 0, None),
        "two lines and an `end` are a move: {}",
        a.message
    );
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn a_deleted_string_declares_nothing() {
    let (dir, mut a) = repo_review(
        "d-deleted-string",
        &[
            ("svc.py", "DOC = \"\"\"\ndef helper(x):\n\"\"\"\n"),
            ("main.py", "def run():\n    helper(1)\n"),
        ],
        &[("svc.py", Some("X = 1\n"))],
    );
    a.jump_to(&dir.join("main.py"), 2);
    a.col = a.line_str().find("helper").unwrap();
    press(&mut a, KeyCode::Char('d'), KeyModifiers::NONE);
    assert_eq!(
        (a.buf.path.as_deref(), a.line),
        (Some(&*dir.join("main.py")), 1),
        "{}",
        a.message
    );
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn a_deleted_declaration_is_masked_by_the_base_not_the_branch() {
    let (dir, mut a) = repo_review(
        "d-deleted-mask",
        &[
            ("svc.py", "X = 1\ndef helper(x):\n    return x\n"),
            ("main.py", "def run():\n    helper(1)\n"),
        ],
        &[("svc.py", Some("\"\"\"\ndoc\n\"\"\"\n"))],
    );
    a.jump_to(&dir.join("main.py"), 2);
    a.col = a.line_str().find("helper").unwrap();
    press(&mut a, KeyCode::Char('d'), KeyModifiers::NONE);
    assert_eq!(
        (a.buf.path.as_deref(), a.line_str(), a.deleted.is_some()),
        (Some(&*dir.join("svc.py")), "def helper(x):", true),
        "the branch's line 2 is inside a string, the base's is the deleted `def`: {}",
        a.message
    );
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn a_deleted_ts_head_over_several_lines_is_read_from_the_base() {
    for (tag, base, now, call, head) in [
        (
            "method",
            "export class Svc {\n  helper(\n    x: number,\n  ): number {\n    return x;\n  }\n}\n",
            "export function run() {\n  go(\n    1,\n  );\n}\n",
            "export const a = new Svc().helper(1);\n",
            "  helper(",
        ),
        (
            "generic",
            "export function helper<\n  T,\n>(x: T): T {\n  return x;\n}\n",
            "export const z = 1;\n",
            "export const a = helper(1);\n",
            "export function helper<",
        ),
    ] {
        let (dir, mut a) = repo_review(
            &format!("d-deleted-ts-{tag}"),
            &[("svc.ts", base), ("main.ts", "export const a = 1;\n")],
            &[("svc.ts", Some(now)), ("main.ts", Some(call))],
        );
        use_roots(&mut a, Kind::TsJs, &[]);
        a.jump_to(&dir.join("main.ts"), 1);
        a.col = a.line_str().find("helper").unwrap();
        press(&mut a, KeyCode::Char('d'), KeyModifiers::NONE);
        assert_eq!(
            (a.buf.path.as_deref(), a.line_str(), a.deleted.is_some()),
            (Some(&*dir.join("svc.ts")), head, true),
            "{tag}: the head's next lines are the base's, not the branch's: {}",
            a.message
        );
        drop(std::fs::remove_dir_all(dir));
    }
}

#[test]
fn a_deleted_ts_call_over_several_lines_is_no_definition() {
    let (dir, mut a) = repo_review(
        "d-deleted-ts-call",
        &[
            (
                "svc.ts",
                "export function run() {\n  helper(\n    1,\n  );\n}\n",
            ),
            ("main.ts", "export const a = 1;\n"),
        ],
        &[
            (
                "svc.ts",
                Some(
                    "export class Svc {\n  go(\n    x: number,\n  ): number {\n    return x;\n  }\n}\n",
                ),
            ),
            ("main.ts", Some("export const a = helper(1);\n")),
        ],
    );
    use_roots(&mut a, Kind::TsJs, &[]);
    a.jump_to(&dir.join("main.ts"), 1);
    a.col = a.line_str().find("helper").unwrap();
    press(&mut a, KeyCode::Char('d'), KeyModifiers::NONE);
    assert_eq!(
        (a.buf.path.as_deref(), a.message.as_str()),
        (Some(&*dir.join("main.ts")), "no definition for helper"),
        "the base's `);` closes a call, whatever the branch has at that line"
    );
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn deleted_ts_overloads_are_told_apart_by_the_base() {
    let (dir, mut a) = repo_review(
        "d-deleted-ts-overloads",
        &[
            (
                "svc.ts",
                "export function helper(x: string): string;\nexport function helper(x: number, y: number): number;\nexport function helper(x: unknown, y?: number): unknown {\n  return x;\n}\n",
            ),
            ("main.ts", "export const a = 1;\n"),
        ],
        &[
            ("svc.ts", Some("export const z = 1;\n")),
            ("main.ts", Some("export const a = helper(1, 2);\n")),
        ],
    );
    use_roots(&mut a, Kind::TsJs, &[]);
    a.jump_to(&dir.join("main.ts"), 1);
    a.col = a.line_str().find("helper").unwrap();
    press(&mut a, KeyCode::Char('d'), KeyModifiers::NONE);
    assert_eq!(
        (
            a.buf.path.as_deref(),
            a.line_str(),
            a.deleted.is_some(),
            a.picker.is_some()
        ),
        (
            Some(&*dir.join("svc.ts")),
            "export function helper(x: number, y: number): number;",
            true,
            false
        ),
        "the overloads' signatures are the base's lines: {}",
        a.message
    );
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn d_on_a_deleted_files_line_answers_from_the_base() {
    let (dir, mut a) = moves_review("d-deleted-file");
    let old = "from app.repo import Repo\n\n\ndef use(r: Repo):\n    return r.fetch(1)\n";
    std::fs::write(dir.join("app/old.py"), old).unwrap();
    let git = |args: &[&str]| {
        let out = std::process::Command::new("git")
            .arg("-C")
            .arg(&dir)
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}");
    };
    git(&["switch", "-q", "main"]);
    std::fs::write(dir.join("app/old.py"), old).unwrap();
    git(&["add", "."]);
    git(&["commit", "-q", "-m", "old"]);
    git(&["switch", "-q", "feature"]);
    git(&["rebase", "-q", "main"]);
    git(&["rm", "-q", "app/old.py"]);
    git(&["commit", "-q", "-m", "drop old"]);
    let review = git::Review::open(&dir, None, None).unwrap();
    a.start_review(review);
    a.jump_to(&dir.join("app/old.py"), 5);
    a.col = a.line_str().find("fetch").unwrap();
    press(&mut a, KeyCode::Char('d'), KeyModifiers::NONE);
    assert_eq!(
        a.buf.path.as_deref(),
        Some(&*dir.join("app/repo.py")),
        "the base's deleted `Repo.fetch`, not the branch's `Cache.fetch`: {}",
        a.message
    );
    assert_eq!(a.line_str(), "    def fetch(self, key):");
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn d_in_a_renamed_file_reads_the_old_name_and_counts_lines_past_the_last_hunk() {
    let lib =
        "import os\nimport sys\n\n\ndef a():\n    return 1\n\n\ndef target():\n    return 2\n";
    let (dir, mut a) = repo_review(
        "d-rename",
        &[
            ("lib.py", lib),
            (
                "run.py",
                "from lib import target\n\n\ndef run():\n    return target()\n",
            ),
        ],
        &[
            ("lib.py", Some(&lib.replace("import sys\n", ""))),
            ("run.py", None),
            (
                "start.py",
                Some("from lib import target\n\n\ndef run():\n    return 0\n"),
            ),
        ],
    );
    let file = a
        .review
        .as_ref()
        .unwrap()
        .file(Path::new("start.py"))
        .cloned();
    assert_eq!(file.and_then(|f| f.old), Some(PathBuf::from("run.py")));
    on_deleted(&mut a, &dir.join("start.py"), "target()", "target");
    press(&mut a, KeyCode::Char('d'), KeyModifiers::NONE);
    assert_eq!(
        (a.buf.path.as_deref(), a.at()),
        (Some(&*dir.join("lib.py")), File(7)),
        "below the file's last hunk, on its line now: {}",
        a.message
    );
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn a_base_picker_keeps_its_title_and_marks_its_deleted_row() {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    use ratatui::style::Color;
    let (dir, mut a) = repo_review(
        "d-picker",
        &[
            ("a.py", "class A:\n    def run(self):\n        return 1\n"),
            ("b.py", "class B:\n    def run(self):\n        return 2\n"),
            ("main.py", "def go(x):\n    return x.run()\n"),
        ],
        &[
            ("a.py", Some("class A:\n    pass\n")),
            ("main.py", Some("def go(x):\n    return x\n")),
        ],
    );
    on_deleted(&mut a, &dir.join("main.py"), "x.run()", "run");
    press(&mut a, KeyCode::Char('d'), KeyModifiers::NONE);
    let p = a.picker.as_mut().expect("a picker");
    p.settle();
    assert_eq!(p.title, "run: by name, 2 declarations");
    let rows: Vec<(String, bool)> = (p.window(9).0.iter())
        .map(|r| (r.item.label.clone(), r.item.deleted))
        .collect();
    assert!(
        rows.contains(&("A  a.py:2: def run(self):".into(), true)),
        "{rows:#?}"
    );
    assert!(
        rows.contains(&("B  b.py:2: def run(self):".into(), false)),
        "{rows:#?}"
    );
    a.show_tree = false;
    let theme = crate::theme::load(crate::theme::DEFAULT).unwrap();
    let mut t = Terminal::new(TestBackend::new(90, 12)).unwrap();
    t.draw(|f| crate::ui::draw(f, &mut a, &theme)).unwrap();
    let buf = t.backend().buffer();
    let find = |class: &str| {
        (0..buf.area.height)
            .find_map(|y| {
                let text: String = (0..buf.area.width).map(|x| buf[(x, y)].symbol()).collect();
                let tail = text.trim_end().trim_end_matches('\u{2502}').trim_end();
                let at = text
                    .find("  2  def run")
                    .filter(|_| tail.ends_with(class))?;
                Some((
                    u16::try_from(text.get(..at).unwrap().chars().count()).unwrap(),
                    y,
                ))
            })
            .unwrap_or_else(|| panic!("no row of{class}"))
    };
    let (xa, ya) = find(" A");
    let (xb, yb) = find(" B");
    assert_eq!(
        (buf[(xa - 1, ya)].symbol(), buf[(xa - 1, ya)].fg),
        ("\u{258e}", Color::Red),
        "the deleted row's red mark"
    );
    assert_eq!(buf[(xb - 1, yb)].symbol(), " ");
    let def = |x: u16, y: u16| {
        let row: String = (x..buf.area.width).map(|x| buf[(x, y)].symbol()).collect();
        buf[(x + u16::try_from(row.find("def").unwrap()).unwrap(), y)].fg
    };
    assert_eq!(
        def(xa, ya),
        def(xb, yb),
        "`def` of the deleted row is coloured as `def` of the other"
    );
    assert_ne!(def(xa, ya), buf[(xa, ya)].fg);
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn s_from_a_deleted_line_to_a_live_namesake_misses_no_d() {
    let (dir, mut a) = moves_review("missed-base");
    on_deleted(
        &mut a,
        &dir.join("app/service.py"),
        "self.repo.fetch",
        "fetch",
    );
    press(&mut a, KeyCode::Char('s'), KeyModifiers::NONE);
    typed(&mut a, "fetch");
    a.settle_search();
    while !a
        .picker
        .as_ref()
        .unwrap()
        .current()
        .unwrap()
        .label
        .starts_with("app/cache.py")
    {
        press(&mut a, KeyCode::Down, KeyModifiers::NONE);
    }
    press(&mut a, KeyCode::Enter, KeyModifiers::NONE);
    a.settle_search();
    assert_eq!(a.buf.path.as_deref(), Some(&*dir.join("app/cache.py")));
    assert!(
        !a.missed.contains_key("d"),
        "`d` would have gone to the deleted `Repo.fetch`: {:?}",
        a.missed
    );
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn d_finds_a_definition_deleted_from_a_component() {
    for (lib, base, now) in [
        (
            "Lib.svelte",
            "<script context=\"module\" lang=\"ts\">\nexport function legacyTotal(x: number) {\n  return x;\n}\n</script>\n<p>hi</p>\n",
            "<script context=\"module\" lang=\"ts\">\n</script>\n<p>hi</p>\n",
        ),
        (
            "lib.ts",
            "// head\nexport function legacyTotal(x: number) {\n  return x;\n}\n// tail\n\n",
            "// head\n// tail\n\n",
        ),
    ] {
        let (dir, mut a) = repo_review(
            &format!("deleted-component-{lib}"),
            &[(lib, base), ("main.ts", "export const a = 1;\n")],
            &[
                (lib, Some(now)),
                ("main.ts", Some("export const a = legacyTotal(1);\n")),
            ],
        );
        use_roots(&mut a, Kind::TsJs, &[]);
        a.jump_to(&dir.join("main.ts"), 1);
        a.col = a.line_str().find("legacyTotal").unwrap();
        press(&mut a, KeyCode::Char('d'), KeyModifiers::NONE);
        assert_eq!(a.message, "legacyTotal: by name, 1 match", "{lib}");
        assert!(
            a.deleted.is_some(),
            "{lib}: the red line, whatever the file holds at that number now"
        );
        drop(std::fs::remove_dir_all(dir));
    }
}

#[test]
fn symbols_of_a_review_skip_a_deleted_template_line() {
    let (dir, mut a) = repo_review(
        "deleted-template",
        &[(
            "Card.vue",
            "<script setup lang=\"ts\">\nfunction save() {}\n</script>\n<template>\nclass Fake {}\n</template>\n",
        )],
        &[(
            "Card.vue",
            Some(
                "<script setup lang=\"ts\">\nfunction save() {}\n</script>\n<template>\n</template>\n",
            ),
        )],
    );
    use_roots(&mut a, Kind::TsJs, &[]);
    a.jump_to(&dir.join("Card.vue"), 1);
    press(&mut a, KeyCode::Char('D'), KeyModifiers::NONE);
    assert_eq!(
        rows(&mut a),
        ["save  Card.vue:2"],
        "never a line the template lost"
    );
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn a_base_picker_row_of_a_renamed_file_names_the_file_it_has_now() {
    let (dir, mut a) = repo_review(
        "d-picker-renamed",
        &[
            ("a.py", "class A:\n    def run(self):\n        return 1\n"),
            ("b.py", "class B:\n    def run(self):\n        return 2\n"),
            ("main.py", "def go(x):\n    return x.run()\n"),
        ],
        &[
            ("b.py", None),
            (
                "lib/beta.py",
                Some("class B:\n    def run(self):\n        return 2\n"),
            ),
            ("main.py", Some("def go(x):\n    return x\n")),
        ],
    );
    on_deleted(&mut a, &dir.join("main.py"), "x.run()", "run");
    press(&mut a, KeyCode::Char('d'), KeyModifiers::NONE);
    let p = a.picker.as_mut().expect("a picker");
    p.settle();
    let paths: Vec<String> = (p.window(9).0.iter())
        .map(|r| {
            r.item
                .label
                .get(r.item.path_at.clone().unwrap())
                .unwrap()
                .to_owned()
        })
        .collect();
    assert_eq!(paths, ["a.py", "lib/beta.py"]);
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn symbols_of_a_review_list_no_deleted_line_of_a_file_no_row_reads() {
    let (dir, mut a) = repo_review(
        "deleted-notes",
        &[
            ("a.py", "def kept():\n    pass\n"),
            ("notes.md", "def gone():\nx\n"),
        ],
        &[("notes.md", Some("x\n"))],
    );
    a.jump_to(&dir.join("a.py"), 1);
    press(&mut a, KeyCode::Char('D'), KeyModifiers::NONE);
    assert_eq!(rows(&mut a), ["kept  a.py:1"]);
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn deleted_lines_joining_a_search_are_cut_where_its_grep_is() {
    let (dir, mut a) = repo_review(
        "deleted-cap",
        &[("a.txt", &"x\n".repeat(search::MAX_HITS + 10))],
        &[("a.txt", Some(&"x\n".repeat(search::MAX_HITS - 10)))],
    );
    a.jump_to(&dir.join("a.txt"), 1);
    press(&mut a, KeyCode::Char('s'), KeyModifiers::NONE);
    typed(&mut a, "x");
    a.settle_search();
    let p = a.picker.as_mut().unwrap();
    p.settle();
    assert_eq!(p.counts().1 as usize, search::MAX_HITS);
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn a_selection_from_the_line_under_a_deletion_is_edited_and_one_over_it_is_not() {
    let (dir, mut a) = repo_review(
        "select-deleted",
        &[("a.txt", "a\nb\nc\nd\n")],
        &[("a.txt", Some("a\nc\nd\n"))],
    );
    let file = dir.join("a.txt");
    a.jump_to(&file, 2);
    press(&mut a, KeyCode::Enter, KeyModifiers::NONE);
    press(&mut a, KeyCode::Down, KeyModifiers::SHIFT);
    typed(&mut a, "x");
    assert_eq!(a.buf.lines, ["a", "xd"], "{}", a.message);
    press(&mut a, KeyCode::Char('z'), KeyModifiers::CONTROL);
    press(&mut a, KeyCode::Esc, KeyModifiers::NONE);
    a.jump_to(&file, 1);
    press(&mut a, KeyCode::Enter, KeyModifiers::NONE);
    press(&mut a, KeyCode::Down, KeyModifiers::SHIFT);
    press(&mut a, KeyCode::Down, KeyModifiers::SHIFT);
    press(&mut a, KeyCode::Char('x'), KeyModifiers::CONTROL);
    assert_eq!(
        (a.buf.lines.join(","), a.message.as_str()),
        ("a,c,d".into(), "deleted")
    );
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn a_reload_carries_a_selection_anchored_on_a_deleted_line() {
    let (dir, mut a) = repo_review(
        "anchor-deleted",
        &[("a.txt", "a\nb\nc\nd\n")],
        &[("a.txt", Some("a\nc\nd\n"))],
    );
    let file = dir.join("a.txt");
    a.jump_to(&file, 2);
    press(&mut a, KeyCode::Up, KeyModifiers::NONE);
    assert_eq!(a.at(), Deleted(1, 0));
    press(&mut a, KeyCode::Down, KeyModifiers::SHIFT);
    std::fs::write(&file, "x\ny\na\nc\nd\n").unwrap();
    a.reload(false);
    assert_eq!(a.selected_text().as_deref(), Some("b\n"));
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn a_deleted_row_of_a_renamed_file_is_named_from_its_old_text() {
    let (dir, mut a) = repo_review(
        "d-picker-renamed-old",
        &[
            (
                "a.py",
                "class A:\n    def run(self):\n        return 1\n\n    def walk(self):\n        return 0\n",
            ),
            (
                "b.py",
                "class B:\n    def run(self):\n        return 2\n\n    def stop(self):\n        return 3\n",
            ),
            ("main.py", "def go(x):\n    return x\n"),
        ],
        &[
            (
                "a.py",
                Some("class A:\n    def walk(self):\n        return 0\n"),
            ),
            ("b.py", None),
            (
                "lib/beta.py",
                Some("class B:\n    def stop(self):\n        return 3\n"),
            ),
            ("main.py", Some("def go(x):\n    return x.run()\n")),
        ],
    );
    a.jump_to(&dir.join("main.py"), 2);
    a.col = a.line_str().find("run").unwrap();
    press(&mut a, KeyCode::Char('d'), KeyModifiers::NONE);
    let p = a.picker.as_mut().expect("a picker");
    p.settle();
    let labels: Vec<String> = (p.window(9).0.iter())
        .map(|r| {
            r.item
                .label
                .get(..r.item.code_at.unwrap())
                .unwrap()
                .to_owned()
        })
        .collect();
    assert_eq!(labels, ["B  lib/beta.py:2: ", "A  a.py:2: "]);
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn v_on_a_deleted_line_grows_over_the_deleted_text() {
    let (dir, mut a) = orders_review("v-deleted");
    on_deleted(
        &mut a,
        &dir.join("app/services/orders.py"),
        "self.total(",
        "total",
    );
    let mut grown = Vec::new();
    for _ in 0..2 {
        press(&mut a, KeyCode::Char('v'), KeyModifiers::NONE);
        grown.push(a.selected_text().unwrap_or_default());
    }
    assert_eq!(grown, ["total", "        self.total(order_id)"]);
}

#[test]
fn v_over_a_function_with_deleted_lines_goes_on_to_the_class_body() {
    let (dir, mut a) = orders_review("v-ghosts");
    a.jump_to(&dir.join("app/services/orders.py"), 1);
    while !a.line_str().contains("def show") {
        press(&mut a, KeyCode::Down, KeyModifiers::NONE);
    }
    a.col = a.line_str().find("show").unwrap();
    for _ in 0..4 {
        press(&mut a, KeyCode::Char('v'), KeyModifiers::NONE);
    }
    let text = a.selected_text().unwrap_or_default();
    assert!(
        text.starts_with("    def __init__") && text.ends_with("return self.repo.get(order_id)"),
        "{text}"
    );
}

const EDGE_BASE: &str = "import old\nimport os\n\n\ndef f():\n    a = 1\n    b = 2\n    return a\n\n\ndef g():\n    return os.sep\n# old tail\n";
const EDGE: &str =
    "import os\n\n\ndef f():\n    a = 1\n    return a\n\n\ndef g():\n    return os.sep";

const NONE: KeyModifiers = KeyModifiers::NONE;
const SHIFT: KeyModifiers = KeyModifiers::SHIFT;
const CTRL: KeyModifiers = KeyModifiers::CONTROL;
const CTRL_SHIFT: KeyModifiers = KeyModifiers::CONTROL.union(KeyModifiers::SHIFT);

fn copy_review(tag: &str, base: &str, branch: &str, name: &str) -> (PathBuf, App) {
    let (dir, mut a) = repo_review(tag, &[(name, base)], &[(name, Some(branch))]);
    a.jump_to(&dir.join(name), 1);
    (dir, a)
}

fn copied(a: &mut App, keys: &[(KeyCode, KeyModifiers)]) -> (Option<String>, String) {
    press(a, KeyCode::Esc, NONE);
    for &(code, m) in keys {
        press(a, code, m);
    }
    press(a, KeyCode::Char('c'), CTRL);
    (a.clipboard.take(), a.message.clone())
}

fn branch_file(text: &str, n: usize) -> (Option<String>, String) {
    (Some(text.to_owned()), format!("copied {n} lines"))
}

#[test]
fn a_whole_file_selection_copies_the_branch_s_file_however_it_was_made() {
    let (dir, mut a) = copy_review("copy-whole", EDGE_BASE, &format!("{EDGE}\n"), "edge.py");
    assert_eq!(
        (a.first_line(), a.last_line(), a.deleted_at(5)),
        (Deleted(0, 0), Deleted(10, 0), 1),
        "red rows above line 1, between the lines and below the last line"
    );
    let v = (KeyCode::Char('v'), NONE);
    let ends = (File(9), "    return os.sep".len());
    for (keys, span, how) in [
        (
            vec![(KeyCode::Char('a'), CTRL)],
            ((Deleted(0, 0), 0), (Deleted(10, 0), 10)),
            "Ctrl+A",
        ),
        (
            vec![(KeyCode::Home, CTRL), (KeyCode::End, CTRL_SHIFT)],
            ((Deleted(0, 0), 0), (Deleted(10, 0), 10)),
            "Ctrl+Home, Ctrl+Shift+End",
        ),
        (
            [
                vec![(KeyCode::Home, CTRL), (KeyCode::Down, NONE)],
                vec![v; 8],
            ]
            .concat(),
            ((File(0), 0), ends),
            "v grown from line 1 stops at line 1 and the last line",
        ),
        (
            [vec![(KeyCode::Home, CTRL)], vec![v; 8]].concat(),
            ((Deleted(0, 0), 0), (Deleted(10, 0), 10)),
            "v grown from a red row takes the outer red rows",
        ),
        (
            [
                vec![(KeyCode::Home, CTRL), (KeyCode::Down, NONE)],
                vec![(KeyCode::Down, SHIFT); 11],
                vec![(KeyCode::Up, SHIFT), (KeyCode::End, SHIFT)],
            ]
            .concat(),
            ((File(0), 0), ends),
            "Shift+arrows from line 1 to the end of the last line",
        ),
        (
            vec![
                (KeyCode::Home, CTRL),
                (KeyCode::Down, NONE),
                (KeyCode::End, CTRL_SHIFT),
            ],
            ((File(0), 0), (Deleted(10, 0), 10)),
            "line 1 to the end of the last red row",
        ),
        (
            [
                vec![(KeyCode::Home, CTRL)],
                vec![(KeyCode::Down, SHIFT); 11],
                vec![(KeyCode::End, SHIFT)],
            ]
            .concat(),
            ((Deleted(0, 0), 0), ends),
            "the first red row to the end of the last line",
        ),
    ] {
        let got = copied(&mut a, &keys);
        assert_eq!(a.selection(), Some(span), "{how}");
        assert_eq!(got, branch_file(EDGE, 10), "{how}");
    }
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn a_whole_file_selection_leaves_out_the_red_rows_inside_a_fold() {
    let (dir, mut a) = copy_review("copy-fold", EDGE_BASE, &format!("{EDGE}\n"), "edge.py");
    while a.line_str() != "def f():" {
        press(&mut a, KeyCode::Down, NONE);
    }
    press(&mut a, KeyCode::Char('f'), NONE);
    assert!(a.hidden(5), "f folds the function, its red row with it");
    assert_eq!(
        copied(&mut a, &[(KeyCode::Char('a'), CTRL)]),
        branch_file(EDGE, 10)
    );
    press(&mut a, KeyCode::Home, CTRL);
    while a.line_str() != "def f():" {
        press(&mut a, KeyCode::Down, NONE);
    }
    assert_eq!(
        copied(&mut a, &[(KeyCode::Down, SHIFT)]),
        branch_file("def f():\n    a = 1\n    b = 2\n    return a\n", 4),
        "short of the whole file, a fold is copied with its red row, as before"
    );
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn a_selection_from_partway_through_the_outer_red_rows_keeps_every_row() {
    let base = "alpha\nbeta\none\ntwo\nold\nolder\n";
    let (dir, mut a) = copy_review("copy-part", base, "one\ntwo\n", "part.txt");
    assert_eq!(
        (a.first_line(), a.last_line()),
        (Deleted(0, 0), Deleted(2, 1))
    );
    let home = (KeyCode::Home, CTRL);
    let to_end = (KeyCode::End, CTRL_SHIFT);
    assert_eq!(
        copied(&mut a, &[home, (KeyCode::Down, NONE), to_end]),
        branch_file("beta\none\ntwo\nold\nolder", 5),
        "from the second red row above line 1"
    );
    assert_eq!(
        copied(&mut a, &[home, (KeyCode::Right, NONE), to_end]),
        branch_file("lpha\nbeta\none\ntwo\nold\nolder", 6),
        "from the middle of the first red row"
    );
    assert_eq!(
        copied(
            &mut a,
            &[
                home,
                (KeyCode::Down, SHIFT),
                (KeyCode::Down, SHIFT),
                (KeyCode::Down, SHIFT),
                (KeyCode::Down, SHIFT),
                (KeyCode::End, SHIFT)
            ]
        ),
        branch_file("alpha\nbeta\none\ntwo\nold", 5),
        "to the first of the two red rows below the last line"
    );
    assert_eq!(
        copied(&mut a, &[home, to_end, (KeyCode::Left, SHIFT)]),
        branch_file("alpha\nbeta\none\ntwo\nold\nolde", 6),
        "to the middle of the last red row"
    );
    assert_eq!(
        copied(&mut a, &[home, to_end]),
        branch_file("one\ntwo", 2),
        "and the whole file is the branch's"
    );
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn a_selection_a_column_short_of_line_1_or_the_last_line_keeps_every_row() {
    let base = "alpha\nbeta\none\ntwo\nold\nolder\n";
    let (dir, mut a) = copy_review("copy-column", base, "one\ntwo\n", "part.txt");
    let home = (KeyCode::Home, CTRL);
    let down = (KeyCode::Down, NONE);
    let grow = (KeyCode::Down, SHIFT);
    assert_eq!(
        copied(
            &mut a,
            &[
                home,
                down,
                down,
                (KeyCode::Right, NONE),
                (KeyCode::End, CTRL_SHIFT)
            ]
        ),
        branch_file("ne\ntwo\nold\nolder", 4),
        "from line 1's second column to the end of the last red row"
    );
    assert_eq!(
        copied(
            &mut a,
            &[
                home,
                grow,
                grow,
                grow,
                (KeyCode::End, SHIFT),
                (KeyCode::Left, SHIFT)
            ]
        ),
        branch_file("alpha\nbeta\none\ntw", 4),
        "from the first red row to a column short of the last line's end"
    );
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn a_line_that_replaces_three_is_copied_alone_only_by_a_whole_file_selection() {
    let (dir, mut a) = copy_review("copy-one", "a\nb\nc\n", "z\n", "one.txt");
    assert_eq!(
        copied(&mut a, &[(KeyCode::Char('a'), CTRL)]),
        (Some("z".to_owned()), "copied".to_owned())
    );
    assert_eq!(
        copied(
            &mut a,
            &[
                (KeyCode::Home, CTRL),
                (KeyCode::Down, NONE),
                (KeyCode::End, CTRL_SHIFT)
            ]
        ),
        branch_file("b\nc\nz", 3),
        "the last two red rows and the line"
    );
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn a_file_with_no_text_on_the_branch_still_copies_its_old_lines() {
    for (tag, branch) in [("copy-empty", ""), ("copy-newline", "\n")] {
        let (dir, mut a) = copy_review(tag, "x\ny\n", branch, "gone.txt");
        assert_eq!(a.buf.lines, [""], "{tag}");
        assert_eq!(
            copied(&mut a, &[(KeyCode::Char('a'), CTRL)]),
            branch_file("x\ny\n", 2),
            "{tag}: Ctrl+A"
        );
        let v = (KeyCode::Char('v'), NONE);
        assert_eq!(
            copied(&mut a, &[(KeyCode::Home, CTRL), v, v, v, v]),
            branch_file("x\ny\n", 2),
            "{tag}: v grown from a red row"
        );
        drop(std::fs::remove_dir_all(dir));
    }
}

#[test]
fn a_file_deleted_on_the_branch_still_copies_its_old_text() {
    let (dir, mut a) = repo_review(
        "copy-gone",
        &[("gone.txt", "k\nl\n")],
        &[("gone.txt", None)],
    );
    a.jump_to(&dir.join("gone.txt"), 1);
    assert_eq!(a.buf.lines, ["k", "l"]);
    assert!(
        a.diff.ghosts.is_empty(),
        "the old text is the file, with no red rows"
    );
    assert_eq!(
        copied(&mut a, &[(KeyCode::Char('a'), CTRL)]),
        branch_file("k\nl", 2)
    );
    drop(std::fs::remove_dir_all(dir));
}

#[test]
fn ctrl_x_over_the_whole_file_with_red_rows_still_cuts_nothing() {
    let (dir, mut a) = copy_review("copy-cut", EDGE_BASE, &format!("{EDGE}\n"), "edge.py");
    let file = a.buf.lines.clone();
    press(&mut a, KeyCode::Enter, NONE);
    assert_eq!(a.mode, Mode::Edit);
    press(&mut a, KeyCode::Char('a'), CTRL);
    assert_eq!(
        a.selection(),
        Some(((Deleted(0, 0), 0), (Deleted(10, 0), 10)))
    );
    press(&mut a, KeyCode::Char('x'), CTRL);
    assert_eq!(
        (a.clipboard.take(), a.message.as_str(), &a.buf.lines),
        (None, "deleted", &file)
    );
    press(&mut a, KeyCode::Char('c'), CTRL);
    assert_eq!(
        (a.clipboard.take(), a.message.clone()),
        branch_file(EDGE, 10),
        "Ctrl+C in edit mode copies the branch's file too"
    );
    drop(std::fs::remove_dir_all(dir));
}
