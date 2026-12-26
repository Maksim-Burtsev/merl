use super::*;
use crate::real::tests::waits_on_a_pipe;

fn dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("merl-picture-{}-{tag}", std::process::id()));
    drop(std::fs::remove_dir_all(&dir));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn png(path: &Path, w: u32, h: u32) {
    image::RgbaImage::from_pixel(w, h, image::Rgba([10, 20, 30, 128]))
        .save(path)
        .unwrap();
}

#[test]
fn a_picture_smaller_than_the_room_is_never_enlarged() {
    let cell = (10, 20);
    let px = 20.0 * TEXT_IN_CELL / FONT_PX;
    let (cols, rows) = cells((100, 40), None, cell, 200, Some(100));
    assert!(
        (f32::from(cols) - (100.0 * px / 10.0_f32).round()).abs() < 0.5,
        "{cols}"
    );
    assert!(
        (f32::from(rows) - (40.0 * px / 20.0_f32).round()).abs() < 0.5,
        "{rows}"
    );
}

#[test]
fn a_picture_larger_than_the_room_shrinks_until_the_whole_fits() {
    let cell = (10, 20);
    assert_eq!(cells((4000, 400), None, cell, 80, Some(50)), (80, 4));
    let (cols, rows) = cells((400, 4000), None, cell, 80, Some(20));
    assert_eq!(rows, 20);
    assert!(cols < 10, "{cols}");
    let (_, tall) = cells((400, 4000), None, cell, 80, None);
    assert!(
        tall > 20,
        "without a height to fit, only the width shrinks it: {tall}"
    );
}

#[test]
fn a_width_attribute_sets_the_size_and_a_percent_takes_the_room() {
    let cell = (10, 20);
    let px = 20.0 * TEXT_IN_CELL / FONT_PX;
    let (cols, rows) = cells((400, 200), Some(Width::Px(100.0)), cell, 200, None);
    assert!(
        (f32::from(cols) - (100.0 * px / 10.0_f32).round()).abs() < 0.5,
        "{cols}"
    );
    assert!(
        (f32::from(rows) - (50.0 * px / 20.0_f32).round()).abs() < 0.5,
        "{rows}"
    );
    assert_eq!(
        cells((400, 200), Some(Width::Percent(50.0)), cell, 40, None).0,
        20
    );
}

#[test]
fn an_animation_shows_each_frame_for_its_time_and_loops() {
    assert_eq!(frame_at(&[100, 50, 200], 0), (0, 100));
    assert_eq!(frame_at(&[100, 50, 200], 120), (1, 30));
    assert_eq!(frame_at(&[100, 50, 200], 150), (2, 200));
    assert_eq!(frame_at(&[100, 50, 200], 350 + 99), (0, 1));
    assert_eq!(frame_at(&[0], 5).0, 0);
}

#[test]
fn a_png_decodes_whole_with_its_size() {
    let dir = dir("png");
    let path = dir.join("shot.png");
    png(&path, 30, 12);
    let drawn = decode(&path).unwrap();
    assert_eq!(drawn.natural, (30, 12));
    assert_eq!(drawn.frames.len(), 1);
    assert_eq!(drawn.h, 12);
    assert!(drawn.frames[0].0.starts_with(b"\x89PNG"));
    assert_eq!(header(&path), Some(("PNG", 30, 12)));
    assert_eq!(not_shown_note(&path).unwrap(), "PNG 30\u{d7}12, not shown");
    drop(std::fs::remove_dir_all(&dir));
}

#[test]
fn a_gif_keeps_every_frame_and_its_delay() {
    use image::codecs::gif::{GifEncoder, Repeat};
    let dir = dir("gif");
    let path = dir.join("movie.gif");
    let file = std::fs::File::create(&path).unwrap();
    let mut enc = GifEncoder::new(file);
    enc.set_repeat(Repeat::Infinite).unwrap();
    for (shade, ms) in [(0u8, 200u32), (255, 0)] {
        let buf = image::RgbaImage::from_pixel(4, 3, image::Rgba([shade, shade, shade, 255]));
        let delay = image::Delay::from_numer_denom_ms(ms, 1);
        enc.encode_frame(image::Frame::from_parts(buf, 0, 0, delay))
            .unwrap();
    }
    drop(enc);
    let drawn = decode(&path).unwrap();
    assert_eq!(drawn.natural, (4, 3));
    let ms: Vec<u32> = drawn.frames.iter().map(|f| f.1).collect();
    assert_eq!(
        ms,
        vec![200, 100],
        "a delay of 0 plays at 100 ms, as browsers do"
    );
    drop(std::fs::remove_dir_all(&dir));
}

