//! The palettes of the equation editor: eight sets of keywords of the
//! equation language, each with its character (if it has one), how the
//! equation layout treats it and a short description.

/// How the layout treats a keyword.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    /// A command of the language (OVER, MATRIX …).
    Cmd,
    /// A large operator (limits go above and below).
    Big,
    /// An operator or a relation: a little space on both sides.
    Rel,
    /// An ordinary character.
    Ord,
    /// A bracket: grows after LEFT or RIGHT.
    Delim,
    /// An accent over the item before it (`x HAT`).
    Accent,
    /// A function name: set upright.
    Func,
}

/// One palette entry.  `kw` is the keyword the palette inserts; `alias`
/// are other spellings the language understands.
pub struct Item {
    pub kw: &'static str,
    pub alias: &'static [&'static str],
    pub sym: &'static str,
    pub class: Class,
    pub desc: &'static str,
}

pub struct Set {
    pub name: &'static str,
    pub items: &'static [Item],
}

use Class::*;

macro_rules! items {
    ($( ($kw:expr, [$($al:expr),*], $sym:expr, $cl:ident, $d:expr) ),* $(,)?) => {
        &[ $( Item { kw: $kw, alias: &[$($al),*], sym: $sym, class: $cl, desc: $d } ),* ]
    };
}

static COMMANDS: &[Item] = items![
    ("OVER", [], "", Cmd, "Fraction: x OVER y puts x above a bar and y below it"),
    ("SUP", ["^"], "", Cmd, "Superscript: x SUP 2 (also x^2)"),
    ("SUB", ["_"], "", Cmd, "Subscript: x SUB i (also x_i)"),
    ("SQRT", ["ROOT"], "", Cmd, "Square root sign over the next item"),
    ("NROOT", [], "", Cmd, "Root of any degree: NROOT 3 x"),
    ("FROM", [], "", Cmd, "Lower limit, set below: SUM FROM i=1"),
    ("TO", [], "", Cmd, "Upper limit, set above: SUM FROM i=1 TO n"),
    ("LEFT", [], "", Cmd, "A left bracket that grows with what follows: LEFT ("),
    ("RIGHT", [], "", Cmd, "The right bracket that closes LEFT: RIGHT )"),
    ("STACK", [], "", Cmd, "Items one above the other, centred: STACK {a # b}"),
    ("STACKALIGN", [], "", Cmd, "Stacked lines lined up at the & in each: STACKALIGN {x&=1 # y&=22}"),
    ("MATRIX", [], "", Cmd, "Rows (#) and columns (&): MATRIX {a & b # c & d}"),
    ("FUNC", [], "", Cmd, "Set a word upright like a function name: FUNC sgn"),
    ("UNDERLINE", [], "", Cmd, "A line under the next item"),
    ("OVERLINE", [], "", Cmd, "A line over the next item"),
    ("{", [], "", Cmd, "Start of a group: {a + b} OVER 2"),
    ("}", [], "", Cmd, "End of a group"),
    ("HORZ", [], "", Cmd, "Move what follows sideways by n hundredths of the font size: HORZ 50"),
    ("VERT", [], "", Cmd, "Move what follows up (or down if negative) by n hundredths of the font size"),
    ("~", [], "", Cmd, "A normal space (blanks you type are not shown)"),
    ("`", [], "", Cmd, "A thin space"),
    ("BINOM", [], "", Cmd, "Binomial coefficient in parentheses: BINOM n k"),
    ("&", [], "", Cmd, "Column separator in MATRIX and STACKALIGN"),
    ("#", [], "", Cmd, "Row separator in STACK, STACKALIGN and MATRIX"),
    ("MATFORM", [], "", Cmd, "Column alignment of a matrix: MATRIX {MATFORM {ALIGNL & ALIGNR} …}"),
    ("ALIGNL", [], "", Cmd, "Line up an item of a stack or matrix at the left"),
    ("ALIGNR", [], "", Cmd, "Line up an item of a stack or matrix at the right"),
    ("ALIGNC", [], "", Cmd, "Centre an item of a stack or matrix"),
    ("PHANTOM", [], "", Cmd, "Takes the room of the next item without showing it"),
    (".", [], "", Cmd, "No bracket at all after LEFT or RIGHT: LEFT . x RIGHT |"),
    ("\\", [], "", Cmd, "The next character or word as it is, not a command: \\{"),
    ("BOLD", [], "", Cmd, "Bold: BOLD x"),
    ("ITAL", [], "", Cmd, "Italic: ITAL 2"),
    ("OVERSM", [], "", Cmd, "A fraction in a smaller size: 1 OVERSM 2"),
    ("BINOMSM", [], "", Cmd, "A binomial coefficient in a smaller size"),
    ("LINESPACE", [], "", Cmd, "Spacing between the lines of the next stack or matrix, in percent: LINESPACE 150"),
    ("LONGDIV", [], "", Cmd, "Long division sign with a curve: LONGDIV 1234"),
    ("LONGDIVS", [], "", Cmd, "Long division sign with a straight line"),
    ("SCALESYM", [], "", Cmd, "Scale an item by n percent: SCALESYM 200 SUM"),
];

