//! Ready-made label sheets for the Labels list (6.x), and for every paper
//! definition where its paper comes from (Location) and whether printing
//! waits until it is loaded (Prompt to Load).  Both are kept beside the
//! paper definitions: the sheets in this table, the feed in `paperfeed.txt`.

use crate::doc::{Code, Document, El};
use crate::fmt::{load_papers, Fmt, Labels, Paper, PaperDef};
use crate::grid::Grid;
use crate::keys::{Func, Input};
use crate::ui::{Outcome, Screen, ScreenKind, Wp};

/// One sheet: name, metric (mm, else inches), sheet w × h, label w × h,
/// columns, rows, top-left corner (top, left), distance between labels
/// (column, row).
type Sheet = (&'static str, bool, (f64, f64), (f64, f64), u32, u32, (f64, f64), (f64, f64));

const LTR: (f64, f64) = (8.5, 11.0);
const A4: (f64, f64) = (210.0, 297.0);

/// The sheets: the numbers are the product numbers of the common label
/// sheets (several numbers in one row share the same layout).
const SHEETS: [Sheet; 37] = [
    ("5160 / 8160 Address 3 x 10", false, LTR, (2.625, 1.0), 3, 10, (0.5, 0.1875), (0.125, 0.0)),
    ("5260 Address 3 x 10", false, LTR, (2.625, 1.0), 3, 10, (0.5, 0.1875), (0.125, 0.0)),
    ("5161 / 8161 Address 2 x 10", false, LTR, (4.0, 1.0), 2, 10, (0.5, 0.15625), (0.1875, 0.0)),
    ("5261 Address 2 x 10", false, LTR, (4.0, 1.0), 2, 10, (0.5, 0.15625), (0.1875, 0.0)),
    ("5162 / 8162 Address 2 x 7", false, LTR, (4.0, 4.0 / 3.0), 2, 7, (5.0 / 6.0, 0.15625), (0.1875, 0.0)),
    ("5262 Address 2 x 7", false, LTR, (4.0, 4.0 / 3.0), 2, 7, (5.0 / 6.0, 0.15625), (0.1875, 0.0)),
    ("5163 / 8163 Shipping 2 x 5", false, LTR, (4.0, 2.0), 2, 5, (0.5, 0.15625), (0.1875, 0.0)),
    ("5263 Shipping 2 x 5", false, LTR, (4.0, 2.0), 2, 5, (0.5, 0.15625), (0.1875, 0.0)),
    ("5164 / 8164 Shipping 2 x 3", false, LTR, (4.0, 10.0 / 3.0), 2, 3, (0.5, 0.15625), (0.1875, 0.0)),
    ("5168 Shipping 2 x 2", false, LTR, (3.5, 5.0), 2, 2, (0.5, 0.5), (0.5, 0.0)),
    ("5126 / 8126 Half Sheet 1 x 2", false, LTR, (8.5, 5.5), 1, 2, (0.0, 0.0), (0.0, 0.0)),
    ("5165 / 8165 Full Sheet", false, LTR, (8.5, 11.0), 1, 1, (0.0, 0.0), (0.0, 0.0)),
    ("5167 / 8167 Return Address 4 x 20", false, LTR, (1.75, 0.5), 4, 20, (0.5, 0.28125), (0.3125, 0.0)),
    ("5267 Return Address 4 x 20", false, LTR, (1.75, 0.5), 4, 20, (0.5, 0.28125), (0.3125, 0.0)),
    ("5195 Return Address 4 x 15", false, LTR, (1.75, 2.0 / 3.0), 4, 15, (0.5, 0.28125), (0.3125, 0.0)),
    ("5266 File Folder 2 x 15", false, LTR, (3.4375, 2.0 / 3.0), 2, 15, (0.5, 0.53125), (0.5625, 0.0)),
    ("5366 File Folder 2 x 15", false, LTR, (3.4375, 2.0 / 3.0), 2, 15, (0.5, 0.53125), (0.5625, 0.0)),
    ("L7159 Address 3 x 8", true, A4, (63.5, 33.9), 3, 8, (12.9, 7.25), (2.5, 0.0)),
    ("L7160 Address 3 x 7", true, A4, (63.5, 38.1), 3, 7, (15.15, 7.25), (2.5, 0.0)),
    ("L7161 Address 3 x 6", true, A4, (63.5, 46.6), 3, 6, (8.7, 7.25), (2.5, 0.0)),
    ("L7162 Address 2 x 8", true, A4, (99.1, 33.9), 2, 8, (12.9, 4.65), (2.5, 0.0)),
    ("L7163 Address 2 x 7", true, A4, (99.1, 38.1), 2, 7, (15.15, 4.65), (2.5, 0.0)),
    ("L7173 Shipping 2 x 5", true, A4, (99.1, 57.0), 2, 5, (6.0, 4.65), (2.5, 0.0)),
    ("L7165 Parcel 2 x 4", true, A4, (99.1, 67.7), 2, 4, (13.1, 4.65), (2.5, 0.0)),
    ("L7166 Parcel 2 x 3", true, A4, (99.1, 93.1), 2, 3, (8.85, 4.65), (2.5, 0.0)),
    ("L7169 Parcel 2 x 2", true, A4, (99.1, 139.0), 2, 2, (9.5, 4.65), (2.5, 0.0)),
    ("L7168 Half Sheet 1 x 2", true, A4, (199.6, 143.5), 1, 2, (5.0, 5.2), (0.0, 0.0)),
    ("L7167 Full Sheet", true, A4, (199.6, 289.1), 1, 1, (3.95, 5.2), (0.0, 0.0)),
    ("A4 3 x 10 (70 x 29.7 mm)", true, A4, (70.0, 29.7), 3, 10, (0.0, 0.0), (0.0, 0.0)),
    ("A4 3 x 8 (70 x 36 mm)", true, A4, (70.0, 36.0), 3, 8, (4.5, 0.0), (0.0, 0.0)),
    ("A4 3 x 8 (70 x 37 mm)", true, A4, (70.0, 37.0), 3, 8, (0.5, 0.0), (0.0, 0.0)),
    ("A4 3 x 7 (70 x 42.3 mm)", true, A4, (70.0, 42.3), 3, 7, (0.45, 0.0), (0.0, 0.0)),
    ("A4 2 x 8 (105 x 37 mm)", true, A4, (105.0, 37.0), 2, 8, (0.5, 0.0), (0.0, 0.0)),
    ("A4 2 x 7 (105 x 42.3 mm)", true, A4, (105.0, 42.3), 2, 7, (0.45, 0.0), (0.0, 0.0)),
    ("A4 2 x 5 (105 x 57 mm)", true, A4, (105.0, 57.0), 2, 5, (6.0, 0.0), (0.0, 0.0)),
    ("A4 2 x 4 (105 x 74 mm)", true, A4, (105.0, 74.0), 2, 4, (0.5, 0.0), (0.0, 0.0)),
    ("A4 1 x 2 (210 x 148.5 mm)", true, A4, (210.0, 148.5), 1, 2, (0.0, 0.0), (0.0, 0.0)),
];

/// The ready-made label definitions (type Labels).
pub fn predefined() -> Vec<PaperDef> {
    SHEETS
        .iter()
        .map(|&(name, metric, sheet, size, cols, rows, (top, left), (gc, gr))| {
            let u = |v: f64| if metric { crate::fmt::mm(v) } else { (v * 1200.0).round() as i32 };
            let (w, h) = (u(size.0), u(size.1));
            // margins inside a label: a little room, less on small labels, more on big ones
            let (ml, mr, mt) = if w >= 6000 && h >= 6000 { (600, 600, 600) } else { (180.min(w / 8), 120.min(w / 10), 120.min(h / 8)) };
            let labels = Labels { w, h, cols, rows, top: u(top), left: u(left), gap_col: u(gc), gap_row: u(gr), ml, mr, mt, mb: if mt == 600 { 600 } else { 0 } };
            PaperDef { name: name.into(), paper: Paper { w: u(sheet.0), h: u(sheet.1), ty: "Labels".into(), labels: Some(labels) } }
        })
        .collect()
}

/// The user's definitions and then the ready-made sheets.
pub fn all_defs() -> Vec<PaperDef> {
    let mut v = load_papers();
    v.extend(predefined());
    v
}

// ------------------------------------------------------------ paper feed

/// Where a paper comes from and whether printing waits for it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Handling {
    /// 0 continuous, 1 a bin of the sheet feeder, 2 fed by hand
    pub location: u8,
    pub bin: u8,
    pub prompt: bool,
}

