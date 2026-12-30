//! Ctrl-F5: Document Information (word/character/line counts for invoices,
//! incl. standard lines "Normzeilen" of 55 characters), Save As in every
//! export format, and inserting hyperlinks / bookmarks.

use crate::doc::*;
use crate::grid::*;
use crate::keys::{Func, Input};
use crate::screens::*;
use crate::ui::{Outcome, Screen, Wp};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Stats {
    pub words: usize,
    pub chars: usize,
    pub chars_no_spaces: usize,
    pub paragraphs: usize,
}

/// Words in a space-free token.  Like Word: every Chinese/Japanese
/// character counts as one word (they are written without spaces); the
/// other runs of letters/digits in between count as one word each.
fn count_words(tok: &str) -> usize {
    let mut n = 0;
    let mut in_word = false;
    for c in tok.chars() {
        if crate::cjk::breaks_anywhere(c) {
            if c.is_alphanumeric() {
                n += 1;
            }
            in_word = false;
        } else if c.is_alphanumeric() {
            if !in_word {
                n += 1;
                in_word = true;
            }
        }
    }
    n
}

impl Stats {
    fn add_text(&mut self, s: &str) {
        for para in s.split(['\n', '\u{c}']) {
            if para.chars().any(|c| !c.is_whitespace()) {
                self.paragraphs += 1;
            }
            self.words += para.split_whitespace().map(count_words).sum::<usize>();
            for c in para.chars() {
                if c == '\r' || c == '\u{ad}' {
                    continue;
                }
                self.chars += 1;
                if !c.is_whitespace() {
                    self.chars_no_spaces += 1;
                }
            }
        }
    }
    pub fn std_lines(&self, per_line: u32) -> f64 {
        self.chars as f64 / per_line.max(1) as f64
    }
    pub fn std_pages(&self) -> f64 {
        self.chars as f64 / 1800.0
    }
}

/// Counts for elements; `nested` also counts footnotes/endnotes, headers,
/// footers and comments.
pub fn stats(els: &[El], nested: bool) -> Stats {
    let mut st = Stats::default();
    let d = Document { els: els.to_vec(), ..Default::default() };
    // table cells are separate "paragraphs": treat [Cell]/[Row] as breaks
    let mut text = String::new();
    for e in &d.els {
        match e {
            El::Code(Code::Cell | Code::Row | Code::TblOff) => text.push('\n'),
            El::Code(Code::Note { els, .. } | Code::HeadFoot { els, .. }) if nested => {
                let s = stats(els, true);
                st.words += s.words;
                st.chars += s.chars;
                st.chars_no_spaces += s.chars_no_spaces;
                st.paragraphs += s.paragraphs;
            }
            El::Code(Code::Comment(c)) if nested => {
                let mut s = Stats::default();
                s.add_text(&crate::comments::plain(c));
                st.words += s.words;
                st.chars += s.chars;
                st.chars_no_spaces += s.chars_no_spaces;
            }
            e => text.push_str(&Document { els: vec![e.clone()], ..Default::default() }.plain_text(0, 1)),
        }
    }
    st.add_text(&text);
    st
}

/// Parse a money amount typed German or English style ("1,20" / "1.20").
pub fn parse_rate(s: &str) -> Option<f64> {
    let t: String = s.trim().chars().filter(|c| c.is_ascii_digit() || *c == ',' || *c == '.').collect();
    if t.is_empty() {
        return None;
    }
    let t = match (t.rfind(','), t.rfind('.')) {
        (Some(c), Some(p)) if c > p => t.replace('.', "").replace(',', "."),
        (Some(_), Some(_)) => t.replace(',', ""),
        (Some(_), None) => t.replace(',', "."),
        _ => t,
    };
    t.parse().ok()
}

fn fmt_num(v: f64, places: usize, german: bool) -> String {
    let s = format!("{v:.places$}");
    let (int, frac) = match s.split_once('.') {
        Some((a, b)) => (a.to_string(), Some(b.to_string())),
        None => (s.clone(), None),
    };
    let mut g = String::new();
    for (k, c) in int.chars().rev().enumerate() {
        if k > 0 && k % 3 == 0 {
            g.push(if german { '.' } else { ',' });
        }
        g.push(c);
    }
    let mut out: String = g.chars().rev().collect();
    if let Some(f) = frac {
        out.push(if german { ',' } else { '.' });
        out.push_str(&f);
    }
    out
}

