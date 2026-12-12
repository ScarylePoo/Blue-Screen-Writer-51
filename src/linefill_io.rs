//! Lines, borders and fills in files: the compact text form the
//! project's own stream and extension attributes use, and the forms of
//! Word (WordprocessingML and DrawingML), RTF and OpenDocument.
//! (linefill.rs re-exports everything here.)
#![allow(dead_code)]

use crate::linefill::*;

// ======================================================== own text form
// Made of digits, letters and `# - , / :` only: safe inside the stream
// (`|`, `;`, new line) and inside an XML attribute.

fn col_str(c: Option<Rgb3>) -> String {
    c.map_or("-".into(), |(r, g, b)| format!("{r:02X}{g:02X}{b:02X}"))
}

fn col_from(s: &str) -> Option<Rgb3> {
    let v = u32::from_str_radix(s, 16).ok().filter(|_| s.len() == 6)?;
    Some(((v >> 16) as u8, (v >> 8) as u8, v as u8))
}

/// `2` or `2#FF0000`.
pub fn pen_to_str(p: Pen) -> String {
    match p.color {
        Some(_) => format!("{}#{}", p.style, col_str(p.color)),
        None => p.style.to_string(),
    }
}

pub fn pen_from_str(s: &str) -> Option<Pen> {
    let (a, c) = s.split_once('#').map_or((s, None), |(a, c)| (a, col_from(c)));
    Some(Pen { style: a.trim().parse().ok()?, color: c })
}

/// `kind,pct,fg,bg,angle` (kind: 0 none, 1 shade, 2 linear, 3 radial,
/// 4 rectangular, 10 + n pattern n).
pub fn fill_to_str(f: Fill) -> String {
    let k = match f.kind {
        FillKind::None => 0,
        FillKind::Shade => 1,
        FillKind::Linear => 2,
        FillKind::Radial => 3,
        FillKind::Rect => 4,
        FillKind::Pattern(n) => 10 + n as u32,
    };
    format!("{k},{},{},{},{}", f.pct, col_str(f.fg), col_str(f.bg), f.angle)
}

pub fn fill_from_str(s: &str) -> Option<Fill> {
    let p: Vec<&str> = s.split(',').collect();
    let kind = match p.first()?.trim().parse::<u32>().ok()? {
        0 => FillKind::None,
        1 => FillKind::Shade,
        2 => FillKind::Linear,
        3 => FillKind::Radial,
        4 => FillKind::Rect,
        n if n >= 10 => FillKind::Pattern((n - 10).min(PATTERN_NAMES.len() as u32 - 1) as u8),
        _ => return None,
    };
    let g = |i: usize| p.get(i).copied().unwrap_or("");
    Some(Fill { kind, pct: g(1).parse::<u8>().unwrap_or(0).min(100), fg: col_from(g(2)), bg: col_from(g(3)), angle: g(4).parse().unwrap_or(0) })
}

/// `l/r/t/b:fill:inside:outside:radius:dir,width,colour`.
pub fn deco_to_str(d: &Deco) -> String {
    let four = |v: [i32; 4]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",");
    // (the border style it uses: a seventh part, its name in hexadecimal
    // UTF-8 behind `N`; versions before 2.0.10 read six parts and pass it
    // over)
    let style = d.style.map(|n| format!(":N{}", n.bytes().map(|b| format!("{b:02X}")).collect::<String>())).unwrap_or_default();
    format!(
        "{}:{}:{}:{}:{}:{},{},{}{style}",
        d.sides.iter().map(|p| pen_to_str(*p)).collect::<Vec<_>>().join("/"),
        fill_to_str(d.fill),
        four(d.inside),
        four(d.outside),
        d.radius,
        d.shadow.dir,
        d.shadow.width,
        col_str(d.shadow.color)
    )
}

/// The name of a border style as `deco_to_str` writes it (`N` and hex).
fn style_from(s: &str) -> Option<&'static str> {
    let h = s.strip_prefix('N').filter(|h| h.len() % 2 == 0 && !h.is_empty())?;
    let bytes: Option<Vec<u8>> = (0..h.len()).step_by(2).map(|i| u8::from_str_radix(h.get(i..i + 2)?, 16).ok()).collect();
    let name = String::from_utf8(bytes?).ok().filter(|n| !n.trim().is_empty())?;
    Some(style_ref(&name))
}

pub fn deco_from_str(s: &str) -> Option<Deco> {
    let p: Vec<&str> = s.split(':').collect();
    let pens: Vec<Pen> = p.first()?.split('/').filter_map(pen_from_str).collect();
    let four = |s: &str| {
        let v: Vec<i32> = s.split(',').filter_map(|x| x.trim().parse().ok()).collect();
        <[i32; 4]>::try_from(v).unwrap_or([0; 4])
    };
    let g = |i: usize| p.get(i).copied().unwrap_or("");
    let sh: Vec<&str> = g(5).split(',').collect();
    Some(Deco {
        sides: <[Pen; 4]>::try_from(pens).ok()?,
        fill: fill_from_str(g(1)).unwrap_or_default(),
        inside: four(g(2)),
        outside: four(g(3)),
        radius: g(4).parse().unwrap_or(0),
        shadow: Shadow { dir: sh.first().and_then(|x| x.parse().ok()).unwrap_or(0), width: sh.get(1).and_then(|x| x.parse().ok()).unwrap_or(0), color: sh.get(2).and_then(|x| col_from(x)) },
        style: style_from(g(6)),
    })
}

/// A line style of the document: `name|width|pattern` with the stream's
/// escapes in the name.
pub fn linedef_to_str(d: &LineDef) -> String {
    format!("{}|{}|{}", crate::stream::esc(&d.name), d.width, d.pattern.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(","))
}

pub fn linedef_from_str(s: &str) -> Option<LineDef> {
    let p: Vec<&str> = s.split('|').collect();
    Some(LineDef { name: crate::stream::unesc(p.first()?), width: p.get(1)?.parse().ok()?, pattern: p.get(2).map(|x| x.split(',').filter_map(|v| v.parse().ok()).collect()).unwrap_or_default() })
}

// ================================================================= Word

pub fn hex6(c: Rgb3) -> String {
    format!("{:02X}{:02X}{:02X}", c.0, c.1, c.2)
}

pub fn hex_color(s: &str) -> Option<Rgb3> {
    col_from(s.trim().trim_start_matches('#'))
}