pub const LOCATIONS: [&str; 3] = ["Continuous", "Bin Number", "Manual"];

impl Handling {
    pub fn location_text(&self) -> String {
        match self.location {
            1 => format!("Bin {}", self.bin.max(1)),
            2 => "Manual".into(),
            _ => "Continuous".into(),
        }
    }
    /// Printing waits until this paper is loaded.
    pub fn asks(&self) -> bool {
        self.prompt || self.location == 2
    }
}

fn feed_file() -> std::path::PathBuf {
    crate::settings::config_dir().join("paperfeed.txt")
}

fn load_feed() -> Vec<(String, Handling)> {
    let t = std::fs::read_to_string(feed_file()).unwrap_or_default();
    t.lines()
        .filter_map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            let n = |k: usize| f.get(k).and_then(|s| s.trim().parse::<u8>().ok()).unwrap_or(0);
            (f.len() >= 4).then(|| (f[0].to_string(), Handling { location: n(1).min(2), bin: n(2), prompt: n(3) != 0 }))
        })
        .collect()
}

fn save_feed(v: &[(String, Handling)]) {
    let t: String = v.iter().map(|(n, h)| format!("{}\t{}\t{}\t{}\n", n.replace(['\t', '\n'], " "), h.location, h.bin, h.prompt as u8)).collect();
    let _ = std::fs::create_dir_all(crate::settings::config_dir());
    let _ = std::fs::write(feed_file(), t);
}

