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
    assert_eq!(run("GLOBAL(g) g:=5 Show()\nPROCEDURE Show() Type(g) g:=6 ENDPROC\nType(g)"), "56");
    assert_eq!(run("Type(Fact(5))\nFUNCTION Fact(n) IF(n<=1) RETURN(1) ENDIF RETURN(n*Fact(n-1)) ENDFUNC"), "120");
    assert_eq!(run("Type(Add(Twice(2);Twice(3))+Twice(1))\nFUNCTION Twice(a) RETURN(a*2) ENDFUNC\nFUNCTION Add(a;b) RETURN(a+b) ENDFUNC"), "12");
    assert_eq!(run("x:=1 Bump(&x) Type(x)\nPROCEDURE Bump(&v) v:=v+1 ENDPROC"), "2");
    assert_eq!(run("A:={4;5;6} Type(Sum(A[]))\nFUNCTION Sum(L[]) LOCAL(t;i) t:=0 FORNEXT(i;1;L[0]) t:=t+L[i] ENDFOR RETURN(t) ENDFUNC"), "15");
    // a label inside a procedure, a CALL inside it
    assert_eq!(run("P()\nPROCEDURE P() CALL(In) Type(\"b\") RETURN LABEL(In) Type(\"a\") RETURN ENDPROC Type(\"c\")"), "abc");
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
    start(&mut w, "Type(\"a\")\nSoundClipPlay(\"x\")\nType(\"b\")");
    assert_eq!(text(&w), "a");
    assert_eq!(last_error(&w).as_deref(), Some("Macro command SoundClipPlay is not available"));
    // ONERROR takes it, ERROR(Off!) ignores it
    assert_eq!(run("ONERROR(E) SoundClipPlay(\"x\") Type(\"b\")\nLABEL(E) Type(\"e\")"), "e");
    assert_eq!(run("ERROR(Off!) SoundClipPlay(\"x\") Type(\"b\")"), "b");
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
    let dir = std::path::Path::new("test-out/mac6/real");
    let mut names: Vec<_> = std::fs::read_dir(dir).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "WPD")).collect();
    names.sort();
    let mut report = String::new();
    for p in names {
        let real = match crate::fmt_wp6::read(&std::fs::read(&p).unwrap()) {
            Ok(d) => els_text(&d.els).replace("[Bookmark:QuickMark]", ""),
            Err(e) => format!("READ ERROR {e}"),
        };
        std::fs::write(p.with_extension("codes"), &real).unwrap();
        let src = std::fs::read_to_string(p.with_extension("src")).unwrap_or_default();
        let mut w = wp();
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
        report.push_str(&format!("{} {name}\n", if real == ours { "same" } else { "DIFF" }));
        if real != ours {
            report.push_str(&format!("  real: {real:?}\n  ours: {ours:?}\n"));
        }
    }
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
            out.push_str(&format!("{} {}\n", if crate::mac6c::has(c.name) { "+" } else { "-" }, c.name));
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
