//! Shift-F1 Setup — WP 5.1's setup menus, saved to settings.txt.

use crate::menus::{Edit, Form, Item};
use crate::ui::{Screen, Wp};
use std::path::PathBuf;
use std::rc::Rc;

fn yn(b: bool) -> String {
    if b { "Yes".into() } else { "No".into() }
}

/// Change a setting, save and apply it.
fn set(wp: &mut Wp, f: impl FnOnce(&mut crate::settings::Settings)) {
    let mut s = wp.settings.clone();
    f(&mut s);
    if let Err(e) = s.save() {
        wp.flash(&format!("ERROR: cannot save settings — {e}"));
    }
    s.apply(wp);
}

fn item(key: char, label: &'static str, value: impl Fn(&Wp) -> Vec<String> + 'static, edit: Edit) -> Item {
    Item { key, labels: vec![label], value: Rc::new(value), edit }
}

fn with_label(mut it: Item, label: &'static str) -> Item {
    it.labels.push(label);
    it
}

/// The shared style library of 6.x has a row of its own in the 6.x
/// interface, and in the 5.1 interface when the extras are shown.
fn shared_library_row() -> bool {
    crate::dlg::on() || crate::dlg::extras()
}

fn style_files(it: Item) -> Item {
    let it = with_label(it, "    Library Filename");
    if shared_library_row() { with_label(it, "    Shared Library Filename") } else { it }
}

fn unit_name(c: char) -> String {
    match c {
        'c' => "c = centimeters".into(),
        'p' => "p = points".into(),
        'w' => "w = 1200ths of an inch".into(),
        'u' => "u = 4.2 Units (lines/columns)".into(),
        'i' => "i = inches".into(),
        _ => "\" = inches".into(),
    }
}

const UNITS: [&str; 5] = ["\" inches", "c centimeters", "p points", "w 1200ths", "u 4.2 Units"];
const UNIT_CH: [char; 5] = ['"', 'c', 'p', 'w', 'u'];

pub fn setup_menu(wp: &mut Wp) {
    let items = vec![
        item('1', "~Mouse", |_| vec![], Edit::Sub(Rc::new(|wp| if crate::dlg::on() { crate::setup62::mouse(wp) } else { crate::envx::mouse_box(wp) }))),
        item('2', "~Display", |_| vec![], Edit::Sub(Rc::new(|_| display()))),
        item('3', "~Environment", |_| vec![], Edit::Sub(Rc::new(|wp| if crate::dlg::on() { crate::setup62::environment(wp) } else { environment() }))),
        item('4', "~Initial Settings", |_| vec![], Edit::Sub(Rc::new(|_| initial_settings()))),
        item('5', "~Keyboard Layout", |wp| vec![keyboard_name(wp)], Edit::Sub(Rc::new(|wp| Box::new(crate::kbedit::KeyboardList::new(wp))))),
        item('6', "~Location of Files", |_| vec![], Edit::Sub(Rc::new(|_| locations()))),
        item(
            '7',
            "~Windows: open .docx/.wpd… files",
            |_| vec!["with Blue Screen Writer 51".into()],
            Edit::Choice(
                vec!["Register and choose as default", "Remove registration"],
                Rc::new(|wp, k| {
                    if k == 1 {
                        crate::register::unregister();
                        wp.flash("Registration removed.");
                        return;
                    }
                    let exe = std::env::current_exe().unwrap_or_default();
                    match crate::register::register(&exe) {
                        Ok(()) => {
                            wp.flash("Registered — pick Blue Screen Writer 51 in Windows' Default apps window.");
                            crate::register::open_default_apps();
                        }
                        Err(e) => wp.flash(&format!("ERROR: {e}")),
                    }
                }),
            ),
        ),
    ];
    // the Setup box of 6.x numbers them Mouse, Display, Environment,
    // Keyboard Layout, Location of Files; what 6.x has elsewhere keeps a letter
    let items = if crate::dlg::on() {
        let mut v: Vec<Item> = items.into_iter().collect();
        for (it, key) in v.iter_mut().zip(['1', '2', '3', 'I', '4', '5', 'W']) {
            it.key = key;
        }
        let initial = v.remove(3);
        v.insert(5, initial);
        crate::menus::relabel(
            v,
            &[
                ('1', "~Mouse..."),
                ('2', "~Display..."),
                ('3', "~Environment..."),
                ('4', "~Keyboard Layout..."),
                ('5', "~Location of Files..."),
                ('I', "~Initial Settings..."),
            ],
        )
    } else {
        items
    };
    // not in 5.1 or 6.2: every difference between the two in one place
    let mut items = items;
    if crate::dlg::on() {
        items.insert(5.min(items.len()), item('6', "~Color Printing Palette...", |wp| vec![crate::palette::name_shown(&wp.settings.font.palette)], Edit::Sub(Rc::new(|_| crate::palette::list()))));
    }
    // (L is Location of Files, as in 5.1 and 6.2, so Work Like has O)
    let (key, label) = ('O', "W~ork Like");
    items.push(item(key, label, |wp| vec![crate::compat::summary(&wp.settings).into()], Edit::Sub(Rc::new(|_| crate::compat::screen()))));
    wp.push(Form::new("Setup", items));
}

fn keyboard_name(wp: &Wp) -> String {
    match &wp.settings.keyboard {
        Some(p) => p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
        None if wp.settings.alternate_keys => "ALTRNAT (built in)".into(),
        None => "Original".into(),
    }
}

/// Of `items`, those named in `keys` (old key, new key, new label or ""),
/// in that order: a box of the 6.x interface made of 5.1's choices.
/// A 5.1 menu with choices of our own: the numbers in their order (they
/// are 5.1's, so some are left out), then the letters by the alphabet.
fn in_order(mut items: Vec<Item>) -> Vec<Item> {
    items.sort_by_key(|it| (!it.key.is_ascii_digit(), it.key));
    items
}

