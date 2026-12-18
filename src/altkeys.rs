//! The Alt key on its own, as the window sees it (key down and key up):
//!
//! * Alt pressed and let go with nothing in between opens the menu bar
//!   (5.1: Setup, Display, Menu Options, 4 Alt Key Selects Pull-Down Menu;
//!   6.2: Screen Setup, Alt Key Activates Menus), and closes it again.
//! * Alt held while digits are typed on the number pad enters the character
//!   with that number when Alt is let go, as DOS and the real 5.1 do: the
//!   number taken modulo 256, the character of code page 437 (1-31 its
//!   pictures ☺☻♥…).  The digits are known by the place of the key, so
//!   Num Lock on or off does not matter.
//!
//! Alt with any other key, with Ctrl or Shift (AltGr arrives as Ctrl+Alt),
//! with a click, or across a change of window (Alt-Tab) does neither.
//! The window (`app.rs`) turns its events into the calls below; the
//! tests drive them directly.

/// A key as this needs to know it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    /// The (left) Alt key itself.
    Alt,
    /// A digit key of the number pad, by its place (Num Lock on or off).
    Pad(u8),
    /// Anything else.
    Other,
}

/// What the window should do with the key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Act {
    /// Its usual work.
    Pass,
    /// Nothing (a digit of a number being typed with Alt).
    Swallow,
    /// Open or close the menu bar (when Setup says so: the caller asks).
    MenuBar,
    /// Type this character.
    Char(char),
}

#[derive(Debug, Default)]
pub struct AltKeys {
    /// Alt is down and nothing else happened since.
    tap: bool,
    /// The number typed on the pad while Alt is down.
    num: Option<u32>,
}

impl AltKeys {
    /// A key went down; `ctrl`/`shift`: those are held; `alt`: Alt is held.
    pub fn press(&mut self, key: Key, repeat: bool, alt: bool, ctrl: bool, shift: bool) -> Act {
        match key {
            Key::Alt => {
                if !repeat {
                    self.tap = !ctrl && !shift;
                    self.num = None;
                }
                Act::Pass
            }
            Key::Pad(d) if alt && !ctrl => {
                self.tap = false;
                if !repeat {
                    // (DOS keeps the number in a byte; keep it small here too)
                    self.num = Some((self.num.unwrap_or(0) * 10 + d as u32) % 1000);
                }
                Act::Swallow
            }
            _ => {
                self.tap = false;
                self.num = None;
                Act::Pass
            }
        }
    }

    /// A key went up.
    pub fn release(&mut self, key: Key) -> Act {
        if key != Key::Alt {
            return Act::Pass;
        }
        let tap = std::mem::take(&mut self.tap);
        match self.num.take() {
            Some(n) => char_of(n).map_or(Act::Swallow, Act::Char),
            None if tap => Act::MenuBar,
            None => Act::Pass,
        }
    }

    /// A click, the window losing or getting the focus, or Windows taking
    /// a key for itself (Alt-F4 arrives as a close request): no tap.
    pub fn other(&mut self) {
        self.tap = false;
        self.num = None;
    }
}

/// Alt was pressed and let go alone: open the menu bar, or close it when
/// it is open, if Setup says so (true when something happened).  Over a
/// menu or a box of its own it does nothing.
pub fn tap(wp: &mut crate::ui::Wp) -> bool {
    if !wp.settings.alt_menu {
        return false;
    }
    let bar_open = wp.screens.last().is_some_and(|s| s.kind() == crate::menubar::KIND);
    if wp.has_screens() && !bar_open {
        return false;
    }
    wp.input(crate::keys::Input::Func(crate::keys::Func::MenuBar));
    true
}

/// The character DOS gives for Alt and the number `n` on the pad (code page
/// 437; the number modulo 256 as the BIOS keeps it; 0 gives nothing).
pub fn char_of(n: u32) -> Option<char> {
    const LOW: &str = "☺☻♥♦♣♠•◘○◙♂♀♪♫☼►◄↕‼¶§▬↨↑↓→←∟↔▲▼";
    match n % 256 {
        0 => None,
        b @ 1..=31 => LOW.chars().nth(b as usize - 1),
        127 => Some('⌂'),
        b @ 32..=126 => char::from_u32(b),
        b => crate::fileio::CP437_HIGH.chars().nth(b as usize - 128),
    }
}