pub struct DocInfo {
    main: Stats,
    all: Stats,
    block: Option<Stats>,
    lines: usize,
    pages: u32,
    footnotes: usize,
}

pub fn open(wp: &mut Wp) {
    wp.ed().relayout();
    let e = wp.ed_ref();
    let els = &e.doc.els;
    let block = e.block_range().map(|(a, b)| stats(&els[a..b], true));
    let lines = e.layout.lines.iter().filter(|l| l.start < l.end).count();
    let footnotes = els.iter().filter(|x| matches!(x, El::Code(Code::Note { .. }))).count();
    let info = DocInfo { main: stats(els, false), all: stats(els, true), block, lines, pages: e.layout.pages.max(1), footnotes };
    wp.push(Box::new(info));
}

impl DocInfo {
    fn report(&self, wp: &Wp) -> Vec<(String, Vec<String>)> {
        let ext = &wp.settings.ext;
        let de = !matches!(crate::spell::current_lang(wp).as_str(), "US" | "UK");
        let n = |v: usize| fmt_num(v as f64, 0, de);
        let f2 = |v: f64| fmt_num(v, 2, de);
        let mut cols: Vec<&Stats> = vec![&self.main, &self.all];
        if let Some(b) = &self.block {
            cols.push(b);
        }
        let row = |label: &str, f: &dyn Fn(&Stats) -> String| (label.to_string(), cols.iter().map(|s| f(s)).collect::<Vec<_>>());
        let mut v = vec![
            row("Words", &|s| n(s.words)),
            row("Characters (with spaces)", &|s| n(s.chars)),
            row("Characters (without spaces)", &|s| n(s.chars_no_spaces)),
            row("Paragraphs", &|s| n(s.paragraphs)),
            row(&format!("Standard lines ({} characters)", ext.line_chars), &|s| f2(s.std_lines(ext.line_chars))),
            row("Standard pages (1800 characters)", &|s| f2(s.std_pages())),
        ];
        if let Some(rate) = parse_rate(&ext.line_rate) {
            v.push(row(&format!("Amount at {} per line", ext.line_rate), &|s| f2((s.std_lines(ext.line_chars) * 100.0).ceil() / 100.0 * rate)));
        }
        v.push(("Lines (as printed)".into(), vec![n(self.lines)]));
        v.push(("Pages".into(), vec![n(self.pages as usize)]));
        v.push(("Footnotes/endnotes".into(), vec![n(self.footnotes)]));
        v
    }

    fn as_text(&self, wp: &Wp) -> String {
        let mut s = String::new();
        let name = wp.ed_ref().path.as_ref().map(|p| p.display().to_string()).unwrap_or_default();
        s.push_str(&format!("Document Information {name}\n"));
        s.push_str(&format!("{:<38}\t{:>14}\t{:>14}\n", "", "Text", "+ Notes/Headers"));
        for (l, vals) in self.report(wp) {
            s.push_str(&format!("{l:<38}"));
            for v in vals {
                s.push_str(&format!("\t{v:>14}"));
            }
            s.push('\n');
        }
        s
    }
}