static LARGE: &[Item] = items![
    ("SUM", [], "∑", Big, "Sum sign, large"),
    ("SMALLSUM", [], "∑", Ord, "Sum sign, text size"),
    ("INT", ["INTEGRAL"], "∫", Big, "Integral sign, large"),
    ("SMALLINT", [], "∫", Ord, "Integral sign, text size"),
    ("OINT", [], "∮", Big, "Contour integral, large"),
    ("SMALLOINT", [], "∮", Ord, "Contour integral, text size"),
    ("PROD", ["PRODUCT"], "∏", Big, "Product sign, large"),
    ("SMALLPROD", [], "∏", Ord, "Product sign, text size"),
    ("COPROD", [], "∐", Big, "Coproduct sign, large"),
    ("SMALLCOPROD", [], "∐", Ord, "Coproduct sign, text size"),
    ("CAP", ["INTER"], "∩", Rel, "Intersection of two sets"),
    ("BIGCAP", [], "⋂", Big, "Intersection of many sets, large"),
    ("CUP", ["UNION"], "∪", Rel, "Union of two sets"),
    ("BIGCUP", [], "⋃", Big, "Union of many sets, large"),
    ("UPLUS", [], "⊎", Rel, "Union of multisets"),
    ("BIGUPLUS", [], "⨄", Big, "Union of multisets, large"),
    ("SQCAP", [], "⊓", Rel, "Square intersection"),
    ("BIGSQCAP", [], "⨅", Big, "Square intersection, large"),
    ("SQCUP", [], "⊔", Rel, "Square union"),
    ("BIGSQCUP", [], "⨆", Big, "Square union, large"),
    ("OR", ["VEE"], "∨", Rel, "Logical or"),
    ("BIGVEE", [], "⋁", Big, "Logical or of many terms, large"),
    ("AND", ["WEDGE"], "∧", Rel, "Logical and"),
    ("BIGWEDGE", [], "⋀", Big, "Logical and of many terms, large"),
    ("OPLUS", [], "⊕", Rel, "Plus in a circle"),
    ("BIGOPLUS", [], "⨁", Big, "Plus in a circle, large"),
    ("OMINUS", [], "⊖", Rel, "Minus in a circle"),
    ("BIGOMINUS", [], "⊖", Big, "Minus in a circle, large"),
    ("OTIMES", [], "⊗", Rel, "Times in a circle"),
    ("BIGOTIMES", [], "⨂", Big, "Times in a circle, large"),
    ("ODIV", [], "⊘", Rel, "Slash in a circle"),
    ("BIGODIV", [], "⊘", Big, "Slash in a circle, large"),
    ("ODOT", [], "⊙", Rel, "Dot in a circle"),
    ("BIGODOT", [], "⨀", Big, "Dot in a circle, large"),
    ("LPAREN", [], "(", Delim, "Left parenthesis, large"),
    ("RPAREN", [], ")", Delim, "Right parenthesis, large"),
    ("LBRACK", [], "[", Delim, "Left square bracket, large"),
    ("RBRACK", [], "]", Delim, "Right square bracket, large"),
    ("LDBRACK", [], "⟦", Delim, "Left double square bracket"),
    ("RDBRACK", [], "⟧", Delim, "Right double square bracket"),
    ("LBRACE", [], "{", Delim, "Left curly brace (a brace you see, not a group)"),
    ("RBRACE", [], "}", Delim, "Right curly brace (a brace you see, not a group)"),
    ("LFLOOR", [], "⌊", Delim, "Left floor bracket"),
    ("RFLOOR", [], "⌋", Delim, "Right floor bracket"),
    ("LCEIL", [], "⌈", Delim, "Left ceiling bracket"),
    ("RCEIL", [], "⌉", Delim, "Right ceiling bracket"),
    ("LANGLE", [], "⟨", Delim, "Left angle bracket"),
    ("RANGLE", [], "⟩", Delim, "Right angle bracket"),
    ("SLASH", [], "/", Delim, "Slash, large"),
    ("BACKSLASH", [], "\\", Delim, "Backslash, large"),
    ("LINE", [], "|", Delim, "Vertical line"),
    ("DLINE", [], "‖", Delim, "Double vertical line"),
];

