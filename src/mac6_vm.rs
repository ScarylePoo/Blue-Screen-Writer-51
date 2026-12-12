//! The interpreter of the 6.x macro language (see `mac6.rs`).
//!
//! How a macro runs: [`run_file`] / [`run_source`] compile the source and
//! push a frame onto the [`Vm`] that lives in `Wp::mac6` (it stays there
//! between macros: the persistent variables).  The event loop calls
//! [`step`]; every call runs one instruction, so the program stays alive
//! during an endless loop and Cancel stops it.  A command that puts a
//! screen up (a dialog of the macro, a `…Dlg` command, a prompt of the
//! program) makes the macro wait until that screen is gone; the keys go
//! to the screen meanwhile.  PAUSE lets the user work in the document
//! until Enter.
//!
//! A FUNCTION called inside an expression may itself show a dialog and
//! wait, so expressions cannot simply recurse: the instruction is given
//! up, the function runs as a frame of its own, its result is kept and
//! the instruction is run again with the result in place.

use crate::doc::{Attr, AttrSet};
use crate::keys::{Func, Input};
use crate::mac6::*;
use crate::ui::{ScreenKind, Wp};
use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::path::Path;
use std::rc::Rc;
use std::time::{Duration, Instant};

// ------------------------------------------------- the handler interface

/// Why a command did not do its work.
#[derive(Debug, Clone, PartialEq)]
pub enum Stop {
    /// A search found nothing (ONNOTFOUND).
    NotFound,
    /// ONERROR; the text is shown when no handler takes it.
    Error(String),
    Cancel,
}

pub type R = Result<Val, Stop>;
/// A product command.
pub type H = fn(&mut Wp, &Args) -> R;
/// A system variable.
pub type SV = fn(&mut Wp) -> Val;

pub fn ok() -> R {
    Ok(Val::Nil)
}

pub fn err<T>(msg: &str) -> Result<T, Stop> {
    Err(Stop::Error(msg.to_string()))
}

/// The parameters of a command, evaluated.
pub struct Args {
    pub v: Vec<Val>,
    /// 1200ths per default unit (DEFAULTUNITS).
    pub unit: f64,
}

impl Args {
    pub fn len(&self) -> usize {
        self.v.len()
    }
    /// Was parameter `i` given?
    pub fn has(&self, i: usize) -> bool {
        self.v.get(i).is_some_and(|v| !v.is_nil())
    }
    pub fn val(&self, i: usize) -> Val {
        self.v.get(i).cloned().unwrap_or(Val::Nil)
    }
    pub fn n(&self, i: usize) -> f64 {
        self.v.get(i).map(|v| v.num()).unwrap_or(0.0)
    }
    pub fn int(&self, i: usize) -> i64 {
        self.n(i).trunc() as i64
    }
    /// Integer with a default for an omitted parameter.
    pub fn int_or(&self, i: usize, d: i64) -> i64 {
        if self.has(i) { self.int(i) } else { d }
    }
    pub fn s(&self, i: usize) -> String {
        self.v.get(i).map(|v| v.text()).unwrap_or_default()
    }
    /// A measurement in 1200ths of an inch.
    pub fn wpu(&self, i: usize) -> i32 {
        self.v.get(i).map(|v| v.wpu(self.unit)).unwrap_or(0.0) as i32
    }
    pub fn wpu_or(&self, i: usize, d: i32) -> i32 {
        if self.has(i) { self.wpu(i) } else { d }
    }
    /// `On!`/`Off!` (an omitted parameter = `d`).
    pub fn on(&self, i: usize, d: bool) -> bool {
        if self.has(i) { self.n(i) != 0.0 } else { d }
    }
}

// --------------------------------------------------------------- the VM

#[derive(Default, Clone)]
struct Var {
    v: Option<Val>,
    arr: HashMap<i64, Val>,
}

type Vars = HashMap<String, Var>;

#[derive(PartialEq, Clone, Copy)]
enum FrameKind {
    Macro,
    Proc,
    Func,
}

struct Frame {
    prog: Rc<Program>,
    name: String,
    pc: usize,
    scope: u32,
    kind: FrameKind,
    locals: Vars,
    calls: Vec<usize>,
    handlers: [Option<(String, bool)>; 3],
    tmps: HashMap<usize, Val>,
    /// Results of the functions the instruction at `pc` has called so far.
    cache: Vec<Val>,
    cache_pos: usize,
    /// By-reference parameters: name here, variable of the caller.
    refs: Vec<(String, Target)>,
}

/// A variable to assign to, its index evaluated.
#[derive(Clone, Debug)]
pub struct Target {
    pub name: String,
    pub idx: Option<i64>,
}

/// What to do when the screens a command put up are gone.
enum After {
    Nothing,
    /// GETSTRING, MENULIST…: the answer goes to a variable (Cancel when none).
    Assign(Target, Rc<RefCell<Option<Val>>>),
    Dialog(Rc<RefCell<crate::mac6_ui::DlgState>>, Target),
}

enum Wait {
    None,
    Screens(usize, After),
    /// PAUSE: the user works until this key.
    Pause(Input),
    /// CHAR: one key.
    Char(Target),
    Until(Instant),
}

/// A macro that waited (for its box, in PAUSE, in WAIT) when the macro of
/// a key started over it: the real 6.2 plays a keyboard's key macro at
/// once, also then (CUA's Enter confirms the Save As box CUA's F3 opened),
/// never after the macro that waits.  Its frames, its wait and its
/// settings, given back when the key's macro is over.
struct Held {
    frames: usize,
    wait: Wait,
    heed: [bool; 3],
    speed: Duration,
    dlg_input: bool,
    pause_key: Input,
}

enum Ev {
    Stop(Stop),
    /// A function of the macro has to run first.
    Call(Box<Frame>),
    Quit,
}

impl From<Stop> for Ev {
    fn from(s: Stop) -> Ev {
        Ev::Stop(s)
    }
}

type E<T> = Result<T, Ev>;

const MAX_DEPTH: usize = 200;

pub struct Vm {
    frames: Vec<Frame>,
    globals: Vars,
    persist: Vars,
    wait: Wait,
    /// CANCEL / ERROR / NOTFOUND (On!): the condition is not ignored.
    heed: [bool; 3],
    speed: Duration,
    dlg_input: bool,
    var_check: bool,
    persist_all: bool,
    default_unit: f64,
    chain: Option<String>,
    typeahead: VecDeque<Input>,
    status: Option<String>,
    pause_key: Input,
    dlg: Option<crate::mac6_ui::DlgDef>,
    enum_ctx: (Option<usize>, usize),
    /// The message of the error that ended the last macro (for tests and the status line).
    pub last_error: Option<String>,
    /// SHOWTEXT and its companions paint here; drawn over the editing screen.
    show: Show,
    /// Instructions run since the last LOOK that found no key (a loop that
    /// only waits for a key is slowed down, so that it does not use a whole processor).
    since_look: u32,
    /// The recorder (Ctrl-F10 with 6.2-style macros).
    pub rec: Option<crate::mac6_ui::Recorder>,
    /// ?KeyPressed: the last key CHAR or LOOK took (for a key a keyboard
    /// of 6.x redefines: its word of the key table, as 6.2).
    pub key_pressed: i64,
    /// ?OriginalKey: the number of that key itself.
    original_key: i64,
    /// Macros that waited when the macro of a key started over them.
    held: Vec<Held>,
    /// ?NotFound: the last search of the macro found nothing.
    not_found: bool,
    /// ?DialogControl: the control that closed the macro's last dialog (-1: none).
    dialog_control: i64,
    /// SAVESTATE: reveal codes, typeover.
    saved: Option<(bool, bool)>,
}

impl Default for Vm {
    fn default() -> Vm {
        Vm {
            frames: vec![],
            globals: Vars::new(),
            persist: Vars::new(),
            wait: Wait::None,
            heed: [true; 3],
            speed: Duration::ZERO,
            dlg_input: false,
            var_check: true,
            persist_all: false,
            default_unit: WPU,
            chain: None,
            typeahead: VecDeque::new(),
            status: None,
            pause_key: Input::Func(Func::Enter),
            dlg: None,
            enum_ctx: (None, 0),
            last_error: None,
            show: Show::default(),
            since_look: 0,
            rec: None,
            key_pressed: 0,
            original_key: 0,
            held: Vec::new(),
            not_found: false,
            dialog_control: -1,
            saved: None,
        }
    }
}

fn up(s: &str) -> String {
    s.trim().to_uppercase()
}

impl Frame {
    fn new(prog: Rc<Program>, name: &str) -> Frame {
        Frame { prog, name: name.to_string(), pc: 0, scope: 0, kind: FrameKind::Macro, locals: Vars::new(), calls: vec![], handlers: [None, None, None], tmps: HashMap::new(), cache: vec![], cache_pos: 0, refs: vec![] }
    }
}

