//! The merge of 6.x on top of the 5.1 engine: what a document is for a
//! merge (form file, data file as text, data file as a table), the Merge
//! Codes boxes of the three kinds, Field Names, the Run Merge box with its
//! options (output, repeat, blank fields, page breaks, record selection by
//! marks, range and conditions, an envelope for each record), and the stop
//! at a KEYBOARD command.
//!
//! In the 6.x interface Shift-F9 and Ctrl-F9, 1 open these boxes; in the
//! 5.1 interface they are extras (Shift-F9, 7 to 9; Ctrl-F9, R).

use super::*;
use crate::dlg;
use crate::menus::{Edit, Form, Item};
use std::cell::RefCell;

// ================================================================ file kind

/// What the document is for a merge: 0 not said, 1 form file, 2 data
/// file (text), 3 data file (table).  Said with Shift-F9 and kept in the
/// document; a document that does not say is known by its codes.
pub fn kind_of(doc: &Document) -> u8 {
    if doc.opts.merge_kind != 0 {
        return doc.opts.merge_kind;
    }
    let mut form = false;
    for e in &doc.els {
        if let El::Code(Code::Merge(n)) = e {
            if matches!(n.as_str(), "END FIELD" | "END RECORD" | "FIELD NAMES") {
                return 2;
            }
            form = true;
        }
    }
    form as u8
}

fn set_kind(wp: &mut Wp, k: u8) {
    let e = wp.ed();
    if e.doc.opts.merge_kind != k {
        e.doc.opts.merge_kind = k;
        e.modified = true;
    }
}

/// Shift-F9 in the 6.x interface: the question what the document is,
/// then (and from then on) the Merge Codes box of that kind.
pub fn codes_box(wp: &mut Wp) {
    let b = match kind_of(&wp.ed_ref().doc) {
        0 => kind_box(),
        k => box_of(k),
    };
    wp.push(b);
}

fn kind_box() -> Box<dyn Screen> {
    MenuLine::new(&["~Form", "~Data [Text]", "Data [~Table]"], |wp, k| {
        set_kind(wp, k as u8 + 1);
        Some(box_of(k as u8 + 1))
    })
    .title62("Merge Codes")
}

fn box_of(kind: u8) -> Box<dyn Screen> {
    match kind {
        2 => MenuLine::new(&["End ~Field", "~End Record", "Field ~Names...", "~Display of Merge Codes", "~Merge Codes...", "Change File ~Type..."], |wp, k| match k {
            0 => pick_command(wp, "END FIELD"),
            1 => pick_command(wp, "END RECORD"),
            2 => Some(FieldNames::new(wp, false)),
            3 => Some(display_menu()),
            4 => Some(CommandList::new()),
            _ => Some(kind_box()),
        })
        .title62("Merge Codes (Text Data File)")
        .keys62("1234  ")
        .func_pick(Func::MergeCodes, 4),
        3 => MenuLine::new(
            &["~Create a Table with Field Names...", "Add a Row (~above)", "Add a Row (~below)", "Delete a ~Row", "Add a Column (~left)", "Add a Column (r~ight)", "Delete a Col~umn", "~Display of Merge Codes", "~Merge Codes...", "Change File ~Type..."],
            |wp, k| {
                match k {
                    0 => return Some(FieldNames::new(wp, true)),
                    1 => crate::tables::insert_rows_at(wp, 1, false),
                    2 => crate::tables::insert_rows_at(wp, 1, true),
                    3 => crate::tables::delete_rows(wp, 1),
                    4 => crate::tables::insert_cols_at(wp, 1, false),
                    5 => crate::tables::insert_cols_at(wp, 1, true),
                    6 => crate::tables::delete_cols(wp, 1),
                    7 => return Some(display_menu()),
                    8 => return Some(CommandList::new()),
                    _ => return Some(kind_box()),
                }
                None
            },
        )
        .title62("Merge Codes (Table Data File)")
        .keys62("12345678  ")
        .func_pick(Func::MergeCodes, 8),
        _ => MenuLine::new(&["~Field", "~Keyboard", "~Page Off", "~Comment", "~Variable", "~Display of Merge Codes", "~Merge Codes...", "Change File ~Type..."], |wp, k| match k {
            0 => pick_command(wp, "FIELD"),
            1 => pick_command(wp, "INPUT"),
            2 => pick_command(wp, "PAGE OFF"),
            3 => pick_command(wp, "COMMENT"),
            4 => pick_command(wp, "VARIABLE"),
            5 => Some(display_menu()),
            6 => Some(CommandList::new()),
            _ => Some(kind_box()),
        })
        .title62("Merge Codes (Form File)")
        .keys62("123456  ")
        .func_pick(Func::MergeCodes, 6),
    }
}

/// Display of Merge Codes: full, as markers, hidden.
pub fn display_menu() -> Box<dyn Screen> {
    MenuLine::new(&["Show ~Full Codes", "Show Codes as ~Icons", "~Hide Codes"], |wp, k| {
        set_display_mode(wp, k as u8);
        None
    })
    .title62("Display of Merge Codes")
}

fn set_display_mode(wp: &mut Wp, mode: u8) {
    crate::setup::change(wp, move |s| s.merge_display = mode);
    set_display(mode);
    for e in wp.docs.iter_mut() {
        e.relayout();
    }
    wp.after_edit();
}

// ============================================================== a panel

/// A box for the screens of this file: the dialog box of the 6.x
/// interface, or a plain frame in the colours of the 5.1 screen.
/// Returns its corner, the text style and the style of the keys.
fn panel(wp: &Wp, g: &mut Grid, w: usize, h: usize, title: &str) -> (usize, usize, Style, Style) {
    let (w, h) = (w.min(g.cols), h.min(g.rows));
    let (x, y) = dlg::place(g, w, h);
    if dlg::on() {
        dlg::frame(g, x, y, w, h, title);
        return (x, y, dlg::BOX, dlg::MN);
    }
    let st = wp.theme.normal;
    for r in y..y + h {
        let edge = r == y || r == y + h - 1;
        g.fill_row(r, x, x + w, if edge { '═' } else { ' ' }, st);
        let (a, b) = if r == y { ('╔', '╗') } else if edge { ('╚', '╝') } else { ('║', '║') };
        g.put(x, r, a, st);
        g.put(x + w - 1, r, b, st);
    }
    let t = format!(" {title} ");
    g.text(x + (w.saturating_sub(t.chars().count())) / 2, y, &t, wp.theme.bold);
    (x, y, st, wp.theme.bold)
}

fn clip(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

// ============================================================ field names

/// Field Names: the names of the fields of a data file, typed one by
/// one.  For a text data file they become the FIELD NAMES record at the
/// top; for a table (`table`) a new table whose first row holds them.
pub struct FieldNames {
    names: Vec<String>,
    input: String,
    sel: usize,
    table: bool,
    /// the focus of the 6.2 box: 0 the name and its list, 1 OK, 2 Cancel
    focus: dlg::Focus,
}

impl FieldNames {
    pub fn new(wp: &Wp, table: bool) -> Box<dyn Screen> {
        let names = if table { vec![] } else { parse_secondary(&prep(&wp.ed_ref().doc.els)).names };
        Box::new(FieldNames { sel: names.len(), names, input: String::new(), table, focus: dlg::Focus::new(0) })
    }

    fn take_input(&mut self) {
        let n = self.input.trim().to_string();
        self.input.clear();
        if !n.is_empty() {
            let at = self.sel.min(self.names.len());
            self.names.insert(at, n);
            self.sel = if at + 1 == self.names.len() { self.names.len() } else { at + 1 };
        }
    }

    fn accept(&mut self, wp: &mut Wp) {
        self.take_input();
        if self.names.is_empty() {
            return;
        }
        if self.table {
            table_with_names(wp, &self.names);
        } else {
            put_field_names(wp, &self.names);
        }
    }
}

/// The FIELD NAMES record at the top of a text data file (a record that
/// is there is replaced).
pub fn put_field_names(wp: &mut Wp, names: &[String]) {
    let e = wp.ed();
    let els = &e.doc.els;
    let n = els.len();
    let mut i = 0;
    while i < n && matches!(els[i], El::Code(Code::HRt) | El::Ch(' ')) {
        i += 1;
    }
    let mut rest = 0;
    if i < n && is_cmd(&els[i], "FIELD NAMES") {
        let mut j = scan_params(els, i + 1, 0, true).1;
        while j < n && !is_cmd(&els[j], "END RECORD") && !matches!(els[j], El::Ch(c) if !c.is_whitespace()) {
            j += 1;
        }
        if j < n && is_cmd(&els[j], "END RECORD") {
            j += 1;
        }
        while j < n && matches!(els[j], El::Code(Code::HPg | Code::HRt)) {
            j += 1;
        }
        rest = j;
    }
    let mut all = command_els("FIELD NAMES", names, true);
    all.extend(command_els("END RECORD", &[], false));
    let head = all.len();
    all.extend_from_slice(&els[rest..]);
    let end = all.len();
    e.set_els(all);
    e.cursor = if rest >= n { end } else { head };
    set_kind(wp, 2);
    wp.after_edit();
}

/// A data table at the cursor: one column per field, the names in the
/// first row, an empty row for the first record.
pub fn table_with_names(wp: &mut Wp, names: &[String]) {
    let names = &names[..names.len().min(25)];
    let i = &wp.ed_ref().doc.init;
    let width = (i.page_width - i.left - i.right).max(1200);
    let mut v = vec![El::Code(Code::TblDef { cols: vec![width / names.len().max(1) as i32; names.len()] }), El::Code(Code::Row)];
    for n in names {
        v.push(El::Code(Code::Cell));
        v.extend(n.chars().map(El::Ch));
    }
    v.push(El::Code(Code::Row));
    let first = v.len() + 1;
    v.extend(names.iter().map(|_| El::Code(Code::Cell)));
    v.push(El::Code(Code::TblOff));
    let e = wp.ed();
    let at = e.cursor;
    e.insert_els(&v);
    e.cursor = at + first;
    set_kind(wp, 3);
    wp.after_edit();
}

impl Screen for FieldNames {
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        // the 6.2 box: Tab and Shift-Tab go to OK and Cancel (Up and Down
        // stay the keys of the list), Enter or Space presses them
        if dlg::on() {
            if !matches!(i, Input::Func(Func::Up | Func::Down | Func::Left | Func::Right)) && self.focus.key(i, 3) {
                return Outcome::Keep;
            }
            if self.focus.at > 0 && matches!(i, Input::Func(Func::Enter) | Input::Char(' ')) {
                if self.focus.at == 2 {
                    return Outcome::Close;
                }
                self.accept(wp);
                return Outcome::Close;
            }
        }
        match i {
            Input::Char(c) => self.input.push(*c),
            Input::Func(Func::Backspace) => {
                self.input.pop();
            }
            Input::Func(Func::Up) => self.sel = self.sel.saturating_sub(1),
            Input::Func(Func::Down) => self.sel = (self.sel + 1).min(self.names.len()),
            Input::Func(Func::Del) => {
                if self.sel < self.names.len() {
                    self.names.remove(self.sel);
                }
            }
            // a name: into the list (before the highlighted one); nothing typed: done
            Input::Func(Func::Enter) if !self.input.trim().is_empty() => self.take_input(),
            Input::Func(Func::Enter | Func::Exit) => {
                self.accept(wp);
                return Outcome::Close;
            }
            Input::Func(Func::Cancel | Func::Esc) => return Outcome::Close,
            _ => {}
        }
        Outcome::Keep
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let (w, h) = (62, 21);
        let (x, y, st, hi) = panel(wp, g, w, h, "Field Names");
        g.text(x + 4, y + 2, "Field Name:", st);
        let c = g.text(x + 17, y + 2, &clip(&self.input, 40), st);
        dlg::inner(g, x + 2, y + 4, w - 4, 12, "");
        if !dlg::on() {
            for r in y + 4..y + 16 {
                for cx in x + 2..x + w - 2 {
                    let Some(ch) = g.get(cx, r).map(|c| c.ch) else { continue };
                    g.put(cx, r, ch, st);
                }
            }
        }
        g.text(x + 4, y + 4, "Field Name List", st);
        let top = self.sel.saturating_sub(9);
        for (k, n) in self.names.iter().enumerate().skip(top).take(10) {
            let s = if k == self.sel { if dlg::on() { dlg::SEL } else { wp.theme.block } } else { st };
            g.text(x + 4, y + 5 + k - top, &format!("{:<w$}", clip(n, w - 10), w = w - 10), s);
        }
        g.text(x + 4, y + 16, "Type a name and press Enter; Enter alone when done.", st);
        g.text(x + 4, y + 17, "Up/Down: a name of the list (the next one goes before it)", st);
        g.text(x + 4, y + 18, "Del: remove that name      Cancel: leave", st);
        let _ = hi;
        let at = self.focus.at;
        let b = dlg::ok_cancel(wp, g, x, w, y + h - 2, at != 2, at == 2, Input::Func(Func::Exit)) + 8;
        g.cursor = Some(match at {
            1 => (x + w - 19, y + h - 2),
            2 => (b + 3, y + h - 2),
            _ => (c, y + 2),
        });
    }
}

// ============================================================ run merge

/// An envelope for each data record: the size, the return address and
/// the mailing address (text with FIELD codes).
#[derive(Clone, Debug, PartialEq)]
pub struct Envelope {
    pub size: usize,
    pub ret: String,
    pub mail: Vec<El>,
}

/// The choices of the Run Merge box.
#[derive(Clone, Debug, PartialEq)]
pub struct RunOpts {
    /// empty: the document on the screen
    pub form: String,
    /// empty: no data file (a form filled from the keyboard)
    pub data: String,
    /// 0 current document, 1 unused document, 2 printer, 3 file
    pub output: u8,
    pub file: String,
    pub repeat: usize,
    pub remove_blank: bool,
    pub page_break: bool,
    pub select: Select,
    pub conds: Conds,
    pub envelope: Option<Envelope>,
}

