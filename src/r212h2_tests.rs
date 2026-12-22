//! Round 2.0.12: Screen Size at once and visibly, Keep Proportions, the
//! screen font (issues 47 and 54).

use crate::keys::{Func as F, Input};
use crate::render::Renderer;
use crate::ui::Wp;
use crate::winsize::*;

/// The settings folder of one test (other tests run at the same time).
fn own_dir() -> std::path::PathBuf {
    std::env::temp_dir().join(format!("bsw51_h2_{}_{:?}", std::process::id(), std::thread::current().id()).replace(['(', ')'], ""))
}

/// A program with settings of its own, not those of the other tests.
fn fresh(six: bool) -> Wp {
    crate::settings::TEST_DIR.with(|d| *d.borrow_mut() = Some(own_dir()));
    crate::dlg::set(six);
    crate::dlg::set_extras(true);
    let mut wp = Wp::new(80, 25);
    let mut s = crate::settings::Settings::parse("");
    s.interface = if six { "62" } else { "51" }.into();
    wp.settings = s;
    let _ = take_ask();
    wp
}

/// At its end a test that changed settings takes its folder away.
struct Usual;
impl Drop for Usual {
    fn drop(&mut self) {
        crate::settings::TEST_DIR.with(|d| *d.borrow_mut() = None);
        let _ = std::fs::remove_dir_all(own_dir());
        crate::dlg::set(false);
    }
}

fn keys(wp: &mut Wp, s: &str) {
    for c in s.chars() {
        wp.input(Input::Char(c));
    }
}

fn screen(wp: &Wp) -> String {
    let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    (0..g.rows).map(|r| (0..g.cols).map(|c| g.get(c, r).unwrap().ch).collect::<String>().trim_end().to_string() + "\n").collect()
}

fn geo() -> Geo {
    Geo { aspect: Renderer::new().cell_aspect(), margin: 4, fixed: None, zoom: 0, page_rows: None, wide: 0 }
}

fn room(now: (u32, u32)) -> Room {
    Room { now, min: (400, 250), max: (1824, 918), free: true }
}

const UP: Ask = Ask { px: 30, grow: true, start: false };

/// The height of the letters drawn in a window of that size.
fn drawn(g: &Geo, (w, h): (u32, u32)) -> usize {
    let mut r = Renderer::new();
    let (cols, rows) = g.grid(w as usize, h as usize);
    r.margin = g.margin(w as usize, h as usize);
    r.fit(w as usize, h as usize, cols, rows);
    r.cell_h
}

#[test]
fn larger_letters_make_the_window_larger() {
    let g = geo();
    let now = (1040, 650);
    assert_eq!(g.grid(1040, 650), (81, 25));
    let before = drawn(&g, now);
    // why nothing was seen: the letters of Automatic fill the window
    assert_eq!(drawn(&Geo { zoom: 30, ..g }, now), before);
    let Plan::Resize(to, 30) = plan(&g, UP, &room(now)) else { panic!("{:?}", plan(&g, UP, &room(now))) };
    assert!(to.0 > now.0 && to.1 > now.1, "{to:?}");
    // (Automatic in the larger window: the letters asked for, 80x25)
    assert_eq!((g.grid(to.0 as usize, to.1 as usize), drawn(&g, to)), ((80, 25), 30));
    // a window with room for them stays, and no side gets shorter
    assert_eq!(plan(&g, UP, &room((1500, 900))), Plan::Keep);
    let Plan::Resize(to, _) = plan(&g, UP, &room((1000, 900))) else { panic!() };
    assert_eq!(to.1, 900);
    // no further than the monitor; not by the wheel, not when maximized
    let Plan::Resize(to, px) = plan(&g, Ask { px: 80, ..UP }, &room(now)) else { panic!() };
    assert!(to.0 <= 1824 && to.1 <= 918 && px > 30 && px < 40, "{to:?} {px}");
    assert_eq!(plan(&g, Ask { px: 80, ..UP }, &room(to)), Plan::Limit);
    assert_eq!(plan(&g, Ask { grow: false, ..UP }, &room(now)), Plan::Limit);
    assert_eq!(plan(&g, UP, &Room { free: false, ..room(now) }), Plan::Limit);
}

#[test]
fn smaller_letters_show_more_text() {
    let g = geo();
    let now = (1040, 650);
    let mut px = drawn(&g, now) as u32;
    let mut grid = g.grid(1040, 650);
    for _ in 0..3 {
        px = next_px(px, Step::Smaller);
        let z = Geo { zoom: px, ..g };
        assert_eq!(plan(&z, Ask { px, ..UP }, &room(now)), Plan::Keep);
        let n = z.grid(1040, 650);
        assert!(n.0 > grid.0 && n.1 > grid.1, "{px}: {n:?} after {grid:?}");
        grid = n;
    }
    let z = Geo { zoom: next_px(px, Step::Smallest), ..g };
    assert_eq!((z.zoom, drawn(&z, now)), (8, 8));
}