fn hex_u32(c: u32) -> String {
    format!("{:06X}", c & 0xFF_FFFF)
}

/// `w:val` and `w:sz` (eighths of a point) of a pen.
pub fn docx_pen_val(defs: &[LineDef], p: Pen) -> (&'static str, i32) {
    match p.style {
        NONE => ("nil", 0),
        SINGLE => ("single", 4),
        DOUBLE => ("double", 4),
        DASHED => ("dashed", 4),
        DOTTED => ("dotted", 4),
        THICK => ("single", 12),
        EXTRA_THICK => ("single", 24),
        THIN_THICK => ("thinThickSmallGap", 12),
        THICK_THIN => ("thickThinSmallGap", 12),
        s => match defs.get((s.max(USER) - USER) as usize) {
            Some(d) => (if d.pattern.is_empty() { "single" } else if d.pattern[0] <= 2 * d.width.max(1) { "dotted" } else { "dashed" }, (d.width * 48 / 100).clamp(2, 96)),
            None => ("single", 4),
        },
    }
}

/// One side of `w:pBdr`, `w:pgBorders`, `w:tblBorders` or `w:tcBorders`:
/// `<w:top w:val=… w:sz=… w:space=… w:color=…/>` (`space` in points).
pub fn docx_side(side: &str, defs: &[LineDef], p: Pen, space: u32, shadow: bool) -> String {
    let (val, sz) = docx_pen_val(defs, p);
    if p.style == NONE {
        return format!("<w:{side} w:val=\"nil\"/>");
    }
    let color = p.color.map_or("auto".to_string(), hex6);
    let sh = if shadow { " w:shadow=\"1\"" } else { "" };
    format!("<w:{side} w:val=\"{val}\" w:sz=\"{sz}\" w:space=\"{space}\" w:color=\"{color}\"{sh}/>")
}

/// The pen of a Word border: `w:val`, `w:sz`, `w:color`.
pub fn docx_pen(val: &str, sz: i32, color: &str) -> Pen {
    let v = val.to_ascii_lowercase();
    let style = if v.starts_with("thinthick") {
        THIN_THICK
    } else if v.starts_with("thickthin") {
        THICK_THIN
    } else {
        crate::docx::border_style(val, sz) as u8
    };
    Pen { style, color: hex_color(color).filter(|c| *c != (0, 0, 0)) }
}

const SHD_PATTERNS: [&str; 6] = ["horzStripe", "vertStripe", "diagStripe", "reverseDiagStripe", "horzCross", "pct25"];

/// `<w:shd …/>` of a fill ("" for none).  Shades are a flat colour;
/// patterns Word's own; of a gradient the colour halfway.
pub fn docx_shd(f: Fill) -> String {
    if f.is_none() {
        return String::new();
    }
    match f.kind {
        FillKind::Shade if f.fg.is_none() && f.bg.is_none() => format!("<w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"{}\"/>", crate::fmt_build::gray_hex(f.pct)),
        FillKind::Pattern(k) => format!("<w:shd w:val=\"{}\" w:color=\"{}\" w:fill=\"{}\"/>", SHD_PATTERNS[(k as usize).min(5)], f.fg.map_or("auto".into(), hex6), f.bg.map_or("auto".into(), hex6)),
        _ => format!("<w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"{}\"/>", hex_u32(fill_flat(&f))),
    }
}

/// The fill of a `w:shd`: its `w:val`, `w:color` and `w:fill`.
pub fn docx_shd_fill(val: &str, color: &str, fill: &str) -> Fill {
    let (fg, bg) = (hex_color(color), hex_color(fill));
    if let Some(k) = SHD_PATTERNS[..5].iter().position(|p| p.eq_ignore_ascii_case(val)).or(["thinHorzStripe", "thinVertStripe", "thinDiagStripe", "thinReverseDiagStripe", "thinHorzCross"].iter().position(|p| p.eq_ignore_ascii_case(val))) {
        return Fill { kind: FillKind::Pattern(k as u8), pct: 0, fg: fg.filter(|c| *c != (0, 0, 0)), bg: bg.filter(|c| *c != (255, 255, 255)), angle: 0 };
    }
    if let Some(p) = val.strip_prefix("pct").and_then(|n| n.parse::<u8>().ok()) {
        return Fill { kind: FillKind::Shade, pct: p.min(100), fg: fg.filter(|c| *c != (0, 0, 0)), bg: bg.filter(|c| *c != (255, 255, 255)), angle: 0 };
    }
    if val.eq_ignore_ascii_case("solid") {
        return match fg {
            None | Some((0, 0, 0)) => Fill::gray(100),
            c => Fill { kind: FillKind::Shade, pct: 100, fg: c, bg: None, angle: 0 },
        };
    }
    match bg {
        None | Some((255, 255, 255)) => Fill::default(),
        Some((r, g, b)) if r == g && g == b => Fill::gray(crate::fmt_build::gray_of_rgb(r, g, b).unwrap_or(0)),
        c => Fill { kind: FillKind::Shade, pct: 100, fg: c, bg: None, angle: 0 },
    }
}

// ------------------------------------------------------------ DrawingML

const EMU: i64 = 762; // EMU for one WPU

/// `<a:ln …>` for the outline of a shape or a line.
pub fn dml_ln(defs: &[LineDef], p: Pen, nominal: i32) -> String {
    dml_ln_total(defs, p, pen_strokes(defs, p, nominal).total)
}

/// `<a:ln …>` for a line that is `total` WPU across in all.
pub fn dml_ln_total(defs: &[LineDef], p: Pen, total: i32) -> String {
    if p.style == NONE {
        return "<a:ln><a:noFill/></a:ln>".into();
    }
    let s = pen_strokes_total(defs, p, total);
    let cmpd = match p.style {
        DOUBLE => " cmpd=\"dbl\"",
        THIN_THICK => " cmpd=\"thinThick\"",
        THICK_THIN => " cmpd=\"thickThin\"",
        _ => "",
    };
    let dash = match p.style {
        DASHED => "<a:prstDash val=\"dash\"/>",
        DOTTED => "<a:prstDash val=\"sysDot\"/>",
        _ if !s.pattern.is_empty() => {
            if s.pattern[0] <= 2 * s.total.max(1) {
                "<a:prstDash val=\"sysDot\"/>"
            } else {
                "<a:prstDash val=\"dash\"/>"
            }
        }
        _ => "",
    };
    format!("<a:ln w=\"{}\"{cmpd}><a:solidFill><a:srgbClr val=\"{}\"/></a:solidFill>{dash}</a:ln>", s.total as i64 * EMU, hex6(p.color.unwrap_or((0, 0, 0))))
}