impl Default for RunOpts {
    fn default() -> Self {
        RunOpts { form: String::new(), data: String::new(), output: 1, file: String::new(), repeat: 1, remove_blank: false, page_break: true, select: Select::All, conds: Conds::default(), envelope: None }
    }
}

thread_local! {
    /// The box keeps its choices for the session, as the one of 6.x does.
    static LAST: RefCell<RunOpts> = RefCell::new(RunOpts::default());
    /// What was sent to the printer in a run that does not print (tests, `--keys`).
    pub static PRINTED: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

pub fn opts() -> RunOpts {
    LAST.with(|l| l.borrow().clone())
}

pub fn set_opts(f: impl FnOnce(&mut RunOpts)) {
    LAST.with(|l| f(&mut l.borrow_mut()));
}

const OUTPUTS: [&str; 4] = ["Current Document", "Unused Document", "Printer", "File"];
const ON_SCREEN: &str = "(Document on Screen)";
const NO_DATA: &str = "(None)";

/// The items of the Run Merge box.
fn run_items() -> Vec<Item> {
    fn item(key: char, label: &'static str, value: impl Fn(&RunOpts, &Wp) -> String + 'static, edit: Edit) -> Item {
        Item { key, labels: vec![label], value: Rc::new(move |wp: &Wp| vec![value(&opts(), wp)]), edit }
    }
    let name = |v: Vec<String>, none: &str| {
        // (6.2 shows the name in a field, `[ name   ↓]`: Enter keeps it)
        let s = v.into_iter().next().unwrap_or_default();
        let t = s.trim();
        let s = t.strip_prefix('[').and_then(|t| t.strip_suffix("↓]")).unwrap_or(t).trim().to_string();
        if s == none { String::new() } else { s }
    };
    vec![
        item('1', "~Form File", |o, _| if o.form.is_empty() { ON_SCREEN.into() } else { o.form.clone() }, Edit::Fields(Rc::new(move |_, v| set_opts(|o| o.form = name(v, ON_SCREEN))))),
        item(
            '2',
            "~Data File",
            |o, _| if o.data.is_empty() { NO_DATA.into() } else { o.data.clone() },
            Edit::Fields(Rc::new(move |_, v| {
                set_opts(|o| {
                    let n = name(v, NO_DATA);
                    if n != o.data {
                        // marks and conditions belong to the data file
                        o.select = Select::All;
                        o.conds = Conds::default();
                    }
                    o.data = n;
                })
            })),
        ),
        item(
            '3',
            "~Output",
            |o, _| if o.output == 3 && !o.file.is_empty() { format!("File: {}", o.file) } else { OUTPUTS[o.output.min(3) as usize].into() },
            Edit::Choice(
                OUTPUTS.to_vec(),
                Rc::new(|wp, k| {
                    set_opts(|o| o.output = k as u8);
                    if k == 3 {
                        wp.push(crate::fileprompt::FilePrompt::new(Prompt::new("Merge Output File:", &opts().file, |_, s| {
                            if let Some(s) = s {
                                set_opts(|o| o.file = s.trim().to_string());
                            }
                            None
                        }), "merge_out"));
                    }
                }),
            ),
        ),
        item('4', "~Repeat Merge for Each Data Record", |o, _| o.repeat.to_string(), Edit::Fields(Rc::new(|_, v| set_opts(|o| o.repeat = v[0].trim().parse().unwrap_or(1).clamp(1, 999))))),
        item(
            '5',
            "Display of Merge ~Codes",
            |_, wp| ["Show Merge Codes", "Show Merge Codes as Icons", "Hide Merge Codes"][wp.settings.merge_display.min(2) as usize].into(),
            Edit::Choice(vec!["Hide Merge Codes", "Show Merge Codes", "Show Merge Codes as Icons"], Rc::new(|wp, k| set_display_mode(wp, [2, 0, 1][k]))),
        ),
        item(
            '6',
            "~Blank Fields in Data File",
            |o, _| (if o.remove_blank { "Remove Resulting Blank Line" } else { "Leave Resulting Blank Line" }).into(),
            Edit::Choice(vec!["Leave Resulting Blank Line", "Remove Resulting Blank Line"], Rc::new(|_, k| set_opts(|o| o.remove_blank = k == 1))),
        ),
        item('7', "~Page Break Between Merged Records", |o, _| (if o.page_break { "Yes" } else { "No" }).into(), Edit::Choice(vec!["Yes", "No"], Rc::new(|_, k| set_opts(|o| o.page_break = k == 0)))),
        item(
            '8',
            "Data Record ~Selection",
            |o, _| {
                let mut s = match &o.select {
                    Select::All => "All Records".to_string(),
                    Select::Marked(m) => format!("Marked Records ({} of {})", m.iter().filter(|x| **x).count(), m.len()),
                    Select::Range(a, b) => format!("Records {} to {}", if *a == 0 { "the first".to_string() } else { a.to_string() }, if *b == 0 { "the last".to_string() } else { b.to_string() }),
                };
                if !o.conds.is_empty() {
                    s.push_str(" + Conditions");
                }
                s
            },
            Edit::Choice(
                vec!["All Records", "Mark Records to Include...", "Specify Record Number Range", "Define Conditions..."],
                Rc::new(|wp, k| match k {
                    0 => set_opts(|o| o.select = Select::All),
                    1 => {
                        if let Some(d) = data_for_box(wp) {
                            wp.push(MarkBox::new(d));
                        }
                    }
                    2 => wp.push(Prompt::new("From record (0 = the first):", "0", |_, s| {
                        let from: usize = s?.trim().parse().unwrap_or(0);
                        Some(Prompt::new("To record (0 = the last):", "0", move |_, s| {
                            let to: usize = s?.trim().parse().unwrap_or(0);
                            set_opts(|o| o.select = Select::Range(from, to));
                            None
                        }) as Box<dyn Screen>)
                    })),
                    _ => {
                        if let Some(d) = data_for_box(wp) {
                            wp.push(Box::new(CondBox { names: d.field_list(), c: opts().conds, row: 0, col: 0, edit: false, focus: dlg::Focus::new(0) }));
                        }
                    }
                }),
            ),
        ),
        item(
            'E',
            "~Envelopes...",
            |o, _| match &o.envelope {
                Some(e) => format!("One for each record: {}", crate::envelope::SIZES[e.size.min(4)].0),
                None => "None".into(),
            },
            Edit::Action(Rc::new(envelope_setup)),
        ),
        item(
            'A',
            "Def~ault Settings",
            |_, _| String::new(),
            Edit::Action(Rc::new(|wp| {
                set_opts(|o| *o = RunOpts { form: o.form.clone(), data: o.data.clone(), ..RunOpts::default() });
                let b = run_box(wp);
                wp.push(b);
            })),
        ),
        item(
            'M',
            "~Merge",
            |_, _| "(or Enter)".into(),
            Edit::Action(Rc::new(|wp| {
                if let Some(s) = start(wp) {
                    wp.push(s);
                }
            })),
        ),
    ]
}

/// The Run Merge box (6.x): Ctrl-F9, 1 in the 6.x interface; Ctrl-F9, R in the 5.1 one.
pub fn run_box(_wp: &mut Wp) -> Box<dyn Screen> {
    let items = run_items();
    let mut f = Form::new("Run Merge", items);
    f.footer = "Selection: 0   (Enter = Merge; Cancel leaves)".into();
    // (6.2: 1 to 5 in their places, the files in fields to the frame,
    // the options of the data file and the envelopes behind buttons; OK
    // and Cancel, which puts the choices back as they were)
    if crate::dlg::on() {
        let field = |s: String| {
            let n = s.chars().count();
            let s: String = if n > 40 { s.chars().skip(n - 40).collect() } else { s };
            format!("[ {s:<40}↓]")
        };
        for it in f.items.iter_mut() {
            match it.key {
                '1' => {
                    it.labels = vec!["~Form File:"];
                    it.value = Rc::new(move |_| vec![field(opts().form)]);
                }
                '2' => {
                    it.labels = vec!["~Data File:"];
                    it.value = Rc::new(move |_| vec![field(opts().data)]);
                }
                '3' => {
                    it.labels = vec!["~Output:"];
                    let v = it.value.clone();
                    it.value = Rc::new(move |wp| vec![crate::fmtbox62::dropdown(&v(wp).first().cloned().unwrap_or_default(), 17)]);
                }
                '4' => it.labels = vec!["~Repeat Merge for Each Data Record:"],
                '5' => {
                    let v = it.value.clone();
                    it.value = Rc::new(move |wp| vec![crate::fmtbox62::dropdown(&v(wp).first().cloned().unwrap_or_default(), 28)]);
                }
                _ => {}
            }
        }
        f.items.push(Item {
            key: 'O',
            labels: vec!["Data File ~Options..."],
            value: Rc::new(|_| vec![]),
            edit: Edit::Sub(Rc::new(|_| {
                let items: Vec<Item> = run_items().into_iter().filter(|it| matches!(it.key, '6' | '7' | '8')).collect();
                let items = crate::menus::rekey(items, &[('6', '1'), ('7', '2'), ('8', '3')]);
                Form::new("Data File Options", items) as Box<dyn Screen>
            })),
        });
        f.buttons = vec![('O', "Data File ~Options..."), ('E', "~Envelopes...")];
        let was = opts();
        f.cancel = Some(Rc::new(move |_| set_opts(|o| *o = was.clone())));
    }
    Box::new(RunBox(f))
}

/// The Run Merge box: Enter and F7 start the merge, as its Merge button does.
struct RunBox(Box<Form>);

impl Screen for RunBox {
    fn kind(&self) -> crate::ui::ScreenKind {
        self.0.kind()
    }
    fn full_screen(&self) -> bool {
        self.0.full_screen()
    }
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        // (6.2: Enter on an item or on Cancel is theirs)
        let on_item = crate::dlg::on() && matches!(i, Input::Func(Func::Enter)) && (self.0.focus < self.0.items.len() || self.0.focus == usize::MAX - 1);
        if !self.0.busy() && !on_item && matches!(i, Input::Func(Func::Enter | Func::Exit)) {
            wp.close_menus();
            if let Some(s) = start(wp) {
                wp.push(s);
            }
            return Outcome::Close;
        }
        if !self.0.busy() && matches!(i, Input::Func(Func::Esc)) && self.0.cancel.is_none() {
            return Outcome::Close;
        }
        self.0.input(wp, i)
    }
    /// (the buttons of the bottom row, the drop-downs)
    fn mouse_select(&mut self, wp: &mut Wp, n: usize, double: bool) -> Outcome {
        self.0.mouse_select(wp, n, double)
    }
    fn ok_parent(&self) -> bool {
        self.0.ok_parent()
    }
    fn draw(&self, wp: &Wp, g: &mut Grid) {
        self.0.draw(wp, g)
    }
}

/// The data file of the box, for the screens that list its records.
fn data_for_box(wp: &mut Wp) -> Option<Data> {
    let name = opts().data;
    if name.trim().is_empty() {
        wp.flash("Name the data file first (2)");
        return None;
    }
    match load_data(&wp.resolve_path(&name)) {
        Ok(d) => Some(d),
        Err(e) => {
            wp.flash(&format!("ERROR: File not found — {name} ({e})"));
            None
        }
    }
}

// -------------------------------------------------------- mark records

/// Mark Data Records: the records by one of their fields; `*` marks.
struct MarkBox {
    data: Data,
    names: Vec<String>,
    field: usize,
    marks: Vec<bool>,
    sel: usize,
    /// the focus of the 6.2 box: 0 the list, 1 to 5 the choices, 6 OK, 7 Cancel
    focus: dlg::Focus,
}

const MARK_CHOICES: [(char, &str); 5] = [('1', "Change ~Field"), ('2', "~Mark Record"), ('3', "~Unmark Record"), ('4', "Mark ~All Records"), ('5', "Unmark All ~Records")];

impl MarkBox {
    fn new(data: Data) -> Box<dyn Screen> {
        let n = data.records.len();
        let marks = match opts().select {
            Select::Marked(m) if m.len() == n => m,
            _ => vec![false; n],
        };
        Box::new(MarkBox { names: data.field_list(), data, field: 0, marks, sel: 0, focus: dlg::Focus::new(0) })
    }
}

