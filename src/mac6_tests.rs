//! Tests of the 6.x macro interpreter: the language (what each test
//! expects was typed by the real 6.2 for the same macro where the module
//! text of `mac6.rs` says so), the user interaction through scripted
//! keys, and the two interfaces.

use crate::doc::{Code, El};
use crate::keys::{Func, Input};
use crate::mac6_vm::*;
use crate::ui::Wp;

pub fn wp() -> Wp {
    // (the tests' settings folder, never the user's)
    let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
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
    // (the macro commands of the test work in this folder only)
    crate::mac6c::sandbox::set(&d);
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
            let has = crate::mac6c::sysvar(&v.to_lowercase()).is_some() || crate::mac6_vm::VM_SYSVARS.contains(&v.to_lowercase().as_str());
            out.push_str(&format!("{} ?{v}\n", if has { "+" } else { "-" }));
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
        // (round 2.0.9: the grey cursor keys, which CUA redefines; the keys of
        // the numeric keypad keep 6.2's own actions there)
        ("CUAWPW52.WPK", "\"abc\"{Home}\"X\"", "Xabc", 1),
        ("CUAWPW52.WPK", "\"Xabc\"{End}{Home}{Del}", "abc", 0),
        ("CUAWPW52.WPK", "\"abc\"{Ctrl-Home}\"T\"", "Tabc", 1),
        ("CUAWPW52.WPK", "\"abc def\"{Left}{Left}{Ctrl-Del}", "abc d", 5),
        // Shift with a cursor key: the key's macro, which asks for Shift
        ("CUAWPW52.WPK", "\"one two\"{Left}{Left}{Shift-Home}{Shift-Del}{End}{Shift-Ins}{Shift-Enter}\"n\"", "wo\nnone t", 4),
        ("CUAWPW52.WPK", "\"ab\"{Left}{Ctrl-Space}", "a[ ]b", 2),
        ("EQUATION.WPK", "\"x\"{Alt-a}{Alt-b}{Alt-,}{Alt-.}{Ctrl-z}{Ctrl-o}{Ctrl-d}{Ctrl-e}{Alt-Tab}{Ctrl-Tab}\"y\"", "xαβ<=>= SUB  OVER Δε→←y", 23),
        ("EQUATION.WPK", "\"x\"{Alt--}{Alt-i}{Ctrl-q}{Ctrl-\\}\"y\"", "x CONG  INF  SQRT y", 19),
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

/// A keyboard of 6.x (built here): a key macro on Home also runs with
/// Shift held and asks ?KeyLeftShift; CHAR reads a redefined key as the
/// key itself, ?KeyPressed is the keyboard's word for it and PRESSKEY of
/// that word plays the key's macro, then the caller goes on (as the real
/// 6.2 does: CHAR gave -8111 for Del, ?KeyPressed -482, ?OriginalKey -8111).
#[test]
fn keyboard_macros_of_6_x_with_shift_and_keypressed() {
    use crate::keys::{K, KeyIn, Mods};
    use crate::wpk::{KeyDef, Six};
    let key = |k: K, shift: bool| KeyIn { k, m: Mods { shift, ..Default::default() } };
    let defs = vec![
        KeyDef { six: Some(Six::Macro(crate::mac6::encode("IF(?KeyLeftShift OR ?KeyRightShift) Type(\"S\") ENDIF Type(\"h\")"))), ..KeyDef::new(key(K::Home, false), vec![], "Home") },
        KeyDef { six: Some(Six::Macro(crate::mac6::encode("Type(\"<del>\")"))), ..KeyDef::new(key(K::Del, false), vec![], "Del") },
        KeyDef { six: Some(Six::Macro(crate::mac6::encode("CHAR(k;\"?\") Type(\"[\"+k+\"|\"+(?KeyPressed<>k)+\"|\"+(?OriginalKey=k)+\"]\") PRESSKEY(?KeyPressed) Type(\"#\")"))), ..KeyDef::new(KeyIn { k: K::Char('q'), m: Mods { alt: true, ..Default::default() } }, vec![], "Ask") },
    ];
    let kb = crate::wpk::parse(&crate::wpk::encode6(&defs).unwrap(), "T.WPK").unwrap();
    let mut w = wp();
    w.keyboard = Some(kb.clone());
    kb_keys(&mut w, "\"a\"{Home}{Shift-Home}");
    assert_eq!(text(&w), "ahSh");
    // (a key with Shift that has no macro of its own: as before)
    assert!(kb.action(key(K::Tab, true)).is_none() && kb.action(key(K::Home, true)).is_some());
    let mut w = wp();
    w.keyboard = Some(kb);
    kb_keys(&mut w, "{Alt-q}{Del}");
    assert_eq!(text(&w), "[-8111|1|1]<del>#");
    assert!(!is_running(&w) && last_error(&w).is_none(), "{:?}", last_error(&w));
    // a key nobody redefined: the same number in both
    kb_keys(&mut w, "{Alt-q}\"t\"");
    assert_eq!(text(&w), "[-8111|1|1]<del>#[116|0|1]t#");
    crate::dlg::set(false);
}

/// Offline: the sample macros of 6.2 played here (`BSW_MAC_CASES` =
/// `FILE.WPM=keys|…`, keys as in --keys, given after the macro started;
/// `--ignored --nocapture`): where each stops, the document's codes.
#[test]
#[ignore]
fn shipped_macros_probe() {
    let cases: Vec<(String, String)> = std::env::var("BSW_MAC_CASES").unwrap_or_default().split('|').filter_map(|c| c.split_once('=')).map(|(a, b)| (a.to_string(), b.to_string())).collect();
    // (documents the real 6.2 saved, as our reader sees them)
    for f in std::env::var("BSW_REAL_DOCS").unwrap_or_default().split(',').filter(|f| !f.is_empty()) {
        match std::fs::read(f).map_err(|e| e.to_string()).and_then(|d| crate::fmt_wp6::read(&d).map_err(|e| e.to_string())) {
            Ok(d) => println!("REAL {f}\n{}", els_text(&d.els)),
            Err(e) => println!("REAL {f}: {e}"),
        }
    }
    let Some(dir) = shipped_dir() else { return };
    for (file, keys) in cases {
        let mut w = with_keyboard("MACROS.WPK").unwrap();
        w.keyboard = None;
        // (`PREP@FILE`: the source in PREP plays first)
        let (prep, file) = file.split_once('@').map_or((None, file.as_str()), |(p, f)| (Some(p), f));
        if let Some(p) = prep {
            start(&mut w, &std::fs::read_to_string(p).unwrap());
        }
        run_file(&mut w, &if file.contains('/') { std::path::PathBuf::from(file) } else { dir.join(file) });
        pump(&mut w);
        kb_keys(&mut w, &keys);
        println!("MAC {file} {keys} => running {} err {:?} msg {:?} screens {}\n{}", is_running(&w), last_error(&w), w.message, w.screens.len(), els_text(&w.ed_ref().doc.els));
        if std::env::var("BSW_KB_SCREEN").is_ok() {
            println!("{}", screen(&w));
        }
    }
    crate::dlg::set(false);
}

/// A box with DlgExit! closed by one of its buttons: what the macro does
/// next goes to the document (CALC.WPM of 6.2 types the number and a hard
/// return after its Ins button, as the real 6.2 does).
#[test]
fn a_box_closed_by_its_button_leaves_the_document_to_the_macro() {
    let mut w = wp();
    start(&mut w, "DLGCREATE(r;\"Calculator\";DlgNoClear!+DlgExit!+DlgNoOK!+DlgNoCancel!;;;34;14)\nDLGCONTROL(CtrlPushbutton!;;\"~Ins  \";;25;4)\nDLGCONTROL(CtrlLabel!;;\"\";;3;1;28;3)\nDLGEND\nType(\"5.00\") HardReturn Type(\"z\")");
    assert!(screen(&w).contains("Ins"), "{}", screen(&w));
    press(&mut w, Input::Char('i'));
    assert_eq!(text(&w), "5.00\nz");
    assert!(!is_running(&w) && last_error(&w).is_none(), "{:?}", last_error(&w));
}

/// Commands of the round 2.0.9 that stopped a macro before: the paper
/// names of 6.2, the spacing of a box border, a built-in border style
/// edited for the box being made, the number of a note in its text.
#[test]
fn more_commands_of_6_2_are_carried_out() {
    // the paper names 6.2 lists
    for p in ["Letter (Portrait)", "Letter (Landscape)", "Legal (Portrait)", "A4 (Portrait)"] {
        let t = run(&format!("PaperSizeSelect(\"{p}\")\nType(\"x\")"));
        assert!(t.ends_with('x') && t.contains("Paper"), "{p}: {t}");
    }
    // border spacing and a built-in border style changed for one box
    let t = run("BoxCreate(UserBox!)\nBorderStyleEdit(SpacingOnly!)\nBorderSetSpacing(No!)\nBorderOutsideSpacing(0\";0\";0\";0\")\nBorderStyleEnd(Save!)\nBoxEnd(Save!)\nType(\"y\")");
    assert!(t.contains("Usr Box") && t.ends_with('y'), "{t}");
    // the number of a note: only in the text of a note
    let mut w = wp();
    start(&mut w, "Type(\"a\")\nFootnoteNumberDisplay\nType(\"b\")");
    assert_eq!(text(&w), "a");
    assert_eq!(last_error(&w).as_deref(), Some("Not in the text of a footnote or endnote"));
    let mut w = wp();
    start(&mut w, "FootnoteCreate\nType(\"n\")\nFootnoteNumberDisplay\nType(\"t\")");
    assert!(last_error(&w).is_none(), "{:?}", last_error(&w));
    assert!(text(&w).contains("n[Note Num]t"), "{}", text(&w));
}

/// A table block stays on after a command that formats its cells, as in
/// 6.2 (CALENDAR.WPM sets several attributes of one block); "no border"
/// of a table leaves single lines at its edge.
#[test]
fn a_table_block_stays_after_formatting_its_cells() {
    let t = run("TableCreate(3;1)\nTableBlockOn\nPosTableRowEnd\nTableCellAttributeOn(Bold!)\nTableCellJustification(Center!)\nBlockOff\nType(\"z\")");
    // (every cell of the block: the block was still there for the second command)
    assert_eq!(t.matches("Just:Center").count(), 3, "{t}");
    assert_eq!(t.matches("Cell Attr:Bold").count(), 3, "{t}");
}

/// System variables answered from what the program keeps, and one it
/// cannot answer: the macro stops with a message that names it.
#[test]
fn system_variables_of_the_round_and_one_not_available() {
    assert_eq!(run("Type(?WP51CursorMovement+?HypertextActive)\nType(?DocSummaryKeywords+\"|\")"), "2|");
    let mut w = wp();
    start(&mut w, "Type(\"a\")\nx=?TempDocName\nType(\"b\")");
    assert_eq!(text(&w), "a");
    assert_eq!(last_error(&w).as_deref(), Some("System variable ?TempDocName is not available"));
}


// ------------------------------------------------- keyboards of 6.x, round 2.0.9 (review)

/// A keyboard of 6.x built here: each key with a macro (source) or a word
/// of the key table.
fn kb6(defs: &[(&str, Result<&str, u16>)]) -> crate::wpk::Keyboard {
    use crate::wpk::{KeyDef, Six};
    let defs: Vec<KeyDef> = defs
        .iter()
        .map(|(k, a)| {
            let key = crate::script_keys(k)[0];
            let six = match a {
                Ok(src) => Six::Macro(crate::mac6::encode(src)),
                Err(w) => Six::Word(*w),
            };
            KeyDef { six: Some(six), ..KeyDef::new(key, vec![], "") }
        })
        .collect();
    crate::wpk::parse(&crate::wpk::encode6(&defs).unwrap(), "T.WPK").unwrap()
}

/// The keys of CUAWPW52.WPK these tests need, with their macros as 6.2
/// ships them (shortened where they ask for things the tests do not use).
fn cua_like() -> crate::wpk::Keyboard {
    kb6(&[
        ("{Enter}", Ok("ERROR(Off!) CANCEL(Off!)\nIF(?EditScreen AND ?KeyLeftShift OR ?KeyRightShift)\nHRt\nELSE\nEnterKey\nENDIF")),
        ("{Esc}", Ok("ERROR(Off!) CANCEL(Off!)\nIF(?EditScreen AND ?KeyCtrl)\nShellDlg\nELSE\nCancelKey\nENDIF")),
        ("{F3}", Ok("ERROR(Off!) CANCEL(Off!)\nIF(?EditScreen)\nFileSaveDlg\nELSE\nSwitchDlg\nENDIF")),
        ("{Left}", Ok("ERROR(Off!) CANCEL(Off!)\nLeftArrow")),
        ("{End}", Ok("ERROR(Off!) CANCEL(Off!)\nPosLineEnd")),
        ("{Del}", Ok("ERROR(Off!) CANCEL(Off!)\nIF(?EditScreen)\nDeleteCharNext\nELSE\nDeleteCharNext\nENDIF")),
        ("{Home}", Ok("ERROR(Off!) CANCEL(Off!)\nIF(?EditScreen)\nPosLineBeg\nCHAR(Key)\nIF(Key=-8184)\nPosLineVeryBeg\nELSE\nPRESSKEY(?KeyPressed)\nENDIF\nELSE\nHomeKey\nENDIF")),
        ("{Ctrl-j}", Ok("Type(\"<j>\")")),
        ("{Alt-q}", Ok("CHAR(k;\"?\") Type(\"[\"+k+\"|\"+?KeyPressed+\"|\"+?OriginalKey+\"]\")")),
        // GoToDlg, a command of 6.x on a key
        ("{Ctrl-g}", Err(0xE579)),
    ])
}

/// A session like 6.2 with a keyboard built here.
fn with_kb(kb: crate::wpk::Keyboard) -> Wp {
    let mut w = wp();
    let mut s = w.settings.clone();
    crate::compat::start_session(&mut s, true);
    s.apply(&mut w);
    w.alternate_keys = true;
    w.keyboard = Some(kb);
    w
}

/// Review item 1 (as the real 6.2 does it with CUAWPW52, measured): a key
/// macro plays at once also while the macro of another key waits for the
/// box it opened, and works in that box (CUA's Enter confirms the Save As
/// box CUA's F3 opened, its Esc cancels it, Left and Del edit the name);
/// nothing is left over for the document when the box is gone.
#[test]
fn key_macros_play_at_once_in_the_box_of_another_key_macro() {
    let dir = temp_dir("g2kb1");
    let file = dir.join("named.wpd");
    let mut w = with_kb(cua_like());
    kb_keys(&mut w, "\"abc def\"{Left}{Left}{Left}{F3}");
    assert!(w.has_screens() && is_running(&w), "{}", screen(&w));
    kb_keys(&mut w, &format!("\"{}x\"{{Left}}{{Del}}", file.display()));
    assert!(screen(&w).contains("named.wpd") && !screen(&w).contains("named.wpdx"), "{}", screen(&w));
    kb_keys(&mut w, "{Enter}");
    assert!(!w.has_screens() && !is_running(&w), "{}", screen(&w));
    assert!(file.is_file(), "{}", screen(&w));
    assert_eq!((text(&w).as_str(), w.ed_ref().cursor), ("abc def", 4));
    // Esc (CUA's CancelKey) closes the box; the keys after it work on the text again
    kb_keys(&mut w, "{F3}\"zz\"{Esc}");
    assert!(!w.has_screens() && !is_running(&w), "{}", screen(&w));
    assert_eq!((text(&w).as_str(), w.ed_ref().cursor), ("abc def", 4));
    kb_keys(&mut w, "{Del}{Left}\"Q\"");
    assert_eq!(text(&w), "abcQ ef");
    // a box of the macro's own: Enter is OK there, Esc cancels it (and the macro)
    let mut w = with_kb(cua_like());
    start(&mut w, "DLGCREATE(r;\"Box\";;;;30;6)\nDLGEND\nIF(r=0) Type(\"ok\") ENDIF");
    assert!(w.has_screens() && is_running(&w));
    kb_keys(&mut w, "{Enter}");
    assert!(!w.has_screens() && !is_running(&w), "{}", screen(&w));
    assert_eq!(text(&w), "ok");
    start(&mut w, "DLGCREATE(r;\"Box\";;;;30;6)\nDLGEND\nIF(r=-1) Type(\"-cancel\") ENDIF");
    kb_keys(&mut w, "{Esc}");
    assert!(!w.has_screens() && !is_running(&w), "{}", screen(&w));
    assert_eq!(text(&w), "ok-cancel");
    let _ = std::fs::remove_dir_all(&dir);
    crate::dlg::set(false);
}

/// PAUSE: the Cancel key ends the macro (measured in the real 6.2 with its
/// own keyboard: Esc in a PAUSE, then Enter is a hard return, the rest of
/// the macro never comes), also where a keyboard puts a macro on Esc; the
/// keyboard's key macros play in the pause (the real 6.2 opened CUA's
/// Ctrl+S Font box and Ctrl+G Go To there).
#[test]
fn cancel_ends_a_pause_and_key_macros_play_in_it() {
    let mut w = wp();
    start(&mut w, "Type(\"A\") PAUSE Type(\"B\")");
    keys(&mut w, "x");
    press(&mut w, Input::Func(Func::Cancel));
    assert!(!is_running(&w));
    keys(&mut w, "\n");
    assert_eq!(text(&w), "Ax\n");
    let mut w = with_kb(cua_like());
    start(&mut w, "Type(\"A\") PAUSE Type(\"B\")");
    kb_keys(&mut w, "{Ctrl-j}");
    assert!(is_running(&w));
    assert_eq!(text(&w), "A<j>");
    kb_keys(&mut w, "{Esc}");
    assert!(!is_running(&w), "{}", screen(&w));
    // (a keyboard with no macro on Enter: Enter ends the pause)
    let mut w = with_kb(kb6(&[("{Ctrl-j}", Ok("Type(\"<j>\")"))]));
    start(&mut w, "Type(\"A\") PAUSE Type(\"B\")");
    kb_keys(&mut w, "{Ctrl-j}{Enter}");
    assert!(!is_running(&w));
    assert_eq!(text(&w), "A<j>B");
}

/// Review item 3: the number CHAR gives for each key, as the real 6.2
/// gave them (test-out/wp62, run g2char1; its own keyboard).
#[test]
fn char_gives_each_key_its_number_of_6_2() {
    let mut w = wp();
    start(&mut w, "LABEL(a) CHAR(v;\"k\") Type(\" \"+v) GO(a)");
    kb_keys(&mut w, "\"a\"{Ctrl-b}{Ctrl-g}{Shift-F8}{Alt-F8}{Alt-f}{Ctrl-F8}{Home}{Del}{Tab}{Shift-Tab}{F3}{F11}{F12}{Ctrl-Enter}{Bksp}{Ins}{PgUp}{Ctrl-Home}{Enter}{Ctrl-d}{Left}{End}");
    assert_eq!(text(&w), " 97 -8155 -8062 -8141 -8129 -543 -8117 -8184 -8111 -8183 -8098 -7832 -8134 -8133 -8097 -8112 -8099 -8103 -8104 -8182 -8051 -8167 -8107");
    assert!(is_running(&w));
    // the Cancel key of the keyboard cancels the macro (as in the real 6.2)
    w.alternate_keys = true;
    kb_keys(&mut w, "{Esc}");
    assert!(!is_running(&w));
    // what a key typed ahead is known by: its own number, never another key's
    for (i, v) in [(Func::Format, -8141), (Func::AltLetter('F'), -543), (Func::Bold, -8155)] {
        assert_eq!(crate::mac6c::key_value(&Input::Func(i)), v, "{i:?}");
    }
    assert_eq!(crate::mac6c::key_value(&Input::Func(Func::Other(0x1234))), -1);
}

/// Review items 2 and 3: a key CUA gives a command (Ctrl+G: GoToDlg) or
/// leaves alone, pressed while CUA's Home waits for a second key: CHAR
/// reads it (Ctrl+G as -6791, as the real 6.2) and PRESSKEY does what the
/// key does (Go To opens; Ctrl+B is Bold, not Repeat Value; Shift+F8 the
/// Format box).
#[test]
fn keys_after_home_of_cua_do_what_they_do() {
    let mut w = with_kb(cua_like());
    kb_keys(&mut w, "{Alt-q}{Ctrl-g}");
    assert_eq!(text(&w), "[-6791|-6791|-8062]");
    let mut w = with_kb(cua_like());
    kb_keys(&mut w, "\"abc\"{Home}{Ctrl-g}");
    assert!(screen(&w).contains("Go to"), "{}", screen(&w));
    let mut w = with_kb(cua_like());
    kb_keys(&mut w, "\"abc\"{Home}{Ctrl-b}\"x\"");
    assert!(!is_running(&w) && !screen(&w).contains("Repeat"), "{}", screen(&w));
    assert!(text(&w).starts_with('[') && text(&w).matches('x').count() == 1 && text(&w).ends_with("abc"), "{}", text(&w));
    let mut w = with_kb(cua_like());
    kb_keys(&mut w, "\"abc\"{Home}{Shift-F8}");
    assert!(screen(&w).contains("Format") && !screen(&w).contains("Repeat"), "{}", screen(&w));
    // PRESSKEY of what CHAR gives: the command, the key
    let mut w = wp();
    start(&mut w, "PRESSKEY(-6791)");
    assert!(w.has_screens() && last_error(&w).is_none(), "{}", screen(&w));
    let mut w = wp();
    start(&mut w, "PRESSKEY(-8141)");
    assert!(w.has_screens() && last_error(&w).is_none(), "{}", screen(&w));
    crate::dlg::set(false);
}

/// Review item 4: a command for the text with the menu bar open closes
/// the menus first (the real 6.2 did so for CUA's End in the File menu);
/// in a box it presses the key there or does nothing.
#[test]
fn text_commands_close_the_menus_and_leave_a_box_alone() {
    let mut w = with_kb(cua_like());
    kb_keys(&mut w, "\"abc def\"{Left}{Left}{Left}");
    w.input(Input::Func(Func::MenuBar));
    assert!(w.has_screens());
    kb_keys(&mut w, "{End}");
    assert!(!w.has_screens(), "{}", screen(&w));
    assert_eq!(w.ed_ref().cursor, 7);
    // Table Edit (CUA's Del gives DeleteCharNext there): the key of Table Edit, the text stays
    let mut w = with_kb(cua_like());
    start(&mut w, "Type(\"x\") TableCreate(2;2) Type(\"in\")");
    let before = w.ed_ref().doc.els.clone();
    w.input(Input::Func(Func::Other(crate::keys::K62_TABLE_EDIT)));
    assert!(w.screens.last().is_some_and(|s| s.kind() == crate::ui::ScreenKind::Menu(298)), "{}", screen(&w));
    kb_keys(&mut w, "{Del}{End}");
    assert_eq!(w.docs[0].doc.els, before, "{}", screen(&w));
    crate::dlg::set(false);
}

/// Every product command run with a box over the text leaves the text,
/// its cursor and its block as they were (those that open the text of a
/// sub-editor aside, which the box's own items do too).
#[test]
fn no_command_changes_the_text_behind_a_box() {
    use std::cell::RefCell;
    use std::rc::Rc;
    let cwd = std::env::current_dir().unwrap();
    let files = names_in(&cwd);
    let mut bad = vec![];
    for src in generated_commands() {
        // (each command starts as a fresh program: what an earlier one copied is not there to paste)
        crate::clipboard::forget();
        let mut w = wp();
        keys(&mut w, "abc def\nghi");
        press(&mut w, Input::Func(Func::Up));
        let before = (w.ed_ref().doc.els.clone(), w.ed_ref().cursor, w.ed_ref().block_anchor);
        w.push(crate::mac6_ui::menu_list("T", vec!["a".into(), "b".into()], None, Rc::new(RefCell::new(None))));
        let _ = run_source(&mut w, "T", &src);
        for _ in 0..5000 {
            if !step(&mut w) {
                break;
            }
        }
        hyph_prompt_back();
        // (nor does it go to another document: the box belongs to this one)
        let e = &w.docs[0];
        if (e.doc.els.clone(), e.cursor, e.block_anchor) != before || w.cur != 0 {
            bad.push(src);
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
    // the files they made are in the test's folder (StyleSave(1)), none in the project
    assert!(crate::mac6c::sandbox::dir().join("1").is_file(), "{:?}", names_in(&crate::mac6c::sandbox::dir()));
    assert_eq!(names_in(&cwd), files);
    crate::dlg::set(false);
}

/// HyphenationPrompt(Never!) of `generated_commands` changes a setting that
/// all tests share, in memory and in the folder of their settings
/// (hyph_prompt.txt): back to When Required, the value it starts with.
fn hyph_prompt_back() {
    if crate::hyph::prompt_mode() != 1 {
        crate::hyph::set_prompt_setting(1);
    }
}

/// Every product command with a handler, without and with all its
/// parameters (each 1, or the first value of its list).
fn generated_commands() -> Vec<String> {
    let skip = ["ExitWordPerfect", "Shell", "InitialCodes", "DelayCodes"];
    let mut v = vec![];
    for c in crate::mac6_table::CMDS.iter().filter(|c| c.name.chars().any(|ch| ch.is_lowercase()) && crate::mac6c::has(c.name)) {
        if skip.iter().any(|k| c.name.contains(k)) {
            continue;
        }
        let args: Vec<String> = c.params.iter().map(|p| if p.en > 0 { crate::mac6_table::ENUMS[p.en as usize].first().map(|e| e.0.to_string()).unwrap_or("1".into()) } else { "1".into() }).collect();
        v.push(c.name.to_string());
        v.push(format!("{}({})", c.name, args.join(";")));
    }
    v
}

/// The names in a folder (to see that a test made nothing there).
fn names_in(d: &std::path::Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(d).map(|rd| rd.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect()).unwrap_or_default();
    v.sort();
    v
}

/// Review (round 2.0.9, K2) item 1: the same commands with nothing over
/// the text (FileSave, FileCopy, FileDelete, DirectoryCreate, StyleSave,
/// KeyboardCreate… all with the name 1): nothing is made, changed or
/// deleted outside the test's own folder.
#[test]
fn generated_commands_stay_in_the_test_folder() {
    let cwd = std::env::current_dir().unwrap();
    let files = names_in(&cwd);
    let mut bad = vec![];
    for src in generated_commands() {
        let mut w = wp();
        keys(&mut w, "abc def\nghi");
        let _ = run_source(&mut w, "T", &src);
        for _ in 0..5000 {
            if !step(&mut w) {
                break;
            }
        }
        hyph_prompt_back();
        if bad.is_empty() && names_in(&cwd) != files {
            bad.push(src);
        }
    }
    let d = crate::mac6c::sandbox::dir();
    assert!(d.join("1").is_file() && d.join("1.docx").is_file(), "{:?}", names_in(&d));
    assert!(bad.is_empty() && names_in(&cwd) == files, "{bad:?}: {:?}", names_in(&cwd));
    crate::dlg::set(false);
}

/// Review (round 2.0.9, K2) item 1: macro commands that write, copy,
/// rename, make or delete files work in the test's own folder only:
/// relative names land there, any other place is refused (the review found
/// `1` and `1.docx` of the test above in the project folder).
#[test]
fn file_commands_work_in_the_test_folder_only() {
    let cwd = std::env::current_dir().unwrap();
    let files = names_in(&cwd);
    let mut w = wp();
    start(
        &mut w,
        "Type(\"abc\") FileSave(\"k2rel.wpd\") StyleSave(\"k2rel.sty\") DirectoryCreate(\"k2sub\") FileCopy(\"k2rel.wpd\";\"k2sub\") FileMoveRename(\"k2rel.wpd\";\"k2moved.wpd\")\n\
         BlockOn(CharMode!) PosDocTop BlockSave(\"k2blk.wpd\") BlockOff KeyboardCreate(\"k2kb\")",
    );
    assert_eq!(last_error(&w), None);
    let d = crate::mac6c::sandbox::dir();
    for f in ["k2moved.wpd", "k2rel.sty", "k2sub/k2rel.wpd", "k2blk.wpd", "K2KB.WPK"] {
        assert!(d.join(f).is_file(), "{f}: {:?}", names_in(&d));
    }
    // a name outside the test's folder, also one that climbs out of it: refused, nothing made
    let out = std::env::temp_dir().join(format!("bsw51-k2-outside-{}.wpd", std::process::id()));
    let mut cases = vec![format!("FileSave(\"{}\")", out.display()), format!("DirectoryCreate(\"{}\")", cwd.join("k2dir").display())];
    // (a backslash is a separator on Windows only; elsewhere it is part of a name in the folder)
    if cfg!(windows) {
        cases.push("FileSave(\"..\\k2up.wpd\")".to_string());
    }
    cases.extend(["FileSave(\"../k2up.wpd\")", "FileCopy(\"k2moved.wpd\";\"../k2up.wpd\")", "StyleSave(\"../k2up.sty\")"].map(String::from));
    for src in cases {
        let mut w = wp();
        keys(&mut w, "x");
        start(&mut w, &src);
        assert!(last_error(&w).is_some_and(|e| e.contains("Outside the folder of the test")), "{src}: {:?}", last_error(&w));
    }
    assert!(!out.exists() && !d.parent().unwrap().join("k2up.wpd").exists() && !d.parent().unwrap().join("k2up.sty").exists());
    assert_eq!(names_in(&cwd), files);
}

/// Review (round 2.0.9, K2) item 2, as measured on the real 6.2 (CUAWPW52,
/// test-out/wp62/screens/k2h, k2i): the macro of a key that plays over a
/// macro waiting in PAUSEKEY lets that one wait on when it ends well
/// (CUA's Left and End); when its search finds nothing (CUA's Shift-F2,
/// SearchNext, with no ONNOTFOUND), the waiting macro ends with it.
#[test]
fn a_key_macro_that_fails_ends_the_macro_it_played_over() {
    let kb = || {
        kb6(&[
            ("{Shift-F2}", Ok("ERROR(Off!) CANCEL(Off!)\nIF(?EditScreen)\nSearchNext\nELSE\nSearchBackwardDlg\nENDIF")),
            ("{End}", Ok("ERROR(Off!) CANCEL(Off!)\nPosLineEnd")),
            ("{Left}", Ok("ERROR(Off!) CANCEL(Off!)\nLeftArrow")),
        ])
    };
    let waiting = "SearchString(\"zzz\") Type(\"A\") PAUSEKEY(TabKey) Type(\"B\") PAUSEKEY(TabKey) Type(\"C\")";
    let mut w = with_kb(kb());
    start(&mut w, waiting);
    kb_keys(&mut w, "\"q\"{Tab}{Left}{End}\"y\"{Tab}\"z\"");
    assert_eq!(text(&w), "AqByCz");
    assert!(!is_running(&w));
    let mut w = with_kb(kb());
    start(&mut w, waiting);
    kb_keys(&mut w, "\"q\"{Tab}{Shift-F2}");
    assert!(!is_running(&w));
    kb_keys(&mut w, "\"y\"{Tab}\"z\"");
    assert!(text(&w).starts_with("AqBy") && !text(&w).contains('C'), "{}", text(&w));
    // nothing is left over: the next macro waits and goes on as any
    start(&mut w, "Type(\"D\") PAUSEKEY(TabKey) Type(\"E\")");
    kb_keys(&mut w, "{End}{Tab}");
    assert!(text(&w).ends_with("DE") && !is_running(&w), "{}", text(&w));
    crate::dlg::set(false);
}

/// Review (round 2.0.9, K2) item 2: the macro of a key that plays over a
/// waiting macro is released in every way it ends (its end, RETURN, a box
/// it opened and waited for), and the waiting macro waits on; QUIT and an
/// error end both (as a search that finds nothing does in the real 6.2).
#[test]
fn a_key_macro_over_a_waiting_macro_is_released() {
    let kb = || {
        kb6(&[
            ("{Ctrl-j}", Ok("Type(\"j\")")),
            ("{Ctrl-r}", Ok("Type(\"r\") RETURN Type(\"never\")")),
            ("{Ctrl-s}", Ok("FileSaveDlg Type(\"s\")")),
            ("{Ctrl-q}", Ok("QUIT")),
            ("{Ctrl-e}", Ok("ASSIGN(x;STRNUM(\"a\"))")),
        ])
    };
    let waiting = "Type(\"A\") PAUSEKEY(TabKey) Type(\"B\")";
    for (keys, want) in [("{Ctrl-j}", "AjB"), ("{Ctrl-r}", "ArB"), ("{Ctrl-s}{Esc}", "AsB")] {
        let mut w = with_kb(kb());
        start(&mut w, waiting);
        kb_keys(&mut w, keys);
        assert!(is_running(&w) && !w.has_screens(), "{keys}: {}", screen(&w));
        kb_keys(&mut w, "{Tab}");
        assert_eq!(text(&w), want, "{keys}");
        assert!(!is_running(&w), "{keys}");
    }
    for k in ["{Ctrl-q}", "{Ctrl-e}"] {
        let mut w = with_kb(kb());
        start(&mut w, waiting);
        kb_keys(&mut w, k);
        assert!(!is_running(&w), "{k}");
        start(&mut w, "Type(\"D\") PAUSEKEY(TabKey) Type(\"E\")");
        kb_keys(&mut w, "{Ctrl-j}{Tab}");
        assert!(text(&w).ends_with("DjE") && !is_running(&w), "{k}: {}", text(&w));
    }
    crate::dlg::set(false);
}

/// Review (round 2.0.9, K2) item 2: every key whose macro waits, pressed
/// over macros that wait, starts one more; their number has a bound (the
/// key beyond it plays nothing and says so), and they all end again.
#[test]
fn macros_over_waiting_macros_have_a_bound() {
    let mut w = with_kb(kb6(&[("{Ctrl-j}", Ok("Type(\"j\") PAUSEKEY(TabKey) Type(\"k\")"))]));
    start(&mut w, "PAUSEKEY(TabKey) Type(\"end\")");
    for _ in 0..300 {
        kb_keys(&mut w, "{Ctrl-j}");
    }
    assert_eq!(last_error(&w).as_deref(), Some("Macros are nested too deeply"));
    let started = text(&w).matches('j').count();
    assert!((100..300).contains(&started), "{started}");
    let mut n = 0;
    while is_running(&w) && n < 400 {
        kb_keys(&mut w, "{Tab}");
        n += 1;
    }
    assert!(!is_running(&w) && n == started + 1, "{n} {started}");
    assert_eq!(text(&w).matches('k').count(), started);
    assert!(text(&w).ends_with("end"));
}

/// Review (round 2.0.9, K2) item 3: a box of a table (`Txn`) keeps to the
/// document it was opened on: OK or Cancel after a switch to another
/// document leaves that one's text and Undo alone (before, OK gave it the
/// first document's Undo, and Undo brought in the first document's text).
#[test]
fn a_table_box_keeps_to_its_document() {
    for ok in [true, false] {
        let mut w = wp();
        keys(&mut w, "one");
        let t = crate::tables::tblbox::Txn::new(&w);
        keys(&mut w, "!");
        assert!(w.switch_to(1));
        keys(&mut w, "two");
        if ok {
            t.commit(&mut w);
        } else {
            t.cancel(&mut w);
        }
        assert_eq!(text(&w), "two");
        while w.ed().undo() {}
        assert!(!text(&w).contains("one"), "{}", text(&w));
        assert!(w.switch_to(0));
        assert_eq!(text(&w), "one!");
    }
}

/// Review (round 2.0.9, K2) item 3: commands that go to, open, make or
/// close a document do nothing while a box or Table Edit is on top, also
/// from the macro of a key that plays in the box.
#[test]
fn no_other_document_under_a_box() {
    use std::cell::RefCell;
    use std::rc::Rc;
    for cmd in ["SwitchDoc(2)", "SwitchDoc", "WindowNext", "WindowPrevious", "FileNew", "Close", "CloseAllDocuments", "ClearDoc"] {
        let mut w = wp();
        keys(&mut w, "one");
        assert!(w.switch_to(1));
        keys(&mut w, "two");
        assert!(w.switch_to(0));
        w.push(crate::mac6_ui::menu_list("T", vec!["a".into()], None, Rc::new(RefCell::new(None))));
        start(&mut w, cmd);
        assert!(w.cur == 0 && text(&w) == "one" && w.has_screens(), "{cmd}");
        // in Table Edit too
        let mut w = with_kb(cua_like());
        keys(&mut w, "two");
        assert!(w.switch_to(1));
        start(&mut w, "TableCreate(2;2)");
        w.input(Input::Func(Func::Other(crate::keys::K62_TABLE_EDIT)));
        assert!(w.screens.last().is_some_and(|s| s.kind() == crate::ui::ScreenKind::Menu(298)), "{}", screen(&w));
        let before = w.ed_ref().doc.els.clone();
        start(&mut w, cmd);
        assert!(w.cur == 1 && w.ed_ref().doc.els == before, "{cmd} in Table Edit");
        crate::dlg::set(false);
    }
    // the macro of a key in a box
    let mut w = with_kb(kb6(&[("{Ctrl-w}", Ok("WindowNext"))]));
    keys(&mut w, "one");
    assert!(w.switch_to(1));
    keys(&mut w, "two");
    assert!(w.switch_to(0));
    w.push(crate::mac6_ui::menu_list("T", vec!["a".into()], None, Rc::new(RefCell::new(None))));
    kb_keys(&mut w, "{Ctrl-w}");
    assert!(w.cur == 0 && w.has_screens());
    w.close_menus();
    kb_keys(&mut w, "{Ctrl-w}");
    assert_eq!(w.cur, 1);
    crate::dlg::set(false);
}

/// Review item 5: the number of a note only in a note's text, also after
/// a macro opened a note before (its screen count told nothing).
#[test]
fn note_number_only_in_a_note() {
    let mut w = wp();
    start(&mut w, "FootnoteCreate\nType(\"n\")\nSubstructureExit");
    assert!(!w.has_screens());
    crate::subedit::open(&mut w, "Header A", vec![], false, |_, _| {});
    start(&mut w, "FootnoteNumberDisplay");
    assert_eq!(last_error(&w).as_deref(), Some("Not in the text of a footnote or endnote"));
    assert!(!text(&w).contains("Note Num"), "{}", text(&w));
}

/// Review item 6: a box of a macro with places and sizes out of all
/// measure is drawn, no arithmetic overflows.
#[test]
fn a_macro_box_with_absurd_places() {
    let mut w = wp();
    start(&mut w, "DLGCREATE(r;\"T\";;99999999999;-99999999999;99999999999;99999999999)\nDLGCONTROL(CtrlLabel!;;\"x\";;9999999999999;9999999999999;99999999999;9999999999)\nDLGCONTROL(CtrlText!;t;\"y\";;9223372036854775807;9223372036854775807;9223372036854775807;9223372036854775807)\nDLGEND");
    assert!(w.has_screens());
    let _ = screen(&w);
    press(&mut w, Input::Func(Func::Cancel));
    assert!(!is_running(&w));
}

/// The private copy's CUAWPW52.WPK (when it is there): the review's cases.
#[test]
fn cua_of_6_2_in_boxes_and_after_home() {
    if shipped_dir().is_none() {
        return;
    }
    let dir = temp_dir("g2cua");
    let file = dir.join("named.wpd");
    let mut w = with_keyboard("CUAWPW52.WPK").unwrap();
    kb_keys(&mut w, &format!("\"abc def\"{{Left}}{{Left}}{{Left}}{{F3}}\"{}\"{{Enter}}", file.display()));
    assert!(!w.has_screens() && !is_running(&w) && file.is_file(), "{}", screen(&w));
    kb_keys(&mut w, "{F3}\"hello\"{Esc}{Space}{Del}");
    assert!(!w.has_screens() && !is_running(&w), "{}", screen(&w));
    assert_eq!(text(&w), "abc  ef");
    for k in ["{Ctrl-g}", "{Alt-Del}", "{Ctrl-Ins}", "{Ctrl-y}", "{Shift-F8}", "{Alt-F8}"] {
        let mut w = with_keyboard("CUAWPW52.WPK").unwrap();
        kb_keys(&mut w, &format!("\"abc\"{{Home}}{k}"));
        assert!(!screen(&w).contains("Repeat") && (k != "{Ctrl-g}" || screen(&w).contains("Go to")), "{k}: {}", screen(&w));
    }
    let mut w = with_keyboard("CUAWPW52.WPK").unwrap();
    kb_keys(&mut w, "\"abc\"{Home}{Ctrl-b}\"x\"");
    assert!(text(&w).matches('x').count() == 1 && text(&w).starts_with('['), "{}", text(&w));
    let _ = std::fs::remove_dir_all(&dir);
    crate::dlg::set(false);
}

/// Found with the review (round 2.0.9, K2): a macro that ends after
/// SpecificSearchStringBegin without SpecificStringEnd (it forgot it, an
/// error, Cancel) leaves the user in the document they were in, not in
/// the scratch document the codes were put into.
#[test]
fn a_macro_without_specific_string_end_leaves_its_document() {
    for src in ["SpecificSearchStringBegin Type(\"x\")", "SpecificReplaceStringBegin Type(\"x\") ASSIGN(x;STRNUM(\"a\"))", "SpecificDeleteStringBegin QUIT"] {
        let mut w = wp();
        keys(&mut w, "abc");
        start(&mut w, src);
        assert!(!is_running(&w));
        assert_eq!((w.cur, text(&w).as_str()), (0, "abc"), "{src}");
        assert!(!w.doc_in_use(1), "{src}");
        // and the next macro starts afresh
        start(&mut w, "SpecificSearchStringBegin Type(\"b\") SpecificStringEnd PosDocTop SearchNext Type(\"!\")");
        assert_eq!((last_error(&w), text(&w)), (None, "ab!c".to_string()), "{src}");
    }
}

/// Issue 26: a daily reminder drawn with the SHOW commands, as the real
/// 6.2 draws it (measured): a negative place counts from the bottom or the
/// right (SHOWPOSITION(0;-1) is the status line), a text goes on at the
/// start of the next line, a place below the screen is its last line,
/// INDIRECT(9) is VAR9, a hard return inside a text is dropped, and
/// SHOWATTRON(ReverseOff!) is SHOWATTRON(Bold!) (the same number).  The
/// document and the menu bar stay; the key ends it and the screen is back.
#[test]
fn a_reminder_drawn_with_show_commands() {
    let mut w = wp();
    crate::dlg::set(true);
    w.settings.interface = "62".into();
    keys(&mut w, "document");
    start(
        &mut w,
        "SAVESTATE PERSISTALL AutoCodePlacement(Off!) WP51CursorMovement(On!) VARERRCHK(Off!)\n\
         ASSIGN(VAR9; \"Feed the cat.\") ASSIGN(VAR10; \"Water the\n plants.\")\n\
         FORNEXT(X; 9; 10; 1)\n SHOWPOSITION(0; -1) SHOWCODE(ClrLine!) SHOWATTRON(ReverseOff!) SHOWPOSITION(19; X) SHOWTEXT(INDIRECT(X))\nENDFOR\n\
         SHOWCODE(AttrNormal!) SHOWPOSITION(30; 7) SHOWTEXT(\"To\ndo\") SHOWPOSITION(-1; 3) SHOWTEXT(\"BB\")\n\
         SHOWPOSITION(5; -2) SHOWTEXT(\"AA\") SHOWPOSITION(3; 30) SHOWTEXT(\"DD\")\n\
         CHAR(VAR1) ASSIGN(VAR1; NTOC(VAR1)) DisplayRewrite",
    );
    assert!(is_running(&w) && last_error(&w).is_none(), "{:?}", last_error(&w));
    let (g, t) = shown(&w);
    assert!(t[0].contains("File  Edit") && t[1].contains("document"), "{t:#?}");
    assert_eq!(t[9], format!("{}Feed the cat.", " ".repeat(19)), "{t:#?}");
    assert_eq!(t[10], format!("{}Water the plants.", " ".repeat(19)), "{t:#?}");
    assert_eq!(t[7].trim(), "Todo", "{t:#?}");
    assert!(t[3].ends_with('B') && t[3].chars().count() == 80 && t[4] == "B", "{t:#?}");
    assert_eq!((t[23].as_str(), t[24].as_str()), ("     AA", "   DD"), "{t:#?}");
    let mut a = crate::doc::AttrSet::default();
    a.set(crate::doc::Attr::Bold, true);
    let (bold, normal) = (w.theme.for_attrs(a), w.theme.normal);
    assert_eq!((g.get(19, 9).unwrap().fg, g.get(30, 7).unwrap().fg), (bold.fg, normal.fg));
    keys(&mut w, "z");
    let (_, t) = shown(&w);
    assert!(!is_running(&w) && text(&w) == "document" && t[9].is_empty() && t[24].contains("Doc 1"), "{t:#?}");
}

#[test]
fn indirect_of_a_number_names_a_var_variable() {
    assert_eq!(run("ASSIGN(VAR9;\"n\") ASSIGN(VAR20;\"t\") X:=9 Type(INDIRECT(X)+INDIRECT(20)+INDIRECT(\"VAR9\"))"), "ntn");
    // system variables as the real 6.2 gave them (no network, no merge, Shell 4.0)
    assert_eq!(run("Type(\"\"+?NetworkType+\"|\"+?ShellVersionMajor+\".\"+?ShellVersionMinor+\"|\"+?MergeActive)"), "0|4.0|0");
}

/// A hard return inside a text of a macro document is not part of the
/// text (6.2 types "ab" for `Type("a[HRt]b")`; issue 26 had one inside
/// "Daily Re[HRt]minder"); outside texts and after a comment it ends the line.
#[test]
fn a_hard_return_inside_a_text_of_a_macro_document_is_dropped() {
    let mut d = vec![0xFF, b'W', b'P', b'C', 16, 0, 0, 0, 1, 0x0A, 2, 0, 0, 0, 0, 0];
    let parts: [&[u8]; 6] = [b"Type(\"a", b"b\") // say \"x", b"Type(\"\"\"c", b"d\")", b"X:=0.5\" Type(\"e", b"f\")"];
    for part in parts {
        d.extend_from_slice(part);
        d.push(0xCC);
    }
    let crate::mac6::Kind::Wp6(src) = crate::mac6::kind_of(&d) else { panic!() };
    // (the inch mark after a number opens no text)
    assert_eq!(src, "Type(\"a\u{1F}b\") // say \"x\nType(\"\"\"c\u{1F}d\")\nX:=0.5\" Type(\"e\u{1F}f\")\n");
    // (straight quotation marks whatever language another test has set)
    let mut w = wp();
    w.settings.ext.smart_quotes = false;
    start(&mut w, &src);
    assert!(!is_running(&w) && last_error(&w).is_none(), "{:?}", last_error(&w));
    assert_eq!(text(&w), "ab\"cdef");
    // the lines are still counted: an error names the line it is on
    let errs = crate::mac6::compile(&format!("{src}ENDWHILE\n"), &|_: &str| None).err().unwrap();
    assert_eq!(errs[0].line, 7, "{errs:?}");
}

/// The SHOW commands on very small screens and with places far outside:
/// no panic, the text stops at the end of the screen.
#[test]
fn show_places_outside_the_screen_are_safe() {
    for (c, r) in [(80, 25), (20, 6), (1, 1)] {
        let mut w = wp();
        w.resize(c, r);
        start(&mut w, "SHOWPOSITION(-99999; -99999) SHOWTEXT(\"x\") SHOWPOSITION(99999; 99999) SHOWTEXT(\"0123456789012345678901234567890\") SHOWCODE(PosRight!) SHOWCODE(ClrLine!) SHOWPOSITION(-1;-1) SHOWTEXT(\"yy\")");
        assert!(!is_running(&w));
    }
}

/// SHOWCODE's relative moves at the edges of the screen, as measured in the
/// real 6.2 on 80x25: Left at the start of a line goes to the end of the
/// line above (and stays at the top left corner), Right at the end of a
/// line to the start of the next, Up from the top line to the start of the
/// bottom line; Down, Right and NextLine below the bottom line move the
/// screen up one line (what was painted moves with it).
#[test]
fn show_moves_at_the_edges_as_in_6_2() {
    let painted = |src: &str| {
        let mut w = wp();
        start(&mut w, &format!("SHOWCODE(ClrScreen!) SHOWPOSITION(50;10) SHOWTEXT(\"Z\") {src} PAUSE"));
        assert!(is_running(&w) && last_error(&w).is_none(), "{src}: {:?}", last_error(&w));
        let (_, t) = shown(&w);
        let at: Vec<(usize, usize, char)> = t.iter().enumerate().flat_map(|(r, l)| l.chars().enumerate().filter(|(_, c)| *c != ' ').map(move |(c, ch)| (c, r, ch))).collect();
        keys(&mut w, "\n");
        at
    };
    assert_eq!(painted("SHOWPOSITION(9;24) SHOWCODE(PosDown!) SHOWTEXT(\"D\")"), vec![(50, 9, 'Z'), (9, 24, 'D')]);
    assert_eq!(painted("SHOWPOSITION(7;0) SHOWCODE(PosUp!) SHOWTEXT(\"B\")"), vec![(50, 10, 'Z'), (0, 24, 'B')]);
    assert_eq!(painted("SHOWPOSITION(60;3) SHOWCODE(PosUp!) SHOWCODE(PosUp!) SHOWCODE(PosUp!) SHOWCODE(PosUp!) SHOWTEXT(\"G\")"), vec![(50, 10, 'Z'), (0, 24, 'G')]);
    assert_eq!(
        painted("SHOWPOSITION(0;0) SHOWCODE(PosLeft!) SHOWTEXT(\"K\") SHOWPOSITION(0;5) SHOWCODE(PosLeft!) SHOWTEXT(\"A\") SHOWPOSITION(79;7) SHOWCODE(PosRight!) SHOWTEXT(\"C\")"),
        vec![(0, 0, 'K'), (79, 4, 'A'), (0, 8, 'C'), (50, 10, 'Z')]
    );
    assert_eq!(painted("SHOWPOSITION(79;24) SHOWCODE(PosRight!) SHOWTEXT(\"L\")"), vec![(50, 9, 'Z'), (0, 24, 'L')]);
    assert_eq!(painted("SHOWPOSITION(12;24) SHOWCODE(PosNextLine!) SHOWTEXT(\"N\")"), vec![(50, 9, 'Z'), (0, 24, 'N')]);
    // two moves past the edge: twice the move (the review's case: Left twice from column 1)
    assert_eq!(painted("SHOWPOSITION(1;10) SHOWCODE(PosLeft!) SHOWCODE(PosLeft!) SHOWTEXT(\"E\")"), vec![(79, 9, 'E'), (50, 10, 'Z')]);
    // without ClrScreen the editing screen moves up with it
    let mut w = wp();
    keys(&mut w, "\n\ndocument");
    let (_, before) = shown(&w);
    let row = before.iter().position(|l| l.contains("document")).unwrap();
    start(&mut w, "SHOWPOSITION(9;24) SHOWCODE(PosDown!) SHOWTEXT(\"D\") PAUSE");
    let (_, t) = shown(&w);
    assert!(t[row - 1].contains("document") && t[24].starts_with("         D"), "{t:#?}");
    keys(&mut w, "\n");
    assert!(!is_running(&w));
}

/// INDIRECT as measured in 6.2: a name that starts with a digit is one of
/// VAR (also from a text), a whole negative number counts back from 65536,
/// the text "-1" names -1, and a fraction names VAR2.5, which cannot be
/// assigned to.
#[test]
fn indirect_names_as_in_6_2() {
    assert_eq!(run("VAR1:=\"one\" Type(INDIRECT(\"1\")+INDIRECT(1)+INDIRECT(\"VAR1\")+INDIRECT(1.0))"), "oneoneoneone");
    assert_eq!(run("ASSIGN(INDIRECT(\"3\");\"three\") Type(VAR3+\"/\"+INDIRECT(3))"), "three/three");
    assert_eq!(run("ASSIGN(INDIRECT(-1);\"neg\") Type(INDIRECT(-1)+INDIRECT(0-1)+VAR65535)"), "negnegneg");
    let error = |src: &str| {
        let mut w = wp();
        start(&mut w, src);
        assert!(!is_running(&w));
        last_error(&w).unwrap_or_default()
    };
    assert_eq!(error("ASSIGN(INDIRECT(-1);\"neg\") Type(INDIRECT(\"-1\"))"), "Variable not assigned a value: -1");
    assert_eq!(error("Type(INDIRECT(-2))"), "Variable not assigned a value: VAR65534");
    assert_eq!(error("VAR1:=\"one\" Type(INDIRECT(\"01\"))"), "Variable not assigned a value: VAR01");
    assert_eq!(error("Type(INDIRECT(\"2.5\"))"), "Variable not assigned a value: VAR2.5");
    assert_eq!(error("Type(INDIRECT(\"10\"))"), "Variable not assigned a value: VAR10");
    assert_eq!(error("ASSIGN(INDIRECT(2.5);\"frac\")"), "Variable name expected");
}

/// A runtime error quotes the line it is on, also below a hard return
/// inside a text of a macro document (and never shows the mark of it).
#[test]
fn a_runtime_error_quotes_its_own_line_after_a_return_inside_a_text() {
    let mut w = wp();
    start(&mut w, "Type(\"a\u{1F}b\")\nX:=1\nType(Y)\nType(\"zzz\")\n");
    let m = w.message.clone().unwrap_or_default();
    assert!(m.contains("line 4") && m.ends_with("-- Type(Y)"), "{m}");
    let mut w = wp();
    start(&mut w, "X:=1\nType(\"a\u{1F}b\"+Y)\n");
    let m = w.message.clone().unwrap_or_default();
    let lines = ["X:=1", "Type(\"a", "b\"+Y)"];
    let n: usize = m.split("line ").nth(1).and_then(|r| r.split(':').next()).and_then(|n| n.parse().ok()).unwrap_or(0);
    assert!((2..=3).contains(&n) && m.ends_with(&format!("-- {}", lines[n - 1])) && !m.contains('\u{1F}'), "{m}");
}
