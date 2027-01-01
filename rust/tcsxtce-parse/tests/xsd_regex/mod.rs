//! Translates an XML Schema regular expression, the language of a
//! `<pattern>` facet, into the syntax of the `regex` crate, whose engine
//! is a finite automaton: the strict reading a test holds a validator's
//! verdicts against.
//!
//! The language is XML Schema 1.1 Part 2, Appendix G (W3C, 2012,
//! <https://www.w3.org/TR/xmlschema11-2/#regexs>), the same as XML
//! Schema 1.0 Part 2, Appendix F, for what XTCE's schemas use. Each
//! construct becomes its `regex` equivalent:
//!
//! - every literal character, in or out of a class, is written as
//!   `\x{...}`, so that nothing the `regex` crate reads specially (`^`,
//!   `$`, `#`, `&&`, `--`, `~~`) is read so;
//! - `.` is `[^\n\r]`, which excludes the carriage return as `regex`'s
//!   own `.` doesn't;
//! - `\d` is `\p{Nd}`, `\s` is space, tab, line feed and carriage return
//!   only, `\w` is every character not in `\p{P}`, `\p{Z}` or `\p{C}`,
//!   and `\i` and `\c` are XML 1.0's `NameStartChar` and `NameChar`
//!   (fifth edition, W3C, 2008, section 2.3,
//!   <https://www.w3.org/TR/xml/#NT-NameStartChar>), as XML Schema 1.1
//!   gives them; their capitals are their complements;
//! - `\p{..}` and `\P{..}` with a general category are `regex`'s own;
//!   a block (`\p{IsBasicLatin}`) is refused, as `regex` has no blocks;
//! - a subtraction, `[a-z-[aeiou]]`, is `regex`'s difference,
//!   `[[a-z]--[aeiou]]`;
//! - a group is a non-capturing group, and the whole is anchored at both
//!   ends, as XML Schema matches a pattern against the whole value.
//!
//! Anything else the grammar doesn't allow, such as `{,3}`, a `-` in the
//! middle of a class, or an escape XML Schema doesn't have, is refused
//! with where it is.

/// XML 1.0's `NameStartChar` (fifth edition, section 2.3), as ranges of
/// code points.
const NAME_START: &[(u32, u32)] = &[
    (0x3A, 0x3A),
    (0x41, 0x5A),
    (0x5F, 0x5F),
    (0x61, 0x7A),
    (0xC0, 0xD6),
    (0xD8, 0xF6),
    (0xF8, 0x2FF),
    (0x370, 0x37D),
    (0x37F, 0x1FFF),
    (0x200C, 0x200D),
    (0x2070, 0x218F),
    (0x2C00, 0x2FEF),
    (0x3001, 0xD7FF),
    (0xF900, 0xFDCF),
    (0xFDF0, 0xFFFD),
    (0x10000, 0xEFFFF),
];

/// What XML 1.0's `NameChar` adds to `NameStartChar` (fifth edition,
/// section 2.3), as ranges of code points.
const NAME_MORE: &[(u32, u32)] = &[
    (0x2D, 0x2E),
    (0x30, 0x39),
    (0xB7, 0xB7),
    (0x300, 0x36F),
    (0x203F, 0x2040),
];

/// The general categories XML Schema's `\p{..}` names, and their
/// one-letter groups.
const CATEGORIES: &[&str] = &[
    "C", "Cc", "Cf", "Cn", "Co", "L", "Ll", "Lm", "Lo", "Lt", "Lu", "M", "Mc",
    "Me", "Mn", "N", "Nd", "Nl", "No", "P", "Pc", "Pd", "Pe", "Pf", "Pi", "Po",
    "Ps", "S", "Sc", "Sk", "Sm", "So", "Z", "Zl", "Zp", "Zs",
];

/// A pattern translated.
#[derive(Debug, Clone)]
pub struct Translated {
    /// The whole pattern, anchored, in `regex`'s syntax.
    pub regex: String,
    /// Each atom of the pattern that matches one character -- literal,
    /// class, escape or `.` -- in `regex`'s syntax, unanchored, in the
    /// pattern's order.
    pub atoms: Vec<String>,
}

/// Writes a character as `regex` reads a literal anywhere.
///
/// # Arguments
///
/// * `c` - The character.
///
/// # Returns
///
/// Its `\x{...}` form.
fn lit(c: char) -> String {
    format!("\\x{{{:X}}}", c as u32)
}