/// `/ss=43,80` and Classic: the screen stays, its window changes.
#[test]
fn a_fixed_screen_takes_the_size_of_its_letters() {
    for fixed in [(80, 25), (80, 43), (132, 50)] {
        let g = Geo { fixed: Some(fixed), ..geo() };
        let now = g.need(16);
        for px in [12u32, 14, 17] {
            let Plan::Resize(to, p) = plan(&g, Ask { px, ..UP }, &room(now)) else { panic!("{fixed:?} {px}") };
            assert_eq!((to, p), (g.need(px), px));
            assert_eq!(drawn(&g, to), px as usize);
            assert_eq!(to.0 > now.0, px > 16);
        }
        // the smallest: as small as the window gets, in its shape
        let Plan::Resize(to, _) = plan(&g, Ask { px: 8, ..UP }, &room(now)) else { panic!() };
        assert!(to.0 >= 400 && to.1 >= 250 && to.0 < now.0, "{to:?}");
        assert_eq!(plan(&g, Ask { px: 14, ..UP }, &Room { free: false, ..room(now) }), Plan::Limit);
    }
}

#[test]
fn the_step_counts_from_the_letters_on_the_screen() {
    // a height the window had no room for does not count
    assert_eq!(px_now_for_test(60, false, Some(26)), 26);
    assert_eq!(px_now_for_test(22, false, Some(23)), 22);
    assert_eq!(px_now_for_test(0, false, Some(26)), 26);
    assert_eq!(px_now_for_test(22, true, Some(30)), 30);
    assert_eq!((next_px(26, Step::Larger), next_px(26, Step::Smaller), next_px(52, Step::Larger)), (30, 22, 60));
    assert_eq!((next_px(8, Step::Smaller), next_px(80, Step::Larger), next_px(26, Step::By(2))), (8, 80, 28));
    // the window stays on its monitor
    assert_eq!(on_monitor((800, 300), (1200, 800), (0, 0), (1920, 1080)), Some((720, 280)));
    assert_eq!(on_monitor((10, 10), (1200, 800), (0, 0), (1920, 1080)), None);
    assert_eq!(on_monitor((-1800, 50), (1200, 800), (-1920, 0), (1920, 1080)), None);
}

#[test]
fn the_menu_asks_the_window_and_leaves_the_ss_screen() {
    let _k = Usual;
    for (six, menu) in [(false, "25"), (true, "24")] {
        let mut wp = fresh(six);
        wp.input(Input::Func(F::Setup));
        keys(&mut wp, menu);
        keys(&mut wp, "4");
        assert!(take_ask().is_some_and(|a| a.grow && !a.start), "{six}");
        // the screen of /ss: larger letters leave its lines and the settings alone
        let mut wp = fresh(six);
        wp.screen_size = Some((43, 80));
        wp.input(Input::Func(F::Setup));
        keys(&mut wp, menu);
        keys(&mut wp, "5");
        assert!(take_ask().is_some());
        assert_eq!((wp.screen_size, wp.settings.zoom_px), (Some((43, 80)), 0));
        assert!(screen(&wp).contains("80x43 (/ss switch)"), "{}", screen(&wp));
        // Automatic takes its place, and says so on the screen
        keys(&mut wp, &menu[1..]);
        keys(&mut wp, "1");
        assert_eq!(wp.screen_size, None);
        assert!(screen(&wp).contains("/ss switch is left"), "{}", screen(&wp));
        // the smallest letters twice: said
        let mut wp = fresh(six);
        wp.settings.zoom_px = 8;
        step(&mut wp, Step::Smallest, true);
        assert_eq!((wp.message.as_deref(), take_ask()), (Some(NO_SMALLER), None));
    }
}

#[test]
fn keep_proportions_is_a_setting_off_at_first() {
    let _k = Usual;
    for (six, menu) in [(false, "25"), (true, "24")] {
        let mut wp = fresh(six);
        assert!(!wp.settings.keep_proportions);
        wp.input(Input::Func(F::Setup));
        keys(&mut wp, menu);
        assert!(screen(&wp).contains("Keep proportions"), "{}", screen(&wp));
        keys(&mut wp, "7y");
        assert!(wp.settings.keep_proportions, "{}", screen(&wp));
        keys(&mut wp, &menu[1..]);
        keys(&mut wp, "7n");
        assert!(!wp.settings.keep_proportions);
    }
    let s = crate::settings::Settings::parse("keep_proportions=yes\nscreen_font=Consolas\nwindow_text=30\n");
    let s = crate::settings::Settings::parse(&s.text());
    assert_eq!((s.keep_proportions, s.screen_font.as_str(), s.window_text), (true, "Consolas", 30));
}

