//! A renderer for the equation language of Equation boxes: words,
//! numbers and symbols, `{…}` groups, `OVER` fractions, `SUP`/`^` and
//! `SUB`/`_` scripts, `FROM`/`TO` limits, `SQRT`/`NROOT`, growing
//! `LEFT`/`RIGHT` brackets, `STACK`/`STACKALIGN`/`MATRIX`, `BINOM`,
//! accents, `BOLD`/`ITAL`/`FUNC`, `PHANTOM`, `HORZ`/`VERT` moves and every
//! keyword of the palettes (`eqpal.rs`).  Output: positioned text runs and
//! rules relative to an origin on the baseline.

use crate::doc::{Attr, AttrSet, FontSpec};
use crate::eqpal::{self, Class};
use crate::layout::Metrics;
use crate::page::Run;

pub const EQ_FONT: &str = "Times New Roman";

/// Alignment of an item of a stack or matrix.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Al {
    L,
    C,
    R,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum GridKind {
    Stack,
    Align,
    Matrix,
}

/// Bold, and italic forced on or off (`None`: as the item is).
#[derive(Debug, Clone, Copy, Default)]
struct St {
    bold: bool,
    ital: Option<bool>,
}

#[derive(Debug, Clone)]
enum N {
    Text(String, bool),
    Row(Vec<N>),
    /// numerator, denominator, with a bar, small
    Frac(Box<N>, Box<N>, bool, bool),
    Script(Box<N>, Option<Box<N>>, Option<Box<N>>),
    /// limits below (FROM) and above (TO)
    Limits(Box<N>, Option<Box<N>>, Option<Box<N>>),
    Sqrt(Box<N>, Option<Box<N>>),
    /// space in 1/18 em
    Space(i32),
    Big(char),
    /// brackets that grow with what they hold ("" = none)
    Fence(String, Box<N>, String),
    /// rows of cells, column formats, line spacing in percent
    Grid(GridKind, Vec<Vec<N>>, Vec<Al>, i32),
    /// an accent (its combining character) over an item
    Accent(Box<N>, char),
    /// a line over (true) or under an item
    Line(Box<N>, bool),
    Style(Box<N>, St),
    Align(Al, Box<N>),
    Phantom(Box<N>),
    /// HORZ / VERT: hundredths of the font size
    Move(i32, i32),
    /// long division: straight line (LONGDIVS) or a curve
    LongDiv(Box<N>, bool),
    Scale(u32, Box<N>),
    MatForm(Vec<Al>),
}

/// Marks a token taken literally (after `\`).
const LIT: char = '\u{1}';

fn combining(c: char) -> bool {
    ('\u{300}'..='\u{36f}').contains(&c) || ('\u{20d0}'..='\u{20ff}').contains(&c)
}

fn tokens(s: &str) -> Vec<String> {
    let mut out = vec![];
    let cs: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < cs.len() {
        let c = cs[i];
        if c.is_whitespace() {
            i += 1;
        } else if c == '\\' {
            // the next word or character as it is
            i += 1;
            let st = i;
            while i < cs.len() && cs[i].is_alphabetic() {
                i += 1;
            }
            if i == st && i < cs.len() && !cs[i].is_whitespace() {
                i += 1;
            }
            let w: String = cs[st..i].iter().collect();
            out.push(format!("{LIT}{}", if w.is_empty() { "\\".to_string() } else { w }));
        } else if c.is_alphabetic() {
            let st = i;
            while i < cs.len() && cs[i].is_alphabetic() {
                i += 1;
            }
            out.push(cs[st..i].iter().collect());
        } else if c.is_ascii_digit() || c == '.' {
            let st = i;
            while i < cs.len() && (cs[i].is_ascii_digit() || cs[i] == '.') {
                i += 1;
            }
            out.push(cs[st..i].iter().collect());
        } else if c == '\'' {
            let st = i;
            while i < cs.len() && cs[i] == '\'' && i - st < 3 {
                i += 1;
            }
            out.push(cs[st..i].iter().collect());
        } else {
            let two: String = cs[i..(i + 2).min(cs.len())].iter().collect();
            if ["<=", ">=", "!=", "->", "<>", "+-", "-+", "<<", ">>", "==", "<-"].contains(&two.as_str()) {
                out.push(two);
                i += 2;
            } else {
                out.push(c.to_string());
                i += 1;
            }
        }
    }
    out
}

fn greek(w: &str) -> Option<char> {
    const L: [(&str, char); 24] = [
        ("alpha", 'α'), ("beta", 'β'), ("gamma", 'γ'), ("delta", 'δ'), ("epsilon", 'ε'), ("zeta", 'ζ'), ("eta", 'η'), ("theta", 'θ'),
        ("iota", 'ι'), ("kappa", 'κ'), ("lambda", 'λ'), ("mu", 'μ'), ("nu", 'ν'), ("xi", 'ξ'), ("omicron", 'ο'), ("pi", 'π'),
        ("rho", 'ρ'), ("sigma", 'σ'), ("tau", 'τ'), ("upsilon", 'υ'), ("phi", 'φ'), ("chi", 'χ'), ("psi", 'ψ'), ("omega", 'ω'),
    ];
    let lw = w.to_lowercase();
    let (_, c) = L.iter().find(|(n, _)| *n == lw)?;
    // ALPHA / Alpha → capital
    if w.chars().next()?.is_uppercase() {
        return c.to_uppercase().next();
    }
    Some(*c)
}

