//! Round 2.0.10 (forum): keyboard files of any shape never crash the
//! program or hang it; key macros of a keyboard of 5.1 that select text
//! the Windows way work, also with Block already on, at prompts, in menus
//! and in List Files; keys of a 6.x keyboard whose action is not carried
//! out here say so when pressed.

use crate::keys::{Func, Input, K, KeyIn, Mods};
use crate::ui::Wp;
use crate::wpk::{self, KeyAction, KeyDef};

fn wp() -> Wp {
    crate::mac6_tests::wp()
}

fn k(k: K, m: Mods) -> KeyIn {
    KeyIn { k, m }
}

const NONE: Mods = Mods { shift: false, ctrl: false, alt: false };
const ALT: Mods = Mods { shift: false, ctrl: false, alt: true };
const CTRL: Mods = Mods { shift: false, ctrl: true, alt: false };

/// Press a key as the window does, and let a macro it starts run a while
/// (a macro that never ends is left running: the caller cancels it).
fn press(w: &mut Wp, key: KeyIn) {
    crate::dispatch_key(w, key);
    for _ in 0..20 {
        if !crate::pump(w) {
            break;
        }
    }
    w.after_edit();
}

fn typed(w: &mut Wp, s: &str) {
    for c in s.chars() {
        press(w, k(K::Char(c), NONE));
    }
}

fn text(w: &Wp) -> String {
    let d = &w.ed_ref().doc;
    d.plain_text(0, d.len())
}

/// A small random number generator (the same numbers every run).
struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.0 >> 33
    }
}

/// Words of a 5.1 macro: text, and `{name}` for the few commands used here.
fn words(s: &str) -> Vec<u16> {
    const CMDS: &[(&str, u16)] = &[
        ("IF", 0xFC15),
        ("ELSE", 0xFC0E),
        ("END IF", 0xFC10),
        ("STATE", 0xFC29),
        ("CHAIN", 0xFC09),
        ("NEST", 0xFC18),
        ("Block", 0x803B),
        ("Right", 0x8018),
        ("Left", 0x8019),
        ("Home", 0x8008),
        ("KEY MACRO 1", 0xFD01),
        ("KEY MACRO 2", 0xFD02),
        ("PAUSE", 0xFC1E),
    ];
    let mut out = Vec::new();
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c == '{' {
            let n: String = it.by_ref().take_while(|&c| c != '}').collect();
            out.push(CMDS.iter().find(|x| x.0 == n).unwrap_or_else(|| panic!("{n}")).1);
        } else {
            out.push(crate::wpm::char_word(c).unwrap());
        }
    }
    out
}

/// The keyboards to start from: one of 5.1 and one of 6.x written here,
/// and (only where the private copies are) the keyboards of 5.1 and 6.2.
fn seeds() -> Vec<Vec<u8>> {
    let mut v = vec![
        wpk::encode(&[
            KeyDef::new(k(K::F(1), NONE), vec![0x8022], "Help"),
            KeyDef::new(k(K::Char('q'), ALT), vec![b'@' as u16], ""),
            KeyDef::new(k(K::Char('k'), CTRL), words("{Block}{Right}hi"), "greeting"),
            KeyDef::new(k(K::Right, ALT), words("{KEY MACRO 1}"), "self"),
        ]),
        wpk::tests::v6_file(
            &[(wpk::tests::ext_off(0x25), 0xFE03), (wpk::tests::ext_off(0x43), 0xFF01), (wpk::tests::ext_off(0x44), 0xEFFE), (wpk::tests::ext_off(0x40), 0xFDF8)],
            &[(3, "Type(\"hello\")")],
            &[(1, "Maria")],
            &[(wpk::tests::ext_off(0x25), "Greeting")],
        ),
    ];
    for dir in ["/mnt/i/Claude Space/wp51/WPM", "I:\\Claude Space\\wp51\\WPM", "/mnt/i/Claude Space/wp62/COREL/WP62/MACROS", "I:\\Claude Space\\wp62\\COREL\\WP62\\MACROS"] {
        let Ok(rd) = std::fs::read_dir(dir) else { continue };
        let mut files: Vec<_> = rd.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("wpk"))).collect();
        files.sort();
        v.extend(files.iter().take(4).filter_map(|p| std::fs::read(p).ok()));
    }
    v
}