impl Vm {
    pub fn running(&self) -> bool {
        !self.frames.is_empty()
    }

    /// A persistent variable (tests, merges).
    pub fn persistent(&self, name: &str) -> Option<Val> {
        self.persist.get(&up(name)).and_then(|v| v.v.clone())
    }

    // ------------------------------------------------------ variables

    /// 1 local, 2 global, 3 persistent, 0 none: where the name is known.
    fn table_of(&self, name: &str) -> u8 {
        if self.frames.last().is_some_and(|f| f.locals.contains_key(name)) {
            1
        } else if self.globals.contains_key(name) {
            2
        } else if self.persist.contains_key(name) {
            3
        } else {
            0
        }
    }

    fn vars(&mut self, table: u8) -> &mut Vars {
        match table {
            2 => &mut self.globals,
            3 => &mut self.persist,
            _ => &mut self.frames.last_mut().expect("a frame").locals,
        }
    }

    fn get_var(&self, name: &str) -> Option<&Var> {
        self.frames.last().and_then(|f| f.locals.get(name)).or_else(|| self.globals.get(name)).or_else(|| self.persist.get(name))
    }

    fn read(&self, t: &Target) -> Option<Val> {
        let v = self.get_var(&t.name)?;
        match t.idx {
            None => v.v.clone(),
            Some(i) => v.arr.get(&i).cloned(),
        }
    }

    fn assign(&mut self, t: &Target, val: Val) {
        let mut table = self.table_of(&t.name);
        if table == 0 {
            table = if self.persist_all { 3 } else { 1 };
        }
        let var = self.vars(table).entry(t.name.clone()).or_default();
        match (t.idx, val) {
            (None, Val::Arr(a)) => {
                var.arr.clear();
                var.arr.insert(0, Val::Num(a.len() as f64));
                for (k, v) in a.iter().enumerate() {
                    var.arr.insert(k as i64 + 1, v.clone());
                }
            }
            (None, v) => var.v = Some(v),
            (Some(i), v) => {
                var.arr.insert(i, v);
            }
        }
    }

    fn declare(&mut self, table: u8, name: &str) {
        // (a variable moved to another table takes its value along)
        let old = match self.table_of(name) {
            0 => Var::default(),
            t if t == table => return,
            t => self.vars(t).remove(name).unwrap_or_default(),
        };
        self.vars(table).insert(name.to_string(), old);
    }

    // ---------------------------------------------------- expressions

    fn target(&mut self, wp: &mut Wp, e: &Expr) -> E<Target> {
        match e {
            Expr::Var(n, None) | Expr::WholeArr(n) => Ok(Target { name: up(n), idx: None }),
            Expr::Var(n, Some(i)) => {
                // (two dimensions share the one table of the array)
                let i = match self.eval(wp, i)? {
                    Val::Arr(v) => v.iter().fold(0i64, |k, x| k * 1_000_003 + x.int()),
                    v => v.int(),
                };
                Ok(Target { name: up(n), idx: Some(i) })
            }
            other => {
                // INDIRECT("name"), or an expression that gives the name
                let n = match other {
                    Expr::Call(f, a) if f.eq_ignore_ascii_case("INDIRECT") => match a.first() {
                        Some(Some(e)) => indirect_name(self.eval(wp, e)?),
                        _ => String::new(),
                    },
                    e => self.eval(wp, e)?.text(),
                };
                match n.split_once('[') {
                    Some((name, i)) => Ok(Target { name: up(name), idx: i.trim_end_matches(']').trim().parse().ok() }),
                    None => Ok(Target { name: up(&n), idx: None }),
                }
            }
        }
    }

    fn read_checked(&self, t: &Target) -> E<Val> {
        match self.read(t) {
            Some(v) => Ok(v),
            None if self.var_check => {
                let n = match t.idx {
                    Some(i) => format!("{}[{i}]", t.name),
                    None => t.name.clone(),
                };
                Err(Stop::Error(format!("Variable not assigned a value: {n}")).into())
            }
            None => Ok(Val::Str(String::new())),
        }
    }

    fn eval_args(&mut self, wp: &mut Wp, cmd: Option<usize>, a: &[Option<Expr>]) -> E<Vec<Val>> {
        let saved = self.enum_ctx;
        let mut v = Vec::with_capacity(a.len());
        for (k, e) in a.iter().enumerate() {
            self.enum_ctx = (cmd, k);
            v.push(match e {
                Some(e) => self.eval(wp, e),
                None => Ok(Val::Nil),
            });
            if v.last().is_some_and(|r| r.is_err()) {
                break;
            }
        }
        self.enum_ctx = saved;
        v.into_iter().collect()
    }

    fn eval(&mut self, wp: &mut Wp, e: &Expr) -> E<Val> {
        Ok(match e {
            Expr::Lit(v) => v.clone(),
            Expr::Var(..) => {
                let t = self.target(wp, e)?;
                self.read_checked(&t)?
            }
            Expr::WholeArr(n) => {
                let name = up(n);
                let Some(v) = self.get_var(&name) else { return Ok(Val::Arr(Rc::new(vec![]))) };
                let max = v.arr.keys().copied().max().unwrap_or(0).max(0);
                Val::Arr(Rc::new((1..=max).map(|i| v.arr.get(&i).cloned().unwrap_or(Val::Str(String::new()))).collect()))
            }
            Expr::SysVar(n) => self.sysvar(wp, n)?,
            Expr::Enum(n) => match enum_value(self.enum_ctx.0, self.enum_ctx.1, n) {
                Some(v) => Val::Num(v as f64),
                None => return Err(Stop::Error(format!("{n} is not a value of this command")).into()),
            },
            Expr::Arr(items) => {
                let mut v = Vec::with_capacity(items.len());
                for i in items {
                    v.push(self.eval(wp, i)?);
                }
                Val::Arr(Rc::new(v))
            }
            Expr::Un(op, a) => {
                let a = self.eval(wp, a)?;
                unary(*op, &a)
            }
            Expr::Bin(op, a, c) => {
                let a = self.eval(wp, a)?;
                let c = self.eval(wp, c)?;
                binary(*op, &a, &c).map_err(Stop::Error)?
            }
            Expr::Call(name, args) => self.call(wp, name, args)?,
        })
    }

    fn sysvar(&mut self, wp: &mut Wp, n: &str) -> E<Val> {
        let low = n.to_lowercase();
        match low.as_str() {
            "keypressed" => return Ok(Val::Num(self.key_pressed as f64)),
            "originalkey" => return Ok(Val::Num(self.original_key as f64)),
            "notfound" => return Ok(b(self.not_found)),
            // (no initials are kept here; no dialog of the program reports its number)
            "initials" => return Ok(Val::Str(String::new())),
            "dialogcontrol" => return Ok(Val::Num(self.dialog_control as f64)),
            "dialog" => return Ok(Val::Num(if crate::mac6c::in_dialog(wp) { 1.0 } else { -1.0 })),
            "entry" | "list" => return Ok(Val::Num(0.0)),
            "macrospeed" => return Ok(Val::Num(self.speed.as_millis() as f64 / 10.0)),
            _ => {}
        }
        match crate::mac6c::sysvar(&low) {
            Some(f) => Ok(f(wp)),
            None if is_sysvar(n) => Err(Stop::Error(format!("System variable ?{n} is not available")).into()),
            None => Err(Stop::Error(format!("?{n} is not a system variable")).into()),
        }
    }

    /// Call a PROCEDURE or FUNCTION of the macro: its result when it has
    /// run already (see the module text), else the frame to run.
    fn user_call(&mut self, wp: &mut Wp, name: &str, args: &[Option<Expr>]) -> Option<E<Val>> {
        let f = self.frames.last()?;
        let prog = f.prog.clone();
        let p = prog.procs.get(&up(name))?;
        // the parameters first: the functions called in them ran before this one
        let mut vals = Vec::with_capacity(p.params.len());
        for k in 0..p.params.len() {
            vals.push(match args.get(k) {
                Some(Some(a)) => match self.eval(wp, a) {
                    Ok(v) => Some(v),
                    Err(e) => return Some(Err(e)),
                },
                _ => None,
            });
        }
        let f = self.frames.last_mut().unwrap();
        if f.cache_pos < f.cache.len() {
            f.cache_pos += 1;
            return Some(Ok(f.cache[f.cache_pos - 1].clone()));
        }
        if self.frames.len() >= MAX_DEPTH {
            return Some(Err(Stop::Error("Procedures are nested too deeply".into()).into()));
        }
        let mut nf = Frame::new(prog.clone(), name);
        nf.pc = p.entry;
        nf.scope = p.scope;
        nf.kind = if p.func { FrameKind::Func } else { FrameKind::Proc };
        for (k, (pn, by_ref)) in p.params.iter().enumerate() {
            let (Some(Some(a)), Some(val)) = (args.get(k), vals[k].take()) else { continue };
            let mut var = Var::default();
            match val {
                Val::Arr(items) => {
                    var.arr.insert(0, Val::Num(items.len() as f64));
                    for (i, v) in items.iter().enumerate() {
                        var.arr.insert(i as i64 + 1, v.clone());
                    }
                }
                v => var.v = Some(v),
            }
            nf.locals.insert(pn.clone(), var);
            if *by_ref {
                if let Ok(t) = self.target(wp, a) {
                    nf.refs.push((pn.clone(), t));
                }
            }
        }
        Some(Err(Ev::Call(Box::new(nf))))
    }