/// The accent (combining character) a token stands for: an accent keyword
/// or the combining character itself.
fn accent_of(t: &str) -> Option<char> {
    let mut cs = t.chars();
    if let (Some(c), None) = (cs.next(), cs.next()) {
        if combining(c) {
            return Some(c);
        }
    }
    eqpal::find(t).filter(|i| i.class == Class::Accent).and_then(|i| i.sym.chars().next())
}

/// A bracket after LEFT / RIGHT.
fn delim_char(d: &str) -> String {
    match d.to_lowercase().as_str() {
        "." => String::new(),
        "<" => "⟨".into(),
        ">" => "⟩".into(),
        _ => match eqpal::find(d) {
            Some(it) if it.class == Class::Delim => it.sym.into(),
            _ => d.into(),
        },
    }
}

fn spaced(s: &str) -> N {
    N::Row(vec![N::Space(3), N::Text(s.into(), false), N::Space(3)])
}

struct P {
    t: Vec<String>,
    i: usize,
    /// (inside a stack or matrix cell, inside LEFT … RIGHT) of the rows
    /// being read
    ctx: Vec<(bool, bool)>,
    /// LINESPACE for the next stack or matrix (percent)
    linespace: i32,
}

impl P {
    fn new(src: &str) -> P {
        P { t: tokens(src), i: 0, ctx: vec![], linespace: 100 }
    }
    fn peek(&self) -> Option<&str> {
        self.t.get(self.i).map(|s| s.as_str())
    }
    fn is(&self, k: &str) -> bool {
        self.peek().is_some_and(|t| t.eq_ignore_ascii_case(k))
    }
    fn ctx(&self) -> (bool, bool) {
        self.ctx.last().copied().unwrap_or((false, false))
    }

    /// A row of items up to the end of the text, a `}` (`braced`: the
    /// `{` was read), the end of a cell (`&`, `#`) or a RIGHT.
    fn row(&mut self, braced: bool) -> N {
        let (cell, fence) = if braced { (false, false) } else { self.ctx() };
        if braced {
            self.ctx.push((false, false));
        }
        let mut items: Vec<N> = vec![];
        while let Some(t) = self.peek() {
            match t {
                "}" => {
                    if braced {
                        self.i += 1;
                        break;
                    }
                    if cell || fence {
                        break;
                    }
                    self.i += 1;
                    continue;
                }
                "#" | "&" => {
                    if cell {
                        break;
                    }
                    self.i += 1;
                    continue;
                }
                _ => {}
            }
            if fence && self.is("right") {
                break;
            }
            // a sign at the start or after an operator: no space around it
            let after_op = match items.last() {
                None => true,
                Some(N::Row(v)) => matches!(v.first(), Some(N::Space(3))),
                _ => false,
            };
            if after_op && (t == "-" || t == "+") {
                let sign = if t == "-" { "−" } else { "+" };
                self.i += 1;
                items.push(N::Text(sign.into(), false));
                continue;
            }
            if self.is("over") || self.is("oversm") {
                let small = self.is("oversm");
                self.i += 1;
                let num = items.pop().unwrap_or(N::Row(vec![]));
                let den = self.scripted();
                items.push(N::Frac(Box::new(num), Box::new(den), true, small));
                continue;
            }
            items.push(self.scripted());
        }
        if braced {
            self.ctx.pop();
        }
        N::Row(items)
    }

    fn scripted(&mut self) -> N {
        let mut base = self.atom();
        let (mut sup, mut sub, mut from, mut to) = (None, None, None, None);
        loop {
            if let Some(a) = self.peek().and_then(accent_of) {
                self.i += 1;
                base = N::Accent(Box::new(base), a);
            } else if self.is("sup") || self.is("^") {
                self.i += 1;
                sup = Some(Box::new(self.atom()));
            } else if self.is("sub") || self.is("_") {
                self.i += 1;
                sub = Some(Box::new(self.atom()));
            } else if self.is("from") {
                self.i += 1;
                from = Some(Box::new(self.atom()));
            } else if self.is("to") {
                self.i += 1;
                to = Some(Box::new(self.atom()));
            } else {
                break;
            }
        }
        if sup.is_some() || sub.is_some() {
            base = N::Script(Box::new(base), sup, sub);
        }
        if from.is_some() || to.is_some() {
            base = N::Limits(Box::new(base), from, to);
        }
        base
    }