/// Every way a keyboard file is read, on damaged, cut, empty, oversized
/// and random files: an error or a keyboard, never a panic.
#[test]
fn keyboard_files_of_any_shape_never_panic() {
    let check = |d: &[u8]| {
        let kb = wpk::parse(d, "F.WPK");
        let _ = wpk::read_defs(d);
        if let Ok(kb) = &kb {
            for a in kb.map.values() {
                if let KeyAction::Macro { body, .. } = a {
                    let _ = crate::wpm::encode_wpm("", body);
                }
            }
        }
        kb.is_ok()
    };
    let mut r = Lcg(26);
    assert!(!check(b"") && !check(b"\xFFWPC") && !check(&[0xFF; 16]));
    // a macro file where a keyboard is expected
    assert!(wpk::parse(&crate::wpm::encode_wpm("x", &words("hi")), "M.WPK").is_err_and(|e| e.contains("not a keyboard")));
    for seed in seeds() {
        assert!(check(&seed));
        let step = (seed.len() / 150).max(1);
        for n in (0..seed.len()).step_by(step) {
            check(&seed[..n]);
        }
        for _ in 0..100 {
            let mut d = seed.clone();
            for _ in 0..1 + r.next() % 8 {
                let i = (r.next() as usize) % d.len();
                d[i] = r.next() as u8;
            }
            check(&d);
        }
        // oversized: the file with a long tail of garbage
        let mut d = seed.clone();
        d.extend((0..50_000).map(|_| r.next() as u8));
        check(&d);
    }
    for len in [1usize, 15, 16, 17, 31, 32, 33, 100, 700, 5000] {
        for kind in [1u8, 3] {
            for major in [0u8, 1, 2] {
                let mut d: Vec<u8> = (0..len).map(|_| r.next() as u8).collect();
                if d.len() >= 16 {
                    d[..4].copy_from_slice(b"\xFFWPC");
                    (d[8], d[9], d[10], d[12], d[13]) = (1, kind, major, 0, 0);
                }
                check(&d);
            }
        }
    }
}

/// The keys of damaged keyboards pressed on the editing screen: nothing
/// panics, a macro that cannot be played says so.
#[test]
fn keys_of_damaged_keyboards_are_safe_to_press() {
    let mut r = Lcg(51);
    for seed in seeds().into_iter().take(2) {
        for round in 0..10 {
            let mut d = seed.clone();
            if round > 0 {
                for _ in 0..4 {
                    let i = (r.next() as usize) % d.len();
                    d[i] = r.next() as u8;
                }
            }
            let Ok(kb) = wpk::parse(&d, "F.WPK") else { continue };
            let mut keys: Vec<KeyIn> = kb.map.keys().chain(kb.notes.keys()).copied().collect();
            keys.sort_by_key(wpk::key_label);
            let mut w = wp();
            w.keyboard = Some(kb);
            typed(&mut w, "abc");
            for key in keys.into_iter().take(20) {
                press(&mut w, key);
                // whatever the key opened or started: Cancel, then the editing screen again
                for _ in 0..3 {
                    press(&mut w, k(K::Esc, NONE));
                    (w.macro_vm, w.mac6) = (None, None);
                    w.close_menus();
                }
            }
        }
    }
}

/// Key macros that call themselves or each other end with a message (5.1
/// nests at most 64 deep); a macro that chains to itself runs until Cancel,
/// as in 5.1, and Cancel ends it.
#[test]
fn key_macros_that_call_themselves_end() {
    let kb = wpk::encode(&[
        KeyDef::new(k(K::Char('k'), CTRL), words("x{KEY MACRO 1}"), ""),
        KeyDef::new(k(K::Char('j'), CTRL), words("{KEY MACRO 2}"), ""),
        KeyDef::new(k(K::Char('l'), CTRL), words("{KEY MACRO 1}"), ""),
    ]);
    let mut w = wp();
    w.keyboard = Some(wpk::parse(&kb, "SELF.WPK").unwrap());
    press(&mut w, k(K::Char('k'), CTRL));
    assert!(!crate::wpm::is_running(&w) && w.message.as_deref().is_some_and(|m| m.contains("nested")), "{:?}", w.message);
    assert!(text(&w).chars().all(|c| c == 'x') && !text(&w).is_empty());
    w.message = None;
    press(&mut w, k(K::Char('j'), CTRL));
    assert!(!crate::wpm::is_running(&w) && w.message.as_deref().is_some_and(|m| m.contains("nested")), "{:?}", w.message);
    // ALTQ.WPM chains to itself
    let dir = std::env::temp_dir().join(format!("bsw_kbd210_{}_{:?}", std::process::id(), std::thread::current().id()).replace(['(', ')'], ""));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("ALTQ.WPM"), crate::wpm::encode_wpm("loop", &words("y{CHAIN}ALTQ~"))).unwrap();
    let mut w = wp();
    w.macro_dirs = vec![dir.clone()];
    w.keyboard = Some(wpk::parse(&wpk::encode(&[KeyDef::new(k(K::Char('w'), ALT), vec![0xFE51], "")]), "A.WPK").unwrap());
    crate::dispatch_key(&mut w, k(K::Char('w'), ALT));
    crate::pump(&mut w);
    assert!(crate::wpm::is_running(&w) && text(&w).starts_with('y'));
    press(&mut w, k(K::F(1), NONE));
    assert!(!crate::wpm::is_running(&w), "Cancel did not end the macro");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Windows-type selection with key macros of a 5.1 keyboard: Alt-Right
