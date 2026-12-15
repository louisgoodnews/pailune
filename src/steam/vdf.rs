//! A minimal parser for Valve's KeyValues text format (`.vdf`, `.acf`).

use std::iter::Peekable;
use std::str::Chars;

/// A parsed KeyValues node.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Vdf {
    Str(String),
    /// Children in file order (keys may repeat).
    Map(Vec<(String, Vdf)>),
}

/// Lexical tokens of the format.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Token {
    Str(String),
    Open,
    Close,
}

impl Vdf {
    /// Child node by key (first match, case-insensitive like Steam).
    pub fn get(&self, key: &str) -> Option<&Vdf> {
        match self {
            Vdf::Map(entries) => entries
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case(key))
                .map(|(_, v)| v),
            Vdf::Str(_) => None,
        }
    }

    /// The string value, if this is a leaf.
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Vdf::Str(s) => Some(s),
            Vdf::Map(_) => None,
        }
    }

    /// Child maps/values in order.
    pub fn entries(&self) -> &[(String, Vdf)] {
        match self {
            Vdf::Map(entries) => entries,
            Vdf::Str(_) => &[],
        }
    }
}

/// Reads a quoted string; the opening quote is already consumed.
fn quoted(chars: &mut Peekable<Chars>) -> String {
    let mut out = String::new();
    while let Some(c) = chars.next() {
        match c {
            '"' => break,
            '\\' => {
                let Some(other) = chars.next() else { break };
                out.push(unescape(other));
            }
            c => out.push(c),
        }
    }
    out
}

/// The character that a backslash escape stands for: `\n` and `\t` are line feed and tab.
fn unescape(c: char) -> char {
    match c {
        'n' => '\n',
        't' => '\t',
        other => other,
    }
}

/// The next token, skipping whitespace and `//` comments; `None` at the end of the text.
fn next_token(chars: &mut Peekable<Chars>) -> Option<Token> {
    loop {
        let c = chars.next()?;
        if c.is_whitespace() {
            continue;
        }
        if c == '/' && chars.peek() == Some(&'/') {
            chars.by_ref().find(|c| *c == '\n');
            continue;
        }
        return Some(match c {
            '"' => Token::Str(quoted(chars)),
            '{' => Token::Open,
            '}' => Token::Close,
            c => Token::Str(word(chars, c)),
        });
    }
}

/// An unquoted token that starts with `first`: it runs until whitespace or a brace.
fn word(chars: &mut Peekable<Chars>, first: char) -> String {
    let mut out = first.to_string();
    while let Some(&n) = chars
        .peek()
        .filter(|n| !n.is_whitespace() && **n != '{' && **n != '}')
    {
        out.push(n);
        chars.next();
    }
    out
}

/// Splits the text into tokens, skipping whitespace and `//` comments.
fn tokenize(text: &str) -> Vec<Token> {
    let mut chars = text.chars().peekable();
    std::iter::from_fn(move || next_token(&mut chars)).collect()
}

/// Parses `key value` / `key { ... }` pairs until a closing brace or the end.
fn entries(tokens: &mut std::vec::IntoIter<Token>) -> Vec<(String, Vdf)> {
    std::iter::from_fn(|| match tokens.next()? {
        Token::Str(key) => match tokens.next()? {
            Token::Str(value) => Some((key, Vdf::Str(value))),
            Token::Open => Some((key, Vdf::Map(entries(tokens)))),
            Token::Close => None,
        },
        Token::Open | Token::Close => None,
    })
    .collect()
}

/// Parses a whole document into a root map.
pub fn parse(text: &str) -> Vdf {
    Vdf::Map(entries(&mut tokenize(text).into_iter()))
}

#[cfg(test)]
pub(crate) mod tests;