    /// A number after HORZ, VERT, LINESPACE, SCALESYM (0 if none).
    fn number(&mut self) -> i32 {
        let neg = self.is("-");
        if neg {
            self.i += 1;
        }
        let n = match self.peek().and_then(|t| t.parse::<f64>().ok()) {
            Some(v) => {
                self.i += 1;
                v.round().clamp(-10000.0, 10000.0) as i32
            }
            None => 0,
        };
        if neg { -n } else { n }
    }

    fn delim(&mut self) -> String {
        let Some(d) = self.peek().map(str::to_string) else { return String::new() };
        self.i += 1;
        match d.strip_prefix(LIT) {
            Some(l) => l.to_string(),
            None => delim_char(&d),
        }
    }

    fn fence(&mut self) -> N {
        let l = self.delim();
        let cell = self.ctx().0;
        self.ctx.push((cell, true));
        let inner = self.row(false);
        self.ctx.pop();
        let r = if self.is("right") {
            self.i += 1;
            self.delim()
        } else {
            String::new()
        };
        N::Fence(l, Box::new(inner), r)
    }

    fn grid(&mut self, kind: GridKind) -> N {
        let gap = std::mem::replace(&mut self.linespace, 100);
        if !self.is("{") {
            let a = self.scripted();
            return N::Grid(kind, vec![vec![a]], vec![], gap);
        }
        self.i += 1;
        self.ctx.push((true, false));
        let mut rows = vec![vec![]];
        let mut form = vec![];
        loop {
            let mut cell = self.row(false);
            // MATFORM in a cell sets the formats of the columns
            if let N::Row(v) = &mut cell {
                if let Some(k) = v.iter().position(|n| matches!(n, N::MatForm(_))) {
                    if let N::MatForm(f) = v.remove(k) {
                        form = f;
                    }
                }
            }
            rows.last_mut().unwrap().push(cell);
            match self.peek() {
                Some("&") => self.i += 1,
                Some("#") => {
                    self.i += 1;
                    rows.push(vec![]);
                }
                Some("}") => {
                    self.i += 1;
                    break;
                }
                _ => break,
            }
        }
        self.ctx.pop();
        N::Grid(kind, rows, form, gap)
    }

    fn matform(&mut self) -> Vec<Al> {
        let mut v = vec![];
        if !self.is("{") {
            return v;
        }
        let mut depth = 0;
        while let Some(t) = self.peek().map(str::to_lowercase) {
            self.i += 1;
            match t.as_str() {
                "{" => depth += 1,
                "}" => {
                    depth -= 1;
                    if depth <= 0 {
                        break;
                    }
                }
                "alignl" => v.push(Al::L),
                "alignc" => v.push(Al::C),
                "alignr" => v.push(Al::R),
                _ => {}
            }
        }
        v
    }

    fn atom(&mut self) -> N {
        let Some(t) = self.peek().map(|s| s.to_string()) else { return N::Row(vec![]) };
        // the end of a group, cell or row is no item
        if t == "}" || t == "#" || t == "&" {
            return N::Row(vec![]);
        }
        self.i += 1;
        if let Some(l) = t.strip_prefix(LIT) {
            return N::Text(l.into(), l.chars().all(char::is_alphabetic));
        }
        let lw = t.to_lowercase();
        let st = |bold, ital| St { bold, ital };
        match lw.as_str() {
            "{" => self.row(true),
            "sqrt" | "root" => N::Sqrt(Box::new(self.atom()), None),
            "nroot" => {
                let n = self.atom();
                N::Sqrt(Box::new(self.atom()), Some(Box::new(n)))
            }
            "left" => self.fence(),
            // a RIGHT without a LEFT: just its bracket
            "right" => N::Text(self.delim(), false),
            "stack" => self.grid(GridKind::Stack),
            "stackalign" => self.grid(GridKind::Align),
            "matrix" => self.grid(GridKind::Matrix),
            "binom" | "binomsm" => {
                let a = self.atom();
                let b = self.atom();
                N::Fence("(".into(), Box::new(N::Frac(Box::new(a), Box::new(b), false, lw == "binomsm")), ")".into())
            }
            "underline" | "overline" => N::Line(Box::new(self.atom()), lw == "overline"),
            "func" => N::Style(Box::new(self.atom()), st(false, Some(false))),
            "ital" | "italic" => N::Style(Box::new(self.atom()), st(false, Some(true))),
            "bold" => N::Style(Box::new(self.atom()), st(true, None)),
            "alignl" => N::Align(Al::L, Box::new(self.atom())),
            "alignc" => N::Align(Al::C, Box::new(self.atom())),
            "alignr" => N::Align(Al::R, Box::new(self.atom())),
            "phantom" => N::Phantom(Box::new(self.atom())),
            "horz" => N::Move(self.number(), 0),
            "vert" => N::Move(0, self.number()),
            "linespace" => {
                self.linespace = self.number().clamp(10, 1000);
                N::Row(vec![])
            }
            "longdiv" | "longdivs" => N::LongDiv(Box::new(self.atom()), lw == "longdivs"),
            "scalesym" => {
                let n = self.number().clamp(10, 1000) as u32;
                N::Scale(n, Box::new(self.atom()))
            }
            "matform" => N::MatForm(self.matform()),
            "~" => N::Space(6),
            "`" => N::Space(2),
            // TO / FROM with nothing before them
            "to" => spaced("→"),
            "from" | "sup" | "sub" | "^" | "_" | "over" | "oversm" => N::Row(vec![]),
            _ => self.word(t),
        }
    }

