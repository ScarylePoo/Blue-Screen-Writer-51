//! Tests of the 6.x macro interpreter: the language (what each test
//! expects was typed by the real 6.2 for the same macro where the module
//! text of `mac6.rs` says so), the user interaction through scripted
//! keys, and the two interfaces.

use crate::doc::{Code, El};
use crate::keys::{Func, Input};
use crate::mac6_vm::*;
use crate::ui::Wp;

pub fn wp() -> Wp {
    Wp::new(80, 25)
}

/// Run until the macro ends or waits for the user.
pub fn pump(wp: &mut Wp) {
    for _ in 0..2_000_000 {
        if !step(wp) {
            match next_deadline(wp) {
                Some(t) => std::thread::sleep(t.saturating_duration_since(std::time::Instant::now())),
                None => break,
            }
        }
    }
}

pub fn start(wp: &mut Wp, src: &str) {
    if let Err(e) = run_source(wp, "TEST", src) {
        panic!("{e:?}");
    }
    pump(wp);
}

/// A key as the user presses it (the macro first, then the program).
pub fn press(wp: &mut Wp, i: Input) {
    if !feed_key(wp, &i) {
        wp.input(i);
    }
    pump(wp);
}

pub fn keys(wp: &mut Wp, s: &str) {
    for c in s.chars() {
        press(wp, if c == '\n' { Input::Func(Func::Enter) } else { Input::Char(c) });
    }
}

/// The document as text: characters, `\n` for [HRt], other codes in brackets.
pub fn text(wp: &Wp) -> String {
    wp.ed_ref()
        .doc
        .els
        .iter()
        .map(|e| match e {
            El::Ch(c) => c.to_string(),
            El::Code(Code::HRt) => "\n".into(),
            El::Code(c) => crate::reveal::code_text(c),
        })
        .collect()
}

/// Run a macro that needs no user and give the document's text.
pub fn run(src: &str) -> String {
    let mut w = wp();
    start(&mut w, src);
    assert!(!is_running(&w), "the macro still runs: {:?}", w.message);
    if let Some(e) = last_error(&w) {
        panic!("macro error: {e}");
    }
    text(&w)
}

#[test]
fn types_text_and_hard_returns() {
    assert_eq!(run("Type(\"Hello\") HardReturn\nType(\"a\"+3) HRt Type(1.5\")"), "Hello\na3\n1.5\"");
}

/// The lines the real 6.2 typed for these expressions (test-out/mac6/t1.src, t2.src).
#[test]
fn expressions_as_the_real_program_gives_them() {
    let cases: &[(&str, &str)] = &[
        ("3+4*2", "11"),
        ("7/2", "3.5"),
        ("7 DIV 2", "3"),
        ("7 % 2", "1"),
        ("\"a\"+\"b\"", "ab"),
        ("\"5\"+3", "8"),
        ("1=1", "1"),
        ("1=2", "0"),
        ("12p", "0.167\""),
        ("2c", "0.788\""),
        ("-3", "-3"),
        ("NOT 0", "1"),
        ("1/3", "0.33333333"),
        ("\"abc\"=\"ABC\"", "0"),
        ("STRLEN(\"hello\")", "5"),
        ("SUBSTR(\"hello\";2;3)", "ell"),
        ("10000*10000", "100000000"),
        ("5 & 3", "1"),
        ("1 << 4", "16"),
        ("2.5*2", "5"),
        ("\"abc\"<\"abd\"", "1"),
        ("0.1+0.2", "0.3"),
        ("1\"+1", "2\""),
        ("1\"*2", "2"),
        ("2\"/1\"", "2"),
        ("\"3\"=3", "1"),
        ("\"10\"<\"9\"", "1"),
        ("10<\"9\"", "0"),
        ("NUMSTR(3.14159;2)", "3.14"),
        ("NUMSTR(1\")", "1\""),
        ("UNITSTR(1\";Centimeters!)", "2.54c"),
        ("STRNUM(\"12\")", "12"),
        ("STRUNIT(\"15\")", "15\""),
        ("SUBSTR(\"hello\";-3;2)", "ll"),
        ("SUBSTR(\"hello\";2;-1)", "ello"),
        ("STRPOS(\"WordPerfect\";\"Perfect\")", "5"),
        ("CTON(\"A\")", "65"),
        ("TOUPPER(\"abc\")+TOLOWER(\"DEF\")", "ABCdef"),
        ("FRACTION(3/2)", "0.5"),
        ("INTEGER(-3.7)", "-3"),
        ("-7 DIV 2", "-3"),
        ("-7 % 2", "-1"),
        ("2+3*4-1", "13"),
        ("1 OR 0 AND 0", "1"),
        ("NOT 5", "0"),
        ("NOT 1=2", "0"),
        ("NOT 0 + 1", "2"),
        ("7 MOD 4", "3"),
        ("~5", "-6"),
        ("1.23456789012", "1.23456789"),
        ("123456789.5", "123456789.5"),
        ("2/3", "0.66666667"),
        ("1\"/3", "0.33333333"),
        ("3p+1\"", "1.04\""),
        ("1w", "0.001\""),
        ("7.0", "7"),
        ("1=1 AND 2=2", "1"),
        ("STRLEN(12345)", "5"),
        ("5+\"\"", "5"),
    ];
    let src: String = cases.iter().map(|(e, _)| format!("Type({e}) HardReturn\n")).collect();
    let got = run(&src);
    let got: Vec<&str> = got.split('\n').collect();
    for (k, (e, want)) in cases.iter().enumerate() {
        assert_eq!(got[k], *want, "{e}");
    }
}

#[test]
fn variables_and_arrays() {
    // a scalar and an array of one name are two variables; element 0 of a literal is its count
    assert_eq!(run("A:={\"x\";\"y\";\"z\"} Type(A[0]) Type(A[2]) Type(EXISTS(A))"), "3y0");
    assert_eq!(run("x:=\"abc\" x[2]:=\"q\" Type(x+x[2])"), "abcq");
    assert_eq!(run("ASSIGN(n;4) n=n+1 Type(n)"), "5");
    assert_eq!(run("VARERRCHK(Off!) Type(\"[\"+Zz+\"]\") Type(EXISTS(Zz))"), "[]0");
    assert_eq!(run("S1=\"New\" S2=\"Old\" FORNEXT(a;1;2) Type(INDIRECT(\"S\"+a)) ENDFOR"), "NewOld");
    assert_eq!(run("INDIRECT(\"v\"+1):=7 Type(v1)"), "7");
    assert_eq!(run("x:=1 Type(EXISTS(x)) GLOBAL(g) g:=2 Type(EXISTS(g)) PERSIST(p) p:=3 Type(EXISTS(p)) DISCARD(x) Type(EXISTS(x))"), "1230");
}

#[test]
fn an_unassigned_variable_is_an_error() {
    let mut w = wp();
    start(&mut w, "Type(\"a\")\nType(Nothing)\nType(\"b\")");
    assert_eq!(text(&w), "a");
    assert!(last_error(&w).unwrap().contains("NOTHING"), "{:?}", last_error(&w));
    assert!(w.message.as_deref().unwrap().contains("line 2"), "{:?}", w.message);
}

#[test]
fn control_structures() {
    assert_eq!(run("x:=2 IF(x=1) Type(\"one\") ELSE Type(\"other\") ENDIF IF(x=2) Type(\"!\") ENDIF"), "other!");
    assert_eq!(run("x:=0 WHILE(x<3) x:=x+1 Type(x) ENDWHILE"), "123");
    assert_eq!(run("m:=0 REPEAT m:=m+1 UNTIL(m>=3) Type(m)"), "3");
    assert_eq!(run("FOR(i;1;i<4;i+1) Type(i) ENDFOR"), "123");
    assert_eq!(run("FORNEXT(j;5;1;-2) Type(j) ENDFOR Type(j)"), "531-1");
    assert_eq!(run("FORNEXT(j;1;3) Type(j) ENDFOR"), "123");
    assert_eq!(run("FOREACH(k;{\"p\";\"q\"}) Type(k) ENDFOR"), "pq");
    assert_eq!(run("FORNEXT(i;1;9) IF(i=2) NEXT ENDIF IF(i=5) BREAK ENDIF Type(i) ENDFOR"), "134");
    assert_eq!(run("i:=0 WHILE(1) i:=i+1 IF(i<3) NEXT ENDIF BREAK ENDWHILE Type(i)"), "3");
    assert_eq!(run("FORNEXT(a;1;2) FORNEXT(b;1;2) Type(a*10+b) ENDFOR ENDFOR"), "11122122");
}

#[test]
fn switch_has_no_fall_through_unless_continue() {
    let sw = |v: &str, cont: &str| format!("SWITCH({v})\n CASEOF 1: Type(\"one\")\n CASEOF 2;4: Type(\"two\") {cont}\n CASEOF 3: Type(\"three\")\n DEFAULT: Type(\"def\")\nENDSWITCH Type(\".\")");
    assert_eq!(run(&sw("2", "")), "two.");
    assert_eq!(run(&sw("4", "")), "two.");
    assert_eq!(run(&sw("2", "CONTINUE")), "twothree.");
    assert_eq!(run(&sw("9", "")), "def.");
    assert_eq!(run(&sw("\"x\"", "")), "def.");
    assert_eq!(run("SWITCH(\"Y\") CASEOF \"y\": Type(1) CASEOF \"Y\": Type(2) ENDSWITCH"), "2");
}

#[test]
fn labels_go_call_return() {
    assert_eq!(run("CALL(A) Type(\"2\") GO(E)\nLABEL(A) Type(\"1\") RETURN\nLABEL(E) Type(\"3\")"), "123");
    // RETURN at the outer level ends the macro
    assert_eq!(run("Type(\"a\") RETURN Type(\"b\")"), "a");
    assert_eq!(run("Type(\"a\") QUIT Type(\"b\")"), "a");
}