/// turns Block on unless it is on ({STATE} has 128 then) and moves right,
/// Alt-Left likewise to the left.  A macro of only {Block}{Right} turns
/// Block off again on its second press, as in 5.1.
#[test]
fn key_macros_of_a_5_1_keyboard_select_text() {
    let kb = wpk::encode(&[
        KeyDef::new(k(K::Right, ALT), words("{IF}{STATE}&128~{ELSE}{Block}{END IF}{Right}"), "select right"),
        KeyDef::new(k(K::Left, ALT), words("{IF}{STATE}&128~{ELSE}{Block}{END IF}{Left}"), "select left"),
        KeyDef::new(k(K::Down, ALT), words("{Block}{Right}"), "naive"),
    ]);
    let kb = wpk::parse(&kb, "SEL.WPK").unwrap();
    let mut w = wp();
    w.keyboard = Some(kb.clone());
    typed(&mut w, "abcdef");
    press(&mut w, k(K::Home, NONE));
    press(&mut w, k(K::Home, NONE));
    press(&mut w, k(K::Left, NONE));
    for _ in 0..3 {
        press(&mut w, k(K::Right, ALT));
    }
    assert_eq!((w.ed_ref().block_anchor, w.ed_ref().cursor), (Some(0), 3));
    press(&mut w, k(K::Left, ALT));
    assert_eq!((w.ed_ref().block_anchor, w.ed_ref().cursor), (Some(0), 2));
    // Block already on (Alt-F4): the key goes on with it
    press(&mut w, k(K::F(4), ALT));
    assert_eq!(w.ed_ref().block_anchor, None);
    press(&mut w, k(K::F(4), ALT));
    press(&mut w, k(K::Right, NONE));
    assert_eq!((w.ed_ref().block_anchor, w.ed_ref().cursor), (Some(2), 3));
    press(&mut w, k(K::Right, ALT));
    assert_eq!((w.ed_ref().block_anchor, w.ed_ref().cursor), (Some(2), 4));
    // Shift with the arrows selects with this keyboard too
    press(&mut w, k(K::F(4), ALT));
    press(&mut w, k(K::Right, Mods { shift: true, ..NONE }));
    assert!(w.ed_ref().block_anchor.is_some());
    // the naive macro: on, then off again
    let mut w = wp();
    w.keyboard = Some(kb.clone());
    typed(&mut w, "abc");
    press(&mut w, k(K::Home, NONE));
    press(&mut w, k(K::Down, ALT));
    assert!(w.ed_ref().block_anchor.is_some());
    press(&mut w, k(K::Down, ALT));
    assert!(w.ed_ref().block_anchor.is_none());
    // at a prompt (Search), in the menu bar and in List Files: no panic,
    // the text stays, Cancel brings the editing screen back
    for open in [&[k(K::F(2), NONE)][..], &[k(K::Char('='), ALT)], &[k(K::F(5), NONE), k(K::Enter, NONE)], &[k(K::F(6), Mods { shift: true, ..NONE })]] {
        let mut w = wp();
        w.keyboard = Some(kb.clone());
        typed(&mut w, "abc");
        for &key in open {
            press(&mut w, key);
        }
        for key in [k(K::Right, ALT), k(K::Left, ALT), k(K::Down, ALT), k(K::Right, ALT)] {
            press(&mut w, key);
        }
        for _ in 0..4 {
            press(&mut w, k(K::F(1), NONE));
        }
        (w.macro_vm, w.mac6) = (None, None);
        w.close_menus();
        assert_eq!(text(&w), "abc", "{open:?}");
    }
}