static SYMBOLS: &[Item] = items![
    ("'", [], "′", Ord, "Prime"),
    ("''", [], "″", Ord, "Double prime"),
    ("'''", [], "‴", Ord, "Triple prime"),
    ("INF", ["INFINITY"], "∞", Ord, "Infinity"),
    ("PARTIAL", [], "∂", Ord, "Partial derivative"),
    ("GRAD", ["NABLA"], "∇", Ord, "Nabla, the gradient"),
    ("TIMES", [], "×", Rel, "Multiplication cross"),
    ("DIV", [], "÷", Rel, "Division sign"),
    ("PLUSMINUS", ["+-", "PM"], "±", Rel, "Plus or minus"),
    ("MINUSPLUS", ["-+", "MP"], "∓", Rel, "Minus or plus"),
    ("CDOT", [], "⋅", Rel, "Multiplication dot, raised"),
    ("XOR", [], "⊻", Rel, "Exclusive or"),
    ("LE", ["<=", "LEQ"], "≤", Rel, "Less than or equal to"),
    ("GE", [">=", "GEQ"], "≥", Rel, "Greater than or equal to"),
    ("LL", ["<<"], "≪", Rel, "Much less than"),
    ("GG", [">>"], "≫", Rel, "Much greater than"),
    ("LLL", [], "⋘", Rel, "Very much less than"),
    ("GGG", [], "⋙", Rel, "Very much greater than"),
    ("NE", ["!=", "<>", "NEQ"], "≠", Rel, "Not equal to"),
    ("NOT", [], "¬", Ord, "Logical not"),
    ("PREC", [], "≺", Rel, "Comes before"),
    ("SUCC", [], "≻", Rel, "Comes after"),
    ("PRECEQ", [], "≼", Rel, "Comes before or equals"),
    ("SUCCEQ", [], "≽", Rel, "Comes after or equals"),
    ("EQUIV", ["=="], "≡", Rel, "Equivalent, identical to"),
    ("NEQUIV", [], "≢", Rel, "Not equivalent"),
    ("SIM", [], "∼", Rel, "Similar to"),
    ("SIMEQ", [], "≃", Rel, "Similar or equal to"),
    ("APPROX", [], "≈", Rel, "About equal to"),
    ("CONG", [], "≅", Rel, "Congruent to"),
    ("PROPTO", [], "∝", Rel, "In proportion to"),
    ("DOTEQ", [], "≐", Rel, "Equal by definition (dot over the sign)"),
    ("PARALLEL", [], "∥", Rel, "Parallel to"),
    ("PERP", [], "⊥", Rel, "Perpendicular to"),
    ("FORALL", [], "∀", Ord, "For every"),
    ("EXISTS", [], "∃", Ord, "There is"),
    ("THEREFORE", [], "∴", Rel, "So it follows"),
    ("BECAUSE", [], "∵", Rel, "Since"),
    ("IDENTICAL", [], "∷", Rel, "Proportion sign (four dots)"),
    ("DSUM", [], "∔", Rel, "Plus with a dot over it, the direct sum"),
    ("QEQUAL", [], "≟", Rel, "Equal sign with a question mark"),
    ("IMAGE", [], "≒", Rel, "Equal sign between falling dots"),
    ("RIMAGE", [], "≓", Rel, "Equal sign between rising dots"),
    ("ISO", [], "≎", Rel, "Isomorphic to"),
    ("NISO", [], "≇", Rel, "Not isomorphic to"),
    ("ASYMEQ", [], "≍", Rel, "Asymptotically equal"),
    ("NASYMEQ", [], "≭", Rel, "Not asymptotically equal"),
    ("SMILE", [], "⌣", Rel, "Smile arc"),
    ("FROWN", [], "⌢", Rel, "Frown arc"),
    ("BETWEEN", [], "≬", Rel, "Between"),
    ("WREATH", [], "≀", Rel, "Wreath product"),
    ("TOP", [], "⊤", Ord, "Top (an upside-down perpendicular)"),
    ("ASSERT", [], "⊢", Rel, "Proves, assertion"),
    ("MASSERT", [], "⊣", Rel, "Assertion turned the other way"),
    ("MODELS", [], "⊨", Rel, "Models, is true in"),
    ("ANGLE", [], "∠", Ord, "Angle"),
    ("MSANGLE", [], "∡", Ord, "Measured angle"),
    ("SANGLE", [], "∢", Ord, "Spherical angle"),
    ("RTANGLE", [], "⊾", Ord, "Right angle"),
    ("DEG", ["DEGREE"], "°", Ord, "Degree"),
];

