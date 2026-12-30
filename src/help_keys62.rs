//! The keystrokes of the Help index in the 6.2 interface, where they
//! differ from those of 5.1 (the boxes of 6.2 number their choices
//! otherwise).  A test walks every path in both interfaces.

use crate::keys::Func;
#[cfg(test)]
use crate::keys::{Input, K, KeyIn, Mods};

/// Feature of the index, its keys in the 6.2 interface, and what the
/// path must reach: a text that is new on the screen after the last key
/// (the title of a box, a prompt), or with `=` the label of the choice
/// the last key makes in the box before it (for choices that only change
/// a setting or the document).  The walk test checks it.
pub const KEYS62: &[(&str, &str, &str)] = &[
    ("Advance (to Line or Position)", "Shft-F8,7,6", "Advance"),
    ("Bar Code (POSTNET)", "Shft-F8,7,8", "POSTNET Bar Code (5, 9 or 11 digits)"),
    ("Bookmark List", "Shft-F12", "Bookmark"),
    ("Box Styles (Graphics)", "Alt-F9,1,4", "Graphics Box Styles"),
    ("Button Bar Setup", "Alt-=,V,E", "Select"),
    ("Cascade Windows", "Alt-=,W,C", "1-"),
    ("Center Pages", "Shft-F8,3,3", "=Center Pages"),
    ("Chapter and Volume Numbers", "Shft-F8,3,1,4", "Set Chapter Number"),
    ("Color Printing Palette", "Shft-F1,6", "Color Printing Palette"),
    ("Column Borders", "Alt-F9,3,3", "Column Border"),
    ("Columns, Balanced Newspaper", "Alt-F7,1", "Text Columns"),
    ("Control Printer", "Shft-F7,6", "Control Printer"),
    ("Counters", "Shft-F8,6,4", "Counters"),
    ("Dot Leader Character", "Shft-F8,6,3", "=Dot Leader Character"),
    ("End Centering/Alignment", "Shft-F8,7,4", "=End Centering/Alignment"),
    ("Exit All Documents", "Alt-=,F,L", "Save (Untitled)?"),
    ("Filename, Insert", "Shft-F8,7,5", "Insert Filename"),
    ("Font Setup", "Ctrl-F8,Shft-F1", "Font Setup"),
    ("Framed Window", "Shft-F1,2,3,4,1", "=Framed Window"),
    ("Header/Footer Distance", "Shft-F8,5,1,3", "=Space Below Header"),
    ("Hypertext", "Alt-F5,6", "Hypertext"),
    ("Merge, Convert Old Codes", "Ctrl-F9,C", "No old merge codes found"),
    ("Merge, Data Table", "Shft-F9,3", "Merge Codes (Table Data File)"),
    ("Merge, Run", "Ctrl-F9,1", "Run Merge"),
    ("Paragraph Margins", "Shft-F8,2", "Margin Format"),
    ("Redline Method", "Shft-F8,4,5", "=Redline Method"),
    ("Scroll Bar, Horizontal", "Shft-F1,2,3,4,3", "=Hor. Scroll Bar (Text)"),
    ("Speller Setup", "Ctrl-F2,Shft-F1", "Speller Setup"),
    ("Supplemental Dictionary, Edit", "Ctrl-F2,6", "Edit Supplemental Dictionary"),
    ("Tile Windows", "Alt-=,W,T", "1-"),
    ("Alternate Keyboard", "Shft-F1,3,K", "=WP 5.1 Keyboard (F1 = Cancel)"),
    ("Appearance of Text", "Ctrl-F8,3", "=Appearance"),
    ("Autocorrect Typing Errors", "Shft-F1,3,X,1,4", "=Autocorrect Typing Errors"),
    ("Autosave of Word Documents", "Shft-F1,3,1,A", "=Autosave Word Documents (min.)"),
    ("Backup, Original Document", "Shft-F1,3,1,3", "=Back Up Original Document"),
    ("Base Font", "Ctrl-F8,1", "=Font"),
    ("Binding Offset", "Shft-F8,7,9,2", "=Binding Offset (Add to Margin)"),
    ("Booklet Printing", "Shft-F7,4,7", "=[ ] Print as Booklet"),
    ("Bookmark", "Shft-F12,3", "Bookmark name"),
    ("Bookmark, Go to", "Shft-F12,1", "=Find"),
    ("Border Options", "Shft-F8,7,O", "Border Options"),
    // (Work Like is O in the Setup box of 6.2: L is Location of Files there)
    ("Work Like (5.1 or 6.2)", "Shft-F1,O", "Auto Code Placement"),
    ("Auto Code Placement", "Shft-F1,O,A", "=Auto Code Placement"),
    ("Ctrl-Letter Keys of 6.2", "Shft-F1,O,C", "=Ctrl-Letter Keys"),
    ("Formula Results, Decimals of", "Shft-F1,O,D", "=Formula Results Displayed as"),
    ("Macros Recorded as (5.1 or 6.2)", "Shft-F1,O,M", "=Macros Recorded as"),
    ("Merge Codes Written as (5.1 or 6.2)", "Shft-F1,O,G", "=Merge Codes Written as"),
    ("New Documents, Justification of", "Shft-F1,O,N", "=New Documents Start with"),
    ("Right Mouse Button (QuickMenu)", "Shft-F1,O,R", "=Right Mouse Button"),
    ("Borders, Page", "Alt-F9,3,2", "Page Border"),
    ("Borders, Paragraph", "Alt-F9,3,1", "Paragraph Border"),
    ("Button Bar", "Shft-F1,2,3,1,7", "=Button Bar (Text)"),
    ("Cell Lock (in a Table)", "Alt-F11,1,8", "=Lock"),
    ("Cell, Ignore When Calculating", "Alt-F11,1,9", "=Ignore When Calculating"),
    ("Cell, Vertical Alignment", "Alt-F11,1,5", "=Vertical Alignment"),
    ("Center Page Top to Bottom", "Shft-F8,3,2", "=Center Current Page"),
    ("Coaches (Lessons Step by Step)", "Alt-=,H,O", "Coaches"),
    ("Color of the Print", "Ctrl-F8,C", "Color Selection"),
    ("Colors of the Screen", "Shft-F1,2,2,2", "Color Schemes"),
    ("Compare Documents", "Alt-F5,C,7", "Document on Disk"),
    ("Conditional End of Page", "Shft-F8,7,2", "=Conditional End of Page"),
    ("Cross-Reference", "Alt-F5,1,4", "Tie Reference to"),
    ("Data Fill (Table Edit, Block On)", "Alt-F11,U", "│3"),
    ("Decimal/Align Character", "Shft-F8,6,1", "=Decimal/Align Character"),
    ("Default Save Format", "Shft-F1,3,X,2", "Default Save Format"),
    ("Formula Order in Tables", "Shft-F1,3,X,3", "Formula Order in Tables"),
    ("Delay Codes", "Shft-F8,3,D", "Number of pages to delay"),
    ("Delete File", "F5,Enter,6", "=Delete"),
    ("Document Summary", "Shft-F8,4,4", "Document Summary"),
    ("Double-sided Printing", "Shft-F8,3,8", "=Double-sided Printing"),
    ("Drop Cap", "Alt-=,O,P", "Drop Cap"),
    ("Endnote", "Ctrl-F7,3", "=Endnote"),
    ("Endnote Number, New", "Ctrl-F7,3,3", "Endnote number?"),
    ("Endnote Options", "Ctrl-F7,3,4", "Endnote Options"),
    ("Endnote Placement", "Ctrl-F7,4", "=Endnote Placement"),
    ("Envelope", "Alt-F12", "Envelope"),
    ("Equation", "Alt-F9,1,1,Y", "Equation Box"),
    ("Extras from WordPerfect 6, Show/Hide", "(5.1 interface)", ""),
    ("Figure (Picture)", "Alt-F9,1,1", "Create Graphics Box"),
    ("Floating Cell", "Alt-F7,4,1", "Floating cell formula"),
    ("Footers", "Shft-F8,5,2,1", "Footer A"),
    ("Force Odd/Even Page", "Shft-F8,3,F", "=Force Page"),
    ("Formula in a Cell (Table Edit)", "Alt-F11,5", "Table Formula"),
    ("Formula Recognition while Typing", "Alt-F11,5,Enter,2", "=Formula Recognition at Document Level"),
    ("Functions for Formulas (Table Edit)", "Alt-F11,5,F5", "Functions"),
    ("Generate Tables and Indexes", "Alt-F5,4", "=Generate"),
    ("Copy a File", "F5,Enter,4", "=Copy"),
    ("Go to Shell (Command Prompt)", "Ctrl-F1,1", "=Go to Shell"),
    ("Grammar Checker, Location", "Shft-F1,5,3,1", "=Grammar Checker (LanguageTool):"),
    ("Graphics Lines", "Alt-F9,2", "=Graphics Lines"),
    ("Graphics Mode", "Ctrl-F3,3", "=Graphics"),
    ("Headers", "Shft-F8,5,1,1", "Header A"),
    ("Hidden Text", "Alt-=,O,T", "Hidden Text"),
    ("Hidden Text, Show", "Alt-F5,7", "Hidden Text"),
    ("How Do I (Everyday Tasks)", "Alt-=,H,H", "How Do I"),
    ("Hyperlink", "Alt-F5,6,1", "Create Hypertext Link"),
    ("Hyphenation", "Shft-F8,1,6", "=Hyphenation"),
    ("Initial Codes", "Shft-F8,4,2", "=Initial Codes Setup"),
    ("Initialize Printer", "Shft-F7,8", "=Initialize Printer"),
    ("Italics", "Ctrl-F8,3,I", "[X] Italics"),
    ("Justification", "Shft-F8,1,2", "=Justification"),
    ("Keyboard Layout", "Shft-F1,4", "Keyboard Layout"),
    ("Keyboard Layout, Edit", "Shft-F1,4,3", "Edit Keyboard"),
    ("Keyboard Map", "Shft-F1,4,7", "Keyboard Map"),
    ("Labels", "Shft-F8,3,5", "Labels"),
    ("Language", "Shft-F8,7,7", "=Language"),
    ("Leave Block On After Formatting", "Shft-F1,3,V", "=Leave Block On After Block Operation"),
    ("Line Draw", "Ctrl-F3,5", "=Line Draw"),
    ("Line Height", "Shft-F8,1,8", "=Line Height"),
    ("Line Numbering", "Shft-F8,1,4", "=Line Numbering"),
    ("Line Spacing", "Shft-F8,1,3", "=Line Spacing"),
    ("Link (Hyperlink)", "Alt-F5,6,1", "Create Hypertext Link"),
    ("Location of Files", "Shft-F1,5", "Location of Files"),
    ("Look at a File", "F5,Enter,3", "=Look"),
    ("Look: Next and Previous Document", "F5,Enter,3", "=Look"),
    ("Make It Fit", "Shft-F8,8", "Make It Fit"),
    ("Margins, Left and Right", "Shft-F8,2", "Margin Format"),
    ("Margins, Top and Bottom", "Shft-F8,2", "Margin Format"),
    ("Master Document (Subdocument)", "Alt-F5,3,3", "Include Subdocument"),
    ("Menu Options", "(5.1 interface)", ""),
    ("Names of Cells (Table Edit)", "Alt-F11,N", "Names"),
    ("Normal Text (Attributes Off)", "Ctrl-F8,3", "=Appearance"),
    ("Number Type of a Cell (Table Edit)", "Alt-F11,1,6", "Number Type: Cell"),
    ("Number Type of a Column (Table Edit)", "Alt-F11,2,6", "Number Type: Column"),
    ("Number Type of the Table", "Alt-F11,4,6", "Number Type: Table"),
    ("Original Keyboard", "Shft-F1,4,O", "=Original"),
    ("Outline", "Ctrl-F5", "Outline"),
    ("Outline Bar", "Shft-F1,2,3,1,5", "=Outline Bar"),
    ("Overstrike", "Shft-F8,6,5", "Create Overstrike"),
    ("Page Borders", "Shft-F8,3,B", "Create Page Border"),
    ("Page Mode", "Ctrl-F3,4", "=Page"),
    ("Page Numbering", "Shft-F8,3,1", "Page Numbering"),
    ("Paper Size", "Shft-F8,3,4", "Paper Size/Type"),
    ("Paragraph Borders", "Shft-F8,1,5", "Create Paragraph Border"),
    ("Paragraph Numbering", "Shft-F5,P", "Paragraph Level (Press Enter for Automatic)"),
    ("Print Color", "Ctrl-F8,C", "Color Selection"),
    ("Print Multiple Pages", "Shft-F7,4", "Print Multiple Pages"),
    ("Printer Functions", "Shft-F8,7,9", "Printer Functions"),
    ("QuickFormat", "Shft-F8,9", "QuickFormat"),
    ("Redline", "Ctrl-F8,3,R", "[X] Redline"),
    ("Rewrite the Screen", "Ctrl-F3,R", "=Rewrite"),
    ("Ribbon", "Shft-F1,2,3,1,4", "=Ribbon (Text)"),
    ("Ruler on Top", "Shft-F1,2,3,4,6", "=Ruler (Graphics)"),
    ("Screen Font", "Shft-F1,2,2,3", "Font File"),
    ("Screen Size (Zoom)", "Shft-F1,2,4", "1. Automatic"),
    ("Scroll Bar, Vertical", "Shft-F1,2,3,4,5", "=Vert. Scroll Bar (Text)"),
    ("Shell Command", "Ctrl-F1,6", "Shell Command"),
    ("Size of Text", "Ctrl-F8,4", "=Relative Size"),
    ("Smart Quotes", "Shft-F1,3,X,1,1", "=Smart Quotes"),
    ("Spell Check As You Type", "Shft-F1,3,X,1,3", "=Spell Check As You Type"),
    ("Status Line, File Name", "Shft-F1,2,3,4,8", "=Status Line"),
    ("Strikeout", "Ctrl-F8,3,S", "[X] Strikeout"),
    ("Subdivide Page", "Shft-F8,3,6", "Number of Columns:"),
    ("Superscript / Subscript", "Ctrl-F8,5", "=Position"),
    ("Suppress (This Page Only)", "Shft-F8,3,9", "Suppress (This Page Only)"),
    ("Tab Set", "Ctrl-F11", "Tab Set"),
    ("Table Edit (Cursor in a Table)", "Alt-F11", "Table Edit"),
    ("Tables, Move or Copy (Table Edit)", "Alt-F11,Ctrl-F4", "Move"),
    ("Template Files, Location", "Shft-F1,5,T", "=Template Files"),
    ("Templates", "Alt-=,F,T", "Template"),
    ("Text Box", "Alt-F9,1,1,Y", "Text Box"),
    ("Text Mode (from Page Mode)", "Ctrl-F3,2", "=Text"),
    ("Thesaurus", "Alt-F1,2", "Thesaurus"),
    ("QuickCorrect", "Alt-F1,6", "QuickCorrect"),
    ("Interface (5.1 Menus or 6.2 Boxes)", "Shft-F1,2,5", "=Interface"),
    ("Track Changes", "Alt-F5,C", "Track ("),
    ("Typing Aids", "Shft-F1,3,X,1", "Setup: Typing Aids"),
    ("Typing Replaces Blocked Text", "Shft-F1,3,Y", "=Typing Replaces Blocked Text"),
    ("Underline Spaces and Tabs", "Ctrl-F8,6", "=Underline"),
    ("Units of Measure", "Shft-F1,3,3", "Units of Measure"),
    ("Vertical Scroll Bar", "Shft-F1,2,3,4,5", "=Vert. Scroll Bar (Text)"),
    ("View Document", "Shft-F7,7", "=Print Preview"),
    ("Watermarks", "Shft-F8,5,3,1", "Watermark A"),
    ("Widow/Orphan Protection", "Shft-F8,7,3", "=Widow/Orphan Protect"),
    ("Window at Start", "Shft-F1,2,6", "=Window at Start"),
    ("New Version, Check for a", "Shft-F1,3,X,5", "=Check for a New Version"),
    ("Start Screen", "Shft-F1,3,X,4", "=Start Screen"),
    ("Window Margin", "Shft-F1,2,7", "=Window Margin"),
    ("Characters, Table of (Unicode too)", "Shft-F11", "WordPerfect Characters"),
    // (Ctrl-F5 is Outline in 6.2: what 5.1 has on Text In/Out is on F10 and in the File menu)
    ("Comment", "Ctrl-F7,2", "=Comment"),
    ("Document Information", "Alt-F1,4", "+Notes/Headers"),
    ("DOS Text Files", "F10", "Save Document"),
    ("History of a Document", "Alt-=,F,D,V", "Restore"),
    ("HTML for E-mail, Save As", "F10", "Save Document"),
    ("OpenDocument (.odt), Save As", "F10", "Save Document"),
    ("Password", "F10,F8,1", "Enter Password:"),
    ("PDF, Save As", "F10", "Save Document"),
    ("Repeat Value", "Ctrl-R", "Repeat Value"),
    ("Revisions (Earlier Versions)", "Alt-=,F,D,V", "Restore"),
    ("RTF, Save As", "F10", "Save Document"),
    ("Save", "Ctrl-F12", "Save Document"),
    ("Save As (Word, PDF and Other Formats)", "F10", "Save Document"),
    ("Spreadsheet, Import or Link", "Alt-F7,5", "=Spreadsheet"),
    ("WordPerfect 5.1 Format, Save in", "F10", "Save Document"),
    ("WordPerfect 6 Format, Save in", "F10", "Save Document"),
    ("Word Count", "Ctrl-F2,C", "=Count Words"),
    ("WordPerfect 6 Extras, Show or Hide", "(5.1 interface)", ""),
    ("Zoom (in Page or Graphics Mode)", "Ctrl-F3,7", "=Zoom"),
    ("Zoom (Screen Size)", "Shft-F1,2,4", "1. Automatic"),
    ("Zoom (View Document)", "Shft-F7,7", "=Print Preview"),
];

