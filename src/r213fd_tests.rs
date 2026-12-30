//! Round 2.0.13, fixes after the second review: a save that fails loses no
//! text (Condense Master Document, Exit), the name asked for again in 5.1,
//! Move/Rename onto the name of a file that is there.

use crate::doc::{Code, Document, El, Mark};
use crate::grid::Grid;
use crate::keys::{Func as F, Input};
use crate::ui::Wp;
use std::path::{Path, PathBuf};

/// A folder and settings of the test's own.
struct Own(PathBuf);

impl Own {
    fn new(name: &str) -> Own {
        let d = std::env::temp_dir().join(format!("bsw51_r213fd_{name}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("work")).unwrap();
        crate::settings::TEST_DIR.with(|t| *t.borrow_mut() = Some(d.join("config")));
        crate::mac6c::sandbox::set(&d.join("work"));
        Own(d)
    }
    fn wp(&self, six: bool) -> Wp {
        crate::dlg::set(six);
        let mut wp = Wp::new(80, 25);
        wp.settings.interface = if six { "62" } else { "51" }.into();
        wp.cwd = self.0.join("work");
        wp
    }
    fn file(&self, name: &str) -> PathBuf {
        self.0.join("work").join(name)
    }
}

impl Drop for Own {
    fn drop(&mut self) {
        for e in std::fs::read_dir(self.0.join("work")).into_iter().flatten().flatten() {
            set_read_only(&e.path(), false);
        }
        crate::settings::TEST_DIR.with(|t| *t.borrow_mut() = None);
        crate::dlg::set(false);
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn set_read_only(p: &Path, on: bool) {
    if let Ok(m) = std::fs::metadata(p) {
        let mut m = m.permissions();
        m.set_readonly(on);
        let _ = std::fs::set_permissions(p, m);
    }
}

fn lines(wp: &Wp) -> Vec<String> {
    let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
    wp.draw(&mut g);
    g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect()
}

fn bottom(wp: &Wp) -> String {
    lines(wp).pop().unwrap()
}

fn f(wp: &mut Wp, k: F) {
    wp.input(Input::Func(k));
}

fn keys(wp: &mut Wp, s: &str) {
    for c in s.chars() {
        wp.input(if c == '\n' { Input::Func(F::Enter) } else { Input::Char(c) });
    }
}

fn text(wp: &Wp) -> String {
    let d = &wp.ed_ref().doc;
    d.plain_text(0, d.len())
}

fn disk(p: &Path) -> String {
    let d = crate::fileio::load(p).unwrap();
    d.plain_text(0, d.len())
}

// ------------------------------------------------------------- condense

/// Subdocuments `a` (its file read-only) and `b`, both expanded in the
/// master with new text.
fn master(o: &Own, a: &str, b: &str) -> Wp {
    let mut els = Document::from_text("Master.\n").els;
    for (n, t) in [(a, "NEW A\n"), (b, "NEW B\n")] {
        crate::fileio::save(&o.file(n), &Document::from_text("old\n")).unwrap();
        els.push(El::Code(Code::Mark(Mark::SubdocStart(n.into()))));
        els.extend(Document::from_text(t).els);
        els.push(El::Code(Code::Mark(Mark::SubdocEnd(n.into()))));
    }
    els.extend(Document::from_text("End.").els);
    set_read_only(&o.file(a), true);
    let mut wp = o.wp(false);
    wp.ed().set_els(els);
    wp.after_edit();
    wp
}

#[test]
fn a_subdocument_that_cannot_be_saved_stays_expanded() {
    let o = Own::new("condense");
    for mac in [false, true] {
        let (a, b) = (format!("a{mac}.docx"), format!("b{mac}.docx"));
        let mut wp = master(&o, &a, &b);
        let was = wp.ed_ref().doc.els.clone();
        if mac {
            crate::mac6_vm::run_source(&mut wp, "TEST", "MasterDocCondense(;1)").unwrap();
            crate::mac6_tests::pump(&mut wp);
        } else {
            f(&mut wp, F::MarkText);
            keys(&mut wp, "64y");
        }
        let els = &wp.ed_ref().doc.els;
        let has = |m: Mark| els.contains(&El::Code(Code::Mark(m)));
        assert!(text(&wp).contains("NEW A") && has(Mark::SubdocStart(a.clone())) && has(Mark::SubdocEnd(a.clone())), "{mac}: {}", text(&wp));
        assert!(!text(&wp).contains("NEW B") && has(Mark::Subdoc(b.clone())), "{mac}: {}", text(&wp));
        assert!(wp.message.as_deref().is_some_and(|m| m.starts_with("ERROR") && m.contains(&a) && !m.contains(&b)), "{:?}", wp.message);
        assert!(disk(&o.file(&a)).starts_with("old") && disk(&o.file(&b)).starts_with("NEW B"));
        // one Undo: all expanded again
        assert!(wp.ed().undo());
        assert_eq!(wp.ed_ref().doc.els, was, "{mac}");
    }
}

// ---------------------------------------------------- the name again, 5.1

/// `hello` saved as `name`, `!` typed after it, the file then read-only.
fn changed(o: &Own, name: &str) -> (Wp, PathBuf) {
    let p = o.file(name);
    let mut wp = o.wp(false);
    keys(&mut wp, "hello");
    wp.do_save(&p);
    keys(&mut wp, "!");
    set_read_only(&p, true);
    (wp, p)
}

/// As the real 5.1 (measured): the error, then the prompt with the name.
#[test]
fn a_refused_save_asks_for_the_name_again_in_5_1() {
    let o = Own::new("again");
    for (k, (start, habit)) in [("", "y"), ("y", "yn")].into_iter().enumerate() {
        let (mut wp, p) = changed(&o, &format!("ro{k}.docx"));
        f(&mut wp, if start.is_empty() { F::Save } else { F::Exit });
        keys(&mut wp, start);
        keys(&mut wp, "\n");
        assert!(bottom(&wp).starts_with("ERROR: File creation error"), "{}", bottom(&wp));
        // what the hand types on goes into the prompt
        keys(&mut wp, habit);
        assert_eq!(bottom(&wp), format!("Document to be saved: {habit}"));
        assert_eq!(text(&wp), "hello!");
        f(&mut wp, F::Cancel);
        assert!(!wp.has_screens() && !wp.quit && wp.ed_ref().modified);
        assert_eq!((text(&wp).as_str(), disk(&p).as_str()), ("hello!", "hello"));
    }
    // the name is the one refused, also when it is not the document's own;
    // the error goes by itself too
    let (_, p) = changed(&o, "other.docx");
    let mut wp = o.wp(false);
    keys(&mut wp, "text");
    f(&mut wp, F::Save);
    keys(&mut wp, "other.docx\n");
    assert!(bottom(&wp).starts_with("ERROR"), "{}", bottom(&wp));
    assert!(wp.expire_message(std::time::Instant::now() + std::time::Duration::from_secs(20)));
    assert!(bottom(&wp).starts_with("Document to be saved: ") && bottom(&wp).ends_with("other.docx"), "{}", bottom(&wp));
    // Enter tries again; another name saves
    keys(&mut wp, "\n");
    assert!(bottom(&wp).starts_with("ERROR"), "{}", bottom(&wp));
    keys(&mut wp, "good.docx\n");
    assert!(!wp.has_screens() && !wp.ed_ref().modified, "{}", bottom(&wp));
    assert_eq!((disk(&o.file("good.docx")).as_str(), disk(&p).as_str()), ("text", "hello"));
}

/// Exit after a save that failed for another reason (no such folder): the
/// question that empties the screen does not come, the text stays.
#[test]
fn exit_does_not_go_on_after_a_failed_save() {
    let o = Own::new("exit");
    let bad = o.file("nodir").join("x.docx").display().to_string();
    let mut wp = o.wp(false);
    keys(&mut wp, "hello");
    f(&mut wp, F::Exit);
    keys(&mut wp, &format!("y{bad}\n"));
    assert!(bottom(&wp).starts_with("ERROR: Can't save file"), "{}", bottom(&wp));
    keys(&mut wp, "n");
    assert_eq!(bottom(&wp), "Document to be saved: n");
    f(&mut wp, F::Cancel);
    assert_eq!(text(&wp), "hello");
    // 6.2: the box Save Document, its own format, and a copy in another one
    for copy in [false, true] {
        let mut wp = o.wp(true);
        keys(&mut wp, "hello");
        f(&mut wp, F::Exit);
        keys(&mut wp, "y");
        if copy {
            // (Format: WordPerfect 5.1, under a name of no format)
            f(&mut wp, F::AltLetter('r'));
            f(&mut wp, F::Home);
            f(&mut wp, F::Down);
            f(&mut wp, F::Enter);
        }
        keys(&mut wp, &if copy { bad.replace("x.docx", "x.dat") } else { bad.clone() });
        keys(&mut wp, "\n");
        assert!(wp.message.as_deref().is_some_and(|m| m.starts_with("ERROR: Can't save file")), "{copy}: {:?}\n{}", wp.message, lines(&wp).join("\n"));
        assert!(!wp.has_screens() && text(&wp) == "hello" && wp.ed_ref().modified, "{copy}: {}", lines(&wp).join("\n"));
    }
}

// --------------------------------------------------------- move, rename

/// List Files of a folder `list` that is not the default one, the cursor on
/// `one.txt`, Move/Rename to `to` (the box of 6.2 or the prompt of 5.1).
fn rename(o: &Own, six: bool, to: &str) -> Wp {
    let d = o.file("list");
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("sub")).unwrap();
    for (n, t) in [("one.txt", "first"), ("two.txt", "second"), ("sub/one.txt", "inner")] {
        std::fs::write(d.join(n), t).unwrap();
    }
    let mut wp = o.wp(six);
    wp.push(Box::new(crate::filelist::FileList::open(d, "*.*".into())));
    while wp.last_list.as_ref().map(|l| l.2.as_str()) != Some("one.txt") {
        f(&mut wp, F::Down);
    }
    keys(&mut wp, if six { "5" } else { "3" });
    keys(&mut wp, to);
    keys(&mut wp, "\n");
    wp
}

/// As `rename`, but 8 Copy (4 in 6.2) of `one.txt`, or of `one.txt` and
/// `two.txt` marked (`sub` then has both names).
fn copy(o: &Own, six: bool, marked: bool, to: &str) -> Wp {
    let mut wp = rename(o, six, "");
    std::fs::write(o.file("list/sub/two.txt"), "inner2").unwrap();
    if marked {
        // (the mark moves the cursor on)
        keys(&mut wp, "**");
    }
    keys(&mut wp, if six { "4" } else { "8" });
    if marked {
        // ("Copy marked files?")
        keys(&mut wp, "y");
    }
    keys(&mut wp, to);
    keys(&mut wp, "\n");
    wp
}

/// Measured on the real 5.1: Copy asks for each file that is there; No
/// leaves that one out, Cancel ends it; a file is not copied onto itself.
#[test]
fn copy_asks_before_it_replaces() {
    let o = Own::new("copy");
    let at = |n: &str| std::fs::read_to_string(o.file("list").join(n)).unwrap_or_default();
    let show = |wp: &Wp| lines(wp).join("\n");
    for six in [false, true] {
        for (k, after) in [("n", "second"), ("\n", "second"), ("y", "first")] {
            let mut wp = copy(&o, six, false, "two.txt");
            assert!(show(&wp).contains("Replace ") && show(&wp).contains("two.txt?"), "{six}: {}", show(&wp));
            assert_eq!(at("two.txt"), "second");
            keys(&mut wp, k);
            assert_eq!((at("one.txt").as_str(), at("two.txt").as_str()), ("first", after), "{six} {k}");
            assert!(wp.has_screens() && !show(&wp).contains("Replace "));
        }
        // marked files: a question each
        for (k, one, two) in [("nn", "inner", "inner2"), ("ny", "inner", "second"), ("yn", "first", "inner2"), ("yy", "first", "second"), ("Esc", "inner", "inner2")] {
            let mut wp = copy(&o, six, true, "sub");
            assert!(show(&wp).contains("one.txt?"), "{six} {k}: {}", show(&wp));
            if k == "Esc" {
                f(&mut wp, F::Cancel);
            } else {
                keys(&mut wp, &k[..1]);
                assert!(show(&wp).contains("two.txt?"), "{six} {k}: {}", show(&wp));
                keys(&mut wp, &k[1..]);
            }
            assert_eq!((at("sub/one.txt").as_str(), at("sub/two.txt").as_str()), (one, two), "{six} {k}");
            assert!(wp.has_screens() && !show(&wp).contains("Replace "));
        }
        // onto itself; a new name: in the directory listed, no question
        let wp = copy(&o, six, false, "one.txt");
        assert!(show(&wp).contains("ERROR: File can't be copied onto itself") && at("one.txt") == "first", "{}", show(&wp));
        let wp = copy(&o, six, false, "new.txt");
        assert!(at("new.txt") == "first" && !o.file("new.txt").exists() && !show(&wp).contains("Replace "));
    }
}

/// Measured on the real 5.1 and 6.2: a name alone is one in the directory
/// listed; "Replace …? No (Yes)" when there is a file of that name.
#[test]
fn move_rename_asks_before_it_replaces() {
    let o = Own::new("rename");
    let at = |n: &str| std::fs::read_to_string(o.file("list").join(n)).unwrap_or_default();
    for six in [false, true] {
        let all = || (at("one.txt"), at("two.txt"), at("sub/one.txt"));
        let same = ("first".to_string(), "second".to_string(), "inner".to_string());
        for (to, name) in [("two.txt", "two.txt"), ("sub", "one.txt")] {
            // No, Enter (No) and Cancel: back to the list, all as it was
            for k in ["n", "\n", "Esc"] {
                let mut wp = rename(&o, six, to);
                let s = lines(&wp).join("\n");
                assert!(s.contains("Replace ") && s.contains(&format!("{name}?")), "{six} {to}: {s}");
                assert_eq!(all(), same);
                if k == "Esc" { f(&mut wp, F::Cancel) } else { keys(&mut wp, k) }
                assert_eq!(all(), same, "{six} {to} {k}");
                let s = lines(&wp).join("\n");
                assert!(wp.has_screens() && !s.contains("Replace ") && s.to_lowercase().contains("one"), "{six} {to} {k}: {s}");
            }
        }
        // Yes
        let mut wp = rename(&o, six, "two.txt");
        keys(&mut wp, "y");
        assert_eq!(all(), (String::new(), "first".into(), "inner".into()), "{six}");
        // a new name: in the directory listed, without a question
        let wp = rename(&o, six, "new.txt");
        assert_eq!((at("new.txt").as_str(), o.file("new.txt").exists()), ("first", false));
        assert!(!lines(&wp).join("\n").contains("Replace "));
        // its own name: nothing; in capitals: no question where that is the same file
        let wp = rename(&o, six, "");
        assert!(all() == same && wp.message.is_none() && !lines(&wp).join("\n").contains("Replace "));
        let wp = rename(&o, six, "ONE.TXT");
        assert!(!lines(&wp).join("\n").contains("Replace "));
        assert!(std::fs::read_dir(o.file("list")).unwrap().flatten().any(|e| e.file_name() == "ONE.TXT"));
        // the default directory's file of that name is not touched
        std::fs::write(o.file("two.txt"), "elsewhere").unwrap();
        let mut wp = rename(&o, six, "two.txt");
        keys(&mut wp, "y");
        assert_eq!(std::fs::read_to_string(o.file("two.txt")).unwrap(), "elsewhere");
    }
}