#[test]
fn procedures_and_functions() {
    // locals of the main body are not seen in a function; GLOBAL ones are
    assert_eq!(run("g1:=5 Type(F1(2)) P1(9)\nQUIT\nFUNCTION F1(a) Type(EXISTS(g1)) RETURN(a*2) ENDFUNC\nPROCEDURE P1(a) Type(\"p\"+a) a:=3 ENDPROC"), "04p9");
    assert_eq!(run("GLOBAL(g) g:=5 Show() Type(g)\nPROCEDURE Show() Type(g) g:=6 ENDPROC"), "56");
    // the main body ends where a PROCEDURE or FUNCTION begins (as the real 6.2: "after" is not typed)
    assert_eq!(run("Stars(3) Type(\" \") Type(Twice(21))\nPROCEDURE Stars(n) LOCAL(i) FORNEXT(i;1;n) Type(\"*\") ENDFOR ENDPROC\nFUNCTION Twice(x) RETURN(x*2) ENDFUNC\nType(\"after\")"), "*** 42");
    assert_eq!(run("Type(Fact(5))\nFUNCTION Fact(n) IF(n<=1) RETURN(1) ENDIF RETURN(n*Fact(n-1)) ENDFUNC"), "120");
    assert_eq!(run("Type(Add(Twice(2);Twice(3))+Twice(1))\nFUNCTION Twice(a) RETURN(a*2) ENDFUNC\nFUNCTION Add(a;b) RETURN(a+b) ENDFUNC"), "12");
    assert_eq!(run("x:=1 Bump(&x) Type(x)\nPROCEDURE Bump(&v) v:=v+1 ENDPROC"), "2");
    assert_eq!(run("A:={4;5;6} Type(Sum(A[]))\nFUNCTION Sum(L[]) LOCAL(t;i) t:=0 FORNEXT(i;1;L[0]) t:=t+L[i] ENDFOR RETURN(t) ENDFUNC"), "15");
    // a label inside a procedure, a CALL inside it
    assert_eq!(run("P()\nPROCEDURE P() CALL(In) Type(\"b\") RETURN LABEL(In) Type(\"a\") RETURN ENDPROC Type(\"c\")"), "ab");
}

/// Where the main body of a macro stands beside its procedures, checked on
/// the real 6.2 (each macro compiled and played there): main first, then
/// the procedures, runs whole; procedures first, then main, types nothing
/// (the main body ends at the first PROCEDURE); main, a procedure, more
/// main: the part behind the procedure is not played.
#[test]
fn the_main_body_ends_at_the_first_procedure_as_in_6_2() {
    assert_eq!(run("Type(\"a1\")\nP()\nType(\"a3\")\nPROCEDURE P()\nType(\"a2\")\nENDPROC\n"), "a1a2a3");
    assert_eq!(run("PROCEDURE P()\nType(\"b2\")\nENDPROC\nType(\"b1\")\nP()\nType(\"b3\")\n"), "");
    assert_eq!(run("Type(\"c1\")\nP()\nPROCEDURE P()\nType(\"c2\")\nENDPROC\nType(\"c3\")\nP()\nType(\"c4\")\n"), "c1c2");
}

#[test]
fn handlers() {
    assert_eq!(run("ONERROR(E) Type(\"a\") ASSERT(ErrorCondition!) Type(\"x\")\nLABEL(E) Type(\"b\")"), "ab");
    assert_eq!(run("ONERROR CALL(E) Type(\"a\") ASSERT(ErrorCondition!) Type(\"c\") QUIT\nLABEL(E) Type(\"b\") RETURN"), "abc");
    assert_eq!(run("ONNOTFOUND(N) ASSERT(NotFoundCondition!) Type(\"x\")\nLABEL(N) Type(\"nf\")"), "nf");
    assert_eq!(run("ONCANCEL(C) ASSERT(CancelCondition!) Type(\"x\")\nLABEL(C) Type(\"c\")"), "c");
    assert_eq!(run("ERROR(Off!) ASSERT(ErrorCondition!) Type(\"on\")"), "on");
    assert_eq!(run("NOTFOUND(Off!) ASSERT(NotFoundCondition!) CANCEL(Off!) ASSERT(CancelCondition!) Type(\"on\")"), "on");
    assert_eq!(run("ONERROR CALL(Fix) Type(Bad) Type(\"z\")\nPROCEDURE Fix() Type(\"fixed\") ENDPROC"), "fixedz");
    // an error inside a procedure goes to the handler of the macro
    assert_eq!(run("ONERROR(E) P() Type(\"x\")\nPROCEDURE P() ASSERT(ErrorCondition!) ENDPROC\nLABEL(E) Type(\"caught\")"), "caught");
    // without a handler the macro ends
    let mut w = wp();
    start(&mut w, "Type(\"a\") ASSERT(NotFoundCondition!) Type(\"b\")");
    assert_eq!(text(&w), "a");
    assert!(!is_running(&w));
}

#[test]
fn a_command_without_a_feature_says_so() {
    let mut w = wp();
    start(&mut w, "Type(\"a\")\nFaxFile(\"x\";FaxOnly!;No!;FXFine!)\nType(\"b\")");
    assert_eq!(text(&w), "a");
    assert_eq!(last_error(&w).as_deref(), Some("Macro command FaxFile is not available"));
    // ONERROR takes it, ERROR(Off!) ignores it
    assert_eq!(run("ONERROR(E) GoToMail Type(\"b\")\nLABEL(E) Type(\"e\")"), "e");
    assert_eq!(run("ERROR(Off!) GoToMail Type(\"b\")"), "b");
}

#[test]
fn an_endless_loop_can_be_cancelled() {
    let mut w = wp();
    run_source(&mut w, "LOOP", "x:=0 WHILE(1) x:=x+1 ENDWHILE Type(\"never\")").unwrap();
    for _ in 0..50_000 {
        assert!(step(&mut w));
    }
    assert!(is_running(&w));
    assert!(feed_key(&mut w, &Input::Func(Func::Cancel)));
    assert!(!is_running(&w));
    assert_eq!(text(&w), "");
    // ONCANCEL takes the key; CANCEL(Off!) makes it an ordinary key for LOOK
    let mut w = wp();
    run_source(&mut w, "LOOP", "ONCANCEL(Out) WHILE(1) ENDWHILE\nLABEL(Out) Type(\"out\")").unwrap();
    for _ in 0..1000 {
        step(&mut w);
    }
    press(&mut w, Input::Func(Func::Cancel));
    assert_eq!(text(&w), "out");
}

#[test]
fn getstring_getnumber_getunits() {
    let mut w = wp();
    start(&mut w, "GETSTRING(s;\"Your name\";\"Name\") GETNUMBER(n;\"How many\") GETUNITS(u;\"Margin\") Type(s+\"/\"+n+\"/\"+u)");
    assert!(is_running(&w) && w.has_screens());
    keys(&mut w, "Ann\n");
    keys(&mut w, "12\n");
    keys(&mut w, "2c\n");
    assert_eq!(text(&w), "Ann/12/0.788\"");
    // the length limit, a number that is none, a plain number as a measurement
    let mut w = wp();
    start(&mut w, "GETSTRING(s;\"x\";\"t\";3) GETNUMBER(n) GETUNITS(u) Type(s+\"/\"+n+\"/\"+u)");
    keys(&mut w, "abcdef\nxyz\n1.5\n");
    assert_eq!(text(&w), "abc/0/1.5\"");
    // Cancel in the box is a Cancel condition
    let mut w = wp();
    start(&mut w, "ONCANCEL(C) GETSTRING(s;\"x\") Type(\"got\") QUIT\nLABEL(C) Type(\"cancelled\")");
    press(&mut w, Input::Func(Func::Cancel));
    assert_eq!(text(&w), "cancelled");
}

#[test]
fn menulist_char_look_pause() {
    let mut w = wp();
    start(&mut w, "MENULIST(c;{\"~Letter\";\"~Memo\";\"L~og\"};\"Kind\") Type(c)");
    keys(&mut w, "o");
    assert_eq!(text(&w), "3");
    let mut w = wp();
    start(&mut w, "MENULIST(c;{\"A\";\"B\"}) Type(c)");
    press(&mut w, Input::Func(Func::Down));
    press(&mut w, Input::Func(Func::Enter));
    assert_eq!(text(&w), "2");

    let mut w = wp();
    start(&mut w, "CHAR(k;\"Yes or no? \") Type(NTOC(k)) Type(k)");
    assert_eq!(w.message.as_deref(), Some("Yes or no? "));
    keys(&mut w, "y");
    assert_eq!(text(&w), "y121");

    // PAUSE: the user types until Enter; PAUSEKEY: until that key
    let mut w = wp();
    start(&mut w, "Type(\"Dear \") PAUSE Type(\",\") PAUSEKEY(EndFieldKey) Type(\".\")");
    keys(&mut w, "Ann\n");
    assert_eq!(text(&w), "Dear Ann,");
    keys(&mut w, "x\n");
    press(&mut w, Input::Func(Func::EndField));
    assert_eq!(text(&w), "Dear Ann,x\n.");

    // LOOK takes a key typed while the macro runs, else 0
    let mut w = wp();
    run_source(&mut w, "T", "LOOK(a) WAIT(1) LOOK(b) Type(a) Type(NTOC(b))").unwrap();
    step(&mut w);
    step(&mut w);
    assert!(feed_key(&mut w, &Input::Char('q')));
    pump(&mut w);
    assert_eq!(text(&w), "0q");
}

#[test]
fn dialogs_of_the_macro() {
    let src = "chk:=1 num:=31 name:=\"Bo\"\n\
        DLGCREATE(r;\"Options\")\n\
        DLGCONTROL(CtrlLabel!;;\"Choose\")\n\
        DLGCONTROL(CtrlCheckbox!;chk;\"~Draft\")\n\
        DLGCONTROL(CtrlNumber!;num;\"~Copies\")\n\
        DLGCONTROL(CtrlText!;name;\"~Name\";;;;10)\n\
        DLGCONTROL(CtrlRadiobutton!;ra;\"~Left\")\n\
        DLGCONTROL(CtrlRadiobutton!;rb;\"~Right\")\n\
        DLGEND\n\
        Type(r+\"/\"+chk+\"/\"+num+\"/\"+name+\"/\"+ra+rb)";
    // OK with nothing changed
    let mut w = wp();
    start(&mut w, src);
    assert!(w.has_screens());
    press(&mut w, Input::Func(Func::Exit));
    assert_eq!(text(&w), "0/1/31/Bo/00");
    // by number, by mnemonic, typing into fields
    let mut w = wp();
    start(&mut w, src);
    keys(&mut w, "1"); // the check box (first numbered control) off
    keys(&mut w, "c"); // Copies
    press(&mut w, Input::Func(Func::Backspace));
    keys(&mut w, "5");
    press(&mut w, Input::Func(Func::Tab)); // on to Name
    keys(&mut w, "b");
    press(&mut w, Input::Func(Func::Tab));
    press(&mut w, Input::Func(Func::Tab)); // Right
    keys(&mut w, " ");
    press(&mut w, Input::Func(Func::Exit));
    assert_eq!(text(&w), "0/0/35/Bob/01");
    // Cancel: -1
    let mut w = wp();
    start(&mut w, src);
    press(&mut w, Input::Func(Func::Cancel));
    assert_eq!(text(&w), "-1/1/31/Bo/00");
    // an option and a push button dismiss the dialog with their number
    let pick = "DLGCREATE(r;\"Pick\";DlgNoOK!)\nDLGCONTROL(CtrlOption!;;\"~Insert\")\nDLGCONTROL(CtrlOption!;;\"~Change\")\nDLGCONTROL(CtrlPushbutton!;;\"~Yes\")\nDLGCONTROL(CtrlPushbutton!;;\"~No\";StyCancel!)\nDLGEND Type(r)";
    for (k, want) in [("2", "2"), ("i", "1"), ("y", "3"), ("n", "-1"), ("\n", "1")] {
        let mut w = wp();
        start(&mut w, pick);
        keys(&mut w, k);
        assert_eq!(text(&w), want, "key {k:?}");
    }
    // a list: the array of the control's name; the choice in the scalar
    let mut w = wp();
    start(&mut w, "L:={\"One\";\"Two\";\"Three\"} DLGCREATE(r;\"List\") DLGCONTROL(CtrlList!;L;\"Items\";StyInitial!) DLGEND Type(L)");
    press(&mut w, Input::Func(Func::Down));
    press(&mut w, Input::Func(Func::Down));
    press(&mut w, Input::Func(Func::Exit));
    assert_eq!(text(&w), "3");
}