fn xattr<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let pat = format!("{name}=\"");
    let a = tag.find(&pat)? + pat.len();
    Some(&tag[a..a + tag[a..].find('"')?])
}

/// The element `<name …>` … (to its end tag, or the tag itself when it
/// is empty) in `xml`.
fn xel<'a>(xml: &'a str, name: &str) -> Option<&'a str> {
    let mut from = 0;
    loop {
        let a = from + xml[from..].find(&format!("<{name}"))?;
        let rest = &xml[a + name.len() + 1..];
        if !rest.starts_with([' ', '>', '/']) {
            from = a + 1;
            continue;
        }
        let gt = a + xml[a..].find('>')?;
        if xml[..gt].ends_with('/') {
            return Some(&xml[a..=gt]);
        }
        let end = xml[a..].find(&format!("</{name}>")).map_or(xml.len(), |e| a + e + name.len() + 3);
        return Some(&xml[a..end]);
    }
}

fn dml_color(xml: &str) -> Option<Rgb3> {
    xel(xml, "a:srgbClr").and_then(|t| xattr(t, "val")).and_then(hex_color)
}

/// A graphics line as a DrawingML shape (`<a:graphic>` … for a drawing
/// `cx` × `cy` EMU): a straight line along the longer side, in the pen's
/// style and colour (`gray` % of it), `width` WPU across.
pub fn dml_line_graphic(defs: &[LineDef], p: Pen, gray: u8, width: i32, vertical: bool, cx: i64, cy: i64) -> String {
    let c = mix(0xFFFF_FFFF, argb(p.color, 0xFF00_0000), gray.min(100) as f64 / 100.0);
    let pen = Pen { style: p.style, color: Some(((c >> 16) as u8, (c >> 8) as u8, c as u8)) };
    let (off, ext) = if vertical { (format!("<a:off x=\"{}\" y=\"0\"/>", cx / 2), format!("<a:ext cx=\"0\" cy=\"{cy}\"/>")) } else { (format!("<a:off x=\"0\" y=\"{}\"/>", cy / 2), format!("<a:ext cx=\"{cx}\" cy=\"0\"/>")) };
    format!(
        "<a:graphic><a:graphicData uri=\"http://schemas.microsoft.com/office/word/2010/wordprocessingShape\"><wps:wsp><wps:cNvCnPr/><wps:spPr><a:xfrm>{off}{ext}</a:xfrm><a:prstGeom prst=\"line\"><a:avLst/></a:prstGeom>{}</wps:spPr><wps:bodyPr/></wps:wsp></a:graphicData></a:graphic>",
        dml_ln_total(defs, pen, width.max(1))
    )
}

/// The pen of an `<a:ln>` (None: there is no such element in `xml`).
pub fn dml_parse_ln(xml: &str) -> Option<Pen> {
    let ln = xel(xml, "a:ln")?;
    if ln.contains("<a:noFill") {
        return Some(Pen::OFF);
    }
    let head = &ln[..ln.find('>').unwrap_or(ln.len())];
    let w = xattr(head, "w").and_then(|v| v.parse::<i64>().ok()).unwrap_or(9525) / EMU;
    let dash = xel(ln, "a:prstDash").and_then(|t| xattr(t, "val")).unwrap_or("solid");
    let style = match xattr(head, "cmpd") {
        Some("dbl") => DOUBLE,
        Some("thinThick") => THIN_THICK,
        Some("thickThin") => THICK_THIN,
        _ if dash.to_ascii_lowercase().contains("dot") && !dash.to_ascii_lowercase().contains("dash") => DOTTED,
        _ if dash.to_ascii_lowercase().contains("dash") => DASHED,
        _ if w >= 42 => EXTRA_THICK,
        _ if w >= 21 => THICK,
        _ => SINGLE,
    };
    Some(Pen { style, color: dml_color(ln).filter(|c| *c != (0, 0, 0)) })
}

const DML_PATTERNS: [&str; 6] = ["horz", "vert", "upDiag", "dnDiag", "cross", "pct20"];

/// The fill of a shape: `<a:noFill/>`, `<a:solidFill>`, `<a:pattFill>`
/// or `<a:gradFill>` (linear with its angle; `path` circle or rect).
pub fn dml_fill(f: Fill) -> String {
    let (fg, bg) = (hex6(f.fg.unwrap_or((0, 0, 0))), hex6(f.bg.unwrap_or((255, 255, 255))));
    let stops = format!("<a:gsLst><a:gs pos=\"0\"><a:srgbClr val=\"{fg}\"/></a:gs><a:gs pos=\"100000\"><a:srgbClr val=\"{bg}\"/></a:gs></a:gsLst>");
    match f.kind {
        _ if f.is_none() => "<a:noFill/>".into(),
        FillKind::None => "<a:noFill/>".into(),
        FillKind::Shade => format!("<a:solidFill><a:srgbClr val=\"{}\"/></a:solidFill>", hex_u32(fill_flat(&f))),
        FillKind::Pattern(k) => format!("<a:pattFill prst=\"{}\"><a:fgClr><a:srgbClr val=\"{fg}\"/></a:fgClr><a:bgClr><a:srgbClr val=\"{bg}\"/></a:bgClr></a:pattFill>", DML_PATTERNS[(k as usize).min(5)]),
        // (DrawingML angles run clockwise, in 60000ths of a degree)
        FillKind::Linear => format!("<a:gradFill rotWithShape=\"1\">{stops}<a:lin ang=\"{}\" scaled=\"0\"/></a:gradFill>", (360 - f.angle as i64).rem_euclid(360) * 60000),
        FillKind::Radial | FillKind::Rect => format!(
            "<a:gradFill rotWithShape=\"1\">{stops}<a:path path=\"{}\"><a:fillToRect l=\"50000\" t=\"50000\" r=\"50000\" b=\"50000\"/></a:path></a:gradFill>",
            if f.kind == FillKind::Radial { "circle" } else { "rect" }
        ),
    }
}