    fn call(&mut self, wp: &mut Wp, name: &str, args: &[Option<Expr>]) -> E<Val> {
        if let Some(r) = self.user_call(wp, name, args) {
            return r;
        }
        let u = name.to_uppercase();
        if u == "EXISTS" {
            let Some(Some(e)) = args.first() else { return Ok(b(false)) };
            let t = self.target(wp, e)?;
            if self.read(&t).is_none() {
                return Ok(Val::Num(0.0));
            }
            return Ok(Val::Num(self.table_of(&t.name) as f64));
        }
        if u == "INDIRECT" {
            let t = self.target(wp, &Expr::Call(name.to_string(), args.to_vec()))?;
            return self.read_checked(&t);
        }
        let cmd = cmd_index(name);
        let a = Args { v: self.eval_args(wp, cmd, args)?, unit: self.default_unit };
        if let Some(v) = builtin_func(&u, &a) {
            return v.map_err(|m| Stop::Error(m).into());
        }
        match crate::mac6c::lookup(&name.to_lowercase()) {
            Some(h) => Ok(h(wp, &a)?),
            None if !crate::mac6::known_name(name) => Err(self.no_procedure(name)),
            None => Err(Stop::Error(format!("Macro command {name} is not available")).into()),
        }
    }

    /// A PROCEDURE or FUNCTION that is nowhere (a name the compiler let
    /// through for a USE): as the real 6.2, the macro ends with this
    /// error, whatever ONERROR says.
    fn no_procedure(&mut self, name: &str) -> Ev {
        for f in &mut self.frames {
            f.handlers[Cond::Error as usize] = None;
        }
        Stop::Error(format!("PROCEDURE/FUNCTION label not found: {name}")).into()
    }

    // ---------------------------------------------------- instructions

    fn jump_label(&mut self, name: &str) -> E<()> {
        let f = self.frames.last_mut().unwrap();
        match f.prog.label(f.scope, name) {
            Some(at) => {
                f.pc = at;
                Ok(())
            }
            None => Err(Stop::Error(format!("The label {name} is not defined")).into()),
        }
    }

    /// Leave the top frame (RETURN at its outer level, ENDPROC, the end of a file).
    fn pop_frame(&mut self, val: Val) {
        let Some(done) = self.frames.pop() else { return };
        if done.kind == FrameKind::Macro {
            return;
        }
        // by-reference parameters go back to the caller
        for (pn, t) in &done.refs {
            if let Some(v) = done.locals.get(pn) {
                match (&v.v, t.idx) {
                    (Some(val), _) => self.assign(t, val.clone()),
                    (None, None) if !v.arr.is_empty() => {
                        let table = self.table_of(&t.name).max(1);
                        self.vars(table).entry(t.name.clone()).or_default().arr = v.arr.clone();
                    }
                    _ => {}
                }
            }
        }
        if let Some(f) = self.frames.last_mut() {
            f.cache.push(val);
        }
    }

    /// One instruction of the top frame.
    fn exec(&mut self, wp: &mut Wp) -> E<()> {
        let f = self.frames.last_mut().unwrap();
        f.cache_pos = 0;
        let prog = f.prog.clone();
        let pc = f.pc;
        let Some(ins) = prog.ins.get(pc) else {
            self.pop_frame(Val::Nil);
            return Ok(());
        };
        let mut next = pc + 1;
        match ins {
            Ins::Nop => {}
            Ins::Cmd(name, args) => {
                // (the frame may be gone after NEST/QUIT-like commands: set pc first)
                if let Some(r) = self.user_call(wp, name, args) {
                    r?;
                } else if prog.label(self.frames.last().unwrap().scope, name).is_some() && args.is_empty() {
                    // Name() with a LABEL of that name is CALL(Name)
                    self.jump_label(name)?;
                    self.frames.last_mut().unwrap().calls.push(pc + 1);
                    return Ok(());
                } else {
                    self.command(wp, name, args)?;
                }
            }
            Ins::Assign(lv, e) => {
                let v = self.eval(wp, e)?;
                let t = self.target(wp, lv)?;
                // (6.2: ASSIGN(INDIRECT(2.5); …) names VAR2.5, which cannot be one)
                if matches!(lv, Expr::Call(f, _) if f.eq_ignore_ascii_case("INDIRECT")) && t.name.contains('.') {
                    return Err(Stop::Error("Variable name expected".into()).into());
                }
                self.assign(&t, v);
            }
            Ins::Jz(e, to) => {
                if !self.eval(wp, e)?.truth() {
                    next = *to;
                }
            }
            Ins::Jmp(to) => next = *to,
            Ins::Go(l) => {
                self.jump_label(l)?;
                self.frames.last_mut().unwrap().cache.clear();
                return Ok(());
            }
            Ins::Call(l) => {
                self.jump_label(l)?;
                let f = self.frames.last_mut().unwrap();
                f.calls.push(pc + 1);
                return Ok(());
            }
            Ins::Ret(e) => {
                let v = match e {
                    Some(e) => self.eval(wp, e)?,
                    None => Val::Nil,
                };
                let f = self.frames.last_mut().unwrap();
                match f.calls.pop() {
                    Some(to) => next = to,
                    None => {
                        self.pop_frame(v);
                        return Ok(());
                    }
                }
            }
            Ins::End => {
                self.pop_frame(Val::Nil);
                return Ok(());
            }
            Ins::Quit => return Err(Ev::Quit),
            Ins::On(c, l, call) => {
                self.frames.last_mut().unwrap().handlers[*c as usize] = Some((l.clone(), *call)).filter(|h| !h.0.is_empty());
            }
            Ins::Tmp(n, e) => {
                let v = self.eval(wp, e)?;
                self.frames.last_mut().unwrap().tmps.insert(*n, v);
            }
            Ins::ForTest(var, n, to) => {
                let t = self.target(wp, var)?;
                let v = self.read_checked(&t)?;
                let f = self.frames.last().unwrap();
                let (stop, step) = (f.tmps.get(n).cloned().unwrap_or(Val::Nil), f.tmps.get(&(n + 1)).cloned().unwrap_or(Val::Num(1.0)));
                let past = if step.num() >= 0.0 { Op::Gt } else { Op::Lt };
                if binary(past, &v, &stop).map_err(Stop::Error)?.truth() {
                    next = *to;
                }
            }
            Ins::ForStep(var, n) => {
                let t = self.target(wp, var)?;
                let v = self.read_checked(&t)?;
                let step = self.frames.last().unwrap().tmps.get(n).cloned().unwrap_or(Val::Num(1.0));
                let nv = binary(Op::Add, &v, &step).map_err(Stop::Error)?;
                self.assign(&t, nv);
            }
            Ins::Each(var, n, to) => {
                let f = self.frames.last().unwrap();
                let i = f.tmps.get(&(n + 1)).map(|v| v.int()).unwrap_or(1);
                let item = match f.tmps.get(n) {
                    Some(Val::Arr(a)) => a.get(i as usize - 1).cloned(),
                    Some(v) if i == 1 && !v.is_nil() => Some(v.clone()),
                    _ => None,
                };
                match item {
                    Some(v) => {
                        let t = self.target(wp, var)?;
                        self.assign(&t, v);
                        self.frames.last_mut().unwrap().tmps.insert(n + 1, Val::Num(i as f64 + 1.0));
                    }
                    None => next = *to,
                }
            }
            Ins::Case(n, exprs, to) => {
                let v = self.frames.last().unwrap().tmps.get(n).cloned().unwrap_or(Val::Nil);
                let mut hit = false;
                for e in exprs {
                    let c = self.eval(wp, e)?;
                    if binary(Op::Eq, &v, &c).map_err(Stop::Error)?.truth() {
                        hit = true;
                        break;
                    }
                }
                if !hit {
                    next = *to;
                }
            }
        }
        if let Some(f) = self.frames.last_mut() {
            f.pc = next;
            f.cache.clear();
        }
        Ok(())
    }

    /// The name inside the parentheses, as written (LOCAL(a;b), PAUSEKEY(EnterKey)).
    fn names(args: &[Option<Expr>]) -> Vec<String> {
        args.iter()
            .flatten()
            .filter_map(|e| match e {
                Expr::Var(n, _) | Expr::WholeArr(n) | Expr::Call(n, _) => Some(n.clone()),
                Expr::Lit(Val::Str(s)) => Some(s.clone()),
                _ => None,
            })
            .collect()
    }

