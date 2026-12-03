//! XyWrite III / III Plus document reader.
//!
//! A XyWrite file is DOS text (code page 437) with embedded commands
//! between « (0xAE) and » (0xAF); a paragraph ends with CR LF.  Read:
//! the character modes («MDBO» bold, «MDUL» underline, «MDIT» italic,
//! «MDBU», «MDBI», «MDSU» superscript, «MDSD» subscript, «MDNM» normal),
//! «FC» / «FL» / «FR» / «JU» / «NJ» (centre, left, right, justified),
//! «PG» page break and «FNn…» footnotes, whose text stands inside the
//! command.  Every other command is dropped with what it holds.

use crate::doc::*;
use crate::fmt_build::Builder;
use crate::fmt_text::Enc;

const OPEN: u8 = 0xAE;
const CLOSE: u8 = 0xAF;
const KNOWN: [&[u8; 2]; 20] = [b"MD", b"FC", b"FL", b"FR", b"JU", b"NJ", b"PG", b"LM", b"RM", b"TS", b"FN", b"IP", b"LS", b"OF", b"RH", b"RF", b"PL", b"SZ", b"UF", b"PT"];

/// At least two commands, most of them known ones, and no binary data.
pub fn probe(bytes: &[u8]) -> bool {
    let b = &bytes[..bytes.len().min(65536)];
    if b.contains(&0) {
        return false;
    }
    let (mut known, mut other) = (0, 0);
    for (i, w) in b.windows(3).enumerate() {
        if w[0] == OPEN && w[1].is_ascii_uppercase() && w[2].is_ascii_uppercase() && b[i..b.len().min(i + 400)].contains(&CLOSE) {
            if KNOWN.iter().any(|k| k[..] == w[1..]) {
                known += 1;
            } else {
                other += 1;
            }
        }
    }
    known >= 2 && known >= other
}

/// The index behind the `»` that closes the command opened before `i`.
fn close_of(b: &[u8], mut i: usize) -> usize {
    let mut depth = 1;
    while i < b.len() {
        match b[i] {
            OPEN => depth += 1,
            CLOSE => {
                depth -= 1;
                if depth == 0 {
                    return i + 1;
                }
            }
            _ => {}
        }
        i += 1;
    }
    b.len()
}

fn parse(b: &[u8], out: &mut Builder, depth: u32) {
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        i += 1;
        match c {
            OPEN => {
                let end = close_of(b, i);
                let body = &b[i..end.saturating_sub(1).max(i)];
                i = end;
                let name: Vec<u8> = body.iter().take(4).map(|c| c.to_ascii_uppercase()).collect();
                match &name[..] {
                    [b'M', b'D', x, y] => {
                        let (bold, und, ital, sup, sub) = match &[*x, *y] {
                            b"BO" | b"BR" => (true, false, false, false, false),
                            b"UL" => (false, true, false, false, false),
                            b"BU" => (true, true, false, false, false),
                            b"IT" => (false, false, true, false, false),
                            b"BI" => (true, false, true, false, false),
                            b"SU" => (false, false, false, true, false),
                            b"SD" => (false, false, false, false, true),
                            _ => (false, false, false, false, false),
                        };
                        out.set(Attr::Bold, bold);
                        out.set(Attr::Underline, und);
                        out.set(Attr::Italic, ital);
                        out.set(Attr::Superscript, sup);
                        out.set(Attr::Subscript, sub);
                    }
                    [b'F', b'C'] => out.code_before_text(Code::Just(Justify::Center)),
                    [b'F', b'L'] | [b'N', b'J'] => out.code_before_text(Code::Just(Justify::Left)),
                    [b'F', b'R'] => out.code_before_text(Code::Just(Justify::Right)),
                    [b'J', b'U'] => out.code_before_text(Code::Just(Justify::Full)),
                    [b'P', b'G'] => out.page(),
                    [b'F', b'N', ..] if depth == 0 && body.len() > 2 => {
                        // «FN1text»: the number, then the text of the note
                        let t = &body[2..];
                        let skip = t.iter().take_while(|c| c.is_ascii_digit()).count();
                        let mut nb = Builder::new(out.font.clone());
                        parse(&t[skip..], &mut nb, depth + 1);
                        let els = nb.finish();
                        if !els.is_empty() {
                            out.note(NoteKind::Foot, els);
                        }
                    }
                    _ => {}
                }
            }
            b'\r' => {}
            b'\n' => out.para(),
            b'\t' => out.code_fmt(Code::Tab),
            0x0C => out.page(),
            0x1A => break,
            c if c < 0x20 => {}
            c => out.ch(crate::fmt_text::byte_char(c, Enc::Cp437)),
        }
    }
}

pub fn read(bytes: &[u8]) -> Result<Document, String> {
    let font = FontSpec { name: "Courier New".into(), size_cpt: 1200 };
    let mut b = Builder::new(font.clone());
    parse(bytes, &mut b, 0);
    Ok(b.into_document(font))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xywrite_text_modes_and_footnote() {
        let f = b"\xAELM5\xAF\xAERM70\xAF\xAEFC\xAF\xAEMDBO\xAFTitel\xAEMDNM\xAF\r\n\xAEFL\xAFGr\x81n und \xAEMDUL\xAFunterstrichen\xAEMDNM\xAF.\xAEFN1Die \xAEMDIT\xAFNote\xAEMDNM\xAF.\xAF\r\n\xAEPG\xAFSeite 2\r\n";
        assert!(probe(f));
        assert!(!probe(b"Er sagte \xAEHallo\xAF und \xAEGuten Tag\xAF.\r\n"));
        assert!(!probe(b"plain text\r\n"));
        assert_eq!(crate::fileio::sniff(f), crate::fileio::Kind::XyWrite);
        let d = read(f).unwrap();
        let text = crate::fmt_build::plain(&d.els);
        assert!(text.contains("Titel"), "{text}");
        assert!(text.contains("Grün und unterstrichen."), "{text}");
        assert!(text.contains("Seite 2"));
        assert!(!text.contains("LM5") && !text.contains("MDBO"));
        assert!(d.els.contains(&El::Code(Code::AttrOn(Attr::Bold))));
        assert!(d.els.contains(&El::Code(Code::AttrOn(Attr::Underline))));
        assert!(d.els.contains(&El::Code(Code::HPg)));
        assert!(d.init.justify == Justify::Center || d.els.contains(&El::Code(Code::Just(Justify::Center))));
        let note = d.els.iter().find_map(|e| match e {
            El::Code(Code::Note { els, .. }) => Some(crate::fmt_build::plain(els)),
            _ => None,
        });
        assert_eq!(note.as_deref().map(str::trim), Some("Die Note."));
    }
}