/// The keyboard editor of 5.1: a key the file cannot hold (Shift with an
/// arrow key) is refused with a message instead of vanishing on saving.
#[test]
fn the_keyboard_editor_refuses_keys_a_file_cannot_hold() {
    assert!(!wpk::storable(&k(K::Right, Mods { shift: true, ..NONE }), false));
    assert!(!wpk::storable(&k(K::Right, Mods { shift: true, ..NONE }), true));
    assert!(wpk::storable(&k(K::Right, ALT), false) && wpk::storable(&k(K::Char('k'), CTRL), false));
    let dir = std::env::temp_dir().join(format!("bsw_kbd210e_{}_{:?}", std::process::id(), std::thread::current().id()).replace(['(', ')'], ""));
    std::fs::create_dir_all(&dir).unwrap();
    let mut w = wp();
    w.macro_dirs = vec![dir.clone()];
    crate::setup::keyboard_layout(&mut w);
    press(&mut w, k(K::Char('4'), NONE));
    typed(&mut w, "sel");
    press(&mut w, k(K::Enter, NONE));
    press(&mut w, k(K::Char('4'), NONE));
    press(&mut w, k(K::Right, Mods { shift: true, ..NONE }));
    assert!(w.message.as_deref().is_some_and(|m| m.contains("Shift-Right") && m.contains("no place")), "{:?}", w.message);
    // Alt-Right can: the macro editor opens for it
    press(&mut w, k(K::Char('4'), NONE));
    press(&mut w, k(K::Right, ALT));
    typed(&mut w, "z");
    press(&mut w, k(K::F(7), NONE));
    press(&mut w, k(K::F(7), NONE));
    let defs = wpk::read_defs(&std::fs::read(dir.join("SEL.WPK")).unwrap()).unwrap();
    assert_eq!(defs.iter().map(|d| d.key).collect::<Vec<_>>(), vec![k(K::Right, ALT)]);
    // more key macros than a file of 5.1 can number: refused, not cut
    let many: Vec<KeyDef> = (0..300u16).map(|i| KeyDef::new(k(K::Char('a'), ALT), vec![b'a' as u16 + i % 20, b'b' as u16], "")).collect();
    assert!(wpk::save_keyboard(&dir.join("MANY.WPK"), &many, false, None).is_err_and(|e| e.contains("255")));
    let _ = std::fs::remove_dir_all(&dir);
}

/// A keyboard of 6.x: a key bound to a command of 6.x this program does not
/// have, and one bound to Alt with a digit, say so on the status line when
/// pressed on the editing screen (and do nothing else).
#[test]
fn keys_of_a_6_x_keyboard_without_an_action_here_say_so() {
    let lacking = (0xE000u16..=0xEFFF).find(|&v| wpk::word_action(v).is_none() && !wpk::word6_name(v).starts_with("Command ")).unwrap();
    let d = wpk::tests::v6_file(&[(wpk::tests::ext_off(0x10), lacking), (wpk::tests::ext_off(0x11), 0xFDF7)], &[], &[], &[]);
    let kb = wpk::parse(&d, "MINE.WPK").unwrap();
    let mut w = wp();
    w.keyboard = Some(kb);
    typed(&mut w, "ab");
    press(&mut w, k(K::Char('q'), ALT));
    let name = wpk::word6_name(lacking);
    assert!(w.message.as_deref().is_some_and(|m| m.contains(&name) && m.contains("not available")), "{name}: {:?}", w.message);
    press(&mut w, k(K::Char('w'), ALT));
    assert!(w.message.as_deref().is_some_and(|m| m.contains("Alt+1") && m.contains("does nothing")), "{:?}", w.message);
    assert_eq!(text(&w), "ab");
    let _ = (Func::Cancel, Input::Char('x'));
}

// ------------------------------------------------- round 2.0.10, after the review

/// A keyboard of 6.x that puts a command this program lacks on F7 and F1.
fn lacking_f7_f1() -> wpk::Keyboard {
    let lacking = (0xE000u16..=0xEFFF).find(|&v| wpk::word_action(v).is_none() && !wpk::word6_name(v).starts_with("Command ")).unwrap();
    let d = wpk::tests::v6_file(&[(wpk::tests::ext_off(0x41), lacking), (wpk::tests::ext_off(0x3B), lacking)], &[], &[], &[]);
    wpk::parse(&d, "MINE.WPK").unwrap()
}