#[test]
fn a_function_may_show_a_dialog() {
    // the pattern of the shipped library: a FUNCTION that asks
    let src = "IF(Ask(\"Sure?\")) Type(\"yes\") ELSE Type(\"no\") ENDIF\n\
        FUNCTION Ask(q) LOCAL(r)\nDLGCREATE(r;\"Q\";DlgNoOK!+DlgNoCancel!) DLGCONTROL(CtrlLabel!;;q) DLGCONTROL(CtrlPushbutton!;;\"~Yes\") DLGCONTROL(CtrlPushbutton!;;\"~No\";StyCancel!) DLGEND\nIF(r=2) RETURN(1) ENDIF RETURN(0) ENDFUNC";
    let mut w = wp();
    start(&mut w, src);
    keys(&mut w, "y");
    assert_eq!(text(&w), "yes");
    let mut w = wp();
    start(&mut w, src);
    keys(&mut w, "n");
    assert_eq!(text(&w), "no");
}

#[test]
fn prompts_wait_speed() {
    let mut w = wp();
    start(&mut w, "PROMPT(\"Working\") STATUSPROMPT(\"Type the name\") PAUSE STATUSPROMPT(\"\") Type(\"!\")");
    assert_eq!(w.message.as_deref(), Some("Type the name"));
    keys(&mut w, "a\n");
    assert_eq!(text(&w), "a!");
    let t = std::time::Instant::now();
    assert_eq!(run("WAIT(2) Type(\"w\")"), "w");
    assert!(t.elapsed() >= std::time::Duration::from_millis(190));
    assert_eq!(run("SPEED(1) Type(\"a\") Type(\"b\") SPEED(0)"), "ab");
}

#[test]
fn nest_chain_use_and_file_kinds() {
    let dir = std::env::temp_dir().join(format!("bsw51-mac6-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("INNER.WPM"), crate::mac6::encode("PERSIST(shared) shared:=\"in\" Type(\"[inner]\")")).unwrap();
    std::fs::write(dir.join("LAST.WPM"), crate::mac6::encode("Type(\"[last \"+shared+\"]\")")).unwrap();
    std::fs::write(dir.join("LIB.WPM"), crate::mac6::encode("Type(\"never\")\nFUNCTION Twice(a) RETURN(a*2) ENDFUNC")).unwrap();
    std::fs::write(dir.join("OUTER.WPM"), crate::mac6::encode("USE(\"LIB.WPM\")\nCHAIN(\"last\") Type(\"a\") NEST(\"inner\") Type(Twice(4))")).unwrap();
    // a 5.1 keystroke macro: "x", nested from a 6.x one
    std::fs::write(dir.join("OLD.WPM"), crate::wpm::encode_wpm("old", &[b'x' as u16])).unwrap();
    std::fs::write(dir.join("MIX.WPM"), crate::mac6::encode("Type(\"1\") NEST(\"old\") Type(\"2\")")).unwrap();
    let mut w = wp();
    w.macro_dirs = vec![dir.clone()];
    // (played by name, like Alt-F10: the kind is told by the content)
    crate::macros::run_named(&mut w, "outer");
    pump(&mut w);
    assert_eq!(text(&w), "a[inner]8[last in]");
    assert_eq!(w.mac6.as_ref().unwrap().persistent("shared"), Some(crate::mac6::Val::Str("in".into())));
    let mut w = wp();
    w.macro_dirs = vec![dir.clone()];
    crate::macros::run_named(&mut w, "mix");
    for _ in 0..200 {
        crate::pump(&mut w);
    }
    assert_eq!(text(&w), "1x2");
    // a compile error names the line
    std::fs::write(dir.join("BAD.WPM"), crate::mac6::encode("Type(\"a\")\nIF(1)\n")).unwrap();
    crate::macros::run_named(&mut w, "bad");
    assert!(w.message.as_deref().unwrap().contains("line 2"), "{:?}", w.message);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_same_in_both_interfaces() {
    let src = "Type(\"Title\") HardReturn AttributeAppearanceOn(Bold!) Type(\"bold\") AttributeAppearanceOff(Bold!) Type(\" plain\")\n\
        PosDocTop BlockOn(CharMode!) PosLineEnd ConvertCaseUppercase\nGETSTRING(s;\"x\") PosDocBottom Type(s)";
    let mut out = Vec::new();
    for on in [false, true] {
        crate::dlg::set(on);
        let mut w = wp();
        start(&mut w, src);
        keys(&mut w, "end\n");
        out.push(text(&w));
    }
    crate::dlg::set(false);
    assert_eq!(out[0], out[1]);
    assert_eq!(out[0], "TITLE\n[BOLD]bold[bold] plainend");
}

#[test]
fn basic_product_commands() {
    assert_eq!(run("Type(\"one two three\") PosLineBeg PosWordNext DeleteWord Type(\"2 \")"), "one 2 three");
    assert_eq!(run("Type(\"abc\") PosCharPrevious DeleteCharPrevious DeleteCharNext Type(\"x\")"), "ax");
    assert_eq!(run("Type(\"abc\") PosDocTop BlockOn(CharMode!) PosCharNext PosCharNext BlockDelete"), "c");
    assert_eq!(run("Type(\"abc\") PosDocTop BlockOn(CharMode!) PosDocBottom AttributeAppearanceOn(Italics!;Underline!)"), "[UND][ITALC]abc[italc][und]");
    assert_eq!(run("Type(\"a\") Tab Indent Center FlushRight HardSpace HardPageBreak Type(\"b\")"), "a[Tab][→Indent][Center][Flsh Rgt][ ][HPg]b");
    assert_eq!(run("Type(\"ab\") PosDocTop Typeover(On!) Type(\"X\") Typeover(Off!) Type(\"y\")"), "Xyb");
    assert_eq!(run("Type(\"x\") PosDocTop Type(?RightChar+?LeftChar+?BlockActive+?Page+?DocNumber)"), "x011x");
    assert_eq!(run("Type(\"abc def\") PosDocTop PosCharacter(\"c\") Type(\"|\")"), "abc| def");
    assert_eq!(run("FontSize(14) Type(\"big\")"), "[Font:Courier New 14pt]big");
}

/// The text form of a document's elements (as [`text`] gives it).
pub fn els_text(els: &[El]) -> String {
    els.iter()
        .map(|e| match e {
            El::Ch(c) => c.to_string(),
            El::Code(Code::HRt) => "\n".into(),
            El::Code(c) => crate::reveal::code_text(c),
        })
        .collect()
}

/// Development aid: with BSW_MAC6_REAL set, write for every document the
/// real 6.2 saved (test-out/mac6/real/NAME.WPD, made by real.py) what our
/// reader makes of it (NAME.codes) and what our interpreter makes of the
/// same macro (NAME.ours).  The fixtures of the tests come from here.
#[test]
fn dump_real() {
    if std::env::var("BSW_MAC6_REAL").is_err() {
        return;
    }
    let d = std::env::var("BSW_MAC6_DIR").unwrap_or_else(|_| "test-out/mac6/real".into());
    let dir = std::path::Path::new(&d);
    let mut names: Vec<_> = std::fs::read_dir(dir).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "WPD")).collect();
    names.sort();
    let mut report = String::new();
    // both documents as our reader sees them, with the initial format the reader takes from the top
    let norm = |d: &crate::doc::Document| {
        let i = &d.init;
        format!("{{{},{},{},{},{:?},{}}}", i.left, i.right, i.top, i.bottom, i.justify, i.line_spacing) + &els_text(&d.els).replace("[Bookmark:QuickMark]", "")
    };
    for p in names {
        let real_doc = crate::fmt_wp6::read(&std::fs::read(&p).unwrap());
        let real = match &real_doc {
            Ok(d) => els_text(&d.els).replace("[Bookmark:QuickMark]", ""),
            Err(e) => format!("READ ERROR {e}"),
        };
        std::fs::write(p.with_extension("codes"), &real).unwrap();
        // the folder the real program saved into (C:\OUT): a folder of our own
        let out = std::env::temp_dir().join("bsw_mac6_real_out");
        let _ = std::fs::create_dir_all(&out);
        let src = std::fs::read_to_string(p.with_extension("src")).unwrap_or_default().replace("C:\\OUT\\", &format!("{}\\", out.display()));
        let mut w = wp();
        // the ways of 6.2 (Auto Code Placement, results of formulas, Left justification), not its interface
        crate::compat::set_all(&mut w.settings, true);
        crate::compat::set(&mut w.settings, "interface", false);
        crate::compat::load(&w.settings);
        *w.ed() = w.fresh_editor();
        let ours = match run_source(&mut w, "T", &src) {
            Ok(()) => {
                pump(&mut w);
                match last_error(&w) {
                    Some(e) => format!("{} ERROR {e}", text(&w)),
                    None => text(&w),
                }
            }
            Err(e) => format!("COMPILE {e:?}"),
        };
        std::fs::write(p.with_extension("ours"), &ours).unwrap();
        let name = p.file_stem().unwrap().to_string_lossy().into_owned();
        let (rn, on) = match &real_doc {
            Ok(d) if !ours.contains(" ERROR ") => (norm(d), crate::fmt_wp6::read(&crate::fmt_wp6w::write(&w.ed_ref().doc)).map(|d| norm(&d)).unwrap_or_default()),
            _ => (String::new(), "-".into()),
        };
        report.push_str(&format!("{} {name}\n", if real == ours { "same" } else if rn == on { "same*" } else { "DIFF" }));
        if real != ours && rn != on {
            report.push_str(&format!("  real: {real:?}\n  ours: {ours:?}\n"));
            if !on.starts_with('-') {
                report.push_str(&format!("  real*: {rn:?}\n  ours*: {on:?}\n"));
            }
        }
    }
    crate::compat::load(&crate::settings::Settings::default());
    std::fs::write(dir.join("report.txt"), report).unwrap();
    // a macro file of our writer, for the real program to play (test-out/mac6: ENC.WPM)
    let src = "// written by the program's own writer\nx:=3\nFORNEXT(i;1;x)\n  Type(\"Line \"+i) HardReturn\nENDFOR\nIF(x=3) Type(\"\u{e4}\u{f6}\u{fc} done\") ENDIF\n";
    std::fs::write(dir.join("ENC.WPM"), crate::mac6::encode(src)).unwrap();
}