/// The features of the index that are reached in Table Edit.
#[cfg(test)]
const IN_TABLE: &[&str] = &[
    "Cell Lock (in a Table)",
    "Cell, Ignore When Calculating",
    "Cell, Vertical Alignment",
    "Data Fill (Table Edit, Block On)",
    "Formula in a Cell (Table Edit)",
    "Formula Recognition while Typing",
    "Functions for Formulas (Table Edit)",
    "Names of Cells (Table Edit)",
    "Number Type of a Cell (Table Edit)",
    "Number Type of a Column (Table Edit)",
    "Number Type of the Table",
    "Table Edit (Cursor in a Table)",
    "Tables, Move or Copy (Table Edit)",
];

/// The keystrokes of a feature in the interface in use.
pub fn keys(feature: &str, k51: &'static str) -> &'static str {
    if crate::dlg::on() {
        if let Some(e) = KEYS62.iter().find(|e| e.0 == feature) {
            return e.1;
        }
    }
    k51
}

/// The features of the key `f` whose keys differ in the 6.2 interface:
/// lines for the page of the key.
pub fn lines62(f: Func) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    for (feat, _, k51) in crate::help::index() {
        let k62 = keys(feat, k51);
        if k62 != *k51 && crate::help::feature_func(feat) == Some(f) {
            if v.is_empty() {
                v.push("The keys of the 6.2 interface:".into());
            }
            v.push(format!("  {feat:<40}{k62}"));
        }
    }
    v
}