/// The fill among the properties of a shape (None: nothing said).  The
/// outline's own fill (inside `<a:ln>`) is not it.
pub fn dml_parse_fill(xml: &str) -> Option<Fill> {
    // without the outline
    let mut x = xml.to_string();
    while let Some(ln) = xel(&x, "a:ln").map(|s| s.to_string()) {
        x = x.replacen(&ln, "", 1);
    }
    let rgb = |c: Option<Rgb3>, dflt: Rgb3| c.filter(|c| *c != dflt);
    if let Some(g) = xel(&x, "a:gradFill") {
        let cols: Vec<Rgb3> = g.split("<a:gs ").skip(1).filter_map(dml_color).collect();
        let (fg, bg) = (cols.first().copied(), cols.last().copied());
        let kind = match xel(g, "a:path").and_then(|p| xattr(p, "path")) {
            Some("circle") | Some("shape") => FillKind::Radial,
            Some(_) => FillKind::Rect,
            None => FillKind::Linear,
        };
        let ang = xel(g, "a:lin").and_then(|l| xattr(l, "ang")).and_then(|v| v.parse::<i64>().ok()).unwrap_or(0) / 60000;
        return Some(Fill { kind, pct: 100, fg: rgb(fg, (0, 0, 0)), bg: rgb(bg, (255, 255, 255)), angle: if kind == FillKind::Linear { (360 - ang).rem_euclid(360) as i16 } else { 0 } });
    }
    if let Some(p) = xel(&x, "a:pattFill") {
        let k = xattr(&p[..p.find('>').unwrap_or(p.len())], "prst").and_then(|v| DML_PATTERNS.iter().position(|n| *n == v)).unwrap_or(5);
        return Some(Fill { kind: FillKind::Pattern(k as u8), pct: 0, fg: rgb(xel(p, "a:fgClr").and_then(dml_color), (0, 0, 0)), bg: rgb(xel(p, "a:bgClr").and_then(dml_color), (255, 255, 255)), angle: 0 });
    }
    if let Some(s) = xel(&x, "a:solidFill") {
        return Some(match dml_color(s) {
            Some((r, g, b)) if r == g && g == b => Fill::gray(crate::fmt_build::gray_of_rgb(r, g, b).unwrap_or(0)),
            Some(c) => Fill { kind: FillKind::Shade, pct: 100, fg: Some(c), bg: None, angle: 0 },
            None => Fill::default(),
        });
    }
    x.contains("<a:noFill").then(Fill::default)
}

/// `<a:prstGeom>`: a rectangle, or one with round corners of `radius`
/// for a shape `w` × `h` (WPU).
pub fn dml_geom(radius: i32, w: i32, h: i32) -> String {
    if radius <= 0 {
        return "<a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom>".into();
    }
    let adj = (radius as i64 * 100000 / w.min(h).max(1) as i64).clamp(0, 50000);
    format!("<a:prstGeom prst=\"roundRect\"><a:avLst><a:gd name=\"adj\" fmla=\"val {adj}\"/></a:avLst></a:prstGeom>")
}

/// The corner radius an `<a:prstGeom prst="roundRect">` gives a shape
/// `w` × `h` (0: square corners).
pub fn dml_parse_radius(xml: &str, w: i32, h: i32) -> i32 {
    let Some(g) = xel(xml, "a:prstGeom").filter(|g| g.contains("prst=\"roundRect\"")) else { return 0 };
    let adj = xel(g, "a:gd").and_then(|t| xattr(t, "fmla")).and_then(|f| f.trim_start_matches("val ").trim().parse::<i64>().ok()).unwrap_or(16667);
    (adj * w.min(h) as i64 / 100000) as i32
}

/// `<a:effectLst>` with the drop shadow ("" for none).
pub fn dml_shadow(s: Shadow) -> String {
    if s.dir == 0 || s.width <= 0 {
        return String::new();
    }
    // lower right 45°, lower left 135°, upper left 225°, upper right 315°
    let dir = [45, 45, 135, 315, 225][(s.dir as usize).min(4)] * 60000;
    let dist = (s.width as f64 * 2f64.sqrt() * EMU as f64) as i64;
    format!("<a:effectLst><a:outerShdw dist=\"{dist}\" dir=\"{dir}\" algn=\"ctr\" rotWithShape=\"0\"><a:srgbClr val=\"{}\"/></a:outerShdw></a:effectLst>", hex6(s.color.unwrap_or((0, 0, 0))))
}

pub fn dml_parse_shadow(xml: &str) -> Shadow {
    let Some(o) = xel(xml, "a:outerShdw") else { return Shadow::default() };
    let head = &o[..o.find('>').unwrap_or(o.len())];
    let n = |k: &str| xattr(head, k).and_then(|v| v.parse::<i64>().ok()).unwrap_or(0);
    let dir = match (n("dir") / 60000).rem_euclid(360) {
        0..=89 => 1,
        90..=179 => 2,
        180..=269 => 4,
        _ => 3,
    };
    Shadow { dir, width: ((n("dist") as f64 / 2f64.sqrt() / EMU as f64).round() as i32).max(1), color: dml_color(o).filter(|c| *c != (0, 0, 0)) }
}

// ================================================================== RTF

/// The `\brdr…` words of a pen (style and width; the colour word
/// `\brdrcfN` is the caller's, who owns the colour table).
pub fn rtf_pen(defs: &[LineDef], p: Pen) -> String {
    match p.style {
        NONE => "\\brdrnone".into(),
        SINGLE => "\\brdrs\\brdrw10".into(),
        DOUBLE => "\\brdrdb\\brdrw10".into(),
        DASHED => "\\brdrdash\\brdrw10".into(),
        DOTTED => "\\brdrdot\\brdrw10".into(),
        THICK => "\\brdrs\\brdrw30".into(),
        EXTRA_THICK => "\\brdrs\\brdrw60".into(),
        THIN_THICK => "\\brdrtnthsg\\brdrw30".into(),
        THICK_THIN => "\\brdrthtnsg\\brdrw30".into(),
        s => match defs.get((s.max(USER) - USER) as usize) {
            // (twips: WPU / 60)
            Some(d) => format!("\\brdr{}\\brdrw{}", if d.pattern.is_empty() { "s" } else if d.pattern[0] <= 2 * d.width.max(1) { "dot" } else { "dash" }, (d.width / 6).clamp(5, 75)),
            None => "\\brdrs\\brdrw10".into(),
        },
    }
}