/// While the frame is dragged the window has the shape of its text screen,
/// and the same columns and rows.
#[test]
fn the_window_keeps_its_shape() {
    for margin in [0, 4, 14] {
        for (fixed, cols, rows) in [(None, 80, 25), (None, 80, 33), (None, 80, 50), (None, 100, 25), (Some((80, 43)), 80, 43), (Some((132, 25)), 132, 25)] {
            let s = Shape { geo: Geo { fixed, margin, ..geo() }, cols, rows };
            for w in (700..2400).step_by(37) {
                let h = s.height_for(w);
                assert_eq!(s.geo.grid(w as usize, h as usize), (cols, rows), "{margin} {cols}x{rows}: {w}x{h}");
                let w2 = s.width_for(h);
                assert_eq!(s.geo.grid(w2 as usize, h as usize), (cols, rows), "{margin} {cols}x{rows}: {w2}x{h}");
                assert!(w2.abs_diff(w) <= 14, "{w} {w2}");
                // the letters in their own proportions
                let cell = (w as f32 / cols as f32) / (h as f32 / rows as f32);
                assert!((cell / s.geo.aspect - 1.0).abs() < 0.06, "{cell}");
            }
        }
    }
    let s = Shape { geo: geo(), cols: 80, rows: 25 };
    let frame = (16, 39);
    let r = [100, 100, 1316, 700];
    // the right edge: the height follows, below; the upper left corner: above
    let lim = Limits { area: [-4000, -3000, 4000, 3000], now: (1216, 600), min: (400, 250) };
    let a = sizing(2, r, frame, &s, &lim);
    assert_eq!((a[0], a[1], a[2], a[3]), (100, 100, 1316, 100 + 39 + s.height_for(1200) as i32));
    let a = sizing(TOP_LEFT, r, frame, &s, &lim);
    assert_eq!((a[0], a[1], a[2], a[3]), (100, 700 - 39 - s.height_for(1200) as i32, 1316, 700));
    // the lower edge: the width follows
    let a = sizing(BOTTOM, r, frame, &s, &lim);
    assert_eq!((a[0], a[1], a[2], a[3]), (100, 100, 100 + 16 + s.width_for(561) as i32, 700));
    // put right after the resizing (not on Windows): once, then it stays
    let big = (3000, 2000);
    let to = s.correct((1040, 650), (1040, 900), big).unwrap();
    assert_eq!(to, (s.width_for(900), 900));
    assert_eq!(s.correct((1040, 900), to, big), None);
    let to = s.correct((1040, 650), (1400, 650), (1800, 700)).unwrap();
    assert!(to.1 <= 700, "{to:?}");
}

