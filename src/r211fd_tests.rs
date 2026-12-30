//! Round 2.0.11 (FD): Replace with Block on replaces in the block only,
//! in both interfaces, as the real 5.1 and 6.2 do (measured): from the
//! start of the block forward, whichever way the block was made and the
//! search was asked; a match counts when it starts in the block (the
//! character at the cursor of a block made forward is not in it); the
//! end of the block moves with replacements longer or shorter than the
//! match; the block goes off; the cursor stands behind the last
//! replacement, or where it stood when nothing was found.  Extended
//! replace with Block on replaces in the block's text only (the notes are
//! not entered).  Plain search with Block on still extends the block.

use crate::doc::{Code, El, FontSpec};
use crate::keys::{Func as F, Input};
use crate::ui::Wp;

fn c(x: char) -> Input {
    Input::Char(x)
}
fn f(x: F) -> Input {
    Input::Func(x)
}

fn fresh() -> Wp {
    crate::dlg::set(false);
    crate::dlg::set_extras(false);
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
    let mut wp = Wp::new(80, 25);
    wp.settings.interface = "51".into();
    wp.cwd = std::env::temp_dir();
    wp
}

fn typed(wp: &mut Wp, s: &str) {
    for ch in s.chars() {
        wp.input(if ch == '\n' { f(F::Enter) } else { c(ch) });
    }
}

fn press(wp: &mut Wp, keys: &[Input]) {
    for k in keys {
        wp.input(k.clone());
    }
}

/// The document: characters, codes in brackets.
fn text(wp: &Wp) -> String {
    wp.ed_ref()
        .doc
        .els
        .iter()
        .map(|e| match e {
            El::Ch(c) => c.to_string(),
            El::Code(c) => crate::reveal::code_text(c),
        })
        .collect()
}

const DOC: &str = "aa1 aa2 aa3 aa4 aa5 aa6";

/// The two interfaces.
#[derive(Clone, Copy, Debug)]
enum I {
    W51,
    W62,
}
const BOTH: [I; 2] = [I::W51, I::W62];

/// A document typed in the interface `i`.
fn doc(i: I, s: &str) -> Wp {
    let mut wp = fresh();
    typed(&mut wp, s);
    switch(&mut wp, i);
    wp
}

fn switch(wp: &mut Wp, i: I) {
    let on = matches!(i, I::W62);
    crate::dlg::set(on);
    wp.settings.interface = if on { "62" } else { "51" }.into();
}

/// Block on from `from` to `to` (made with the arrow keys from `from`).
fn block(wp: &mut Wp, from: usize, to: usize) {
    wp.ed().cursor = from;
    wp.input(f(F::Block));
    let k = if to >= from { F::Right } else { F::Left };
    for _ in 0..from.abs_diff(to) {
        wp.input(f(k));
    }
    assert_eq!(wp.ed_ref().block_range(), Some((from.min(to), from.max(to))));
}

/// Alt-F2 (Home, Alt-F2 when `ext`), `find`, `rep`; with Confirm the
/// answers in `yes` are given in turn, then the rest is left with Esc.
fn replace(wp: &mut Wp, i: I, ext: bool, confirm: bool, find: &str, rep: &str, yes: &[bool]) {
    // (the check boxes of 6.2 as a fresh box has them)
    let mut o = crate::search62::opts();
    (o.confirm, o.backward) = (false, false);
    crate::search62::set_opts(o);
    if ext {
        wp.input(f(F::Home));
    }
    wp.input(f(F::Replace));
    match i {
        I::W51 => {
            wp.input(c(if confirm { 'y' } else { 'n' }));
            typed(wp, find);
            wp.input(f(F::SearchFwd));
            typed(wp, rep);
            wp.input(f(F::SearchFwd));
        }
        I::W62 => {
            typed(wp, find);
            wp.input(f(F::SearchFwd));
            typed(wp, rep);
            if confirm {
                // (Tab to the check boxes; F: Confirm Replacement)
                press(wp, &[f(F::Tab), c('f')]);
            }
            wp.input(f(F::SearchFwd));
        }
    }
    for &y in yes {
        wp.input(c(if y { 'y' } else { 'n' }));
    }
    if confirm && wp.has_screens() {
        wp.input(f(F::Cancel));
    }
    wp.message = None;
}

fn end(i: I) {
    if matches!(i, I::W62) {
        crate::dlg::set(false);
    }
}

