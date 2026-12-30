//! Tests of round 2.0.14, helper ST: the start screen (issue 71), the
//! notice of a newer version (issue 70), pasting where a file name is
//! typed (issue 72), the backslash of the screen font (forum 104).

use crate::grid::Grid;
use crate::keys::{Func as F, Input, K, KeyIn, Mods};
use crate::settings::Settings;
use crate::ui::{MouseKind, Wp};
use std::path::PathBuf;

/// A settings folder of the test's own; the 5.1 or 6.2 interface.
fn new_wp(tag: &str, six: bool) -> (Wp, PathBuf) {
    let d = std::env::temp_dir().join(format!("bsw51-r214st-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("cfg")).unwrap();
    std::fs::create_dir_all(d.join("docs")).unwrap();
    crate::settings::TEST_DIR.with(|t| *t.borrow_mut() = Some(d.join("cfg")));
    crate::newversion::reset();
    let mut wp = Wp::new(80, 25);
    let mut s = Settings::default();
    s.interface = if six { "62" } else { "51" }.into();
    s.apply(&mut wp);
    crate::dlg::set(six);
    wp.cwd = d.join("docs");
    (wp, d)
}

fn done(d: PathBuf) {
    crate::settings::TEST_DIR.with(|t| *t.borrow_mut() = None);
    crate::dlg::set(false);
    let _ = std::fs::remove_dir_all(d);
}

fn text(g: &Grid) -> String {
    g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
}

fn screen(wp: &Wp) -> String {
    let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    text(&g)
}

fn last(wp: &Wp) -> String {
    screen(wp).lines().last().unwrap_or("").to_string()
}

fn typed(wp: &mut Wp, s: &str) {
    for c in s.chars() {
        wp.input(Input::Char(c));
    }
}

fn f(wp: &mut Wp, k: F) {
    wp.input(Input::Func(k));
}

fn ctrl(wp: &mut Wp, c: char) {
    crate::dispatch_key(wp, KeyIn { k: K::Char(c), m: Mods { ctrl: true, ..Mods::default() } });
}

fn shift_ins(wp: &mut Wp) {
    crate::dispatch_key(wp, KeyIn { k: K::Ins, m: Mods { shift: true, ..Mods::default() } });
}

fn copied(s: &str) {
    crate::clipboard::set_text(s).unwrap();
}

// ------------------------------------------------------ the start screen

#[test]
fn the_start_screen_fits_every_size_in_both_interfaces_and_in_black_and_white() {
    use crate::startscreen::draw;
    for six in [false, true] {
        for colors in ["her", "mono"] {
            let (mut wp, d) = new_wp("splash", six);
            let mut s = wp.settings.clone();
            s.colors = colors.into();
            s.apply(&mut wp);
            for cols in [20, 40, 56, 57, 58, 80, 132, 200] {
                for rows in [1, 3, 6, 10, 14, 25, 60] {
                    let mut g = Grid::new(cols, rows, wp.theme.normal);
                    draw(&wp, &mut g);
                    let s = text(&g);
                    assert!(cols < 21 || s.contains("Blue Screen Writer 51"), "{cols}x{rows}\n{s}");
                    assert!(!s.to_lowercase().contains("wordperfect") && g.cursor.is_none());
                    if cols >= 40 && rows >= 14 {
                        assert!(s.contains(concat!("Version ", env!("CARGO_PKG_VERSION"))) && s.contains("public domain"), "{s}");
                        let one = s.contains("https://github.com/ScarylePoo/Blue-Screen-Writer-51");
                        assert!(one == (cols >= 57) && s.contains("https://github.com/ScarylePoo/") && s.contains("Blue-Screen-Writer-51"), "{cols}\n{s}");
                        // (the frame is whole)
                        for c in ['╔', '╗', '╚', '╝'] {
                            assert_eq!(s.matches(c).count(), 1, "{cols}x{rows}\n{s}");
                        }
                    }
                }
            }
            if crate::mono::on(&wp) {
                let mut g = Grid::new(80, 25, wp.theme.normal);
                draw(&wp, &mut g);
                let shown: Vec<_> = g.cells.iter().map(|c| (c.fg, c.bg)).collect();
                crate::mono::apply(&mut g);
                assert!(shown == g.cells.iter().map(|c| (c.fg, c.bg)).collect::<Vec<_>>(), "colours left on the black-and-white screen");
            }
            done(d);
        }
    }
}

#[test]
fn the_start_screen_goes_by_itself_and_at_a_key() {
    use crate::startscreen as st;
    use std::time::{Duration, Instant};
    let (mut wp, d) = new_wp("key", false);
    // a program made as the tests make it shows none
    let k = |k| KeyIn { k, m: Mods::default() };
    let a = k(K::Char('a'));
    assert!(!st::showing() && !st::key(&mut wp, k(K::Enter)));
    // never drawn (a window started minimised): it goes by its time all the same
    st::start(&wp);
    let up = st::due().unwrap();
    assert!(!st::tick(&mut wp, up - Duration::from_millis(500)) && st::showing());
    assert!(st::tick(&mut wp, up) && !st::showing());
    st::start(&wp);
    // no macro or other work behind it
    crate::queue_start_macro(&wp, Some("NOTHERE".into()));
    assert!(!crate::pump(&mut wp) && wp.message.is_none());
    crate::queue_start_macro(&wp, None);
    // its time starts when it is drawn
    let t = Instant::now() + Duration::from_secs(1);
    st::drawn(t);
    st::drawn(t + Duration::from_secs(9));
    assert_eq!(st::due(), Some(t + Duration::from_secs(st::DEFAULT_SECONDS as u64)));
    assert!(!st::tick(&mut wp, t + Duration::from_millis(500)) && st::showing());
    assert!(st::tick(&mut wp, t + Duration::from_secs(st::DEFAULT_SECONDS as u64)) && !st::showing());
    // a key: gone, and the key goes on to the text
    for on in [a, k(K::F(10)), k(K::Left), KeyIn { k: K::Enter, m: Mods { ctrl: true, ..Mods::default() } }] {
        st::start(&wp);
        assert!(!st::key(&mut wp, on) && !st::showing());
    }
    // Enter, Space and Esc only send it away; the next one is typed
    for off in [K::Enter, K::Char(' '), K::Esc] {
        st::start(&wp);
        assert!(st::key(&mut wp, k(off)) && !st::showing() && !st::key(&mut wp, k(off)));
    }
    // a question behind it: the key answers nothing unseen
    st::start(&wp);
    f(&mut wp, F::Save);
    assert!(st::key(&mut wp, a) && !st::showing() && !st::key(&mut wp, a));
    // a click is for the start screen, its release too
    st::start(&wp);
    assert!(st::click(&mut wp, true) && st::click(&mut wp, false) && !st::click(&mut wp, true) && !st::click(&mut wp, false));
    // 0 seconds: none
    wp.settings.start_screen = 0;
    st::start(&wp);
    assert!(!st::showing());
    done(d);
}

/// A start that names a start macro: no start screen, no question; the
/// file, then what is asked about recovery copies, then the macro.
#[test]
fn a_start_macro_is_not_held_back() {
    use crate::startscreen as st;
    let _g = crate::history::safety_tests::serial();
    for six in [false, true] {
        let (mut wp, d) = new_wp("macro", six);
        let file = d.join("docs/a.txt");
        std::fs::write(&file, "Dear Maria").unwrap();
        // a copy left by a crash
        let mut doc = crate::doc::Document::from_text("lost text");
        doc.id = crate::doc::new_doc_id();
        let crashed = crate::history::recovery_dir().join(format!("crashed-{}", doc.id));
        std::fs::create_dir_all(&crashed).unwrap();
        std::fs::write(crashed.join("owner.lock"), "").unwrap();
        std::fs::write(crashed.join("doc1-z.bsw"), crate::history::safety_tests::snapshot(&doc, "")).unwrap();
        assert!(wp.settings.check_version.is_none());
        crate::begin(&mut wp, true, Some(file.clone()), None, Some("NOTHERE".into()));
        assert!(!st::showing() && wp.settings.check_version.is_none());
        assert_eq!(wp.ed_ref().doc.plain_text(0, 99).trim(), "Dear Maria");
        assert!(wp.has_screens());
        while wp.has_screens() {
            assert!(screen(&wp).contains("Recover ") && !screen(&wp).contains("Show notices"), "{}", screen(&wp));
            // (the macro waits for the answer)
            assert!(!crate::pump(&mut wp));
            typed(&mut wp, "n");
        }
        assert!(crate::pump(&mut wp), "the macro");
        assert!(screen(&wp).to_uppercase().contains("NOTHERE"), "{}", screen(&wp));
        // an ordinary start then asks, behind the start screen
        let mut wp = Wp::new(80, 25);
        crate::dlg::set(six);
        crate::begin(&mut wp, true, Some(file), None, None);
        assert!(st::showing() && !crate::pump(&mut wp));
        assert!(st::end(&mut wp) && screen(&wp).contains("Show notices") && wp.ed_ref().doc.is_empty());
        typed(&mut wp, "n");
        assert!(crate::pump(&mut wp));
        assert_eq!(wp.ed_ref().doc.plain_text(0, 99).trim(), "Dear Maria");
        // no window (`--keys`, a conversion, a recovery window): neither
        let mut wp = Wp::new(80, 25);
        crate::begin(&mut wp, false, None, None, None);
        assert!(!st::showing() && !screen(&wp).contains("Show notices"));
        done(d);
    }
}

#[test]
fn start_screen_and_version_check_are_set_in_setup() {
    for six in [false, true] {
        let (mut wp, d) = new_wp("setup", six);
        f(&mut wp, F::Setup);
        typed(&mut wp, "3");
        if six {
            typed(&mut wp, "x");
        }
        let s = screen(&wp);
        assert!(s.contains("Start Screen (seconds; 0 = none)") && s.contains("Check for a New Version at Start"), "{s}");
        typed(&mut wp, if six { "c5" } else { "s5" });
        f(&mut wp, F::Enter);
        typed(&mut wp, "n");
        println!("{}", screen(&wp));
        if wp.settings.check_version != Some(true) {
            typed(&mut wp, "y");
        }
        assert_eq!((wp.settings.start_screen, wp.settings.check_version), (5, Some(true)), "{}", screen(&wp));
        let kept = Settings::load();
        assert_eq!((kept.start_screen, kept.check_version), (5, Some(true)));
        done(d);
    }
    // a settings file of an earlier version
    let s = Settings::parse("rows=25\ncolors=her\n");
    assert_eq!((s.start_screen, s.check_version), (crate::startscreen::DEFAULT_SECONDS, None));
    assert_eq!(Settings::parse("start_screen=0").start_screen, 0);
    assert_eq!(Settings::parse("start_screen=9999").start_screen, crate::startscreen::MAX_SECONDS);
}

// ------------------------------------------------------- a newer version

#[test]
fn versions_compare_by_their_numbers() {
    use crate::newversion::{newer, tag_of};
    assert!(newer("2.0.13", "2.0.9") && newer("v2.1", "2.0.99") && newer("3", "2.9.9") && newer("2.0.13.1", "2.0.13"));
    assert!(!newer("2.0.9", "2.0.13") && !newer("2.0.13", "2.0.13") && !newer("2.0", "2.0.0"));
    for bad in ["", "v", "x.1", "2..1", "2.0.14-beta", "+3.0", "99999999999.1"] {
        assert!(!newer(bad, "2.0.13"), "{bad}");
    }
    assert_eq!(tag_of(r#"{"url":"x","tag_name":"v2.0.15","body":"tag_name \"v9\""}"#).as_deref(), Some("2.0.15"));
    for bad in ["", "<html>", "{}", r#"{"message":"rate limit"}"#, r#"{"tag_name":7}"#, r#"{"tag_name":"latest \u001b[2J"}"#] {
        assert_eq!(tag_of(bad), None, "{bad}");
    }
}

/// The real question is never asked by a test: it fails there and then.
#[test]
fn a_test_that_would_ask_the_network_fails() {
    let (mut wp, d) = new_wp("real", false);
    wp.settings.check_version = Some(true);
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| crate::newversion::start(&wp)));
    assert!(r.is_err() && !d.join("cfg/version_check.txt").exists());
    done(d);
}

/// Of a reply no more than a part is kept, and the end of the program ends
/// the one that asks (here a command of the system that never ends).
#[cfg(windows)]
#[test]
fn an_endless_reply_is_cut_and_the_end_of_the_program_stops_it() {
    use crate::newversion::{Asking, MOST};
    use std::process::Command;
    use std::time::{Duration, Instant};
    let cmd = |a: &str| {
        let mut c = Command::new("cmd");
        c.args(["/D", "/Q", "/C", a]);
        c
    };
    static A: Asking = Asking::new();
    assert_eq!(A.run(cmd("echo hello")).unwrap().trim(), "hello");
    assert_eq!(A.run(cmd("for /L %i in (1,1,2000000000) do @echo a line that comes again and again")).unwrap().len() as u64, MOST);
    let t = std::thread::spawn(move || A.run(cmd("for /L %i in (1,1,2000000000) do @rem")));
    std::thread::sleep(Duration::from_millis(300));
    let at = Instant::now();
    A.stop(true);
    assert_eq!(t.join().unwrap().as_deref(), Some(""));
    assert!(at.elapsed() < Duration::from_secs(5));
    // nothing is started any more
    assert!(A.run(cmd("echo hello")).is_none());
}

static ASKED_FIRST: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// The first start with a window asks once, No by default; each answer is
/// kept, and only a Yes asks the network.
#[test]
fn the_first_start_asks_once_whether_notices_are_wanted() {
    use crate::newversion::{ask_with, must_ask, notice, reset};
    use std::sync::atomic::Ordering::SeqCst;
    fn fetch() -> Option<String> {
        ASKED_FIRST.fetch_add(1, SeqCst);
        Some(r#"{"tag_name":"v99.0.2"}"#.into())
    }
    let mut yeses = 0;
    for six in [false, true] {
        for old_file in [false, true] {
            let e = |k| Input::Func(k);
            let mut answers = vec![
                (vec![Input::Char('y')], true),
                (vec![Input::Char('n')], false),
                (vec![e(F::Enter)], false),
                (vec![e(F::Esc)], false),
                (vec![e(F::Cancel)], false),
                (vec![e(F::Exit)], false),
                (vec![e(F::Help)], false),
                // (typed ahead: neither an answer nor text)
                (vec![Input::Char('a'), e(F::Save), Input::Char('7'), e(F::Enter)], false),
            ];
            if six {
                answers.push((vec![e(F::Tab), e(F::Enter)], true));
                answers.push((vec![e(F::Tab), e(F::Tab), Input::Char(' ')], false));
            }
            for (keys, yes) in answers {
                let (mut wp, d) = new_wp("first", six);
                if old_file {
                    std::fs::write(d.join("cfg/settings.txt"), "rows=25\ncolors=her\n").unwrap();
                    wp.settings.check_version = Settings::load().check_version;
                }
                let file = d.join("docs/a.txt");
                std::fs::write(&file, "Dear Maria").unwrap();
                assert!(must_ask(&wp) && !d.join("cfg/version_check.txt").exists());
                let f2 = file.clone();
                ask_with(&mut wp, fetch, move |wp| crate::open_at_start(wp, Some(f2), None, None));
                let s = screen(&wp);
                assert!(s.contains("Show notices of new versions?") && s.contains("GitHub") && s.contains("Nothing about you or your"), "{s}");
                assert!(if six { s.contains(" Yes ") } else { s.contains("? No (Yes)") }, "{s}");
                assert!(!s.contains("Maria") && !s.to_lowercase().contains("wordperfect"), "{s}");
                let n = keys.len();
                for (k, i) in keys.into_iter().enumerate() {
                    assert!(!crate::pump(&mut wp) && wp.ed_ref().doc.is_empty() && wp.settings.check_version.is_none(), "key {k} of {n}");
                    wp.input(i);
                }
                assert!(!wp.has_screens(), "{}", screen(&wp));
                // the answer is kept at once; the file opens now, without the keys
                assert_eq!((wp.settings.check_version, Settings::load().check_version), (Some(yes), Some(yes)));
                assert!(crate::pump(&mut wp));
                assert_eq!(wp.ed_ref().doc.plain_text(0, 99).trim(), "Dear Maria");
                if yes {
                    yeses += 1;
                    assert!(wait_for_answer() || notice(&wp).is_none());
                    assert!(crate::newversion::known(&wp).is_some_and(|l| l.contains("99.0.2")));
                } else {
                    std::thread::sleep(std::time::Duration::from_millis(20));
                    assert!(!crate::newversion::poll() && !d.join("cfg/version_check.txt").exists());
                }
                assert_eq!(ASKED_FIRST.load(SeqCst), yeses);
                // the second start does not ask
                reset();
                let mut again = Wp::new(80, 25);
                again.settings = Settings::load();
                assert!(!must_ask(&again));
                done(d);
            }
        }
    }
}

#[test]
fn an_answer_that_cannot_be_kept_is_not_asked_for() {
    use crate::newversion::must_ask;
    let (wp, d) = new_wp("readonly", false);
    // (a file stands where the settings folder should be)
    std::fs::write(d.join("nofolder"), "x").unwrap();
    crate::settings::TEST_DIR.with(|t| *t.borrow_mut() = Some(d.join("nofolder")));
    assert!(!must_ask(&wp));
    // a settings file that is read-only
    crate::settings::TEST_DIR.with(|t| *t.borrow_mut() = Some(d.join("cfg")));
    // (macOS keeps its macro folder there from the start)
    let held = || std::fs::read_dir(d.join("cfg")).unwrap().count();
    let before = held();
    assert!(must_ask(&wp) && held() == before, "nothing is left behind");
    let f = d.join("cfg/settings.txt");
    std::fs::write(&f, "rows=25\n").unwrap();
    let was = std::fs::metadata(&f).unwrap().permissions();
    let mut ro = was.clone();
    ro.set_readonly(true);
    std::fs::set_permissions(&f, ro).unwrap();
    let asks = must_ask(&wp);
    std::fs::set_permissions(&f, was).unwrap();
    assert!(!asks);
    done(d);
}

#[test]
fn the_question_fits_small_screens_and_answers_to_the_mouse() {
    for six in [false, true] {
        for (cols, rows) in [(40, 14), (40, 25), (60, 25), (80, 25), (200, 60)] {
            let (_, d) = new_wp("small", six);
            let mut wp = Wp::new(cols, rows);
            crate::newversion::ask_with(&mut wp, || panic!("asked"), |_| ());
            let s = screen(&wp);
            assert!(s.contains("Show notices of new versions?") && s.contains("Yes") && s.contains("No"), "{cols}x{rows}\n{s}");
            if (cols, rows) == (80, 25) {
                println!("{s}");
            }
            // a click on No
            let (row, col) = s.lines().enumerate().filter_map(|(r, l)| Some((r, l.char_indices().map(|(b, _)| b).position(|b| l[b..].starts_with(if six { " No " } else { "No (" }))?))).last().unwrap();
            wp.mouse(MouseKind::Down, col + 1, row);
            wp.mouse(MouseKind::Up, col + 1, row);
            assert!(!wp.has_screens() && wp.settings.check_version == Some(false), "{cols}x{rows}\n{s}");
            done(d);
        }
    }
}

/// The manual says exactly what is contacted.
#[test]
fn the_manual_names_the_address_that_is_asked() {
    let m = include_str!("../docs/manual/Setup.md");
    assert!(m.contains(&format!("`{}`", crate::newversion::ASK)) && crate::newversion::ASK.starts_with("https://api.github.com/"));
}

static ASKED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

fn wait_for_answer() -> bool {
    for _ in 0..500 {
        if crate::newversion::poll() {
            return true;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    false
}

#[test]
fn a_newer_version_is_asked_for_only_when_turned_on_and_once_a_day() {
    use crate::newversion::{notice, reset, start, start_with};
    use std::sync::atomic::Ordering::SeqCst;
    fn fetch() -> Option<String> {
        ASKED.fetch_add(1, SeqCst);
        Some(r#"{"tag_name":"v99.0.1"}"#.into())
    }
    let (mut wp, d) = new_wp("ask", false);
    // off, as it is at first: nothing is started, nothing written
    assert!(wp.settings.check_version.is_none());
    start(&wp);
    start_with(&wp, 100, fetch);
    std::thread::sleep(std::time::Duration::from_millis(50));
    assert_eq!(ASKED.load(SeqCst), 0);
    assert!(!crate::newversion::poll() && notice(&wp).is_none() && !d.join("cfg/version_check.txt").exists());
    // on
    wp.settings.check_version = Some(true);
    start_with(&wp, 100, fetch);
    assert!(wait_for_answer());
    assert_eq!(ASKED.load(SeqCst), 1);
    assert!(last(&wp).starts_with("Version 99.0.1 is available (click here)") && last(&wp).contains("Doc 1 Pg 1"), "{}", last(&wp));
    // the program again the same day: not asked, but still said
    reset();
    start_with(&wp, 100, fetch);
    assert!(notice(&wp).is_some() && !crate::newversion::poll());
    assert_eq!(ASKED.load(SeqCst), 1);
    // the next day: asked again
    reset();
    start_with(&wp, 101, fetch);
    assert!(wait_for_answer());
    assert_eq!(ASKED.load(SeqCst), 2);
    // no network: silent, and what was known stays
    reset();
    start_with(&wp, 102, || None);
    std::thread::sleep(std::time::Duration::from_millis(50));
    assert!(!crate::newversion::poll() && wp.message.is_none() && notice(&wp).is_some());
    assert!(crate::newversion::known(&wp).is_some_and(|l| l.contains("99.0.1")));
    // turned off again: not a word
    reset();
    wp.settings.check_version = Some(false);
    start_with(&wp, 103, fetch);
    assert!(notice(&wp).is_none() && crate::newversion::known(&wp).is_none());
    assert_eq!(ASKED.load(SeqCst), 2);
    done(d);
}

#[test]
fn the_notice_goes_at_the_first_text_or_menu_and_a_click_opens_the_page() {
    use crate::newversion::{PAGE, notice, reset, start_with};
    for six in [false, true] {
        let (mut wp, d) = new_wp("notice", six);
        wp.settings.check_version = Some(true);
        std::fs::write(d.join("cfg/version_check.txt"), "day=7\nlatest=99.1\n").unwrap();
        let again = |wp: &Wp| {
            reset();
            start_with(wp, 7, || panic!("asked"));
        };
        again(&wp);
        // (moving about in nothing leaves it)
        f(&mut wp, F::Left);
        assert!(last(&wp).contains("Version 99.1 is available"), "{}", screen(&wp));
        // a click on it: the releases page (a test opens no browser)
        let row = wp.rows - 1;
        let before = crate::links::OPENED.lock().unwrap().iter().filter(|u| *u == PAGE).count();
        wp.mouse(MouseKind::Down, 10, row);
        wp.mouse(MouseKind::Up, 10, row);
        assert!(crate::links::OPENED.lock().unwrap().iter().filter(|u| *u == PAGE).count() > before);
        assert!(last(&wp).contains("Opening https://github.com/ScarylePoo"), "{}", last(&wp));
        // text
        typed(&mut wp, "a");
        assert!(notice(&wp).is_none());
        f(&mut wp, F::Backspace);
        assert!(!screen(&wp).contains("99.1"), "it does not come back");
        // a menu opened and left
        let (mut wp, _) = (Wp::new(80, 25), ());
        wp.settings.check_version = Some(true);
        again(&wp);
        assert!(notice(&wp).is_some());
        f(&mut wp, F::Format);
        wp.close_menus();
        assert!(notice(&wp).is_none());
        // a document with a name
        let mut wp = Wp::new(80, 25);
        wp.settings.check_version = Some(true);
        wp.ed().path = Some(d.join("docs/x.docx"));
        again(&wp);
        assert!(!screen(&wp).contains("99.1"));
        // a narrow screen
        let mut wp = Wp::new(40, 10);
        wp.settings.check_version = Some(true);
        again(&wp);
        let _ = screen(&wp);
        done(d);
    }
}

// --------------------------------------------- pasting at file prompts

#[test]
fn ctrl_v_and_shift_ins_paste_a_path_at_the_prompts_of_5_1() {
    let (mut wp, d) = new_wp("paste51", false);
    let docs = d.join("docs");
    std::fs::write(docs.join("letter one.txt"), "Dear Maria").unwrap();
    let dir = docs.display().to_string();
    for key in [ctrl as fn(&mut Wp, char), |wp: &mut Wp, _| shift_ins(wp)] {
        // List Files: the directory takes the place of the suggestion
        copied(&format!("\"{dir}\"\r\nsecond line"));
        f(&mut wp, F::List);
        key(&mut wp, 'v');
        assert!(last(&wp).starts_with("Dir ") && last(&wp).ends_with(&dir[dir.len().saturating_sub(40)..]), "{}", last(&wp));
        f(&mut wp, F::Enter);
        assert!(screen(&wp).contains("letter one"), "{}", screen(&wp));
        wp.close_menus();
        // Save: the directory, the name typed behind it
        f(&mut wp, F::Save);
        key(&mut wp, 'v');
        typed(&mut wp, &format!("{}x.txt", std::path::MAIN_SEPARATOR));
        assert!(last(&wp).starts_with("Document to be saved: ") && !last(&wp).contains('"'), "{}", last(&wp));
        f(&mut wp, F::Cancel);
        assert!(!wp.has_screens());
    }
    // Retrieve: a file copied with "Copy as path"
    copied(&format!("  \"{}\"\r\n", docs.join("letter one.txt").display()));
    f(&mut wp, F::Retrieve);
    ctrl(&mut wp, 'v');
    f(&mut wp, F::Enter);
    assert_eq!(wp.ed_ref().doc.plain_text(0, 99).trim(), "Dear Maria");
    // the other prompts for a file; nothing copied: nothing happens
    f(&mut wp, F::Macro);
    ctrl(&mut wp, 'v');
    assert!(last(&wp).starts_with("Macro: ") && last(&wp).contains("letter one.txt"), "{}", last(&wp));
    f(&mut wp, F::Cancel);
    done(d);
}

#[test]
fn compose_stays_on_ctrl_2_at_the_prompts_and_on_ctrl_v_in_the_text() {
    let (mut wp, d) = new_wp("compose", false);
    copied("pasted");
    for (open, label) in [(F::Save, "Document to be saved: "), (F::Retrieve, "Document to be retrieved: "), (F::List, "Dir ")] {
        f(&mut wp, open);
        ctrl(&mut wp, '2');
        typed(&mut wp, "ae");
        assert!(last(&wp).starts_with(&format!("{label}æ")), "{}", last(&wp));
        f(&mut wp, F::Cancel);
        assert!(wp.ed_ref().doc.is_empty(), "nothing of it in the document");
    }
    // the text, and a prompt that asks for no file
    ctrl(&mut wp, 'v');
    assert!(wp.has_screens(), "Compose");
    typed(&mut wp, "ae");
    assert_eq!(wp.ed_ref().doc.plain_text(0, 9), "æ");
    f(&mut wp, F::SearchFwd);
    ctrl(&mut wp, 'v');
    typed(&mut wp, "ae");
    assert!(last(&wp).contains("Srch: æ") && !last(&wp).contains("pasted"), "{}", last(&wp));
    done(d);
}

#[test]
fn the_file_boxes_of_6_2_take_a_pasted_path() {
    let (mut wp, d) = new_wp("paste62", true);
    let docs = d.join("docs");
    std::fs::write(docs.join("one.txt"), "Dear Maria").unwrap();
    let file = docs.join("one.txt").display().to_string();
    for work_like in [false, true] {
        let mut s = wp.settings.clone();
        crate::compat::set(&mut s, "shortcuts", work_like);
        s.apply(&mut wp);
        for open in [F::Save, F::Retrieve, F::List, F::Macro] {
            copied(&format!("\"{file}\""));
            f(&mut wp, open);
            ctrl(&mut wp, 'v');
            assert!(screen(&wp).contains("one.txt") && !screen(&wp).contains("one.txt\""), "{open:?}\n{}", screen(&wp));
            // (the focus on a button: nothing goes into the field)
            wp.close_menus();
            f(&mut wp, open);
            f(&mut wp, F::Tab);
            ctrl(&mut wp, 'v');
            assert!(!screen(&wp).contains("one.txt"), "{open:?}\n{}", screen(&wp));
            wp.close_menus();
        }
    }
    // Open Document, OK
    copied(&file);
    f(&mut wp, F::Retrieve);
    ctrl(&mut wp, 'v');
    f(&mut wp, F::Enter);
    assert_eq!(wp.ed_ref().doc.plain_text(0, 99).trim(), "Dear Maria");
    done(d);
}

#[test]
fn a_directory_is_pasted_into_location_of_files() {
    for six in [false, true] {
        let (mut wp, d) = new_wp("loc", six);
        let docs = d.join("docs");
        copied(&format!("\"{}\"", docs.display()));
        f(&mut wp, F::Setup);
        typed(&mut wp, "l7");
        ctrl(&mut wp, 'v');
        f(&mut wp, F::Enter);
        if six {
            f(&mut wp, F::Exit);
        }
        assert_eq!(wp.settings.default_dir.as_deref(), Some(docs.as_path()), "{}", screen(&wp));
        done(d);
    }
}

/// Only the fields for files and directories paste; in any other field of
/// a 5.1 menu both keys do nothing, as in 2.0.13 (these fields know no Compose).
#[test]
fn the_fields_that_take_no_file_do_not_paste() {
    let (mut wp, d) = new_wp("fields", false);
    copied("\"C:\\pasted\"");
    // (Backup Directory; Style Files: directory, then the library)
    f(&mut wp, F::Setup);
    typed(&mut wp, "313");
    ctrl(&mut wp, 'v');
    assert!(screen(&wp).contains("C:\\pasted") && !screen(&wp).contains('"'), "{}", screen(&wp));
    wp.close_menus();
    f(&mut wp, F::Setup);
    typed(&mut wp, "65");
    f(&mut wp, F::Enter);
    ctrl(&mut wp, 'v');
    assert!(screen(&wp).contains("C:\\pasted"), "{}", screen(&wp));
    wp.close_menus();
    // Document Summary (Descriptive Name), Start Screen (seconds), the port of the Grammar Checker
    let summary: fn(&mut Wp) = |wp| {
        f(wp, F::Format);
        typed(wp, "352");
    };
    let seconds: fn(&mut Wp) = |wp| {
        f(wp, F::Setup);
        typed(wp, "3s");
    };
    let port: fn(&mut Wp) = |wp| {
        f(wp, F::Setup);
        typed(wp, "6g");
        f(wp, F::Enter);
    };
    for open in [summary, seconds, port] {
        open(&mut wp);
        let before = screen(&wp);
        assert!(wp.has_screens());
        shift_ins(&mut wp);
        assert_eq!(screen(&wp), before);
        ctrl(&mut wp, 'v');
        assert_eq!(screen(&wp), before);
        // (a value was being typed all the time)
        typed(&mut wp, "7");
        assert!(screen(&wp) != before && !screen(&wp).contains("pasted"), "{}", screen(&wp));
        wp.close_menus();
    }
    done(d);
}

// ------------------------------------- the backslash of the screen font

#[test]
fn a_screen_font_with_a_yen_sign_for_the_backslash_shows_a_backslash() {
    use crate::screenfont::{draws_backslash, load};
    let own = crate::fonts::load_font(include_bytes!("../assets/fonts/DejaVuSansMono.ttf").to_vec(), 0).unwrap();
    assert!(draws_backslash(&own, '\\'));
    for c in ['¥', '₩', '/', '|', 'X', ' ', '\u{fffd}'] {
        assert!(!draws_backslash(&own, c), "{c}");
    }
    // the fonts installed here
    let mut seen = vec![];
    for (name, good) in [("MS Gothic", false), ("BIZ UDGothic", false), ("GulimChe", false), ("Courier New", true), ("Consolas", true), ("Lucida Console", true), ("Cascadia Mono", true), ("Lucida Sans Typewriter", true), ("NSimSun", true)] {
        if let Ok(f) = load(name) {
            seen.push(name);
            assert_eq!(f.backslash, good, "{name}");
        }
    }
    println!("fonts tried: {seen:?}");
    // on the window: with MS Gothic the path has the built-in backslash
    if seen.contains(&"MS Gothic") {
        let ink = |font: &str, ch: char| {
            let mut r = crate::render::Renderer::new();
            r.set_font(font).unwrap();
            let st = crate::ui::Theme::wp_blue().normal;
            let mut g = Grid::new(20, 5, st);
            g.put(3, 2, ch, st);
            r.fit(400, 200, 20, 5);
            let mut buf = vec![0u32; 400 * 200];
            r.render(&g, &mut buf, 400, 200, true, st.bg.0);
            let (x0, y0) = (r.off_x + 3 * r.cell_w, r.off_y + 2 * r.cell_h);
            let bg = buf[0];
            let at = |x: usize, y: usize| buf[(y0 + y) * 400 + x0 + x] != bg;
            // the upper right part of the cell, where ¥ has its arm
            (0..r.cell_h / 3).any(|y| (r.cell_w * 3 / 4..r.cell_w).any(|x| at(x, y + r.cell_h / 5)))
        };
        assert!(ink("MS Gothic", '¥') && !ink("MS Gothic", '\\'));
    }
}