fn mono_file() -> String {
    format!("{}/assets/fonts/DejaVuSansMono.ttf", env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn a_font_file_becomes_the_screen_font() {
    crate::screenfont::check_styles();
    let mut r = Renderer::new();
    let aspect = r.cell_aspect();
    r.set_font(&mono_file()).unwrap();
    assert_eq!(r.cell_aspect(), aspect);
    // gone, no font: the built-in one, and the reason
    assert!(r.set_font("/no/such/font.ttf").unwrap_err().contains("not there"));
    assert!(r.set_font("No Such Family 51").unwrap_err().contains("not there"));
    let toml = format!("{}/Cargo.toml", env!("CARGO_MANIFEST_DIR"));
    assert!(r.set_font(&toml).unwrap_err().contains("not a font"));
    assert_eq!(r.cell_aspect(), aspect);
    // a font of the system that is not monospaced (where there is one)
    if crate::fonts::installed().iter().any(|f| f.family == "Arial") {
        assert_eq!(r.set_font("Arial").unwrap_err(), "Arial is not monospaced");
    }
    // Consolas (Windows): cells of its own, and every character of the
    // screen is there, from the built-in font where Consolas lacks it
    if crate::fonts::installed().iter().any(|f| f.family == "Consolas") {
        r.set_font("Consolas").unwrap();
        assert!((r.cell_aspect() - aspect).abs() > 0.01);
        let mut g = crate::grid::Grid::new(80, 25, crate::grid::Style::new(crate::grid::pal::WHITE, crate::grid::pal::BLACK));
        let st = crate::grid::Style::new(crate::grid::pal::WHITE, crate::grid::pal::BLACK);
        let signs = ['A', 'é', '─', '☺', '♪', '↵', '▲', '■', 'Ω'];
        for (n, c) in signs.iter().enumerate() {
            g.text(2 * n, 0, &c.to_string(), st);
        }
        let mut buf = vec![0u32; 1040 * 650];
        r.fit(1040, 650, 80, 25);
        r.render(&g, &mut buf, 1040, 650, false, 0);
        for n in 0..signs.len() {
            let ink = |col: usize| (0..r.cell_h).flat_map(|y| (0..r.cell_w).map(move |x| (x, y))).filter(|(x, y)| buf[(r.off_y + y) * 1040 + r.off_x + col * r.cell_w + x] != 0).count();
            assert!(ink(2 * n) > 3, "{}", signs[n]);
            // nothing runs far into the next cell
            assert!(ink(2 * n + 1) <= r.cell_h, "{} {}", signs[n], ink(2 * n + 1));
        }
    }
}

#[test]
fn the_screen_font_is_chosen_in_setup() {
    let _k = Usual;
    for (six, menu) in [(false, "223"), (true, "223")] {
        let mut wp = fresh(six);
        wp.input(Input::Func(F::Setup));
        keys(&mut wp, menu);
        let s = screen(&wp);
        assert!(s.contains("Screen Font") && s.contains("* DejaVu Sans Mono (built in)") && s.contains("Font File"), "{s}");
        // a font file by its name
        keys(&mut wp, "2");
        keys(&mut wp, &mono_file());
        wp.input(Input::Func(F::Enter));
        assert_eq!(wp.settings.screen_font, mono_file());
        assert!(screen(&wp).contains("Screen font: "), "{}", screen(&wp));
        // one that is not there: said, and the font stays
        keys(&mut wp, "2");
        keys(&mut wp, "/no/such.ttf");
        wp.input(Input::Func(F::Enter));
        assert_eq!(wp.settings.screen_font, mono_file());
        assert!(screen(&wp).contains("is not there"), "{}", screen(&wp));
        // back to the built-in font
        wp.input(Input::Func(F::Home));
        wp.input(Input::Func(F::Up));
        keys(&mut wp, "1");
        assert_eq!(wp.settings.screen_font, "", "{}", screen(&wp));
    }
    // the 5.1 menus without the extras: as before
    let mut wp = fresh(false);
    crate::dlg::set_extras(false);
    wp.input(Input::Func(F::Setup));
    keys(&mut wp, "22");
    assert!(!screen(&wp).contains("Screen Font..."), "{}", screen(&wp));
    crate::dlg::set_extras(true);
}

/// The built-in font file with the letters of the keyboard on other glyphs
/// (`by` further on in the font): a font of signs, made here so that the
/// test does not depend on the fonts of the machine.
fn font_of_signs(by: u16) -> Vec<u8> {
    let mut d = std::fs::read(mono_file()).unwrap();
    let be16 = |d: &[u8], o: usize| u16::from_be_bytes([d[o], d[o + 1]]);
    let be32 = |d: &[u8], o: usize| u32::from_be_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]]);
    let cmap = (0..be16(&d, 4) as usize).map(|k| 12 + 16 * k).find(|&o| &d[o..o + 4] == b"cmap").map(|o| be32(&d, o + 8) as usize).unwrap();
    let mut tables: Vec<usize> = (0..be16(&d, cmap + 2) as usize).map(|k| cmap + be32(&d, cmap + 4 + 8 * k + 4) as usize).collect();
    tables.sort();
    tables.dedup();
    let mut moved = 0;
    for t in tables {
        match be16(&d, t) {
            4 => {
                let n = be16(&d, t + 6) as usize; // twice the segments
                for k in (0..n).step_by(2) {
                    let (end, start, offset) = (be16(&d, t + 14 + k), be16(&d, t + 16 + n + k), be16(&d, t + 16 + 3 * n + k));
                    if start <= 0x7e && end >= 0x21 && offset == 0 {
                        let at = t + 16 + 2 * n + k;
                        let delta = be16(&d, at).wrapping_add(by);
                        d[at..at + 2].copy_from_slice(&delta.to_be_bytes());
                        moved += 1;
                    }
                }
            }
            12 => {
                for k in 0..be32(&d, t + 12) as usize {
                    let g = t + 16 + 12 * k;
                    if be32(&d, g) <= 0x7e && be32(&d, g + 4) >= 0x21 {
                        let glyph = be32(&d, g + 8) + by as u32;
                        d[g + 8..g + 12].copy_from_slice(&glyph.to_be_bytes());
                        moved += 1;
                    }
                }
            }
            _ => {}
        }
    }
    assert!(moved > 0);
    d
}

/// A font of signs in the place of the letters is refused: the screen, and
/// the way back to another font, could not be read.
#[test]
fn a_font_of_signs_is_refused() {
    assert!(crate::screenfont::score(&std::fs::read(mono_file()).unwrap()) > 0.99);
    let signs = font_of_signs(1500);
    println!("{}", crate::screenfont::score(&signs));
    let dir = own_dir();
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("signs.ttf");
    std::fs::write(&file, signs).unwrap();
    let why = crate::screenfont::load(&file.to_string_lossy()).err();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(why.as_ref().is_some_and(|w| w.ends_with("has signs in the place of the letters")), "{why:?}");
}