/// A block made forward and one made backward: the two matches in the
/// block are replaced, the match at the cursor of the forward block is not.
#[test]
fn a_replace_with_block_on_stays_in_the_block() {
    for i in BOTH {
        for (from, to) in [(4, 12), (12, 4)] {
            let mut wp = doc(i, DOC);
            block(&mut wp, from, to);
            replace(&mut wp, i, false, false, "aa", "Z", &[]);
            assert_eq!(text(&wp), "aa1 Z2 Z3 aa4 aa5 aa6", "{i:?} {from}-{to}");
            assert!(!wp.has_screens(), "{i:?}");
            assert_eq!(wp.ed_ref().block_anchor, None, "{i:?}: the block goes off");
            assert_eq!(wp.ed_ref().cursor, 8, "{i:?} {from}-{to}: behind the last replacement");
            end(i);
        }
    }
}

/// Without a block the replace goes on to the end of the document, as before.
#[test]
fn without_a_block_nothing_changes() {
    for i in BOTH {
        let mut wp = doc(i, DOC);
        wp.ed().cursor = 4;
        replace(&mut wp, i, false, false, "aa", "Z", &[]);
        assert_eq!(text(&wp), "aa1 Z2 Z3 Z4 Z5 Z6", "{i:?}");
        assert_eq!(wp.ed_ref().cursor, 17, "{i:?}");
        end(i);
    }
}

/// With Confirm only the matches in the block are asked about.
#[test]
fn confirm_asks_only_in_the_block() {
    for i in BOTH {
        for (from, to) in [(4, 12), (12, 4)] {
            let mut wp = doc(i, DOC);
            block(&mut wp, from, to);
            replace(&mut wp, i, false, true, "aa", "Z", &[true, true]);
            assert!(!wp.has_screens(), "{i:?}: no third question");
            assert_eq!(text(&wp), "aa1 Z2 Z3 aa4 aa5 aa6", "{i:?}");
            assert_eq!(wp.ed_ref().block_anchor, None, "{i:?}");
            assert_eq!(wp.ed_ref().cursor, 8, "{i:?}");
            // No to the first, Yes to the second
            let mut wp = doc(i, DOC);
            block(&mut wp, from, to);
            replace(&mut wp, i, false, true, "aa", "Z", &[false, true]);
            assert!(!wp.has_screens(), "{i:?}");
            assert_eq!(text(&wp), "aa1 aa2 Z3 aa4 aa5 aa6", "{i:?}");
            end(i);
        }
    }
}

/// A match that starts in the block and ends behind it is replaced; one
/// that starts before the block is not (as the real 5.1; the real 6.2
/// also replaces one that starts before the block's end, measured).
#[test]
fn a_match_across_the_edge_of_the_block() {
    for i in BOTH {
        let mut wp = doc(i, DOC);
        block(&mut wp, 4, 13);
        replace(&mut wp, i, false, false, "aa", "Z", &[]);
        assert_eq!(text(&wp), "aa1 Z2 Z3 Z4 aa5 aa6", "{i:?}: the end");
        let mut wp = doc(i, DOC);
        block(&mut wp, 5, 12);
        replace(&mut wp, i, false, false, "aa", "Z", &[]);
        assert_eq!(text(&wp), "aa1 aa2 Z3 aa4 aa5 aa6", "{i:?}: the start");
        assert_eq!(wp.ed_ref().cursor, 9, "{i:?}");
        end(i);
    }
}

/// Replace backward with a block replaces forward in the block (the
/// Backward Search check box of 6.2; measured in both programs).
#[test]
fn backward_with_a_block_is_the_block_forward() {
    let i = I::W62;
    let mut wp = doc(i, DOC);
    block(&mut wp, 4, 12);
    wp.input(f(F::Replace));
    typed(&mut wp, "aa");
    wp.input(f(F::SearchFwd));
    typed(&mut wp, "Z");
    press(&mut wp, &[f(F::Tab), c('b'), f(F::SearchFwd)]);
    assert!(crate::search62::opts().backward);
    assert_eq!(text(&wp), "aa1 Z2 Z3 aa4 aa5 aa6");
    assert_eq!(wp.ed_ref().cursor, 8);
    let mut o = crate::search62::opts();
    o.backward = false;
    crate::search62::set_opts(o);
    end(i);
    // the engine itself, as the 5.1 macros and Up at the prompt reach it
    let mut wp = doc(I::W51, DOC);
    block(&mut wp, 12, 4);
    wp.last_search = crate::search62::parse("aa");
    wp.last_replace = crate::search62::parse("Z");
    assert_eq!(crate::search62::replace_all(&mut wp, false), 2);
    assert_eq!(text(&wp), "aa1 Z2 Z3 aa4 aa5 aa6");
}