    /// The names of LOCAL, GLOBAL, PERSIST and DISCARD: INDIRECT("name")
    /// names the variable its text names (6.2's own macros declare so).
    fn decl_names(&mut self, wp: &mut Wp, args: &[Option<Expr>]) -> E<Vec<String>> {
        let mut v = vec![];
        for e in args.iter().flatten() {
            match e {
                Expr::Call(f, _) if f.eq_ignore_ascii_case("INDIRECT") => v.push(self.target(wp, e)?.name),
                e => v.extend(Self::names(std::slice::from_ref(&Some(e.clone())))),
            }
        }
        Ok(v)
    }

    fn arg_target(&mut self, wp: &mut Wp, args: &[Option<Expr>], i: usize) -> E<Target> {
        match args.get(i) {
            Some(Some(e)) => self.target(wp, e),
            _ => Err(Stop::Error("A variable is missing".into()).into()),
        }
    }

    /// A command that is not a procedure of the macro: of the language, or a product command.
    fn command(&mut self, wp: &mut Wp, name: &str, args: &[Option<Expr>]) -> E<()> {
        let u = name.to_uppercase();
        let cmd = cmd_index(name);
        // commands that take names or variables, not values
        match u.as_str() {
            "LOCAL" | "GLOBAL" | "PERSIST" => {
                let table = match u.as_str() {
                    "LOCAL" => 1,
                    "GLOBAL" => 2,
                    _ => 3,
                };
                for n in self.decl_names(wp, args)? {
                    self.declare(table, &up(&n));
                }
                return Ok(());
            }
            "DISCARD" => {
                for n in self.decl_names(wp, args)? {
                    let n = up(&n);
                    let t = self.table_of(&n);
                    if t != 0 {
                        self.vars(t).remove(&n);
                    }
                }
                return Ok(());
            }
            "PAUSEKEY" | "PAUSECOMMAND" | "PAUSESET" => {
                let key = Self::names(args).first().and_then(|n| crate::mac6c::key_input(n)).unwrap_or(Input::Func(Func::Enter));
                if u == "PAUSESET" {
                    self.pause_key = key;
                } else {
                    self.wait = Wait::Pause(key);
                }
                return Ok(());
            }
            "GETSTRING" | "GETNUMBER" | "GETUNITS" => {
                let t = self.arg_target(wp, args, 0)?;
                let a = self.eval_args(wp, cmd, &args[1..])?;
                let s = |i: usize| a.get(i).map(|v| v.text()).unwrap_or_default();
                let kind = match u.as_str() {
                    "GETSTRING" => 0,
                    "GETNUMBER" => 1,
                    _ => 2,
                };
                let max = a.get(2).filter(|v| !v.is_nil() && kind == 0).map(|v| v.int().max(1) as usize);
                let cell = Rc::new(RefCell::new(None));
                let depth = wp.screens.len();
                wp.push(crate::mac6_ui::get_box(&s(1), &s(0), kind, max, self.default_unit, cell.clone()));
                self.wait = Wait::Screens(depth, After::Assign(t, cell));
                return Ok(());
            }
            "MENULIST" => {
                let t = self.arg_target(wp, args, 0)?;
                let a = self.eval_args(wp, cmd, &args[1..])?;
                let items: Vec<String> = match a.first() {
                    Some(Val::Arr(v)) => v.iter().map(|x| x.text()).collect(),
                    Some(v) => vec![v.text()],
                    None => vec![],
                };
                let title = a.get(1).map(|v| v.text()).unwrap_or_default();
                let pos = match (a.get(2), a.get(3)) {
                    (Some(x), Some(y)) if !x.is_nil() && !y.is_nil() => Some((x.int().max(0) as usize, y.int().max(0) as usize)),
                    _ => None,
                };
                let cell = Rc::new(RefCell::new(None));
                let depth = wp.screens.len();
                wp.push(crate::mac6_ui::menu_list(&title, items, pos, cell.clone()));
                self.wait = Wait::Screens(depth, After::Assign(t, cell));
                return Ok(());
            }
            "CHAR" => {
                let t = self.arg_target(wp, args, 0)?;
                let prompt = match args.get(1) {
                    Some(Some(e)) => self.eval(wp, e)?.text(),
                    _ => String::new(),
                };
                // a key typed ahead answers at once
                if let Some(k) = self.typeahead.pop_front() {
                    self.key_pressed = crate::mac6c::key_value(&k);
                    self.original_key = self.key_pressed;
                    self.assign(&t, Val::Num(self.key_pressed as f64));
                } else {
                    wp.message = Some(prompt);
                    self.wait = Wait::Char(t);
                }
                return Ok(());
            }
            "LOOK" => {
                let t = self.arg_target(wp, args, 0)?;
                let v = self.typeahead.pop_front().map(|k| crate::mac6c::key_value(&k)).unwrap_or(0);
                if v != 0 {
                    self.key_pressed = v;
                    self.original_key = v;
                } else {
                    if self.since_look < 64 {
                        self.wait = Wait::Until(Instant::now() + Duration::from_millis(4));
                    }
                    self.since_look = 0;
                }
                self.assign(&t, Val::Num(v as f64));
                return Ok(());
            }
            "DLGCREATE" => {
                let t = self.arg_target(wp, args, 0)?;
                let a = self.eval_args(wp, cmd, &args[1..])?;
                let opt = |i: usize| a.get(i).filter(|v| !v.is_nil()).map(|v| v.int());
                self.dlg = Some(crate::mac6_ui::DlgDef { result: t, title: a.first().map(|v| v.text()).unwrap_or_default(), style: opt(1).unwrap_or(0), x: opt(2), y: opt(3), w: opt(4), h: opt(5), controls: vec![] });
                return Ok(());
            }
            "DLGCONTROL" => {
                if self.dlg.is_none() {
                    return Err(Stop::Error("DLGCONTROL without DLGCREATE".into()).into());
                }
                let kind = match args.first() {
                    Some(Some(e)) => {
                        self.enum_ctx = (cmd, 0);
                        self.eval(wp, e)?.int()
                    }
                    _ => 0,
                };
                let (target, value) = match args.get(1) {
                    Some(Some(e)) if kind >= 9 => {
                        // a list: the array of that name
                        let name = match e {
                            Expr::Var(n, _) | Expr::WholeArr(n) => n.clone(),
                            _ => String::new(),
                        };
                        let items = self.eval(wp, &Expr::WholeArr(name.clone()))?;
                        let cur = self.read(&Target { name: up(&name), idx: None }).map(|v| v.int()).unwrap_or(1);
                        (Some(Target { name: up(&name), idx: None }), crate::mac6_ui::CtlVal::List(match items {
                            Val::Arr(v) => v.iter().map(|x| x.text()).collect(),
                            _ => vec![],
                        }, cur.max(1) as usize - 1))
                    }
                    Some(Some(e)) => {
                        let t = self.target(wp, e)?;
                        let v = self.read(&t);
                        (Some(t), crate::mac6_ui::CtlVal::of(kind, v, self.default_unit))
                    }
                    _ => (None, crate::mac6_ui::CtlVal::of(kind, None, self.default_unit)),
                };
                // (the variable was read above; it need not have a value)
                let mut rest = args.to_vec();
                if rest.len() > 1 {
                    rest[1] = None;
                }
                let a = self.eval_args(wp, cmd, &rest)?;
                let opt = |i: usize| a.get(i).filter(|v| !v.is_nil()).map(|v| v.int());
                let c = crate::mac6_ui::Ctl { kind, target, title: a.get(2).map(|v| v.text()).unwrap_or_default(), style: opt(3).unwrap_or(0), x: opt(4), y: opt(5), w: opt(6), h: opt(7), value };
                self.dlg.as_mut().unwrap().controls.push(c);
                return Ok(());
            }
            "DLGEND" => {
                let Some(def) = self.dlg.take() else { return Err(Stop::Error("DLGEND without DLGCREATE".into()).into()) };
                if def.style & 64 != 0 {
                    // DlgInactive!: the macro goes on; its text on the status line
                    let text: Vec<String> = def.controls.iter().filter(|c| c.kind == 0 && !c.title.is_empty()).map(|c| c.title.clone()).collect();
                    wp.message = Some(text.join(" "));
                    // (gone with the end of the macro, as the real 6.2's box)
                    self.status = wp.message.clone();
                    return Ok(());
                }
                let result = def.result.clone();
                let state = Rc::new(RefCell::new(crate::mac6_ui::DlgState::new(def)));
                let depth = wp.screens.len();
                wp.push(crate::mac6_ui::dialog(state.clone()));
                self.wait = Wait::Screens(depth, After::Dialog(state, result));
                return Ok(());
            }
            _ => {}
        }
        let a = Args { v: self.eval_args(wp, cmd, args)?, unit: self.default_unit };
        match u.as_str() {
            "DISPLAY" | "STEP" | "RUNUNATTENDED" | "SHELLASSIGN" | "SHELLMACRO" | "USERFUNCTION" | "SHOWCOLOR" | "MCV" => {}
            "PERSISTALL" => self.persist_all = true,
            "SPEED" => self.speed = Duration::from_millis((a.n(0).max(0.0) * 10.0) as u64),
            "WAIT" => self.wait = Wait::Until(Instant::now() + Duration::from_millis((a.n(0).clamp(0.0, 600.0) * 100.0) as u64)),
            "BEEP" => crate::mac6_ui::beep(),
            "CANCEL" => self.heed[0] = a.on(0, true),
            "ERROR" => self.heed[1] = a.on(0, true),
            "NOTFOUND" => self.heed[2] = a.on(0, true),
            "ASSERT" => {
                return Err(match a.int(0) {
                    0 => Stop::Cancel,
                    2 => Stop::NotFound,
                    _ => Stop::Error("ASSERT(ErrorCondition!)".into()),
                }
                .into());
            }
            "DLGINPUT" => self.dlg_input = a.on(0, true),
            "VARERRCHK" => self.var_check = a.on(0, true),
            "DEFAULTUNITS" => self.default_unit = unit_factor(a.int(0)).0,
            "PAUSE" => self.wait = Wait::Pause(self.pause_key.clone()),
            "PROMPT" => wp.message = Some(a.s(0)),
            "INPUT" => {
                wp.message = Some(a.s(0));
                self.wait = Wait::Pause(self.pause_key.clone());
            }
            "STATUSPROMPT" => {
                self.status = Some(a.s(0)).filter(|s| !s.is_empty());
                wp.message = self.status.clone();
            }
            "SHOWTEXT" => {
                let t = a.s(0);
                for _ in 0..a.int_or(1, 1).clamp(1, 2000) {
                    self.show.text(wp, &t);
                }
            }
            "SHOWPOSITION" => {
                self.show.at(wp, a.int(0), a.int(1));
                self.show.text(wp, &a.s(2));
            }
            "SHOWCODE" => self.show.code(wp, a.int(0)),
            "SHOWATTRON" | "SHOWATTROFF" => {
                let on = u == "SHOWATTRON";
                for i in 0..a.len() {
                    self.show.attr(a.int(i), on);
                }
            }
            "SAVESTATE" => self.saved = Some((wp.ed_ref().reveal, wp.ed_ref().typeover)),
            "CHAIN" => self.chain = Some(a.s(0)),
            "NEST" => {
                let name = a.s(0);
                if self.frames.len() >= MAX_DEPTH {
                    return Err(Stop::Error("Macros are nested too deeply".into()).into());
                }
                // the caller goes on after this command
                if let Some(f) = self.frames.last_mut() {
                    f.pc += 1;
                }
                match load(wp, &name) {
                    Ok(Loaded::Program(p, n)) => self.frames.push(Frame::new(p, &n)),
                    Ok(Loaded::Wp51(path)) => crate::wpm::run_file(wp, &path),
                    Err(m) => {
                        if let Some(f) = self.frames.last_mut() {
                            f.pc -= 1;
                        }
                        // a macro that cannot be played ends everything: ONERROR does not take it
                        for f in &mut self.frames {
                            f.handlers[Cond::Error as usize] = None;
                        }
                        return Err(Stop::Error(m).into());
                    }
                }
                // (pc was moved here: keep exec from moving it again)
                return Err(Ev::Call(Box::new(Frame::new(Rc::new(Program::default()), ""))));
            }
            "PRESSKEY" => {
                // the word of a key a keyboard of 6.x redefines (?KeyPressed of that key): what the key
                // does (its macro, then on); a command of 6.x no key has here: that command
                let v = a.int(0);
                let word = (-32768..0).contains(&v).then_some(v as i16 as u16);
                let played = word.and_then(|w| wp.keyboard.as_ref().and_then(|kb| kb.by_word(w)).cloned()).or_else(|| word.and_then(crate::wpk::word_action).filter(|a| matches!(a, crate::wpk::KeyAction::Macro6 { .. })).filter(|_| crate::mac6c::value_input(v).is_none()));
                match played {
                    Some(crate::wpk::KeyAction::Input(k)) => {
                        return self.product_done(wp, |wp| {
                            wp.input(k);
                            ok()
                        });
                    }
                    Some(crate::wpk::KeyAction::Macro6 { name, src: Ok(src) }) => {
                        if self.frames.len() >= MAX_DEPTH {
                            return Err(Stop::Error("Macros are nested too deeply".into()).into());
                        }
                        let prog = compile_for(wp, &src).map_err(|e| Stop::Error(first_error(&name, &e)))?;
                        if let Some(f) = self.frames.last_mut() {
                            f.pc += 1;
                        }
                        self.frames.push(Frame::new(Rc::new(prog), &name));
                        return Err(Ev::Call(Box::new(Frame::new(Rc::new(Program::default()), ""))));
                    }
                    Some(crate::wpk::KeyAction::Macro6 { name, src: Err(why) }) => return Err(Stop::Error(format!("The macro {name} of the keyboard cannot be played: {why}")).into()),
                    Some(crate::wpk::KeyAction::Macro { name, body }) => {
                        crate::wpm::run_body(wp, &name, body);
                        return Ok(());
                    }
                    _ => {}
                }
                if let Some(k) = crate::mac6c::value_input(v) {
                    self.product_done(wp, |wp| {
                        wp.input(k);
                        ok()
                    })?;
                }
            }
            _ => {
                let Some(h) = crate::mac6c::lookup(&name.to_lowercase()) else {
                    if !crate::mac6::known_name(name) {
                        return Err(self.no_procedure(name));
                    }
                    return Err(Stop::Error(format!("Macro command {name} is not available")).into());
                };
                // (a box, menu or prompt over the text: a command that would change it behind that does nothing)
                if crate::mac6c::held_off(wp, name) {
                    return Ok(());
                }
                // (?NotFound: whether the last search found nothing)
                let searches = u.starts_with("SEARCH") || u.starts_with("REPLACE");
                if searches {
                    self.not_found = false;
                }
                let r = self.product_done(wp, |wp| h(wp, &a));
                if searches && matches!(&r, Err(Ev::Stop(Stop::NotFound))) {
                    self.not_found = true;
                }
                r?;
            }
        }
        Ok(())
    }

