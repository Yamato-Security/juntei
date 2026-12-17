// Copyright (C) 2026 Shirofune Security Co., Ltd.
//
// Unless explicitly acquired and licensed from Licensor under another license, the contents of this
// file are subject to the Reciprocal Public License ("RPL") Version 1.5, or subsequent versions as
// allowed by the RPL, and You may not copy or use this file in either source code or executable
// form, except in compliance with the terms and conditions of the RPL.
//
// All software distributed under the RPL is provided strictly on an "AS IS" basis, WITHOUT WARRANTY
// OF ANY KIND, EITHER EXPRESS OR IMPLIED, AND LICENSOR HEREBY DISCLAIMS ALL SUCH WARRANTIES,
// INCLUDING WITHOUT LIMITATION, ANY WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR
// PURPOSE, QUIET ENJOYMENT, OR NON-INFRINGEMENT. See the RPL for specific language governing rights
// and limitations under the RPL.

//! WMI filters, estimated from what Active Directory records about a computer.
//!
//! A WMI filter (`msWMI-Som`) holds one or more WQL queries in `msWMI-Parm2`:
//! `<count>;` then, per query, `<length of language>;<length of namespace>;<length of query>;
//! <language>;<namespace>;<query>;` (the lengths are those of the texts that follow). The
//! filter passes on a computer when every query returns at least one instance.
//!
//! Offline, only queries on the single-instance classes `Win32_OperatingSystem` and
//! `Win32_ComputerSystem` of `root\CIMv2` can be estimated, and only for the properties that
//! follow from the computer object: the operating system name and version, whether it is a
//! domain controller or a server, its name and domain. Anything else is `Unknown`, with the
//! reason. Text is compared as WMI compares it: case-insensitively and character by character,
//! so `Version >= "6.2"` is false for `10.0.19045`, as it is on the computer.

use std::fmt;

/// What AD says about a computer, for the estimate.
#[derive(Clone, Debug, Default)]
pub struct ComputerFacts {
    /// sAMAccountName without `$`, or the object's name.
    pub name: Option<String>,
    /// The DNS domain (dNSHostName after the first label, or the domain's DNS name).
    pub domain: Option<String>,
    /// operatingSystem (`Windows Server 2019 Datacenter`).
    pub operating_system: Option<String>,
    /// operatingSystemVersion (`10.0 (17763)`).
    pub operating_system_version: Option<String>,
    pub domain_controller: bool,
    /// Whether this DC holds the PDC emulator role: `None` when it couldn't be read.
    pub pdc: Option<bool>,
}

impl ComputerFacts {
    /// `10.0 (19045)` → `10.0.19045`, as Win32_OperatingSystem.Version has it.
    fn version(&self) -> Option<String> {
        let raw = self.operating_system_version.as_deref()?.trim();
        match raw.split_once('(') {
            Some((version, build)) => {
                let build = build.trim_end_matches(')').trim();
                Some(format!("{}.{build}", version.trim()))
            }
            None => Some(raw.to_owned()),
        }
    }

    fn build(&self) -> Option<String> {
        let raw = self.operating_system_version.as_deref()?;
        let build = raw.split_once('(')?.1.trim_end_matches(')').trim();
        (!build.is_empty()).then(|| build.to_owned())
    }

    fn caption(&self) -> Option<String> {
        let os = self.operating_system.as_deref()?.trim();
        Some(if os.to_ascii_lowercase().starts_with("microsoft") {
            os.to_owned()
        } else {
            format!("Microsoft {os}")
        })
    }

    fn is_server(&self) -> Option<bool> {
        let os = self.operating_system.as_deref()?;
        Some(self.domain_controller || os.to_ascii_lowercase().contains("server"))
    }
}

/// An estimate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Estimate {
    Pass,
    Fail,
    Unknown(String),
}

impl Estimate {
    fn and(self, other: impl FnOnce() -> Estimate) -> Estimate {
        match self {
            Estimate::Fail => Estimate::Fail,
            Estimate::Pass => other(),
            Estimate::Unknown(reason) => match other() {
                Estimate::Fail => Estimate::Fail,
                _ => Estimate::Unknown(reason),
            },
        }
    }

    fn or(self, other: impl FnOnce() -> Estimate) -> Estimate {
        match self {
            Estimate::Pass => Estimate::Pass,
            Estimate::Fail => other(),
            Estimate::Unknown(reason) => match other() {
                Estimate::Pass => Estimate::Pass,
                _ => Estimate::Unknown(reason),
            },
        }
    }

    fn not(self) -> Estimate {
        match self {
            Estimate::Pass => Estimate::Fail,
            Estimate::Fail => Estimate::Pass,
            unknown => unknown,
        }
    }

    pub fn label(&self) -> String {
        match self {
            Estimate::Pass => "Pass (estimated from AD)".into(),
            Estimate::Fail => "Fail (estimated from AD)".into(),
            Estimate::Unknown(reason) => format!("Unknown: {reason}"),
        }
    }
}

/// One query of a filter.
#[derive(Clone, Debug, PartialEq)]
pub struct Query {
    pub language: String,
    pub namespace: String,
    pub text: String,
}