impl Screen for DocInfo {
    fn full_screen(&self) -> bool {
        true
    }

    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        match i {
            Input::Char('1' | 'p' | 'P') => Outcome::Push(Prompt::new("Price per standard line:", &wp.settings.ext.line_rate.clone(), |wp, s| {
                if let Some(s) = s {
                    let mut st = wp.settings.clone();
                    st.ext.line_rate = s.trim().to_string();
                    let _ = st.save();
                    wp.settings = st;
                }
                None
            })),
            Input::Char('2' | 'c' | 'C') => Outcome::Push(Prompt::new("Characters per standard line:", &wp.settings.ext.line_chars.to_string(), |wp, s| {
                if let Some(n) = s.and_then(|s| s.trim().parse::<u32>().ok()) {
                    let mut st = wp.settings.clone();
                    st.ext.line_chars = n.clamp(20, 200);
                    let _ = st.save();
                    wp.settings = st;
                }
                None
            })),
            Input::Char('3' | 'y' | 'Y') => {
                let t = self.as_text(wp);
                match crate::clipboard::set_text(&t) {
                    Ok(()) => wp.flash("Figures copied to the clipboard"),
                    Err(e) => wp.flash(&format!("ERROR: {e}")),
                }
                Outcome::Keep
            }
            Input::Func(Func::Exit) => Outcome::CloseAll,
            Input::Func(Func::Cancel | Func::Esc | Func::Enter) | Input::Char('0' | ' ') => Outcome::Close,
            _ => Outcome::Keep,
        }
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let st = wp.theme.normal;
        let hi = wp.theme.bold;
        g.clear(st);
        g.text(0, 0, "Document Information", hi);
        if let Some(p) = &wp.ed_ref().path {
            g.text(22, 0, &p.display().to_string(), st);
        }
        let (c1, c2, c3) = (40usize, 54usize, 70usize);
        let right = |g: &mut Grid, col_end: usize, row: usize, s: &str, sty| {
            let w = s.chars().count();
            g.text(col_end.saturating_sub(w), row, s, sty);
        };
        right(g, c1 + 12, 2, "Text", hi);
        right(g, c2 + 14, 2, "+Notes/Headers", hi);
        if self.block.is_some() {
            right(g, c3 + 9, 2, "Block", hi);
        }
        let mut row = 4;
        for (label, vals) in self.report(wp) {
            if row + 5 >= g.rows {
                break;
            }
            g.text(5, row, &label, st);
            for (k, v) in vals.iter().enumerate() {
                let end = [c1 + 12, c2 + 14, c3 + 9][k.min(2)];
                right(g, end, row, v, if k == 0 { hi } else { st });
            }
            row += 1;
            if label.starts_with("Paragraphs") || label.starts_with("Amount") || label.starts_with("Standard pages") && parse_rate(&wp.settings.ext.line_rate).is_none() {
                row += 1;
            }
        }
        let fr = g.rows - 1;
        let items = ["1 ~Price per Line", "2 ~Characters per Line", "3 Cop~y to Clipboard"];
        let mut c = 0;
        for (k, it) in items.iter().enumerate() {
            let c0 = c;
            c = g.text_menu(c, fr, it, st, hi);
            wp.hit(fr, c0, c, crate::ui::HitAction::Input(Input::Char(char::from(b'1' + k as u8))));
            c = g.text(c, fr, "; ", st);
        }
        let c = g.text_answer(c.saturating_sub(2), fr, "0", st, wp.strong());
        g.cursor = Some((c.saturating_sub(1), fr));
    }
}

// ============================================================== Save As

const FORMATS: [(&str, &str); 9] = [
    ("~Word (.docx)", "docx"),
    ("~PDF", "pdf"),
    ("~OpenDocument (.odt)", "odt"),
    ("~RTF", "rtf"),
    ("~HTML (e-mail)", "html"),
    ("~Text", "txt"),
    ("BSW ~stream (.bsw)", "bsw"),
    ("WordP~erfect 5.1 (.wp5)", "wp5"),
    ("~More", ""),
];

/// The formats behind 9 More.
const MORE: [(&str, &str); 3] = [("~Flat ODF (.fodt)", "fodt"), ("ODF ~Template (.ott)", "ott"), ("~WordPerfect 6 (.wpd)", "wpd")];

/// Ctrl-F5, 3 Save As.
pub fn save_as_menu() -> Box<dyn Screen> {
    let items: Vec<&str> = FORMATS.iter().map(|f| f.0).collect();
    MenuLine::new(&items, |wp, k| {
        let ext = FORMATS[k].1;
        if ext == "txt" {
            let names: Vec<&str> = vec!["~UTF-8", "~Windows-1252 (Western)", "~DOS 850", "Windows-1251 (~Cyrillic)"];
            return Some(MenuLine::new(&names, |wp, k| Some(save_prompt(wp, "txt", Some(crate::export::TextEnc::ALL[k])))) as Box<dyn Screen>);
        }
        if ext.is_empty() {
            let names: Vec<&str> = MORE.iter().map(|f| f.0).collect();
            return Some(MenuLine::new(&names, |wp, k| Some(save_prompt(wp, MORE[k].1, None))) as Box<dyn Screen>);
        }
        Some(save_prompt(wp, ext, None))
    })
    .title62("Save As: Format")
}