    /// Run a product command and see what it left: a screen to wait for,
    /// a message of the program that means "not found" or an error.
    fn product_done(&mut self, wp: &mut Wp, f: impl FnOnce(&mut Wp) -> R) -> E<()> {
        let depth = wp.screens.len();
        let before = wp.message.take();
        let r = f(wp);
        let msg = wp.message.clone();
        if msg.is_none() {
            wp.message = before;
        }
        r?;
        match msg.as_deref() {
            Some(m) if m.contains("Not found") => {
                wp.message = None;
                return Err(Stop::NotFound.into());
            }
            Some(m) if m.starts_with("ERROR") => return Err(Stop::Error(m.to_string()).into()),
            _ => {}
        }
        if wp.screens.len() > depth && !self.dlg_input && wp.screens.last().is_some_and(|s| s.kind() != ScreenKind::SubEdit) {
            self.wait = Wait::Screens(depth, After::Nothing);
        } else if !self.speed.is_zero() {
            self.wait = Wait::Until(Instant::now() + self.speed);
        }
        Ok(())
    }

    /// A condition: ignored, taken by a handler, or the end of the macros.
    /// `advance`: the instruction at pc caused it and is over.
    fn raise(&mut self, wp: &mut Wp, stop: Stop, advance: bool) {
        let c = match &stop {
            Stop::Cancel => Cond::Cancel,
            Stop::Error(_) => Cond::Error,
            Stop::NotFound => Cond::NotFound,
        };
        if let Some(f) = self.frames.last_mut() {
            f.pc += usize::from(advance);
            f.cache.clear();
        }
        if !self.heed[c as usize] {
            return;
        }
        // the innermost frame that set a handler (not beyond the macro itself)
        let mut k = self.frames.len();
        let mut found = None;
        while k > 0 {
            k -= 1;
            if let Some(h) = self.frames[k].handlers[c as usize].clone() {
                found = Some((k, h));
                break;
            }
            if self.frames[k].kind == FrameKind::Macro {
                break;
            }
        }
        if let Some((k, (label, call))) = found {
            self.frames.truncate(k + 1);
            let f = self.frames.last_mut().unwrap();
            let prog = f.prog.clone();
            if let Some(at) = prog.label(f.scope, &label) {
                if call {
                    f.calls.push(f.pc);
                }
                f.pc = at;
                return;
            }
            if let Some(p) = prog.procs.get(&up(&label)) {
                let mut nf = Frame::new(prog.clone(), &label);
                nf.pc = p.entry;
                nf.scope = p.scope;
                nf.kind = FrameKind::Proc;
                self.frames.push(nf);
                return;
            }
        }
        let line = self.frames.last().map(|f| {
            let at = f.pc.saturating_sub(usize::from(advance)).min(f.prog.lines.len().saturating_sub(1));
            let n = f.prog.lines.get(at).copied().unwrap_or(0);
            (n, f.prog.source.get(n.saturating_sub(1) as usize).map(|s| s.trim().to_string()).unwrap_or_default(), f.name.clone())
        });
        // (also when the macro of a key that started over a waiting macro
        // raised it: the real 6.2 ends that one too, measured with CUA's
        // Shift-F2, a search that finds nothing, over a macro in PAUSEKEY)
        self.stop_all(wp);
        match stop {
            Stop::Error(m) => {
                let text = match line {
                    Some((n, src, name)) if n > 0 && src.chars().count() <= 40 => format!("ERROR: Macro {name}, line {n}: {m} -- {src}"),
                    Some((n, _, name)) if n > 0 => format!("ERROR: Macro {name}, line {n}: {m}"),
                    _ => format!("ERROR: Macro: {m}"),
                };
                self.last_error = Some(m);
                wp.flash(&text);
            }
            Stop::NotFound => wp.flash("* Not found *"),
            Stop::Cancel => {}
        }
    }

