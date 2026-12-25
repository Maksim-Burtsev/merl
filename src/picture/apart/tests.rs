use std::time::Instant;

use super::*;

const FOR_ANOTHER_TEST: &str = "MERL_TEST_DRAWS_AN_SVG";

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
        answer(std::env::args_os().next_back().unwrap().into());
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
}

#[test]
fn an_svg_that_never_ends_drawing_is_given_up() {
    let endless = r##"<svg viewBox="0 0 200 200" xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink">
  <linearGradient id="lg1" xlink:href="#lg2"/>
  <linearGradient id="lg2" xlink:href="#lg3"/>
  <linearGradient id="lg3" xlink:href="#lg2"/>
  <rect x="20" y="20" width="160" height="160" fill="url(#lg1)"/>
</svg>"##;
    let from = Instant::now();
    assert!(drawn(endless).is_none());
    assert!(from.elapsed() >= LONGEST, "{:?}", from.elapsed());
}

#[test]
fn an_svg_larger_than_a_pipe_holds_comes_back_whole() {
    let dots: Vec<String> = (0..20_000_u32)
        .map(|i| {
            let (x, y) = (i % 200, i / 200);
            format!(
                r##"<rect x="{x}" y="{y}" width="1" height="1" fill="#{:06x}"/>"##,
                (i * i).wrapping_mul(104_729) >> 8
            )
        })
        .collect();
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="200" height="100">{}</svg>"#,
        dots.concat()
    );
    let there = drawn(&svg).unwrap();
    let here = draw_svg(svg.as_bytes(), &std::env::temp_dir()).unwrap();
    assert!(svg.len() > 1 << 17 && here.frames[0].0.len() > 1 << 16);
    assert_eq!((there.natural, there.h), ((200, 100), 200));
    assert_eq!(there.frames, here.frames);
}