/// The length-prefixed queries of `msWMI-Parm2`, measured in Windows UTF-16 code units.
pub fn parse_queries(value: &str) -> Result<Vec<Query>, String> {
    let chars: Vec<u16> = value.encode_utf16().collect();
    let mut at = 0;
    let field = |at: &mut usize| -> Option<String> {
        let start = *at;
        while *at < chars.len() && chars[*at] != u16::from(b';') {
            *at += 1;
        }
        let text = String::from_utf16(chars.get(start..*at)?).ok()?;
        *at += 1;
        Some(text)
    };
    let count: usize = field(&mut at)
        .and_then(|c| c.trim().parse().ok())
        .ok_or("msWMI-Parm2 doesn't start with a query count")?;
    if count > 64 {
        return Err(format!("msWMI-Parm2 claims {count} queries"));
    }
    let mut queries = Vec::new();
    for n in 0..count {
        let lengths: Option<Vec<usize>> = (0..3)
            .map(|_| field(&mut at).and_then(|l| l.trim().parse().ok()))
            .collect();
        let lengths = lengths.ok_or_else(|| format!("query {}: lengths missing", n + 1))?;
        let mut texts = Vec::new();
        for length in lengths {
            let end = at
                .checked_add(length)
                .filter(|&end| end < chars.len())
                .ok_or_else(|| format!("query {}: shorter than its lengths", n + 1))?;
            if chars[end] != u16::from(b';') {
                return Err(format!("query {}: a length doesn't end at ';'", n + 1));
            }
            let text = String::from_utf16(&chars[at..end])
                .map_err(|_| format!("query {}: length splits a UTF-16 character", n + 1))?;
            at = end + 1;
            texts.push(text);
        }
        queries.push(Query {
            language: texts[0].clone(),
            namespace: texts[1].clone(),
            text: texts[2].clone(),
        });
    }
    Ok(queries)
}

#[derive(Clone, Debug, PartialEq)]
enum Token {
    Word(String),
    Text(String),
    Number(String),
    Op(String),
    Open,
    Close,
    Comma,
    Star,
}

fn tokens(text: &str) -> Result<Vec<Token>, String> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        match c {
            c if c.is_whitespace() => i += 1,
            '(' => {
                out.push(Token::Open);
                i += 1;
            }
            ')' => {
                out.push(Token::Close);
                i += 1;
            }
            ',' => {
                out.push(Token::Comma);
                i += 1;
            }
            '*' => {
                out.push(Token::Star);
                i += 1;
            }
            '\'' | '"' => {
                let quote = c;
                let mut s = String::new();
                i += 1;
                loop {
                    let Some(&c) = chars.get(i) else {
                        return Err("unterminated string".into());
                    };
                    i += 1;
                    if c == '\\' {
                        // WQL escapes backslashes and quotes with a backslash
                        let Some(&next) = chars.get(i) else {
                            return Err("unterminated string".into());
                        };
                        s.push(next);
                        i += 1;
                    } else if c == quote {
                        break;
                    } else {
                        s.push(c);
                    }
                }
                out.push(Token::Text(s));
            }
            '=' => {
                out.push(Token::Op("=".into()));
                i += 1;
            }
            '<' | '>' | '!' => {
                let mut op = c.to_string();
                if let Some(&n) = chars.get(i + 1)
                    && (n == '=' || (c == '<' && n == '>'))
                {
                    op.push(n);
                    i += 1;
                }
                if op == "!" {
                    return Err("unexpected '!'".into());
                }
                out.push(Token::Op(op));
                i += 1;
            }
            c if c.is_ascii_digit()
                || (c == '-' && chars.get(i + 1).is_some_and(char::is_ascii_digit)) =>
            {
                let start = i;
                i += 1;
                while chars
                    .get(i)
                    .is_some_and(|c| c.is_ascii_digit() || *c == '.')
                {
                    i += 1;
                }
                out.push(Token::Number(chars[start..i].iter().collect()));
            }
            c if c.is_alphanumeric() || c == '_' => {
                let start = i;
                while chars
                    .get(i)
                    .is_some_and(|c| c.is_alphanumeric() || *c == '_' || *c == '.')
                {
                    i += 1;
                }
                out.push(Token::Word(chars[start..i].iter().collect()));
            }
            other => return Err(format!("unexpected character {other:?}")),
        }
    }
    // Bound both recursive descent and the depth of the resulting expression tree.
    // A very long chain of ANDs also nests the tree, even without any parentheses.
    let depth = out
        .iter()
        .filter(|token| match token {
            Token::Open => true,
            Token::Word(w) => ["AND", "OR", "NOT"]
                .iter()
                .any(|op| w.eq_ignore_ascii_case(op)),
            _ => false,
        })
        .count();
    if depth > 96 {
        return Err("WQL expression is too complex to estimate".into());
    }
    Ok(out)
}

#[derive(Clone, Debug, PartialEq)]
enum Literal {
    Text(String),
    Number(String),
    Bool(bool),
    Null,
}

#[derive(Clone, Debug, PartialEq)]
enum Expr {
    And(Box<Expr>, Box<Expr>),
    Or(Box<Expr>, Box<Expr>),
    Not(Box<Expr>),
    Compare {
        property: String,
        op: String,
        value: Literal,
    },
    IsNull {
        property: String,
        negated: bool,
    },
}

/// A parsed `SELECT … FROM <class> [WHERE …]`.
#[derive(Clone, Debug, PartialEq)]
struct Select {
    class: String,
    condition: Option<Expr>,
}