/// A key the 6.x keyboard gives no action: in a note (a sub-editor is an
/// editing screen too) it says so; Exit, Cancel and Help keep their usual
/// action as well, so F7 still closes the note (2.0.10, after the second
/// review); while a macro waits (PAUSE of 6.x and of 5.1) it keeps its
/// usual meaning there (F1 Cancel ends the macro); Help says the keyboard
/// gives it no action, also in its list of the keys.
#[test]
fn a_key_without_an_action_behaves_the_same_everywhere() {
    let (f1, f7) = (k(K::F(1), NONE), k(K::F(7), NONE));
    // (the original keys of 5.1: F1 Cancel, F3 Help)
    let wp = || {
        let mut w = wp();
        w.alternate_keys = false;
        w
    };
    let mut w = wp();
    w.keyboard = Some(lacking_f7_f1());
    crate::subedit::open(&mut w, "Footnote", vec![], false, |_, _| {});
    typed(&mut w, "n");
    press(&mut w, f7);
    assert!(!w.screens.iter().any(|s| s.kind() == crate::ui::ScreenKind::SubEdit), "F7 did not close the note");
    // PAUSE of 6.x: F1 cancels the macro as before
    let mut w = wp();
    w.keyboard = Some(lacking_f7_f1());
    crate::mac6_vm::run_source(&mut w, "P", "Type(\"a\") PAUSE Type(\"b\")").unwrap();
    crate::pump(&mut w);
    assert!(crate::mac6_vm::is_running(&w) && text(&w) == "a");
    press(&mut w, f1);
    assert!(!crate::mac6_vm::is_running(&w) && text(&w) == "a", "{:?} {:?}", text(&w), w.message);
    // {PAUSE} of 5.1 likewise
    let mut w = wp();
    w.keyboard = Some(lacking_f7_f1());
    crate::wpm::run_body(&mut w, "P", words("a{PAUSE}b"));
    crate::pump(&mut w);
    assert!(crate::wpm::is_running(&w) && text(&w) == "a");
    press(&mut w, f1);
    assert!(!crate::wpm::is_running(&w), "{:?} {:?}", text(&w), w.message);
    assert!(!text(&w).contains('b'));
    // Help (F3 on this keyboard): F7 says the keyboard gives it no action; the list of the keys too
    let mut w = wp();
    w.keyboard = Some(lacking_f7_f1());
    press(&mut w, k(K::F(3), NONE));
    assert!(w.screens.last().is_some_and(|s| s.kind() == crate::ui::ScreenKind::Help));
    w.message = None;
    press(&mut w, f7);
    assert!(w.message.as_deref().is_some_and(|m| m.contains("F7") && m.contains("MINE.WPK") && m.contains("no action")), "{:?}", w.message);
    assert!(w.screens.last().is_some_and(|s| s.kind() == crate::ui::ScreenKind::Help), "F7 left Help");
    assert!(crate::help_topics::resolve(&w, f7).is_some_and(|t| t.contains("No action")));
    // on the editing screen: the note, and F7 still does Exit
    let mut w = wp();
    w.keyboard = Some(lacking_f7_f1());
    press(&mut w, f7);
    assert!(w.has_screens(), "F7 did not exit: {:?}", w.message);
}

/// `/m-NAME`: a name with a folder in it is a file; startup.txt may put a
/// name with spaces in quotation marks; other words of startup.txt are left out.
#[test]
fn the_start_macro_switch_is_read() {
    assert_eq!(crate::macro_switch("/m-GREET"), Some("GREET".into()));
    assert_eq!(crate::macro_switch("/M-greet.wpm"), Some("greet.wpm".into()));
    assert_eq!(crate::macro_switch("/m-dir/doc.txt"), None);
    assert_eq!(crate::macro_switch("/m-dir\\doc.txt"), None);
    assert_eq!(crate::macro_switch("/m-"), None);
    assert_eq!(crate::macro_switch("/mnt/f/x.wp"), None);
    assert_eq!(crate::macro_switch("doc.wp"), None);
    let t = "# a remark /m-NO\n/ss=43,80 /m-\"MY MACRO\"\n\"/m-OTHER ONE\" doc.txt --like=62\n/m-dir/x.txt";
    assert_eq!(crate::startup_switches(t), vec!["/ss=43,80", "/m-MY MACRO", "/m-OTHER ONE", "--like=62"]);
    assert_eq!(crate::macro_switch(&crate::startup_switches("/m-\"MY MACRO\"")[0]), Some("MY MACRO".into()));
    // (a quotation mark left open ends with the line)
    assert_eq!(crate::startup_switches("/m-\"OPEN END \n/ss=50"), vec!["/m-OPEN END", "/ss=50"]);
}

