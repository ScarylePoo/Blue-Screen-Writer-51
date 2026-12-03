//! Tests of the equation language: every palette keyword, the layout of
//! the commands, the one-line text form.

use super::*;
use crate::eqpal::PALETTE;
use crate::layout::MonoMetrics;

fn lay_out(s: &str) -> Eq {
    layout(s, 1200, &MonoMetrics)
}

fn text(e: &Eq) -> String {
    e.runs.iter().flat_map(|r| r.text.iter()).collect()
}

/// The run that holds this text.
fn run<'a>(e: &'a Eq, s: &str) -> &'a Run {
    let t: Vec<char> = s.chars().collect();
    e.runs.iter().find(|r| r.text == t).unwrap_or_else(|| panic!("no run {s:?} in {:?}", text(e)))
}

/// An equation that uses a command keyword the way it is meant.
fn sample(kw: &str) -> String {
    match kw {
        "OVER" | "OVERSM" => format!("a {kw} b"),
        "SUP" | "SUB" => format!("x {kw} 2"),
        "SQRT" | "UNDERLINE" | "OVERLINE" | "FUNC" | "BOLD" | "ITAL" | "LONGDIV" | "LONGDIVS" | "ALIGNL" | "ALIGNR" | "ALIGNC" => format!("{kw} x"),
        "NROOT" => "NROOT 3 x".into(),
        "PHANTOM" => "PHANTOM x y".into(),
        "FROM" | "TO" => format!("SUM {kw} n"),
        "LEFT" | "RIGHT" => "LEFT ( x RIGHT )".into(),
        "STACK" | "MATRIX" => format!("{kw} {{a # b}}"),
        "STACKALIGN" => "STACKALIGN {x & = 1 # y & = 2}".into(),
        "{" | "}" => "{a + b}".into(),
        "HORZ" | "VERT" => format!("a {kw} 50 b"),
        "~" | "`" => format!("a {kw} b"),
        "BINOM" | "BINOMSM" => format!("{kw} n k"),
        "&" => "MATRIX {a & b}".into(),
        "#" => "STACK {a # b}".into(),
        "MATFORM" => "MATRIX {MATFORM {ALIGNL & ALIGNR} a & b}".into(),
        "." => "LEFT . x RIGHT |".into(),
        "\\" => "\\{ x".into(),
        "LINESPACE" => "LINESPACE 150 STACK {a # b}".into(),
        "SCALESYM" => "SCALESYM 200 x".into(),
        _ => panic!("no sample for {kw}"),
    }
}

#[test]
fn eq_every_palette_keyword_lays_out() {
    for set in &PALETTE {
        for it in set.items {
            let src = match it.class {
                Class::Cmd => sample(it.kw),
                Class::Accent => format!("x {}", it.kw),
                Class::Rel => format!("a {} b", it.kw),
                _ => it.kw.to_string(),
            };
            let e = lay_out(&src);
            assert!(e.w > 0 && e.asc + e.desc > 0 && !e.runs.is_empty(), "{} ({}): empty", it.kw, set.name);
            let t = text(&e);
            match it.class {
                Class::Cmd => {}
                Class::Func => {
                    assert_eq!(t, it.kw, "{}", it.kw);
                    assert!(!e.runs[0].attrs.has(Attr::Italic), "{} is upright", it.kw);
                }
                // an accent is drawn as a mark (or a line) over the item
                Class::Accent => assert!(t.chars().count() == 2 || !e.rules.is_empty(), "{}: {t:?}", it.kw),
                _ => assert!(t.contains(it.sym), "{} ({}): {t:?} lacks {}", it.kw, set.name, it.sym),
            }
            // the symbol typed itself gives the same as the keyword
            if !it.sym.is_empty() && !matches!(it.class, Class::Cmd | Class::Func | Class::Delim | Class::Accent) {
                let by_sym = lay_out(&src.replace(it.kw, it.sym));
                assert_eq!(text(&by_sym), t, "{}", it.kw);
            }
        }
    }
}