static GREEK: &[Item] = items![
    ("alpha", [], "α", Ord, "small alpha"),
    ("beta", [], "β", Ord, "small beta"),
    ("gamma", [], "γ", Ord, "small gamma"),
    ("delta", [], "δ", Ord, "small delta"),
    ("epsilon", [], "ε", Ord, "small epsilon"),
    ("varepsilon", [], "ϵ", Ord, "small epsilon, other shape"),
    ("zeta", [], "ζ", Ord, "small zeta"),
    ("eta", [], "η", Ord, "small eta"),
    ("theta", [], "θ", Ord, "small theta"),
    ("vartheta", [], "ϑ", Ord, "small theta, other shape"),
    ("iota", [], "ι", Ord, "small iota"),
    ("kappa", [], "κ", Ord, "small kappa"),
    ("lambda", [], "λ", Ord, "small lambda"),
    ("mu", [], "μ", Ord, "small mu"),
    ("nu", [], "ν", Ord, "small nu"),
    ("xi", [], "ξ", Ord, "small xi"),
    ("omicron", [], "ο", Ord, "small omicron"),
    ("pi", [], "π", Ord, "small pi"),
    ("varpi", [], "ϖ", Ord, "small pi, other shape"),
    ("rho", [], "ρ", Ord, "small rho"),
    ("varrho", [], "ϱ", Ord, "small rho, other shape"),
    ("sigma", [], "σ", Ord, "small sigma"),
    ("varsigma", [], "ς", Ord, "small sigma, final form"),
    ("tau", [], "τ", Ord, "small tau"),
    ("upsilon", [], "υ", Ord, "small upsilon"),
    ("phi", [], "φ", Ord, "small phi"),
    ("varphi", [], "ϕ", Ord, "small phi, other shape"),
    ("chi", [], "χ", Ord, "small chi"),
    ("psi", [], "ψ", Ord, "small psi"),
    ("omega", [], "ω", Ord, "small omega"),
    ("ALPHA", [], "Α", Ord, "capital alpha"),
    ("BETA", [], "Β", Ord, "capital beta"),
    ("GAMMA", [], "Γ", Ord, "capital gamma"),
    ("DELTA", [], "Δ", Ord, "capital delta"),
    ("EPSILON", [], "Ε", Ord, "capital epsilon"),
    ("ZETA", [], "Ζ", Ord, "capital zeta"),
    ("ETA", [], "Η", Ord, "capital eta"),
    ("THETA", [], "Θ", Ord, "capital theta"),
    ("IOTA", [], "Ι", Ord, "capital iota"),
    ("KAPPA", [], "Κ", Ord, "capital kappa"),
    ("LAMBDA", [], "Λ", Ord, "capital lambda"),
    ("MU", [], "Μ", Ord, "capital mu"),
    ("NU", [], "Ν", Ord, "capital nu"),
    ("XI", [], "Ξ", Ord, "capital xi"),
    ("OMICRON", [], "Ο", Ord, "capital omicron"),
    ("PI", [], "Π", Ord, "capital pi"),
    ("RHO", [], "Ρ", Ord, "capital rho"),
    ("SIGMA", [], "Σ", Ord, "capital sigma"),
    ("TAU", [], "Τ", Ord, "capital tau"),
    ("UPSILON", [], "Υ", Ord, "capital upsilon"),
    ("PHI", [], "Φ", Ord, "capital phi"),
    ("CHI", [], "Χ", Ord, "capital chi"),
    ("PSI", [], "Ψ", Ord, "capital psi"),
    ("OMEGA", [], "Ω", Ord, "capital omega"),
];