/// A pen style after one more `\brdr…` word of RTF (`None`: the word is
/// not one that changes the style).
pub fn rtf_pen_word(cur: u8, word: &str, param: Option<i32>) -> Option<u8> {
    Some(match word {
        "brdrs" | "brdrhair" => SINGLE,
        "brdrth" => THICK,
        "brdrdb" | "brdrtriple" | "brdrwavydb" => DOUBLE,
        "brdrdot" => DOTTED,
        "brdrnone" | "brdrnil" | "brdrtbl" => NONE,
        w if w.starts_with("brdrtnth") => THIN_THICK,
        w if w.starts_with("brdrthtn") => THICK_THIN,
        w if w.starts_with("brdrdash") => DASHED,
        "brdrw" if cur == SINGLE || cur == THICK || cur == EXTRA_THICK => match param.unwrap_or(10) {
            w if w >= 45 => EXTRA_THICK,
            w if w >= 23 => THICK,
            _ => SINGLE,
        },
        _ => return None,
    })
}

/// The shading words of a paragraph (`cell` false) or table cell
/// (`cell` true) for a fill; `color` gives the index of a colour in
/// the colour table (it adds the colour when it is new).
pub fn rtf_fill(f: Fill, cell: bool, color: &mut dyn FnMut(Rgb3) -> usize) -> String {
    if f.is_none() {
        return String::new();
    }
    let c = if cell { "cl" } else { "" };
    let rgb = |v: u32| ((v >> 16) as u8, (v >> 8) as u8, v as u8);
    match f.kind {
        FillKind::Pattern(k) => {
            let word = ["horiz", "vert", "fdiag", "bdiag", "cross", "dcross"][(k as usize).min(5)];
            let (fg, bg) = (color(f.fg.unwrap_or((0, 0, 0))), color(f.bg.unwrap_or((255, 255, 255))));
            format!("\\{c}bg{word}\\{c}cfpat{fg}\\{c}cbpat{bg}")
        }
        _ => format!("\\{c}cbpat{}", color(rgb(fill_flat(&f)))),
    }
}

/// The pattern a `\bg…` word of RTF names.
pub fn rtf_pattern_word(word: &str) -> Option<u8> {
    let w = word.strip_prefix("cl").unwrap_or(word).strip_prefix("bg")?;
    let w = w.strip_prefix("dk").unwrap_or(w);
    ["horiz", "vert", "fdiag", "bdiag", "cross", "dcross"].iter().position(|p| *p == w).map(|k| k as u8)
}

/// A fill from the RTF shading of a paragraph or cell: `\shading`
/// (hundredths of a percent), the pattern, `\cfpat` and `\cbpat` as
/// colours.
pub fn rtf_parse_fill(shading: i32, pattern: Option<u8>, fg: Option<Rgb3>, bg: Option<Rgb3>) -> Fill {
    let fgc = fg.filter(|c| *c != (0, 0, 0));
    let bgc = bg.filter(|c| *c != (255, 255, 255));
    if let Some(k) = pattern {
        return Fill { kind: FillKind::Pattern(k), pct: 0, fg: fgc, bg: bgc, angle: 0 };
    }
    if shading > 0 {
        return Fill { kind: FillKind::Shade, pct: (shading / 100).clamp(1, 100) as u8, fg: fgc, bg: bgc, angle: 0 };
    }
    match bg {
        None | Some((255, 255, 255)) => Fill::default(),
        Some((r, g, b)) if r == g && g == b => Fill::gray(crate::fmt_build::gray_of_rgb(r, g, b).unwrap_or(0)),
        c => Fill { kind: FillKind::Shade, pct: 100, fg: c, bg: None, angle: 0 },
    }
}

// ========================================================= OpenDocument

fn pt(wpu: i32) -> String {
    let v = wpu as f64 * 72.0 / 1200.0;
    let s = format!("{v:.2}");
    format!("{}pt", s.trim_end_matches('0').trim_end_matches('.'))
}

/// The value of `fo:border-…`: `0.5pt solid #000000`, `none`.
pub fn odt_pen(defs: &[LineDef], p: Pen) -> String {
    let col = format!("#{}", hex6(p.color.unwrap_or((0, 0, 0))).to_lowercase());
    match p.style {
        NONE => "none".into(),
        SINGLE => format!("0.5pt solid {col}"),
        DOUBLE | THIN_THICK | THICK_THIN => format!("{} double {col}", if p.style == DOUBLE { "1.5pt" } else { "2.5pt" }),
        DASHED => format!("0.5pt dashed {col}"),
        DOTTED => format!("0.5pt dotted {col}"),
        THICK => format!("1.5pt solid {col}"),
        EXTRA_THICK => format!("3pt solid {col}"),
        s => match defs.get((s.max(USER) - USER) as usize) {
            Some(d) => format!("{} {} {col}", pt(d.width.max(4)), if d.pattern.is_empty() { "solid" } else if d.pattern[0] <= 2 * d.width.max(1) { "dotted" } else { "dashed" }),
            None => format!("0.5pt solid {col}"),
        },
    }
}

/// `style:border-line-width-…` for the pens that are two lines (inner,
/// gap, outer), or None.
pub fn odt_pen_widths(p: Pen) -> Option<&'static str> {
    match p.style {
        DOUBLE => Some("0.5pt 0.5pt 0.5pt"),
        THIN_THICK => Some("1.5pt 0.5pt 0.5pt"),
        THICK_THIN => Some("0.5pt 0.5pt 1.5pt"),
        _ => None,
    }
}

/// The pen of a CSS-like border value (`0.5pt solid #ff0000`) and, for
/// double lines, its `style:border-line-width` value.
pub fn odt_parse_pen(v: &str, widths: Option<&str>) -> Option<Pen> {
    let line = crate::fmt_build::css_border(v)?;
    let color = v.split_whitespace().find(|t| t.starts_with('#')).and_then(hex_color).filter(|c| *c != (0, 0, 0));
    let mut style = line as u8;
    if style == DOUBLE {
        let w: Vec<f64> = widths.unwrap_or("").split_whitespace().filter_map(|t| t.trim_end_matches(|c: char| c.is_alphabetic()).parse().ok()).collect();
        if w.len() == 3 && w[0] > w[2] * 1.5 {
            style = THIN_THICK;
        } else if w.len() == 3 && w[2] > w[0] * 1.5 {
            style = THICK_THIN;
        }
    }
    Some(Pen { style, color })
}

