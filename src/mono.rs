//! The black-and-white screen (Setup: Colors, Black & White): not only
//! the document but everything on the screen in black and white, as on a
//! monochrome display (and as 6.2 shows itself there).  The boxes of the
//! 6.x look get colours of their own (`BOXES`): white text on black, the
//! mnemonic letters bright, the chosen item or button in reverse, the
//! buttons between parentheses (`dlg::button`).  Whatever colour is left
//! in a drawn screen is turned into black and white by `apply`: text on
//! black, or black on white (reverse) where the text was darker than its
//! ground, so that no grey ground is left; red letters (the mnemonics)
//! bold.

use crate::grid::{pal, Cell, Grid, Rgb, F_BOLD};
use crate::ui::Wp;

/// Is the black-and-white screen chosen?
pub fn on(wp: &Wp) -> bool {
    wp.settings.colors == "mono"
}

/// The colours of the dialog boxes on the black-and-white screen (see
/// `dlg::STANDARD`): light grey (normal white) on black, the letters
/// bright white (and bold), the item or button Enter chooses black on
/// white, the fields black on white too, the shadow not seen.
pub const BOXES: [(u8, u8); 5] = [(7, 0), (15, 0), (0, 15), (0, 15), (7, 0)];

/// Text and background differ at least this much in brightness.
#[cfg(test)]
const MIN_CONTRAST: i32 = 80;

fn rgb(c: u32) -> (i32, i32, i32) {
    ((c >> 16 & 255) as i32, (c >> 8 & 255) as i32, (c & 255) as i32)
}

/// Is `c` a grey (no hue)?
pub fn is_grey(c: Rgb) -> bool {
    let (r, g, b) = rgb(c.0);
    r == g && g == b
}

/// Brightness 0-255.
pub fn lum(c: Rgb) -> i32 {
    let (r, g, b) = rgb(c.0);
    (r * 299 + g * 587 + b * 114) / 1000
}

/// Text in `fg` on `bg` (real colours) on the black-and-white screen;
/// with the flags to add.
pub fn map(fg: Rgb, bg: Rgb) -> (Rgb, Rgb, u8) {
    // light text on a darker ground: on black; dark text on a lighter
    // ground: black on white (reverse); nothing on a grey ground
    let light_text = lum(fg) > lum(bg) || (fg == bg && lum(bg) < 128);
    // red letters are the mnemonics (and titles) of menus and boxes: bright, bold
    let red = fg == pal::RED || fg == pal::LRED;
    let (nf, nb) = if light_text {
        let nf = if red || fg == pal::WHITE || (!is_grey(fg) && lum(fg) >= 160) {
            pal::WHITE
        } else if fg == pal::DGRAY {
            pal::DGRAY
        } else {
            pal::LGRAY
        };
        (nf, pal::BLACK)
    } else {
        (if fg == pal::DGRAY { pal::DGRAY } else { pal::BLACK }, pal::WHITE)
    };
    // (a ground without text, text and ground of one colour, stays so)
    let nf = if fg == bg { nb } else { nf };
    (nf, nb, if red { F_BOLD } else { 0 })
}