static ARROWS: &[Item] = items![
    ("GETS", ["<-", "LEFTARROW"], "←", Rel, "Arrow to the left"),
    ("BECOMES", ["->", "RIGHTARROW"], "→", Rel, "Arrow to the right"),
    ("UPARROW", [], "↑", Rel, "Arrow up"),
    ("DOWNARROW", [], "↓", Rel, "Arrow down"),
    ("LRARROW", [], "↔", Rel, "Arrow both ways, left and right"),
    ("UDARROW", [], "↕", Rel, "Arrow both ways, up and down"),
    ("LLARROWS", [], "⇇", Rel, "Two arrows to the left"),
    ("RRARROWS", [], "⇉", Rel, "Two arrows to the right"),
    ("LRARROWS", [], "⇆", Rel, "Arrow to the left over one to the right"),
    ("RLARROWS", [], "⇄", Rel, "Arrow to the right over one to the left"),
    ("DLEFTARROW", [], "⇐", Rel, "Double arrow to the left (is implied by)"),
    ("IMPLIES", ["DRIGHTARROW"], "⇒", Rel, "Double arrow to the right (implies)"),
    ("DUPARROW", [], "⇑", Rel, "Double arrow up"),
    ("DDOWNARROW", [], "⇓", Rel, "Double arrow down"),
    ("IFF", ["DLRARROW"], "⇔", Rel, "Double arrow both ways (if and only if)"),
    ("DUDARROW", [], "⇕", Rel, "Double arrow up and down"),
    ("NEARROW", [], "↗", Rel, "Arrow up to the right"),
    ("SEARROW", [], "↘", Rel, "Arrow down to the right"),
    ("SWARROW", [], "↙", Rel, "Arrow down to the left"),
    ("NWARROW", [], "↖", Rel, "Arrow up to the left"),
    ("LEADSTO", [], "↝", Rel, "Wavy arrow to the right"),
    ("LHARPOONUP", [], "↼", Rel, "Harpoon to the left, barb up"),
    ("LHARPOONDOWN", [], "↽", Rel, "Harpoon to the left, barb down"),
    ("RHARPOONUP", [], "⇀", Rel, "Harpoon to the right, barb up"),
    ("RHARPOONDOWN", [], "⇁", Rel, "Harpoon to the right, barb down"),
    ("LRHARPOONS", [], "⇋", Rel, "Harpoon to the left over one to the right"),
    ("RLHARPOONS", [], "⇌", Rel, "Harpoon to the right over one to the left (equilibrium)"),
    ("UHARPOONL", [], "↿", Rel, "Harpoon up, barb left"),
    ("UHARPOONR", [], "↾", Rel, "Harpoon up, barb right"),
    ("DHARPOONL", [], "⇃", Rel, "Harpoon down, barb left"),
    ("DHARPOONR", [], "⇂", Rel, "Harpoon down, barb right"),
    ("HOOKLEFT", [], "↩", Rel, "Arrow to the left with a hook"),
    ("HOOKRIGHT", [], "↪", Rel, "Arrow to the right with a hook"),
    ("MAPSTO", [], "↦", Rel, "Maps to"),
    ("TRILEFT", [], "◁", Rel, "Triangle pointing left"),
    ("TRIRIGHT", [], "▷", Rel, "Triangle pointing right"),
    ("TRIUP", [], "△", Rel, "Triangle pointing up"),
    ("TRIDOWN", [], "▽", Rel, "Triangle pointing down"),
    ("STRILEFT", [], "◃", Rel, "Small triangle pointing left"),
    ("STRIRIGHT", [], "▹", Rel, "Small triangle pointing right"),
    ("BIGTRIUP", [], "◬", Rel, "Large triangle pointing up"),
    ("BIGTRIDOWN", [], "⛛", Rel, "Large triangle pointing down"),
    ("SOLIDTRILEFT", [], "◀", Rel, "Solid triangle pointing left"),
    ("SOLIDTRIRIGHT", [], "▶", Rel, "Solid triangle pointing right"),
    ("SOLIDTRIUP", [], "▲", Rel, "Solid triangle pointing up"),
    ("SOLIDTRIDOWN", [], "▼", Rel, "Solid triangle pointing down"),
    ("DEFINEDAS", [], "≜", Rel, "Equal sign with a triangle: defined as"),
    ("CORRESPONDS", [], "≘", Rel, "Corresponds to"),
    ("BOWTIE", [], "⋈", Rel, "Bowtie, a join"),
    ("STAR", [], "⋆", Rel, "Small solid star"),
    ("BIGSTAR", [], "★", Ord, "Large solid star"),
    ("DIAMOND", [], "⋄", Rel, "Diamond"),
    ("SOLIDDIAMOND", [], "◆", Ord, "Solid diamond"),
    ("HOLLOWDIAMOND", [], "◇", Ord, "Hollow diamond"),
    ("BIGCIRCLE", [], "◯", Rel, "Large circle"),
    ("CIRC", [], "○", Rel, "Circle"),
    ("SMALLCIRC", [], "∘", Rel, "Small circle, composition"),
    ("BULLET", [], "∙", Rel, "Small solid circle"),
    ("SQUARE", [], "□", Ord, "Square"),
    ("SOLIDSQUARE", [], "■", Ord, "Solid square"),
];