fn save_prompt(wp: &mut Wp, ext: &'static str, enc: Option<crate::export::TextEnc>) -> Box<dyn Screen> {
    let label = wp.doc_label();
    let label = if label.is_empty() { String::new() } else { std::path::Path::new(&label).with_extension(ext).display().to_string() };
    crate::fileprompt::FilePrompt::new(Prompt::new("Document to be saved:", &label, move |wp, s| {
        let s = s?;
        if s.trim().is_empty() {
            return None;
        }
        let mut p = wp.resolve_path(&s);
        if p.extension().is_none() {
            p.set_extension(ext);
        }
        save_as(wp, &p, ext, enc);
        None
    }), "save")
}

/// Save a copy in another format (the document keeps its own name).
pub fn save_as(wp: &mut Wp, p: &std::path::Path, ext: &str, enc: Option<crate::export::TextEnc>) {
    save_as_in(wp, p, ext, enc, false);
}

/// `save_as`, but the format is `ext` whatever `p` is called (`/saveto…`
/// with `/out-`: the switch decides the format, not the name).
pub fn save_as_format(wp: &mut Wp, p: &std::path::Path, ext: &str, enc: Option<crate::export::TextEnc>) {
    save_as_in(wp, p, ext, enc, true);
}

fn save_as_in(wp: &mut Wp, p: &std::path::Path, ext: &str, enc: Option<crate::export::TextEnc>, forced: bool) {
    let doc = wp.ed_ref().doc.clone();
    let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let res = match (ext, enc) {
        ("pdf", _) => {
            crate::print::save_pdf(wp, p);
            return;
        }
        (_, Some(enc)) => crate::fileio::save_text(p, &doc, enc).map(|lost| {
            if lost > 0 {
                wp.flash(&format!("Saved — {lost} characters not available in {} (written as ?)", enc.name()));
            } else {
                wp.flash(&format!("Saved {name} ({})", enc.name()));
            }
        }),
        // a WordPerfect 5.1 file cannot hold everything: say what was left out
        ("wp5" | "wpd", _) => {
            let (bytes, lost) = if ext == "wp5" { crate::wp5w::report(&doc) } else { crate::fmt_wp6w::report(&doc) };
            crate::fileio::save_bytes(p, &bytes).map(|()| {
                if lost.is_empty() {
                    wp.flash(&format!("Saved {name}"));
                } else {
                    wp.flash(&format!("Saved {name} — not kept: {}", lost.join(", ")));
                }
            })
        }
        _ => if forced { crate::fileio::save_format(p, &doc, ext) } else { crate::fileio::save(p, &doc) }.map(|()| {
            // (RTF and OpenDocument have no Delay Codes)
            let lost = crate::borders::format_losses(&if forced { p.with_extension(ext) } else { p.to_path_buf() }, &doc);
            if lost.is_empty() {
                wp.flash(&format!("Saved {name}"));
            } else {
                wp.flash(&format!("Saved {name} — not kept: {}", lost.join(", ")));
            }
        }),
    };
    if let Err(e) = res {
        wp.flash(&format!("ERROR: Can't save file — {e}"));
    }
}

// ======================================================= links/bookmarks

/// Ctrl-F5, 8 Link/Bookmark.
pub fn link_menu() -> Box<dyn Screen> {
    // (5: the Bookmark box of 6.2)
    // (6 Hypertext: the choices of 6.2, an extra)
    let items: &[&str] = if crate::dlg::extras() { &["~Hyperlink", "~Bookmark", "~Go to Bookmark", "~Open Link at Cursor", "Bookmark ~List", "Hyper~text"] } else { &["~Hyperlink", "~Bookmark", "~Go to Bookmark", "~Open Link at Cursor", "Bookmark ~List"] };
    MenuLine::new(items, link_pick).title62("Link/Bookmark")
}