/// Turn a drawn screen into black and white.  The marker cells of Page
/// Mode (the pages are painted there) stay.  The letters of the boxes
/// (red in colour) become bold: the mnemonics, titles and numbers.
pub fn apply(g: &mut Grid) {
    let mn = crate::dlg::MN.fg;
    for c in g.cells.iter_mut() {
        if c.bg == crate::pagemode::MARK || c.fg == crate::pagemode::MARK {
            continue;
        }
        let letter = if c.fg == mn { F_BOLD } else { 0 };
        let (fg, bg) = (crate::dlg::resolve(c.fg), crate::dlg::resolve(c.bg));
        let (fg, bg, add) = map(fg, bg);
        // (no underline marks a letter: 6.2 shows none on a monochrome screen)
        *c = Cell { ch: c.ch, fg, bg, flags: c.flags | add | letter };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_colour_pair_becomes_a_readable_grey() {
        for f in pal::ALL {
            for b in pal::ALL {
                let (nf, nb, _) = map(f, b);
                assert!(is_grey(nf) && (nb == pal::BLACK || nb == pal::WHITE), "{f:?} on {b:?}");
                if f != b {
                    assert!((lum(nf) - lum(nb)).abs() >= MIN_CONTRAST, "{f:?} on {b:?} -> {nf:?} on {nb:?}");
                }
            }
        }
        // red letters on grey bold in reverse, white on red light on black,
        // a grey ground black or white
        assert_eq!(map(pal::RED, pal::LGRAY), (pal::BLACK, pal::WHITE, F_BOLD));
        assert_eq!(map(pal::WHITE, pal::RED), (pal::WHITE, pal::BLACK, 0));
        assert_eq!(map(pal::LGRAY, pal::BLUE), (pal::LGRAY, pal::BLACK, 0));
        assert_eq!(map(pal::BLACK, pal::LGRAY), (pal::BLACK, pal::WHITE, 0));
        assert_eq!(map(pal::WHITE, pal::DGRAY), (pal::WHITE, pal::BLACK, 0));
        assert_eq!(map(pal::DGRAY, pal::BLACK), (pal::DGRAY, pal::BLACK, 0));
    }

    use crate::grid::Grid;
    use crate::keys::{Func as F, Input};

    fn wp62(boxes: bool) -> Wp {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        let mut wp = Wp::new(80, 25);
        crate::dlg::set(boxes);
        if boxes {
            wp.settings.interface = "62".into();
        }
        wp.settings.colors = "mono".into();
        wp.settings.button_bar = true;
        wp.settings.ribbon = true;
        wp.settings.outline_bar = true;
        wp.settings.ruler = true;
        wp.apply_doc_theme();
        for c in "some text".chars() {
            wp.input(Input::Char(c));
        }
        wp.after_edit();
        wp
    }

    fn text(g: &Grid) -> String {
        g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>()).collect::<Vec<_>>().join("\n")
    }

    /// Draw the screen: black and white grounds only, no hue, no
    /// underline, every character readable.
    fn grey_screen(wp: &Wp, what: &str) -> Grid {
        let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        for (i, c) in g.cells.iter().enumerate() {
            let at = (i % g.cols, i / g.cols);
            assert!(is_grey(c.fg) && (c.bg == pal::BLACK || c.bg == pal::WHITE), "{what}: {c:?} at {at:?} has a hue or a grey ground\n{}", text(&g));
            assert!(c.flags & crate::grid::F_UNDER == 0, "{what}: {c:?} at {at:?} underlined\n{}", text(&g));
            if c.ch != ' ' && c.ch != '\0' {
                assert!((lum(c.fg) - lum(c.bg)).abs() >= MIN_CONTRAST, "{what}: {c:?} at {at:?} hard to read\n{}", text(&g));
            }
        }
        g
    }

    /// A row with box text (light grey on black) and letters in reverse
    /// (the chosen item or button, black on white).
    fn has_chosen(g: &Grid) -> bool {
        g.cells.chunks(g.cols).any(|r| {
            r.iter().any(|c| c.ch != ' ' && c.bg == pal::BLACK && c.fg == pal::LGRAY)
                && r.iter().any(|c| c.ch.is_alphabetic() && c.bg == pal::WHITE && c.fg == pal::BLACK)
        })
    }

    /// Mnemonic letters bright (bold) in a box or menu.
    fn has_letters(g: &Grid) -> bool {
        g.cells.iter().any(|c| c.ch.is_alphabetic() && c.bg == pal::BLACK && c.fg == pal::WHITE)
    }

    #[test]
    fn black_and_white_covers_the_boxes_menus_and_bars() {
        // the editing screen of the 6.2 look with all its bars
        let wp = wp62(true);
        let g = grey_screen(&wp, "bars");
        assert!(text(&g).contains("some text"));
        // a box: Format
        let mut wp = wp62(true);
        wp.input(Input::Func(F::Format));
        let g = grey_screen(&wp, "Format box");
        assert!(text(&g).contains("Line..."), "{}", text(&g));
        assert!(g.cells.iter().any(|c| c.ch == 'L' && c.fg == pal::WHITE && c.flags & F_BOLD != 0), "{}", text(&g));
        assert!(has_chosen(&g) && has_letters(&g), "{}", text(&g));
        // a box with buttons: Line Format
        wp.input(Input::Char('1'));
        let g = grey_screen(&wp, "Line Format box");
        assert!(has_chosen(&g) && has_letters(&g), "{}", text(&g));
        // its button between parentheses, the chosen one in reverse
        let t = text(&g);
        let (r, line) = t.lines().enumerate().find(|(_, l)| l.contains("( Close )")).unwrap_or_else(|| panic!("{t}"));
        let c = line.chars().position(|c| c == '(').unwrap();
        let cell = |k: usize| g.cells[r * g.cols + c + k];
        assert!(cell(0).bg == pal::BLACK && cell(2).bg == pal::WHITE && cell(2).fg == pal::BLACK && cell(8).bg == pal::BLACK, "{t}");
        // the menu bar with a pull-down open
        let mut wp = wp62(true);
        crate::menubar::open(&mut wp, Some(0));
        let g = grey_screen(&wp, "pull-down");
        assert!(has_chosen(&g), "{}", text(&g));
        assert!(has_letters(&g), "{}", text(&g));
        // the next item down is chosen now: its row changes
        let before = g.cells.clone();
        wp.input(Input::Func(F::Down));
        let g = grey_screen(&wp, "pull-down, next item");
        assert!(has_chosen(&g) && g.cells != before);
        // Setup and Font
        for f in [F::Setup, F::Font] {
            let mut wp = wp62(true);
            wp.input(Input::Func(f));
            let g = grey_screen(&wp, &format!("{f:?}"));
            assert!(has_chosen(&g), "{f:?}\n{}", text(&g));
        }
        // the 5.1 look: the Format menu and the menu bar
        let mut wp = wp62(false);
        wp.input(Input::Func(F::Format));
        let g = grey_screen(&wp, "5.1 Format");
        assert!(text(&g).contains("Format"));
        let mut wp = wp62(false);
        crate::menubar::open(&mut wp, Some(1));
        grey_screen(&wp, "5.1 pull-down");
        crate::dlg::set(false);
        // other colours keep theirs
        let mut wp = wp62(true);
        wp.settings.colors = "her".into();
        wp.apply_doc_theme();
        wp.input(Input::Func(F::Format));
        let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        assert!(g.cells.iter().any(|c| c.fg == crate::dlg::MN.fg));
        assert!(!text(&g).contains("( Close )") && text(&g).contains(" Close "), "{}", text(&g));
        crate::dlg::set(false);
    }
}