static SETS: &[Item] = items![
    ("SETMINUS", [], "∖", Rel, "Set difference"),
    ("SUBSET", [], "⊂", Rel, "Proper subset of"),
    ("SUPSET", [], "⊃", Rel, "Proper superset of"),
    ("SUBSETEQ", [], "⊆", Rel, "Subset of or equal to"),
    ("SUPSETEQ", [], "⊇", Rel, "Superset of or equal to"),
    ("SUBSETNEQ", [], "⊊", Rel, "Subset of and not equal to"),
    ("SUPSETNEQ", [], "⊋", Rel, "Superset of and not equal to"),
    ("SQSUBSET", [], "⊏", Rel, "Square subset"),
    ("SQSUPSET", [], "⊐", Rel, "Square superset"),
    ("SQSUBSETEQ", [], "⊑", Rel, "Square subset or equal"),
    ("SQSUPSETEQ", [], "⊒", Rel, "Square superset or equal"),
    ("SQSUBSETNEQ", [], "⋤", Rel, "Square subset, not equal"),
    ("SQSUPSETNEQ", [], "⋥", Rel, "Square superset, not equal"),
    ("IN", [], "∈", Rel, "Is an element of"),
    ("NOTIN", [], "∉", Rel, "Is not an element of"),
    ("OWNS", ["NI"], "∋", Rel, "Has as an element"),
    ("EMPTYSET", [], "∅", Ord, "The empty set"),
    ("DCUP", [], "⋓", Rel, "Double union"),
    ("DCAP", [], "⋒", Rel, "Double intersection"),
    ("DSUBSET", [], "⋐", Rel, "Double subset"),
    ("DSUPSET", [], "⋑", Rel, "Double superset"),
    ("NSUBSET", [], "⊄", Rel, "Not a subset of"),
    ("NSUPSET", [], "⊅", Rel, "Not a superset of"),
    ("NSUBSETEQ", [], "⊈", Rel, "Neither subset of nor equal to"),
    ("NSUPSETEQ", [], "⊉", Rel, "Neither superset of nor equal to"),
    ("NSQSUBSETEQ", [], "⋢", Rel, "Not square subset or equal"),
    ("NSQSUPSETEQ", [], "⋣", Rel, "Not square superset or equal"),
    ("NLESS", [], "≮", Rel, "Not less than"),
    ("NLE", [], "≰", Rel, "Neither less than nor equal to"),
    ("NGREATER", [], "≯", Rel, "Not greater than"),
    ("NGE", [], "≱", Rel, "Neither greater than nor equal to"),
    ("NSIM", [], "≁", Rel, "Not similar to"),
    ("NSIMEQ", [], "≄", Rel, "Not similar or equal to"),
    ("NCONG", [], "≆", Rel, "Not congruent to"),
    ("NAPPROX", [], "≉", Rel, "Not about equal to"),
    ("NPREC", [], "⊀", Rel, "Does not come before"),
    ("NPRECEQ", [], "⋠", Rel, "Neither comes before nor equals"),
    ("NSUCC", [], "⊁", Rel, "Does not come after"),
    ("NSUCCEQ", [], "⋡", Rel, "Neither comes after nor equals"),
    ("NPARALLEL", [], "∦", Rel, "Not parallel to"),
    ("NDIVIDES", [], "∤", Rel, "Does not divide"),
    ("NEXISTS", [], "∄", Ord, "There is no"),
    ("REAL", [], "ℜ", Ord, "Real part (Fraktur R)"),
    ("IMAG", [], "ℑ", Ord, "Imaginary part (Fraktur I)"),
    ("FRAKC", [], "ℭ", Ord, "Fraktur C"),
    ("FRAKZ", [], "ℨ", Ord, "Fraktur Z"),
    ("WEIERP", [], "℘", Ord, "Weierstrass p"),
    ("HBAR", [], "ℏ", Ord, "Planck's constant over two pi"),
    ("LAPLACE", [], "ℒ", Ord, "Script L, the Laplace transform"),
    ("SCRIPTE", [], "ℰ", Ord, "Script E"),
    ("FOURIER", [], "ℱ", Ord, "Script F, the Fourier transform"),
    ("COMPLEX", [], "ℂ", Ord, "Hollow C: the complex numbers"),
    ("INTEGER", [], "ℤ", Ord, "Hollow Z: the integers"),
    ("NATURAL", [], "ℕ", Ord, "Hollow N: the natural numbers"),
    ("RATIONAL", [], "ℚ", Ord, "Hollow Q: the rational numbers"),
    ("REALNUM", [], "ℝ", Ord, "Hollow R: the real numbers"),
    ("MHO", [], "℧", Ord, "Mho, the unit of conductance"),
    ("ANGSTROM", [], "Å", Ord, "Angstrom unit"),
    ("ERROR", [], "ℯ", Ord, "Script e"),
    ("LITER", [], "ℓ", Ord, "Script l, the liter"),
    ("ALEPH", [], "ℵ", Ord, "Aleph, the size of infinite sets"),
];