    fn stop_all(&mut self, wp: &mut Wp) {
        self.frames.clear();
        self.finish(wp);
        self.chain = None;
    }

    /// The macro of a key that started over a waiting macro is over: that
    /// one waits again, with its settings.
    fn give_back(&mut self) {
        while let Some(h) = self.held.last() {
            if self.frames.len() > h.frames {
                break;
            }
            let h = self.held.pop().unwrap();
            if self.frames.len() == h.frames {
                self.wait = h.wait;
            }
            (self.heed, self.speed, self.dlg_input, self.pause_key) = (h.heed, h.speed, h.dlg_input, h.pause_key);
        }
    }

    /// The last macro has ended: back to the defaults.
    fn finish(&mut self, wp: &mut Wp) {
        crate::mac6c_files::macros_ended(wp);
        self.wait = Wait::None;
        self.held.clear();
        self.heed = [true; 3];
        self.speed = Duration::ZERO;
        self.dlg_input = false;
        self.var_check = true;
        self.persist_all = false;
        self.default_unit = WPU;
        self.pause_key = Input::Func(Func::Enter);
        self.dlg = None;
        self.globals.clear();
        self.typeahead.clear();
        self.show = Show::default();
        if self.status.take().is_some() {
            wp.message = None;
        }
        if let Some((reveal, typeover)) = self.saved.take() {
            wp.ed().reveal = reveal;
            wp.ed().typeover = typeover;
        }
    }

    fn run_one(&mut self, wp: &mut Wp) -> bool {
        if self.frames.is_empty() {
            return false;
        }
        self.since_look = self.since_look.saturating_add(1);
        // the macro of a key that started over a waiting macro is over: that one waits again
        self.give_back();
        match std::mem::replace(&mut self.wait, Wait::None) {
            Wait::None => {}
            Wait::Screens(depth, after) => {
                if wp.screens.len() > depth {
                    self.wait = Wait::Screens(depth, after);
                    return false;
                }
                match after {
                    After::Nothing => {}
                    After::Assign(t, cell) => match cell.borrow_mut().take() {
                        Some(v) => self.assign(&t, v),
                        None => {
                            self.raise(wp, Stop::Cancel, false);
                            return true;
                        }
                    },
                    After::Dialog(state, result) => {
                        if state.borrow().aborted {
                            self.raise(wp, Stop::Cancel, false);
                            return true;
                        }
                        let st = state.borrow();
                        for (t, v) in st.results(self.default_unit) {
                            self.assign(&t, v);
                        }
                        self.dialog_control = st.closed_by;
                        self.assign(&result, Val::Num(st.closed_by as f64));
                    }
                }
            }
            Wait::Until(t) => {
                if Instant::now() < t {
                    self.wait = Wait::Until(t);
                    return false;
                }
            }
            w @ (Wait::Pause(_) | Wait::Char(_)) => {
                self.wait = w;
                return false;
            }
        }
        match self.exec(wp) {
            Ok(()) => {}
            Err(Ev::Call(f)) => {
                // (the empty frame of NEST only says "pc is set")
                if !f.prog.ins.is_empty() {
                    self.frames.push(*f);
                }
            }
            Err(Ev::Quit) => self.stop_all(wp),
            Err(Ev::Stop(s)) => self.raise(wp, s, true),
        }
        self.give_back();
        wp.ed().note_block();
        if let (Some(s), None) = (&self.status, &wp.message) {
            wp.message = Some(s.clone());
        }
        if self.frames.is_empty() {
            let chain = self.chain.take();
            self.finish(wp);
            if let Some(name) = chain {
                self.start_named(wp, &name);
            }
        }
        true
    }

    /// CHAR has read a key: its number, ?KeyPressed, ?OriginalKey.
    fn read_char(&mut self, wp: &mut Wp, t: &Target, value: i64, pressed: i64, original: i64) {
        self.key_pressed = pressed;
        self.original_key = original;
        self.assign(t, Val::Num(value as f64));
        wp.message = None;
    }

    /// Start a macro: over one that waits, it runs at once, with the
    /// settings of a macro of its own (`Held`).  False: too many macros
    /// are running already (a key held down over macros that wait).
    fn start_frame(&mut self, f: Frame) -> bool {
        if self.frames.len() >= MAX_DEPTH {
            return false;
        }
        if !self.frames.is_empty() && !matches!(self.wait, Wait::None) {
            self.held.push(Held {
                frames: self.frames.len(),
                wait: std::mem::replace(&mut self.wait, Wait::None),
                heed: std::mem::replace(&mut self.heed, [true; 3]),
                speed: std::mem::take(&mut self.speed),
                dlg_input: std::mem::replace(&mut self.dlg_input, false),
                pause_key: std::mem::replace(&mut self.pause_key, Input::Func(Func::Enter)),
            });
        }
        self.frames.push(f);
        true
    }

    fn start_named(&mut self, wp: &mut Wp, name: &str) {
        match load(wp, name) {
            Ok(Loaded::Program(p, n)) => self.frames.push(Frame::new(p, &n)),
            Ok(Loaded::Wp51(path)) => crate::wpm::run_file(wp, &path),
            Err(m) => {
                self.last_error = Some(m.clone());
                wp.flash(&format!("ERROR: {m}"));
            }
        }
    }

    fn on_key(&mut self, wp: &mut Wp, i: &Input) -> bool {
        match std::mem::replace(&mut self.wait, Wait::None) {
            Wait::Screens(d, a) => {
                self.wait = Wait::Screens(d, a);
                false
            }
            Wait::Pause(key) => {
                if *i == key {
                    return true;
                }
                // Cancel ends the macro (as in the real 6.2), unless a box opened in the pause takes it
                if *i == Input::Func(Func::Cancel) && self.heed[0] && !crate::mac6c::in_dialog(wp) {
                    self.raise(wp, Stop::Cancel, false);
                    return true;
                }
                self.wait = Wait::Pause(key);
                false
            }
            Wait::Char(t) => {
                let v = crate::mac6c::key_value(i);
                self.read_char(wp, &t, v, v, v);
                true
            }
            w => {
                self.wait = w;
                if *i == Input::Func(Func::Cancel) && self.heed[0] {
                    self.wait = Wait::None;
                    self.raise(wp, Stop::Cancel, false);
                    return true;
                }
                self.typeahead.push_back(i.clone());
                true
            }
        }
    }
}

/// The functions of the language (not EXISTS and INDIRECT, which take a variable).
fn builtin_func(u: &str, a: &Args) -> Option<Result<Val, String>> {
    let s = |i: usize| a.s(i);
    Some(Ok(match u {
        "STRLEN" => Val::Num(s(0).chars().count() as f64),
        "SUBSTR" => {
            let t: Vec<char> = s(0).chars().collect();
            let len = t.len() as i64;
            let mut start = a.int(1);
            if start < 0 {
                start = len + start + 1;
            }
            let start = (start.max(1) - 1).min(len);
            let n = if a.has(2) && a.int(2) >= 0 { a.int(2) } else { len };
            Val::Str(t[start as usize..(start + n).min(len) as usize].iter().collect())
        }
        "STRPOS" => {
            let (t, sub) = (s(0), s(1));
            Val::Num(t.find(&sub).filter(|_| !sub.is_empty()).map(|b| t[..b].chars().count() as f64 + 1.0).unwrap_or(0.0))
        }
        "STRNUM" => match parse_number(&s(0)) {
            Some(v) => Val::Num(v.num()),
            None => return Some(Err("Invalid parameter".into())),
        },
        "STRUNIT" => match parse_number(&s(0)) {
            Some(v) => Val::Unit(v.wpu(a.unit)),
            None => return Some(Err("Invalid parameter".into())),
        },
        "NUMSTR" => match a.val(0).as_num() {
            Some(Val::Unit(w)) if !a.has(1) => Val::Str(unit_text(w)),
            Some(v) if a.has(1) => Val::Str(format!("{:.*}", a.int(1).clamp(0, 15) as usize, v.num())),
            Some(v) => Val::Str(v.text()),
            None => return Some(Err("Invalid parameter".into())),
        },
        "UNITSTR" => Val::Str(unit_text_in(a.val(0).wpu(a.unit), a.int(1))),
        "TOUPPER" => Val::Str(s(0).to_uppercase()),
        "TOLOWER" => Val::Str(s(0).to_lowercase()),
        "CTON" | "KTON" => Val::Num(s(0).chars().next().map(crate::mac6c::char_value).unwrap_or(0) as f64),
        "NTOC" | "NTOK" => Val::Str(crate::mac6c::value_char(a.int(0)).map(|c| c.to_string()).unwrap_or_default()),
        "FRACTION" => Val::Num(a.n(0).fract()),
        "INTEGER" => Val::Num(a.n(0).trunc()),
        "SHELLVARIABLE" => Val::Str(String::new()),
        _ => return None,
    }))
}