    fn word(&mut self, t: String) -> N {
        if t.chars().all(|c| c.is_ascii_digit() || c == '.') {
            return N::Text(t, false);
        }
        if let Some(it) = eqpal::find(&t).or_else(|| eqpal::by_symbol(&t)) {
            let c = it.sym.chars().next().unwrap_or(' ');
            return match it.class {
                Class::Big | Class::Delim => N::Big(c),
                Class::Rel => spaced(it.sym),
                Class::Ord => N::Text(it.sym.into(), false),
                Class::Accent => N::Accent(Box::new(N::Row(vec![])), c),
                // (a thin space between a function and what follows)
                Class::Func => N::Row(vec![N::Text(t, false), N::Space(3)]),
                Class::Cmd => N::Row(vec![]),
            };
        }
        if let Some(c) = greek(&t) {
            N::Text(c.to_string(), false)
        } else if t.chars().all(char::is_alphabetic) {
            N::Text(t, true)
        } else if ["+", "-", "=", "<", ">"].contains(&t.as_str()) {
            spaced(if t == "-" { "−" } else { &t })
        } else {
            N::Text(t, false)
        }
    }
}

enum Item {
    Text { x: i32, y: i32, s: String, size: u32, italic: bool, bold: bool },
    Rule { x: i32, y: i32, w: i32, h: i32 },
}

struct Bx {
    w: i32,
    asc: i32,
    desc: i32,
    items: Vec<Item>,
}

impl Bx {
    fn shift(mut self, dx: i32, dy: i32) -> Vec<Item> {
        for it in &mut self.items {
            match it {
                Item::Text { x, y, .. } | Item::Rule { x, y, .. } => {
                    *x += dx;
                    *y += dy;
                }
            }
        }
        self.items
    }
}

fn em(size: u32) -> i32 {
    (size as i64 * 12 / 72) as i32
}

fn text_w(m: &dyn Metrics, s: &str, size: u32, italic: bool) -> i32 {
    let f = FontSpec { name: EQ_FONT.into(), size_cpt: size };
    let w: i32 = s.chars().map(|c| m.width(&f, size, c)).sum();
    if italic { w + em(size) / 12 } else { w }
}

/// Small letters without an ascender: an accent over them sits lower.
fn low_letter(n: &N) -> bool {
    match n {
        N::Text(s, _) => s.chars().count() == 1 && s.chars().all(|c| "acegmnopqrsuvwxyzıȷαγεηικμνοπρστυφχψωϵϖϱς".contains(c)),
        N::Row(v) if v.len() == 1 => low_letter(&v[0]),
        N::Style(x, _) => low_letter(x),
        _ => false,
    }
}

