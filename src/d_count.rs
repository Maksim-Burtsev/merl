use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::Result;

use crate::stats;
use crate::theme::Config;

const HEAD: &str = "date\toutcome\tlanguage\tserver\twait_ms\tcheckout";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Jump,
    List,
    NoAnswer,
    Failed,
    NoServer,
    Deleted,
    Dropped,
    Died,
}

const OUTCOMES: [Outcome; 8] = [
    Outcome::Jump,
    Outcome::List,
    Outcome::NoAnswer,
    Outcome::Failed,
    Outcome::NoServer,
    Outcome::Deleted,
    Outcome::Dropped,
    Outcome::Died,
];

impl Outcome {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Jump => "jump",
            Self::List => "list",
            Self::NoAnswer => "no answer",
            Self::Failed => "failed",
            Self::NoServer => "no server",
            Self::Deleted => "deleted",
            Self::Dropped => "dropped",
            Self::Died => "died",
        }
    }

    const fn answered(self) -> bool {
        matches!(self, Self::Jump | Self::List | Self::NoAnswer)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pressed {
    pub outcome: Outcome,
    pub language: String,
    pub server: String,
    pub wait: Option<Duration>,
}

pub fn path() -> Option<PathBuf> {
    Some(stats::path()?.with_file_name("d.tsv"))
}

pub fn add(path: &Path, today: i64, checkout: &str, pressed: &[Pressed]) -> Result<()> {
    if pressed.is_empty() {
        return Ok(());
    }
    let mut text = stats::read(path)?;
    if text.is_empty() {
        text = format!("{HEAD}\n");
    } else if !text.ends_with('\n') {
        text.push('\n');
    }
    let cell = |s: &str| match s.replace(['\t', '\n'], " ") {
        s if s.is_empty() => "-".to_owned(),
        s => s,
    };
    for p in pressed {
        let wait = p
            .wait
            .map_or_else(|| "-".to_owned(), |w| w.as_millis().to_string());
        _ = writeln!(
            text,
            "{}\t{}\t{}\t{}\t{wait}\t{checkout}",
            stats::date(today),
            p.outcome.name(),
            cell(&p.language),
            cell(&p.server),
        );
    }
    stats::write(path, &text)
}

pub fn sum(config: Result<Config>, path: Option<&Path>) -> String {
    let Some(path) = path.filter(|_| config.is_ok_and(|c| c.language_servers)) else {
        return String::new();
    };
    match stats::read(path) {
        Ok(text) => summary(&text),
        Err(e) => {
            eprintln!("merl: {e:#}");
            String::new()
        }
    }
}

fn summary(text: &str) -> String {
    let rows: Vec<(Outcome, &str, Option<u64>)> = (text.lines())
        .filter_map(|line| {
            let mut cols = line.split('\t').skip(1);
            let outcome = cols.next()?;
            let outcome = OUTCOMES.into_iter().find(|o| o.name() == outcome)?;
            let language = cols.next()?;
            let wait = cols.nth(1)?.parse().ok();
            Some((outcome, language, wait))
        })
        .collect();
    if rows.is_empty() {
        return String::new();
    }
    let presses = rows.len();
    let mut out = format!(
        "\nd under language_servers: {presses} press{}\n",
        if presses == 1 { "" } else { "es" }
    );
    for o in OUTCOMES {
        let n = rows.iter().filter(|r| r.0 == o).count();
        _ = writeln!(out, "  {:<10} {n:>5}  {:>3}%", o.name(), n * 100 / presses);
    }
    let mut languages: Vec<&str> = rows.iter().map(|r| r.1).collect();
    languages.sort_unstable();
    languages.dedup();
    for language in languages {
        let mut waits: Vec<u64> = (rows.iter())
            .filter(|r| r.1 == language && r.0.answered())
            .filter_map(|r| r.2)
            .collect();
        if waits.is_empty() {
            continue;
        }
        waits.sort_unstable();
        let at = |p: usize| waits[(waits.len() * p).div_ceil(100).saturating_sub(1)];
        _ = writeln!(
            out,
            "  {language}: wait median {} ms, p90 {} ms over {} answer{}",
            at(50),
            at(90),
            waits.len(),
            if waits.len() == 1 { "" } else { "s" }
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_are_appended_under_one_head_and_nothing_is_written_for_no_press() {
        let dir = std::env::temp_dir().join(format!("merl-d-count-{}", std::process::id()));
        drop(std::fs::remove_dir_all(&dir));
        let file = dir.join("state/merl/d.tsv");
        let today = stats::day("2026-12-07").unwrap();
        add(&file, today, "main", &[]).unwrap();
        assert!(!file.exists());
        let jump = Pressed {
            outcome: Outcome::Jump,
            language: "Python".into(),
            server: "pyright".into(),
            wait: Some(Duration::from_millis(42)),
        };
        let none = Pressed {
            outcome: Outcome::NoServer,
            language: "Go".into(),
            server: String::new(),
            wait: None,
        };
        add(&file, today, "main", std::slice::from_ref(&jump)).unwrap();
        add(&file, today + 1, "worktree", &[none, jump]).unwrap();
        assert_eq!(
            std::fs::read_to_string(&file).unwrap(),
            "date\toutcome\tlanguage\tserver\twait_ms\tcheckout\n\
             2026-12-07\tjump\tPython\tpyright\t42\tmain\n\
             2026-12-08\tno server\tGo\t-\t-\tworktree\n\
             2026-12-08\tjump\tPython\tpyright\t42\tworktree\n"
        );
        drop(std::fs::remove_dir_all(&dir));
    }

    #[test]
    fn the_sum_gives_presses_each_outcome_s_share_and_the_wait_per_language() {
        let mut text = format!("{HEAD}\n");
        for ms in 1..=10 {
            _ = writeln!(text, "2026-12-07\tjump\tRust\trust-analyzer\t{ms}00\tmain");
        }
        text += "2026-12-07\tlist\tPython\tpyright\t300\tworktree\n\
                 2026-12-07\tno answer\tPython\tpyright\t100\tmain\n\
                 2026-12-07\tfailed\tPython\tpyright\t5\tmain\n\
                 2026-12-07\tdropped\tPython\tpyright\t9000\tmain\n\
                 2026-12-07\tdied\tPython\tpyright\t7000\tmain\n\
                 2026-12-07\tno server\tGo\t-\t-\tmain\n\
                 2026-12-07\tdeleted\tPython\t-\t-\tmain\n\
                 2026-12-07\tgone\tGo\t-\t-\tmain\n\
                 not a row\n";
        assert_eq!(
            summary(&text),
            "\nd under language_servers: 17 presses\n\
             \x20 jump          10   58%\n\
             \x20 list           1    5%\n\
             \x20 no answer      1    5%\n\
             \x20 failed         1    5%\n\
             \x20 no server      1    5%\n\
             \x20 deleted        1    5%\n\
             \x20 dropped        1    5%\n\
             \x20 died           1    5%\n\
             \x20 Python: wait median 100 ms, p90 300 ms over 2 answers\n\
             \x20 Rust: wait median 500 ms, p90 900 ms over 10 answers\n"
        );
        assert_eq!(summary(HEAD), "");
    }

    #[test]
    fn the_sum_is_shown_only_with_the_setting_on_and_never_takes_the_key_table_down() {
        let dir = std::env::temp_dir().join(format!("merl-d-sum-{}", std::process::id()));
        drop(std::fs::remove_dir_all(&dir));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("d.tsv");
        std::fs::write(
            &file,
            format!("{HEAD}\n2026-12-07\tjump\tRust\tra\t70\tmain\n"),
        )
        .unwrap();
        let on = || {
            let mut config = Config::default();
            config.language_servers = true;
            Ok(config)
        };
        assert!(sum(on(), Some(&file)).starts_with("\nd under language_servers: 1 press\n"));
        assert_eq!(sum(Ok(Config::default()), Some(&file)), "");
        assert_eq!(
            sum(Err(anyhow::anyhow!("a broken config")), Some(&file)),
            ""
        );
        assert_eq!(sum(on(), None), "");
        assert_eq!(sum(on(), Some(&dir)), "", "a folder is no file of presses");
        drop(std::fs::remove_dir_all(&dir));
    }

    #[test]
    fn a_row_added_to_a_file_with_no_last_newline_starts_a_line_of_its_own() {
        let dir = std::env::temp_dir().join(format!("merl-d-newline-{}", std::process::id()));
        drop(std::fs::remove_dir_all(&dir));
        let file = dir.join("d.tsv");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            &file,
            format!("{HEAD}\n2026-12-07\tdied\tGo\tgopls\t5\tmain"),
        )
        .unwrap();
        let none = Pressed {
            outcome: Outcome::NoServer,
            language: "Go".into(),
            server: String::new(),
            wait: None,
        };
        add(&file, stats::day("2026-12-08").unwrap(), "-", &[none]).unwrap();
        let text = std::fs::read_to_string(&file).unwrap();
        assert_eq!(
            text.lines().skip(1).collect::<Vec<_>>(),
            [
                "2026-12-07\tdied\tGo\tgopls\t5\tmain",
                "2026-12-08\tno server\tGo\t-\t-\t-"
            ]
        );
        drop(std::fs::remove_dir_all(&dir));
    }
}