// ------------------------------------------------------------ public API

pub enum Loaded {
    Program(Rc<Program>, String),
    Wp51(std::path::PathBuf),
}

/// The source of a macro file by name, looked for like any macro.
fn source_by_name(wp: &Wp, name: &str) -> Option<String> {
    let p = crate::macros::find_macro(wp, name)?;
    let d = std::fs::read(&p).ok()?;
    match file_kind(&p, &d) {
        Kind::Wp6(s) | Kind::Text(s) => Some(s),
        // a file in compiled form only (the coaches USE one): its decoded text
        Kind::Compiled => crate::mac6_dec::decompile(&d).ok(),
        _ => None,
    }
}

/// What a macro file holds.  A document in any format the program reads
/// (a macro that typed its own data macro and saved it) counts by its text.
fn file_kind(p: &Path, d: &[u8]) -> Kind {
    match kind_of(d) {
        Kind::Unknown => match crate::fileio::load_bytes(p, d, 0) {
            Ok(doc) if doc.els.iter().any(|e| matches!(e, crate::doc::El::Ch(_))) => Kind::Text(els_source(&doc.els)),
            _ => Kind::Unknown,
        },
        k => k,
    }
}

/// Compile a source; the errors as one message.
pub fn compile_for(wp: &Wp, src: &str) -> Result<Program, Vec<CompileError>> {
    compile(src, &|f| source_by_name(wp, f))
}

fn first_error(name: &str, errs: &[CompileError]) -> String {
    let e = &errs[0];
    let more = if errs.len() > 1 { format!(" (and {} more)", errs.len() - 1) } else { String::new() };
    format!("Macro {name}, line {}: {}{more}", e.line, e.msg)
}

fn load(wp: &Wp, name: &str) -> Result<Loaded, String> {
    let Some(p) = crate::macros::find_macro(wp, name) else { return Err(format!("File not found -- {}", crate::macros::macro_file_name(name))) };
    load_path(wp, &p)
}

fn load_path(wp: &Wp, p: &Path) -> Result<Loaded, String> {
    let d = std::fs::read(p).map_err(|e| format!("{e} -- {}", p.display()))?;
    let name = p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    match file_kind(p, &d) {
        Kind::Wp51 => Ok(Loaded::Wp51(p.to_path_buf())),
        Kind::Wp6(s) | Kind::Text(s) => match compile_for(wp, &s) {
            Ok(prog) => Ok(Loaded::Program(Rc::new(prog), name)),
            Err(errs) => Err(first_error(&name, &errs)),
        },
        // only the compiled form: its decoded text (mac6_dec)
        Kind::Compiled => match crate::mac6_dec::decompile(&d) {
            Ok(s) => compile_for(wp, &s).map(|prog| Loaded::Program(Rc::new(prog), name.clone())).map_err(|errs| first_error(&name, &errs)),
            Err(why) => Err(format!("Macro {name} is in compiled form only and cannot be played: {why}")),
        },
        Kind::Unknown => Err(format!("{} is not a macro", p.display())),
    }
}

/// The variable INDIRECT names, as measured in 6.2: a name that starts
/// with a digit is one of VAR (INDIRECT("1") and INDIRECT(1) are VAR1,
/// INDIRECT("01") VAR01, INDIRECT(2.5) VAR2.5); a whole negative number
/// counts back from 65536 (INDIRECT(-2) is VAR65534); a text is the name as
/// it is (INDIRECT("-1") is -1).
fn indirect_name(v: Val) -> String {
    let t = match v {
        Val::Num(x) if x.fract() == 0.0 && (-32768.0..0.0).contains(&x) => return format!("VAR{}", x as i64 + 65536),
        Val::Num(x) if x.fract() == 0.0 && (0.0..1e15).contains(&x) => return format!("VAR{}", x as i64),
        v => v.text(),
    };
    if t.starts_with(|c: char| c.is_ascii_digit()) { format!("VAR{t}") } else { t }
}

/// What the SHOW commands have painted: characters at screen places.
#[derive(Default, Clone)]
struct Show {
    cells: HashMap<(usize, usize), (char, AttrSet, bool)>,
    /// ClrScreen: nothing of the editing screen is seen.
    cleared: bool,
    /// The place of the next text (none yet: the bottom line).
    pos: Option<(usize, usize)>,
    attrs: AttrSet,
    reverse: bool,
    /// AttrMnemonic: the next character alone is bold.
    mnemonic: bool,
    saved: Option<Box<Show>>,
    /// Lines the screen has moved up (PosDown below the bottom line).
    scrolled: usize,
}

impl Show {
    fn place(&self, wp: &Wp) -> (usize, usize) {
        self.pos.unwrap_or((0, wp.rows.saturating_sub(1)))
    }

    /// A place on the screen: a negative number counts from the right or
    /// the bottom (6.2: SHOWPOSITION(0;-1) is the bottom line, (-1;3) the
    /// last column), one past the edge stays on the edge.
    fn at(&mut self, wp: &Wp, x: i64, y: i64) {
        let from_end = |v: i64, n: usize| {
            let n = n.max(1) as i64;
            (if v < 0 { n.saturating_add(v) } else { v }).clamp(0, n - 1) as usize
        };
        self.pos = Some((from_end(x, wp.cols), from_end(y, wp.rows)));
    }

    /// A text goes on at the start of the next line where the line ends
    /// (6.2), and stops at the end of the screen.
    fn text(&mut self, wp: &Wp, t: &str) {
        let (mut x, mut y) = self.place(wp);
        for c in t.chars().filter(|c| !c.is_control()) {
            if x >= wp.cols {
                if y + 1 >= wp.rows {
                    break;
                }
                (x, y) = (0, y + 1);
            }
            let mut a = self.attrs;
            if std::mem::take(&mut self.mnemonic) {
                a.set(Attr::Bold, true);
            }
            self.cells.insert((x, y), (c, a, self.reverse));
            x += 1;
        }
        if !t.is_empty() {
            self.pos = Some((x.min(wp.cols), y));
        }
    }

    fn attr(&mut self, n: i64, on: bool) {
        match n {
            16 => (0..16).filter_map(crate::mac6c::attr_of).for_each(|a| self.attrs.set(a, on)),
            17 => self.reverse = on,
            _ => {
                if let Some(a) = crate::mac6c::attr_of(n) {
                    self.attrs.set(a, on);
                }
            }
        }
    }

    /// The screen moves up one line (6.2 below the last line): the top line
    /// is gone, the bottom one is empty.
    fn scroll(&mut self) {
        self.cells = std::mem::take(&mut self.cells).into_iter().filter(|((_, y), _)| *y > 0).map(|((x, y), v)| ((x, y - 1), v)).collect();
        self.scrolled += 1;
    }