static OTHER: &[Item] = items![
    ("HAT", [], "\u{302}", Accent, "Hat over the item before it: x HAT"),
    ("ACUTE", [], "\u{301}", Accent, "Acute accent over the item before it"),
    ("GRAVE", [], "\u{300}", Accent, "Grave accent over the item before it"),
    ("DOT", [], "\u{307}", Accent, "One dot over the item before it: x DOT"),
    ("DDOT", [], "\u{308}", Accent, "Two dots over the item before it"),
    ("DDDOT", [], "\u{20db}", Accent, "Three dots over the item before it"),
    ("TILDE", [], "\u{303}", Accent, "Tilde over the item before it"),
    ("BREVE", [], "\u{306}", Accent, "Breve over the item before it"),
    ("CHECK", [], "\u{30c}", Accent, "Check (caron) over the item before it"),
    ("BAR", [], "\u{305}", Accent, "Bar over the item before it: x BAR"),
    ("CIRCLE", [], "\u{30a}", Accent, "Small circle over the item before it"),
    ("VEC", [], "\u{20d7}", Accent, "Vector arrow over the item before it: x VEC"),
    ("DYAD", [], "\u{20e1}", Accent, "Arrow both ways over the item before it"),
    ("DOTSAXIS", ["CDOTS"], "⋯", Ord, "Three dots, centred"),
    ("DOTSLOW", ["DOTS", "LDOTS"], "…", Ord, "Three dots on the baseline"),
    ("DOTSVERT", ["VDOTS"], "⋮", Ord, "Three dots, upright"),
    ("DOTSDIAG", ["DDOTS"], "⋱", Ord, "Three dots, slanting down"),
];

static FUNCTIONS: &[Item] = items![
    ("cos", [], "", Func, "Cosine"),
    ("sin", [], "", Func, "Sine"),
    ("tan", [], "", Func, "Tangent"),
    ("arccos", [], "", Func, "Inverse cosine"),
    ("arcsin", [], "", Func, "Inverse sine"),
    ("arctan", [], "", Func, "Inverse tangent"),
    ("cosh", [], "", Func, "Hyperbolic cosine"),
    ("sinh", [], "", Func, "Hyperbolic sine"),
    ("tanh", [], "", Func, "Hyperbolic tangent"),
    ("cot", [], "", Func, "Cotangent"),
    ("coth", [], "", Func, "Hyperbolic cotangent"),
    ("sec", [], "", Func, "Secant"),
    ("cosec", ["csc"], "", Func, "Cosecant"),
    ("exp", [], "", Func, "Exponential function"),
    ("log", [], "", Func, "Logarithm"),
    ("ln", [], "", Func, "Natural logarithm"),
    ("lim", [], "", Func, "Limit (use FROM for what goes below)"),
    ("liminf", [], "", Func, "Lower limit"),
    ("limsup", [], "", Func, "Upper limit"),
    ("min", [], "", Func, "Smallest value"),
    ("max", [], "", Func, "Largest value"),
    ("gcd", [], "", Func, "Greatest common divisor"),
    ("arc", [], "", Func, "Arc"),
    ("det", [], "", Func, "Determinant"),
    ("mod", [], "", Func, "Remainder (modulo)"),
];