impl Screen for MarkBox {
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        // the 6.2 box: Tab and the arrows move the focus (Up and Down are
        // the list's own while it has it), Enter or Space acts on it
        if dlg::on() {
            let list = self.focus.at == 0;
            if !(list && matches!(i, Input::Func(Func::Up | Func::Down))) && self.focus.key(i, MARK_CHOICES.len() + 3) {
                return Outcome::Keep;
            }
            if !list && matches!(i, Input::Func(Func::Enter) | Input::Char(' ')) {
                let k = match self.focus.at {
                    k if k <= MARK_CHOICES.len() => Input::Char(MARK_CHOICES[k - 1].0),
                    k if k == MARK_CHOICES.len() + 1 => Input::Func(Func::Exit),
                    _ => Input::Func(Func::Cancel),
                };
                return self.input(wp, &k);
            }
        }
        let n = self.marks.len();
        match i {
            Input::Func(Func::Up) => self.sel = self.sel.saturating_sub(1),
            Input::Func(Func::Down) => self.sel = (self.sel + 1).min(n.saturating_sub(1)),
            Input::Func(Func::PgUp | Func::ScreenUp) => self.sel = self.sel.saturating_sub(14),
            Input::Func(Func::PgDn | Func::ScreenDown) => self.sel = (self.sel + 14).min(n.saturating_sub(1)),
            Input::Func(Func::Home) => self.sel = 0,
            Input::Func(Func::End) => self.sel = n.saturating_sub(1),
            Input::Char(c) if n > 0 => match c.to_ascii_lowercase() {
                '1' | 'f' => self.field = (self.field + 1) % self.names.len().max(1),
                '*' | ' ' => {
                    self.marks[self.sel] = !self.marks[self.sel];
                    self.sel = (self.sel + 1).min(n - 1);
                }
                '2' | 'm' => {
                    self.marks[self.sel] = true;
                    self.sel = (self.sel + 1).min(n - 1);
                }
                '3' | 'u' => {
                    self.marks[self.sel] = false;
                    self.sel = (self.sel + 1).min(n - 1);
                }
                '4' | 'a' => self.marks.iter_mut().for_each(|m| *m = true),
                '5' | 'r' => self.marks.iter_mut().for_each(|m| *m = false),
                _ => {}
            },
            Input::Func(Func::Enter | Func::Exit) => {
                let marks = std::mem::take(&mut self.marks);
                set_opts(|o| o.select = if marks.iter().any(|m| *m) { Select::Marked(marks) } else { Select::All });
                return Outcome::Close;
            }
            Input::Func(Func::Cancel | Func::Esc) => return Outcome::Close,
            _ => {}
        }
        Outcome::Keep
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let (w, h) = (74, 21);
        let (x, y, st, hi) = panel(wp, g, w, h, "Mark Data Records");
        let field = self.names.get(self.field).cloned().unwrap_or_default();
        g.text(x + 3, y + 1, &format!("Field: {}", clip(&field, 36)), hi);
        let top = self.sel.saturating_sub(13);
        for k in top..(top + 15).min(self.marks.len()) {
            let line = self.data.text(k, &field).lines().next().unwrap_or("").to_string();
            let s = if k == self.sel { if dlg::on() { dlg::SEL } else { wp.theme.block } } else { st };
            g.text(x + 3, y + 3 + k - top, &format!("{}{:<40}", if self.marks[k] { '*' } else { ' ' }, clip(&line, 40)), s);
            wp.hit(y + 3 + k - top, x + 3, x + 44, HitAction::Select(k));
        }
        let at = self.focus.at;
        for (k, (key, label)) in MARK_CHOICES.into_iter().enumerate() {
            if dlg::on() {
                dlg::choice(wp, g, x + 48, y + 3 + k, key, label, k == 1);
                if at == k + 1 {
                    dlg::label(g, x + 51, y + 3 + k, label, true);
                }
            } else {
                g.text(x + 48, y + 3 + k, &format!("{key} "), hi);
                g.text_mn(x + 50, y + 3 + k, label, st, hi);
            }
        }
        g.text(x + 52, y + 9, "*  (Un)mark", st);
        g.text(x + 3, y + h - 2, &format!("{} of {} marked", self.marks.iter().filter(|m| **m).count(), self.marks.len()), st);
        let ok = MARK_CHOICES.len() + 1;
        let b = dlg::ok_cancel(wp, g, x, w, y + h - 2, at != ok + 1, at == ok + 1, Input::Func(Func::Exit)) + 8;
        g.cursor = Some(match at {
            k if k > 0 && k < ok => (x + 51, y + 2 + k),
            k if k == ok => (x + w - 19, y + h - 2),
            k if k > ok => (b + 3, y + h - 2),
            _ => (x + 3, y + 3 + self.sel - top),
        });
    }

    fn mouse_select(&mut self, _wp: &mut Wp, n: usize, double: bool) -> Outcome {
        self.sel = n.min(self.marks.len().saturating_sub(1));
        if double && self.sel < self.marks.len() {
            self.marks[self.sel] = !self.marks[self.sel];
        }
        Outcome::Keep
    }
}

// ---------------------------------------------------------- conditions

/// Define Conditions for Record Selection: three fields across (5, 6,
/// 7 name them), four conditions down (1 to 4 type into them).
struct CondBox {
    c: Conds,
    names: Vec<String>,
    row: usize,
    col: usize,
    edit: bool,
    /// the focus of the 6.2 box: 0 the conditions, 1 OK, 2 Cancel
    focus: dlg::Focus,
}

impl CondBox {
    /// The next field name for a column (after the last one: none).
    fn next_field(&mut self, col: usize) {
        let cur = self.names.iter().position(|n| n.eq_ignore_ascii_case(&self.c.fields[col]));
        self.c.fields[col] = match cur {
            None => self.names.first().cloned().unwrap_or_default(),
            Some(k) => self.names.get(k + 1).cloned().unwrap_or_default(),
        };
    }

    /// A column that is typed into has a field: the first one no other column has.
    fn need_field(&mut self) {
        if self.c.fields[self.col].is_empty() {
            let free = self.names.iter().find(|n| !self.c.fields.iter().any(|f| f.eq_ignore_ascii_case(n))).cloned();
            self.c.fields[self.col] = free.unwrap_or_default();
        }
    }
}

impl Screen for CondBox {
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let save = |c: &Conds| set_opts(|o| o.conds = c.clone());
        if self.edit {
            match i {
                Input::Char(c) => {
                    self.need_field();
                    self.c.rows[self.row][self.col].push(*c);
                }
                Input::Func(Func::Backspace) => {
                    self.c.rows[self.row][self.col].pop();
                }
                Input::Func(Func::Tab | Func::Right) => self.col = (self.col + 1) % 3,
                Input::Func(Func::MarRel | Func::Left) => self.col = (self.col + 2) % 3,
                Input::Func(Func::Up) => self.row = self.row.saturating_sub(1),
                Input::Func(Func::Down) => self.row = (self.row + 1).min(3),
                Input::Func(Func::Enter | Func::Cancel | Func::Esc) => self.edit = false,
                Input::Func(Func::Exit) => {
                    save(&self.c);
                    return Outcome::Close;
                }
                _ => {}
            }
            return Outcome::Keep;
        }
        // the 6.2 box: Tab goes through the three columns, then OK and
        // Cancel (Shift-Tab back); Enter or Space presses a button
        if dlg::on() {
            let fwd = dlg::focus_step(i).filter(|_| matches!(i, Input::Func(Func::Tab | Func::MarRel)));
            let leave = match (fwd, self.focus.at) {
                (Some(true), 0) => self.col == 2,
                (Some(false), 0) => self.col == 0,
                (Some(_), _) => true,
                _ => false,
            };
            if leave {
                self.focus.key(i, 3);
                if self.focus.at == 0 {
                    self.col = if fwd == Some(true) { 0 } else { 2 };
                }
                return Outcome::Keep;
            }
            match (i, self.focus.at) {
                (Input::Func(Func::Enter) | Input::Char(' '), 2) => return Outcome::Close,
                (Input::Char(' '), 1) => return self.input(wp, &Input::Func(Func::Exit)),
                _ => {}
            }
        }
        match i {
            Input::Char(c @ '1'..='4') => {
                self.row = *c as usize - '1' as usize;
                self.col = 0;
                self.edit = true;
                self.focus.at = 0;
            }
            Input::Char(c @ '5'..='7') => self.next_field(*c as usize - '5' as usize),
            Input::Char('c' | 'C') => self.c = Conds::default(),
            Input::Func(Func::Underline) => {
                // F8: the column of the cursor
                self.c.fields[self.col].clear();
                for r in self.c.rows.iter_mut() {
                    r[self.col].clear();
                }
            }
            Input::Func(Func::Tab | Func::Right) => self.col = (self.col + 1) % 3,
            Input::Func(Func::MarRel | Func::Left) => self.col = (self.col + 2) % 3,
            Input::Func(Func::Enter | Func::Exit) => {
                save(&self.c);
                return Outcome::Close;
            }
            Input::Func(Func::Cancel | Func::Esc) => return Outcome::Close,
            _ => {}
        }
        Outcome::Keep
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let (w, h) = (78, 20);
        let (x, y, st, hi) = panel(wp, g, w, h, "Define Conditions for Record Selection");
        let cx = |c: usize| x + 16 + 20 * c;
        for c in 0..3 {
            g.text(cx(c), y + 2, &format!("{}.", 5 + c), hi);
            g.text(cx(c) + 3, y + 2, &clip(&self.c.fields[c], 16), st);
        }
        let mut cursor = (x + w - 19, y + h - 2);
        for r in 0..4 {
            let ry = y + 4 + 2 * r;
            g.text(x + 2, ry, "Condition", st);
            g.text(x + 12, ry, &format!("{}.", r + 1), hi);
            for c in 0..3 {
                g.text(cx(c) - 2, ry, "│", st);
                let cell = &self.c.rows[r][c];
                let n = cell.chars().count();
                let shown: String = cell.chars().skip(n.saturating_sub(17)).collect();
                let e = g.text(cx(c), ry, &shown, st);
                if self.edit && r == self.row && c == self.col {
                    cursor = (e, ry);
                }
            }
        }
        for (k, l) in [
            "Single value: value         Wildcards: * any characters, ? one character",
            "List: value;value           Range: value-value    Not: !value",
            "1-4: type a condition (Tab: next field)    5-7: the field of a column",
            "C: clear all    F8: clear the column    Enter: done",
        ]
        .iter()
        .enumerate()
        {
            g.text(x + 2, y + 12 + k, l, st);
        }
        let at = self.focus.at;
        let b = dlg::ok_cancel(wp, g, x, w, y + h - 2, at != 2, at == 2, Input::Func(Func::Exit)) + 8;
        if at == 2 {
            cursor = (b + 3, y + h - 2);
        } else if at == 0 && !self.edit && dlg::on() {
            // (the column Tab is on)
            cursor = (cx(self.col), y + 4 + 2 * self.row);
        }
        g.cursor = Some(cursor);
    }
}

// ----------------------------------------------------------- envelopes

/// Envelopes: the size, the return address, the mailing address (with
/// FIELD codes: Shift-F9), then back to the Run Merge box.
fn envelope_setup(wp: &mut Wp) {
    let mut names: Vec<&str> = crate::envelope::SIZES.iter().map(|s| s.0).collect();
    names.push("~No Envelopes");
    let mut m = MenuLine::new(&names, move |wp, k| {
        if k >= crate::envelope::SIZES.len() {
            set_opts(|o| o.envelope = None);
            return Some(run_box(wp));
        }
        let ret = crate::settings::unpack_lines(&wp.settings.envelope_return);
        let mail = opts().envelope.map(|e| e.mail).unwrap_or_default();
        crate::subedit::open(wp, "Envelope: Return Address (may be empty)", crate::comments::text_to_els(&ret), false, move |wp, els| {
            let ret = crate::comments::els_to_text(&els).trim_end().to_string();
            let keep = crate::settings::pack_lines(&ret);
            crate::setup::change(wp, move |s| s.envelope_return = keep);
            crate::subedit::open(wp, "Envelope: Mailing Address (fields: Shift-F9)", mail, false, move |wp, els| {
                let empty = els.iter().all(|e| matches!(e, El::Ch(' ') | El::Code(Code::HRt)));
                set_opts(|o| o.envelope = (!empty).then_some(Envelope { size: k, ret, mail: els }));
                if empty {
                    wp.flash("No mailing address — no envelopes");
                }
                let b = run_box(wp);
                wp.push(b);
            });
        });
        None
    });
    m.prefix = "Envelope size: ".into();
    wp.push(m);
}

/// The envelope as a form: the page of `envelope::envelope_els` with the
/// mailing address (and its FIELD codes) in its place.
pub fn envelope_form(e: &Envelope) -> Vec<El> {
    let mut v = vec![];
    for el in crate::envelope::envelope_els(e.size, &e.ret, "\u{2}") {
        if el == El::Ch('\u{2}') {
            let mut mail = e.mail.clone();
            while matches!(mail.last(), Some(El::Code(Code::HRt))) {
                mail.pop();
            }
            v.extend(mail);
        } else {
            v.push(el);
        }
    }
    prep(&v)
}

// ------------------------------------------------------------- the run

/// A merge on its way: the engine, where the result goes, and the
/// envelopes that follow it.
struct Job {
    eng: Engine,
    out: u8,
    file: String,
    /// the form is the document on the screen
    on_screen: bool,
    /// the form's document without its text: the format of the result
    shell: Document,
    env: Option<(Vec<El>, Option<Data>)>,
    date: String,
    base: PathBuf,
    records: usize,
}

/// Merge of the Run Merge box (asks for the file name of Output: File first).
pub fn start(wp: &mut Wp) -> Next {
    let o = opts();
    if o.output == 3 && o.file.trim().is_empty() {
        return Some(crate::fileprompt::FilePrompt::new(Prompt::new("Merge Output File:", "", |wp, s| {
            let s = s?;
            if s.trim().is_empty() {
                return None;
            }
            set_opts(|o| o.file = s.trim().to_string());
            start(wp)
        }), "merge_out"));
    }
    run(wp, &o)
}

/// A merge with these choices.
pub fn run(wp: &mut Wp, o: &RunOpts) -> Next {
    // (into a new document: not while a footnote, header … is open)
    if o.output == 1 && wp.refuse_in_sub_editor() {
        return None;
    }
    let on_screen = o.form.trim().is_empty();
    let mut shell = if on_screen {
        let d = &wp.ed_ref().doc;
        let mut s = d.clone();
        s.els = vec![];
        (s, d.els.clone())
    } else {
        match crate::fileio::load(&wp.resolve_path(&o.form)) {
            Ok(mut d) => {
                let els = std::mem::take(&mut d.els);
                (d, els)
            }
            Err(e) => {
                wp.flash(&format!("ERROR: File not found — {} ({e})", o.form));
                return None;
            }
        }
    };
    shell.0.opts.merge_kind = 0;
    shell.0.password = None;
    let mut data = if o.data.trim().is_empty() {
        None
    } else {
        match load_data(&wp.resolve_path(&o.data)) {
            Ok(d) => Some(d),
            Err(e) => {
                wp.flash(&format!("ERROR: File not found — {} ({e})", o.data));
                return None;
            }
        }
    };
    let mut records = 0;
    if let Some(d) = &mut data {
        select_records(d, &o.select, &o.conds, o.repeat);
        records = d.records.len();
        if records == 0 {
            wp.flash("No record is selected — nothing merged");
            return None;
        }
    }
    let date = crate::menus::format_date(&wp.date_format(), wp.german_dates());
    let base = wp.cwd.clone();
    let mut eng = Engine::new(prep(&shell.1), data.clone(), &date, &base);
    eng.opts = Opts { page_break: o.page_break, remove_blank: o.remove_blank };
    let env = o.envelope.as_ref().map(|e| (envelope_form(e), data));
    wp.flash("* Merging *");
    step(wp, Job { eng, out: o.output, file: o.file.clone(), on_screen, shell: shell.0, env, date, base, records })
}