struct Parser {
    tokens: Vec<Token>,
    at: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.at)
    }

    fn keyword(&mut self, word: &str) -> bool {
        if matches!(self.peek(), Some(Token::Word(w)) if w.eq_ignore_ascii_case(word)) {
            self.at += 1;
            true
        } else {
            false
        }
    }

    fn select(&mut self) -> Result<Select, String> {
        if !self.keyword("SELECT") {
            return Err("not a SELECT query".into());
        }
        // the property list doesn't change whether an instance is returned
        loop {
            match self.peek() {
                Some(Token::Word(w)) if w.eq_ignore_ascii_case("FROM") => break,
                Some(_) => self.at += 1,
                None => return Err("no FROM".into()),
            }
        }
        self.keyword("FROM");
        let class = match self.peek() {
            Some(Token::Word(w)) => w.clone(),
            _ => return Err("no class after FROM".into()),
        };
        self.at += 1;
        let condition = if self.keyword("WHERE") {
            Some(self.or()?)
        } else {
            None
        };
        if self.at < self.tokens.len() {
            return Err(format!(
                "unexpected {:?} after the query",
                self.tokens[self.at]
            ));
        }
        Ok(Select { class, condition })
    }

    fn or(&mut self) -> Result<Expr, String> {
        let mut left = self.and()?;
        while self.keyword("OR") {
            left = Expr::Or(Box::new(left), Box::new(self.and()?));
        }
        Ok(left)
    }

    fn and(&mut self) -> Result<Expr, String> {
        let mut left = self.not()?;
        while self.keyword("AND") {
            left = Expr::And(Box::new(left), Box::new(self.not()?));
        }
        Ok(left)
    }

    fn not(&mut self) -> Result<Expr, String> {
        if self.keyword("NOT") {
            return Ok(Expr::Not(Box::new(self.not()?)));
        }
        if self.peek() == Some(&Token::Open) {
            self.at += 1;
            let inner = self.or()?;
            if self.peek() != Some(&Token::Close) {
                return Err("missing ')'".into());
            }
            self.at += 1;
            return Ok(inner);
        }
        self.comparison()
    }

    fn literal(&mut self) -> Result<Literal, String> {
        let token = self.peek().cloned().ok_or("missing value")?;
        self.at += 1;
        Ok(match token {
            Token::Text(t) => Literal::Text(t),
            Token::Number(n) => Literal::Number(n),
            Token::Word(w) if w.eq_ignore_ascii_case("TRUE") => Literal::Bool(true),
            Token::Word(w) if w.eq_ignore_ascii_case("FALSE") => Literal::Bool(false),
            Token::Word(w) if w.eq_ignore_ascii_case("NULL") => Literal::Null,
            other => return Err(format!("unsupported value {other:?}")),
        })
    }

    fn comparison(&mut self) -> Result<Expr, String> {
        let token = self.peek().cloned().ok_or("missing condition")?;
        self.at += 1;
        let (property, flipped) = match token {
            Token::Word(w)
                if !["TRUE", "FALSE", "NULL"]
                    .iter()
                    .any(|k| w.eq_ignore_ascii_case(k)) =>
            {
                (w, false)
            }
            // `"10.0" = Version`
            Token::Text(_) | Token::Number(_) | Token::Word(_) => {
                self.at -= 1;
                let value = self.literal()?;
                let op = match self.peek() {
                    Some(Token::Op(op)) => op.clone(),
                    _ => return Err("expected a comparison operator".into()),
                };
                self.at += 1;
                let property = match self.peek() {
                    Some(Token::Word(w)) => w.clone(),
                    _ => return Err("expected a property".into()),
                };
                self.at += 1;
                let op = match op.as_str() {
                    "<" => ">",
                    ">" => "<",
                    "<=" => ">=",
                    ">=" => "<=",
                    other => other,
                }
                .to_owned();
                return Ok(Expr::Compare {
                    property,
                    op,
                    value,
                });
            }
            other => return Err(format!("unexpected {other:?}")),
        };
        let _ = flipped;
        if self.keyword("IS") {
            let negated = self.keyword("NOT");
            if !self.keyword("NULL") {
                return Err("IS without NULL".into());
            }
            return Ok(Expr::IsNull { property, negated });
        }
        let negated_like = self.keyword("NOT");
        if self.keyword("LIKE") {
            let value = self.literal()?;
            let compare = Expr::Compare {
                property,
                op: "LIKE".into(),
                value,
            };
            return Ok(if negated_like {
                Expr::Not(Box::new(compare))
            } else {
                compare
            });
        }
        if negated_like {
            return Err("NOT without LIKE".into());
        }
        if let Some(Token::Word(w)) = self.peek()
            && (w.eq_ignore_ascii_case("ISA") || w.eq_ignore_ascii_case("IN"))
        {
            return Err(format!(
                "the {} operator is not estimated",
                w.to_ascii_uppercase()
            ));
        }
        let op = match self.peek() {
            Some(Token::Op(op)) => op.clone(),
            other => return Err(format!("expected a comparison operator, found {other:?}")),
        };
        self.at += 1;
        let value = self.literal()?;
        Ok(Expr::Compare {
            property,
            op,
            value,
        })
    }
}