#[test]
fn a_file_merl_cannot_read_whole_says_why() {
    let dir = dir("broken");
    let png = dir.join("cut.png");
    std::fs::write(&png, b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\0\x10").unwrap();
    assert_eq!(decode(&png).err().unwrap(), "PNG not drawn: broken file");
    let avif = dir.join("photo.avif");
    std::fs::write(&avif, b"\0\0\0\x20ftypavif\0\0\0\0avifmif1miaf").unwrap();
    assert_eq!(decode(&avif).err().unwrap(), "AVIF not drawn");
    assert_eq!(not_shown_note(&avif), None);
    drop(std::fs::remove_dir_all(&dir));
}

#[test]
#[cfg(unix)]
fn a_device_or_a_pipe_under_a_picture_s_name_is_not_read() {
    let dir = dir("device");
    for (name, why) in [
        ("logo.png", "PNG not drawn: unreadable"),
        ("logo.svg", "SVG not drawn: unreadable"),
    ] {
        std::os::unix::fs::symlink("/dev/null", dir.join(name)).unwrap();
        assert_eq!(decode(&dir.join(name)).err().unwrap(), why);
    }
    let pipe = dir.join("pipe.png");
    assert!(!waits_on_a_pipe(&pipe, || drop(not_shown_note(&pipe))));
    drop(std::fs::remove_dir_all(&dir));
}

#[test]
fn an_svg_waits_on_no_pipe_whatever_tag_links_it() {
    let dir = dir("svg-pipe");
    let (path, pipe) = (dir.join("logo.svg"), dir.join("p.png"));
    for image in [
        r#"<s:image href="p.png" width="9" height="9"/>"#,
        r#"<filter id="f"><feImage href="p.png"/></filter><rect width="9" height="9" filter="url(#f)"/>"#,
    ] {
        let svg = "http://www.w3.org/2000/svg";
        let text = format!(
            r#"<svg xmlns="{svg}" xmlns:s="{svg}" width="40" height="20">{image}<circle r="8"/></svg>"#
        );
        std::fs::write(&path, text).unwrap();
        let mut drawn = None;
        assert!(!waits_on_a_pipe(&pipe, || drawn = Some(decode(&path))));
        assert!(drawn.unwrap().is_ok(), "the rest is drawn: {image}");
    }
    drop(std::fs::remove_dir_all(&dir));
}

#[test]
fn an_svg_draws_at_twice_its_size_unless_it_links_a_missing_file() {
    let dir = dir("svg");
    let path = dir.join("logo.svg");
    let circle = r#"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="20"><circle cx="10" cy="10" r="8"/></svg>"#;
    std::fs::write(&path, circle).unwrap();
    let drawn = decode(&path).unwrap();
    assert_eq!(drawn.natural, (40, 20));
    assert_eq!(drawn.h, 40);
    let linked = r#"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="20"><image href="gone.png" width="10" height="10"/></svg>"#;
    std::fs::write(&path, linked).unwrap();
    assert_eq!(
        decode(&path).err().unwrap(),
        "SVG not drawn: a linked file is missing"
    );
    png(&dir.join("gone.png"), 2, 2);
    assert!(decode(&path).is_ok());
    drop(std::fs::remove_dir_all(&dir));
}

#[test]
fn a_markdown_image_is_found_beside_the_file_or_from_the_root_and_never_on_the_web() {
    let root = dir("resolve");
    std::fs::create_dir_all(root.join("docs/img")).unwrap();
    png(&root.join("docs/img/a b.png"), 1, 1);
    png(&root.join("logo.png"), 1, 1);
    let file = root.join("docs/README.md");
    assert_eq!(
        resolve(&root, &file, "img/a%20b.png?raw=true"),
        Some(root.join("docs/img/a b.png"))
    );
    assert_eq!(
        resolve(&root, &file, "/logo.png#gh-dark-mode-only"),
        Some(root.join("logo.png"))
    );
    assert_eq!(
        resolve(&root, &file, "../logo.png"),
        Some(root.join("docs/../logo.png"))
    );
    assert_eq!(resolve(&root, &file, "https://example.com/logo.png"), None);
    assert_eq!(resolve(&root, &file, "//example.com/logo.png"), None);
    assert_eq!(resolve(&root, &file, "img/missing.png"), None);
    assert_eq!(resolve(&root, &file, "README.md"), None);
    drop(std::fs::remove_dir_all(&root));
}

#[test]
fn a_gif_whose_canvas_passes_the_bound_is_not_drawn() {
    let dir = dir("canvas");
    let path = dir.join("huge.gif");
    let mut gif = b"GIF89a".to_vec();
    gif.extend(60000u16.to_le_bytes());
    gif.extend(60000u16.to_le_bytes());
    gif.extend([0x80, 0, 0, 0, 0, 0, 255, 255, 255]);
    gif.extend([0x2c, 0, 0, 0, 0, 1, 0, 1, 0, 0, 2, 2, 0x44, 0x01, 0, 0x3b]);
    std::fs::write(&path, gif).unwrap();
    assert_eq!(decode(&path).err().unwrap(), "GIF not drawn: too large");
    drop(std::fs::remove_dir_all(&dir));
}

#[test]
fn a_photo_turns_as_its_exif_says() {
    let dir = dir("exif");
    let path = dir.join("photo.jpg");
    let mut jpeg = Vec::new();
    image::RgbImage::from_pixel(4, 2, image::Rgb([200, 10, 10]))
        .write_to(&mut Cursor::new(&mut jpeg), ImageFormat::Jpeg)
        .unwrap();
    let tiff = b"MM\0*\0\0\0\x08\0\x01\x01\x12\0\x03\0\0\0\x01\0\x06\0\0\0\0\0\0";
    let mut app1 = b"Exif\0\0".to_vec();
    app1.extend(tiff);
    let mut out = jpeg[..2].to_vec();
    out.extend([0xff, 0xe1]);
    out.extend(u16::try_from(app1.len() + 2).unwrap().to_be_bytes());
    out.extend(app1);
    out.extend(&jpeg[2..]);
    std::fs::write(&path, out).unwrap();
    assert_eq!(header(&path), Some(("JPEG", 2, 4)));
    assert_eq!(decode(&path).unwrap().natural, (2, 4));
    drop(std::fs::remove_dir_all(&dir));
}

#[test]
fn a_picture_past_the_size_bound_is_sent_shrunk_and_keeps_its_size() {
    let dir = dir("shrink");
    let path = dir.join("wide.png");
    png(&path, 9000, 10);
    let drawn = decode(&path).unwrap();
    assert_eq!(drawn.natural, (9000, 10));
    let png = &drawn.frames[0].0;
    let side = |at: usize| u32::from_be_bytes(png[at..at + 4].try_into().unwrap());
    assert_eq!(side(16), MAX_SIDE);
    assert_eq!(side(20), drawn.h);
    drop(std::fs::remove_dir_all(&dir));
}

#[test]
fn an_svg_draws_with_an_embedded_or_a_present_linked_image() {
    let dir = dir("svg-links");
    png(&dir.join("dot.png"), 2, 2);
    let path = dir.join("logo.svg");
    for image in [
        "<image href=\"data:image/png;base64,AAAA\" width=\"2\" height=\"2\"/>",
        "<image xlink:href=\"dot.png\" width=\"2\" height=\"2\"/>",
    ] {
        let svg = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" width=\"4\" height=\"4\">{image}</svg>"
        );
        std::fs::write(&path, svg).unwrap();
        assert!(decode(&path).is_ok(), "{image}");
    }
    drop(std::fs::remove_dir_all(&dir));
}