/// The eight sets in the order PgDn goes through them.
pub static PALETTE: [Set; 8] = [
    Set { name: "Commands", items: COMMANDS },
    Set { name: "Large", items: LARGE },
    Set { name: "Symbols", items: SYMBOLS },
    Set { name: "Greek", items: GREEK },
    Set { name: "Arrows", items: ARROWS },
    Set { name: "Sets", items: SETS },
    Set { name: "Other", items: OTHER },
    Set { name: "Functions", items: FUNCTIONS },
];

fn all() -> impl Iterator<Item = &'static Item> {
    PALETTE.iter().flat_map(|s| s.items.iter())
}

/// The palette item of a keyword or one of its other spellings.  Greek
/// letters tell small and capital by their case; every other keyword
/// may be written in any case.
pub fn find(w: &str) -> Option<&'static Item> {
    if let Some(it) = GREEK.iter().find(|i| i.kw == w) {
        return Some(it);
    }
    all().filter(|i| !GREEK.iter().any(|g| std::ptr::eq(g, *i))).find(|i| i.kw.eq_ignore_ascii_case(w) || i.alias.iter().any(|a| a.eq_ignore_ascii_case(w)))
}

/// The palette item whose character this is (not commands, functions or
/// brackets, which stay what they are when typed).
pub fn by_symbol(s: &str) -> Option<&'static Item> {
    if s.is_ascii() {
        return None;
    }
    all().find(|i| i.sym == s && !matches!(i.class, Class::Cmd | Class::Func | Class::Delim))
}

/// How a palette item looks in the palette: its character (accents over
/// a dotted circle) or, without one, its keyword.
pub fn shown(it: &Item) -> String {
    if it.sym.is_empty() {
        return it.kw.to_string();
    }
    if it.class == Class::Accent {
        return it.sym.chars().next().and_then(spacing).map(String::from).unwrap_or_default();
    }
    it.sym.to_string()
}

/// The accent of a combining character as a character of its own (for
/// the text screen, where one cell holds one character); `None` for other
/// characters.
pub fn spacing(c: char) -> Option<char> {
    Some(match c {
        '\u{302}' => 'ˆ',
        '\u{301}' => '´',
        '\u{300}' => '`',
        '\u{307}' => '˙',
        '\u{308}' => '¨',
        '\u{20db}' => '⋯',
        '\u{303}' => '˜',
        '\u{306}' => '˘',
        '\u{30c}' => 'ˇ',
        '\u{305}' => '¯',
        '\u{30a}' => '˚',
        '\u{20d7}' => '→',
        '\u{20e1}' => '↔',
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eq_palette_no_keyword_twice_in_a_set() {
        for s in &PALETTE {
            let mut seen = std::collections::HashSet::new();
            for it in s.items {
                for w in std::iter::once(&it.kw).chain(it.alias.iter()) {
                    // Greek: small and capital are different keywords
                    let k = if s.name == "Greek" { w.to_string() } else { w.to_uppercase() };
                    assert!(seen.insert(k), "{} twice in {}", w, s.name);
                }
                assert!(!it.desc.is_empty());
            }
        }
        // across sets every keyword leads to its own item
        for s in &PALETTE {
            for it in s.items {
                assert!(std::ptr::eq(find(it.kw).unwrap(), it), "{} in {}", it.kw, s.name);
            }
        }
        assert_eq!(PALETTE.iter().map(|s| s.name).collect::<Vec<_>>(), ["Commands", "Large", "Symbols", "Greek", "Arrows", "Sets", "Other", "Functions"]);
    }

    #[test]
    fn eq_palette_lookup() {
        assert_eq!(find("alpha").unwrap().sym, "α");
        assert_eq!(find("ALPHA").unwrap().sym, "Α");
        assert_eq!(find("sum").unwrap().class, Class::Big);
        assert_eq!(find("<=").unwrap().kw, "LE");
        assert_eq!(find("Infinity").unwrap().sym, "∞");
        assert_eq!(by_symbol("∑").unwrap().kw, "SUM");
        assert!(by_symbol("(").is_none());
        assert_eq!(shown(find("HAT").unwrap()), "ˆ");
    }
}