    /// The relative moves, as measured in 6.2 (80x25): Left at the start of
    /// a line goes to the end of the line above (stays at the top left),
    /// Right at the end to the start of the next line, Up from the top line
    /// to the start of the bottom line; Down, Right and NextLine below the
    /// bottom line move the screen up one line.
    fn code(&mut self, wp: &Wp, n: i64) {
        let (x, y) = self.place(wp);
        let (cols, rows) = (wp.cols.max(1), wp.rows.max(1));
        let (x, y) = (x.min(cols), y.min(rows - 1));
        let next_line = |s: &mut Self, x: usize| {
            if y + 1 < rows {
                s.pos = Some((x, y + 1));
            } else {
                s.scroll();
                s.pos = Some((x, rows - 1));
            }
        };
        match n {
            0 => self.at(wp, 0, 0),
            1 => next_line(self, 0),
            2 => self.at(wp, 0, y as i64),
            3 if x > 0 => self.pos = Some((x - 1, y)),
            3 if y > 0 => self.pos = Some((cols - 1, y - 1)),
            3 => self.pos = Some((0, 0)),
            4 if x + 1 < cols => self.pos = Some((x + 1, y)),
            4 => next_line(self, 0),
            5 if y > 0 => self.pos = Some((x.min(cols - 1), y - 1)),
            5 => self.pos = Some((0, rows - 1)),
            6 => next_line(self, x.min(cols - 1)),
            7 => {
                for c in x..wp.cols {
                    self.cells.insert((c, y), (' ', AttrSet::default(), false));
                }
            }
            8 => {
                self.cells.clear();
                self.cleared = true;
            }
            9 => {
                self.attrs = AttrSet::default();
                self.reverse = false;
            }
            10 => self.mnemonic = true,
            11 => self.reverse = true,
            12 => self.reverse = false,
            13 => {
                let mut copy = self.clone();
                copy.saved = None;
                self.saved = Some(Box::new(copy));
            }
            14 => {
                // (without a saved screen: the screen as the macro found it)
                let (attrs, reverse, pos) = (self.attrs, self.reverse, self.pos);
                *self = self.saved.take().map(|b| *b).unwrap_or_default();
                (self.attrs, self.reverse, self.pos) = (attrs, reverse, pos);
            }
            _ => {}
        }
    }
}

/// Paint what the SHOW commands of the running macro have put on the screen
/// (over the editing screen, under menus and boxes).
pub fn draw_show(wp: &Wp, g: &mut crate::grid::Grid) {
    let Some(vm) = wp.mac6.as_ref().filter(|v| v.running()) else { return };
    let sh = &vm.show;
    // the places the mouse clicks on the editing screen (drawn just before)
    // follow it: up with the screen, gone when nothing of it is seen
    if sh.cleared {
        wp.hits.borrow_mut().clear();
    } else if sh.scrolled > 0 {
        let n = sh.scrolled;
        wp.hits.borrow_mut().retain_mut(|h| match h.row.checked_sub(n) {
            Some(r) => {
                h.row = r;
                true
            }
            None => false,
        });
    }
    if !sh.cleared && sh.scrolled > 0 {
        // (what was on the screen moved up with it)
        let n = sh.scrolled.min(g.rows);
        for r in 0..g.rows {
            for c in 0..g.cols {
                let cell = if r + n < g.rows { g.get(c, r + n).copied() } else { None };
                match (cell, g.get_mut(c, r)) {
                    (Some(from), Some(to)) => *to = from,
                    (None, Some(to)) => {
                        let st = wp.theme.normal;
                        *to = crate::grid::Cell { ch: ' ', fg: st.fg, bg: st.bg, flags: st.flags };
                    }
                    _ => {}
                }
            }
        }
    }
    if sh.cleared {
        for r in 0..g.rows {
            g.fill_row(r, 0, g.cols, ' ', wp.theme.normal);
        }
        // the prompt of CHAR or STATUSPROMPT keeps its line
        if let Some(m) = &wp.message {
            g.text(0, g.rows - 1, m, wp.theme.normal);
        }
    }
    for (&(x, y), &(c, a, rev)) in &sh.cells {
        if x < g.cols && y < g.rows {
            let st = wp.theme.for_attrs(a);
            g.put(x, y, c, if rev { crate::grid::Style { fg: st.bg, bg: st.fg, flags: st.flags } } else { st });
        }
    }
}

fn with_vm<T>(wp: &mut Wp, f: impl FnOnce(&mut Vm, &mut Wp) -> T) -> T {
    let mut vm = wp.mac6.take().unwrap_or_default();
    let r = f(&mut vm, wp);
    // a macro started from inside a command: it runs as a nested one
    if let Some(mut other) = wp.mac6.take() {
        vm.frames.append(&mut other.frames);
    }
    wp.mac6 = Some(vm);
    r
}

/// Does this file hold a 6.x command macro (or its source as plain text)?
pub fn is_mac6(p: &Path) -> bool {
    std::fs::read(p).is_ok_and(|d| matches!(file_kind(p, &d), Kind::Wp6(_) | Kind::Text(_) | Kind::Compiled))
}

/// Play a 6.x macro file.
pub fn run_file(wp: &mut Wp, p: &Path) {
    match load_path(wp, p) {
        Ok(Loaded::Program(prog, name)) => {
            let started = with_vm(wp, |vm, _| {
                if vm.frames.is_empty() {
                    crate::mac6c_gfx::reset();
                }
                vm.last_error = None;
                vm.start_frame(Frame::new(prog, &name))
            });
            if !started {
                too_deep(wp);
            }
        }
        Ok(Loaded::Wp51(path)) => crate::wpm::run_file(wp, &path),
        Err(m) => {
            with_vm(wp, |vm, _| vm.last_error = Some(m.clone()));
            wp.flash(&format!("ERROR: {m}"));
        }
    }
}

/// Play a macro from its source text (also a macro of a 6.x keyboard).
pub fn run_source(wp: &mut Wp, name: &str, src: &str) -> Result<(), Vec<CompileError>> {
    let prog = compile_for(wp, src)?;
    let started = with_vm(wp, |vm, _| {
        if vm.frames.is_empty() {
            crate::mac6c_gfx::reset();
        }
        vm.last_error = None;
        vm.start_frame(Frame::new(Rc::new(prog), name))
    });
    if !started {
        too_deep(wp);
    }
    Ok(())
}

/// A macro that could not start: too many are running (each waits for the next).
fn too_deep(wp: &mut Wp) {
    let m = "Macros are nested too deeply".to_string();
    with_vm(wp, |vm, _| vm.last_error = Some(m.clone()));
    wp.flash(&format!("ERROR: {m}"));
}

/// Advance the running macro by one instruction.  False: idle, waiting or finished.
pub fn step(wp: &mut Wp) -> bool {
    if !wp.mac6.as_ref().is_some_and(|v| v.running()) || crate::wpm::is_running(wp) {
        return false;
    }
    with_vm(wp, |vm, wp| vm.run_one(wp))
}

/// Offer a key to the running macro.  True: taken.
pub fn feed_key(wp: &mut Wp, i: &Input) -> bool {
    if !wp.mac6.as_ref().is_some_and(|v| v.running()) {
        return false;
    }
    with_vm(wp, |vm, wp| vm.on_key(wp, i))
}

/// WAIT: when the macro wants to go on.
pub fn next_deadline(wp: &Wp) -> Option<Instant> {
    match wp.mac6.as_ref()?.wait {
        Wait::Until(t) if wp.mac6.as_ref()?.running() => Some(t),
        _ => None,
    }
}

/// The system variables the interpreter answers itself (see `Vm::sysvar`).
pub const VM_SYSVARS: &[&str] = &["keypressed", "originalkey", "notfound", "initials", "dialogcontrol", "dialog", "entry", "list", "macrospeed"];

/// A key pressed while a macro waits in CHAR: its number (`None`: a key
/// with no number, which CHAR lets pass, as 6.2 ignores it), ?KeyPressed,
/// ?OriginalKey; `cancel`: the key cancels (Esc of 6.2's own keyboard;
/// the real 6.2 ends the macro by it, CANCEL(Off!) aside).  True: taken.
pub fn give_char(wp: &mut Wp, value: Option<i64>, pressed: Option<i64>, original: Option<i64>, cancel: bool) -> bool {
    if !waits_for_char(wp) {
        return false;
    }
    with_vm(wp, |vm, wp| {
        if cancel && vm.heed[0] {
            vm.wait = Wait::None;
            vm.raise(wp, Stop::Cancel, false);
            return true;
        }
        let Some(v) = value else { return true };
        if let Wait::Char(t) = std::mem::replace(&mut vm.wait, Wait::None) {
            vm.read_char(wp, &t, v, pressed.unwrap_or(v), original.unwrap_or(v));
        }
        true
    })
}

/// Would the Cancel key end the running macro now (it waits in PAUSE or
/// WAIT, with nothing over the text)?  Then a keyboard's macro on the key
/// does not play: the key cancels the macro.
pub fn cancel_ends(wp: &Wp) -> bool {
    wp.mac6.as_ref().is_some_and(|v| v.running() && v.heed[0] && matches!(v.wait, Wait::Pause(_) | Wait::Until(_))) && !crate::mac6c::in_dialog(wp)
}

/// Is a macro waiting in CHAR for a key?  (Such a key is read as the key
/// itself, whatever a keyboard layout makes of it: the macro of a key that
/// waits for a second press of its key compares it with that key.)
pub fn waits_for_char(wp: &Wp) -> bool {
    wp.mac6.as_ref().is_some_and(|v| v.running() && matches!(v.wait, Wait::Char(_)))
}

pub fn is_running(wp: &Wp) -> bool {
    wp.mac6.as_ref().is_some_and(|v| v.running())
}

/// The error that ended the last macro.
#[cfg(test)]
pub fn last_error(wp: &Wp) -> Option<String> {
    wp.mac6.as_ref().and_then(|v| v.last_error.clone())
}