/// WQL `LIKE`: `%` any run, `_` one character, `[abc]`, `[a-z]` and `[^…]` sets; case-insensitive.
pub fn like(text: &str, pattern: &str) -> bool {
    let t: Vec<char> = text.to_lowercase().chars().collect();
    let p: Vec<char> = pattern.to_lowercase().chars().collect();
    fn set_match(p: &[char], c: char) -> Option<(bool, usize)> {
        // p starts after '['; returns whether c matches and the pattern length consumed
        let mut i = 0;
        let negate = p.first() == Some(&'^');
        if negate {
            i += 1;
        }
        let mut matched = false;
        let start = i;
        while i < p.len() && (p[i] != ']' || i == start) {
            if i + 2 < p.len() && p[i + 1] == '-' && p[i + 2] != ']' {
                if p[i] <= c && c <= p[i + 2] {
                    matched = true;
                }
                i += 3;
            } else {
                if p[i] == c {
                    matched = true;
                }
                i += 1;
            }
        }
        if i >= p.len() {
            return None;
        }
        Some((matched != negate, i + 1))
    }
    // On mismatch only the most recent '%' has to absorb another character.
    // Trying every partition recursively can take exponential time.
    let (mut i, mut j) = (0, 0);
    let mut wildcard = None;
    while i < t.len() {
        if p.get(j) == Some(&'%') {
            j += 1;
            wildcard = Some((i, j));
            continue;
        }
        let used = match p.get(j) {
            Some('_') => 1,
            Some('[') => match set_match(&p[j + 1..], t[i]) {
                Some((true, n)) => n + 1,
                Some((false, _)) => 0,
                None => usize::from(t[i] == '['),
            },
            Some(&c) if c == t[i] => 1,
            _ => 0,
        };
        if used > 0 {
            i += 1;
            j += used;
        } else if let Some((start, after)) = wildcard {
            i = start + 1;
            j = after;
            wildcard = Some((i, j));
        } else {
            return false;
        }
    }
    p[j..].iter().all(|&c| c == '%')
}

/// A property's value as WMI would return it, or why it can't be known.
enum Property {
    Text(String),
    Number(i64),
    Bool(bool),
    /// Win32_OperatingSystem.Name: the caption, `|`, then the Windows folder and the boot
    /// partition, which AD doesn't record.
    CaptionThenUnknown(String),
}

fn property(class: &str, name: &str, facts: &ComputerFacts) -> Result<Property, String> {
    let missing = |attribute: &str| {
        format!("{class}.{name} needs {attribute}, which AD doesn't hold for this computer")
    };
    let class_l = class.to_ascii_lowercase();
    let name_l = name.to_ascii_lowercase();
    match (class_l.as_str(), name_l.as_str()) {
        ("win32_operatingsystem", "version") => facts
            .version()
            .map(Property::Text)
            .ok_or_else(|| missing("operatingSystemVersion")),
        ("win32_operatingsystem", "buildnumber") => facts
            .build()
            .map(Property::Text)
            .ok_or_else(|| missing("operatingSystemVersion")),
        ("win32_operatingsystem", "caption") => facts
            .caption()
            .map(Property::Text)
            .ok_or_else(|| missing("operatingSystem")),
        ("win32_operatingsystem", "name") => facts
            .caption()
            .map(Property::CaptionThenUnknown)
            .ok_or_else(|| missing("operatingSystem")),
        ("win32_operatingsystem", "producttype") => {
            if facts.domain_controller {
                return Ok(Property::Number(2));
            }
            match facts.is_server() {
                Some(true) => Ok(Property::Number(3)),
                Some(false) => Ok(Property::Number(1)),
                None => Err(missing("operatingSystem")),
            }
        }
        ("win32_computersystem", "name") => facts
            .name
            .clone()
            .map(Property::Text)
            .ok_or_else(|| missing("sAMAccountName")),
        ("win32_computersystem", "domain") => facts
            .domain
            .clone()
            .map(Property::Text)
            .ok_or_else(|| missing("dNSHostName")),
        ("win32_computersystem", "partofdomain") => Ok(Property::Bool(true)),
        ("win32_computersystem", "domainrole") => {
            if facts.domain_controller {
                return match facts.pdc {
                    Some(true) => Ok(Property::Number(5)),
                    Some(false) => Ok(Property::Number(4)),
                    None => Err("DomainRole of a domain controller is 4 or 5, and the PDC emulator couldn't be identified".into()),
                };
            }
            match facts.is_server() {
                Some(true) => Ok(Property::Number(3)),
                Some(false) => Ok(Property::Number(1)),
                None => Err(missing("operatingSystem")),
            }
        }
        ("win32_operatingsystem", _) | ("win32_computersystem", _) => {
            Err(format!("{class}.{name} isn't recorded in AD"))
        }
        _ => Err(format!("{class} isn't recorded in AD")),
    }
}

fn compare_text(left: &str, op: &str, right: &str) -> Result<bool, String> {
    let (l, r) = (left.to_lowercase(), right.to_lowercase());
    Ok(match op {
        "=" => l == r,
        "<>" | "!=" => l != r,
        "<" => l < r,
        ">" => l > r,
        "<=" => l <= r,
        ">=" => l >= r,
        "LIKE" => like(left, right),
        other => return Err(format!("operator {other} isn't estimated")),
    })
}