/// A longer and a shorter replacement: the end of the block moves with
/// the text, so the same matches are replaced.
#[test]
fn the_end_of_the_block_moves_with_the_replacements() {
    for i in BOTH {
        let mut wp = doc(i, DOC);
        block(&mut wp, 4, 16);
        replace(&mut wp, i, false, false, "aa", "QQQQQ", &[]);
        assert_eq!(text(&wp), "aa1 QQQQQ2 QQQQQ3 QQQQQ4 aa5 aa6", "{i:?}");
        assert_eq!(wp.ed_ref().cursor, 23, "{i:?}");
        let mut wp = doc(i, DOC);
        block(&mut wp, 4, 16);
        replace(&mut wp, i, false, false, "aa", "Z", &[]);
        assert_eq!(text(&wp), "aa1 Z2 Z3 Z4 aa5 aa6", "{i:?}");
        // with Confirm too
        let mut wp = doc(i, DOC);
        block(&mut wp, 4, 16);
        replace(&mut wp, i, false, true, "aa", "QQQQQ", &[true, true, true]);
        assert!(!wp.has_screens(), "{i:?}");
        assert_eq!(text(&wp), "aa1 QQQQQ2 QQQQQ3 QQQQQ4 aa5 aa6", "{i:?}");
        let mut wp = doc(i, DOC);
        block(&mut wp, 4, 16);
        replace(&mut wp, i, false, true, "aa", "", &[true, true, true]);
        assert!(!wp.has_screens(), "{i:?}");
        assert_eq!(text(&wp), "aa1 2 3 4 aa5 aa6", "{i:?}");
        end(i);
    }
}

/// Replace with nothing deletes in the block only.
#[test]
fn replace_with_nothing_in_a_block() {
    for i in BOTH {
        let mut wp = doc(i, DOC);
        block(&mut wp, 4, 12);
        replace(&mut wp, i, false, false, "aa", "", &[]);
        assert_eq!(text(&wp), "aa1 2 3 aa4 aa5 aa6", "{i:?}");
        end(i);
    }
}

/// Nothing in the block: nothing is replaced (not the matches behind it),
/// the block goes off, the cursor stays.
#[test]
fn nothing_in_the_block() {
    for i in BOTH {
        for confirm in [false, true] {
            let mut wp = doc(i, "aa1 bb2 aa3");
            block(&mut wp, 4, 8);
            replace(&mut wp, i, false, confirm, "aa", "Z", &[]);
            assert_eq!(text(&wp), "aa1 bb2 aa3", "{i:?} {confirm}");
            assert!(!wp.has_screens(), "{i:?} {confirm}");
            assert_eq!(wp.ed_ref().block_anchor, None, "{i:?} {confirm}");
            assert_eq!(wp.ed_ref().cursor, 8, "{i:?} {confirm}");
            end(i);
        }
    }
}

/// Extended replace (Home, Alt-F2; 6.2: Extended Search checked) with a
/// block: the block's text only, a note in the block keeps its text
/// (measured on the real 5.1); without a block the note is replaced in.
#[test]
fn extended_replace_with_a_block() {
    let make = || {
        let mut wp = fresh();
        typed(&mut wp, "aa1 aa2");
        press(&mut wp, &[f(F::Footnote), c('1'), c('1')]);
        typed(&mut wp, "aa8");
        wp.input(f(F::Exit));
        typed(&mut wp, " aa3 aa4");
        let t = text(&wp);
        assert!(t.starts_with("aa1 aa2[Footnote") && t.contains("aa8") && t.ends_with("] aa3 aa4"), "{t}");
        wp
    };
    for i in BOTH {
        for confirm in [false, true] {
            let mut wp = make();
            switch(&mut wp, i);
            let n = wp.ed_ref().doc.els.len();
            block(&mut wp, 4, n);
            replace(&mut wp, i, true, confirm, "aa", "Z", if confirm { &[true; 3] } else { &[] });
            let t = text(&wp);
            assert!(t.starts_with("aa1 Z2[Footnote") && t.contains("aa8") && t.ends_with("] Z3 Z4"), "{i:?} {confirm}: {t}");
            assert!(!wp.has_screens(), "{i:?} {confirm}");
            end(i);
        }
        // without a block the note is searched as before
        let mut wp = make();
        switch(&mut wp, i);
        wp.ed().cursor = 4;
        replace(&mut wp, i, true, false, "aa", "Z", &[]);
        let t = text(&wp);
        assert!(!t.contains("aa8") && t.ends_with("] Z3 Z4"), "{i:?}: {t}");
        end(i);
    }
}