fn lay(n: &N, size: u32, st: St, m: &dyn Metrics) -> Bx {
    let e = em(size);
    let th = (e / 20).max(8);
    match n {
        N::Text(s, it) => {
            let italic = st.ital.unwrap_or(*it);
            Bx { w: text_w(m, s, size, italic), asc: e * 3 / 4, desc: e / 4, items: vec![Item::Text { x: 0, y: 0, s: s.clone(), size, italic, bold: st.bold }] }
        }
        N::Space(k) => Bx { w: e * k / 18, asc: 0, desc: 0, items: vec![] },
        N::Move(dx, _) => Bx { w: e * dx / 100, asc: 0, desc: 0, items: vec![] },
        N::MatForm(_) => Bx { w: 0, asc: 0, desc: 0, items: vec![] },
        N::Big(c) => {
            let bs = size * 3 / 2;
            let be = em(bs);
            Bx { w: text_w(m, &c.to_string(), bs, false) + e / 8, asc: be * 3 / 4, desc: be / 3, items: vec![Item::Text { x: 0, y: be / 8, s: c.to_string(), size: bs, italic: false, bold: st.bold }] }
        }
        N::Row(v) => {
            let mut b = Bx { w: 0, asc: e * 3 / 4, desc: e / 4, items: vec![] };
            // VERT moves what follows up (positive) or down
            let mut dy = 0;
            for c in v {
                if let N::Move(_, up) = c {
                    dy -= e * up / 100;
                }
                let cb = lay(c, size, st, m);
                let (w, asc, desc) = (cb.w, cb.asc, cb.desc);
                b.items.extend(cb.shift(b.w, dy));
                b.w += w;
                b.asc = b.asc.max(asc - dy);
                b.desc = b.desc.max(desc + dy);
            }
            b
        }
        N::Frac(a, d, bar, small) => {
            let fs = if *small { (size * 60 / 100).max(500) } else { (size * 85 / 100).max(600) };
            let (na, nd) = (lay(a, fs, st, m), lay(d, fs, st, m));
            let w = na.w.max(nd.w) + e / 3;
            let axis = e / 4;
            let gap = e / 8;
            let (naw, nasc, ndesc) = (na.w, na.asc, na.desc);
            let (daw, dasc, ddesc) = (nd.w, nd.asc, nd.desc);
            let mut items = na.shift((w - naw) / 2, -axis - gap - ndesc);
            items.extend(nd.shift((w - daw) / 2, -axis + gap + dasc + th));
            if *bar {
                items.push(Item::Rule { x: e / 12, y: -axis, w: w - e / 6, h: th });
            }
            Bx { w, asc: axis + gap + nasc + ndesc, desc: (gap + dasc + ddesc + th - axis).max(0), items }
        }
        N::Script(base, sup, sub) => {
            let b = lay(base, size, st, m);
            let ss = (size * 70 / 100).max(500);
            let (bw, basc, bdesc) = (b.w, b.asc, b.desc);
            let mut items = b.shift(0, 0);
            let (mut w, mut asc, mut desc) = (bw, basc, bdesc);
            let mut sw = 0;
            if let Some(s) = sup {
                let sb = lay(s, ss, st, m);
                let up = (basc - sb.asc / 2).max(e * 2 / 5);
                asc = asc.max(up + sb.asc);
                sw = sw.max(sb.w);
                items.extend(sb.shift(bw, -up));
            }
            if let Some(s) = sub {
                let sb = lay(s, ss, st, m);
                let down = (bdesc + sb.asc / 3).max(e / 5);
                desc = desc.max(down + sb.desc);
                sw = sw.max(sb.w);
                items.extend(sb.shift(bw, down));
            }
            w += sw;
            Bx { w, asc, desc, items }
        }
        N::Limits(base, from, to) => {
            let b = lay(base, size, st, m);
            let ls = (size * 70 / 100).max(500);
            let gap = e / 10;
            let (fb, tb) = (from.as_ref().map(|x| lay(x, ls, st, m)), to.as_ref().map(|x| lay(x, ls, st, m)));
            let w = b.w.max(fb.as_ref().map_or(0, |x| x.w)).max(tb.as_ref().map_or(0, |x| x.w));
            let (bw, mut asc, mut desc) = (b.w, b.asc, b.desc);
            let mut items = b.shift((w - bw) / 2, 0);
            if let Some(t) = tb {
                let (tw, ta, td) = (t.w, t.asc, t.desc);
                items.extend(t.shift((w - tw) / 2, -(asc + gap + td)));
                asc += gap + ta + td;
            }
            if let Some(f) = fb {
                let (fw, fa, fd) = (f.w, f.asc, f.desc);
                items.extend(f.shift((w - fw) / 2, desc + gap + fa));
                desc += gap + fa + fd;
            }
            Bx { w, asc, desc, items }
        }
        N::Sqrt(x, n) => {
            let r = lay(x, size, st, m);
            let h = r.asc + r.desc + e / 8;
            let rs = ((size as i64 * h as i64 / e.max(1) as i64) as u32).max(size);
            let rw = text_w(m, "√", rs, false);
            let mut items = vec![];
            let mut x0 = 0;
            let mut asc = r.asc + e / 8 + th;
            if let Some(n) = n {
                let nb = lay(n, (size * 60 / 100).max(500), st, m);
                x0 = nb.w;
                asc = asc.max(r.asc / 2 + nb.asc + nb.desc);
                let up = r.asc / 2 + nb.desc;
                items.extend(nb.shift(0, -up));
            }
            let (rwid, rasc, rdesc) = (r.w, r.asc, r.desc);
            items.push(Item::Text { x: x0, y: rdesc, s: "√".into(), size: rs, italic: false, bold: false });
            items.extend(r.shift(x0 + rw, 0));
            items.push(Item::Rule { x: x0 + rw - th, y: -(rasc + e / 8) - th / 2, w: rwid + th, h: th });
            Bx { w: x0 + rw + rwid + e / 12, asc, desc: rdesc, items }
        }
        N::Fence(l, inner, r) => {
            let b = lay(inner, size, st, m);
            let h = (b.asc + b.desc).max(e);
            let ds = ((size as i64 * h as i64 * 11 / 10 / e.max(1) as i64) as u32).max(size);
            let de = em(ds);
            // the brackets are centred on the middle of what they hold
            let mid = (b.desc - b.asc) / 2;
            let yb = mid + de / 4;
            let (lw, rw) = (text_w(m, l, ds, false), text_w(m, r, ds, false));
            let (bw, basc, bdesc) = (b.w, b.asc, b.desc);
            let mut items = vec![];
            if !l.is_empty() {
                items.push(Item::Text { x: 0, y: yb, s: l.clone(), size: ds, italic: false, bold: st.bold });
            }
            items.extend(b.shift(lw, 0));
            if !r.is_empty() {
                items.push(Item::Text { x: lw + bw, y: yb, s: r.clone(), size: ds, italic: false, bold: st.bold });
            }
            let (asc, desc) = if l.is_empty() && r.is_empty() { (basc, bdesc) } else { (basc.max(de / 2 - mid), bdesc.max(mid + de / 2)) };
            Bx { w: lw + bw + rw, asc, desc, items }
        }
        N::Grid(kind, rows, form, ls) => lay_grid(*kind, rows, form, *ls, size, st, m),
        N::Accent(base, c) => {
            let b = lay(base, size, st, m);
            let top = if low_letter(base) { e / 2 } else { b.asc };
            let italic = matches!(&**base, N::Text(_, true)) && st.ital != Some(false) || st.ital == Some(true);
            let slant = if italic { e / 10 } else { 0 };
            let (bw, basc, bdesc) = (b.w, b.asc, b.desc);
            let mut items = b.shift(0, 0);
            if *c == '\u{305}' {
                // BAR: a line
                items.push(Item::Rule { x: slant, y: -(top + e / 10) - th, w: bw.max(e / 3), h: th });
                return Bx { w: bw.max(e / 3), asc: basc.max(top + e / 10 + th), desc: bdesc, items };
            }
            let (mark, ms, lift) = match c {
                '\u{302}' => ('ˆ', size, 45),
                '\u{301}' => ('´', size, 45),
                '\u{300}' => ('`', size, 45),
                '\u{307}' => ('˙', size, 45),
                '\u{308}' => ('¨', size, 45),
                '\u{303}' => ('˜', size, 45),
                '\u{306}' => ('˘', size, 45),
                '\u{30c}' => ('ˇ', size, 45),
                '\u{30a}' => ('˚', size, 45),
                '\u{20db}' => ('⋯', size * 70 / 100, 20),
                '\u{20d7}' => ('→', size * 70 / 100, 15),
                '\u{20e1}' => ('↔', size * 70 / 100, 15),
                _ => (*c, size, 45),
            };
            let mw = text_w(m, &mark.to_string(), ms, false);
            let me = em(ms);
            // the mark's foot sits a little above the item
            let yb = -(top + e / 20) + me * lift / 100;
            let w = bw.max(mw);
            items.push(Item::Text { x: (bw - mw) / 2 + slant, y: yb, s: mark.to_string(), size: ms, italic: false, bold: st.bold });
            Bx { w, asc: basc.max(top + e / 20 + me * 3 / 4 - me * lift / 100 + e / 20), desc: bdesc, items }
        }
        N::Line(base, over) => {
            let b = lay(base, size, st, m);
            let (bw, basc, bdesc) = (b.w, b.asc, b.desc);
            let mut items = b.shift(0, 0);
            if *over {
                items.push(Item::Rule { x: 0, y: -(basc + e / 12) - th, w: bw, h: th });
                Bx { w: bw, asc: basc + e / 12 + th, desc: bdesc, items }
            } else {
                items.push(Item::Rule { x: 0, y: bdesc + e / 12, w: bw, h: th });
                Bx { w: bw, asc: basc, desc: bdesc + e / 12 + th, items }
            }
        }
        N::Style(x, s2) => lay(x, size, St { bold: st.bold || s2.bold, ital: s2.ital.or(st.ital) }, m),
        N::Align(_, x) => lay(x, size, st, m),
        N::Phantom(x) => {
            let b = lay(x, size, st, m);
            Bx { w: b.w, asc: b.asc, desc: b.desc, items: vec![] }
        }
        N::LongDiv(x, straight) => {
            let b = lay(x, size, st, m);
            let top = b.asc + e / 8;
            let h = top + b.desc;
            let mut items = vec![];
            let x0 = if *straight {
                items.push(Item::Rule { x: e / 12, y: -top, w: th, h });
                e / 12 + th
            } else {
                let ds = ((size as i64 * h as i64 / e.max(1) as i64) as u32).max(size);
                let de = em(ds);
                items.push(Item::Text { x: 0, y: -top + de * 3 / 4, s: ")".into(), size: ds, italic: false, bold: st.bold });
                text_w(m, ")", ds, false)
            };
            let (bw, basc, bdesc) = (b.w, b.asc, b.desc);
            items.extend(b.shift(x0 + e / 12, 0));
            items.push(Item::Rule { x: x0 - th, y: -top - th, w: bw + e / 6 + th, h: th });
            Bx { w: x0 + bw + e / 6, asc: basc.max(top + th), desc: bdesc, items }
        }
        N::Scale(n, x) => lay(x, (size * n / 100).max(200), st, m),
    }
}