fn step(wp: &mut Wp, mut job: Job) -> Next {
    match job.eng.run() {
        Step::Done => {
            finish(wp, job);
            None
        }
        Step::Input { prompt, var } => Some(Box::new(Pause { job: Some(job), prompt, var, text: String::new() })),
    }
}

/// The stop at a KEYBOARD (or GETSTRING, CHAR) command: type, then Enter
/// or F9 to go on.  Shift-F9: Stop, Quit (the rest of the form is still
/// written), Next Record.  F1: stop.
struct Pause {
    job: Option<Job>,
    prompt: String,
    var: Option<String>,
    text: String,
}

impl Screen for Pause {
    fn input(&mut self, wp: &mut Wp, i: &Input) -> Outcome {
        let go = |wp: &mut Wp, job: Job| match step(wp, job) {
            Some(s) => Outcome::Replace(s),
            None => Outcome::Close,
        };
        match i {
            Input::Char(c) => self.text.push(*c),
            Input::Func(Func::Backspace) => {
                self.text.pop();
            }
            Input::Func(Func::Enter | Func::EndField | Func::Exit) => {
                let mut job = self.job.take().unwrap();
                job.eng.resume(self.var.as_deref(), &self.text);
                return go(wp, job);
            }
            Input::Func(Func::Cancel | Func::Esc) => {
                let mut job = self.job.take().unwrap();
                job.eng.stop();
                return go(wp, job);
            }
            Input::Func(Func::MergeCodes) => {
                // what is typed so far stays; then the choice
                let mut job = self.job.take().unwrap();
                job.eng.resume(self.var.as_deref(), &self.text);
                let job = Rc::new(RefCell::new(Some(job)));
                let j2 = job.clone();
                let mut m = MenuLine::new(&["~Stop", "~Quit", "~Next Record"], move |wp, k| {
                    let mut job = job.borrow_mut().take()?;
                    match k {
                        0 => job.eng.stop(),
                        1 => job.eng.quit_rest(),
                        _ => job.eng.next_record(),
                    }
                    step(wp, job)
                })
                .title62("Merge Running");
                m.on_cancel = Some(Box::new(move |wp| step(wp, j2.borrow_mut().take()?)));
                return Outcome::Replace(m);
            }
            _ => {}
        }
        Outcome::Keep
    }

    fn draw(&self, wp: &Wp, g: &mut Grid) {
        let row = g.rows - 1;
        let st = wp.theme.normal;
        g.fill_row(row, 0, g.cols, ' ', st);
        let label = if self.prompt.is_empty() { "Merge input (Enter to continue; Shift-F9 to stop):" } else { &self.prompt };
        let c = g.text(0, row, &clip(label, g.cols.saturating_sub(20)), st);
        let n = self.text.chars().count();
        let room = g.cols.saturating_sub(c + 2);
        let e = g.text(c + 1, row, &self.text.chars().skip(n.saturating_sub(room)).collect::<String>(), st);
        g.cursor = Some((e, row));
    }
}

/// The merge has ended: the envelopes, then the result to where it goes.
fn finish(wp: &mut Wp, mut job: Job) {
    let mut out = std::mem::take(&mut job.eng.out);
    if let Some((form, data)) = job.env.take().filter(|_| !job.eng.stopped) {
        // an envelope for each record, behind the merged text; each
        // starts with its own page break
        let mut e2 = Engine::new(form, data, &job.date, &job.base);
        e2.opts.page_break = false;
        while let Step::Input { var, .. } = e2.run() {
            e2.resume(var.as_deref(), "");
        }
        out.extend(e2.out);
    }
    let prints = std::mem::take(&mut job.eng.prints);
    let doc_of = |els: Vec<El>, shell: &Document| {
        let mut d = shell.clone();
        d.els = els;
        d.normalize_attrs();
        d
    };
    for p in prints {
        print_doc(wp, &doc_of(p, &job.shell));
    }
    let d = doc_of(out, &job.shell);
    let n = job.records;
    let said = |what: &str| if n > 0 { format!("{n} record(s) merged {what}") } else { format!("Merged {what}") };
    match job.out {
        0 => {
            // (the line and border styles of the form come with its codes)
            let mut els = d.els.clone();
            crate::carry::adopt_from(wp, &d, &mut els);
            if job.on_screen {
                let e = wp.ed();
                e.set_els(els);
                e.cursor = 0;
            } else {
                wp.ed().insert_els(&els);
            }
            wp.message = None;
        }
        1 => {
            let k = if !job.on_screen && !wp.doc_in_use(wp.cur) { Some(wp.cur) } else { (0..wp.docs.len()).find(|&k| k != wp.cur && !wp.doc_in_use(k)) };
            match k {
                // (the sub-editor's text is not the new document)
                Some(_) if wp.refuse_in_sub_editor() => {}
                Some(k) if !wp.switch_to(k) => {}
                Some(_) => {
                    let mut els = d.els.clone();
                    crate::carry::adopt_from(wp, &d, &mut els);
                    let e = wp.ed();
                    e.doc.init = d.init.clone();
                    e.set_els(els);
                    e.cursor = 0;
                    wp.message = None;
                }
                None => wp.flash("ERROR: No unused document — exit one of the documents first"),
            }
        }
        2 => {
            print_doc(wp, &d);
        }
        _ => {
            let p = wp.resolve_path(&job.file);
            match crate::fileio::save(&p, &d) {
                Ok(()) => wp.flash(&said(&format!("into {}", p.display()))),
                Err(e) => wp.flash(&format!("ERROR: {} — {e}", p.display())),
            }
        }
    }
    if let Some(m) = job.eng.messages.iter().rev().find(|m| m.starts_with("ERROR")).or(job.eng.messages.last()).filter(|_| job.out < 2 || job.eng.messages.iter().any(|m| m.starts_with("ERROR"))) {
        wp.message = Some(m.clone());
    }
    wp.after_edit();
}