/// `fo:background-color` of a fill (`#e5e5e5`; None: no fill).
pub fn odt_fill_color(f: Fill) -> Option<String> {
    (!f.is_none()).then(|| format!("#{}", hex_u32(fill_flat(&f)).to_lowercase()))
}

/// The fill a background colour is.
pub fn odt_parse_fill(v: &str) -> Fill {
    match hex_color(v) {
        None | Some((255, 255, 255)) => Fill::default(),
        Some((r, g, b)) if r == g && g == b => Fill::gray(crate::fmt_build::gray_of_rgb(r, g, b).unwrap_or(0)),
        c => Fill { kind: FillKind::Shade, pct: 100, fg: c, bg: None, angle: 0 },
    }
}

fn inch(wpu: i32) -> String {
    let s = format!("{:.4}", wpu as f64 / 1200.0);
    format!("{}in", s.trim_end_matches('0').trim_end_matches('.'))
}

/// `style:shadow` / `draw:shadow` value: `#808080 0.05in 0.05in`, `none`.
pub fn odt_shadow(s: Shadow) -> String {
    if s.dir == 0 || s.width <= 0 {
        return "none".into();
    }
    let (right, lower) = (s.dir == 1 || s.dir == 3, s.dir == 1 || s.dir == 2);
    let off = |pos: bool| format!("{}{}", if pos { "" } else { "-" }, inch(s.width));
    format!("#{} {} {}", hex6(s.color.unwrap_or((0, 0, 0))).to_lowercase(), off(right), off(lower))
}

pub fn odt_parse_shadow(v: &str) -> Shadow {
    let t: Vec<&str> = v.split_whitespace().collect();
    if t.len() < 3 || !t[0].starts_with('#') {
        return Shadow::default();
    }
    let len = |s: &str| crate::fmt_build::css_len_pt(s).map_or(0, |p| (p * 1200.0 / 72.0).round() as i32);
    let (dx, dy) = (len(t[1]), len(t[2]));
    if dx == 0 && dy == 0 {
        return Shadow::default();
    }
    let dir = match (dx >= 0, dy >= 0) {
        (true, true) => 1,
        (false, true) => 2,
        (true, false) => 3,
        (false, false) => 4,
    };
    Shadow { dir, width: dx.abs().max(dy.abs()), color: hex_color(t[0]).filter(|c| *c != (0, 0, 0)) }
}

/// `<draw:gradient …/>` named `name` for a gradient fill (None: the fill
/// is not a gradient).  Used with `draw:fill="gradient"
/// draw:fill-gradient-name="name"`.
pub fn odt_gradient(name: &str, f: Fill) -> Option<String> {
    let style = match f.kind {
        FillKind::Linear => "linear",
        FillKind::Radial => "radial",
        FillKind::Rect => "rectangular",
        _ => return None,
    };
    let (fg, bg) = (hex6(f.fg.unwrap_or((0, 0, 0))).to_lowercase(), hex6(f.bg.unwrap_or((255, 255, 255))).to_lowercase());
    // (ODF: tenths of a degree; 0 runs top to bottom, the end colour is in the middle of the other kinds)
    let (start, end) = if f.kind == FillKind::Linear { (fg, bg) } else { (bg, fg) };
    let angle = if f.kind == FillKind::Linear { (f.angle as i32 + 90).rem_euclid(360) * 10 } else { 0 };
    Some(format!("<draw:gradient draw:name=\"{name}\" draw:style=\"{style}\" draw:start-color=\"#{start}\" draw:end-color=\"#{end}\" draw:start-intensity=\"100%\" draw:end-intensity=\"100%\" draw:angle=\"{angle}\" draw:border=\"0%\"/>"))
}

/// The fill of a `<draw:gradient …>` element.
pub fn odt_parse_gradient(tag: &str) -> Option<Fill> {
    let kind = match xattr(tag, "draw:style")? {
        "linear" | "axial" => FillKind::Linear,
        "radial" | "ellipsoid" => FillKind::Radial,
        _ => FillKind::Rect,
    };
    let (s, e) = (xattr(tag, "draw:start-color").and_then(hex_color), xattr(tag, "draw:end-color").and_then(hex_color));
    let (fg, bg) = if kind == FillKind::Linear { (s, e) } else { (e, s) };
    let a = xattr(tag, "draw:angle").map(|v| v.trim_end_matches("deg")).and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.0);
    let angle = if kind == FillKind::Linear { ((a / 10.0).round() as i32 - 90).rem_euclid(360) as i16 } else { 0 };
    Some(Fill { kind, pct: 100, fg: fg.filter(|c| *c != (0, 0, 0)), bg: bg.filter(|c| *c != (255, 255, 255)), angle })
}

/// The border attributes of an OpenDocument paragraph or page layout
/// as they are read, one by one (`attr`), and the border they make
/// (`deco`): each side its line and colour, the shadow, the background.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OdtBorder {
    /// top, left, bottom, right: the value of `fo:border-…`
    val: [Option<String>; 4],
    widths: [Option<String>; 4],
    bg: Option<String>,
    shadow: Option<String>,
}