/// Writes ranges of code points as a `regex` class.
///
/// # Arguments
///
/// * `ranges` - The ranges, each its first and last code point.
///
/// # Returns
///
/// The class.
fn ranges_class(ranges: &[(u32, u32)]) -> String {
    let mut out = String::from("[");
    for &(lo, hi) in ranges {
        out.push_str(&format!("\\x{{{lo:X}}}-\\x{{{hi:X}}}"));
    }
    out.push(']');
    out
}

/// A parser of one pattern.
struct Parser<'p> {
    /// The pattern, for messages.
    pattern: &'p str,
    /// Its characters.
    chars: Vec<char>,
    /// Where the parser is.
    at: usize,
    /// The atoms met so far, for [`Translated::atoms`].
    atoms: Vec<String>,
}

impl Parser<'_> {
    /// Words a refusal at where the parser is.
    ///
    /// # Arguments
    ///
    /// * `what` - What is wrong.
    ///
    /// # Returns
    ///
    /// The message.
    fn error(&self, what: &str) -> String {
        format!(
            "pattern {:?}, at character {}: {what}",
            self.pattern,
            self.at + 1
        )
    }

    /// Gives the character where the parser is, if any.
    ///
    /// # Returns
    ///
    /// The character.
    fn peek(&self) -> Option<char> {
        self.chars.get(self.at).copied()
    }

    /// Gives the character after the one where the parser is, if any.
    ///
    /// # Returns
    ///
    /// The character.
    fn peek2(&self) -> Option<char> {
        self.chars.get(self.at + 1).copied()
    }

    /// Parses `regExp`: branches separated by `|`.
    ///
    /// # Returns
    ///
    /// The translation.
    ///
    /// # Errors
    ///
    /// Where the pattern breaks XML Schema's grammar or uses a block.
    fn reg_exp(&mut self) -> Result<String, String> {
        let mut out = self.branch()?;
        while self.peek() == Some('|') {
            self.at += 1;
            out.push('|');
            out.push_str(&self.branch()?);
        }
        Ok(out)
    }

    /// Parses `branch`: pieces, each an atom and perhaps a quantifier.
    ///
    /// # Returns
    ///
    /// The translation.
    ///
    /// # Errors
    ///
    /// As [`Parser::reg_exp`]'s.
    fn branch(&mut self) -> Result<String, String> {
        let mut out = String::new();
        while let Some(c) = self.peek() {
            if c == '|' || c == ')' {
                break;
            }
            out.push_str(&self.atom()?);
            out.push_str(&self.quantifier()?);
        }
        Ok(out)
    }

    /// Parses a quantifier, if one is there.
    ///
    /// # Returns
    ///
    /// Its translation, empty if there is none.
    ///
    /// # Errors
    ///
    /// If a `{` isn't followed by a quantity and `}`.
    fn quantifier(&mut self) -> Result<String, String> {
        match self.peek() {
            Some(c @ ('?' | '*' | '+')) => {
                self.at += 1;
                Ok(c.to_string())
            }
            Some('{') => {
                let start = self.at;
                let close = self.chars[start..]
                    .iter()
                    .position(|&c| c == '}')
                    .ok_or_else(|| self.error("a '{' with no '}'"))?;
                let body: String =
                    self.chars[start + 1..start + close].iter().collect();
                let digits = |s: &str| {
                    !s.is_empty() && s.chars().all(|c| c.is_ascii_digit())
                };
                let ok = match body.split_once(',') {
                    Some((lo, hi)) => {
                        digits(lo)
                            && (hi.is_empty()
                                || (digits(hi)
                                    && lo.parse::<u64>().ok()
                                        <= hi.parse::<u64>().ok()))
                    }
                    None => digits(&body),
                };
                if !ok {
                    return Err(self.error(&format!(
                        "{{{body}}} isn't a quantity: write {{n}}, {{n,}} \
                         or {{n,m}} with n no more than m"
                    )));
                }
                self.at = start + close + 1;
                Ok(format!("{{{body}}}"))
            }
            _ => Ok(String::new()),
        }
    }

    /// Parses an atom: a normal character, a class, or a group.
    ///
    /// # Returns
    ///
    /// The translation.
    ///
    /// # Errors
    ///
    /// As [`Parser::reg_exp`]'s.
    fn atom(&mut self) -> Result<String, String> {
        let c = self.peek().ok_or_else(|| self.error("nothing to match"))?;
        let one = match c {
            '(' => {
                self.at += 1;
                let inner = self.reg_exp()?;
                if self.peek() != Some(')') {
                    return Err(self.error("a '(' with no ')'"));
                }
                self.at += 1;
                return Ok(format!("(?:{inner})"));
            }
            '.' => {
                self.at += 1;
                "[^\\n\\r]".to_string()
            }
            '[' => self.class_expr()?,
            '\\' => self.escape()?,
            '?' | '*' | '+' | '{' | '}' | ')' | ']' => {
                return Err(self.error(&format!(
                    "{c} can't begin an atom; escape it as \\{c} to match it"
                )))
            }
            _ => {
                self.at += 1;
                lit(c)
            }
        };
        self.atoms.push(one.clone());
        Ok(one)
    }

    /// Parses an escape outside a class's ranges: a single-character
    /// escape, a multi-character escape, or a category.
    ///
    /// # Returns
    ///
    /// The translation: a literal or a class.
    ///
    /// # Errors
    ///
    /// If it isn't an escape XML Schema has, or names a block.
    fn escape(&mut self) -> Result<String, String> {
        if let Some(c) = self.single_escape() {
            return Ok(lit(c));
        }
        let e = self
            .peek2()
            .ok_or_else(|| self.error("a '\\' ends the pattern"))?;
        self.at += 2;
        Ok(match e {
            'd' => "\\p{Nd}".to_string(),
            'D' => "\\P{Nd}".to_string(),
            's' => "[\\x{20}\\x{9}\\x{A}\\x{D}]".to_string(),
            'S' => "[^\\x{20}\\x{9}\\x{A}\\x{D}]".to_string(),
            'w' => "[^\\p{P}\\p{Z}\\p{C}]".to_string(),
            'W' => "[\\p{P}\\p{Z}\\p{C}]".to_string(),
            'i' => ranges_class(NAME_START),
            'I' => format!("[^{}]", ranges_class(NAME_START)),
            'c' | 'C' => {
                let mut all = NAME_START.to_vec();
                all.extend_from_slice(NAME_MORE);
                let class = ranges_class(&all);
                if e == 'c' {
                    class
                } else {
                    format!("[^{class}]")
                }
            }
            'p' | 'P' => {
                if self.peek() != Some('{') {
                    return Err(self.error("\\p or \\P with no {"));
                }
                let close = self.chars[self.at..]
                    .iter()
                    .position(|&c| c == '}')
                    .ok_or_else(|| self.error("\\p{ with no }"))?;
                let name: String =
                    self.chars[self.at + 1..self.at + close].iter().collect();
                self.at += close + 1;
                if name.starts_with("Is") {
                    return Err(self.error(&format!(
                        "block {name}: the regex crate has no blocks, so \
                         this test can't translate it"
                    )));
                }
                if !CATEGORIES.contains(&name.as_str()) {
                    return Err(self.error(&format!(
                        "{name} isn't a category XML Schema names"
                    )));
                }
                format!("\\{e}{{{name}}}")
            }
            _ => {
                self.at -= 2;
                return Err(self
                    .error(&format!("\\{e} isn't an escape XML Schema has")));
            }
        })
    }

    /// Parses a single-character escape, if one is where the parser is.
    ///
    /// # Returns
    ///
    /// The character it stands for, with the parser moved past it; or
    /// `None`, with the parser where it was.
    fn single_escape(&mut self) -> Option<char> {
        if self.peek() != Some('\\') {
            return None;
        }
        let c = match self.peek2()? {
            'n' => '\n',
            'r' => '\r',
            't' => '\t',
            c @ ('\\' | '|' | '.' | '?' | '*' | '+' | '(' | ')' | '{' | '}'
            | '-' | '[' | ']' | '^') => c,
            _ => return None,
        };
        self.at += 2;
        Some(c)
    }

    /// Parses a class expression, `[...]`, with any subtraction in it.
    ///
    /// # Returns
    ///
    /// The translation, a class.
    ///
    /// # Errors
    ///
    /// As [`Parser::reg_exp`]'s.
    fn class_expr(&mut self) -> Result<String, String> {
        self.at += 1;
        let negated = self.peek() == Some('^');
        if negated {
            self.at += 1;
        }
        let mut items = String::new();
        let mut first = true;
        loop {
            let c =
                self.peek().ok_or_else(|| self.error("a '[' with no ']'"))?;
            match c {
                ']' if !first => break,
                '-' if self.peek2() == Some('[') && !first => {
                    self.at += 1;
                    let sub = self.class_expr()?;
                    if self.peek() != Some(']') {
                        return Err(self.error(
                            "a subtraction must end its class, as in \
                             [a-z-[aeiou]]",
                        ));
                    }
                    self.at += 1;
                    let base = if negated {
                        format!("[^{items}]")
                    } else {
                        format!("[{items}]")
                    };
                    return Ok(format!("[{base}--{sub}]"));
                }
                _ => {}
            }
            items.push_str(&self.class_item(first)?);
            first = false;
        }
        self.at += 1;
        Ok(if negated {
            format!("[^{items}]")
        } else {
            format!("[{items}]")
        })
    }

    /// Parses one item of a class: a character, a range, or an escape
    /// that stands for a set.
    ///
    /// # Arguments
    ///
    /// * `first` - Whether it is the class's first item, where a `-`
    ///             is a literal.
    ///
    /// # Returns
    ///
    /// The translation, to go inside a `regex` class.
    ///
    /// # Errors
    ///
    /// As [`Parser::reg_exp`]'s; a `-` that is neither first, last nor a
    /// range's, and a `[` that isn't a subtraction's.
    fn class_item(&mut self, first: bool) -> Result<String, String> {
        let lo = match self.class_char(first)? {
            Some(c) => c,
            None => return self.escape(),
        };
        if self.peek() == Some('-') && !matches!(self.peek2(), Some(']' | '['))
        {
            self.at += 1;
            let hi = self.class_char(false)?.ok_or_else(|| {
                self.error("a range must end in a character, not a set")
            })?;
            if hi < lo {
                return Err(
                    self.error(&format!("range {lo:?}-{hi:?} runs backwards"))
                );
            }
            return Ok(format!("{}-{}", lit(lo), lit(hi)));
        }
        Ok(lit(lo))
    }

    /// Parses one character of a class, literal or escaped.
    ///
    /// # Arguments
    ///
    /// * `first` - Whether it is the class's first item.
    ///
    /// # Returns
    ///
    /// The character; or `None`, where an escape for a set is, with the
    /// parser still at it.
    ///
    /// # Errors
    ///
    /// For a `[`, or a `-` that is neither first nor last.
    fn class_char(&mut self, first: bool) -> Result<Option<char>, String> {
        let c = self.peek().ok_or_else(|| self.error("a '[' with no ']'"))?;
        match c {
            '\\' => Ok(self.single_escape()),
            '[' => Err(self.error(
                "a '[' in a class: escape it as \\[, or write a \
                 subtraction as -[...] at the class's end",
            )),
            '-' if !first && self.peek2() != Some(']') => Err(self.error(
                "a '-' in the middle of a class: escape it as \\-, or put \
                 it first or last",
            )),
            _ => {
                self.at += 1;
                Ok(Some(c))
            }
        }
    }
}