/// The feed of the definition called `name` (continuous, no prompt when none is kept).
pub fn handling(name: &str) -> Handling {
    load_feed().into_iter().find(|(n, _)| n == name).map(|(_, h)| h).unwrap_or_default()
}

/// Keep the feed of `name` (the plain one is not written down).
pub fn set_handling(name: &str, h: Handling) {
    let mut v = load_feed();
    let had = v.iter().any(|(n, _)| n == name);
    v.retain(|(n, _)| n != name);
    if h != Handling::default() {
        v.push((name.to_string(), h));
    } else if !had {
        return;
    }
    save_feed(&v);
}

/// The edit screen of a definition closed (the papers are saved): its feed
/// under its new name; the old name's goes when no definition has it.
pub fn keep_handling(old: &str, new: &str, h: Handling) {
    if old != new {
        forget_handling(old);
    }
    set_handling(new, h);
}

/// The definition was deleted (forgotten only when no definition of that name is left).
pub fn forget_handling(name: &str) {
    if !load_papers().iter().any(|d| d.name == name) {
        set_handling(name, Handling::default());
    }
}

// ------------------------------------------------------ prompt to load

/// The definition a paper code stands for: the same definition, else the
/// same size, type and labels or not.
fn def_of<'a>(p: &Paper, defs: &'a [PaperDef]) -> Option<&'a PaperDef> {
    defs.iter().find(|d| d.paper == *p).or_else(|| defs.iter().find(|d| d.paper.w == p.w && d.paper.h == p.h && d.paper.ty == p.ty && d.paper.labels.is_some() == p.labels.is_some()))
}