#[test]
fn eq_over_stacks_and_sm_is_smaller() {
    let e = lay_out("a OVER b");
    let (a, b) = (run(&e, "a"), run(&e, "b"));
    assert!(a.y < 0 && b.y > 0, "numerator above, denominator below");
    assert_eq!(e.rules.len(), 1);
    let r = e.rules[0];
    assert!(a.y < r.1 && b.y > r.1);
    let s = lay_out("a OVERSM b");
    assert!(run(&s, "a").size_cpt < a.size_cpt);
}

#[test]
fn eq_matrix_has_rows_and_columns() {
    let e = lay_out("MATRIX {a & b # c & d}");
    let (a, b, c, d) = (run(&e, "a"), run(&e, "b"), run(&e, "c"), run(&e, "d"));
    assert_eq!(a.y, b.y);
    assert_eq!(c.y, d.y);
    assert!(c.y > a.y);
    assert_eq!(a.x, c.x);
    assert_eq!(b.x, d.x);
    assert!(b.x > a.x);
    // centred on the math axis: as much above as below, roughly
    assert!((e.asc - e.desc).abs() < e.asc);
    // MATFORM: the first column to the left, the second to the right
    let f = lay_out("MATRIX {MATFORM {ALIGNL & ALIGNR} a & bb # ccc & d}");
    assert_eq!(run(&f, "a").x, run(&f, "ccc").x);
    let (bb, d) = (run(&f, "bb"), run(&f, "d"));
    assert_eq!(bb.x + 2 * 120, d.x + 120);
}

#[test]
fn eq_stack_and_stackalign() {
    let e = lay_out("STACK {a # bbb}");
    let (a, b) = (run(&e, "a"), run(&e, "bbb"));
    assert!(b.y > a.y);
    assert_eq!(a.x, b.x + 120, "centred");
    let s = lay_out("STACKALIGN {x & = 1 # yyy & = 22}");
    // lined up at the &: the = signs in one column
    let eqs: Vec<&Run> = s.runs.iter().filter(|r| r.text == vec!['=']).collect();
    assert_eq!(eqs.len(), 2);
    assert_eq!(eqs[0].x, eqs[1].x);
    let wider = lay_out("LINESPACE 200 STACK {a # bbb}");
    assert!(run(&wider, "bbb").y - run(&wider, "a").y > b.y - a.y);
}

#[test]
fn eq_nroot_places_the_index() {
    let e = lay_out("NROOT 3 x");
    let (n, x, r) = (run(&e, "3"), run(&e, "x"), run(&e, "√"));
    assert!(n.x < r.x && n.y < x.y && n.size_cpt < x.size_cpt);
    assert_eq!(e.rules.len(), 1, "the bar over x");
    let s = lay_out("SQRT x");
    assert_eq!(s.rules.len(), 1);
}

#[test]
fn eq_limits_above_and_below() {
    let e = lay_out("SUM FROM {i=1} TO n x");
    let (s, n, i) = (run(&e, "∑"), run(&e, "n"), run(&e, "i"));
    assert!(n.y < s.y - 100 && i.y > s.y, "TO above, FROM below");
    assert!(n.size_cpt < 1200);
    // limits under a function name too
    let l = lay_out("lim FROM {x -> 0} f");
    assert!(run(&l, "0").y > run(&l, "lim").y);
    // SUP stays a script at the side
    let p = lay_out("SUM SUP n");
    assert!(run(&p, "n").x > run(&p, "∑").x);
}

#[test]
fn eq_left_right_brackets_grow() {
    let e = lay_out("LEFT ( a OVER b RIGHT )");
    let (l, r) = (run(&e, "("), run(&e, ")"));
    assert!(l.size_cpt > 1200 && r.size_cpt == l.size_cpt, "{}", l.size_cpt);
    assert!(l.x < run(&e, "a").x && r.x > run(&e, "b").x);
    // LEFT . : no bracket; LEFT LBRACE: a visible brace
    let n = lay_out("LEFT . x RIGHT LINE");
    assert_eq!(text(&n), "x|");
    assert!(text(&lay_out("LEFT LBRACE x RIGHT RBRACE")).starts_with('{'));
    assert!(text(&lay_out("LEFT < x RIGHT >")).contains('⟨'));
    // a group inside does not end the brackets early; a } ends them
    assert_eq!(text(&lay_out("{LEFT [ {a} b } c")), "[abc");
    // BINOM: in parentheses, no bar
    let b = lay_out("BINOM n k");
    assert!(b.rules.is_empty() && text(&b).starts_with('(') && run(&b, "k").y > run(&b, "n").y);
}

