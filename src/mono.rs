//! The black-and-white screen (Setup: Colors, Black & White): not only
//! the document but everything on the screen in shades of grey, as on a
//! monochrome display.  The boxes of the 6.x look get colours of their
//! own (`BOXES`); whatever colour is left in a drawn screen is turned
//! into grey by `apply`, keeping light text light and dark text dark and
//! the two always apart, and red letters (the mnemonics) underlined.

use crate::grid::{pal, Cell, Grid, Rgb, F_BOLD, F_UNDER};
use crate::ui::Wp;

/// Is the black-and-white screen chosen?
pub fn on(wp: &Wp) -> bool {
    wp.settings.colors == "mono"
}

/// The colours of the dialog boxes on the black-and-white screen (see
/// `dlg::STANDARD`): black on light grey, the letters black too (they are
/// underlined), the button Enter chooses white on black, the other buttons
/// black on white, the shadow dark grey.
pub const BOXES: [(u8, u8); 5] = [(0, 7), (0, 7), (15, 0), (0, 15), (8, 0)];

/// Text and background differ at least this much in brightness.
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
    if is_grey(fg) && is_grey(bg) {
        return (fg, bg, 0);
    }
    // light text on a darker ground stays so, and dark on light
    let light_text = lum(fg) > lum(bg);
    let nb = if is_grey(bg) {
        bg
    } else if light_text {
        pal::BLACK
    } else if lum(bg) >= 160 {
        pal::WHITE
    } else {
        pal::LGRAY
    };
    let mut nf = if is_grey(fg) {
        fg
    } else if lum(nb) >= 128 {
        pal::BLACK
    } else if lum(fg) >= 120 {
        pal::WHITE
    } else {
        pal::LGRAY
    };
    if (lum(nf) - lum(nb)).abs() < MIN_CONTRAST {
        nf = if lum(nb) >= 128 { pal::BLACK } else if nb == pal::BLACK { pal::LGRAY } else { pal::WHITE };
    }
    // red letters are the mnemonics (and titles) of menus and boxes
    let red = fg == pal::RED || fg == pal::LRED;
    let flags = if red && !light_text { F_UNDER | F_BOLD } else { 0 };
    (nf, nb, flags)
}

/// Turn a drawn screen into black and white.  The marker cells of Page
/// Mode (the pages are painted there) stay.  The letters of the boxes
/// (red in colour) become bold, and a letter on its own (a mnemonic, not
/// a title or a number) also underlined.
pub fn apply(g: &mut Grid) {
    let mn = crate::dlg::MN.fg;
    // (a letter of the box letters' colour, next to one, is part of a word)
    let is_mn: Vec<bool> = g.cells.iter().map(|c| c.fg == mn && c.ch.is_alphanumeric()).collect();
    let cols = g.cols.max(1);
    for (i, c) in g.cells.iter_mut().enumerate() {
        if c.bg == crate::pagemode::MARK || c.fg == crate::pagemode::MARK {
            continue;
        }
        let (fg, bg) = (crate::dlg::resolve(c.fg), crate::dlg::resolve(c.bg));
        let (fg, bg, add) = map(fg, bg);
        let letter = if is_mn[i] {
            let left = i % cols > 0 && is_mn[i - 1];
            let right = i % cols + 1 < cols && is_mn[i + 1];
            if left || right || c.ch.is_ascii_digit() { F_BOLD } else { F_UNDER | F_BOLD }
        } else if c.fg == mn {
            F_BOLD
        } else {
            0
        };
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
                assert!(is_grey(nf) && is_grey(nb), "{f:?} on {b:?}");
                if f != b && !(is_grey(f) && is_grey(b)) {
                    assert!((lum(nf) - lum(nb)).abs() >= MIN_CONTRAST, "{f:?} on {b:?} -> {nf:?} on {nb:?}");
                }
            }
        }
        // the 6.x look: red letters on grey underlined, white on red light on black
        assert_eq!(map(pal::RED, pal::LGRAY), (pal::BLACK, pal::LGRAY, F_UNDER | F_BOLD));
        assert_eq!(map(pal::WHITE, pal::RED), (pal::WHITE, pal::BLACK, 0));
        assert_eq!(map(pal::LGRAY, pal::BLUE), (pal::LGRAY, pal::BLACK, 0));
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

    /// Draw the screen: no hue anywhere, every character readable.
    fn grey_screen(wp: &Wp, what: &str) -> Grid {
        let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        for (i, c) in g.cells.iter().enumerate() {
            let at = (i % g.cols, i / g.cols);
            assert!(is_grey(c.fg) && is_grey(c.bg), "{what}: {c:?} at {at:?} has a hue\n{}", text(&g));
            if c.ch != ' ' && c.ch != '\0' {
                assert!((lum(c.fg) - lum(c.bg)).abs() >= MIN_CONTRAST, "{what}: {c:?} at {at:?} hard to read\n{}", text(&g));
            }
        }
        g
    }

    /// A row with box text (black on light grey) and letters in reverse
    /// (the chosen item or button, white on black).
    fn has_chosen(g: &Grid) -> bool {
        g.cells.chunks(g.cols).any(|r| {
            r.iter().any(|c| c.ch != ' ' && c.bg == pal::LGRAY && c.fg == pal::BLACK)
                && r.iter().any(|c| c.ch.is_alphabetic() && c.bg == pal::BLACK && c.fg == pal::WHITE)
        })
    }

    /// Mnemonic letters underlined in a box.
    fn has_letters(g: &Grid) -> bool {
        g.cells.iter().any(|c| c.ch.is_alphanumeric() && c.flags & F_UNDER != 0 && c.bg == pal::LGRAY && c.fg == pal::BLACK)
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
        assert!(has_chosen(&g) && has_letters(&g), "{}", text(&g));
        // a box with buttons: Line Format
        wp.input(Input::Char('1'));
        let g = grey_screen(&wp, "Line Format box");
        assert!(has_chosen(&g) && has_letters(&g), "{}", text(&g));
        // the menu bar with a pull-down open
        let mut wp = wp62(true);
        crate::menubar::open(&mut wp, Some(0));
        let g = grey_screen(&wp, "pull-down");
        assert!(has_chosen(&g) && has_letters(&g), "{}", text(&g));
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
        crate::dlg::set(false);
    }
}
