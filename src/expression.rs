//! Bounded deterministic expression interpreter. No host functions or IO.
use std::{collections::BTreeMap, fmt};

pub const MAX_PROGRAM: usize = 8192;
pub const MAX_EXPRESSION: usize = 2048;
pub const MAX_TOKENS: usize = 256;
pub const MAX_DEPTH: usize = 32;
pub const MAX_STATEMENTS: usize = 64;
pub const MAX_TEXT: usize = 1024;
pub const MAX_OUTPUT: usize = 8192;
pub const MAX_CALCULATIONS: usize = 32;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Integer(i64),
    Boolean(bool),
    Text(String),
}
impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Integer(n) => write!(f, "{n}"),
            Self::Boolean(b) => write!(f, "{b}"),
            Self::Text(s) => f.write_str(s),
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalcError {
    Syntax,
    Limit,
    Type,
    UnknownVariable,
    DuplicateVariable,
    Arithmetic,
    MissingOutput,
}
impl fmt::Display for CalcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Syntax => "invalid calculation syntax",
            Self::Limit => "calculation resource limit exceeded",
            Self::Type => "calculation type mismatch",
            Self::UnknownVariable => "unknown calculation variable",
            Self::DuplicateVariable => "duplicate calculation variable",
            Self::Arithmetic => "invalid or overflowing integer arithmetic",
            Self::MissingOutput => "calculation requires a show statement",
        })
    }
}
impl std::error::Error for CalcError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Op {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    And,
    Or,
    Not,
}
impl Op {
    fn precedence(self) -> Option<u8> {
        Some(match self {
            Self::Or => 1,
            Self::And => 2,
            Self::Eq | Self::Ne => 3,
            Self::Lt | Self::Le | Self::Gt | Self::Ge => 4,
            Self::Add | Self::Sub => 5,
            Self::Mul | Self::Div | Self::Rem => 6,
            Self::Not => return None,
        })
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
enum Token<'a> {
    Integer(i64),
    Text(String),
    Name(&'a str),
    Op(Op),
    Open,
    Close,
    Comma,
}

pub(crate) fn identifier(s: &str) -> bool {
    let mut b = s.bytes();
    s.len() <= 32
        && b.next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == b'_')
        && b.all(|c| c.is_ascii_alphanumeric() || c == b'_')
}
pub(crate) fn reserved(s: &str) -> bool {
    matches!(s, "true" | "false" | "if" | "let" | "show")
}
fn lex(mut src: &str) -> Result<Vec<Token<'_>>, CalcError> {
    if src.len() > MAX_EXPRESSION {
        return Err(CalcError::Limit);
    }
    let mut tokens = Vec::new();
    while !src.is_empty() {
        let b = src.as_bytes()[0];
        if matches!(b, b' ' | b'\t') {
            src = &src[1..];
            continue;
        }
        if tokens.len() == MAX_TOKENS {
            return Err(CalcError::Limit);
        }
        let (token, n) = if b.is_ascii_digit() {
            let n = src.bytes().take_while(u8::is_ascii_digit).count();
            let value = src[..n].parse().map_err(|_| CalcError::Arithmetic)?;
            (Token::Integer(value), n)
        } else if b.is_ascii_alphabetic() || b == b'_' {
            let n = src
                .bytes()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == b'_')
                .count();
            if !identifier(&src[..n]) {
                return Err(CalcError::Syntax);
            }
            (Token::Name(&src[..n]), n)
        } else if b == b'"' {
            let mut text = String::new();
            let mut chars = src[1..].char_indices();
            let end = loop {
                let (i, c) = chars.next().ok_or(CalcError::Syntax)?;
                match c {
                    '"' => break i + 2,
                    '\\' => match chars.next().ok_or(CalcError::Syntax)?.1 {
                        '"' => text.push('"'),
                        '\\' => text.push('\\'),
                        _ => return Err(CalcError::Syntax),
                    },
                    c if c.is_control() => return Err(CalcError::Syntax),
                    c => text.push(c),
                }
                if text.len() > MAX_TEXT {
                    return Err(CalcError::Limit);
                }
            };
            (Token::Text(text), end)
        } else {
            let pair = match src.as_bytes().get(..2) {
                Some(b"==") => Some(Op::Eq),
                Some(b"!=") => Some(Op::Ne),
                Some(b"<=") => Some(Op::Le),
                Some(b">=") => Some(Op::Ge),
                Some(b"&&") => Some(Op::And),
                Some(b"||") => Some(Op::Or),
                _ => None,
            };
            if let Some(op) = pair {
                (Token::Op(op), 2)
            } else {
                let token = match b {
                    b'+' => Token::Op(Op::Add),
                    b'-' => Token::Op(Op::Sub),
                    b'*' => Token::Op(Op::Mul),
                    b'/' => Token::Op(Op::Div),
                    b'%' => Token::Op(Op::Rem),
                    b'<' => Token::Op(Op::Lt),
                    b'>' => Token::Op(Op::Gt),
                    b'!' => Token::Op(Op::Not),
                    b'(' => Token::Open,
                    b')' => Token::Close,
                    b',' => Token::Comma,
                    _ => return Err(CalcError::Syntax),
                };
                (token, 1)
            }
        };
        tokens.push(token);
        src = &src[n..];
    }
    Ok(tokens)
}
type Variables<'a> = BTreeMap<&'a str, Value>;
struct Parser<'a, 'b> {
    tokens: std::iter::Peekable<std::vec::IntoIter<Token<'a>>>,
    vars: &'b Variables<'a>,
}
impl Parser<'_, '_> {
    fn expect(&mut self, token: Token<'_>) -> Result<(), CalcError> {
        if self.tokens.next().as_ref() == Some(&token) {
            Ok(())
        } else {
            Err(CalcError::Syntax)
        }
    }
    fn expr(&mut self, min: u8, depth: usize) -> Result<Value, CalcError> {
        if depth > MAX_DEPTH {
            return Err(CalcError::Limit);
        }
        let mut left = match self.tokens.next().ok_or(CalcError::Syntax)? {
            Token::Integer(n) => Value::Integer(n),
            Token::Text(s) => Value::Text(s),
            Token::Name("true") => Value::Boolean(true),
            Token::Name("false") => Value::Boolean(false),
            Token::Name("if") => {
                self.expect(Token::Open)?;
                let condition = self.expr(1, depth + 1)?;
                self.expect(Token::Comma)?;
                let yes = self.expr(1, depth + 1)?;
                self.expect(Token::Comma)?;
                let no = self.expr(1, depth + 1)?;
                self.expect(Token::Close)?;
                if !same_type(&yes, &no) {
                    return Err(CalcError::Type);
                }
                match condition {
                    Value::Boolean(true) => yes,
                    Value::Boolean(false) => no,
                    _ => return Err(CalcError::Type),
                }
            }
            Token::Name(name) => self
                .vars
                .get(name)
                .cloned()
                .ok_or(CalcError::UnknownVariable)?,
            Token::Open => {
                let v = self.expr(1, depth + 1)?;
                self.expect(Token::Close)?;
                v
            }
            Token::Op(Op::Sub) => match self.expr(7, depth + 1)? {
                Value::Integer(n) => Value::Integer(n.checked_neg().ok_or(CalcError::Arithmetic)?),
                _ => return Err(CalcError::Type),
            },
            Token::Op(Op::Not) => match self.expr(7, depth + 1)? {
                Value::Boolean(b) => Value::Boolean(!b),
                _ => return Err(CalcError::Type),
            },
            _ => return Err(CalcError::Syntax),
        };
        while let Some(Token::Op(op)) = self.tokens.peek() {
            let op = *op;
            let Some(prec) = op.precedence() else {
                break;
            };
            if prec < min {
                break;
            }
            self.tokens.next();
            let right = self.expr(prec + 1, depth + 1)?;
            left = binary(op, left, right)?;
        }
        Ok(left)
    }
}
fn same_type(a: &Value, b: &Value) -> bool {
    std::mem::discriminant(a) == std::mem::discriminant(b)
}
fn binary(op: Op, a: Value, b: Value) -> Result<Value, CalcError> {
    use Op::*;
    use Value::{Boolean, Integer};
    if matches!(op, Eq | Ne) {
        if !same_type(&a, &b) {
            return Err(CalcError::Type);
        }
        return Ok(Boolean(if op == Eq { a == b } else { a != b }));
    }
    match (a, b) {
        (Integer(a), Integer(b)) => Ok(match op {
            Lt => Boolean(a < b),
            Le => Boolean(a <= b),
            Gt => Boolean(a > b),
            Ge => Boolean(a >= b),
            Add | Sub | Mul | Div | Rem => Integer(
                match op {
                    Add => a.checked_add(b),
                    Sub => a.checked_sub(b),
                    Mul => a.checked_mul(b),
                    Div => a.checked_div(b),
                    Rem => a.checked_rem(b),
                    _ => unreachable!(),
                }
                .ok_or(CalcError::Arithmetic)?,
            ),
            _ => return Err(CalcError::Type),
        }),
        (Boolean(a), Boolean(b)) => Ok(Boolean(match op {
            And => a && b,
            Or => a || b,
            _ => return Err(CalcError::Type),
        })),
        _ => Err(CalcError::Type),
    }
}
fn evaluate_expression<'a>(src: &'a str, vars: &Variables<'a>) -> Result<Value, CalcError> {
    let mut parser = Parser {
        tokens: lex(src)?.into_iter().peekable(),
        vars,
    };
    let value = parser.expr(1, 0)?;
    if parser.tokens.next().is_some() {
        return Err(CalcError::Syntax);
    }
    Ok(value)
}
/// Each invocation is an independent scope. No external inputs or effects.
/// Both operands/branches are evaluated eagerly. All statements must succeed.
pub fn evaluate(program: &str) -> Result<Vec<Value>, CalcError> {
    evaluate_seeded(program, Variables::new())
}
pub(crate) fn evaluate_seeded<'a>(
    program: &'a str,
    mut vars: Variables<'a>,
) -> Result<Vec<Value>, CalcError> {
    if program.len() > MAX_PROGRAM {
        return Err(CalcError::Limit);
    }
    let mut output = Vec::new();
    let mut size = 0usize;
    for (i, line) in program
        .lines()
        .map(|s| s.trim_matches([' ', '\t']))
        .filter(|s| !s.is_empty())
        .enumerate()
    {
        if i >= MAX_STATEMENTS {
            return Err(CalcError::Limit);
        }
        if let Some(rest) = line.strip_prefix("let ") {
            let (name, expr) = rest.split_once(" = ").ok_or(CalcError::Syntax)?;
            if !identifier(name) || reserved(name) {
                return Err(CalcError::Syntax);
            }
            if vars.contains_key(name) {
                return Err(CalcError::DuplicateVariable);
            }
            let value = evaluate_expression(expr, &vars)?;
            vars.insert(name, value);
        } else if let Some(expr) = line.strip_prefix("show ") {
            let value = evaluate_expression(expr, &vars)?;
            size += value.to_string().len() + 1;
            if size > MAX_OUTPUT {
                return Err(CalcError::Limit);
            }
            output.push(value);
        } else {
            return Err(CalcError::Syntax);
        }
    }
    if output.is_empty() {
        return Err(CalcError::MissingOutput);
    }
    Ok(output)
}