fn pick(items: Vec<Item>, keys: &[(char, char, &'static str)]) -> Vec<Item> {
    let mut items: Vec<Option<Item>> = items.into_iter().map(Some).collect();
    let mut out = Vec::new();
    for &(old, new, label) in keys {
        if let Some(mut it) = items.iter_mut().find(|it| it.as_ref().is_some_and(|it| it.key == old)).and_then(|it| it.take()) {
            it.key = new;
            if !label.is_empty() {
                it.labels[0] = label;
            }
            out.push(it);
        }
    }
    out
}

fn sub(key: char, label: &'static str, f: fn() -> Box<dyn Screen>) -> Item {
    item(key, label, |_| vec![], Edit::Sub(Rc::new(move |_| f())))
}

pub(crate) fn display() -> Box<dyn Screen> {
    // 6.x: Display holds 1 the Graphics Mode and 2 the Text Mode screen
    // type and colours; what else 5.1 has here is in its Screen Setup
    // (View menu; Ctrl-F3, Shift-F1).  Our own choices follow with numbers
    // of their own (issue 21): 3 Screen Setup, 4 Zoom, 5 Interface, 6
    // Window at Start.
    if crate::dlg::on() {
        // (the pages of Page and Graphics Mode have no colours to set: dim)
        let graphics = item('1', "~Graphics Mode Screen Type/Colors...", |_| vec![], Edit::None);
        let mut items = vec![graphics, sub('2', "~Text Mode Screen Type/Colors...", text_mode62), sub('3', "~Screen Setup...", screen_setup62)];
        items.extend(pick(display_items(), &[('5', '4', "~Zoom (Screen Size)"), ('I', '5', ""), ('A', '6', ""), ('G', '7', "Window ~Margin")]));
        return Form::new("Display", items);
    }
    Form::new("Setup: Display", in_order(display_items()))
}

pub(crate) fn text_mode62() -> Box<dyn Screen> {
    let mut items = pick(display_items(), &[('3', '1', "Screen ~Type"), ('2', 'F', "Screen ~Font Attributes"), ('D', 'B', "~Bold on Screen")]);
    items.insert(1, item('2', "~Color Schemes...", |wp| vec![crate::schemes::name_in_use(&wp.settings)], Edit::Sub(Rc::new(|_| crate::schemes::open_list()))));
    items.insert(2, item('3', "Scree~n Font...", |wp| vec![crate::screenfont::name_shown(&wp.settings.screen_font)], Edit::Sub(Rc::new(|wp| crate::screenfont::list(wp)))));
    Form::new("Text Mode Screen Type/Colors", items)
}

/// 6.x's Screen Setup as 6.2 has it: 1 Screen Options, 2 Display
/// Characters, 3 Display of Merge Codes, 4 Window Options, 5 Reveal Codes,
/// 6 Zoom.  Inside, the numbers 6.2 gives the entries of the group; what
/// 6.2 has and we do not is there, dim.  OK keeps the settings, Cancel
/// puts them back.
pub(crate) fn screen_setup62() -> Box<dyn Screen> {
    let mut items = vec![sub('1', "~Screen Options...", || -> Box<dyn Screen> { screen_options62() }), sub('4', "~Window Options...", || -> Box<dyn Screen> { window_options62() })];
    items.insert(1, sub('2', "~Display Characters...", crate::envx::display_characters));
    items.insert(
        2,
        item(
            '3',
            "Display of ~Merge Codes",
            |wp| vec![MERGE62[wp.settings.merge_display.min(2) as usize].replace('~', "")],
            Edit::Choice(MERGE62.to_vec(), Rc::new(|wp, k| set(wp, |s| s.merge_display = k as u8))),
        ),
    );
    items.push(sub('5', "~Reveal Codes...", || -> Box<dyn Screen> { reveal62() }));
    items.push(item(
        '6',
        "~Zoom",
        // (6.2: `( ) Percentage:    0    ▲▼`, the percentage after the choice)
        |wp| vec![(if wp.settings.page_zoom == 0 { "Page Width" } else { "Percentage:" }).into(), wp.settings.page_zoom.to_string()],
        Edit::Choice(
            vec!["~Percentage:", "~Margin Width", "Page ~Width", "~Full Page"],
            Rc::new(|wp, k| match k {
                0 => {
                    let cur = if wp.settings.page_zoom == 0 { 100 } else { wp.settings.page_zoom };
                    wp.push(crate::screens::Prompt::new("Zoom in percent:", &cur.to_string(), |wp, s| {
                        if let Some(n) = s.and_then(|s| s.trim().trim_end_matches('%').parse::<u32>().ok()).filter(|&n| n > 0) {
                            page_zoom(wp, n);
                        }
                        None
                    }));
                }
                2 => page_zoom(wp, 0),
                _ => wp.flash("Only Page Width or a percentage: Page Mode and Graphics Mode show the page that way"),
            }),
        ),
    ));
    let mut form = Form::new("Screen Setup", items);
    // (the groups' entries shown and chosen in place, as in 6.2)
    form.inline = vec![('1', screen_options62()), ('2', crate::envx::display_characters_form()), ('4', window_options62()), ('5', reveal62())];
    form.inline_typed = true;
    crate::fmtbox62::ok_cancel_settings(form)
}

/// Screen Setup, 3 Display of Merge Codes (the choices of 6.2).
const MERGE62: [&str; 3] = ["Show ~Full Codes", "Show Codes as ~Icons", "~Hide Codes"];

/// A check box of 6.2's Screen Setup this program does not have (a setting
/// of Graphics Mode alone): shown dim, `[ ]`, as 6.2 shows what is not
/// available.
fn not_here_box(key: char, label: &'static str) -> Item {
    item(key, label, |_| vec!["No".into()], Edit::None)
}

/// Screen Setup, 1: 1 and 2 as in 6.2; the bar off leaves Alt-= and the
/// right mouse button.  The Ribbon and the Button Bar of this program are
/// those of 6.2's Text Mode.
fn screen_options62() -> Box<Form> {
    let mut items = vec![
        item('1', "~Pull-Down Menus", |wp| vec![yn(wp.settings.pull_down62)], Edit::YesNo(Rc::new(|wp, y| set(wp, |s| s.pull_down62 = y)))),
        alt_menu_item('2', "~Alt Key Activates Menus"),
        not_here_box('3', "~Ribbon (Graphics)"),
    ];
    items.extend(pick(display_items(), &[('N', '4', "R~ibbon (Text)"), ('O', '5', "~Outline Bar")]));
    items.push(not_here_box('6', "~Button Bar (Graphics)"));
    items.extend(pick(display_items(), &[('B', '7', "B~utton Bar (Text)")]));
    items.push(item('8', "~Select Button Bar...", |wp| vec![crate::bbar::name_shown(wp)], Edit::Sub(Rc::new(|_| crate::bbar::select_screen()))));
    items.push(item('9', "Bu~tton Bar Options...", |_| vec![], Edit::Sub(Rc::new(|wp| crate::bbar::options_screen(wp)))));
    // (a drop-down of Graphics Mode alone: dim, with the choice 6.2 shows;
    // a column narrower than 6.2's, so that the box keeps its width)
    items.push(item('G', "Show ~Graphics", |_| vec![" [Always   ↕]".into()], Edit::None));
    Form::new("Screen Options", items)
}

/// Screen Setup, 4 (6.2: 2 and 4 are the scroll bars of Graphics Mode, 9
/// Quick Table Lines: dim).  The Status Line shows the file name or nothing.
fn window_options62() -> Box<Form> {
    let mut items = pick(display_items(), &[('W', '1', "~Framed Window")]);
    items.push(not_here_box('2', "~Hor. Scroll Bar (Graphics)"));
    items.extend(pick(display_items(), &[('H', '3', "H~or. Scroll Bar (Text)")]));
    items.push(not_here_box('4', "~Vert. Scroll Bar (Graphics)"));
    items.extend(pick(display_items(), &[('V', '5', "V~ert. Scroll Bar (Text)"), ('U', '6', "~Ruler (Graphics)"), ('8', '7', "~Display Comments")]));
    items.push(item(
        '8',
        "~Status Line",
        |wp| vec![format!(" [{:<9}↕]", STATUS62[status_line62(&wp.settings)].replace('~', ""))],
        Edit::Choice(
            STATUS62.to_vec(),
            Rc::new(|wp, k| {
                set(wp, |s| {
                    // (Font: the 5.1 interface keeps its own Filename Yes/No)
                    s.status_font = k == 1;
                    if k != 1 {
                        s.filename_on_status = k == 0;
                    }
                })
            }),
        ),
    ));
    items.push(not_here_box('9', "~Quick Table Lines (Graphics)"));
    Form::new("Window Options", items)
}

/// Screen Setup, Window Options, Status Line: the choices of 6.2.
const STATUS62: [&str; 3] = ["~Filename", "F~ont", "~Nothing"];

/// The choice of `STATUS62` the settings make.
fn status_line62(s: &crate::settings::Settings) -> usize {
    if s.status_font {
        1
    } else if s.filename_on_status {
        0
    } else {
        2
    }
}

/// The font in force at the cursor, as the status line of 6.2 shows it
/// (Screen Setup, Status Line: Font): the last font code before the
/// cursor, else of the Document Initial Codes, else the Initial Font.
pub(crate) fn status_font_name(e: &crate::editor::Editor) -> String {
    use crate::doc::{Code, El};
    fn font(x: &El) -> Option<&crate::doc::FontSpec> {
        match x {
            El::Code(Code::Font(f)) => Some(f),
            _ => None,
        }
    }
    let d = &e.doc;
    let f = d.els[..e.cursor.min(d.els.len())].iter().rev().find_map(font).or_else(|| d.initial_codes.iter().rev().find_map(font)).unwrap_or(&d.init.font);
    format!("{} {}pt", f.name, f.size_cpt as f64 / 100.0)
}

/// Reveal Codes, Window Percentage (6.2): the share of the screen the
/// window of Reveal Codes takes: as typed there, else from its size in
/// lines of a screen of 25 (5.1's setting).
pub(crate) fn reveal_pct(s: &crate::settings::Settings) -> usize {
    if s.reveal_pct > 0 {
        s.reveal_pct
    } else {
        s.reveal_rows * 4
    }
}

/// A Window Percentage typed or given by a macro: 5 to 95, as 6.2 takes
/// it (less is 5, more is 95, however many digits); kept as it is, and
/// in lines for 5.1's setting.  Not a number: nothing changes.
pub(crate) fn set_reveal_pct(wp: &mut Wp, t: &str) {
    let t = t.trim().trim_end_matches('%').trim();
    let digits = t.strip_prefix('-').unwrap_or(t);
    if digits.is_empty() || !digits.chars().all(|c| c.is_ascii_digit()) {
        return;
    }
    let p = if t.starts_with('-') { 5 } else { digits.parse::<u64>().map_or(95, |n| n.clamp(5, 95) as usize) };
    set(wp, |s| {
        s.reveal_pct = p;
        s.reveal_rows = ((p * 25 + 50) / 100).clamp(1, 20);
    });
}

/// Screen Setup, 5 Reveal Codes: Display Details (dim: Reveal Codes shows
/// the codes in full) and the size of its window as 6.2 gives it, in
/// percent of the screen (`reveal_pct`).
fn reveal62() -> Box<Form> {
    let items = vec![
        not_here_box('1', "~Display Details"),
        item(
            '2',
            "~Window Percentage:",
            |wp| vec![format!(" {:<3} ▲▼", reveal_pct(&wp.settings))],
            Edit::Fields(Rc::new(|wp, v| set_reveal_pct(wp, &v[0]))),
        ),
    ];
    Form::new("Reveal Codes", items)
}

fn display_items() -> Vec<Item> {
    vec![
        item(
            '1',
            "~Colors/Fonts/Attributes",
            |wp| {
                vec![match wp.settings.colors.as_str() {
                    "wp" => "Classic blue".into(),
                    "mono" => "Black & White".into(),
                    "custom" => "Custom".into(),
                    "her" => "Standard colours (default)".into(),
                    _ => crate::schemes::name_in_use(&wp.settings),
                }]
            },
            Edit::Choice(
                // (from 6.x: the list of colour schemes)
                if crate::dlg::extras() {
                    vec!["Standard colours (default)", "Classic blue", "Black & White", "Custom…", "Color Schemes…"]
                } else {
                    vec!["Standard colours (default)", "Classic blue", "Black & White", "Custom…"]
                },
                Rc::new(|wp, k| match k {
                    // the custom set is chosen and opens for editing
                    3 => crate::colors::open(wp),
                    4 => wp.push(crate::schemes::open_list()),
                    _ => set(wp, |s| s.colors = ["her", "wp", "mono"][k].into()),
                }),
            ),
        ),
        item(
            '2',
            "~Screen Font Attributes",
            |wp| vec![if wp.settings.typographic { "Real bold/italic/underline".into() } else { "Colours only (DOS)".into() }],
            Edit::Choice(
                // (not in 5.1 or 6.2: the font itself)
                if crate::dlg::extras() { vec!["Real bold/italic/underline", "Colours only", "Screen ~Font..."] } else { vec!["Real bold/italic/underline", "Colours only"] },
                Rc::new(|wp, k| match k {
                    2 => {
                        let s = crate::screenfont::list(wp);
                        wp.push(s);
                    }
                    _ => set(wp, |s| s.typographic = k == 0),
                }),
            ),
        ),
        // not in 5.1 or 6.2: bold by its colour (as on the DOS screen) or also in heavy letters
        item(
            'D',
            "Bol~d on Screen",
            |wp| vec![(if wp.settings.bold_heavy { "Colour and heavy letters" } else { "Colour only" }).into()],
            Edit::Choice(vec!["Colour only", "Colour and heavy letters"], Rc::new(|wp, k| set(wp, |s| s.bold_heavy = k == 1))),
        ),
        item(
            '3',
            "~Text Screen Type",
            |wp| vec![format!("80x{} 16 Color", wp.settings.rows)],
            Edit::Choice(vec!["80x25", "80x43", "80x50"], Rc::new(|wp, k| {
                set(wp, |s| {
                    s.rows = [25, 43, 50][k];
                    // the choice only shows on the fixed text screen
                    s.screen_mode = "classic".into();
                });
                crate::winsize::leave_ss(wp);
            })),
        ),
        item('4', "~Menu Options", |_| vec![], Edit::Sub(Rc::new(|_| menu_options()))),
        // 5.1 has the hard return character; 6.2 added the one for spaces
        item('R', "Hard ~Return and Space Display Characters", |wp| vec![format!("{} {}", wp.settings.env.hard_return_char, wp.settings.env.space_char).trim().to_string()], Edit::Sub(Rc::new(|_| crate::envx::display_characters()))),
        // from 6.x (View menu): a tab ruler on top, a scroll bar at the right
        item('U', "R~uler on Top", |wp| vec![(if wp.settings.ruler { "Yes" } else { "No" }).into()], Edit::YesNo(Rc::new(|wp, y| set(wp, |s| s.ruler = y)))),
        item('B', "~Button Bar", |wp| vec![(if wp.settings.button_bar { "Yes" } else { "No" }).into()], Edit::YesNo(Rc::new(|wp, y| set(wp, |s| s.button_bar = y)))),
        // (T is 3 Text Screen Type, as in 5.1)
        item('P', "Button Bar Setu~p", |wp| vec![crate::bbar::name_shown(wp)], Edit::Sub(Rc::new(|_| crate::bbar::setup_menu51()))),
        item('N', "Ribbo~n", |wp| vec![(if wp.settings.ribbon { "Yes" } else { "No" }).into()], Edit::YesNo(Rc::new(|wp, y| set(wp, |s| s.ribbon = y)))),
        item('V', "~Vertical Scroll Bar", |wp| vec![(if wp.settings.scroll_bar { "Yes" } else { "No" }).into()], Edit::YesNo(Rc::new(|wp, y| set(wp, |s| s.scroll_bar = y)))),
        item('H', "~Horizontal Scroll Bar", |wp| vec![yn(wp.settings.hscroll_bar)], Edit::YesNo(Rc::new(|wp, y| set(wp, |s| s.hscroll_bar = y)))),
        // (the current document in a frame, or maximized again)
        item(
            'W',
            "Framed ~Window",
            |wp| vec![yn(crate::frames::mode(wp, wp.cur) != crate::frames::Mode::Max)],
            Edit::YesNo(Rc::new(|wp, y| if y { crate::frames::frame(wp) } else { crate::frames::maximize(wp) })),
        ),
        item('O', "~Outline Bar", |wp| vec![(if wp.settings.outline_bar { "Yes" } else { "No" }).into()], Edit::YesNo(Rc::new(|wp, y| set(wp, |s| s.outline_bar = y)))),
        // the 5.1 menus with or without the choices that come from 6.x
        item(
            'X',
            "WordPerfect 6 E~xtras",
            |wp| vec![(if wp.settings.show_extras { "Shown" } else { "Hidden" }).into()],
            Edit::Choice(vec!["Shown", "Hidden"], Rc::new(|wp, k| set(wp, |s| s.show_extras = k == 0))),
        ),
        // not in 5.1: how the menus look
        item(
            'I',
            "~Interface",
            |wp| vec![(if wp.settings.interface == "62" { "6.2 dialog boxes" } else { "5.1 menus" }).into()],
            Edit::Choice(vec!["5.1 menus", "6.2 dialog boxes"], Rc::new(|wp, k| set(wp, |s| s.interface = ["51", "62"][k].into()))),
        ),
        item(
            '5',
            "Screen Si~ze",
            |wp| {
                vec![if let Some((rows, cols)) = wp.screen_size {
                    format!("{cols}x{rows} (/ss switch)")
                } else if wp.settings.screen_mode == "classic" {
                    "Classic 80 columns (magnified)".into()
                } else if wp.settings.screen_mode == "page" {
                    "Grow with window — whole page".into()
                } else if wp.settings.zoom_px == 0 {
                    "Automatic (large letters)".into()
                } else {
                    format!("Grow with window — zoom {}px", wp.settings.zoom_px)
                }]
            },
            Edit::Choice(
                vec!["~Automatic (large letters)", "~Whole page", "~Classic 80 columns", "~Larger text", "~Smaller text", "Smalles~t text", "~Keep proportions..."],
                Rc::new(|wp, k| {
                    use crate::winsize::{Step, step};
                    match k {
                        // (from the letters as they are now on the screen; the window
                        // grows when they have no room in it)
                        3 => return step(wp, Step::Larger, true),
                        4 => return step(wp, Step::Smaller, true),
                        // as small as the screen draws letters (and as a
                        // window made small with the mouse shows them)
                        5 => return step(wp, Step::Smallest, true),
                        6 => return keep_proportions(wp),
                        _ => {}
                    }
                    set(wp, |s| match k {
                        0 => {
                            s.screen_mode = "fit".into();
                            s.zoom_px = 0;
                            s.window_text = 0;
                        }
                        1 => {
                            s.screen_mode = "page".into();
                            s.zoom_px = 0;
                        }
                        _ => s.screen_mode = "classic".into(),
                    });
                    crate::winsize::leave_ss(wp);
                }),
            ),
        ),
        item(
            '6',
            "R~eveal Codes Window Size",
            |wp| vec![wp.settings.reveal_rows.to_string()],
            Edit::Fields(Rc::new(|wp, v| {
                if let Ok(n) = v[0].trim().parse::<usize>() {
                    // (in lines: the percentage typed in 6.2 no longer holds)
                    set(wp, |s| {
                        s.reveal_rows = n.clamp(1, 20);
                        s.reveal_pct = 0;
                    });
                    wp.reveal_lines = None;
                }
            })),
        ),
        item(
            '7',
            "~Filename on the Status Line",
            |wp| vec![yn(wp.settings.filename_on_status)],
            Edit::YesNo(Rc::new(|wp, y| set(wp, |s| s.filename_on_status = y))),
        ),
        item(
            '8',
            "Comments Displa~y",
            |wp| vec![yn(wp.settings.comments_display)],
            Edit::YesNo(Rc::new(|wp, y| set(wp, |s| s.comments_display = y))),
        ),
        // not in 5.1 or 6.2: room between the text and the window's edge
        // (M is 4 Menu Options, as in 5.1)
        item(
            'G',
            "Window Mar~gin",
            |wp| vec![margin_name(wp.settings.window_margin)],
            Edit::Choice(MARGINS.iter().map(|m| m.0).collect(), Rc::new(|wp, k| set(wp, |s| s.window_margin = MARGINS[k].1))),
        ),
        // not in 5.1 or 6.2: the window when the program starts
        item(
            'A',
            "Window ~at Start",
            |wp| vec![WINDOW_START.iter().find(|w| w.1 == wp.settings.window_start).map_or("Normal", |w| w.0).into()],
            Edit::Choice(WINDOW_START.iter().map(|w| w.0).collect(), Rc::new(|wp, k| set(wp, |s| s.window_start = WINDOW_START[k].1.into()))),
        ),
    ]
}

/// Screen Size: P took Keep proportions before 2.0.13 (now K); recorded
/// macros still find it, though it is not shown.
pub(crate) fn old_letter(opts: &[&str], c: char) -> Option<usize> {
    if !c.eq_ignore_ascii_case(&'p') { None } else { opts.iter().position(|o| *o == "~Keep proportions...") }
}

/// Screen Size, Keep proportions: not in 5.1 or 6.2.
fn keep_proportions(wp: &mut Wp) {
    let now = wp.settings.keep_proportions;
    wp.push(crate::screens::YesNo::new("Keep the proportions of the window when it is resized?", now, |wp, y| {
        set(wp, |s| s.keep_proportions = y);
        None
    }));
}

/// Screen Setup, Zoom: it counts for the pages of Page Mode and Graphics Mode.
fn page_zoom(wp: &mut Wp, percent: u32) {
    crate::pagemode::set_zoom(wp, percent);
    if !crate::pagemode::active(wp) {
        wp.flash("NOTE: This zoom shows in Page Mode and Graphics Mode (here: Display, Zoom)");
    }
}

/// The smallest and the largest letters of Zoom (cell height in pixels):
/// the smallest is the smallest the screen draws (`Renderer::fit`), the
/// size a window made small with the mouse comes down to.
pub const MIN_ZOOM_PX: u32 = 8;
pub const MAX_ZOOM_PX: u32 = 80;

/// Window at Start: the names and the values in the settings file.
const WINDOW_START: [(&str, &str); 3] = [("Normal", "normal"), ("Maximized", "maximized"), ("Full Screen", "full")];

/// Window Margin: the names and the pixels (for letters 18 pixels high).
const MARGINS: [(&str, u32); 4] = [("None", 0), ("Small", 4), ("Medium", 8), ("Large", 14)];

fn margin_name(px: u32) -> String {
    MARGINS.iter().find(|m| m.1 == px).map_or_else(|| format!("{px} pixels"), |m| m.0.to_string())
}

pub(crate) fn environment() -> Box<dyn Screen> {
    let items = environment_items();
    // 6.x: 1 Backup Options, 2 Beep Options, 3 Units of Measure, 7 Prompt
    // for Hyphenation, K the keyboard, V and Y the two Block options; its
    // T and F are other things, so Typing Aids and the save format move
    if crate::dlg::on() {
        let keys = [
            ('1', '1', "~Backup Options..."),
            ('2', '2', "B~eep Options..."),
            ('8', '3', "~Units of Measure..."),
            ('G', '4', "~Language..."),
            ('D', '5', "~Delimited Text Options..."),
            ('3', '6', "~Cursor Speed"),
            ('7', '7', ""),
            ('9', 'K', "Alternate ~Keyboard"),
            ('A', 'T', "Au~to Code Placement"),
            ('L', 'V', "Lea~ve Block On After Block Operation"),
            ('R', 'Y', "T~yping Replaces Blocked Text"),
            ('T', 'Q', "Typing Aids (~quotes, spelling, autocorrect)..."),
            ('F', 'S', "Default ~Save Format"),
            ('O', 'O', ""),
        ];
        return Form::new("Environment", pick(items, &keys));
    }
    let items = items.into_iter().filter(|it| it.key != 'A').collect();
    Form::new("Setup: Environment", in_order(items))
}

fn environment_items() -> Vec<Item> {
    vec![
        item('1', "~Backup Options", |_| vec![], Edit::Sub(Rc::new(|_| backup()))),
        item('2', "B~eep Options", |_| vec![], Edit::Sub(Rc::new(|_| beep_options()))),
        item('T', "~Typing Aids (quotes, spelling, autocorrect)", |_| vec![], Edit::Sub(Rc::new(|_| crate::aids::setup_screen()))),
        item(
            '7',
            "~Prompt for Hyphenation",
            |_| vec![crate::hyph::PROMPT_NAMES[crate::hyph::prompt_mode() as usize].into()],
            Edit::Choice(crate::hyph::PROMPT_NAMES.to_vec(), Rc::new(|_, k| crate::hyph::set_prompt_setting(k as u8))),
        ),
        item('8', "~Units of Measure", |wp| vec![unit_name(wp.settings.unit_entry)], Edit::Sub(Rc::new(|_| units()))),
        crate::envx::speed_item('3'),
        // from 6.2: the language of new documents, the delimiters of text data files
        crate::envx::language_item('G', "Lan~guage"),
        sub('D', "~Delimited Text Options", crate::envx::delimited),
        // 6.2's Environment box has it; in the 5.1 menus it is a row of Work Like only
        item('A', "~Auto Code Placement", |wp| vec![yn(crate::compat::get(&wp.settings, "codes"))], Edit::YesNo(Rc::new(|wp, y| set(wp, |s| crate::compat::set(s, "codes", y))))),
        // from 6.2: two Block options (both off = as in 5.1)
        item(
            'L',
            "~Leave Block On After Formatting",
            |wp| vec![(if wp.settings.block_stays { "Yes" } else { "No" }).into()],
            Edit::YesNo(Rc::new(|wp, y| set(wp, |s| s.block_stays = y))),
        ),
        item(
            'R',
            "Typing ~Replaces Blocked Text",
            |wp| vec![(if wp.settings.typing_replaces_block { "Yes" } else { "No" }).into()],
            Edit::YesNo(Rc::new(|wp, y| set(wp, |s| s.typing_replaces_block = y))),
        ),
        // a preference: 5.1 calculates a formula from left to right, 6.x as a spreadsheet does
        item(
            'O',
            "Formula ~Order in Tables",
            |wp| vec![(if wp.settings.formula_order == "62" { "Multiplication first (6.x)" } else { "Left to right (5.1)" }).into()],
            Edit::Choice(vec!["Left to right (5.1): 1+2*2 = 6", "Multiplication first (6.x): 1+2*2 = 5"], Rc::new(|wp, k| set(wp, |s| s.formula_order = ["51", "62"][k].into()))),
        ),
        // not in 5.1: the format of names typed without an extension
        item(
            'F',
            "Default Save ~Format",
            |wp| {
                let f = crate::fileio::SAVE_FORMATS.iter().find(|f| f.1 == wp.settings.default_format);
                vec![f.map_or(crate::fileio::SAVE_FORMATS[0].0, |f| f.0).into()]
            },
            Edit::Choice(crate::fileio::SAVE_FORMATS.iter().map(|f| f.0).collect(), Rc::new(|wp, k| set(wp, |s| s.default_format = crate::fileio::SAVE_FORMATS[k].1.into()))),
        ),
        // not in 5.1: the start screen, the question for a newer version
        item(
            'S',
            "~Start Screen (seconds; 0 = none)",
            |wp| vec![wp.settings.start_screen.to_string()],
            Edit::Fields(Rc::new(|wp, v| {
                if let Ok(n) = v[0].trim().parse::<u32>() {
                    set(wp, |s| s.start_screen = n.min(crate::startscreen::MAX_SECONDS));
                }
            })),
        ),
        item(
            'N',
            "Check for a ~New Version at Start",
            |wp| vec![yn(wp.settings.check_version == Some(true))],
            Edit::YesNo(Rc::new(|wp, y| set(wp, |s| s.check_version = Some(y)))),
        ),
        Item {
            key: '9',
            labels: vec!["~Alternate Keyboard", "  (F1 - Help, Esc - Cancel, F3 - Repeat)"],
            value: Rc::new(|wp| vec![yn(wp.settings.alternate_keys)]),
            edit: Edit::YesNo(Rc::new(|wp, y| set(wp, |s| s.alternate_keys = y))),
        },
    ]
}

/// Environment, X (the 6.2 interface): what this program adds to 6.2's
/// Environment box (Typing Aids, the format of names typed without an
/// extension, the order of a formula in a table, the start screen, the
/// question for a newer version).
pub(crate) fn environment_extras() -> Box<dyn Screen> {
    let items = pick(environment_items(), &[('T', '1', "~Typing Aids (quotes, spelling, autocorrect)..."), ('F', '2', "Default ~Save Format"), ('O', '3', "Formula ~Order in Tables"), ('S', '4', "Start S~creen (seconds; 0 = none)"), ('N', '5', "Check for a ~New Version at Start")]);
    Form::new("Environment Extras", items)
}

/// Beep Options: the system's sound on an error message, when the
/// hyphenation prompt comes up, when a search finds nothing.
pub(crate) fn beep_options() -> Box<dyn Screen> {
    let row = |key, label, k: usize| item(key, label, move |wp| vec![yn(wp.settings.beep[k])], Edit::YesNo(Rc::new(move |wp, y| set(wp, |s| s.beep[k] = y))));
    let items = vec![row('1', "Beep on ~Error", 0), row('2', crate::dlg::by_ui("Beep on H~yphenation", "Beep on ~Hyphenation"), 1), row('3', "Beep on ~Search Failure", 2)];
    Form::new(if crate::dlg::on() { "Beep Options" } else { "Setup: Beep Options" }, items)
}

pub(crate) fn backup() -> Box<dyn Screen> {
    // 6.x: 1 Timed Document Backup, 2 Minutes Between Backups, 3 Back Up
    // Original Document; the directory is in Location of Files there
    if crate::dlg::on() {
        return backup62();
    }
    let mut f = Form::new("Setup: Backup", backup_items());
    f.files = vec![('3', 0)];
    f.footer = "Timed backup files are kept in the Backup Directory. Selection: 0".into();
    f
}

fn backup62() -> Box<dyn Screen> {
    let mut items = vec![
        item(
            '1',
            "~Timed Document Backup",
            |wp| vec![yn(wp.settings.backup_minutes > 0)],
            Edit::YesNo(Rc::new(|wp, y| set(wp, |s| s.backup_minutes = if !y { 0 } else if s.backup_minutes > 0 { s.backup_minutes } else { 10 }))),
        ),
        item(
            '2',
            "~Minutes Between Backups",
            |wp| vec![wp.settings.backup_minutes.to_string()],
            Edit::Fields(Rc::new(|wp, v| {
                if let Ok(m) = v[0].trim().parse::<u32>() {
                    set(wp, |s| s.backup_minutes = m);
                }
            })),
        ),
    ];
    items.extend(pick(backup_items(), &[('2', '3', "Back Up ~Original Document (.BK!)"), ('4', 'A', ""), ('3', 'D', "")]));
    let mut f = Form::new("Backup", items);
    f.files = vec![('D', 0)];
    f
}

fn backup_items() -> Vec<Item> {
    vec![
        Item {
            key: '1',
            labels: vec!["~Timed Document Backup", "  Minutes Between Backups"],
            value: Rc::new(|wp| vec![yn(wp.settings.backup_minutes > 0), wp.settings.backup_minutes.to_string()]),
            edit: Edit::Fields(Rc::new(|wp, v| {
                let on = v[0].trim().to_lowercase().starts_with(['y', 'j']);
                let m: u32 = v[1].trim().parse().unwrap_or(10);
                set(wp, |s| s.backup_minutes = if on { m.max(1) } else { 0 });
            })),
        },
        item(
            '4',
            "~Autosave Word Documents (min.)",
            |wp| vec![if wp.settings.autosave_minutes == 0 { "0 (off)".into() } else { wp.settings.autosave_minutes.to_string() }],
            Edit::Fields(Rc::new(|wp, v| {
                if let Ok(n) = v[0].trim().parse::<u32>() {
                    set(wp, |s| s.autosave_minutes = n);
                }
            })),
        ),
        item(
            '2',
            "~Original Document Backup (.BK!)",
            |wp| vec![yn(wp.settings.original_backup)],
            Edit::YesNo(Rc::new(|wp, y| set(wp, |s| s.original_backup = y))),
        ),
        item(
            '3',
            "Backup ~Directory",
            |wp| vec![wp.settings.backup_dir().display().to_string()],
            Edit::Fields(Rc::new(|wp, v| set_dir(wp, &v[0], |wp, p| set(wp, |s| s.backup_dir = p)))),
        ),
    ]
}

pub(crate) fn units() -> Box<dyn Screen> {
    let items = vec![
        Item {
            key: '1',
            labels: vec!["~Display and Entry of Numbers", "  for Margins, Tabs, etc."],
            value: Rc::new(|wp| vec![unit_name(wp.settings.unit_entry)]),
            edit: Edit::Choice(UNITS.to_vec(), Rc::new(|wp, k| set(wp, |s| s.unit_entry = UNIT_CH[k]))),
        },
        item(
            '2',
            "~Status Line Display",
            |wp| vec![unit_name(wp.settings.unit_status)],
            Edit::Choice(UNITS.to_vec(), Rc::new(|wp, k| set(wp, |s| s.unit_status = UNIT_CH[k]))),
        ),
    ];
    let mut f = Form::new(if crate::dlg::on() { "Units of Measure" } else { "Setup: Units of Measure" }, items);
    f.footer = "Legend: \" i = inches  c = centimeters  p = points  w = 1200ths  u = 4.2 Units".into();
    f
}

fn initial_settings() -> Box<dyn Screen> {
    let items = vec![
        item(
            '2',
            "~Date Format",
            |wp| vec![wp.settings.date_format.clone()],
            Edit::Fields(Rc::new(|wp, v| {
                let f = v[0].clone();
                set(wp, |s| s.date_format = f);
            })),
        ),
        item(
            '3',
            "Date ~Language",
            |wp| vec![if wp.settings.german_dates { "Deutsch".into() } else { "English".into() }],
            Edit::Choice(vec!["English", "Deutsch"], Rc::new(|wp, k| set(wp, |s| s.german_dates = k == 1))),
        ),
        item(
            '5',
            crate::dlg::by_ui("Initial ~Codes", "~Initial Codes"),
            |wp| vec![format!("{} code(s)", wp.settings.initial_code_els().len())],
            Edit::Sub(Rc::new(|wp| crate::subedit::as_screen(wp, edit_initial_codes))),
        ),
        item(
            '6',
            "~Repeat Value",
            |wp| vec![wp.settings.repeat_value.to_string()],
            Edit::Fields(Rc::new(|wp, v| {
                if let Ok(n) = v[0].trim().parse::<u32>() {
                    set(wp, |s| s.repeat_value = n.max(1));
                }
            })),
        ),
        // from 6.x (Font Setup): the initial font of all new documents
        item(
            'F',
            "Initial ~Font (all new documents)",
            |wp| {
                let f = wp.settings.font.new_doc_font();
                vec![format!("{} {}pt", f.name, f.size_cpt as f64 / 100.0)]
            },
            Edit::Sub(Rc::new(|wp| crate::fontsetup::all_new_list(wp))),
        ),
    ];
    let mut f = Form::new(if crate::dlg::on() { "Initial Settings" } else { "Setup: Initial Settings" }, items);
    f.footer = "Date: 1 Day  2 Month  3 Month name  4 Year  5 Year (2 digits)  6 Weekday\n      7 Hour (24)  8 Hour (12)  9 Minute  0 am/pm".into();
    f
}

/// The Initial Codes of all new documents (Setup, Initial Settings, 5;
/// in 6.x: Format, Document, 2 Initial Codes Setup).
pub fn edit_initial_codes(wp: &mut Wp) {
    let els = wp.settings.initial_code_els();
    crate::subedit::open_initial(wp, "Initial Codes (all new documents)", els, |wp, els| {
        let codes: Vec<_> = els.into_iter().filter(|e| !e.is_char()).collect();
        set(wp, |s| s.set_initial_code_els(&codes));
    });
}

/// A folder as typed in Location of Files (None: nothing typed): the
/// quotes and spaces around it go, `~` at its start is the home folder,
/// a relative one is taken from the current directory, `..` is resolved
/// and a separator at its end goes.  The same on every system.
pub(crate) fn typed_dir(wp: &Wp, typed: &str) -> Option<PathBuf> {
    let t = typed.trim().trim_matches('"').trim();
    if t.is_empty() {
        return None;
    }
    let home = || {
        #[cfg(windows)]
        let h = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME"));
        #[cfg(not(windows))]
        let h = std::env::var_os("HOME");
        h.map(PathBuf::from)
    };
    let p = match (t.strip_prefix('~'), home()) {
        (Some(rest), Some(h)) if rest.is_empty() || rest.starts_with(['/', '\\']) => h.join(rest.trim_start_matches(['/', '\\'])),
        _ => wp.resolve_path(t),
    };
    Some(crate::filelist::normalize(&p))
}

/// A folder typed in Location of Files goes to `put` (None: the field
/// was emptied).  One that is not there: 6.2 asks "Create Directory …?"
/// and makes it; 5.1 says so and keeps what was set.
fn set_dir(wp: &mut Wp, typed: &str, put: impl FnOnce(&mut Wp, Option<PathBuf>) + 'static) {
    let Some(p) = typed_dir(wp, typed) else {
        put(wp, None);
        return;
    };
    if p.is_dir() {
        put(wp, Some(p));
        return;
    }
    if !crate::dlg::on() {
        wp.flash(&format!("ERROR: Directory not found — {}", p.display()));
        return;
    }
    wp.push(crate::screens::YesNo::new(&format!("Create Directory {}?", p.display()), false, move |wp, y| {
        if y {
            match std::fs::create_dir_all(&p) {
                Ok(()) => put(wp, Some(p)),
                Err(e) => wp.flash(&format!("ERROR: Directory already exists or access denied -- {e}")),
            }
        }
        None
    }));
}

pub(crate) fn locations() -> Box<dyn Screen> {
    let items = locations_items();
    // 6.x: the numbers and labels of 6.2's box; what opens a box there
    // opens one here (Macros, Writing Tools, Style Files), what 6.2 has and
    // this program not is dim; Cancel puts every path back
    if crate::dlg::on() {
        let mut items = pick(items, &[('1', '1', "~Backup Files:"), ('7', '7', "~Documents:"), ('T', 'T', "~Template Files..."), ('8', 'S', "~Settings Folder (open it)")]);
        let path_of = |p: Option<&PathBuf>| p.map(|p| p.display().to_string()).unwrap_or_default();
        let off = |key: char, label: &'static str| item(key, label, |_| vec![], Edit::None);
        let sub_at = |at: usize, it: Item, items: &mut Vec<Item>| items.insert(at.min(items.len()), it);
        sub_at(1, item('2', "~Macros/Keyboards/Button Bar...", move |wp| vec![path_of(wp.settings.macro_dirs.first())], Edit::Sub(Rc::new(|_| macro_paths()))), &mut items);
        sub_at(2, item('3', "~Writing Tools...", move |wp| vec![path_of(wp.settings.grammar.dir.as_ref())], Edit::Sub(Rc::new(|_| writing_tools_paths()))), &mut items);
        sub_at(3, off('4', "~Printer Files..."), &mut items);
        sub_at(4, item('5', "St~yle Files...", move |wp| vec![path_of(wp.settings.style_dir.as_ref())], Edit::Sub(Rc::new(|_| style_paths()))), &mut items);
        sub_at(5, off('6', "~Graphics Files..."), &mut items);
        sub_at(7, off('8', "Spr~eadsheet Files..."), &mut items);
        sub_at(8, sub('9', "~QuickFinder Files...", || crate::qfbox::locations_box("QuickFinder Files")), &mut items);
        sub_at(10, off('R', "WP.D~RS File and *.WFW Files:"), &mut items);
        sub_at(11, off('F', "Graphics ~Fonts Data Files..."), &mut items);
        return directories("Location of Files", items, &['1', '7', 'T'], None);
    }
    let mut f = Form::new("Setup: Location of Files", items);
    f.files = vec![('1', 0), ('2', 0), ('5', 0), ('5', 1), ('5', 2), ('7', 0), ('T', 0), ('G', 0)];
    f
}

/// A box of 6.2 where directories are typed (the first line of the items
/// `keys`): Directory Tree F8 and QuickList F6, OK and Cancel, the values
/// at column `col`.
fn directories(title: &str, items: Vec<Item>, keys: &[char], col: Option<usize>) -> Box<dyn Screen> {
    let mut f = Form::new(title, items);
    f.dirs = keys.iter().map(|&k| (k, 0)).collect();
    f.value_col62 = col;
    // (Style Files: the two libraries below the directory)
    if title == "Style Files" {
        f.files = vec![('1', 1), ('1', 2)];
    }
    crate::fmtbox62::ok_cancel_settings(f)
}

fn locations_items() -> Vec<Item> {
    let path_item = |key: char, label: &'static str, get: fn(&Wp) -> String, put: fn(&mut crate::settings::Settings, Option<PathBuf>)| {
        item(
            key,
            label,
            move |wp| vec![get(wp)],
            Edit::Fields(Rc::new(move |wp, v| set_dir(wp, &v[0], move |wp, p| set(wp, |s| put(s, p))))),
        )
    };
    vec![
        path_item(
            '1',
            "~Backup Files",
            |wp| wp.settings.backup_dir().display().to_string(),
            |s, p| s.backup_dir = p,
        ),
        path_item(
            '2',
            "~Keyboard/Macro Files",
            |wp| wp.settings.macro_dirs.first().map(|p| p.display().to_string()).unwrap_or_default(),
            |s, p| s.macro_dirs = p.into_iter().collect(),
        ),
        style_files(item(
            '5',
            "~Style Files",
            |wp| {
                vec![
                    wp.settings.style_dir.as_ref().map(|p| p.display().to_string()).unwrap_or_default(),
                    wp.settings.style_library.as_ref().map(|p| p.display().to_string()).unwrap_or_default(),
                    wp.settings.style_library_shared.as_ref().map(|p| p.display().to_string()).unwrap_or_default(),
                ]
                .into_iter()
                .take(if shared_library_row() { 3 } else { 2 })
                .collect()
            },
            Edit::Fields(Rc::new(|wp, v| {
                let lib = v.get(1).map(|s| s.trim().trim_matches('"').trim().to_string()).unwrap_or_default();
                let lib = if lib.is_empty() { None } else { Some(PathBuf::from(lib)) };
                let shared = v.get(2).map(|s| s.trim().trim_matches('"').trim().to_string());
                set_dir(wp, &v[0], move |wp, dir| {
                    set(wp, |s| {
                        s.style_dir = dir;
                        s.style_library = lib;
                        if let Some(sh) = shared {
                            s.style_library_shared = if sh.is_empty() { None } else { Some(PathBuf::from(sh)) };
                        }
                    })
                });
            })),
        )),
        path_item(
            '7',
            "~Documents (home directory)",
            |wp| wp.settings.default_dir.as_ref().map(|p| p.display().to_string()).unwrap_or_default(),
            |s, p| s.default_dir = p,
        ),
        path_item(
            'T',
            "~Template Files",
            |wp| crate::templates::dir(wp).display().to_string(),
            |s, p| s.template_dir = p,
        ),
        // not in 5.1: grammar checking uses a LanguageTool the user installed
        with_label(
            item(
                'G',
                "~Grammar Checker (LanguageTool)",
                |wp| {
                    let g = &wp.settings.grammar;
                    vec![g.dir.as_ref().map(|p| p.display().to_string()).unwrap_or_default(), g.port.to_string()]
                },
                Edit::Fields(Rc::new(|wp, v| {
                    let dir = typed_dir(wp, &v[0]);
                    if let Some(d) = &dir {
                        if crate::grammar::find_jar(d).is_none() {
                            wp.flash(&format!("ERROR: languagetool-server.jar not found in {}", d.display()));
                            return;
                        }
                    }
                    let port = v.get(1).map(|s| s.trim()).unwrap_or("");
                    let Some(port) = (if port.is_empty() { Some(8081) } else { port.parse::<u16>().ok().filter(|&p| p > 0) }) else {
                        wp.flash("ERROR: Port must be a number from 1 to 65535");
                        return;
                    };
                    set(wp, |s| {
                        s.grammar.dir = dir;
                        s.grammar.port = port;
                    });
                })),
            ),
            "    Port",
        ),
        // not in 5.1: the folder with settings.txt, startup.txt, the
        // macros (WPM), revisions and recovery copies, opened in the
        // system's file manager
        item(
            '8',
            "S~ettings Folder (open it)",
            |_| vec![crate::settings::config_dir().display().to_string()],
            Edit::Action(Rc::new(|wp| {
                let d = crate::settings::config_dir();
                let _ = std::fs::create_dir_all(&d);
                wp.flash(&format!("Opening {}", d.display()));
                if crate::links::HEADLESS.load(std::sync::atomic::Ordering::Relaxed) || cfg!(test) {
                    return;
                }
                if let Err(e) = crate::links::open_external(&d.display().to_string()) {
                    wp.flash(&format!("ERROR: Can't open {} — {e}", d.display()));
                }
            })),
        ),
    ]
}

/// Location of Files, 2 (6.2): where the macros, keyboards and Button
/// Bars are looked for: the personal folder, then a shared one.
fn macro_paths() -> Box<dyn Screen> {
    let at = |k: usize| move |wp: &Wp| vec![wp.settings.macro_dirs.get(k).map(|p| p.display().to_string()).unwrap_or_default()];
    let put = |k: usize| {
        Edit::Fields(Rc::new(move |wp: &mut Wp, v: Vec<String>| {
            set_dir(wp, &v[0], move |wp, p| {
                set(wp, |s| {
                    let mut d: Vec<Option<PathBuf>> = (0..2).map(|j| s.macro_dirs.get(j).cloned()).collect();
                    d[k] = p;
                    let rest: Vec<PathBuf> = s.macro_dirs.iter().skip(2).cloned().collect();
                    s.macro_dirs = d.into_iter().flatten().chain(rest).collect();
                })
            })
        }))
    };
    let items = vec![item('1', "~Personal Path:", at(0), put(0)), item('2', "~Shared Path:", at(1), put(1))];
    directories("Macros/Keyboards/Button Bar", items, &['1', '2'], Some(28))
}

/// Location of Files, 3 (6.2: the folders of the Speller and the
/// Thesaurus): here the LanguageTool the grammar checking uses, and its port.
fn writing_tools_paths() -> Box<dyn Screen> {
    let Some(it) = pick(locations_items(), &[('G', '1', "~Grammar Checker (LanguageTool):")]).pop() else { unreachable!() };
    directories("Writing Tools", vec![it], &['1'], Some(38))
}

/// Location of Files, 5 (6.2): the folder of the styles, the personal
/// and the shared library.
fn style_paths() -> Box<dyn Screen> {
    let mut items = pick(locations_items(), &[('5', '1', "~Directory:")]);
    if let Some(it) = items.first_mut() {
        it.labels = vec!["~Directory:", "Personal Library Filename:"];
        if shared_library_row() {
            it.labels.push("Shared Library Filename:");
        }
    }
    directories("Style Files", items, &['1'], Some(33))
}

// ------------------------------------------------------ keyboard layouts

/// Setup → 5 Keyboard Layout (also the {Keyboard} key).
pub fn keyboard_layout(wp: &mut Wp) {
    let l = crate::kbedit::KeyboardList::new(wp);
    wp.push(Box::new(l));
}

/// Change a setting from another module (saved and applied).
pub fn change(wp: &mut Wp, f: impl FnOnce(&mut crate::settings::Settings)) {
    set(wp, f);
}

// ---------------------------------------------------------- menu options

const LETTERS: [&str; 4] = ["bold", "underline", "reverse", "none"];

/// Alt pressed and let go alone opens the menu bar (5.1: Menu Options, 4; 6.2: Screen Options, 2).
fn alt_menu_item(key: char, label: &'static str) -> Item {
    item(key, label, |wp| vec![yn(wp.settings.alt_menu)], Edit::YesNo(Rc::new(|wp, y| set(wp, |s| s.alt_menu = y))))
}

fn menu_options() -> Box<dyn Screen> {
    let items = vec![
        item(
            '1',
            crate::dlg::by_ui("~Menu Letter Display", "Menu ~Letter Display"),
            |wp| {
                let k = LETTERS.iter().position(|l| *l == wp.settings.menu_letters).unwrap_or(0);
                vec![["Bold", "Underline", "Reverse", "Normal"][k].into()]
            },
            Edit::Choice(vec!["Bold", "Underline", "Reverse", "Normal"], Rc::new(|wp, k| set(wp, |s| s.menu_letters = LETTERS[k].into()))),
        ),
        item(
            '7',
            "Menu Bar ~Separator Line",
            |wp| vec![yn(wp.settings.menu_bar_separator)],
            Edit::YesNo(Rc::new(|wp, y| set(wp, |s| s.menu_bar_separator = y))),
        ),
        alt_menu_item('4', "~Alt Key Selects Pull-Down Menu"),
        item(
            '8',
            crate::dlg::by_ui("Menu Bar Remains ~Visible", "Menu ~Bar Remains Visible"),
            |wp| vec![yn(wp.settings.menu_bar_visible)],
            Edit::YesNo(Rc::new(|wp, y| set(wp, |s| s.menu_bar_visible = y))),
        ),
    ];
    let mut f = Form::new(if crate::dlg::on() { "5.1 Menu Options" } else { "Setup: Menu Options" }, items);
    f.footer = "Alt-= or the right mouse button shows the menu bar.   Selection: 0".into();
    f
}
