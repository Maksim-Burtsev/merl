use std::ffi::OsStr;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

use super::{Drawn, draw_svg};

const FLAG: &str = "--draw-svg-for-merl";
const PNG_STARTS: &[u8] = b"\x89PNG";
const LONGEST_SECS: u64 = 30;

pub(super) fn draw(svg: &[u8], dir: &Path) -> Option<Drawn> {
    draw_by(another_merl(), svg, dir, LONGEST_SECS)
}

fn draw_by(merl: io::Result<Command>, svg: &[u8], dir: &Path, secs: u64) -> Option<Drawn> {
    let started = merl.and_then(|mut merl| {
        merl.arg(secs.to_string())
            .arg(dir)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
    });
    let Ok(mut merl) = started else {
        return draw_svg(svg, dir);
    };
    let sent = merl.stdin.take().map(|mut to| to.write_all(svg));
    let out = merl.wait_with_output().ok()?;
    sent?.ok()?;
    out.status.success().then(|| read(&out.stdout))?
}

#[cfg(not(test))]
fn another_merl() -> io::Result<Command> {
    let mut merl = Command::new(this_binary()?);
    merl.arg(FLAG);
    Ok(merl)
}

#[cfg(test)]
use tests::another_merl;

fn this_binary() -> io::Result<PathBuf> {
    if cfg!(target_os = "linux") {
        Ok("/proc/self/exe".into())
    } else {
        std::env::current_exe()
    }
}

fn read(out: &[u8]) -> Option<Drawn> {
    let at = out
        .windows(PNG_STARTS.len())
        .position(|w| w == PNG_STARTS)?;
    let (head, png) = out.split_at(at);
    let sides = std::str::from_utf8(head).ok()?.lines().last()?;
    let mut sides = sides.split(' ').map_while(|n| n.parse().ok());
    Some(Drawn {
        natural: (sides.next()?, sides.next()?),
        h: sides.next()?,
        frames: vec![(png.to_vec(), 0)],
    })
}

pub fn draw_if_started_for_it() {
    let mut args = std::env::args_os().skip(1);
    if args.next().is_some_and(|a| a == FLAG)
        && let (Some(secs), Some(dir)) = (args.next(), args.next())
    {
        answer(&secs, dir.into());
    }
}

fn answer(secs: &OsStr, dir: PathBuf) -> ! {
    let written = drawn_within(secs, dir).and_then(|drawn| {
        let (w, h) = drawn.natural;
        let mut out = io::stdout().lock();
        writeln!(out, "{w} {h} {}", drawn.h).ok()?;
        out.write_all(&drawn.frames.first()?.0).ok()?;
        out.flush().ok()
    });
    std::process::exit(i32::from(written.is_none()))
}

fn drawn_within(secs: &OsStr, dir: PathBuf) -> Option<Drawn> {
    let longest = Duration::from_secs(secs.to_str()?.parse().ok()?);
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut svg = Vec::new();
        let read = io::stdin().read_to_end(&mut svg);
        tx.send(read.ok().and_then(|_| draw_svg(&svg, &dir)))
    });
    rx.recv_timeout(longest).ok()?
}

#[cfg(test)]
mod tests;