/// The papers of `doc` that must be loaded before printing (Prompt to Load,
/// or fed by hand), each once, in the order of the document.
pub fn load_prompts(doc: &Document) -> Vec<String> {
    let defs = all_defs();
    let feed = load_feed();
    prompts_in(doc, &defs, |n| feed.iter().find(|(m, _)| m == n).map(|x| x.1).unwrap_or_default())
}

pub fn prompts_in(doc: &Document, defs: &[PaperDef], feed: impl Fn(&str) -> Handling) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for e in doc.initial_codes.iter().chain(doc.els.iter()) {
        if let El::Code(Code::Fmt(Fmt::Paper(p))) = e {
            if let Some(d) = def_of(p, defs) {
                if feed(&d.name).asks() && !out.contains(&d.name) {
                    out.push(d.name.clone());
                }
            }
        }
    }
    out
}

/// Before a print job with paper to load: a question that names it
/// (Enter or G runs `go`, Esc or Cancel stops the job).
pub fn ask_before_print(wp: &Wp, go: impl FnOnce(&mut Wp) + 'static) -> Box<dyn Screen> {
    Box::new(LoadAsk { names: load_prompts(&wp.ed_ref().doc), go: Some(Box::new(go)), focus: crate::dlg::Focus::new(0) })
}

struct LoadAsk {
    names: Vec<String>,
    go: Option<Box<dyn FnOnce(&mut Wp)>>,
    /// (6.x) the button with the focus: 0 Go, 1 Stop
    focus: crate::dlg::Focus,
}

impl LoadAsk {
    fn text(&self) -> String {
        let list = self.names.iter().map(|n| format!("\"{n}\"")).collect::<Vec<_>>().join(", ");
        format!("Load the paper {list} into the printer")
    }
}

impl Screen for LoadAsk {
    fn kind(&self) -> ScreenKind {
        ScreenKind::Question
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        if crate::dlg::on() {
            if self.focus.key(i, 2) {
                return Outcome::Keep;
            }
            if matches!(i, Input::Func(Func::Enter) | Input::Char(' ')) {
                return self.input(wp, &Input::Char(if self.focus.is(1) { 's' } else { 'g' }));
            }
        }
        match i {
            Input::Func(Func::Enter) | Input::Char('g' | 'G') => {
                if let Some(f) = self.go.take() {
                    f(wp);
                }
                Outcome::Close
            }
            Input::Func(Func::Cancel | Func::Esc | Func::Exit) | Input::Char('s' | 'S') => Outcome::Close,
            _ => Outcome::Keep,
        }
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let q = self.text();
        if crate::dlg::on() {
            let q: Vec<char> = q.chars().collect();
            let inner = q.len().clamp(30, g.cols.saturating_sub(8).max(30));
            let lines: Vec<String> = q.chunks(inner).map(|c| c.iter().collect()).collect();
            let (w, h) = (inner + 6, lines.len() + 5);
            let (x, y) = crate::dlg::place(g, w, h);
            crate::dlg::frame(g, x, y, w, h, "Load Paper");
            for (k, l) in lines.iter().enumerate() {
                g.text(x + 3, y + 2 + k, l, crate::dlg::BOX);
            }
            let by = y + h - 2;
            let bx = x + (w - 18) / 2;
            let e = crate::dlg::button(wp, g, bx, by, "Go", self.focus.is(0), Input::Char('g'));
            crate::dlg::button(wp, g, e + 4, by, "Stop", self.focus.is(1), Input::Func(Func::Cancel));
            g.cursor = Some((if self.focus.is(1) { e + 5 } else { bx + 1 }, by));
            return;
        }
        let row = g.rows - 1;
        let st = wp.theme.normal;
        g.fill_row(row, 0, g.cols, ' ', st);
        let c = g.text(0, row, &format!("{q}; G Go, Esc Stop: "), st);
        g.cursor = Some((c.min(g.cols.saturating_sub(1)), row));
    }
}

#[cfg(test)]
#[path = "labeldefs_tests.rs"]
mod tests;
