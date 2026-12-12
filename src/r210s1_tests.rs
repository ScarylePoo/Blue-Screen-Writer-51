//! Round 2.0.10 (S1): the zoom keys in Print Preview (issue 23, last
//! comment).

use crate::app::{pad_zoom_delta, zoom_delta};
use crate::keys::{Func, Input, KeyIn, Mods, K};
use crate::ui::Wp;

fn key(k: K, shift: bool, ctrl: bool, alt: bool) -> KeyIn {
    KeyIn { k, m: Mods { shift, ctrl, alt } }
}

/// Every form of Ctrl-plus, Ctrl-minus and Ctrl-0 the keyboards give is a
/// zoom key; plain Ctrl-minus stays the soft hyphen, AltGr is typing.
#[test]
fn every_form_of_ctrl_plus_is_a_zoom_key() {
    for (k, shift) in [('=', false), ('=', true), ('+', false), ('+', true)] {
        assert_eq!(zoom_delta(&key(K::Char(k), shift, true, false)), Some(1), "Ctrl {k} shift {shift}");
    }
    assert_eq!(zoom_delta(&key(K::Char('-'), true, true, false)), Some(-1));
    assert_eq!(zoom_delta(&key(K::Char('_'), true, true, false)), Some(-1));
    assert_eq!(zoom_delta(&key(K::Char('0'), false, true, false)), Some(0));
    assert_eq!(zoom_delta(&key(K::Char('-'), false, true, false)), None);
    assert_eq!(zoom_delta(&key(K::Char('+'), false, true, true)), None);
    assert_eq!(zoom_delta(&key(K::Char('+'), false, false, false)), None);
    // the grey + and - of the number pad with Ctrl: where the screen zooms
    assert_eq!(pad_zoom_delta(&key(K::PadPlus, false, true, false)), Some(1));
    assert_eq!(pad_zoom_delta(&key(K::PadMinus, false, true, false)), Some(-1));
    assert_eq!(pad_zoom_delta(&key(K::PadPlus, false, false, false)), None);
}

/// View Document opened the ways of 5.1 (Shift-F7 6 and the pull-down
/// menu) and Print Preview of 6.2: the screen on top takes the zoom keys,
/// so the letters of the screen keep their size.  (In 5.1 View Document is
/// wrapped as a screen under Print, `screens::ExitAll`, which did not pass
/// the zoom keys and the wheel on: Ctrl-+ grew the letters instead.)
#[test]
fn the_preview_takes_the_zoom_keys_however_it_was_opened() {
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    for boxes in [false, true] {
        crate::dlg::set(boxes);
        for how in 0..2 {
            let mut wp = Wp::new(80, 25);
            if boxes {
                wp.settings.interface = "62".into();
            }
            for c in "some text".chars() {
                wp.input(Input::Char(c));
            }
            if how == 0 {
                wp.input(Input::Func(Func::Print));
                wp.input(Input::Char(if boxes { 'v' } else { '6' }));
            } else {
                assert!(crate::menubar::run_path(&mut wp, if boxes { "File > Print Preview" } else { "File > Print" }));
                if !boxes {
                    wp.input(Input::Char('6'));
                }
            }
            let size = wp.settings.zoom_px;
            assert!(wp.screen_zoom(1), "boxes {boxes} way {how}");
            assert!(wp.screen_zoom(-1) && wp.screen_zoom(0));
            assert_eq!(wp.settings.zoom_px, size);
            // Ctrl-minus (the soft hyphen) goes there too
            wp.input(Input::Func(Func::SoftHyphen));
            assert!(wp.has_screens());
        }
    }
    crate::dlg::set(false);
}