fn evaluate(expr: &Expr, class: &str, facts: &ComputerFacts) -> Estimate {
    match expr {
        Expr::And(a, b) => evaluate(a, class, facts).and(|| evaluate(b, class, facts)),
        Expr::Or(a, b) => evaluate(a, class, facts).or(|| evaluate(b, class, facts)),
        Expr::Not(a) => evaluate(a, class, facts).not(),
        Expr::IsNull {
            property: name,
            negated,
        } => match property(class, name, facts) {
            Ok(_) => {
                if *negated {
                    Estimate::Pass
                } else {
                    Estimate::Fail
                }
            }
            Err(reason) => Estimate::Unknown(reason),
        },
        Expr::Compare {
            property: name,
            op,
            value,
        } => {
            let actual = match property(class, name, facts) {
                Ok(p) => p,
                Err(reason) => return Estimate::Unknown(reason),
            };
            let result = match (&actual, value) {
                (_, Literal::Null) => Err("comparison with NULL".to_owned()),
                (Property::CaptionThenUnknown(caption), Literal::Text(pattern)) if op == "LIKE" => {
                    name_like(caption, pattern)
                }
                (Property::CaptionThenUnknown(_), _) => Err(format!(
                    "{class}.Name also holds the Windows folder and boot partition, which AD doesn't record"
                )),
                (Property::Text(t), Literal::Text(v) | Literal::Number(v)) => {
                    compare_text(t, op, v)
                }
                (Property::Number(n), Literal::Number(v)) => match v.parse::<i64>() {
                    Ok(v) => compare_numbers(*n, op, v),
                    Err(_) => Err(format!("{v} isn't a whole number")),
                },
                (Property::Number(n), Literal::Text(v)) => match v.trim().parse::<i64>() {
                    Ok(v) => compare_numbers(*n, op, v),
                    Err(_) => Err(format!("{name} is a number, compared with {v:?}")),
                },
                (Property::Bool(b), Literal::Bool(v)) => match op.as_str() {
                    "=" => Ok(b == v),
                    "<>" | "!=" => Ok(b != v),
                    other => Err(format!("operator {other} on a boolean")),
                },
                (Property::Bool(b), Literal::Number(v)) => match (op.as_str(), v.as_str()) {
                    ("=", "1") | ("<>" | "!=", "0") => Ok(*b),
                    ("=", "0") | ("<>" | "!=", "1") => Ok(!*b),
                    _ => Err(format!("{name} compared with {v}")),
                },
                (_, other) => Err(format!("{name} compared with {other:?}")),
            };
            match result {
                Ok(true) => Estimate::Pass,
                Ok(false) => Estimate::Fail,
                Err(reason) => Estimate::Unknown(reason),
            }
        }
    }
}

/// `Name LIKE pattern` when Name is `<caption>|<unknown>`: a pattern ending in `%` that matches
/// `<caption>|` matches whatever follows; a pattern whose fixed start is not the start of the
/// caption can't match.
fn name_like(caption: &str, pattern: &str) -> Result<bool, String> {
    let whole = format!("{caption}|");
    if pattern.ends_with('%') && like(&whole, pattern) {
        return Ok(true);
    }
    let fixed: String = pattern
        .chars()
        .take_while(|c| !matches!(c, '%' | '_' | '['))
        .collect::<String>()
        .to_lowercase();
    let lower = whole.to_lowercase();
    if fixed.chars().count() <= lower.chars().count() && !lower.starts_with(&fixed) {
        return Ok(false);
    }
    Err("Win32_OperatingSystem.Name also holds the Windows folder and boot partition, which AD doesn't record".into())
}

fn compare_numbers(n: i64, op: &str, v: i64) -> Result<bool, String> {
    Ok(match op {
        "=" => n == v,
        "<>" | "!=" => n != v,
        "<" => n < v,
        ">" => n > v,
        "<=" => n <= v,
        ">=" => n >= v,
        "LIKE" => n.to_string() == v.to_string(),
        other => return Err(format!("operator {other} isn't estimated")),
    })
}

/// A filter's queries, parsed once.
#[derive(Clone, Debug)]
pub struct Filter {
    queries: Vec<(Query, Result<Select, String>)>,
    problem: Option<String>,
}

impl Filter {
    pub fn new(parm2: Option<&str>) -> Self {
        let Some(parm2) = parm2 else {
            return Filter {
                queries: Vec::new(),
                problem: Some("the filter has no queries (msWMI-Parm2)".into()),
            };
        };
        match parse_queries(parm2) {
            Ok(queries) => Filter {
                queries: queries
                    .into_iter()
                    .map(|q| {
                        let parsed =
                            tokens(&q.text).and_then(|tokens| Parser { tokens, at: 0 }.select());
                        (q, parsed)
                    })
                    .collect(),
                problem: None,
            },
            Err(e) => Filter {
                queries: Vec::new(),
                problem: Some(e),
            },
        }
    }

    /// The queries as text, `namespace: query` joined by ` | `.
    pub fn describe(&self) -> String {
        self.queries
            .iter()
            .map(|(q, _)| format!("{}: {}", q.namespace, q.text))
            .collect::<Vec<_>>()
            .join(" | ")
    }