/// Translates an XML Schema pattern into `regex`'s syntax.
///
/// # Arguments
///
/// * `pattern` - The pattern.
///
/// # Returns
///
/// The translation.
///
/// # Errors
///
/// Where the pattern breaks XML Schema's grammar, or uses a block.
pub fn translate(pattern: &str) -> Result<Translated, String> {
    let mut p = Parser {
        pattern,
        chars: pattern.chars().collect(),
        at: 0,
        atoms: Vec::new(),
    };
    let body = p.reg_exp()?;
    if p.at != p.chars.len() {
        return Err(p.error("a ')' with no '('"));
    }
    Ok(Translated {
        regex: format!("\\A(?:{body})\\z"),
        atoms: p.atoms,
    })
}

/// Compiles an XML Schema pattern, as XML Schema matches one: against
/// the whole string.
///
/// # Arguments
///
/// * `pattern` - The pattern.
///
/// # Returns
///
/// The expression, and each of the pattern's one-character atoms
/// compiled to match one whole character.
///
/// # Panics
///
/// If the pattern can't be translated, or its translation compiled.
pub fn strict(pattern: &str) -> (regex::Regex, Vec<regex::Regex>) {
    let t = translate(pattern).unwrap_or_else(|e| panic!("{e}"));
    let compile = |r: &str| {
        regex::Regex::new(r).unwrap_or_else(|e| {
            panic!("pattern {pattern:?}, translated as {r:?}: {e}")
        })
    };
    let atoms = t
        .atoms
        .iter()
        .map(|a| compile(&format!("\\A(?:{a})\\z")))
        .collect();
    (compile(&t.regex), atoms)
}