/// Choice `k` of Link/Bookmark.
pub fn link_pick(wp: &mut Wp, k: usize) -> Option<Box<dyn Screen>> {
    match k {
        0 => {
            let init = wp.ed_ref().block_els().map(|els| Document { els, ..Default::default() }.plain_text(0, usize::MAX)).filter(|t| t.contains('.') && !t.contains(' ')).unwrap_or_default();
            Some(Prompt::new("Address (URL, e-mail or #bookmark):", &init, |wp, s| {
                if let Some(s) = s {
                    let u = if s.trim().starts_with('#') { s.trim().to_string() } else { crate::links::normalize_url(&s) };
                    crate::links::insert_link(wp, &u);
                }
                None
            }) as Box<dyn Screen>)
        }
        1 => Some(Prompt::new("Bookmark name:", "", |wp, s| {
            if let Some(s) = s {
                crate::links::insert_bookmark(wp, &s);
            }
            None
        }) as Box<dyn Screen>),
        2 => {
            let names: Vec<String> = wp.ed_ref().doc.els.iter().filter_map(|e| if let El::Code(Code::Bookmark(n)) = e { Some(n.clone()) } else { None }).collect();
            let first = names.first().cloned().unwrap_or_default();
            Some(Prompt::new("Go to bookmark:", &first, |wp, s| {
                if let Some(s) = s.filter(|s| !s.trim().is_empty()) {
                    crate::links::follow(wp, &format!("#{}", s.trim()));
                }
                None
            }) as Box<dyn Screen>)
        }
        4 => Some(crate::bookmarks::screen()),
        5 => Some(crate::hyper62::menu()),
        _ => {
            let e = wp.ed_ref();
            match crate::links::link_at(&e.doc.els, e.cursor) {
                Some(u) => crate::hyper62::follow(wp, &u),
                None => wp.flash("No link at the cursor"),
            }
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts() {
        let mut d = Document::from_text("Das ist ein Test.\n\nZweiter  Absatz – mit Strich.");
        d.els.push(El::Code(Code::Note { kind: NoteKind::Foot, els: Document::from_text("Eine Fußnote").els }));
        let s = stats(&d.els, false);
        assert_eq!(s.words, 8);
        assert_eq!(s.paragraphs, 2);
        assert_eq!(s.chars, 17 + 29);
        assert_eq!(s.chars_no_spaces, 14 + 24);
        let a = stats(&d.els, true);
        assert_eq!(a.words, 10);
        assert_eq!(a.chars, 46 + 12);
        assert!((s.std_lines(55) - 46.0 / 55.0).abs() < 1e-9);
    }

    #[test]
    fn rates_and_numbers() {
        assert_eq!(parse_rate("1,20"), Some(1.2));
        assert_eq!(parse_rate("1.234,50 €"), Some(1234.5));
        assert_eq!(parse_rate("1,234.50"), Some(1234.5));
        assert_eq!(parse_rate(""), None);
        assert_eq!(fmt_num(12345.678, 2, true), "12.345,68");
        assert_eq!(fmt_num(1234.0, 0, false), "1,234");
    }

    #[test]
    fn screen_draws() {
        let mut wp = Wp::new(80, 25);
        for c in "Hallo Welt".chars() {
            wp.ed().insert_char(c);
        }
        wp.settings.ext.line_rate = "1,10".into();
        open(&mut wp);
        let mut g = Grid::new(80, 25, wp.theme.normal);
        wp.draw(&mut g);
        let text: String = (0..25).map(|r| (0..80).map(|c| g.get(c, r).unwrap().ch).collect::<String>() + "\n").collect();
        assert!(text.contains("Words"), "{text}");
        assert!(text.contains("Standard lines (55 characters)"), "{text}");
        assert!(text.contains("Amount at 1,10 per line"), "{text}");
    }
}

#[cfg(test)]
mod cjk_count_tests {
    #[test]
    fn cjk_characters_are_words() {
        let d = crate::doc::Document::from_text("中文测试。 Hello world 日本語です\n한국어 문장입니다.");
        // 中文测试 = 4, Hello world = 2, 日本語です = 5, Korean by spaces = 2
        assert_eq!(super::stats(&d.els, false).words, 13);
    }
}