    /// The estimate for a computer, and the basis: what was compared.
    pub fn estimate(&self, facts: &ComputerFacts) -> (Estimate, String) {
        if let Some(problem) = &self.problem {
            return (Estimate::Unknown(problem.clone()), String::new());
        }
        if self.queries.is_empty() {
            return (
                Estimate::Unknown("the filter has no queries".into()),
                String::new(),
            );
        }
        let mut result = Estimate::Pass;
        for (query, parsed) in &self.queries {
            let estimate = if !query.language.eq_ignore_ascii_case("WQL") {
                Estimate::Unknown(format!("query language {}", query.language))
            } else if !query
                .namespace
                .trim_start_matches('\\')
                .eq_ignore_ascii_case("root\\cimv2")
            {
                Estimate::Unknown(format!("namespace {} isn't estimated", query.namespace))
            } else {
                match parsed {
                    Err(e) => Estimate::Unknown(format!("the query can't be read: {e}")),
                    Ok(select)
                        if !["Win32_OperatingSystem", "Win32_ComputerSystem"]
                            .iter()
                            .any(|c| c.eq_ignore_ascii_case(&select.class)) =>
                    {
                        Estimate::Unknown(format!("{} isn't recorded in AD", select.class))
                    }
                    Ok(select) => match &select.condition {
                        None => Estimate::Pass,
                        Some(condition) => evaluate(condition, &select.class, facts),
                    },
                }
            };
            result = result.and(|| estimate);
            if result == Estimate::Fail {
                break;
            }
        }
        (result, basis(facts))
    }
}

/// What the estimate used, for the analyst to check.
fn basis(facts: &ComputerFacts) -> String {
    let mut parts = Vec::new();
    if let Some(v) = facts.version() {
        parts.push(format!("Version={v}"));
    }
    if let Some(c) = facts.caption() {
        parts.push(format!("Caption={c}"));
    }
    if let Some(n) = &facts.name {
        parts.push(format!("Name={n}"));
    }
    if let Some(d) = &facts.domain {
        parts.push(format!("Domain={d}"));
    }
    parts.push(format!(
        "Role={}",
        if facts.domain_controller {
            "domain controller"
        } else {
            match facts.is_server() {
                Some(true) => "member server",
                Some(false) => "workstation",
                None => "unknown",
            }
        }
    ));
    parts.join("; ")
}