/// Codes: [BOLD] replaced with nothing in a block leaves the bold of the
/// words outside it (5.1 prompt); a specific code with a value deleted in
/// a block (6.2 box, Search and Delete: Replace With empty).
#[test]
fn codes_in_a_block() {
    let mut wp = fresh();
    // (with the extras hidden a typed [BOLD] is text, as measured on
    // the real 5.1 in round 2.0.14, rig run MSs1: F2 "[Bold]" F2 finds the characters)
    crate::dlg::set_extras(true);
    for w in ["b1", "b2", "b3", "b4"] {
        wp.input(f(F::Bold));
        typed(&mut wp, w);
        wp.input(f(F::Bold));
        typed(&mut wp, " ");
    }
    let ons: Vec<usize> = wp.ed_ref().doc.els.iter().enumerate().filter(|(_, e)| matches!(e, El::Code(Code::AttrOn(_)))).map(|(k, _)| k).collect();
    assert_eq!(ons.len(), 4, "{}", text(&wp));
    // (the arrows pass over codes: the block set where the codes are)
    wp.ed().cursor = ons[1];
    wp.input(f(F::Block));
    wp.ed().cursor = ons[3];
    replace(&mut wp, I::W51, false, false, "[BOLD]", "", &[]);
    let t = text(&wp);
    assert_eq!(t.matches("[BOLD]").count(), 2, "{t}");
    assert!(t.starts_with("[BOLD]b1[bold] b2 b3 [BOLD]b4[bold]"), "{t}");

    let i = I::W62;
    let mut wp = doc(i, "");
    let font = |cpt: u32| El::Code(Code::Font(FontSpec { name: "Arial".into(), size_cpt: cpt }));
    wp.ed().insert_els(&[El::Ch('a'), font(1400), El::Ch('b'), font(1400), El::Ch('c'), font(1400), El::Ch('d')]);
    wp.ed().cursor = 2;
    wp.input(f(F::Block));
    wp.ed().cursor = 5;
    wp.last_search = crate::search62::parse("[Font Size:14pt]");
    wp.last_replace = vec![];
    // the box opens with the texts of the last search: F2, F2
    press(&mut wp, &[f(F::Replace), f(F::SearchFwd), f(F::SearchFwd)]);
    let sizes: Vec<u32> = wp.ed_ref().doc.els.iter().filter_map(|e| if let El::Code(Code::Font(f)) = e { Some(f.size_cpt) } else { None }).collect();
    assert_eq!(sizes, vec![1400, 1400], "{}", text(&wp));
    assert!(matches!(wp.ed_ref().doc.els.get(3), Some(El::Ch('c'))), "the second code went: {}", text(&wp));
    end(i);
}

/// Undo after a replace in a block brings everything back, as after one
/// without a block.
#[test]
fn undo_after_a_replace_in_a_block() {
    for i in BOTH {
        let mut wp = doc(i, DOC);
        block(&mut wp, 4, 16);
        replace(&mut wp, i, false, false, "aa", "QQ", &[]);
        assert_eq!(text(&wp), "aa1 QQ2 QQ3 QQ4 aa5 aa6");
        let mut n = 0;
        while text(&wp) != DOC && n < 50 {
            wp.ed().undo();
            n += 1;
        }
        assert_eq!(text(&wp), DOC, "{i:?}");
        // as many steps as the same replace without a block
        let mut w2 = doc(i, "aa1 aa2 aa3 aa4");
        w2.ed().cursor = 4;
        replace(&mut w2, i, false, false, "aa", "QQ", &[]);
        let mut m = 0;
        while text(&w2) != "aa1 aa2 aa3 aa4" && m < 50 {
            w2.ed().undo();
            m += 1;
        }
        assert_eq!(n, m, "{i:?}");
        end(i);
    }
}

/// A replace with Confirm in a block left with Esc leaves nothing behind:
/// a later replace without a block goes to the end of the document.
#[test]
fn a_block_replace_left_early_does_not_hold_a_later_one() {
    for i in BOTH {
        let mut wp = doc(i, DOC);
        block(&mut wp, 4, 8);
        replace(&mut wp, i, false, true, "aa", "Z", &[]);
        assert_eq!(text(&wp), DOC, "{i:?}");
        assert!(!wp.has_screens(), "{i:?}");
        wp.ed().cursor = 0;
        replace(&mut wp, i, false, true, "aa", "Z", &[true; 6]);
        assert_eq!(text(&wp), "Z1 Z2 Z3 Z4 Z5 Z6", "{i:?}");
        end(i);
    }
}

/// Plain search with Block on extends the block to the match (as the real
/// 5.1 and 6.2, measured): unchanged.
#[test]
fn search_with_block_on_extends_the_block() {
    for i in BOTH {
        let mut wp = doc(i, DOC);
        block(&mut wp, 4, 12);
        wp.input(f(F::SearchFwd));
        typed(&mut wp, "aa5");
        wp.input(f(F::SearchFwd));
        assert!(!wp.has_screens(), "{i:?}");
        assert_eq!(wp.ed_ref().block_range(), Some((4, 19)), "{i:?}");
        assert_eq!(text(&wp), DOC);
        end(i);
    }
}
