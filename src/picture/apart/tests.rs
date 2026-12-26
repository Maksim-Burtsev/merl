use std::time::Instant;

use super::*;

const FOR_ANOTHER_TEST: &str = "MERL_TEST_DRAWS_AN_SVG";
const DOT: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" width="9" height="9"><circle cx="4" cy="4" r="3"/></svg>"#;

pub(super) fn another_merl() -> io::Result<Command> {
    let mut merl = Command::new(this_binary()?);
    merl.args([
        "--exact",
        "picture::apart::tests::the_process_that_draws_for_the_other_tests",
        "--nocapture",
        "--quiet",
    ]);
    merl.env(FOR_ANOTHER_TEST, "1");
    Ok(merl)
}

#[test]
fn the_process_that_draws_for_the_other_tests() {
    if std::env::var_os(FOR_ANOTHER_TEST).is_some() {
        let mut args = std::env::args_os().rev();
        let (dir, secs) = (args.next().unwrap(), args.next().unwrap());
        answer(&secs, dir.into());
    }
}

fn drawn(svg: &str) -> Option<Drawn> {
    draw(svg.as_bytes(), &std::env::temp_dir())
}

#[test]
fn an_svg_that_refers_to_itself_is_not_drawn_and_merl_lives_on() {
    let looped = r#"<svg viewBox="0 0 200 200" xmlns="http://www.w3.org/2000/svg">
  <g fill="url(#patt1)">
    <pattern id="patt1" patternUnits="userSpaceOnUse" width="40" height="40">
      <rect width="20" height="20" fill="green"/>
      <rect x="22" y="22" width="16" height="16" stroke="blue" stroke-width="4"/>
    </pattern>
    <rect x="20" y="20" width="160" height="160" stroke="darkblue"/>
  </g>
</svg>"#;
    assert!(drawn(looped).is_none());
    assert!(drawn(DOT).is_some());
}

#[test]
fn an_svg_that_never_ends_drawing_is_given_up() {
    let endless = br##"<svg viewBox="0 0 200 200" xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink">
  <linearGradient id="lg1" xlink:href="#lg2"/>
  <linearGradient id="lg2" xlink:href="#lg3"/>
  <linearGradient id="lg3" xlink:href="#lg2"/>
  <rect x="20" y="20" width="160" height="160" fill="url(#lg1)"/>
</svg>"##;
    let from = Instant::now();
    assert!(draw_by(another_merl(), endless, &std::env::temp_dir(), 2).is_none());
    assert!(from.elapsed().as_secs() >= 2, "{:?}", from.elapsed());
}

#[test]
fn a_process_whose_input_never_ends_gives_up_too() {
    let mut merl = another_merl().unwrap();
    merl.arg("1").arg(std::env::temp_dir());
    merl.stdin(Stdio::piped()).stdout(Stdio::null());
    let mut merl = merl.spawn().unwrap();
    let mut held_open = merl.stdin.take().unwrap();
    held_open.write_all(DOT.as_bytes()).unwrap();
    let from = Instant::now();
    let ended = loop {
        if let Some(ended) = merl.try_wait().unwrap() {
            break ended;
        }
        if from.elapsed().as_secs() >= 30 {
            merl.kill().unwrap();
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    assert_eq!(ended.code(), Some(1));
    drop(held_open);
}

#[test]
fn an_svg_is_drawn_here_when_no_process_can_be_started() {
    let nowhere = Ok(Command::new("/nonexistent/merl"));
    assert!(draw_by(nowhere, DOT.as_bytes(), &std::env::temp_dir(), 1).is_some());
}

#[test]
fn a_linked_picture_is_found_beside_the_svg() {
    let dir = std::env::temp_dir().join(format!("merl-apart-{}", std::process::id()));
    drop(std::fs::remove_dir_all(&dir));
    std::fs::create_dir_all(&dir).unwrap();
    image::RgbaImage::from_pixel(2, 2, image::Rgba([10, 20, 30, 255]))
        .save(dir.join("dot.png"))
        .unwrap();
    let svg = br#"<svg xmlns="http://www.w3.org/2000/svg" width="4" height="4"><image href="dot.png" width="2" height="2"/></svg>"#;
    let there = draw(svg, &dir).unwrap().frames;
    assert_eq!(there, draw_svg(svg, &dir).unwrap().frames);
    assert_ne!(there, draw(svg, &dir.join("gone")).unwrap().frames);
    drop(std::fs::remove_dir_all(&dir));
}

#[test]
fn an_svg_larger_than_a_pipe_holds_comes_back_whole() {
    let dots: Vec<String> = (0..20_000_u32)
        .map(|i| {
            let (x, y) = (i % 100, i / 100);
            format!(
                r##"<rect x="{x}" y="{y}" width="1" height="1" fill="#{:06x}"/>"##,
                (i * i).wrapping_mul(104_729) >> 8
            )
        })
        .collect();
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="200">{}</svg>"#,
        dots.concat()
    );
    let there = drawn(&svg).unwrap();
    let here = draw_svg(svg.as_bytes(), &std::env::temp_dir()).unwrap();
    assert!(svg.len() > 1 << 17 && here.frames[0].0.len() > 1 << 16);
    assert_eq!((there.natural, there.h), ((100, 200), 400));
    assert_eq!(there.frames, here.frames);
}