/// What is on the screen, as lines of text.
pub fn screen(w: &Wp) -> String {
    let mut g = crate::grid::Grid::new(w.cols, w.rows, w.theme.normal);
    w.draw(&mut g);
    (0..g.rows).map(|r| (0..g.cols).map(|c| g.cells[r * g.cols + c].ch).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
}

fn temp_dir(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("bsw51-mac6-{tag}-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn source_of_file(p: &std::path::Path) -> String {
    match crate::mac6::kind_of(&std::fs::read(p).unwrap()) {
        crate::mac6::Kind::Wp6(s) => s,
        k => panic!("{k:?}"),
    }
}

/// Ctrl-F10 with "Macros Recorded as: 6.2 commands".
#[test]
fn recording_writes_commands() {
    let dir = temp_dir("rec");
    let mut w = wp();
    w.macro_dirs = vec![dir.clone()];
    crate::compat::set(&mut w.settings, "macros", true);
    crate::compat::load(&w.settings);
    press(&mut w, Input::Func(Func::MacroDefine));
    keys(&mut w, "rec\nmy test\n");
    assert!(crate::mac6_ui::recording(&w));
    keys(&mut w, "Dear ");
    press(&mut w, Input::Func(Func::Bold));
    keys(&mut w, "Ann");
    press(&mut w, Input::Func(Func::Bold));
    keys(&mut w, ",\n");
    press(&mut w, Input::Func(Func::Tab));
    keys(&mut w, "text");
    press(&mut w, Input::Func(Func::Home));
    press(&mut w, Input::Func(Func::Home));
    press(&mut w, Input::Func(Func::Up));
    press(&mut w, Input::Func(Func::Block));
    press(&mut w, Input::Func(Func::WordRight));
    press(&mut w, Input::Func(Func::Underline));
    press(&mut w, Input::Func(Func::Home));
    press(&mut w, Input::Func(Func::Home));
    press(&mut w, Input::Func(Func::Down));
    // through a menu: Font, Appearance, Italic (the code it inserts is what is recorded)
    press(&mut w, Input::Func(Func::Font));
    keys(&mut w, "24");
    keys(&mut w, "it");
    press(&mut w, Input::Func(Func::Center));
    press(&mut w, Input::Func(Func::MacroDefine));
    crate::compat::set(&mut w.settings, "macros", false);
    crate::compat::load(&w.settings);
    assert!(!crate::mac6_ui::recording(&w) && w.recording.is_none());
    let src = source_of_file(&dir.join("REC.WPM"));
    let want = "// my test\nDISPLAY(Off!)\nType(\"Dear \")\nAttributeAppearanceOn(Bold!)\nType(\"Ann\")\nAttributeAppearanceOff(Bold!)\nType(\",\")\nHardReturn\nTab\nType(\"text\")\nPosDocTop\nBlockOn(CharMode!)\nPosWordNext\nAttributeAppearanceOn(Underline!)\nBlockOff\nPosDocBottom\nAttributeAppearanceOn(Italics!)\nType(\"it\")\nCenter\n";
    assert_eq!(src.trim_end(), want.trim_end());
    // played on an empty document it gives the document that was typed
    let typed = text(&w);
    assert_eq!(run(&src), typed);
    // Ctrl-F10 with that name again offers Edit: the text of the macro in the editor
    press(&mut w, Input::Func(Func::MacroDefine));
    keys(&mut w, "rec\n");
    keys(&mut w, "e");
    assert!(text(&w).starts_with("// my test\nDISPLAY(Off!)\nType(\"Dear \")"), "{}", text(&w));
    press(&mut w, Input::Func(Func::Exit));
    assert_eq!(text(&w), typed);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_macro_editor_compiles_and_lists_errors() {
    let dir = temp_dir("edit");
    let p = dir.join("NEW.WPM");
    let mut w = wp();
    w.macro_dirs = vec![dir.clone()];
    keys(&mut w, "my document");
    crate::mac6_ui::edit_file(&mut w, p.clone());
    assert_eq!(text(&w), "");
    keys(&mut w, "Type(\"Hi\")\n");
    // Ctrl-PgUp: the list of commands; typing narrows it, Enter inserts
    press(&mut w, Input::Func(Func::MacroCommands));
    keys(&mut w, "hardr\n");
    assert_eq!(text(&w), "Type(\"Hi\")\nHardReturn");
    // the list shows a parameter that may be left out in brackets; Enter types the plain names
    press(&mut w, Input::Func(Func::MacroCommands));
    keys(&mut w, "filesave");
    let shown = {
        let mut g = crate::grid::Grid::new(w.cols, w.rows, w.theme.normal);
        w.draw(&mut g);
        g.cells.iter().map(|c| c.ch).collect::<String>()
    };
    assert!(shown.contains("FileSave(Filename;[File Format])"), "{shown}");
    keys(&mut w, "\n");
    assert_eq!(text(&w), "Type(\"Hi\")\nHardReturnFileSave(Filename;File Format)");
    for _ in 0.."FileSave(Filename;File Format)".len() {
        press(&mut w, Input::Func(Func::Backspace));
    }
    press(&mut w, Input::Func(Func::Exit));
    assert_eq!(text(&w), "my document");
    assert!(w.message.as_deref().unwrap().contains("NEW.WPM saved"), "{:?}", w.message);
    assert_eq!(source_of_file(&p).trim_end(), "Type(\"Hi\")\nHardReturn");
    // a mistake: the list of errors with the line; Edit goes back to that line
    crate::mac6_ui::edit_file(&mut w, p.clone());
    press(&mut w, Input::Func(Func::Home));
    press(&mut w, Input::Func(Func::Home));
    press(&mut w, Input::Func(Func::Down));
    keys(&mut w, "\nIF(1)");
    press(&mut w, Input::Func(Func::Exit));
    assert!(w.has_screens());
    let screen = screen(&w);
    assert!(screen.contains("Line 3: IF without ENDIF"), "{screen}");
    keys(&mut w, "1");
    press(&mut w, Input::Func(Func::End));
    keys(&mut w, " ENDIF");
    assert_eq!(text(&w), "Type(\"Hi\")\nHardReturn\nIF(1) ENDIF");
    press(&mut w, Input::Func(Func::Exit));
    assert!(!w.has_screens());
    assert_eq!(source_of_file(&p).trim_end(), "Type(\"Hi\")\nHardReturn\nIF(1) ENDIF");
    // "Save as it is" keeps a text that does not compile; playing it names the line
    crate::mac6_ui::edit_file(&mut w, p.clone());
    keys(&mut w, "WHILE(1)\n");
    press(&mut w, Input::Func(Func::Exit));
    keys(&mut w, "2");
    assert!(source_of_file(&p).starts_with("WHILE(1)"));
    crate::macros::run_named(&mut w, "new");
    assert!(w.message.as_deref().unwrap().contains("line 1"), "{:?}", w.message);
    let _ = std::fs::remove_dir_all(&dir);
}

/// Coverage in numbers; with BSW_MAC6_REAL set the names without a
/// handler are written to test-out/mac6/coverage.txt.
#[test]
fn coverage_is_counted() {
    let (all, product, done, vars, vdone) = crate::mac6c::coverage();
    println!("commands {all}: product {product}, with a handler {done}; system variables {vars}, available {vdone}");
    assert!(all > 1400 && product > 1300 && done >= 120 && vars > 300 && vdone >= 15);
    if std::env::var("BSW_MAC6_REAL").is_ok() {
        let mut out = format!("commands {all}: product {product}, with a handler {done}; system variables {vars}, available {vdone}\n");
        for c in crate::mac6_table::CMDS.iter().filter(|c| c.name.chars().any(|ch| ch.is_lowercase())) {
            let mark = if crate::mac6c::is_noop(c.name) { "0" } else if crate::mac6c::has(c.name) || c.name == "Error" { "+" } else { "-" };
            out.push_str(&format!("{mark} {}\n", c.name));
        }
        for v in crate::mac6_table::SYSVARS {
            out.push_str(&format!("{} ?{v}\n", if crate::mac6c::sysvar(&v.to_lowercase()).is_some() { "+" } else { "-" }));
        }
        std::fs::write("test-out/mac6/coverage.txt", out).unwrap();
    }
}

/// The macros shipped with 6.2 that have their source are played: each
/// runs until it ends or shows a dialog; every dialog is cancelled.  None
/// may hang; the outcome of each is printed (`--nocapture`).
#[test]
fn shipped_macros_play() {
    let dir = std::path::Path::new("test-out/wp62/run5/c/WP62/MACROS");
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    let mut names: Vec<_> = rd.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("wpm"))).collect();
    names.sort();
    let (mut clean, mut total) = (Vec::new(), 0);
    for p in names {
        if !matches!(crate::mac6::kind_of(&std::fs::read(&p).unwrap()), crate::mac6::Kind::Wp6(_)) {
            continue;
        }
        total += 1;
        let name = p.file_stem().unwrap().to_string_lossy().into_owned();
        let mut w = wp();
        w.macro_dirs = vec![dir.to_path_buf()];
        keys(&mut w, "Some text to work on.\nA second paragraph.");
        run_file(&mut w, &p);
        pump(&mut w);
        let mut dialogs = 0;
        while is_running(&w) && dialogs < 40 {
            dialogs += 1;
            press(&mut w, Input::Func(Func::Cancel));
        }
        assert!(!is_running(&w), "{name} does not end");
        let outcome = last_error(&w).unwrap_or_else(|| "ran to its end".into());
        println!("SHIPPED {name}: {dialogs} dialog(s) cancelled; {outcome}");
        if last_error(&w).is_none() {
            clean.push(name);
        }
    }
    println!("SHIPPED {} of {total} without an error: {clean:?}", clean.len());
    assert!(total == 0 || clean.iter().any(|n| n == "EXITALL"), "{clean:?}");
}

fn shown(wp: &Wp) -> (crate::grid::Grid, Vec<String>) {
    let mut g = crate::grid::Grid::new(80, 25, wp.theme.normal);
    wp.draw(&mut g);
    let t = (0..25).map(|r| (0..80).map(|c| g.get(c, r).unwrap().ch).collect::<String>().trim_end().to_string()).collect();
    (g, t)
}

#[test]
fn typographic_quotation_marks_delimit_a_text() {
    assert_eq!(run("Type(\u{201c}ab\u{201d}) Type(\"c\u{201d}d\")"), "abc\u{201d}d");
}

#[test]
fn show_commands_paint_the_screen() {
    let mut w = wp();
    keys(&mut w, "document");
    start(&mut w, "SHOWCODE(ClrScreen!) SHOWPOSITION(5;2) SHOWATTRON(Bold!) SHOWTEXT(\u{201c}C\u{201d}) SHOWATTROFF(Bold!) SHOWTEXT(\" = Count\";2) SHOWPOSITION(1;4;\"x\") SHOWCODE(ReverseOn!) SHOWTEXT(\"R\") CHAR(k;\"Key:\") SHOWCODE(RestoreScreen!) Type(NTOC(k))");
    let (g, t) = shown(&w);
    assert!(is_running(&w));
    assert_eq!((t[2].as_str(), t[4].as_str(), t[24].as_str()), ("     C = Count = Count", " xR", "Key:"), "{t:#?}");
    assert!(t[0].is_empty() && !t.iter().any(|l| l.contains("document") || l.contains("Doc 1")), "{t:#?}");
    let mut a = crate::doc::AttrSet::default();
    a.set(crate::doc::Attr::Bold, true);
    let (bold, normal) = (w.theme.for_attrs(a), w.theme.normal);
    let at = |x, y| g.get(x, y).map(|c| (c.fg, c.bg)).unwrap();
    assert_eq!((at(5, 2), at(6, 2), at(2, 4)), ((bold.fg, bold.bg), (normal.fg, normal.bg), (normal.bg, normal.fg)));
    // the key ends it: the document is back
    keys(&mut w, "z");
    let (_, t) = shown(&w);
    assert!(!is_running(&w) && text(&w) == "documentz" && t.iter().any(|l| l.contains("documentz")) && t[24].contains("Doc 1"), "{t:#?}");
    // without a place, a text stands on the bottom line and the document stays
    start(&mut w, "SHOWTEXT(\"Working\") CHAR(k)");
    let (_, t) = shown(&w);
    assert!(t[24].starts_with("Working") && t.iter().any(|l| l.contains("documentz")), "{t:#?}");
}

#[test]
fn a_loop_of_look_waits_for_its_key() {
    // blank the screen until Enter: NTOC makes a character of the Enter key too
    fn some(w: &mut Wp) {
        for _ in 0..400 {
            if !step(w) {
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
        }
    }
    let mut w = wp();
    keys(&mut w, "document");
    run_source(&mut w, "T", "VARERRCHK(Off!) DISCARD(key) SHOWCODE(ClrScreen!) WHILE(\"\"+key<>\"\"+NTOC(-8182)) LOOK(key) IF(key) ASSIGN(key; NTOC(key)) ELSE DISCARD(key) ENDIF ENDWHILE DisplayRewrite").unwrap();
    some(&mut w);
    assert!(is_running(&w) && shown(&w).1.iter().all(|l| l.is_empty()));
    assert!(feed_key(&mut w, &Input::Char('x')));
    some(&mut w);
    assert!(is_running(&w) && text(&w) == "document");
    assert!(feed_key(&mut w, &Input::Func(Func::Enter)));
    some(&mut w);
    assert!(!is_running(&w) && text(&w) == "document" && shown(&w).1[0].contains("document"));
    assert_eq!(run("Type(CTON(NTOC(-8182))) Type(STRLEN(NTOC(-8182)))"), "-81821");
}

#[test]
fn a_nested_macro_that_is_missing_ends_the_macro() {
    let mut w = wp();
    start(&mut w, "LABEL(Top) Type(\"a\") ONERROR(Top) NEST(\"NOSUCH77\") Type(\"b\")");
    assert!(!is_running(&w) && text(&w) == "a" && last_error(&w).is_some_and(|e| e.contains("NOSUCH77")), "{:?}", last_error(&w));
}

/// The focus (forum): in the box of GETSTRING Tab goes from the field to
/// OK and Cancel, Enter presses them; the list of compiler errors moves
/// with Tab and the arrows too.
#[test]
fn tab_moves_the_focus_in_the_macro_boxes() {
    let bg = |w: &Wp, s: &str| {
        let (g, t) = shown(w);
        let (y, line) = t.iter().enumerate().find(|(_, l)| l.contains(s)).unwrap_or_else(|| panic!("no {s} in\n{}", t.join("\n")));
        g.get(line[..line.find(s).unwrap()].chars().count(), y).unwrap().bg
    };
    crate::dlg::set(true);
    let mut w = wp();
    start(&mut w, "ONCANCEL(C) GETSTRING(s;\"Your name\";\"Name\") Type(s) QUIT\nLABEL(C) Type(\"cancelled\")");
    keys(&mut w, "Ann");
    press(&mut w, Input::Func(Func::Left));
    keys(&mut w, "x");
    // Tab: OK, Tab: Cancel; Shift-Tab: OK, Enter takes the name
    press(&mut w, Input::Func(Func::Tab));
    press(&mut w, Input::Func(Func::Tab));
    assert_eq!(bg(&w, " Cancel "), crate::dlg::SEL.bg);
    press(&mut w, Input::Func(Func::MarRel));
    assert_eq!(bg(&w, " OK "), crate::dlg::SEL.bg);
    keys(&mut w, " ");
    assert_eq!(text(&w), "Anxn");
    // Cancel with the focus: Enter cancels
    let mut w = wp();
    start(&mut w, "ONCANCEL(C) GETSTRING(s;\"x\") Type(\"got\") QUIT\nLABEL(C) Type(\"cancelled\")");
    press(&mut w, Input::Func(Func::Up));
    press(&mut w, Input::Func(Func::Enter));
    assert_eq!(text(&w), "cancelled");
    // the errors of the macro editor: Right to Save as it is, Enter saves
    let dir = temp_dir("focus");
    let p = dir.join("FOCUS.WPM");
    let mut w = wp();
    w.macro_dirs = vec![dir.clone()];
    crate::mac6_ui::edit_file(&mut w, p.clone());
    keys(&mut w, "WHILE(1)\n");
    press(&mut w, Input::Func(Func::Exit));
    assert_eq!(bg(&w, "Edit   2."), crate::dlg::SEL.bg);
    press(&mut w, Input::Func(Func::Right));
    assert_eq!(bg(&w, "Save as it is"), crate::dlg::SEL.bg);
    press(&mut w, Input::Func(Func::Enter));
    assert!(!w.has_screens());
    assert!(source_of_file(&p).starts_with("WHILE(1)"));
    let _ = std::fs::remove_dir_all(&dir);
    crate::dlg::set(false);
}

/// The macros that come with 6.2 and those inside its keyboards (read
/// only, when the private copy is there): each is compiled here (a
/// compiled-only one decoded first) and the outcome printed, with the
/// product commands it names that are not carried out here.  Offline:
/// `cargo test --release shipped_macros_compile -- --ignored --nocapture`.
#[test]
#[ignore]
fn shipped_macros_compile() {
    let dirs = ["I:\\Claude Space\\wp62\\COREL\\WP62\\MACROS", "/mnt/i/Claude Space/wp62/COREL/WP62/MACROS", "test-out/wp62/run5/c/WP62/MACROS"];
    let Some(dir) = dirs.iter().map(std::path::PathBuf::from).find(|p| p.is_dir()) else { return };
    let mut files: Vec<_> = std::fs::read_dir(&dir).unwrap().flatten().map(|e| e.path()).collect();
    files.sort();
    let loader = |n: &str| {
        let p = files.iter().find(|p| p.file_stem().is_some_and(|s| s.to_string_lossy().eq_ignore_ascii_case(n.trim_end_matches(".wpm").trim_end_matches(".WPM"))))?;
        let d = std::fs::read(p).ok()?;
        match crate::mac6::kind_of(&d) {
            crate::mac6::Kind::Wp6(s) => Some(s),
            crate::mac6::Kind::Compiled => crate::mac6_dec::decompile(&d).ok(),
            _ => None,
        }
    };
    let (mut ok, mut total) = (0, 0);
    // (BSW_MAC6_DUMP=folder: the decoded texts are written there, outside the project)
    let dump = std::env::var("BSW_MAC6_DUMP").ok();
    let mut check = |name: String, src: Result<String, String>| {
        total += 1;
        if let (Some(d), Ok(s)) = (&dump, &src) {
            let _ = std::fs::write(std::path::Path::new(d).join(name.replace(['/', '\\', ' ', '(', ')'], "_") + ".txt"), s);
        }
        let outcome = match src.map(|s| crate::mac6::compile(&s, &loader).map_err(|e| format!("line {}: {}", e[0].line, e[0].msg))) {
            Err(why) => format!("NOT DECODED: {why}"),
            Ok(Err(why)) => format!("DOES NOT COMPILE: {why}"),
            Ok(Ok(prog)) => {
                ok += 1;
                let mut missing: Vec<String> = prog
                    .ins
                    .iter()
                    .filter_map(|i| if let crate::mac6::Ins::Cmd(n, _) = i { Some(n.clone()) } else { None })
                    .filter(|n| crate::mac6::cmd_index(n).is_some_and(|k| crate::mac6_table::CMDS[k].name.chars().any(|c| c.is_lowercase())) && !n.eq_ignore_ascii_case("error") && !crate::mac6c::has(n) && !prog.procs.contains_key(&n.to_uppercase()))
                    .collect();
                missing.sort();
                missing.dedup();
                if missing.is_empty() { "compiles".into() } else { format!("compiles; not carried out here: {}", missing.join(" ")) }
            }
        };
        println!("SHIPPED {name}: {outcome}");
    };
    for p in &files {
        let ext = p.extension().map(|x| x.to_string_lossy().to_uppercase()).unwrap_or_default();
        let name = p.file_name().unwrap().to_string_lossy().into_owned();
        let d = std::fs::read(p).unwrap();
        if ext == "WPM" {
            match crate::mac6::kind_of(&d) {
                crate::mac6::Kind::Wp6(s) => check(name, Ok(s)),
                crate::mac6::Kind::Compiled => check(name, crate::mac6_dec::decompile(&d)),
                _ => println!("SHIPPED {name}: not a macro of 6.x"),
            }
        } else if ext == "WPK" {
            let kb = crate::wpk::load(p).unwrap();
            let mut m: Vec<_> = kb.map.iter().filter_map(|(k, a)| if let crate::wpk::KeyAction::Macro6 { name, src } = a { Some((crate::wpk::key_label(k), name.clone(), src.clone())) } else { None }).collect();
            m.sort_by(|a, b| a.0.cmp(&b.0));
            for (key, mname, src) in m {
                check(format!("{name} {key} ({mname})"), src);
            }
        }
    }
    println!("SHIPPED {ok} of {total} compile");
}

/// A macro that cannot go on says why and where: a command this program
/// does not carry out (with its line), a wrong parameter, a file that is
/// not there, a compiled-only macro with an instruction not decoded.
#[test]
fn a_stopped_macro_says_why_and_where() {
    let mut w = wp();
    start(&mut w, "Type(\"a\")\nSaveTempDoc\nType(\"b\")");
    assert_eq!(last_error(&w).as_deref(), Some("Macro command SaveTempDoc is not available"));
    assert!(w.message.as_deref().is_some_and(|m| m.contains("line 2") && m.contains("SaveTempDoc")), "{:?}", w.message);
    assert_eq!(text(&w), "a");
    let mut w = wp();
    start(&mut w, "EndOfSentenceSpacing(7)");
    assert!(w.message.as_deref().is_some_and(|m| m.contains("line 1") && m.contains("Invalid parameter") && m.contains("EndOfSentenceSpacing")), "{:?}", w.message);
    let mut w = wp();
    start(&mut w, "NEST(\"nosuchm5\")");
    assert!(last_error(&w).is_some_and(|m| m.contains("File not found") && m.to_uppercase().contains("NOSUCHM5")), "{:?}", last_error(&w));
    // a name the language does not know: the compiler says which and where
    let e = run_source(&mut wp(), "T", "Type(\"x\")\nNoSuchCommand(1)").unwrap_err();
    assert!(e[0].line == 2 && e[0].msg.contains("NoSuchCommand"), "{e:?}");
    // with a USE, 6.2 accepts an unknown name (a PROCEDURE of a used file?): it stops the macro when reached
    let dir = temp_dir("use");
    std::fs::write(dir.join("LIBM5.WPM"), "PROCEDURE Hello() Type(\"hi\") ENDPROC").unwrap();
    let mut w = wp();
    w.macro_dirs = vec![dir.clone()];
    start(&mut w, "USE(\"libm5\") Hello() IF(0) Helo() ENDIF Type(\"!\") Helo()");
    assert_eq!((text(&w).as_str(), last_error(&w).as_deref()), ("hi!", Some("PROCEDURE/FUNCTION label not found: Helo")));
    // as in the real 6.2 (two of its coaches call such names): ONERROR does not take it
    let mut w = wp();
    w.macro_dirs = vec![dir.clone()];
    start(&mut w, "USE(\"libm5\") ONERROR(e) Type(\"a\") FormatDialog() Type(\"b\") QUIT LABEL(e) Type(\"caught\")");
    assert_eq!((text(&w).as_str(), last_error(&w).as_deref()), ("a", Some("PROCEDURE/FUNCTION label not found: FormatDialog")));
    let _ = std::fs::remove_dir_all(&dir);
    // compiled form only, with an instruction not decoded
    let dir = temp_dir("why");
    let p = dir.join("ODD.WPM");
    std::fs::write(&p, crate::mac6_dec::tests::compiled(&[&[0x3D, 4], &[0x7777], &[0x12]], &[])).unwrap();
    let mut w = wp();
    run_file(&mut w, &p);
    let m = last_error(&w).unwrap_or_default();
    assert!(m.contains("ODD") && m.contains("compiled form only") && m.contains("7777") && m.contains("line 4"), "{m}");
    assert!(w.message.as_deref().is_some_and(|x| x.contains("7777")), "{:?}", w.message);
    let _ = std::fs::remove_dir_all(&dir);
}

/// ONCANCEL(), ONERROR(), ONNOTFOUND(): the condition stops the macro again.
#[test]
fn a_condition_without_a_label() {
    assert_eq!(run("ONNOTFOUND(N) ONNOTFOUND() Type(\"a\") QUIT LABEL(N) Type(\"n\")"), "a");
    let mut w = wp();
    start(&mut w, "ONNOTFOUND(N) ONNOTFOUND() SearchString(\"zz\") SearchNext Type(\"after\") QUIT LABEL(N) Type(\"n\")");
    assert_eq!(text(&w), "");
    let mut w = wp();
    start(&mut w, "ONNOTFOUND(N) SearchString(\"zz\") SearchNext QUIT LABEL(N) Type(\"n\")");
    assert_eq!(text(&w), "n");
}

/// Commands added for macros users bring along: QuickCorrect's options,
/// Writing Tools, Repeat, Auto Row Insert, the names 6.2 knows besides
/// those of its manual.
#[test]
fn writing_tools_repeat_and_other_names() {
    let mut w = wp();
    start(&mut w, "CapBeginSentence(Off!) IrregularCap(On!) SingleSpaceInSentence(On!) EndOfSentenceSpacing(DoubleToSingle!) UseRegQuotesWithNumbers(Off!) Type(?CapBeginSentence+\",\"+?IrregularCap+\",\"+?SingleSpaceInSentence+\",\"+?EndOfSentenceSpacing+\",\"+?UseRegQuotesWithNumbers)");
    assert_eq!(last_error(&w), None);
    let q = &w.settings.ext.qc;
    assert!(!q.capitalize && q.two == Some(true) && q.double_space && q.sentence == 2 && !q.regular_numbers);
    assert_eq!(text(&w), "0,1,1,2,0");
    // Disable Speller/Grammar: the code of Writing Tools, 5
    assert_eq!(run("Type(\"a\") SpellerGrammatikDisable Type(\"b\")"), format!("a{}b", crate::reveal::code_text(&crate::wtools::proof(true))));
    // the Writing Tools box: the macro waits until it is closed
    let mut w = wp();
    start(&mut w, "WritingToolsDlg Type(\"done\")");
    assert!(w.has_screens() && is_running(&w));
    press(&mut w, Input::Func(Func::Cancel));
    assert_eq!(text(&w), "done");
    // Repeat: the count is asked for, the next key is repeated
    let mut w = wp();
    start(&mut w, "RepeatDlg");
    assert!(w.message.as_deref().is_some_and(|m| m.starts_with("Repeat Value")), "{:?}", w.message);
    keys(&mut w, "3x");
    assert_eq!(text(&w), "xxx");
    // Auto Row Insert of the table's options; outside a table it says so
    let mut w = wp();
    start(&mut w, "TableCreate(2;1) TableAutoRowInsert(No!)");
    assert_eq!(last_error(&w), None);
    let e = w.ed_ref();
    let t = crate::tables::table_at(&e.doc.els, e.cursor).unwrap();
    assert!(crate::tables::opt_at(&e.doc.els, t.def).no_auto_row);
    let mut w = wp();
    start(&mut w, "TableAutoRowInsert(Yes!)");
    assert_eq!(last_error(&w).as_deref(), Some("Not in a table"));
    // the block that was on last, on again
    assert_eq!(run("Type(\"abcd\") PosLineBeg BlockOn(CharMode!) PosCharNext PosCharNext BlockOff PosLineEnd ReselectLastBlock BlockDelete"), "cd");
    let mut w = wp();
    keys(&mut w, "xyz");
    press(&mut w, Input::Func(Func::Home));
    press(&mut w, Input::Func(Func::Left));
    press(&mut w, Input::Func(Func::Block));
    press(&mut w, Input::Func(Func::Right));
    press(&mut w, Input::Func(Func::Block));
    start(&mut w, "ReselectLastBlock BlockDelete");
    assert_eq!(text(&w), "yz");
    // a block noted before the text got shorter: kept inside the document
    let mut w = wp();
    start(&mut w, "Type(\"abcdefgh\") PosLineBeg BlockOn(CharMode!) PosLineEnd BlockOff PosLineBeg DeleteToEndOfLine Type(\"ab\") ReselectLastBlock");
    assert_eq!(last_error(&w), None);
    let e = w.ed_ref();
    assert!(e.cursor <= e.doc.els.len() && e.block_anchor.is_some_and(|a| a <= e.doc.els.len()));
    // names of 6.2 besides those of its manual
    assert_eq!(run("Type(\"abc\") PosLineBeg SelectOn(CharMode!) PosCharNext SelectDelete"), "bc");
    assert!(crate::mac6::compile("TemplateSelectionDlg TabLeft SelectRectangle ReplaceAll", &|_| None).is_ok());
    let mut w = wp();
    start(&mut w, "ReplaceAll");
    assert_eq!(last_error(&w).as_deref(), Some("Macro command ReplaceAll is not available"));
}

/// The boxes of GETSTRING, GETNUMBER, MENULIST and DLGCREATE look as 6.2 draws them.
#[test]
fn macro_boxes_look_as_in_6_2() {
    let lines = |src: &str| {
        let mut w = wp();
        start(&mut w, src);
        screen(&w).lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect::<Vec<_>>()
    };
    let s = lines("GETSTRING(v;\"Your name:\";\"Name Box\";20) Type(v)");
    let at = s.iter().position(|l| l.contains("Name Box")).unwrap();
    assert_eq!(&s[at + 1..at + 7], ["║                        ║", "║ Your name:             ║", "║┌────────────────────┐  ║", "║│                    │  ║", "║└────────────────────┘  ║", "║       OK      Cancel   ║"]);
    let s = lines("GETNUMBER(n;\"How many?\";\"Count\") Type(n)");
    assert!(s.iter().any(|l| l == "║┌───────────────────┐ ║"), "{s:?}");
    let s = lines("MENULIST(m;{\"~Letter\";\"~Memo\";\"~Fax cover\"};\"Choose\") Type(m)");
    let at = s.iter().position(|l| l.contains("Choose")).unwrap();
    assert_eq!(&s[at + 1..at + 7], ["║                      ║", "║ 1. Letter            ║", "║ 2. Memo              ║", "║ 3. Fax cover         ║", "║                      ║", "║     OK      Cancel   ║"]);
    let s = lines("Draft:=1 Copies:=2 DLGCREATE(Res;\"Print Options\") DLGCONTROL(CtrlLabel!;;\"How shall it be printed?\") DLGCONTROL(CtrlCheckbox!;Draft;\"~Draft quality\") DLGCONTROL(CtrlNumber!;Copies;\"~Copies\") DLGEND Type(Res)");
    let at = s.iter().position(|l| l.contains("Print Options")).unwrap();
    assert!(s[at + 1] == "║                                 ║" || s[at + 1].trim_matches(['║', ' ']).is_empty(), "{s:?}");
    assert!(s[at + 2].starts_with("║ How shall it be printed?") && s[at + 4].starts_with("║ 1. [X] Draft quality") && s[at + 6].starts_with("║ 2. Copies  2"), "{s:?}");
    assert!(s[at + 8].ends_with("OK      Cancel   ║"), "{s:?}");
}

/// Round 2.0.8, review: a box of DLGCREATE opens with the focus on OK, as
/// in the real 6.2 (run f2dlg1, the same macro): also when its first
/// control is a text field.  A letter that is no mnemonic does nothing
/// (nothing goes into the field), a mnemonic or a number changes its
/// check box and the box stays, Enter is OK.
#[test]
fn a_macro_box_opens_on_ok_as_6_2() {
    let src = "\
        c1:=0 t1:=\"\" c3:=0 t3:=\"\"\n\
        DLGCREATE(r1;\"One\")\n\
        DLGCONTROL(CtrlCheckbox!;c1;\"~Draft\")\n\
        DLGCONTROL(CtrlText!;t1;\"~Name\";;;;10)\n\
        DLGEND\n\
        Type(\"A\"+r1+\"/\"+c1+\"/\"+t1+\"!\") HardReturn\n\
        c1:=0 t1:=\"\"\n\
        DLGCREATE(r2;\"Two\")\n\
        DLGCONTROL(CtrlCheckbox!;c1;\"~Draft\")\n\
        DLGCONTROL(CtrlText!;t1;\"~Name\";;;;10)\n\
        DLGEND\n\
        Type(\"B\"+r2+\"/\"+c1+\"/\"+t1+\"!\") HardReturn\n\
        DLGCREATE(r3;\"Three\")\n\
        DLGCONTROL(CtrlText!;t3;\"~Name\";;;;10)\n\
        DLGCONTROL(CtrlCheckbox!;c3;\"~Draft\")\n\
        DLGEND\n\
        Type(\"C\"+r3+\"/\"+c3+\"/\"+t3+\"!\") HardReturn\n\
        c3:=0 t3:=\"\"\n\
        DLGCREATE(r4;\"Four\")\n\
        DLGCONTROL(CtrlText!;t3;\"~Name\";;;;10)\n\
        DLGCONTROL(CtrlCheckbox!;c3;\"~Draft\")\n\
        DLGEND\n\
        Type(\"D\"+r4+\"/\"+c3+\"/\"+t3+\"!\") HardReturn\n\
";
    let mut w = wp();
    start(&mut w, src);
    for (k, ch) in ['d', 'q', 'q', '2'].into_iter().enumerate() {
        assert!(w.has_screens(), "box {k}");
        keys(&mut w, &ch.to_string());
        assert!(w.has_screens(), "box {k} after {ch}");
        press(&mut w, Input::Func(Func::Enter));
    }
    assert_eq!((text(&w).as_str(), last_error(&w)), ("A0/1/!\nB0/0/!\nC0/0/!\nD0/1/!\n", None));
}

/// Round 2.0.8: the commands of what has no meaning here (sound, the fax
/// board's settings, printer and screen drivers, defaults of Setup this
/// program does not keep) are accepted and change nothing, so that a
/// macro goes on; those that would leave the macro working on something
/// that is not there still stop it; the counts add up.
#[test]
fn harmless_option_commands_go_on() {
    let src = "Type(\"a\") SoundSetMasterVolume(50;50) SoundClipPlay(\"x\";0;50;50) SndStopPlay \
               PrinterSelectPrs(\"HPLASER.PRS\") PrintInkColor(Black!) MergeDataFile(\"list\") \
               UndoAllow(No!) GenerateUndo(NoUndo!) SortUndo(Undo!) WP51CursorMovement(Off!) WP51CursorMovement(On!) ClipboardSetNumber(0) \
               DuplicateCodesAllow(No!) Hypertext(Active!) \
               GraphicsScreenAutoselect DisplayGraphics(Never!) QuickTableLines(On!) RevealCodesDisplayDetail(Yes!) \
               RedlineMethodSetup(LeftMargin!) BaselinePlacementSetup(On!) LocationOfWritingTools(\"nowhere\") \
               PrintPreviewInvert LabelsDisplay(Laser!) PersonalInfoSelect(\"Maria\") Type(\"b\")";
    let mut w = wp();
    let before = (w.settings.macro_dirs.clone(), w.settings.colors.clone(), w.ed_ref().doc.opts.redline);
    start(&mut w, src);
    assert_eq!((text(&w).as_str(), last_error(&w)), ("ab", None));
    assert_eq!((w.settings.macro_dirs.clone(), w.settings.colors.clone(), w.ed_ref().doc.opts.redline), before);
    // what would leave the macro working on what is not there stops it
    // (round 2.0.8, review: also what opens a box or a menu of its own, the fax sequence, what
    // changes the sound clips of the document, printing to a file, Outline Edit, and the ways
    // of working asked for that this program does not have)
    for c in [
        "FaxFile(\"x\";FaxOnly!;No!;FXFine!)", "FaxRasterize(\"a\";\"b\";FXFine!)", "TableUndelete", "TableHardRow", "BoxDlg", "PersonalInfoDelete(\"x\")", "TemplateCreate", "GoToMail", "SaveTempDoc",
        "SoundAddDlg", "SoundPlayDlg", "SoundRecordDlg", "SoundSetupDlg", "SoundRecordingQualityDlg", "SoundClipPlayNextDlg", "SoundClipRecordDlg",
        "GraphicsScreenOptionsDlg", "GraphicsFontsPathsDlg", "Fax", "PrintPreviewSetup", "PrintPreviewButtonBarEdit", "PrintPreviewButtonBarOptions", "PrintPreviewHelpMenu",
        "FaxBegin", "FaxDestination(\"1\";\"2\";\"Maria\";\"\";\"\")", "FaxParameters", "FaxEnd", "FaxScheduleBegin", "FaxScheduleEnd", "FaxStatusBegin", "FaxStatusEnd", "FaxDialOutSelect(1)", "FaxError",
        "SoundClipAddInstance", "SoundClipCreate", "SoundClipDelete", "SoundClipSave", "SoundClipEditDescription",
        "ConvertCodePage(862)", "LabelsFileSelect(\"x.lab\")", "PrinterPortFilename(\"p\";\"\";\"out.prn\")", "OutlineEditKey",
        "ClipboardSetNumber(10)", "DuplicateCodesAllow(Yes!)", "Hypertext(Inactive!)",
    ] {
        let mut w = wp();
        start(&mut w, &format!("Type(\"a\") {c} Type(\"b\")"));
        assert_eq!(text(&w), "a", "{c}");
        assert!(last_error(&w).is_some_and(|m| m.ends_with("is not available")), "{c}: {:?}", last_error(&w));
    }
    // the counts: every product command is in one of the three groups
    let (_, product, done, _, _) = crate::mac6c::coverage();
    let (working, noop, stop) = crate::mac6c::coverage_groups();
    println!("product commands {product}: carried out {working}, accepted with nothing to do {noop}, stopping {stop}");
    assert_eq!((working + noop + stop, working + noop), (product, done));
    assert!(noop >= 110 && stop <= 135, "{noop} {stop}");
    assert!(crate::mac6c::is_noop("SoundStopPlay") && crate::mac6c::is_noop("FastSave") && !crate::mac6c::is_noop("GenerateUndo"));
    assert!(!crate::mac6c::is_noop("Type") && !crate::mac6c::is_noop("FaxFile") && !crate::mac6c::is_noop("FaxBegin"));
    // Auto Code Placement is the setting of Work Like
    let mut w = wp();
    start(&mut w, "AutoCodePlacement(On!)");
    assert!(crate::compat::is62("codes") && crate::compat::get(&w.settings, "codes"));
    start(&mut w, "AutoCodePlacement(Off!)");
    assert!(!crate::compat::is62("codes"));
}

/// Round 2.0.8: commands that were "not available" though the program has
/// the function: Beep Options, the envelope's bar code, address positions
/// and size, Use Column for a cell's justification, the QuickFinder paths
/// and Mark All.
#[test]
fn commands_mapped_in_2_0_8() {
    // Beep Options: the box of Setup; the macro waits until it is closed
    let mut w = wp();
    start(&mut w, "BeepOptionsDlg Type(\"z\")");
    assert!(w.has_screens() && is_running(&w) && screen(&w).contains("Beep"), "{}", screen(&w));
    press(&mut w, Input::Func(Func::Cancel));
    while w.has_screens() {
        press(&mut w, Input::Func(Func::Cancel));
    }
    assert_eq!(text(&w), "z");
    // the envelope: size, bar code above the mailing address, the addresses where they were put
    let mut w = wp();
    start(&mut w, "Type(\"x\") EnvelopeBegin EnvelopeSizeSetup(\"DL\") EnvelopeBarcode(\"12345-6789\") EnvelopeAddressPosition(1\";0.5\";4\";2\";\"DL\") EnvelopeMailingAddressBegin Type(\"Maria\") EnvelopeAddressEnd EnvelopeOmitReturnAddress(Yes!) EnvelopeEnd(EnvelopeInsert!)");
    assert_eq!(last_error(&w), None);
    let els = &w.ed_ref().doc.els;
    let has = |f: &dyn Fn(&Code) -> bool| els.iter().any(|e| matches!(e, El::Code(c) if f(c)));
    assert!(has(&|c| matches!(c, Code::Fmt(crate::fmt::Fmt::BarCode(d)) if d == "123456789")), "{}", text(&w));
    assert!(has(&|c| matches!(c, Code::LRMargin { left: 4800, .. })) && has(&|c| matches!(c, Code::LRMargin { left: 1200, .. })), "{}", text(&w));
    assert!(has(&|c| matches!(c, Code::Fmt(crate::fmt::Fmt::Paper(p)) if p.w == crate::envelope::SIZES[3].1)), "{}", text(&w));
    assert!(text(&w).ends_with("Maria"), "{}", text(&w));
    // (an envelope a macro left unfinished stays begun: the one without EnvelopeBegin first)
    for bad in ["EnvelopeBarcode(\"12345\")", "EnvelopeBegin EnvelopeBarcode(\"12a\")", "EnvelopeBegin EnvelopeBarcode(\"Zip\";MergeFieldAllowed!)"] {
        let mut w = wp();
        start(&mut w, bad);
        assert!(last_error(&w).is_some(), "{bad}");
    }
    // a cell set by hand takes its column's justification again
    let just = |w: &Wp| w.ed_ref().format_state_at(w.ed_ref().cursor).just;
    let mut w = wp();
    start(&mut w, "TableCreate(2;2) TableColumnJustification(Center!) TableCellJustification(Right!)");
    assert_eq!(just(&w), crate::doc::Justify::Right);
    start(&mut w, "TableCellUseColumnJust(No!)");
    assert_eq!(just(&w), crate::doc::Justify::Right);
    start(&mut w, "TableCellUseColumnJust(Yes!)");
    assert_eq!((just(&w), last_error(&w)), (crate::doc::Justify::Center, None));
    let mut w = wp();
    start(&mut w, "TableCellUseColumnJust(Yes!)");
    assert_eq!(last_error(&w).as_deref(), Some("Not in a table"));
    // QuickFinder: the paths of the two lists; Mark All.  A test without a
    // folder of its own for the lists writes nothing (never into the real
    // settings folder)
    let d = temp_dir("qf208none");
    let q = d.display().to_string().replace('"', "");
    let mut w = wp();
    start(&mut w, &format!("LocationOfQuickFinderFiles(\"{q}\") LocationOfSharedQFinderFiles(\"{q}\")"));
    assert_eq!(last_error(&w), None);
    assert!(!crate::quickfinder::has_test_root());
    let l = crate::quickfinder::locations();
    assert!(l.personal.as_deref() != Some(d.as_path()) && l.shared.as_deref() != Some(d.as_path()), "{l:?}");
    let real = [std::env::var_os("APPDATA"), std::env::var_os("HOME")].into_iter().flatten().map(std::path::PathBuf::from).collect::<Vec<_>>();
    assert!(real.iter().all(|r| !crate::quickfinder::root().starts_with(r) || crate::quickfinder::root().starts_with(std::env::temp_dir())), "{:?}", crate::quickfinder::root());
    let _ = std::fs::remove_dir_all(&d);
    let d = temp_dir("qf208");
    crate::quickfinder::set_test_root(d.join("cfg"));
    let q = d.display().to_string().replace('"', "");
    let mut w = wp();
    start(&mut w, &format!("LocationOfQuickFinderFiles(\"{q}\") LocationOfSharedQFinderFiles(\"{q}\") QuickFinderMarkAll(Personal!;NoGen!)"));
    assert_eq!(last_error(&w), None);
    let l = crate::quickfinder::locations();
    assert_eq!((l.personal.as_deref(), l.shared.as_deref()), (Some(d.as_path()), Some(d.as_path())));
    for bad in ["LocationOfQuickFinderFiles(\"/no/such/folder/at/all\")", "QuickFinderMarkAll(3)", "QuickFinderMarkAll(Personal!;7)"] {
        let mut w = wp();
        start(&mut w, bad);
        assert!(last_error(&w).is_some(), "{bad}");
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// The directory of the private copy of 6.2's macros and keyboards (read only), if it is there.
pub fn shipped_dir() -> Option<std::path::PathBuf> {
    ["/mnt/i/Claude Space/wp62/COREL/WP62/MACROS", "I:\\Claude Space\\wp62\\COREL\\WP62\\MACROS", "test-out/wp62/run5/c/WP62/MACROS"].iter().map(std::path::PathBuf::from).find(|p| p.is_dir())
}

/// Keys of a test script for a keyboard: `{Ctrl-j}`, `{F7}`, `"text"` as in --keys.
pub fn kb_keys(w: &mut Wp, script: &str) {
    for k in crate::script_keys(script) {
        crate::dispatch_key(w, k);
        pump(w);
        crate::pump(w);
        w.after_edit();
    }
}

/// A session like 6.2 with a keyboard of the private copy, its macros in reach.
pub fn with_keyboard(file: &str) -> Option<Wp> {
    let dir = shipped_dir()?;
    let mut w = wp();
    let mut s = w.settings.clone();
    crate::compat::start_session(&mut s, true);
    s.apply(&mut w);
    w.keyboard = Some(crate::wpk::load(&dir.join(file)).ok()?);
    w.macro_dirs = vec![dir];
    Some(w)
}

/// Offline: what the keys of 6.2's keyboards do here, to set beside the
/// real 6.2 (`--ignored --nocapture`).
#[test]
#[ignore]
fn shipped_keyboards_probe() {
    let cases: Vec<(&str, &str)> = std::env::var("BSW_KB_CASES").ok().map(|s| Box::leak(s.into_boxed_str()) as &str).map(|s| s.split('|').filter_map(|c| c.split_once('=')).collect()).unwrap_or_default();
    for (file, keys) in cases {
        let Some(mut w) = with_keyboard(file) else { return };
        kb_keys(&mut w, keys);
        println!("KB {file} {keys} => {:?} cursor {} err {:?} msg {:?} screens {}", text(&w), w.ed_ref().cursor, last_error(&w), w.message, w.screens.len());
        if std::env::var("BSW_KB_SCREEN").is_ok() {
            println!("{}", screen(&w));
        }
    }
    crate::dlg::set(false);
}

/// LOCAL, GLOBAL, PERSIST and DISCARD take INDIRECT("name") as the
/// variable it names (the libraries of 6.2's own macros declare so).
#[test]
fn declarations_take_indirect_names() {
    assert_eq!(
        run("Init(\"VarStr\";\"Count\") Init(\"Inc\";1) Type(VarStr+\",\"+Inc)\nPROCEDURE Init(Var;Cont)\nIF(NOT EXISTS(INDIRECT(Var)))\n  PERSIST(INDIRECT(Var))\n  ASSIGN(INDIRECT(Var);Cont)\nENDIF\nENDPROC"),
        "Count,1"
    );
    assert_eq!(run("GLOBAL(INDIRECT(\"A\"+\"b\")) Ab=2 DISCARD(INDIRECT(\"AB\")) Type(EXISTS(Ab))"), "0");
}

/// The keys of 6.2's own keyboards, played here as the real 6.2 played
/// them from the same text (round 2.0.8; only when the private copy of
/// the keyboards is there).
#[test]
fn shipped_keyboards_play_as_in_6_2() {
    if shipped_dir().is_none() {
        return;
    }
    // (keyboard, keys, the text after them, the cursor)
    let cases: &[(&str, &str, &str, usize)] = &[
        ("CUAWPW52.WPK", "\"abcdef\"{Left}{Left}{Left}\"X\"", "abcXdef", 4),
        ("CUAWPW52.WPK", "\"sel\"{Left}{Left}{Left}{F8}{Right}{Right}{Del}", "l", 0),
        ("CUAWPW52.WPK", "\"hello\"{End}\"Z\"", "helloZ", 6),
        ("CUAWPW52.WPK", "\"ab\"{Left}{Ins}\"zz\"", "azz", 3),
        ("MACRO_ED.WPK", "\"hello\"{Alt-c}", "//hello", 2),
        ("MACRO_ED.WPK", "\"hello\"{Alt-c}{Alt-c}", "hello", 0),
        ("MACRO_ED.WPK", "\"hello\"{Alt-c}{Alt-c}{Enter}{Alt-i}{Enter}", "\nCount=Count+1\nhello", 15),
        ("MACROS.WPK", "\"a      b\"{Home}{Home}{Left}{Alt-s}{Enter}", "a[Tab]b", 1),
    ];
    for (file, keys, want, cur) in cases {
        let mut w = with_keyboard(file).unwrap();
        kb_keys(&mut w, keys);
        assert_eq!((text(&w).as_str(), w.ed_ref().cursor), (*want, *cur), "{file} {keys}\n{}", screen(&w));
        assert!(!is_running(&w) && last_error(&w).is_none(), "{file} {keys}: {:?}", last_error(&w));
        assert!(w.message.is_none(), "{file} {keys}: {:?}", w.message);
    }
    // a key whose macro waits: its box, then what it says
    let mut w = with_keyboard("MACRO_ED.WPK").unwrap();
    kb_keys(&mut w, "{Alt-k}\"a\"");
    assert!(screen(&w).contains("Key number = 97"), "{}", screen(&w));
    let mut w = with_keyboard("MACROS.WPK").unwrap();
    kb_keys(&mut w, "\"a      b\"{Home}{Home}{Left}{Alt-s}");
    assert!(screen(&w).contains("999"), "{}", screen(&w));
    crate::dlg::set(false);
}

/// Issue 10: the reporter's two macros of 6.2 (played only when the
/// private copy of the files is there), as the real 6.2 plays them (run
/// side by side in round 2.0.8): ALTB blanks the screen until Enter and
/// puts it back; ALTN shows its menu, waits for the second key, and a key
/// with no macro behind it ends it with "not found", naming the file.
#[test]
fn issue_10_macros_play_as_in_6_2() {
    let dir = std::path::Path::new("test-out/i10/x");
    if !dir.join("ALTB.WPM").is_file() || !dir.join("ALTN.WPM").is_file() {
        return;
    }
    // (a macro that waits for a key in a loop: a few steps, not until it ends)
    fn steps(w: &mut Wp) {
        for _ in 0..2_000 {
            if !step(w) {
                match next_deadline(w) {
                    Some(t) => std::thread::sleep(t.saturating_duration_since(std::time::Instant::now()).min(std::time::Duration::from_millis(5))),
                    None => break,
                }
            }
        }
    }
    fn give(w: &mut Wp, i: Input) {
        if !feed_key(w, &i) {
            w.input(i);
        }
        steps(w);
    }
    let mut w = wp();
    keys(&mut w, "Hello");
    run_file(&mut w, &dir.join("ALTB.WPM"));
    steps(&mut w);
    assert!(is_running(&w) && !screen(&w).contains("Hello"), "{}", screen(&w));
    give(&mut w, Input::Char('q'));
    assert!(is_running(&w) && !screen(&w).contains("Hello"), "{}", screen(&w));
    give(&mut w, Input::Func(Func::Enter));
    assert!(!is_running(&w) && last_error(&w).is_none(), "{:?}", last_error(&w));
    assert!(screen(&w).contains("Hello") && text(&w) == "Hello", "{}", screen(&w));
    // ALTN
    run_file(&mut w, &dir.join("ALTN.WPM"));
    steps(&mut w);
    let s = screen(&w);
    assert!(is_running(&w) && s.contains("Time:") && s.contains("Calculate Table") && !s.contains("Hello"), "{s}");
    give(&mut w, Input::Char('q'));
    assert!(!is_running(&w), "{}", screen(&w));
    let e = last_error(&w).unwrap_or_default();
    assert!(e.to_uppercase().contains("WQ.WPM") && e.to_lowercase().contains("not found"), "{e}");
    assert_eq!(text(&w), "Hello");
}

/// ?NotFound says whether the last search found nothing (not whether
/// NOTFOUND is on): 6.2's own Spaces-to-Tabs macro ends its loop by it.
#[test]
fn not_found_is_the_last_search() {
    let mut w = wp();
    keys(&mut w, "a  b");
    press(&mut w, Input::Func(Func::Home));
    press(&mut w, Input::Func(Func::Home));
    press(&mut w, Input::Func(Func::Left));
    start(&mut w, "NOTFOUND(Off!) SearchString(\"  \") SearchNext IF(?NotFound) Type(\"1\") ELSE Type(\"0\") ENDIF\nSearchNext IF(?NotFound) Type(\"1\") ELSE Type(\"0\") ENDIF");
    assert_eq!(text(&w), "a  01b");
    assert!(last_error(&w).is_none());
}

/// PRESSKEY of a key's number presses the key (it types no character);
/// DeleteCharNext with a block on deletes the block; the key state
/// variables are there (the keyboards of 6.2 ask them in every key macro).
#[test]
fn presskey_numbers_and_key_states() {
    assert_eq!(run("Type(\"abc\") PRESSKEY(-8167) PRESSKEY(-8167) Type(\"X\")"), "aXbc");
    assert_eq!(run("Type(\"abc\") PRESSKEY(-8111) Type(\"X\")"), "abcX");
    assert_eq!(run("Type(\"abcd\") PosCharPrevious PosCharPrevious PosCharPrevious BlockOn PosCharNext PosCharNext DeleteCharNext"), "ad");
    assert_eq!(run("Type(?KeyAlt+?KeyCtrl+?KeyLeftShift+?KeyRightShift+?KeyCapsLock+?KeyNumLock+?KeyScrollLock)"), "0");
}