/// "Shft-F8,3,1" as the inputs it stands for (the keyboard the program
/// starts with); `None` for what is not a series of keys.
#[cfg(test)]
fn parse(keys: &str) -> Option<Vec<Input>> {
    let keys = keys.split(" or ").next()?;
    let mut v = Vec::new();
    for t in keys.split(',') {
        let t = t.trim();
        if t.chars().count() == 1 {
            v.push(Input::Char(t.chars().next()?.to_ascii_lowercase()));
            continue;
        }
        let (mut m, mut rest) = (Mods::default(), t);
        loop {
            if let Some(r) = rest.strip_prefix("Shft-") {
                (m.shift, rest) = (true, r);
            } else if let Some(r) = rest.strip_prefix("Ctrl-") {
                (m.ctrl, rest) = (true, r);
            } else if let Some(r) = rest.strip_prefix("Alt-") {
                (m.alt, rest) = (true, r);
            } else {
                break;
            }
        }
        let k = match rest {
            "Enter" => K::Enter,
            "Home" => K::Home,
            "End" => K::End,
            "Del" => K::Del,
            "Ins" => K::Ins,
            "Tab" => K::Tab,
            "Esc" => K::Esc,
            "PgUp" => K::PgUp,
            "PgDn" => K::PgDn,
            "Backspace" => K::Backspace,
            "Space" => K::Char(' '),
            "=" => K::Char('='),
            r if r.starts_with('F') => K::F(r[1..].parse().ok()?),
            r if r.chars().count() == 1 => K::Char(r.chars().next()?.to_ascii_lowercase()),
            _ => return None,
        };
        v.push(crate::keys::alternate_map(KeyIn { k, m })?);
    }
    Some(v)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::Grid;
    use crate::ui::Wp;

    fn screen(wp: &Wp) -> String {
        let mut g = Grid::new(wp.cols, wp.rows, wp.theme.normal);
        wp.draw(&mut g);
        format!("{:?}\n", g.cursor)
            + &g.cells.chunks(g.cols).map(|r| r.iter().map(|c| c.ch).collect::<String>().trim_end().to_string()).collect::<Vec<_>>().join("\n")
    }

    #[test]
    fn every_6_2_path_names_a_feature_of_the_index() {
        let index = crate::help::index();
        // (the keys of the 6.2 interface: Ctrl-F11 is Tab Set only there)
        crate::dlg::set(true);
        for (f, k, reach) in KEYS62 {
            assert!(!reach.is_empty() || k.starts_with('('), "{f} does not say what it reaches");
            assert!(index.iter().any(|e| e.0 == *f), "{f} is not in the index");
            assert!(parse(k).is_some() || k.starts_with('('), "{f}: {k}");
        }
        crate::dlg::set(false);
        for f in IN_TABLE {
            assert!(index.iter().any(|e| e.0 == *f), "{f} is not in the index");
        }
    }

    /// The choices of an item on the bottom line of a 5.1 menu: numbers
    /// only, without the mark of the letter that the 6.2 box highlights.
    #[test]
    fn the_5_1_choice_line_shows_no_letter_marks() {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        crate::dlg::set(false);
        let mut wp = Wp::new(80, 25);
        for i in [Input::Func(Func::Format), Input::Char('1'), Input::Char('3')] {
            wp.input(i);
        }
        let s = screen(&wp);
        assert!(s.contains("5 Full, All Lines: 0") && !s.contains('~'), "{s}");
    }

    /// With the Ctrl-letter keys of 6.2, Paste shows its own key, Ctrl-V
    /// (Compose is the one that moves to Ctrl-W).
    #[test]
    fn paste_shows_ctrl_v_with_the_ctrl_letter_keys_of_6_2() {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        crate::dlg::set(false);
        let mut wp = Wp::new(80, 25);
        let mut s = crate::settings::Settings::default();
        crate::compat::set(&mut s, "shortcuts", true);
        s.apply(&mut wp);
        crate::compat::load(&s);
        for i in [Input::Func(Func::MenuBar), Input::Char('e')] {
            wp.input(i);
        }
        let scr = screen(&wp);
        let paste = scr.lines().find(|l| l.contains("Paste")).unwrap_or("").to_string();
        crate::settings::Settings::default().apply(&mut wp);
        crate::compat::load(&crate::settings::Settings::default());
        assert!(paste.contains("Ctrl-V") && !paste.contains("Ctrl-W"), "{scr}");
    }

    /// Does the last key of a path reach what the table says?
    fn reached(reach: &str, last: &Input, before: &str, after: &str) -> bool {
        match (reach.strip_prefix('='), last) {
            // (a check box: `6. [ ] Hyphenation`; a radio button: `2. ( ) Text`)
            (Some(label), Input::Char(c)) if ["", "[ ] ", "[X] ", "( ) ", "(■) "].iter().any(|b| before.contains(&format!("{}. {b}{label}", c.to_ascii_uppercase()))) => true,
            // (a button without a number, its letter the first: `Rewrite`)
            (Some(label), Input::Char(c)) => label.starts_with(c.to_ascii_uppercase()) && before.contains(label),
            (Some(_), _) => false,
            (None, _) => {
                let title = format!("═ {reach} ═");
                (after.contains(&title) && !before.contains(&title)) || (after.contains(reach) && !before.contains(reach))
            }
        }
    }

    /// Every path of the index, walked in both interfaces: the last key
    /// changes what is on the screen (or in the document), and no error.
    /// In the 6.2 interface a path of the table must also reach the box,
    /// prompt or choice the table names.
    #[test]
    fn every_path_of_the_index_opens_what_it_names_in_both_interfaces() {
        let _ = crate::settings::CONFIG_OVERRIDE.set(std::env::temp_dir().join("bsw51_test_config"));
        // a folder with one file and one keyboard: for the paths that work on a file of a list
        let dir = std::env::temp_dir().join(format!("bsw51-helpwalk-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("NOTE.TXT"), "a note").unwrap();
        std::fs::write(dir.join("ALPHA.WPK"), crate::wpk::encode(&[])).unwrap();
        let mut report = String::new();
        let mut bad = Vec::new();
        let mut walked = 0;
        for boxes in [false, true] {
            for (feat, key, k51) in crate::help::index() {
                crate::dlg::set(boxes);
                let ks = keys(feat, k51);
                let Some(mut inputs) = parse(ks) else { continue };
                if matches!(*key, "(automatic)" | "Mouse") || inputs.is_empty() || (!boxes && feat.contains("(6.2 Interface)")) {
                    continue;
                }
                let mut wp = Wp::new(80, 25);
                if boxes {
                    wp.settings.interface = "62".into();
                }
                wp.cwd = dir.clone();
                wp.macro_dirs = vec![dir.clone()];
                crate::kbedit::files_changed();
                for c in "some text here".chars() {
                    wp.input(Input::Char(c));
                }
                wp.ed().cursor = 0;
                if feat.contains("from Page Mode") || feat.contains("in Page or") {
                    for i in [Input::Func(Func::Screen), Input::Char('4')] {
                        wp.input(i);
                    }
                }
                if IN_TABLE.contains(feat) {
                    crate::dlg::set(false);
                    for i in [Input::Func(Func::ColumnsTable), Input::Char('2'), Input::Char('1'), Input::Func(Func::Enter), Input::Func(Func::Enter)] {
                        wp.input(i);
                    }
                    wp.close_menus();
                    // (numbers in the first two cells: Data Fill goes on from them)
                    for i in [Input::Char('1'), Input::Func(Func::Tab), Input::Char('2'), Input::Func(Func::MarRel)] {
                        wp.input(i);
                    }
                    crate::dlg::set(boxes);
                }
                if feat.contains("Block On") && !IN_TABLE.contains(feat) {
                    wp.input(Input::Func(Func::Block));
                    for _ in 0..4 {
                        wp.input(Input::Func(Func::Right));
                    }
                }
                // what stands between the keys of the index: the file of the list (below the two
                // directory lines), the Block of Table Edit
                let n = inputs.len();
                if ["Copy a File", "Delete File", "Look at a File", "Look: Next and Previous Document"].contains(feat) {
                    inputs.splice(n - 1..n - 1, [Input::Func(Func::Home), Input::Func(Func::Home), Input::Func(Func::Down), Input::Func(Func::Down)]);
                } else if feat.contains("Table Edit, Block On") {
                    // (5.1: Block before the menu of Table Edit, which a key
                    // that is no choice leaves, as in 5.1)
                    let at = if boxes { n - 1 } else { 1.min(n - 1) };
                    inputs.splice(at..at, [Input::Func(Func::Block), Input::Func(Func::Right), Input::Func(Func::Right), Input::Func(Func::Right)]);
                }
                wp.message = None;
                let (last, first) = inputs.split_last().unwrap();
                for i in first {
                    wp.input(i.clone());
                }
                let before = (screen(&wp), crate::ui::els_to_prompt(&wp.ed_ref().doc.els));
                wp.input(last.clone());
                let after = (screen(&wp), crate::ui::els_to_prompt(&wp.ed_ref().doc.els));
                walked += 1;
                let s = &after.0;
                let title = s.lines().find_map(|l| l.find("═ ").map(|p| l[p + 4..].split(" ═").next().unwrap_or("").to_string())).unwrap_or_else(|| s.lines().find(|l| !l.trim().is_empty()).unwrap_or("").chars().take(40).collect());
                report.push_str(&format!("{} {feat:<40} {ks:<22} {title}\n", if boxes { "62" } else { "51" }));
                let err = wp.message.as_deref().is_some_and(|m| m.starts_with("ERROR"));
                // (a choice of the Font box that is on already moves nothing: the table's label decides)
                let named = KEYS62.iter().find(|e| boxes && e.0 == *feat);
                if (before == after && !named.is_some_and(|e| e.2.starts_with('='))) || err {
                    bad.push(format!("{} {feat}: {ks} does nothing {:?}\n{}", if boxes { "6.2" } else { "5.1" }, wp.message, after.0));
                } else if let Some(e) = named.filter(|e| !reached(e.2, last, &before.0, &after.0)) {
                    bad.push(format!("6.2 {feat}: {ks} does not reach \"{}\"\n{}\n-->\n{}", e.2, before.0, after.0));
                }
            }
        }
        crate::dlg::set(false);
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::write(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("test-out/g4/help/walk.txt"), report);
        assert!(bad.is_empty(), "{} of {walked} paths are wrong:\n{}", bad.len(), bad.join("\n"));
        // every path of the table was walked in the 6.2 interface
        assert!(walked > 2 * KEYS62.len());
    }
}