/// A recovery copy (a crash) and a start macro: the macro's keys never
/// answer the question; it plays once the question is answered (No), and
/// a recovered document (Yes) is not given to it.  The copy is never
/// removed by the macro.  For a keystroke macro of 5.1 and a macro of 6.x.
#[test]
fn a_start_macro_never_answers_the_recovery_question() {
    let _g = crate::history::safety_tests::serial();
    let dir = std::env::temp_dir().join(format!("bsw_kbd210s_{}_{:?}", std::process::id(), std::thread::current().id()).replace(['(', ')'], ""));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("NOTE51.WPM"), crate::wpm::encode_wpm("note", &words("note for today"))).unwrap();
    std::fs::write(dir.join("NOTE6.WPM"), "Type(\"note for today\")").unwrap();
    for (name, answer) in [("NOTE51", 'n'), ("NOTE6", 'n'), ("NOTE51", 'y'), ("NOTE6", 'y')] {
        let mut d = crate::doc::Document::from_text("before the crash");
        d.id = crate::doc::new_doc_id();
        let crashed = crate::history::recovery_dir().join(format!("crashed-{}", d.id));
        std::fs::create_dir_all(&crashed).unwrap();
        std::fs::write(crashed.join("owner.lock"), "").unwrap();
        let copy = crashed.join("doc1-z.bsw");
        std::fs::write(&copy, crate::history::safety_tests::snapshot(&d, "")).unwrap();
        let mut w = wp();
        w.macro_dirs = vec![dir.clone()];
        w.offer_recoveries();
        crate::queue_start_macro(&w, Some(name.into()));
        for _ in 0..3 {
            crate::pump(&mut w);
        }
        assert!(w.has_screens(), "{name}: the question is gone");
        assert!(copy.exists(), "{name}: the copy was removed");
        assert!(w.docs.iter().all(|e| e.doc.plain_text(0, e.doc.len()).is_empty()), "{name}: the macro typed");
        assert!(!crate::wpm::is_running(&w) && !crate::mac6_vm::is_running(&w), "{name}: the macro runs");
        // the user answers (every copy left by other tests too)
        while w.has_screens() {
            press(&mut w, k(K::Char(answer), NONE));
        }
        crate::pump(&mut w);
        if answer == 'n' {
            assert_eq!(text(&w), "note for today", "{name}: {:?}", w.message);
        } else {
            assert!(w.docs.iter().any(|e| e.doc.id == d.id && e.doc.plain_text(0, e.doc.len()) == "before the crash"), "{name}");
            assert!(w.docs.iter().all(|e| !e.doc.plain_text(0, e.doc.len()).contains("note")), "{name}: played into the recovered text");
            assert!(w.message.as_deref().is_some_and(|m| m.contains(name) && m.contains("not played")), "{name}: {:?}", w.message);
        }
        let _ = std::fs::remove_dir_all(&crashed);
    }
    crate::queue_start_macro(&wp(), None);
    let _ = std::fs::remove_dir_all(&dir);
}

/// No question at the start: the macro plays at once, the keys of a test
/// script follow it (none lost), and a missing macro says so.
#[test]
fn a_start_macro_plays_before_the_first_key() {
    let dir = std::env::temp_dir().join(format!("bsw_kbd210g_{}_{:?}", std::process::id(), std::thread::current().id()).replace(['(', ')'], ""));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("GREET.WPM"), crate::wpm::encode_wpm("greet", &words("hello"))).unwrap();
    let mut w = wp();
    w.macro_dirs = vec![dir.clone()];
    crate::queue_start_macro(&w, Some("GREET".into()));
    crate::pump(&mut w);
    typed(&mut w, "abc");
    assert_eq!(text(&w), "helloabc");
    let mut w = wp();
    w.macro_dirs = vec![dir.clone()];
    crate::queue_start_macro(&w, Some("NOPE".into()));
    crate::pump(&mut w);
    assert!(w.message.as_deref().is_some_and(|m| m.contains("NOPE.WPM")), "{:?}", w.message);
    let _ = std::fs::remove_dir_all(&dir);
}