impl fmt::Display for Estimate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.label())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn win10() -> ComputerFacts {
        ComputerFacts {
            name: Some("DESKTOP-SDN1RPT".into()),
            domain: Some("C137.local".into()),
            operating_system: Some("Windows 10 Enterprise Evaluation".into()),
            operating_system_version: Some("10.0 (19041)".into()),
            domain_controller: false,
            pdc: None,
        }
    }

    fn dc() -> ComputerFacts {
        ComputerFacts {
            name: Some("CITADEL-DC01".into()),
            domain: Some("C137.local".into()),
            operating_system: Some("Windows Server 2012 R2 Standard Evaluation".into()),
            operating_system_version: Some("6.3 (9600)".into()),
            domain_controller: true,
            pdc: Some(true),
        }
    }

    fn parm2(queries: &[&str]) -> String {
        let mut s = format!("{};", queries.len());
        for q in queries {
            s.push_str(&format!(
                "3;10;{};WQL;root\\CIMv2;{q};",
                q.encode_utf16().count()
            ));
        }
        s
    }

    fn est(query: &str, facts: &ComputerFacts) -> Estimate {
        Filter::new(Some(&parm2(&[query]))).estimate(facts).0
    }

    #[test]
    fn malformed_and_overly_deep_queries_return_unknown() {
        let malformed = format!("1;3;10;{};WQL;root\\CIMv2;x;", usize::MAX);
        assert!(parse_queries(&malformed).is_err());
        let query = format!(
            "SELECT * FROM Win32_OperatingSystem WHERE {}ProductType = 1",
            "NOT ".repeat(160)
        );
        assert!(matches!(est(&query, &win10()), Estimate::Unknown(_)));
        let deep = format!(
            "SELECT * FROM Win32_OperatingSystem WHERE {}ProductType = 1{}",
            "(".repeat(160),
            ")".repeat(160)
        );
        assert!(matches!(est(&deep, &win10()), Estimate::Unknown(_)));
    }

    #[test]
    fn parm2_lengths_count_utf16_units() {
        let q = "SELECT * FROM Win32_ComputerSystem WHERE Name LIKE '🦊%'";
        assert_eq!(parse_queries(&parm2(&[q])).unwrap()[0].text, q);
    }

    #[test]
    fn parm2_lengths_allow_semicolons_in_queries() {
        let q = parm2(&[
            "SELECT * FROM Win32_OperatingSystem WHERE Caption LIKE '%a;b%'",
            "select * from Win32_ComputerSystem",
        ]);
        let queries = parse_queries(&q).unwrap();
        assert_eq!(queries.len(), 2);
        assert_eq!(queries[0].namespace, "root\\CIMv2");
        assert!(queries[0].text.ends_with("'%a;b%'"));
        assert_eq!(queries[1].language, "WQL");
        assert!(parse_queries("x;").is_err());
        assert!(parse_queries("1;3;10;99;WQL;root\\CIMv2;short;").is_err());
        assert!(parse_queries("1;3;10;5;WQL;root\\CIMv2;123456;").is_err());
        assert!(parse_queries("0;").unwrap().is_empty());
    }

    #[test]
    fn versions_compare_as_text_like_wmi() {
        let w = win10();
        assert_eq!(
            est(
                "SELECT * FROM Win32_OperatingSystem WHERE Version LIKE '10.%'",
                &w
            ),
            Estimate::Pass
        );
        assert_eq!(
            est(
                "SELECT * FROM Win32_OperatingSystem WHERE Version LIKE \"6.%\"",
                &w
            ),
            Estimate::Fail
        );
        // the famous pitfall: "10.0.19041" >= "6.2" is false as text
        assert_eq!(
            est(
                "SELECT * FROM Win32_OperatingSystem WHERE Version >= '6.2'",
                &w
            ),
            Estimate::Fail
        );
        assert_eq!(
            est(
                "SELECT * FROM Win32_OperatingSystem WHERE Version > '10.0.1'",
                &w
            ),
            Estimate::Pass
        );
        assert_eq!(
            est(
                "SELECT * FROM Win32_OperatingSystem WHERE Version = '10.0.19041'",
                &w
            ),
            Estimate::Pass
        );
        assert_eq!(
            est(
                "SELECT * FROM Win32_OperatingSystem WHERE Version <> '10.0.19041'",
                &w
            ),
            Estimate::Fail
        );
        assert_eq!(
            est(
                "SELECT * FROM Win32_OperatingSystem WHERE BuildNumber = '19041'",
                &w
            ),
            Estimate::Pass
        );
        assert_eq!(
            est(
                "SELECT * FROM Win32_OperatingSystem WHERE BuildNumber <= 19000",
                &w
            ),
            Estimate::Fail
        );
        assert_eq!(
            est(
                "SELECT * FROM Win32_OperatingSystem WHERE '10.0.19041' = Version",
                &w
            ),
            Estimate::Pass
        );
        assert_eq!(
            est(
                "SELECT * FROM Win32_OperatingSystem WHERE '6.2' < Version",
                &w
            ),
            Estimate::Fail
        );
    }

    #[test]
    fn caption_product_type_and_roles() {
        let (w, d) = (win10(), dc());
        assert_eq!(
            est(
                "SELECT * FROM Win32_OperatingSystem WHERE Caption LIKE 'Microsoft Windows 10%'",
                &w
            ),
            Estimate::Pass
        );
        assert_eq!(
            est(
                "SELECT * FROM Win32_OperatingSystem WHERE Caption = 'microsoft windows 10 enterprise evaluation'",
                &w
            ),
            Estimate::Pass
        );
        assert_eq!(
            est(
                "SELECT * FROM Win32_OperatingSystem WHERE Caption LIKE '%Server%'",
                &w
            ),
            Estimate::Fail
        );
        assert_eq!(
            est(
                "SELECT * FROM Win32_OperatingSystem WHERE ProductType = 1",
                &w
            ),
            Estimate::Pass
        );
        assert_eq!(
            est(
                "SELECT * FROM Win32_OperatingSystem WHERE Name LIKE 'Microsoft Windows 10%'",
                &w
            ),
            Estimate::Pass
        );
        assert_eq!(
            est(
                "SELECT * FROM Win32_OperatingSystem WHERE Name LIKE 'Microsoft Windows Server%'",
                &w
            ),
            Estimate::Fail
        );
        assert!(matches!(
            est(
                "SELECT * FROM Win32_OperatingSystem WHERE Name LIKE '%Server%'",
                &w
            ),
            Estimate::Unknown(_)
        ));
        assert!(
            matches!(est("SELECT * FROM Win32_OperatingSystem WHERE Name = 'x'", &w), Estimate::Unknown(r) if r.contains("Windows folder"))
        );
        assert_eq!(
            est(
                "SELECT * FROM Win32_OperatingSystem WHERE ProductType = \"2\"",
                &d
            ),
            Estimate::Pass
        );
        assert_eq!(
            est(
                "SELECT * FROM Win32_OperatingSystem WHERE ProductType <> 2",
                &d
            ),
            Estimate::Fail
        );
        let mut server = w.clone();
        server.operating_system = Some("Windows Server 2019 Datacenter".into());
        assert_eq!(
            est(
                "SELECT * FROM Win32_OperatingSystem WHERE ProductType = 3",
                &server
            ),
            Estimate::Pass
        );
        assert_eq!(
            est(
                "SELECT * FROM Win32_ComputerSystem WHERE DomainRole = 3",
                &server
            ),
            Estimate::Pass
        );
        assert_eq!(
            est(
                "SELECT * FROM Win32_ComputerSystem WHERE DomainRole = 5",
                &d
            ),
            Estimate::Pass
        );
        let mut other_dc = d.clone();
        other_dc.pdc = None;
        assert!(matches!(
            est(
                "SELECT * FROM Win32_ComputerSystem WHERE DomainRole >= 4",
                &other_dc
            ),
            Estimate::Unknown(_)
        ));
        assert_eq!(
            est(
                "SELECT * FROM Win32_ComputerSystem WHERE Name = 'desktop-sdn1rpt'",
                &w
            ),
            Estimate::Pass
        );
        assert_eq!(
            est(
                "SELECT * FROM Win32_ComputerSystem WHERE Domain LIKE '%.local'",
                &w
            ),
            Estimate::Pass
        );
        assert_eq!(
            est(
                "SELECT * FROM Win32_ComputerSystem WHERE PartOfDomain = TRUE",
                &w
            ),
            Estimate::Pass
        );
        assert_eq!(
            est(
                "SELECT * FROM Win32_ComputerSystem WHERE PartOfDomain = 0",
                &w
            ),
            Estimate::Fail
        );
    }

    #[test]
    fn boolean_logic_is_three_valued() {
        let w = win10();
        let q = |c: &str| format!("SELECT * FROM Win32_OperatingSystem WHERE {c}");
        assert_eq!(
            est(&q("Version LIKE '10.%' AND ProductType = 1"), &w),
            Estimate::Pass
        );
        assert_eq!(
            est(&q("Version LIKE '6.%' OR ProductType = 1"), &w),
            Estimate::Pass
        );
        assert_eq!(est(&q("NOT (Version LIKE '6.%')"), &w), Estimate::Pass);
        assert_eq!(est(&q("Version NOT LIKE '6.%'"), &w), Estimate::Pass);
        // an unknown side decides nothing unless the other side does
        assert_eq!(
            est(&q("OSArchitecture = '64-bit' AND Version LIKE '6.%'"), &w),
            Estimate::Fail
        );
        assert_eq!(
            est(&q("OSArchitecture = '64-bit' OR Version LIKE '10.%'"), &w),
            Estimate::Pass
        );
        assert!(
            matches!(est(&q("OSArchitecture = '64-bit' AND Version LIKE '10.%'"), &w), Estimate::Unknown(r) if r.contains("OSArchitecture"))
        );
        assert!(matches!(
            est(&q("NOT OSArchitecture = '64-bit'"), &w),
            Estimate::Unknown(_)
        ));
        assert_eq!(
            est(
                &q("(ProductType = 1 OR ProductType = 3) AND NOT Caption LIKE '%Server%'"),
                &w
            ),
            Estimate::Pass
        );
        assert_eq!(est(&q("Version IS NOT NULL"), &w), Estimate::Pass);
    }

    #[test]
    fn several_queries_must_all_pass() {
        let w = win10();
        let both = parm2(&[
            "SELECT * FROM Win32_OperatingSystem WHERE Version LIKE '10.%'",
            "SELECT * FROM Win32_ComputerSystem WHERE DomainRole = 1",
        ]);
        assert_eq!(Filter::new(Some(&both)).estimate(&w).0, Estimate::Pass);
        let one_fails = parm2(&[
            "SELECT * FROM Win32_OperatingSystem WHERE Version LIKE '10.%'",
            "SELECT * FROM Win32_ComputerSystem WHERE DomainRole = 5",
        ]);
        assert_eq!(Filter::new(Some(&one_fails)).estimate(&w).0, Estimate::Fail);
        let unknown = parm2(&[
            "SELECT * FROM Win32_OperatingSystem",
            "SELECT * FROM Win32_Product WHERE Name = 'Agent'",
        ]);
        assert!(
            matches!(Filter::new(Some(&unknown)).estimate(&w).0, Estimate::Unknown(r) if r.contains("Win32_Product"))
        );
    }

    #[test]
    fn unknown_shapes_say_why() {
        let w = win10();
        assert!(
            matches!(est("SELECT * FROM Win32_QuickFixEngineering WHERE HotFixID = 'KB1'", &w), Estimate::Unknown(r) if r.contains("Win32_QuickFixEngineering"))
        );
        assert!(
            matches!(est("SELECT * FROM Win32_OperatingSystem WHERE Version ISA 'x'", &w), Estimate::Unknown(r) if r.contains("ISA"))
        );
        assert!(
            matches!(est("SELECT * FROM Win32_OperatingSystem WHERE Version = ", &w), Estimate::Unknown(r) if r.contains("can't be read"))
        );
        assert!(matches!(est("DELETE FROM x", &w), Estimate::Unknown(_)));
        let other_ns = "1;3;14;35;WQL;root\\Microsoft;SELECT * FROM Win32_OperatingSystem;";
        assert!(
            matches!(Filter::new(Some(other_ns)).estimate(&w).0, Estimate::Unknown(r) if r.contains("namespace"))
        );
        assert!(matches!(
            Filter::new(None).estimate(&w).0,
            Estimate::Unknown(_)
        ));
        let blank = ComputerFacts::default();
        assert!(
            matches!(est("SELECT * FROM Win32_OperatingSystem WHERE Version LIKE '10.%'", &blank), Estimate::Unknown(r) if r.contains("operatingSystemVersion"))
        );
        assert_eq!(
            est("SELECT * FROM Win32_OperatingSystem", &blank),
            Estimate::Pass
        );
    }

    #[test]
    fn like_wildcards() {
        assert!(like("10.0.19041", "10.%"));
        assert!(like("10.0.19041", "%19041"));
        assert!(like("10.0.19041", "10._.%"));
        assert!(!like("10.0.19041", "10._"));
        assert!(like("ABC", "abc"));
        assert!(like("", "%"));
        assert!(!like("", "_"));
        assert!(like("b", "[abc]"));
        assert!(!like("d", "[abc]"));
        assert!(like("d", "[^abc]"));
        assert!(like("m", "[a-z]"));
        assert!(!like("5", "[a-z]"));
        assert!(like("[x", "[x"));
        assert!(like("6.1.7601", "6.[0-3]%"));
        assert!(!like("6.4", "6.[0-3]%"));
        assert!(like(&"a".repeat(10), &"%".repeat(17)));
        assert!(!like(&"a".repeat(100), &format!("{}b", "%a".repeat(16))));
        assert!(like("aababcxyz", "%a%[b-c]c%y_"));
    }

    #[test]
    fn strings_unescape_backslashes() {
        let toks = tokens(r"Name = 'C:\\Windows' AND x <> 'it\'s'").unwrap();
        assert!(toks.contains(&Token::Text(r"C:\Windows".into())));
        assert!(toks.contains(&Token::Text("it's".into())));
        assert!(tokens("'open").is_err());
        assert!(tokens("a ! b").is_err());
    }
}