/// STACK, STACKALIGN and MATRIX: rows of cells, centred on the math axis.
fn lay_grid(kind: GridKind, rows: &[Vec<N>], form: &[Al], ls: i32, size: u32, st: St, m: &dyn Metrics) -> Bx {
    let e = em(size);
    let ncol = rows.iter().map(|r| r.len()).max().unwrap_or(0);
    // each cell: its box and its alignment
    let mut cells: Vec<Vec<(Bx, Al)>> = vec![];
    for r in rows {
        let mut v = vec![];
        for (k, c) in r.iter().enumerate() {
            let own = match c {
                N::Align(a, _) => Some(*a),
                N::Row(items) => match items.first() {
                    Some(N::Align(a, _)) => Some(*a),
                    _ => None,
                },
                _ => None,
            };
            let dflt = match kind {
                // the part before each & to the right, the part after it to the left
                GridKind::Align => {
                    if k % 2 == 0 && r.len() > 1 { Al::R } else { Al::L }
                }
                _ => form.get(k).copied().unwrap_or(Al::C),
            };
            v.push((lay(c, size, st, m), own.unwrap_or(dflt)));
        }
        cells.push(v);
    }
    let colgap = if kind == GridKind::Align { 0 } else { e * 2 / 3 };
    let mut colw = vec![0; ncol];
    for r in &cells {
        for (k, (b, _)) in r.iter().enumerate() {
            colw[k] = colw[k].max(b.w);
        }
    }
    let total_w: i32 = colw.iter().sum::<i32>() + colgap * (ncol.saturating_sub(1)) as i32;
    let heights: Vec<(i32, i32)> = cells.iter().map(|r| (r.iter().map(|c| c.0.asc).max().unwrap_or(e * 3 / 4), r.iter().map(|c| c.0.desc).max().unwrap_or(e / 4))).collect();
    let gap = e / 5;
    let pitch = |k: usize| ((heights[k].0 + heights[k].1 + gap) as i64 * ls as i64 / 100) as i32;
    let mut h: i32 = (0..heights.len()).map(pitch).sum();
    if let Some(l) = heights.last() {
        h -= pitch(heights.len() - 1) - (l.0 + l.1);
    }
    let axis = e / 4;
    let top = -(h / 2) - axis;
    let mut items = vec![];
    let mut y = top;
    for (k, r) in cells.into_iter().enumerate() {
        let base = y + heights[k].0;
        let mut x = 0;
        for (j, (b, al)) in r.into_iter().enumerate() {
            let room = colw[j] - b.w;
            let dx = match al {
                Al::L => 0,
                Al::C => room / 2,
                Al::R => room,
            };
            items.extend(b.shift(x + dx, base));
            x += colw[j] + colgap;
        }
        y += pitch(k);
    }
    Bx { w: total_w, asc: -top, desc: (top + h).max(0), items }
}