/// A merged document to the printer.  Nothing is printed in a headless
/// run or a test: the status line says what would have been.
fn print_doc(wp: &mut Wp, d: &Document) {
    if crate::print::dry_run() {
        PRINTED.with(|p| p.borrow_mut().push(d.plain_text(0, d.len())));
        let pages = 1 + d.els.iter().filter(|e| matches!(e, El::Code(Code::HPg))).count();
        wp.flash(&format!("* Not printed (headless run): the merged document, {pages} page(s), for {} *", wp.printer_name()));
        return;
    }
    let tmp = std::env::temp_dir().join(format!("bsw51-merge-{}.bsw", std::process::id()));
    match crate::fileio::save(&tmp, d) {
        Ok(()) => {
            crate::print::print_file(wp, &tmp);
            let _ = std::fs::remove_file(&tmp);
        }
        Err(e) => wp.flash(&format!("ERROR: {e}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn typed(s: &str) -> Vec<El> {
        parse62(&Document::from_text(s).els, true)
    }

    fn text(v: &[El]) -> String {
        let mut d = Document::new();
        d.els = v.to_vec();
        d.plain_text(0, d.len())
    }

    fn merged(form: &str, data: Option<Data>) -> String {
        text(&merge_all(&typed(form), data))
    }

    fn people() -> Data {
        Data::from_rows(parse_csv("name;city;zip\nsmith;london;84601\nbrown;;84057\njones;paris;10001\n"))
    }

    fn screen(wp: &Wp) -> String {
        let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
    }

    fn keys(wp: &mut Wp, s: &str) {
        for c in s.chars() {
            match c {
                '\n' => wp.input(Input::Func(Func::Enter)),
                c => wp.input(Input::Char(c)),
            }
        }
    }

    fn f(wp: &mut Wp, k: Func) {
        wp.input(Input::Func(k));
    }

    /// A fresh program in the interface asked for; merge codes the 6.x way if `six`.
    fn new_wp(boxes: bool, six: bool) -> Wp {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        let mut wp = Wp::new(80, 25);
        crate::dlg::set(boxes);
        crate::dlg::set_extras(true);
        wp.settings.interface = if boxes { "62" } else { "51" }.into();
        crate::compat::set(&mut wp.settings, "merge", six);
        crate::compat::load(&wp.settings);
        set_display(0);
        wp.settings.merge_display = 0;
        set_opts(|o| *o = RunOpts::default());
        PRINTED.with(|p| p.borrow_mut().clear());
        wp
    }

    fn done() {
        crate::dlg::set(false);
        crate::compat::load(&crate::settings::Settings::default());
        set_display(0);
    }

    /// A scratch folder with these files (name, document).
    fn folder(name: &str, files: &[(&str, Vec<El>)]) -> PathBuf {
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("bsw51_mrg6_{name}_{}_{n}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        for (n, els) in files {
            let mut d = Document::new();
            d.els = els.clone();
            crate::fileio::save(&dir.join(n), &d).unwrap();
        }
        dir
    }

    const DATA: &str = "FIELDNAMES(name;city)ENDRECORD\u{c}smithENDFIELD\nlondonENDFIELD\nENDRECORD\u{c}brownENDFIELD\nENDFIELD\nENDRECORD\u{c}jonesENDFIELD\nparisENDFIELD\nENDRECORD\u{c}";

    // ------------------------------------------------------------ syntax

    #[test]
    fn the_6x_way_of_writing_is_the_same_codes() {
        // FIELD(name) typed is {FIELD}name~ in the stream
        let v = typed("Dear FIELD(name) of FIELD(2)!");
        let five = super::super::tests_els(&["Dear ", "{FIELD}", "name~ of ", "{FIELD}", "2~!"]);
        assert_eq!(v, five);
        assert_eq!(text62(&v), "Dear FIELD(name) of FIELD(2)!");
        // several parameters, lists, nesting, commands without parameters
        for s in [
            "ASSIGN(n;5)VARIABLE(n)",
            "FIELDNAMES(name;city;zip)ENDRECORD",
            "IF(\"FIELD(city)\"=\"paris\")yesELSEnoENDIF",
            "FORNEXT(i;1;3;1)VARIABLE(i)ENDFOR",
            "FOREACH(x;a;b;c)VARIABLE(x)ENDFOR",
            "KEYBOARD(Type the name)PAGEOFF",
            "SWITCH(VARIABLE(n))CASEOF(1;2)lowDEFAULThighENDSWITCH",
            "CODES(IFBLANK(1)\n   NEXTRECORD\nENDIF)",
            "SUBSTR(abcdef;2;3)STRPOS(abc;c)",
        ] {
            assert_eq!(text62(&typed(s)), s, "{s}");
        }
        // a missing optional parameter is an empty one
        assert_eq!(typed("KEYBOARD()"), super::super::tests_els(&["{INPUT}", "~"]));
        assert_eq!(typed("FORNEXT(i;1;3)"), super::super::tests_els(&["{FOR}", "i~1~3~~"]));
        // plain words stay text unless the text is a merge file; a name needs its parentheses
        assert_eq!(text(&parse62(&Document::from_text("The DATE and the FIELD of IF").els, true)), "The DATE and the FIELD of IF");
        assert!(!parse62(&Document::from_text("PRINT the DATE").els, false).iter().any(|e| matches!(e, El::Code(_))));
        assert!(typed("FIELD(1) DATE").contains(&El::Code(Code::Merge("DATE".into()))));
        // a field that ends in a digit (a ZIP code): ENDFIELD right after it ends the field
        let d = typed("ProvoENDFIELD\n84601ENDFIELD\nENDRECORD\u{c}Rome 7ENDFIELD\n00100ENDFIELDENDRECORD\u{c}");
        assert_eq!(d.iter().filter(|e| **e == El::Code(Code::Merge("END FIELD".into()))).count(), 4, "{}", text62(&d));
        let data = super::super::parse_secondary(&d);
        assert_eq!(data.records.len(), 2);
        assert_eq!(text(&data.records[0][1]), "84601");
        assert_eq!(text(&data.records[1][1]), "00100");
        // capitals among digits that are no end of a field stay text
        for s in ["FIELD(1) A4STOP and 9QUIT", "FIELD(1) ISO9001DATE", "FIELD(1) 2NEXT1", "FIELD(1) ENDFIELD2"] {
            let n = typed(s).iter().filter(|e| matches!(e, El::Code(Code::Merge(_)))).count();
            assert_eq!(n, 1, "{s}: {}", text62(&typed(s)));
        }
    }

    #[test]
    fn every_command_of_the_6x_list_is_known() {
        for (t, what) in LIST62 {
            let n62 = t.split('(').next().unwrap();
            let c = from62(n62).unwrap_or_else(|| panic!("{n62}"));
            assert_eq!(name62(c), n62);
            assert_eq!(has_params(c), t.contains('('), "{t}");
            assert!(!what.is_empty());
            // and has its code in a 6.x file
            let (sub, pair) = wp6_sub(c).unwrap_or_else(|| panic!("{n62}"));
            assert_eq!(pair, t.contains('('), "{t}");
            assert_eq!(wp6_code(sub), Some((c, false)), "{t}");
        }
        assert_eq!(LIST62.len(), 81);
        // the 5.1 names that 6.x changed
        for (a, b) in [("CHAIN PRIMARY", "CHAINFORM"), ("NEST SECONDARY", "NESTDATA"), ("END FIELD", "ENDFIELD"), ("FOR", "FORNEXT"), ("TEXT", "GETSTRING"), ("INPUT", "KEYBOARD"), ("LOCAL", "ASSIGNLOCAL")] {
            assert_eq!(name62(a), b);
            assert_eq!(from62(b), Some(a));
        }
    }

    #[test]
    fn both_ways_of_writing_merge_alike() {
        let six = merged("Dear FIELD(name)IFNOTBLANK(city) of FIELD(city)ENDIF,\n", Some(people()));
        let five = text(&merge_all(&super::super::tests_els(&["Dear ", "{FIELD}", "name~", "{IF NOT BLANK}", "city~ of ", "{FIELD}", "city~", "{END IF}", ",\n"]), Some(people())));
        assert_eq!(six, five);
        assert_eq!(six, "Dear smith of london,\n\u{c}Dear brown,\n\u{c}Dear jones of paris,\n");
        // both in one form
        let mut mixed = super::super::tests_els(&["{FIELD}", "name~ / "]);
        mixed.extend(Document::from_text("FIELD(city)PAGEOFF\n").els);
        assert_eq!(text(&merge_all(&mixed, Some(people()))), "smith / london\nbrown / \njones / paris\n");
    }

    #[test]
    fn the_commands_6x_added() {
        let m = |s: &str| merged(s, None);
        assert_eq!(m("TOUPPER(abc) TOLOWER(ABC) CAPS(ada b. example) FIRSTCAP(ada b.)"), "ABC abc Ada B. Example Ada b.");
        assert_eq!(m("SUBSTR(abcdef;2;3) STRLEN(abc) STRPOS(abcdef;cd) STRPOS(abc;x)"), "bcd 3 3 0");
        assert_eq!(m("ASSIGN(n;2)SWITCH(VARIABLE(n))CASEOF(1)oneCASEOF(2;3)two or threeDEFAULTotherENDSWITCH."), "two or three.");
        assert_eq!(m("ASSIGN(n;9)SWITCH(VARIABLE(n))CASEOF(1)oneDEFAULTotherENDSWITCH."), "other.");
        assert_eq!(m("ASSIGN(n;1)SWITCH(VARIABLE(n))CASEOF(1)oneCONTINUECASEOF(2)twoCASEOF(3)threeENDSWITCH."), "onetwo.");
        assert_eq!(m("SWITCH(7)CASEOF(1)oneENDSWITCH."), ".");
        assert_eq!(m("IF(1=1 AND NOT 2=3)yesELSEnoENDIF IF(1=2 OR 2=2)yesENDIF IF(1=1 XOR 2=2)yesELSEnoENDIF"), "yes yes no");
        assert_eq!(m("aCOMMENT(the end)STOPb"), "a");
        assert_eq!(m("INSERT(put in)COMMENT(not this)"), "put in");
        // CODES: only the commands between the parentheses count
        assert_eq!(m("xCODES(ASSIGN(a;1)\n   IF(VARIABLE(a)=1)\n      INSERT(one)\n   ENDIF\n)y"), "xoney");
        // MRGCMND writes its codes unmerged
        let out = merge_all(&typed("MRGCMND(FIELD(1))"), None);
        assert_eq!(out, super::super::tests_els(&["{FIELD}", "1~"]));
        // POSTNET: frame bars, five bars a digit, the check digit
        assert_eq!(postnet("84601"), "||..|..|..|.||..||......||...|||");
        assert_eq!(postnet("12"), "");
        assert!(m("POSTNET(84601)").starts_with("||..|."));
        // a FORNEXT without its step counts by one
        assert_eq!(m("FORNEXT(i;1;3)VARIABLE(i)ENDFOR"), "123");
    }

    // ------------------------------------------------------------- data

    #[test]
    fn data_files_as_text_and_as_a_table() {
        let d = data_of(&Document::from_text(DATA).els);
        assert_eq!(d.names, ["name", "city"]);
        assert_eq!(d.records.len(), 3);
        assert_eq!((d.text(0, "city"), d.text(1, "city"), d.text(2, "2")), ("london".into(), String::new(), "paris".into()));
        // without names the fields have numbers
        let d = data_of(&Document::from_text("aENDFIELD\nbENDFIELD\nENDRECORD\u{c}").els);
        assert_eq!(d.field_list(), ["1", "2"]);
        // a table: the first row names the fields, each further row is a record
        let c = |s: &str| {
            let mut v = vec![El::Code(Code::Cell)];
            v.extend(s.chars().map(El::Ch));
            v
        };
        let mut t = vec![El::Code(Code::TblDef { cols: vec![3000, 3000] }), El::Code(Code::Row)];
        t.extend([c("Name"), c("City")].concat());
        for (a, b) in [("smith", "london"), ("brown", ""), ("", ""), ("jones", "paris")] {
            t.push(El::Code(Code::Row));
            t.extend([c(a), c(b)].concat());
        }
        t.push(El::Code(Code::TblOff));
        let d = data_of(&t);
        assert_eq!(d.names, ["Name", "City"]);
        assert_eq!(d.records.len(), 3, "an empty row is no record");
        assert_eq!(merged("FIELD(name) FIELD(City)PAGEOFF\n", Some(d)), "smith london\nbrown \njones paris\n");
    }

    #[test]
    fn conditions_as_the_box_explains_them() {
        for (cond, yes, no) in [
            ("Smith", vec!["smith", "SMITH"], vec!["smithe", ""]),
            ("A*-D*", vec!["adams", "Dunn", "cole"], vec!["evans", "zed"]),
            ("A*;B*", vec!["abel", "Bo"], vec!["cy"]),
            ("840?7", vec!["84007", "84017"], vec!["8407", "840007"]),
            ("84057-", vec!["84057", "90000"], vec!["84056"]),
            ("84057-*", vec!["84057", "99999"], vec!["100"]),
            (">=84057", vec!["84057", "84058"], vec!["84056"]),
            ("*-84057", vec!["84057", "5"], vec!["84058"]),
            ("<84057", vec!["84056"], vec!["84057"]),
            ("!Fred", vec!["julie"], vec!["fred", "FRED"]),
            ("!Julie;Fred", vec!["ann"], vec!["fred", "julie"]),
            ("84057-84068;84601", vec!["84060", "84601"], vec!["84600", "84069"]),
            ("\"224-5643\";\"TEST?\"", vec!["224-5643", "test?"], vec!["300", "tests"]),
            ("l*", vec!["london", "L"], vec!["paris"]),
        ] {
            for v in yes {
                assert!(cond_matches(cond, v), "{cond} should take {v}");
            }
            for v in no {
                assert!(!cond_matches(cond, v), "{cond} should not take {v}");
            }
        }
        // the cells of a row must all hold, one row is enough
        let d = people();
        let mut c = Conds::default();
        c.fields = ["name".into(), "city".into(), "zip".into()];
        c.rows[0][0] = "smith".into();
        c.rows[0][1] = "paris".into();
        assert!(!(0..3).any(|k| c.takes(&d, k)));
        c.rows[1][2] = "84000-84100".into();
        assert_eq!((0..3).filter(|k| c.takes(&d, *k)).collect::<Vec<_>>(), [1]);
        c.rows[0][1] = "l*".into();
        assert_eq!((0..3).filter(|k| c.takes(&d, *k)).collect::<Vec<_>>(), [0, 1]);
        assert!(Conds::default().is_empty() && Conds::default().takes(&d, 2));
    }

    // ------------------------------------------------- every option of the run

    /// A merge of `form` (typed the 6.x way) with the three people, with these choices.
    fn run_with(form: &str, change: impl FnOnce(&mut RunOpts)) -> (Wp, String) {
        let dir = folder("run", &[("form.bsw", typed(form)), ("data.bsw", typed(DATA))]);
        let mut wp = new_wp(false, false);
        wp.cwd = dir.clone();
        let mut o = RunOpts { form: "form.bsw".into(), data: "data.bsw".into(), output: 0, ..RunOpts::default() };
        change(&mut o);
        assert!(run(&mut wp, &o).is_none());
        let t = text(&wp.ed_ref().doc.els);
        (wp, t)
    }

    const LETTER: &str = "FIELD(name)\nFIELD(city)\nend";

    #[test]
    fn run_merge_options() {
        // as it comes: a page break between the records, the empty line stays
        assert_eq!(run_with(LETTER, |_| {}).1, "smith\nlondon\nend\u{c}brown\n\nend\u{c}jones\nparis\nend");
        // Blank Fields in Data File: remove the resulting blank line
        assert_eq!(run_with(LETTER, |o| o.remove_blank = true).1, "smith\nlondon\nend\u{c}brown\nend\u{c}jones\nparis\nend");
        // no page break between the merged records
        assert_eq!(run_with("FIELD(name).", |o| o.page_break = false).1, "smith.brown.jones.");
        // Repeat Merge for Each Data Record
        assert_eq!(run_with("FIELD(name).", |o| (o.page_break, o.repeat) = (false, 2)).1, "smith.smith.brown.brown.jones.jones.");
        // a range of record numbers; 0 = the start / the end
        assert_eq!(run_with("FIELD(name).", |o| (o.page_break, o.select) = (false, Select::Range(2, 3))).1, "brown.jones.");
        assert_eq!(run_with("FIELD(name).", |o| (o.page_break, o.select) = (false, Select::Range(0, 2))).1, "smith.brown.");
        assert_eq!(run_with("FIELD(name).", |o| (o.page_break, o.select) = (false, Select::Range(3, 0))).1, "jones.");
        // marked records
        assert_eq!(run_with("FIELD(name).", |o| (o.page_break, o.select) = (false, Select::Marked(vec![true, false, true]))).1, "smith.jones.");
        // conditions
        let (wp, t) = run_with("FIELD(name).", |o| {
            o.page_break = false;
            o.conds.fields[0] = "city".into();
            o.conds.rows[0][0] = "l*".into();
            o.conds.rows[1][0] = "p*".into();
        });
        assert_eq!(t, "smith.jones.");
        drop(wp);
        // nothing selected: nothing merged, and it says so
        let (wp, t) = run_with("FIELD(name).", |o| o.select = Select::Range(7, 9));
        assert_eq!(t, "");
        assert!(wp.message.as_deref().unwrap_or("").contains("No record"), "{:?}", wp.message);
        done();
    }

    #[test]
    fn output_targets() {
        // the current document: at the cursor
        let (mut wp, t) = run_with("FIELD(name).", |o| o.page_break = false);
        assert_eq!(t, "smith.brown.jones.");
        // an unused document: the document on the screen is one when it is empty
        let o = RunOpts { form: "form.bsw".into(), data: "data.bsw".into(), page_break: false, ..RunOpts::default() };
        assert_eq!(o.output, 1);
        let was = wp.cur;
        run(&mut wp, &o);
        assert_ne!(wp.cur, was, "the document in use is left alone");
        assert_eq!(text(&wp.ed_ref().doc.els), "smith.brown.jones.");
        assert_eq!(text(&wp.docs[was].doc.els), "smith.brown.jones.");
        // a file
        let out = wp.cwd.join("out.bsw");
        let o = RunOpts { output: 3, file: "out.bsw".into(), ..o };
        let before = text(&wp.ed_ref().doc.els);
        run(&mut wp, &o);
        assert_eq!(text(&crate::fileio::load(&out).unwrap().els), "smith.brown.jones.");
        assert_eq!(text(&wp.ed_ref().doc.els), before, "the screen is as it was");
        assert!(wp.message.as_deref().unwrap_or("").contains("3 record(s) merged into"), "{:?}", wp.message);
        // the printer: nothing real in a test, and the screen is as it was
        let o = RunOpts { output: 2, ..o };
        run(&mut wp, &o);
        assert_eq!(PRINTED.with(|p| p.borrow().clone()), ["smith.brown.jones."]);
        assert!(wp.message.as_deref().unwrap_or("").contains("Not printed"), "{:?}", wp.message);
        assert_eq!(crate::print::SPOOL_CALLS.load(std::sync::atomic::Ordering::Relaxed), 0);
        // the form on the screen and Current Document: the result takes its place (as in 5.1)
        let mut wp = new_wp(false, false);
        wp.cwd = out.parent().unwrap().to_path_buf();
        wp.ed().insert_els(&typed("FIELD(name)!PAGEOFF"));
        run(&mut wp, &RunOpts { data: "data.bsw".into(), output: 0, ..RunOpts::default() });
        assert_eq!(text(&wp.ed_ref().doc.els), "smith!brown!jones!");
        // … and Unused Document: the form stays, the result is in another document
        let mut wp = new_wp(false, false);
        wp.cwd = out.parent().unwrap().to_path_buf();
        wp.ed().insert_els(&typed("FIELD(name)!PAGEOFF"));
        run(&mut wp, &RunOpts { data: "data.bsw".into(), ..RunOpts::default() });
        assert_eq!(wp.cur, 1);
        assert_eq!(text(&wp.ed_ref().doc.els), "smith!brown!jones!");
        assert_eq!(text62(&wp.docs[0].doc.els), "FIELD(name)!PAGEOFF");
        done();
    }

    #[test]
    fn an_envelope_for_each_record() {
        let env = Envelope { size: 0, ret: "Sender\nStreet 1".into(), mail: typed("FIELD(name)\nFIELD(city)\n") };
        let (wp, t) = run_with("Dear FIELD(name),", |o| o.envelope = Some(env.clone()));
        // the letters first, then the envelopes, each on its own page with its paper
        let pages: Vec<&str> = t.split('\u{c}').collect();
        assert_eq!(pages.len(), 6, "{t:?}");
        assert_eq!(&pages[..3], ["Dear smith,", "Dear brown,", "Dear jones,"]);
        assert!(pages[3].starts_with("Sender\nStreet 1\n") && pages[3].trim_end().ends_with("smith\nlondon"), "{:?}", pages[3]);
        assert!(pages[5].trim_end().ends_with("jones\nparis"), "{:?}", pages[5]);
        let papers = wp.ed_ref().doc.els.iter().filter(|e| matches!(e, El::Code(Code::Fmt(crate::fmt::Fmt::Paper(p))) if p.ty == "Envelope")).count();
        assert_eq!(papers, 3);
        // with selected records: an envelope for each of those only
        let (_, t) = run_with("Dear FIELD(name),", |o| (o.envelope, o.select) = (Some(env), Select::Range(3, 3)));
        assert_eq!(t.split('\u{c}').count(), 2);
        done();
    }

    #[test]
    fn nested_and_chained_forms_and_data() {
        let dir = folder(
            "nest",
            &[
                ("main.bsw", typed("A NESTFORM(inner.bsw) Z\nPAGEOFF")),
                ("inner.bsw", typed("[FIELD(name)]")),
                ("chain.bsw", typed("first FIELD(name)\nPAGEOFFCHAINFORM(last.bsw)")),
                ("last.bsw", typed("last FIELD(name)\nPAGEOFF")),
                ("subst.bsw", typed("SUBSTFORM(inner.bsw)never")),
                ("data.bsw", typed(DATA)),
                ("more.bsw", typed("kingENDFIELD\nromeENDFIELD\nENDRECORD\u{c}")),
                ("cdata.bsw", typed("FIELD(1)PAGEOFF CHAINDATA(more.bsw)")),
                ("ndata.bsw", typed("FIELD(1)+NESTDATA(more.bsw)FIELD(1)")),
                ("doc.bsw", typed("<DOCUMENT(inner.bsw)>")),
            ],
        );
        let go = |form: &str| {
            let mut wp = new_wp(false, false);
            wp.cwd = dir.clone();
            run(&mut wp, &RunOpts { form: form.into(), data: "data.bsw".into(), output: 0, ..RunOpts::default() });
            text(&wp.ed_ref().doc.els)
        };
        assert_eq!(go("main.bsw"), "A [smith] Z\nA [brown] Z\nA [jones] Z\n");
        // the chained form takes over when the first one has ended
        assert_eq!(go("chain.bsw"), "first smith\nlast brown\nlast jones\n");
        assert_eq!(go("subst.bsw"), "[smith]\u{c}[brown]\u{c}[jones]");
        assert_eq!(go("ndata.bsw"), "smith+king");
        // DOCUMENT brings a file in as it is
        let t = go("doc.bsw");
        assert!(t.starts_with("<[") && t.contains("]>") && !t.contains("smith"), "{t:?}");
        done();
    }

    #[test]
    fn keyboard_merge_stops_for_typing() {
        // a form without a data file, filled from the keyboard
        let mut wp = new_wp(false, false);
        wp.ed().insert_els(&typed("To: KEYBOARD(Who is it for?)\nRe: KEYBOARD()\nend"));
        let s = run(&mut wp, &RunOpts { output: 0, ..RunOpts::default() }).expect("it stops");
        wp.push(s);
        assert!(screen(&wp).contains("Who is it for?"), "{}", screen(&wp));
        keys(&mut wp, "Ada\n");
        assert!(screen(&wp).contains("Merge input"), "{}", screen(&wp));
        keys(&mut wp, "the list");
        f(&mut wp, Func::EndField);
        assert_eq!(text(&wp.ed_ref().doc.els), "To: Ada\nRe: the list\nend");
        // Shift-F9 at the stop: 1 Stop, 2 Quit (the rest of the form is written), 3 Next Record
        for (key, want) in [('1', "To: Ada"), ('2', "To: Ada\nRe: KEYBOARD()\nend")] {
            let mut wp = new_wp(false, false);
            wp.ed().insert_els(&typed("To: KEYBOARD(Who?)\nRe: KEYBOARD()\nend"));
            let s = run(&mut wp, &RunOpts { output: 0, ..RunOpts::default() }).unwrap();
            wp.push(s);
            keys(&mut wp, "Ada");
            f(&mut wp, Func::MergeCodes);
            assert!(screen(&wp).contains("1 Stop; 2 Quit; 3 Next Record"), "{}", screen(&wp));
            keys(&mut wp, &key.to_string());
            assert_eq!(text62(&wp.ed_ref().doc.els), want, "{key}");
        }
        // with a data file: Next Record goes on with the next one
        let dir = folder("kb", &[("data.bsw", typed(DATA))]);
        let mut wp = new_wp(false, false);
        wp.cwd = dir;
        wp.ed().insert_els(&typed("PAGEOFFFIELD(name): KEYBOARD(Note)\n"));
        let s = run(&mut wp, &RunOpts { data: "data.bsw".into(), output: 0, ..RunOpts::default() }).unwrap();
        wp.push(s);
        keys(&mut wp, "one\n");
        f(&mut wp, Func::MergeCodes);
        keys(&mut wp, "3");
        keys(&mut wp, "three\n");
        assert_eq!(text(&wp.ed_ref().doc.els), "smith: one\nbrown: jones: three\n");
        // F1 stops the merge
        let mut wp = new_wp(false, false);
        wp.ed().insert_els(&typed("a KEYBOARD() b"));
        let s = run(&mut wp, &RunOpts { output: 0, ..RunOpts::default() }).unwrap();
        wp.push(s);
        f(&mut wp, Func::Cancel);
        assert_eq!(text(&wp.ed_ref().doc.els), "a ");
        done();
    }

    // ------------------------------------------------------ the boxes

    #[test]
    fn the_5_1_interface_keeps_its_lines_and_has_the_extras() {
        let mut wp = new_wp(false, false);
        f(&mut wp, Func::MergeSort);
        assert!(screen(&wp).contains("R Run Merge; 1 Merge; 2 Sort; 3 Convert Old Merge Codes: 0"), "{}", screen(&wp));
        keys(&mut wp, "1");
        assert!(screen(&wp).contains("Primary file:"));
        f(&mut wp, Func::Cancel);
        f(&mut wp, Func::MergeCodes);
        assert!(screen(&wp).contains("1 Field; 2 End Record; 3 Input; 4 Page Off; 5 Next Record; 6 More;"), "{}", screen(&wp));
        assert!(screen(&wp).contains("7 Field Names; 8 Data Table; 9 Display of Codes: 0"), "{}", screen(&wp));
        keys(&mut wp, "1name\n");
        assert_eq!(wp.ed_ref().doc.els, typed("FIELD(name)"));
        assert!(screen(&wp).contains("{FIELD}name~"));
        // R: the Run Merge screen, a 5.1 menu
        f(&mut wp, Func::MergeSort);
        keys(&mut wp, "r");
        let s = screen(&wp);
        for want in ["Run Merge", "1 - Form File", "(Document on Screen)", "2 - Data File", "3 - Output", "4 - Repeat Merge for Each Data Record", "5 - Display of Merge Codes", "6 - Blank Fields in Data File", "7 - Page Break Between Merged Records", "8 - Data Record Selection", "E - Envelopes", "M - Merge"] {
            assert!(s.contains(want), "no {want} in\n{s}");
        }
        f(&mut wp, Func::Cancel);
        // with the extras hidden the lines are those of 5.1
        crate::dlg::set_extras(false);
        f(&mut wp, Func::MergeSort);
        let s = screen(&wp);
        assert!(s.contains("1 Merge; 2 Sort: 0") || s.contains("1 Merge; 2 Sort; 3 Convert Old Merge Codes: 0"), "{s}");
        assert!(!s.contains("Run Merge"));
        f(&mut wp, Func::Cancel);
        f(&mut wp, Func::MergeCodes);
        assert!(screen(&wp).contains("5 Next Record; 6 More: 0"), "{}", screen(&wp));
        f(&mut wp, Func::Cancel);
        crate::dlg::set_extras(true);
        done();
    }

    #[test]
    fn the_5_1_extras_of_shift_f9() {
        // 7 Field Names: the record of names at the top of a data file
        let mut wp = new_wp(false, false);
        keys(&mut wp, "smith");
        f(&mut wp, Func::EndField);
        f(&mut wp, Func::MergeCodes);
        keys(&mut wp, "7");
        assert!(screen(&wp).contains("Field Names"), "{}", screen(&wp));
        keys(&mut wp, "name\ncity\n\n");
        assert_eq!(text62(&wp.ed_ref().doc.els), "FIELDNAMES(name;city)ENDRECORD\u{c}smithENDFIELD\n");
        assert_eq!(kind_of(&wp.ed_ref().doc), 2);
        // again: the names that are there can be changed
        f(&mut wp, Func::MergeCodes);
        keys(&mut wp, "7");
        f(&mut wp, Func::Up);
        f(&mut wp, Func::Del);
        keys(&mut wp, "town\n\n");
        assert!(text62(&wp.ed_ref().doc.els).starts_with("FIELDNAMES(name;town)ENDRECORD\u{c}smith"), "{}", text62(&wp.ed_ref().doc.els));
        // 8 Data Table: a table with the names in its first row
        let mut wp = new_wp(false, false);
        f(&mut wp, Func::MergeCodes);
        keys(&mut wp, "8name\ncity\n");
        f(&mut wp, Func::Exit);
        keys(&mut wp, "smith");
        let d = data_of(&wp.ed_ref().doc.els);
        assert_eq!((d.names.clone(), d.records.len(), d.text(0, "name")), (vec!["name".to_string(), "city".to_string()], 1, "smith".to_string()));
        assert_eq!(wp.ed_ref().doc.opts.merge_kind, 3);
        // 9 Display of Codes
        let mut wp = new_wp(false, false);
        keys(&mut wp, "Dear ");
        f(&mut wp, Func::MergeCodes);
        keys(&mut wp, "1name\n");
        keys(&mut wp, "!");
        assert!(screen(&wp).contains("Dear {FIELD}name~!"));
        f(&mut wp, Func::MergeCodes);
        keys(&mut wp, "92");
        assert!(screen(&wp).contains(&format!("Dear {ICON}!")), "{}", screen(&wp));
        f(&mut wp, Func::MergeCodes);
        keys(&mut wp, "93");
        assert!(screen(&wp).contains("Dear !"), "{}", screen(&wp));
        f(&mut wp, Func::MergeCodes);
        keys(&mut wp, "91");
        assert!(screen(&wp).contains("Dear {FIELD}name~!"));
        // written the 6.x way: the same codes, shown as FIELD(name)
        crate::compat::set(&mut wp.settings, "merge", true);
        crate::compat::load(&wp.settings);
        wp.ed().relayout();
        assert!(screen(&wp).contains("Dear FIELD(name)!"), "{}", screen(&wp));
        // 6 More is then the list of 6.x
        f(&mut wp, Func::MergeCodes);
        keys(&mut wp, "6");
        let s = screen(&wp);
        assert!(s.contains("ASSIGN(var;expr)") && s.contains("Gives a variable a value"), "{s}");
        keys(&mut wp, "substr\n");
        keys(&mut wp, "abc\n2\n1\n");
        assert!(screen(&wp).contains("Dear FIELD(name)!SUBSTR(abc;2;1)"), "{}", screen(&wp));
        done();
    }

    #[test]
    fn the_6_2_interface_merge_codes_boxes() {
        // a new document: what is it?
        let mut wp = new_wp(true, true);
        f(&mut wp, Func::MergeCodes);
        let s = screen(&wp);
        for want in ["Merge Codes", "1. Form", "2. Data [Text]", "3. Data [Table]"] {
            assert!(s.contains(want), "no {want} in\n{s}");
        }
        keys(&mut wp, "1");
        let s = screen(&wp);
        for want in ["Merge Codes (Form File)", "1. Field", "2. Keyboard", "3. Page Off", "4. Comment", "5. Variable", "6. Display of Merge Codes", "M. Merge Codes...", "T. Change File Type..."] {
            assert!(s.contains(want), "no {want} in\n{s}");
        }
        // each number does what it names
        keys(&mut wp, "1name\n");
        for (key, typed_in) in [("2", "Type it\n"), ("3", ""), ("4", "a note\n"), ("5", "v\n")] {
            f(&mut wp, Func::MergeCodes);
            keys(&mut wp, key);
            keys(&mut wp, typed_in);
        }
        assert_eq!(text62(&wp.ed_ref().doc.els), "FIELD(name)KEYBOARD(Type it)PAGEOFFCOMMENT(a note)VARIABLE(v)");
        assert!(screen(&wp).contains("FIELD(name)KEYBOARD(Type it)PAGEOFFCOMMENT(a note)VARIABLE(v)"), "{}", screen(&wp));
        assert_eq!(wp.ed_ref().doc.opts.merge_kind, 1);
        // Shift-F9 twice: all merge codes
        f(&mut wp, Func::MergeCodes);
        f(&mut wp, Func::MergeCodes);
        let s = screen(&wp);
        assert!(s.contains("All Merge Codes") && s.contains("ASSIGNLOCAL(var;expr)"), "{s}");
        keys(&mut wp, "nextr\n");
        assert!(text62(&wp.ed_ref().doc.els).ends_with("NEXTRECORD"));
        // 6: the display
        f(&mut wp, Func::MergeCodes);
        keys(&mut wp, "6");
        let s = screen(&wp);
        for want in ["Display of Merge Codes", "1. Show Full Codes", "2. Show Codes as Icons", "3. Hide Codes"] {
            assert!(s.contains(want), "no {want} in\n{s}");
        }
        keys(&mut wp, "3");
        assert!(!screen(&wp).contains("FIELD("), "{}", screen(&wp));
        assert_eq!(wp.settings.merge_display, 2);
        f(&mut wp, Func::MergeCodes);
        keys(&mut wp, "61");
        // T: another kind of file
        f(&mut wp, Func::MergeCodes);
        keys(&mut wp, "t2");
        let s = screen(&wp);
        for want in ["Merge Codes (Text Data File)", "1. End Field", "2. End Record", "3. Field Names...", "4. Display of Merge Codes"] {
            assert!(s.contains(want), "no {want} in\n{s}");
        }
        f(&mut wp, Func::Cancel);
        // a text data file
        let mut wp = new_wp(true, true);
        f(&mut wp, Func::MergeCodes);
        keys(&mut wp, "23");
        keys(&mut wp, "name\ncity\n\n");
        keys(&mut wp, "smith");
        f(&mut wp, Func::MergeCodes);
        keys(&mut wp, "1");
        keys(&mut wp, "london");
        f(&mut wp, Func::EndField);
        f(&mut wp, Func::MergeCodes);
        keys(&mut wp, "2");
        assert_eq!(text62(&wp.ed_ref().doc.els), "FIELDNAMES(name;city)ENDRECORD\u{c}smithENDFIELD\nlondonENDFIELD\nENDRECORD\u{c}");
        let s = screen(&wp);
        assert!(s.contains("FIELDNAMES(name;city)ENDRECORD") && s.contains("smithENDFIELD"), "{s}");
        // a table data file
        let mut wp = new_wp(true, true);
        f(&mut wp, Func::MergeCodes);
        keys(&mut wp, "3");
        let s = screen(&wp);
        for want in ["Merge Codes (Table Data File)", "1. Create a Table with Field Names...", "2. Add a Row (above)", "3. Add a Row (below)", "4. Delete a Row", "5. Add a Column (left)", "6. Add a Column (right)", "7. Delete a Column", "8. Display of Merge Codes"] {
            assert!(s.contains(want), "no {want} in\n{s}");
        }
        keys(&mut wp, "1name\ncity\n\n");
        keys(&mut wp, "smith");
        f(&mut wp, Func::MergeCodes);
        keys(&mut wp, "3");
        let d = data_of(&wp.ed_ref().doc.els);
        let t = crate::tables::parse(&wp.ed_ref().doc.els, 0).unwrap();
        assert_eq!((d.names.len(), t.rows.len()), (2, 3), "a row was added below");
        f(&mut wp, Func::MergeCodes);
        keys(&mut wp, "6");
        let t = crate::tables::parse(&wp.ed_ref().doc.els, 0).unwrap();
        assert_eq!(t.rows[0].len(), 3, "a column was added");
        done();
    }

    #[test]
    fn the_6_2_interface_run_merge_box() {
        let dir = folder("box", &[("form.bsw", typed("FIELD(name).")), ("data.bsw", typed(DATA))]);
        let mut wp = new_wp(true, true);
        wp.cwd = dir.clone();
        f(&mut wp, Func::MergeSort);
        assert!(screen(&wp).contains("1. Merge"), "{}", screen(&wp));
        keys(&mut wp, "1");
        let s = screen(&wp);
        // (as 6.2 has it: 1 to 5, the options of the data file behind a button)
        for want in ["Run Merge", "1. Form File:  [ ", "↓]", "2. Data File:  [ ", "3. Output:  [Unused Document  ↕]", "4. Repeat Merge for Each Data Record:  1", "5. Display of Merge Codes", " Data File Options... ", " Envelopes... "] {
            assert!(s.contains(want), "no {want} in\n{s}");
        }
        keys(&mut wp, "o");
        let s = screen(&wp);
        for want in ["Data File Options", "1. Blank Fields in Data File", "Leave Resulting Blank Line", "2. Page Break Between Merged Records", "3. Data Record Selection", "All Records"] {
            assert!(s.contains(want), "no {want} in\n{s}");
        }
        f(&mut wp, Func::Cancel);
        assert!(screen(&wp).contains("═ Run Merge ═") && !screen(&wp).contains("Data File Options ═"), "{}", screen(&wp));
        // 1 and 2: the files
        keys(&mut wp, "1form.bsw\n2data.bsw\n");
        assert_eq!((opts().form, opts().data), ("form.bsw".to_string(), "data.bsw".to_string()));
        // 3: the output, with its four choices
        keys(&mut wp, "3");
        let s = screen(&wp);
        for want in ["1. Current Document", "2. Unused Document", "3. Printer", "4. File"] {
            assert!(s.contains(want), "no {want} in\n{s}");
        }
        keys(&mut wp, "4");
        assert!(screen(&wp).contains("Merge Output File"), "{}", screen(&wp));
        keys(&mut wp, "out.bsw\n");
        assert_eq!((opts().output, opts().file), (3, "out.bsw".to_string()));
        // 4 to 7
        keys(&mut wp, "42\n");
        keys(&mut wp, "62");
        keys(&mut wp, "72");
        let o = opts();
        assert_eq!((o.repeat, o.remove_blank, o.page_break), (2, true, false));
        // 8: 1 all, 2 mark, 3 a range, 4 conditions
        keys(&mut wp, "8");
        let s = screen(&wp);
        for want in ["1. All Records", "2. Mark Records to Include...", "3. Specify Record Number Range", "4. Define Conditions..."] {
            assert!(s.contains(want), "no {want} in\n{s}");
        }
        keys(&mut wp, "3");
        keys(&mut wp, "2\n3\n");
        assert_eq!(opts().select, Select::Range(2, 3));
        keys(&mut wp, "82");
        let s = screen(&wp);
        for want in ["Mark Data Records", "Field: name", "smith", "brown", "jones", "1. Change Field", "2.→Mark Record", "3. Unmark Record", "4. Mark All Records", "5. Unmark All Records"] {
            assert!(s.contains(want), "no {want} in\n{s}");
        }
        keys(&mut wp, "1");
        assert!(screen(&wp).contains("Field: city") && screen(&wp).contains("london"), "{}", screen(&wp));
        keys(&mut wp, "4");
        f(&mut wp, Func::Home);
        keys(&mut wp, "3");
        f(&mut wp, Func::Down);
        keys(&mut wp, "*");
        f(&mut wp, Func::Enter);
        assert_eq!(opts().select, Select::Marked(vec![false, true, false]), "all marked, then the first and the third unmarked");
        keys(&mut wp, "82");
        keys(&mut wp, "5");
        f(&mut wp, Func::Home);
        keys(&mut wp, "2");
        f(&mut wp, Func::Down);
        keys(&mut wp, "2");
        f(&mut wp, Func::Exit);
        assert_eq!(opts().select, Select::Marked(vec![true, false, true]));
        // 4: conditions over fields
        keys(&mut wp, "84");
        let s = screen(&wp);
        for want in ["Define Conditions for Record Selection", "Condition 1.", "Condition 4.", "5.", "6.", "7."] {
            assert!(s.contains(want), "no {want} in\n{s}");
        }
        keys(&mut wp, "66");
        assert!(screen(&wp).contains("6. city"), "{}", screen(&wp));
        keys(&mut wp, "1j*");
        f(&mut wp, Func::Tab);
        keys(&mut wp, "p*\n");
        let s = screen(&wp);
        assert!(s.contains("5. name") && s.contains("j*") && s.contains("p*"), "{s}");
        f(&mut wp, Func::Enter);
        assert_eq!(opts().conds.rows[0][..2], ["j*".to_string(), "p*".to_string()]);
        // (6.2: the selection is shown in Data File Options)
        keys(&mut wp, "o");
        assert!(screen(&wp).contains("Marked Records (2 of 3) + Conditions"), "{}", screen(&wp));
        f(&mut wp, Func::Cancel);
        // M: merge — the marked records that meet the conditions, twice each, into the file
        keys(&mut wp, "m");
        assert_eq!(text(&crate::fileio::load(&dir.join("out.bsw")).unwrap().els), "jones.jones.");
        assert!(!wp.has_screens());
        // the box remembers; A: the settings as they come; Enter merges
        f(&mut wp, Func::MergeSort);
        keys(&mut wp, "1");
        assert!(screen(&wp).contains("form.bsw") && screen(&wp).contains("File: out.bsw"), "{}", screen(&wp));
        keys(&mut wp, "a");
        let o = opts();
        assert_eq!((o.form.as_str(), o.output, o.repeat, o.select.clone(), o.conds.is_empty()), ("form.bsw", 1, 1, Select::All, true));
        keys(&mut wp, "72");
        f(&mut wp, Func::Enter);
        assert_eq!(text(&wp.ed_ref().doc.els), "smith.brown.jones.");
        // 5: the display of merge codes
        f(&mut wp, Func::MergeSort);
        keys(&mut wp, "153");
        assert_eq!(wp.settings.merge_display, 1);
        keys(&mut wp, "52");
        assert_eq!(wp.settings.merge_display, 0);
        f(&mut wp, Func::Cancel);
        done();
    }

    /// The background colour of the cell where `s` begins on the screen.
    fn bg(wp: &Wp, s: &str) -> crate::grid::Rgb {
        let mut g = crate::grid::Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        let t = screen(wp);
        let (y, line) = t.lines().enumerate().find(|(_, l)| l.contains(s)).unwrap_or_else(|| panic!("no {s} in\n{t}"));
        g.cells[y * g.cols + line[..line.find(s).unwrap()].chars().count()].bg
    }

    /// The focus (forum): Field Names, Mark Data Records and Define
    /// Conditions: Tab reaches the choices and the buttons, Enter presses
    /// them; Up and Down stay the keys of the lists.
    #[test]
    fn tab_moves_the_focus_in_the_merge_boxes() {
        // Field Names: a name, Tab Tab is Cancel: nothing written
        let mut wp = new_wp(true, true);
        f(&mut wp, Func::MergeCodes);
        keys(&mut wp, "23");
        keys(&mut wp, "name\n");
        f(&mut wp, Func::Tab);
        f(&mut wp, Func::Tab);
        assert_eq!(bg(&wp, " Cancel "), dlg::SEL.bg, "{}", screen(&wp));
        f(&mut wp, Func::Enter);
        assert!(!wp.has_screens() && wp.ed_ref().doc.els.is_empty());
        // Shift-Tab back to the name, typing goes on; Tab: OK writes them
        // (the document is a text data file now: 3 Field Names)
        f(&mut wp, Func::MergeCodes);
        keys(&mut wp, "3");
        keys(&mut wp, "name\n");
        f(&mut wp, Func::Tab);
        f(&mut wp, Func::MarRel);
        keys(&mut wp, "city\n");
        f(&mut wp, Func::Tab);
        f(&mut wp, Func::Enter);
        assert_eq!(text62(&wp.ed_ref().doc.els), "FIELDNAMES(name;city)ENDRECORD\u{c}");
        // Mark Data Records
        let dir = folder("focus", &[("form.bsw", typed("FIELD(name).")), ("data.bsw", typed(DATA))]);
        let mut wp = new_wp(true, true);
        wp.cwd = dir;
        f(&mut wp, Func::MergeSort);
        keys(&mut wp, "1");
        keys(&mut wp, "1form.bsw\n2data.bsw\n");
        keys(&mut wp, "82");
        // Down moves in the list; Tab four times: 4 Mark All Records, Enter marks them
        f(&mut wp, Func::Down);
        for _ in 0..4 {
            f(&mut wp, Func::Tab);
        }
        assert_eq!(bg(&wp, "Mark All Records"), dlg::SEL.bg, "{}", screen(&wp));
        f(&mut wp, Func::Enter);
        assert!(screen(&wp).contains("3 of 3 marked"), "{}", screen(&wp));
        // Shift-Tab to the list: Space unmarks the second; Shift-Tab: Cancel... Tab Tab: OK
        for _ in 0..4 {
            f(&mut wp, Func::MarRel);
        }
        keys(&mut wp, " ");
        assert!(screen(&wp).contains("2 of 3 marked"), "{}", screen(&wp));
        for _ in 0..6 {
            f(&mut wp, Func::Tab);
        }
        assert_eq!(bg(&wp, " OK "), dlg::SEL.bg, "{}", screen(&wp));
        f(&mut wp, Func::Enter);
        assert_eq!(opts().select, Select::Marked(vec![true, false, true]));
        // Define Conditions: Tab goes through the columns, then to OK and Cancel
        keys(&mut wp, "84");
        keys(&mut wp, "1j*\n");
        for _ in 0..4 {
            f(&mut wp, Func::Tab);
        }
        assert_eq!(bg(&wp, " Cancel "), dlg::SEL.bg, "{}", screen(&wp));
        f(&mut wp, Func::Enter);
        assert!(opts().conds.is_empty(), "Cancel keeps no condition");
        keys(&mut wp, "84");
        keys(&mut wp, "1j*\n");
        for _ in 0..3 {
            f(&mut wp, Func::Tab);
        }
        f(&mut wp, Func::Enter);
        assert_eq!(opts().conds.rows[0][0], "j*");
        f(&mut wp, Func::Cancel);
        done();
    }

    #[test]
    fn envelopes_from_the_box() {
        let dir = folder("envbox", &[("form.bsw", typed("Dear FIELD(name),")), ("data.bsw", typed(DATA))]);
        let mut wp = new_wp(false, false);
        wp.cwd = dir;
        set_opts(|o| (o.form, o.data, o.output) = ("form.bsw".into(), "data.bsw".into(), 0));
        f(&mut wp, Func::MergeSort);
        keys(&mut wp, "re");
        assert!(screen(&wp).contains("Envelope size:"), "{}", screen(&wp));
        keys(&mut wp, "1");
        assert!(screen(&wp).contains("Return Address"), "{}", screen(&wp));
        f(&mut wp, Func::Exit);
        assert!(screen(&wp).contains("Mailing Address"), "{}", screen(&wp));
        // the address: fields with Shift-F9, as in a form
        f(&mut wp, Func::MergeCodes);
        keys(&mut wp, "1name\n\n");
        f(&mut wp, Func::MergeCodes);
        keys(&mut wp, "1city\n");
        f(&mut wp, Func::Exit);
        let s = screen(&wp);
        assert!(s.contains("Run Merge") && s.contains("One for each record"), "{s}");
        assert_eq!(opts().envelope.map(|e| e.mail), Some(typed("FIELD(name)\nFIELD(city)")));
        f(&mut wp, Func::Enter);
        let t = text(&wp.ed_ref().doc.els);
        assert_eq!(t.split('\u{c}').count(), 6, "{t:?}");
        assert!(t.trim_end().ends_with("jones\nparis"), "{t:?}");
        // No Envelopes takes them away
        f(&mut wp, Func::MergeSort);
        keys(&mut wp, "re6");
        assert_eq!(opts().envelope, None);
        f(&mut wp, Func::Cancel);
        done();
    }

    // ------------------------------------------- files of the real 6.2

    fn real(bytes: &[u8]) -> Vec<El> {
        crate::fmt_wp6::read(bytes).unwrap().els
    }

    const MFA: &[u8] = include_bytes!("../tests/fixtures/mrg6/mfa.wpd");
    const MFB: &[u8] = include_bytes!("../tests/fixtures/mrg6/mfb.wpd");
    const MFC: &[u8] = include_bytes!("../tests/fixtures/mrg6/mfc.wpd");
    const MFD: &[u8] = include_bytes!("../tests/fixtures/mrg6/mfd.wpd");
    const FORM1: &[u8] = include_bytes!("../tests/fixtures/mrg6/form1.wpd");
    const DATA1: &[u8] = include_bytes!("../tests/fixtures/mrg6/data1.wpd");
    const MDT: &[u8] = include_bytes!("../tests/fixtures/mrg6/mdt.wpd");

    /// The merge codes of the text, without format codes.
    fn shown(els: &[El]) -> String {
        let v: Vec<El> = els.iter().filter(|e| matches!(e, El::Ch(_) | El::Code(Code::Merge(_) | Code::HRt | Code::HPg))).cloned().collect();
        text62(&v)
    }

    #[test]
    fn form_and_data_files_of_the_real_6_2_are_read() {
        // as the real 6.2 shows them on its screen
        assert_eq!(shown(&real(MFA)), "dear FIELD(name) of FIELD(city).\nbye");
        assert_eq!(shown(&real(MFB)), "FIELD(name)\nFIELD(city)\nend");
        assert_eq!(shown(&real(MFC)), "FIELD(name)IFNOTBLANK(city) lives in FIELD(city)ENDIFPAGEOFF\n");
        assert_eq!(shown(&real(FORM1)), "xFIELD(name)\nKEYBOARD(type it)\nCOMMENT(note)PAGEOFF");
        // several parameters: `;` between them in the file
        let d = shown(&real(MFD));
        assert_eq!(d, "ASSIGN(n;)VARIABLE(n)FORNEXT(i;;;)ENDFORIFBLANK(1=1)yesELSEnoENDIF\nFIELD(name)NEXTRECORDFIELD(name)TOUPPER(abc)SUBSTR(abcdef;trlen;)");
        // in the stream they are the codes of 5.1
        assert_eq!(real(MFA).iter().filter(|e| matches!(e, El::Code(Code::Merge(n)) if n == "FIELD")).count(), 2);
        assert!(real(MFC).contains(&El::Code(Code::Merge("IF NOT BLANK".into()))) && real(MFC).contains(&El::Code(Code::Merge("PAGE OFF".into()))));
        // the data file: names and records
        assert_eq!(shown(&real(DATA1)), "FIELDNAMES(name;city)ENDRECORD\u{c}smithENDFIELD\nlondonENDFIELD\nENDRECORD\u{c}brownENDFIELD\nENDFIELD\nENDRECORD\u{c}jonesENDFIELD\nparisENDFIELD\nENDRECORD\u{c}");
        let d = data_of(&real(DATA1));
        assert_eq!((d.names.clone(), d.records.len(), d.text(2, "city")), (vec!["name".to_string(), "city".to_string()], 3, "paris".to_string()));
        // the data table
        let d = data_of(&real(MDT));
        assert_eq!((d.names.clone(), d.records.len(), d.text(0, "city"), d.text(1, "city")), (vec!["name".to_string(), "city".to_string()], 3, "london".to_string(), String::new()));
    }

    /// The merge of two real files with these choices, as plain text.
    fn real_merge(form: &[u8], data: &[u8], change: impl FnOnce(&mut RunOpts)) -> String {
        let dir = folder("real", &[]);
        std::fs::write(dir.join("form.wpd"), form).unwrap();
        std::fs::write(dir.join("data.wpd"), data).unwrap();
        let mut wp = new_wp(true, true);
        wp.cwd = dir;
        let mut o = RunOpts { form: "form.wpd".into(), data: "data.wpd".into(), ..RunOpts::default() };
        change(&mut o);
        assert!(run(&mut wp, &o).is_none());
        let t = text(&wp.ed_ref().doc.els);
        done();
        t
    }

    /// The same merges were run in the real 6.2 (test-out/mrg6, sessions
    /// j and k1 to k7); these are its results, read off its screen.
    #[test]
    fn merges_give_what_the_real_6_2_gives() {
        // a letter, all records, a page break between them
        assert_eq!(real_merge(MFA, DATA1, |_| {}), "dear smith of london.\nbye\u{c}dear brown of .\nbye\u{c}dear jones of paris.\nbye");
        // an empty field: its line stays …
        assert_eq!(real_merge(MFB, DATA1, |_| {}), "smith\nlondon\nend\u{c}brown\n\nend\u{c}jones\nparis\nend");
        // … or is removed
        assert_eq!(real_merge(MFB, DATA1, |o| o.remove_blank = true), "smith\nlondon\nend\u{c}brown\nend\u{c}jones\nparis\nend");
        // IFNOTBLANK … ENDIF and PAGEOFF
        assert_eq!(real_merge(MFC, DATA1, |_| {}), "smith lives in london\nbrown\njones lives in paris\n");
        // no page break, each record twice
        assert_eq!(real_merge(MFA, DATA1, |o| (o.page_break, o.repeat) = (false, 2)), "dear smith of london.\nbyedear smith of london.\nbyedear brown of .\nbyedear brown of .\nbyedear jones of paris.\nbyedear jones of paris.\nbye");
        // records 2 to 3
        assert_eq!(real_merge(MFA, DATA1, |o| o.select = Select::Range(2, 3)), "dear brown of .\nbye\u{c}dear jones of paris.\nbye");
        // the condition CITY = l*
        assert_eq!(
            real_merge(MFA, DATA1, |o| {
                o.conds.fields[0] = "CITY".into();
                o.conds.rows[0][0] = "l*".into();
            }),
            "dear smith of london.\nbye"
        );
        // the data table
        assert_eq!(real_merge(MFA, MDT, |_| {}), "dear smith of london.\nbye\u{c}dear brown of .\nbye\u{c}dear jones of paris.\nbye");
    }

    #[test]
    fn merge_codes_go_into_a_6x_file_and_come_back() {
        for s in [
            "Dear FIELD(name) of FIELD(2)!",
            "FIELDNAMES(name;city)ENDRECORD\u{c}smithENDFIELD\nlondonENDFIELD\nENDRECORD\u{c}",
            "ASSIGN(n;5)IF(\"FIELD(city)\"=\"paris\")yesELSEnoENDIF",
            "FORNEXT(i;1;3;1)VARIABLE(i)ENDFOR KEYBOARD(Who?)PAGEOFF",
            "SWITCH(VARIABLE(n))CASEOF(1;2)lowDEFAULThighENDSWITCH TOUPPER(abc)",
        ] {
            let mut d = Document::new();
            d.els = typed(s);
            // the pairs of a 6.x file and back
            assert_eq!(from_pairs(to_pairs(&d.els).unwrap()), d.els, "{s}");
            let (bytes, lost) = crate::fmt_wp6w::report(&d);
            assert!(lost.is_empty(), "{s}: {lost:?}");
            assert_eq!(shown(&real(&bytes)), text62(&d.els).trim_end_matches('\u{c}'), "{s}");
        }
        // what 6.x does not have is named as lost
        let mut d = Document::new();
        d.els = super::super::tests_els(&["{CASE}", "1~1~a~~", "{MID}", "abc~1~1~"]);
        let (_, lost) = crate::fmt_wp6w::report(&d);
        assert!(lost.iter().any(|l| l.contains("merge commands 6.x does not have")), "{lost:?}");
    }

    /// The forms that were also run in the real 6.2 (written with our
    /// writer, see `forms_for_the_real_6_2`): name, form.
    const OURS: [(&str, &str); 9] = [
        ("w9", "FIELD(name)IFNOTBLANK(city) lives in FIELD(city)ENDIFPAGEOFF\n"),
        ("w1", "Dear FIELD(name) of FIELD(city),\nIFNOTBLANK(city)You live in FIELD(city).ELSENo city.ENDIF\n"),
        ("w2", "ASSIGN(n;5)VARIABLE(n) SUBSTR(abcdef;2;3) STRLEN(abc) TOUPPER(abc) TOLOWER(ABC) CAPS(ada example) FIRSTCAP(ada example) STRPOS(abcdef;cd) IF(\"FIELD(name)\"=\"smith\")yesELSEnoENDIF FORNEXT(i;1;3;1)VARIABLE(i)ENDFOR SWITCH(VARIABLE(n))CASEOF(1)oneCASEOF(5;6)fiveDEFAULTotherENDSWITCH PAGEOFF\n"),
        ("w3", "FIELD(name)NEXTRECORD+FIELD(name)PAGEOFF\n"),
        ("w4", "FIELD(name) FOREACH(x;a;b;c)VARIABLE(x)ENDFOR ASSIGN(n;0)WHILE(VARIABLE(n)<3)ASSIGN(n;VARIABLE(n)+1)wENDWHILE CODES(IFBLANK(city)\n   INSERT(none)\nENDIF) COMMENT(hidden)INSERT(ins)PAGEOFF\n"),
        ("w5", "FIELD(name)IF(\"FIELD(name)\"=\"brown\")QUITENDIF.PAGEOFF\n"),
        ("w6", "FIELD(name)IF(\"FIELD(name)\"=\"brown\")STOPENDIF.PAGEOFF\n"),
        (
            "w8",
            "PAGEOFFa:SWITCH(5)CASEOF(1)oneCASEOF(5;6)fiveDEFAULTotherENDSWITCH[z]\nb:SWITCH(1)CASEOF(1)oneCASEOF(5;6)fiveDEFAULTotherENDSWITCH[z]\nc:SWITCH(9)CASEOF(1)oneCASEOF(5;6)fiveDEFAULTotherENDSWITCH[z]\nd:SWITCH(1)CASEOF(1)oneCONTINUECASEOF(5)fiveBREAKCASEOF(7)sevenENDSWITCH[z]\ne:SWITCH(1)CASEOF(1)oneBREAKCASEOF(5)fiveBREAKDEFAULTotherENDSWITCH[z]\nf:FORNEXT(i;1;3;1)VARIABLE(i)ENDFOR[z] IFBLANK(city)blankELSEfilledENDIF\n",
        ),
        ("w7", "LABEL(top)FIELD(name)IFBLANK(city) CALL(sub)ENDIF GO(end)LABEL(sub)no cityRETURNLABEL(end).PAGEOFF\n"),
    ];

    /// What the real 6.2 made of the forms `OURS` and its own data file
    /// (sessions l2 to l7).  Its page breaks are left out: they come from
    /// the paper size our writer puts at the top of a file.
    #[test]
    fn programmed_forms_give_what_the_real_6_2_gives() {
        let go = |name: &str| {
            let form = OURS.iter().find(|f| f.0 == name).unwrap().1;
            text62(&merge_all(&typed(form), Some(data_of(&real(DATA1)))))
        };
        let w2 = go("w2");
        let lines: Vec<&str> = w2.lines().collect();
        assert_eq!(lines.len(), 3, "{w2:?}");
        for (l, yn) in lines.iter().zip(["yes", "no", "no"]) {
            assert_eq!(l.trim_end(), format!("5 bcd 3 ABC abc Ada Example Ada example 3 {yn} 123 five"));
        }
        // NEXTRECORD behind the last record ends the merge there
        assert_eq!(go("w3"), "smith+brown\njones");
        assert_eq!(go("w4"), "smith abc www  ins\nbrown abc www none ins\njones abc www  ins\n");
        // QUIT: the rest of the form follows unmerged; STOP: nothing follows
        assert_eq!(go("w5"), "smith.\nbrownENDIF.PAGEOFF\n");
        assert_eq!(go("w6"), "smith.\nbrown");
        assert_eq!(go("w7"), "smith .\nbrown no city .\njones .\n");
        // SWITCH: the case, DEFAULT, CONTINUE into the next case; a BREAK
        // outside a loop leaves out the rest of the form for the record
        assert_eq!(go("w8"), "a:five[z]\nb:one[z]\nc:other[z]\nd:onefive".repeat(3));
    }

    /// Forms and a data file written with our 6.x writer, for the real
    /// 6.2 to open and merge (test-out/mrg6/ours, when that folder is there).
    #[test]
    fn forms_for_the_real_6_2() {
        let out = Path::new("test-out/mrg6/ours");
        if !out.is_dir() {
            return;
        }
        for (name, form) in OURS.iter().chain(&[("wd", DATA)]) {
            let mut d = Document::new();
            d.els = typed(form);
            let (bytes, lost) = crate::fmt_wp6w::report(&d);
            assert!(lost.is_empty(), "{name}: {lost:?}");
            std::fs::write(out.join(format!("{name}.wpd")), bytes).unwrap();
        }
    }

    #[test]
    fn sort_keeps_the_names_of_a_data_file_and_of_a_data_table() {
        // a text data file of 6.x: the record of names stays first
        let def = crate::sort::SortDef::new(crate::sort::RecType::Merge);
        let sorted = crate::sort::sort_els(&typed(DATA), &def).unwrap();
        assert_eq!(text62(&sorted), "FIELDNAMES(name;city)ENDRECORD\u{c}brownENDFIELD\nENDFIELD\nENDRECORD\u{c}jonesENDFIELD\nparisENDFIELD\nENDRECORD\u{c}smithENDFIELD\nlondonENDFIELD\nENDRECORD\u{c}");
        // a data table: Ctrl-F9, 2 sorts its records, wherever the cursor is
        let mut wp = new_wp(false, false);
        let mut t = vec![El::Code(Code::TblDef { cols: vec![3000, 3000] })];
        for (a, b) in [("name", "city"), ("smith", "london"), ("brown", "york"), ("jones", "paris")] {
            t.push(El::Code(Code::Row));
            for c in [a, b] {
                t.push(El::Code(Code::Cell));
                t.extend(c.chars().map(El::Ch));
            }
        }
        t.push(El::Code(Code::TblOff));
        wp.ed().insert_els(&t);
        wp.ed().doc.opts.merge_kind = 3;
        assert_eq!(data_of(&wp.ed_ref().doc.els).records.len(), 3);
        wp.ed().cursor = 0;
        f(&mut wp, Func::MergeSort);
        keys(&mut wp, "2\n\n");
        assert!(screen(&wp).contains("Sort Table"), "{}", screen(&wp));
        keys(&mut wp, "1");
        let d = data_of(&wp.ed_ref().doc.els);
        assert_eq!(d.names, ["name", "city"], "the names stay in the first row");
        assert_eq!((0..3).map(|k| d.text(k, "name")).collect::<Vec<_>>(), ["brown", "jones", "smith"]);
        done();
    }
}