impl OdtBorder {
    const SIDES: [&'static str; 4] = ["top", "left", "bottom", "right"];
    /// One attribute; is it one of the border's?
    pub fn attr(&mut self, k: &str, v: &str) -> bool {
        match k {
            "fo:border" => self.val = std::array::from_fn(|_| Some(v.to_string())),
            "style:border-line-width" => self.widths = std::array::from_fn(|_| Some(v.to_string())),
            "fo:background-color" => self.bg = Some(v.to_string()),
            "style:shadow" => self.shadow = Some(v.to_string()),
            _ => {
                if let Some(i) = Self::SIDES.iter().position(|s| k.strip_prefix("fo:border-") == Some(s)) {
                    self.val[i] = Some(v.to_string());
                } else if let Some(i) = Self::SIDES.iter().position(|s| k.strip_prefix("style:border-line-width-") == Some(s)) {
                    self.widths[i] = Some(v.to_string());
                } else {
                    return false;
                }
            }
        }
        true
    }
    /// The border (None: no line and no fill).
    pub fn deco(&self) -> Option<Deco> {
        let pen = |i: usize| self.val[i].as_deref().and_then(|v| odt_parse_pen(v, self.widths[i].as_deref())).unwrap_or(Pen::OFF);
        let d = Deco {
            sides: [pen(1), pen(3), pen(0), pen(2)],
            fill: self.bg.as_deref().map(odt_parse_fill).unwrap_or_default(),
            shadow: self.shadow.as_deref().map(odt_parse_shadow).unwrap_or_default(),
            ..Deco::plain(NONE, 0)
        };
        (!d.is_empty()).then_some(d)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn samples() -> Vec<Deco> {
        vec![
            Deco::plain(SINGLE, 0),
            Deco::plain(DOUBLE, 10),
            Deco {
                sides: [Pen::rgb(DASHED, 255, 0, 0), Pen::OFF, Pen::of(THIN_THICK), Pen::of(USER + 1)],
                fill: Fill { kind: FillKind::Linear, pct: 100, fg: Some((0, 0, 255)), bg: None, angle: 45 },
                inside: [10, 20, 30, 40],
                outside: [1, 2, 3, 4],
                radius: 200,
                shadow: Shadow { dir: 2, width: 100, color: Some((128, 128, 128)) },
                style: None,
            },
            Deco { style: Some(style_ref("Mine: a/b,c;d|e é")), ..Deco::plain(DOUBLE, 0) },
            Deco { fill: Fill { kind: FillKind::Pattern(5), pct: 0, fg: None, bg: Some((255, 255, 0)), angle: 0 }, ..Deco::plain(NONE, 0) },
        ]
    }

    #[test]
    fn linefill_own_text_form_round_trips() {
        for d in samples() {
            let s = deco_to_str(&d);
            assert!(!s.contains(['|', ';', '"', '<', ' ']), "{s}");
            assert_eq!(deco_from_str(&s), Some(d), "{s}");
            for p in d.sides {
                assert_eq!(pen_from_str(&pen_to_str(p)), Some(p));
            }
            assert_eq!(fill_from_str(&fill_to_str(d.fill)), Some(d.fill));
        }
        assert_eq!(pen_to_str(Pen::rgb(DOTTED, 255, 0, 16)), "4#FF0010");
        assert_eq!(deco_from_str("rubbish"), None);
        let l = LineDef { name: "Dash|dot".into(), pattern: vec![60, 20, 8, 20], width: 12 };
        assert_eq!(linedef_from_str(&linedef_to_str(&l)), Some(l));
    }

    #[test]
    fn linefill_word_borders_and_shading() {
        assert_eq!(docx_side("top", &[], Pen::of(DOUBLE), 2, false), "<w:top w:val=\"double\" w:sz=\"4\" w:space=\"2\" w:color=\"auto\"/>");
        assert_eq!(docx_side("left", &[], Pen::rgb(THICK, 255, 0, 0), 4, true), "<w:left w:val=\"single\" w:sz=\"12\" w:space=\"4\" w:color=\"FF0000\" w:shadow=\"1\"/>");
        assert_eq!(docx_side("left", &[], Pen::OFF, 4, false), "<w:left w:val=\"nil\"/>");
        for p in [Pen::of(SINGLE), Pen::of(DOUBLE), Pen::of(DASHED), Pen::of(DOTTED), Pen::of(THICK), Pen::of(EXTRA_THICK), Pen::of(THIN_THICK), Pen::of(THICK_THIN), Pen::rgb(SINGLE, 0, 128, 0), Pen::OFF] {
            let (val, sz) = docx_pen_val(&[], p);
            assert_eq!(docx_pen(val, sz, &p.color.map_or("auto".into(), hex6)), p);
        }
        assert_eq!(docx_shd(Fill::gray(10)), "<w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"E5E5E5\"/>");
        assert_eq!(docx_shd(Fill::default()), "");
        let pat = Fill { kind: FillKind::Pattern(2), pct: 0, fg: Some((255, 0, 0)), bg: Some((255, 255, 0)), angle: 0 };
        assert_eq!(docx_shd(pat), "<w:shd w:val=\"diagStripe\" w:color=\"FF0000\" w:fill=\"FFFF00\"/>");
        assert_eq!(docx_shd_fill("diagStripe", "FF0000", "FFFF00"), pat);
        assert_eq!(docx_shd_fill("clear", "auto", "E5E5E5"), Fill::gray(10));
        assert_eq!(docx_shd_fill("pct20", "auto", "auto"), Fill::gray(20));
        let red = Fill { kind: FillKind::Shade, pct: 100, fg: Some((255, 0, 0)), bg: None, angle: 0 };
        assert_eq!(docx_shd(red), "<w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"FF0000\"/>");
        assert_eq!(docx_shd_fill("clear", "auto", "FF0000"), red);
    }

    #[test]
    fn linefill_drawingml_both_ways() {
        for p in [Pen::of(SINGLE), Pen::of(DOUBLE), Pen::of(DASHED), Pen::of(DOTTED), Pen::of(THICK), Pen::of(EXTRA_THICK), Pen::of(THIN_THICK), Pen::rgb(DASHED, 0, 0, 255), Pen::OFF] {
            let x = dml_ln(&[], p, 0);
            assert_eq!(dml_parse_ln(&format!("<wps:spPr>{x}</wps:spPr>")), Some(p), "{x}");
        }
        assert!(dml_ln(&[], Pen::rgb(DASHED, 0, 0, 255), 0).contains("<a:srgbClr val=\"0000FF\"/></a:solidFill><a:prstDash val=\"dash\"/>"));
        assert_eq!(dml_parse_ln("<a:xfrm/>"), None);
        for f in [
            Fill::default(),
            Fill::gray(20),
            Fill { kind: FillKind::Shade, pct: 100, fg: Some((255, 0, 0)), bg: None, angle: 0 },
            Fill { kind: FillKind::Linear, pct: 100, fg: Some((255, 0, 0)), bg: Some((0, 0, 255)), angle: 45 },
            Fill { kind: FillKind::Radial, pct: 100, fg: None, bg: None, angle: 0 },
            Fill { kind: FillKind::Rect, pct: 100, fg: Some((0, 128, 0)), bg: None, angle: 0 },
            Fill { kind: FillKind::Pattern(4), pct: 0, fg: Some((0, 128, 0)), bg: None, angle: 0 },
        ] {
            let x = format!("{}{}", dml_fill(f), dml_ln(&[], Pen::of(SINGLE), 0));
            assert_eq!(dml_parse_fill(&x), Some(f), "{x}");
        }
        assert!(dml_fill(Fill { kind: FillKind::Linear, pct: 100, fg: None, bg: None, angle: 90 }).contains("<a:lin ang=\"16200000\""));
        assert_eq!(dml_parse_fill(&dml_ln(&[], Pen::of(SINGLE), 0)), None);
        assert_eq!(dml_parse_radius(&dml_geom(200, 2400, 1200), 2400, 1200), 199);
        assert_eq!(dml_parse_radius(&dml_geom(0, 2400, 1200), 2400, 1200), 0);
        for s in [Shadow { dir: 1, width: 100, color: None }, Shadow { dir: 2, width: 60, color: Some((128, 128, 128)) }, Shadow { dir: 3, width: 100, color: None }, Shadow { dir: 4, width: 100, color: None }] {
            assert_eq!(dml_parse_shadow(&dml_shadow(s)), s);
        }
        assert_eq!(dml_shadow(Shadow::default()), "");
        assert_eq!(dml_parse_shadow("<a:ln/>"), Shadow::default());
    }

    #[test]
    fn linefill_graphics_line_as_a_shape() {
        let x = dml_line_graphic(&[], Pen::rgb(DASHED, 255, 0, 0), 100, 20, false, 5000000, 12700);
        assert!(x.contains("<a:ext cx=\"5000000\" cy=\"0\"/>") && x.contains("prst=\"line\"") && x.contains("<a:ln w=\"15240\">") && x.contains("FF0000") && x.contains("<a:prstDash val=\"dash\"/>"), "{x}");
        assert_eq!(dml_parse_ln(&x), Some(Pen::rgb(DASHED, 255, 0, 0)));
        // half the colour for 50 %; a double line is Word's compound line
        let x = dml_line_graphic(&[], Pen::of(DOUBLE), 50, 48, true, 12700, 5000000);
        assert!(x.contains("<a:ext cx=\"0\" cy=\"5000000\"/>") && x.contains("cmpd=\"dbl\"") && x.contains("808080"), "{x}");
    }

    #[test]
    fn linefill_rtf_words() {
        assert_eq!(rtf_pen(&[], Pen::of(DOUBLE)), "\\brdrdb\\brdrw10");
        assert_eq!(rtf_pen(&[], Pen::of(THIN_THICK)), "\\brdrtnthsg\\brdrw30");
        for style in [NONE, SINGLE, DOUBLE, DASHED, DOTTED, THICK, EXTRA_THICK, THIN_THICK, THICK_THIN] {
            let mut cur = SINGLE;
            for w in rtf_pen(&[], Pen::of(style)).split('\\').filter(|w| !w.is_empty()) {
                let k = w.find(|c: char| c.is_ascii_digit()).unwrap_or(w.len());
                if let Some(s) = rtf_pen_word(cur, &w[..k], w[k..].parse().ok()) {
                    cur = s;
                }
            }
            assert_eq!(cur, style);
        }
        let mut table: Vec<Rgb3> = vec![];
        let mut idx = |c: Rgb3| {
            table.push(c);
            table.len()
        };
        assert_eq!(rtf_fill(Fill::gray(10), false, &mut idx), "\\cbpat1");
        assert_eq!(rtf_fill(Fill { kind: FillKind::Pattern(0), pct: 0, fg: Some((255, 0, 0)), bg: None, angle: 0 }, true, &mut idx), "\\clbghoriz\\clcfpat2\\clcbpat3");
        assert_eq!(table, [(229, 229, 229), (255, 0, 0), (255, 255, 255)]);
        assert_eq!(rtf_pattern_word("clbghoriz"), Some(0));
        assert_eq!(rtf_pattern_word("bgdkcross"), Some(4));
        assert_eq!(rtf_parse_fill(0, Some(0), Some((255, 0, 0)), Some((255, 255, 255))), Fill { kind: FillKind::Pattern(0), pct: 0, fg: Some((255, 0, 0)), bg: None, angle: 0 });
        assert_eq!(rtf_parse_fill(0, None, None, Some((229, 229, 229))), Fill::gray(10));
        assert_eq!(rtf_parse_fill(2000, None, None, None), Fill::gray(20));
    }

    #[test]
    fn linefill_opendocument_values() {
        assert_eq!(odt_pen(&[], Pen::of(DOUBLE)), "1.5pt double #000000");
        assert_eq!(odt_pen(&[], Pen::rgb(DASHED, 255, 0, 0)), "0.5pt dashed #ff0000");
        for p in [Pen::of(SINGLE), Pen::of(DOUBLE), Pen::of(DASHED), Pen::of(DOTTED), Pen::of(THICK), Pen::of(EXTRA_THICK), Pen::of(THIN_THICK), Pen::of(THICK_THIN), Pen::rgb(SINGLE, 0, 0, 255), Pen::OFF] {
            assert_eq!(odt_parse_pen(&odt_pen(&[], p), odt_pen_widths(p)), Some(p), "{}", odt_pen(&[], p));
        }
        assert_eq!(odt_fill_color(Fill::gray(10)).as_deref(), Some("#e5e5e5"));
        assert_eq!(odt_parse_fill("#e5e5e5"), Fill::gray(10));
        assert_eq!(odt_fill_color(Fill::default()), None);
        for s in [Shadow { dir: 1, width: 60, color: Some((128, 128, 128)) }, Shadow { dir: 2, width: 100, color: None }, Shadow { dir: 3, width: 100, color: None }, Shadow { dir: 4, width: 120, color: None }, Shadow::default()] {
            assert_eq!(odt_parse_shadow(&odt_shadow(s)), s, "{}", odt_shadow(s));
        }
        assert_eq!(odt_shadow(Shadow { dir: 1, width: 60, color: Some((128, 128, 128)) }), "#808080 0.05in 0.05in");
        for f in [Fill { kind: FillKind::Linear, pct: 100, fg: Some((255, 0, 0)), bg: None, angle: 45 }, Fill { kind: FillKind::Radial, pct: 100, fg: None, bg: Some((0, 0, 255)), angle: 0 }, Fill { kind: FillKind::Rect, pct: 100, fg: None, bg: None, angle: 0 }] {
            let x = odt_gradient("g1", f).unwrap();
            assert_eq!(odt_parse_gradient(&x), Some(f), "{x}");
        }
        assert_eq!(odt_gradient("g", Fill::gray(10)), None);
    }
}