/// Laid-out equation relative to (0, baseline).
pub struct Eq {
    pub w: i32,
    pub asc: i32,
    pub desc: i32,
    pub runs: Vec<Run>,
    pub rules: Vec<(i32, i32, i32, i32)>,
}

/// Like `layout`, but smaller if needed to fit `width`.
pub fn layout_fit(src: &str, size_cpt: u32, width: i32, m: &dyn Metrics) -> Eq {
    let e = layout(src, size_cpt, m);
    if e.w <= width || e.w == 0 {
        return e;
    }
    let s = ((size_cpt as i64 * width as i64 / e.w as i64) as u32).max(400);
    layout(src, s, m)
}

pub fn layout(src: &str, size_cpt: u32, m: &dyn Metrics) -> Eq {
    let n = P::new(src).row(false);
    let b = lay(&n, size_cpt, St::default(), m);
    let mut runs = vec![];
    let mut rules = vec![];
    for it in b.items {
        match it {
            Item::Text { x, y, s, size, italic, bold } => {
                if s.is_empty() {
                    continue;
                }
                let f = FontSpec { name: EQ_FONT.into(), size_cpt: size };
                let text: Vec<char> = s.chars().collect();
                let adv = text.iter().map(|c| m.width(&f, size, *c)).collect();
                let mut attrs = AttrSet::default();
                attrs.set(Attr::Italic, italic);
                attrs.set(Attr::Bold, bold);
                runs.push(Run { x, y, text, adv, font: EQ_FONT.into(), size_cpt: size, attrs, gray: 0, color: 0, els: vec![] });
            }
            Item::Rule { x, y, w, h } => rules.push((x, y, w, h)),
        }
    }
    Eq { w: b.w, asc: b.asc, desc: b.desc, runs, rules }
}

// ---------------------------------------------------------------- as one line of text

const SUPS: &str = "⁰¹²³⁴⁵⁶⁷⁸⁹⁺⁻⁼⁽⁾ⁿⁱ";
const SUBS: &str = "₀₁₂₃₄₅₆₇₈₉₊₋₌₍₎ₙᵢ";