#[test]
fn eq_lines_accents_and_styles() {
    let o = lay_out("OVERLINE x");
    assert!(o.rules.len() == 1 && o.rules[0].1 < -(run(&o, "x").size_cpt as i32) / 10);
    let u = lay_out("UNDERLINE x");
    assert!(u.rules[0].1 > 0);
    let h = lay_out("x HAT");
    let mark = run(&h, "ˆ");
    assert!(mark.y < run(&h, "x").y);
    // the accent typed as a combining character after the letter
    assert_eq!(text(&lay_out("x\u{302}")), text(&h));
    assert_eq!(lay_out("x BAR").rules.len(), 1);
    assert!(text(&lay_out("v VEC")).contains('→'));
    let b = lay_out("BOLD x + y");
    assert!(run(&b, "x").attrs.has(Attr::Bold) && !run(&b, "y").attrs.has(Attr::Bold));
    let f = lay_out("FUNC sgn x");
    assert!(!run(&f, "sgn").attrs.has(Attr::Italic) && run(&f, "x").attrs.has(Attr::Italic));
    assert!(run(&lay_out("ITAL 2"), "2").attrs.has(Attr::Italic));
    assert!(run(&lay_out("sin x"), "sin").attrs.has(Attr::Italic) == false);
}

#[test]
fn eq_spaces_moves_phantom_literal_groups() {
    let w = |s: &str| lay_out(s).w;
    assert!(w("a ~ b") > w("a ` b") && w("a ` b") > w("a b"));
    let p = lay_out("PHANTOM {xyz} a");
    assert_eq!(text(&p), "a");
    assert!(run(&p, "a").x >= 3 * 120);
    let h = lay_out("a HORZ 100 b");
    assert_eq!(run(&h, "b").x - run(&h, "a").x, w("a") + 200);
    let v = lay_out("a VERT 50 b");
    assert!(run(&v, "b").y < run(&v, "a").y);
    assert_eq!(text(&lay_out("\\{ x \\OVER y")), "{xOVERy");
    assert!(lay_out("\\{ x").rules.is_empty());
    // braces group: the whole group is the numerator
    let g = lay_out("{a + b} OVER c");
    assert!(run(&g, "a").y < 0 && run(&g, "b").y < 0);
    let s = lay_out("SCALESYM 200 x");
    assert_eq!(run(&s, "x").size_cpt, 2400);
    let l = lay_out("LONGDIV 1234");
    assert!(!l.rules.is_empty() && text(&l).starts_with(')'));
    assert!(!lay_out("LONGDIVS 12").rules.is_empty());
}

#[test]
fn eq_bad_input_does_not_garble() {
    // stray closing braces, separators, keywords without their item
    for s in ["}", "a } b", "# & x", "OVER", "x SUP", "LEFT (", "RIGHT )", "MATRIX", "STACK {", "NROOT", "HORZ", "MATFORM", "\\", "x FROM", "{{{", "BINOM a"] {
        let e = lay_out(s);
        assert!(e.w >= 0, "{s}");
    }
    assert_eq!(text(&lay_out("a } b")), "ab");
    assert_eq!(text(&lay_out("a # b & c")), "abc");
}

#[test]
fn eq_one_line_text() {
    assert_eq!(linear("x SUP 2 + y SUB 1"), "x² + y₁");
    assert_eq!(linear("{a+b} OVER 2"), "(a + b)/2");
    assert_eq!(linear("SQRT {alpha + beta}"), "√(α + β)");
    assert_eq!(linear("NROOT 3 x"), "³√x");
    assert_eq!(linear("SUM FROM {i=1} TO n i"), "∑_(i = 1)^n i");
    assert_eq!(linear("MATRIX {a & b # c & d}"), "[a, b; c, d]");
    assert_eq!(linear("LEFT ( x RIGHT )"), "(x)");
    assert_eq!(linear("x HAT"), "x\u{302}");
    assert_eq!(linear("a LE b"), "a ≤ b");
}