/// Raised or lowered characters, if Unicode has all of them.
fn script_chars(s: &str, up: bool) -> Option<String> {
    let table: Vec<char> = (if up { SUPS } else { SUBS }).chars().collect();
    s.chars()
        .map(|c| {
            let k = match c {
                '0'..='9' => c as usize - '0' as usize,
                '+' => 10,
                '-' | '−' => 11,
                '=' => 12,
                '(' => 13,
                ')' => 14,
                'n' => 15,
                'i' => 16,
                _ => return None,
            };
            Some(table[k])
        })
        .collect()
}

/// In parentheses if it is more than one item.
fn wrap(s: String) -> String {
    let t = s.trim().to_string();
    if t.chars().count() <= 1 || t.chars().all(|c| c.is_alphanumeric() || c == '.') { t } else { format!("({t})") }
}

fn lin(n: &N) -> String {
    match n {
        N::Text(s, _) => s.clone(),
        N::Row(v) => v.iter().map(lin).collect(),
        N::Frac(a, b, true, _) => format!("{}/{}", wrap(lin(a)), wrap(lin(b))),
        N::Frac(a, b, false, _) => format!("{} {}", lin(a).trim(), lin(b).trim()),
        N::Script(b, sup, sub) => {
            let mut s = lin(b);
            for (x, up) in [(sub, false), (sup, true)] {
                if let Some(x) = x {
                    let t = lin(x).trim().to_string();
                    s += &script_chars(&t, up).unwrap_or_else(|| format!("{}{}", if up { "^" } else { "_" }, wrap(t)));
                }
            }
            s
        }
        N::Limits(b, from, to) => {
            let mut s = lin(b);
            if let Some(x) = from {
                s += &format!("_{}", wrap(lin(x)));
            }
            if let Some(x) = to {
                s += &format!("^{}", wrap(lin(x)));
            }
            s + " "
        }
        N::Sqrt(x, None) => format!("√{}", wrap(lin(x))),
        N::Sqrt(x, Some(k)) => {
            let k = lin(k).trim().to_string();
            format!("{}√{}", script_chars(&k, true).unwrap_or(format!("({k})")), wrap(lin(x)))
        }
        N::Space(k) => if *k >= 3 { " ".into() } else { String::new() },
        N::Big(c) => c.to_string(),
        N::Fence(l, x, r) => format!("{l}{}{r}", lin(x).trim()),
        N::Grid(kind, rows, _, _) => {
            let sep = if *kind == GridKind::Align { "" } else { ", " };
            let body: Vec<String> = rows.iter().map(|r| r.iter().map(|c| lin(c).trim().to_string()).collect::<Vec<_>>().join(sep)).collect();
            if *kind == GridKind::Matrix { format!("[{}]", body.join("; ")) } else { format!("({})", body.join("; ")) }
        }
        N::Accent(b, c) => {
            let s = lin(b);
            if s.is_empty() { format!("\u{25cc}{c}") } else { format!("{s}{c}") }
        }
        N::Line(b, over) => lin(b).chars().flat_map(|c| [c, if *over { '\u{305}' } else { '\u{332}' }]).collect(),
        N::Style(x, _) | N::Align(_, x) | N::Scale(_, x) => lin(x),
        N::Phantom(x) => " ".repeat(lin(x).chars().count()),
        N::Move(dx, _) => if *dx > 0 { " ".into() } else { String::new() },
        N::LongDiv(x, _) => format!(")\u{305}{}", lin(x).chars().flat_map(|c| [c, '\u{305}']).collect::<String>()),
        N::MatForm(_) => String::new(),
    }
}

/// The equation as one line of text (Unicode symbols, `a/b`, `x²`), for
/// screens that cannot draw it.
pub fn linear(src: &str) -> String {
    let s = lin(&P::new(src).row(false));
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::MonoMetrics;

    #[test]
    fn fraction_and_scripts() {
        let e = layout("x sup 2 + {a+b} over 2 - sqrt {alpha}", 1200, &MonoMetrics);
        let text: String = e.runs.iter().flat_map(|r| r.text.iter()).collect();
        assert!(text.contains('x') && text.contains('2') && text.contains('α') && text.contains('√'), "{text}");
        assert_eq!(e.rules.len(), 2, "fraction bar + root bar");
        // the superscript sits above the baseline
        let sup = e.runs.iter().find(|r| r.text == vec!['2']).unwrap();
        assert!(sup.y < 0);
        assert!(e.asc > 200 && e.w > 0);
    }

    #[test]
    fn greek_and_case() {
        assert_eq!(greek("alpha"), Some('α'));
        assert_eq!(greek("OMEGA"), Some('Ω'));
        assert_eq!(greek("Omega"), Some('Ω'));
        assert_eq!(greek("pi"), Some('π'));
        assert_eq!(greek("pig"), None);
    }
}

#[cfg(test)]
#[path = "equation_tests.rs"]
mod equation_tests;
