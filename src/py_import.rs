use crate::model::{
    ForDirection, Function, Parameter, Program, Statement, StmtKind, TurnDirection, VarType,
};
use std::collections::{HashMap, HashSet};

/// Importa un file sorgente Python (`.py`) convertendolo in un diagramma di flusso Flowgorithm.
#[allow(dead_code)]
pub fn import_python(source: &str) -> Result<Program, String> {
    let logical_lines = split_logical_lines(source)?;
    if logical_lines.is_empty() {
        return Err("Il file Python è vuoto o contiene solo commenti.".into());
    }

    let mut parser = BlockParser::new(logical_lines);
    let top_stmts = parser.parse_block(0)?;

    let mut lowerer = Lowerer::new();
    lowerer.lower_program(top_stmts)
}

// =============================================================================
// 1. Indentation & Logical Line Splitter
// =============================================================================

#[derive(Clone, Debug)]
struct LogicalLine {
    line_no: usize,
    indent: usize,
    text: String,
}

fn split_logical_lines(source: &str) -> Result<Vec<LogicalLine>, String> {
    let normalized = source.replace("\r\n", "\n").replace('\r', "\n");
    let chars: Vec<char> = normalized.chars().collect();
    let len = chars.len();

    let mut out = Vec::new();
    let mut i = 0usize;
    let mut line_no = 1usize;

    let mut cur_buf = String::new();
    let mut cur_indent: Option<usize> = None;
    let mut cur_start_line = 1usize;
    let mut bracket_depth: i32 = 0;

    while i < len {
        // If starting a fresh logical line (not continuing inside brackets or via `\`)
        if cur_indent.is_none() {
            let mut col = 0usize;
            while i < len && (chars[i] == ' ' || chars[i] == '\t') {
                if chars[i] == '\t' {
                    col = (col / 4 + 1) * 4;
                } else {
                    col += 1;
                }
                i += 1;
            }
            if i >= len {
                break;
            }
            if chars[i] == '\n' {
                i += 1;
                line_no += 1;
                continue;
            }
            if chars[i] == '#' {
                while i < len && chars[i] != '\n' {
                    i += 1;
                }
                if i < len {
                    i += 1;
                    line_no += 1;
                }
                continue;
            }
            cur_indent = Some(col);
            cur_start_line = line_no;
        }

        // Scan until end of physical line (handling strings, triple-quoted strings, brackets, `\`, `#`)
        let mut line_continued = false;
        while i < len {
            let c = chars[i];
            if c == '\n' {
                i += 1;
                line_no += 1;
                break;
            }
            // Comment outside strings
            if c == '#' {
                while i < len && chars[i] != '\n' {
                    i += 1;
                }
                if i < len {
                    i += 1;
                    line_no += 1;
                }
                break;
            }
            // Explicit line continuation `\` followed by optional spaces + newline
            if c == '\\' {
                let mut j = i + 1;
                while j < len && (chars[j] == ' ' || chars[j] == '\t') {
                    j += 1;
                }
                if j < len && chars[j] == '\n' {
                    cur_buf.push(' ');
                    i = j + 1;
                    line_no += 1;
                    line_continued = true;
                    break;
                }
            }
            // String literal (including f/r/b/u prefixes handled as normal chars before quote)
            if c == '"' || c == '\'' {
                let is_triple = chars.get(i + 1) == Some(&c) && chars.get(i + 2) == Some(&c);
                if is_triple {
                    cur_buf.push(c);
                    cur_buf.push(c);
                    cur_buf.push(c);
                    i += 3;
                    let mut closed = false;
                    while i < len {
                        let sc = chars[i];
                        if sc == '\\' && i + 1 < len {
                            cur_buf.push(sc);
                            cur_buf.push(chars[i + 1]);
                            if chars[i + 1] == '\n' {
                                line_no += 1;
                            }
                            i += 2;
                            continue;
                        }
                        if sc == c && chars.get(i + 1) == Some(&c) && chars.get(i + 2) == Some(&c) {
                            cur_buf.push(c);
                            cur_buf.push(c);
                            cur_buf.push(c);
                            i += 3;
                            closed = true;
                            break;
                        }
                        if sc == '\n' {
                            line_no += 1;
                        }
                        cur_buf.push(sc);
                        i += 1;
                    }
                    if !closed {
                        return Err(format!("Riga {cur_start_line}: stringa tripla non chiusa."));
                    }
                    continue;
                } else {
                    cur_buf.push(c);
                    i += 1;
                    let mut closed = false;
                    while i < len {
                        let sc = chars[i];
                        if sc == '\n' {
                            break;
                        }
                        if sc == '\\' && i + 1 < len {
                            cur_buf.push(sc);
                            cur_buf.push(chars[i + 1]);
                            i += 2;
                            continue;
                        }
                        cur_buf.push(sc);
                        i += 1;
                        if sc == c {
                            closed = true;
                            break;
                        }
                    }
                    if !closed {
                        return Err(format!("Riga {line_no}: stringa non chiusa."));
                    }
                    continue;
                }
            }
            match c {
                '(' | '[' | '{' => bracket_depth += 1,
                ')' | ']' | '}' => {
                    bracket_depth -= 1;
                    if bracket_depth < 0 {
                        return Err(format!(
                            "Riga {line_no}: parentesi di chiusura '{c}' inattesa."
                        ));
                    }
                }
                _ => {}
            }
            cur_buf.push(c);
            i += 1;
        }

        if line_continued || bracket_depth > 0 {
            cur_buf.push(' ');
            continue;
        }

        let trimmed = cur_buf.trim().to_string();
        if !trimmed.is_empty() {
            if let Some(ind) = cur_indent {
                out.push(LogicalLine {
                    line_no: cur_start_line,
                    indent: ind,
                    text: trimmed,
                });
            }
        }
        cur_buf.clear();
        cur_indent = None;
    }

    if bracket_depth > 0 {
        return Err(format!(
            "Riga {cur_start_line}: parentesi aperta non chiusa prima della fine del file."
        ));
    }
    if let Some(ind) = cur_indent {
        let trimmed = cur_buf.trim().to_string();
        if !trimmed.is_empty() {
            out.push(LogicalLine {
                line_no: cur_start_line,
                indent: ind,
                text: trimmed,
            });
        }
    }

    Ok(out)
}

// =============================================================================
// 2. Python Expression Tokenizer & AST
// =============================================================================

#[derive(Clone, Debug, PartialEq)]
enum PyTok {
    Ident(String),
    IntLit(i64),
    FloatLit(String),
    StrLit(String),
    FStrLit(String),
    BoolLit(bool),
    NoneLit,
    KwAnd,
    KwOr,
    KwNot,
    KwIf,
    KwElse,
    KwFor,
    KwIn,
    Plus,
    Minus,
    Star,
    DoubleStar,
    Slash,
    DoubleSlash,
    Percent,
    EqEq,
    NotEq,
    Lt,
    LtEq,
    Gt,
    GtEq,
    Assign,
    PlusEq,
    MinusEq,
    StarEq,
    SlashEq,
    DoubleSlashEq,
    PercentEq,
    DoubleStarEq,
    Arrow,
    LParen,
    RParen,
    LBracket,
    RBracket,
    Comma,
    Colon,
    Dot,
}

fn lex_py_expr(src: &str, line_no: usize) -> Result<Vec<PyTok>, String> {
    let chars: Vec<char> = src.chars().collect();
    let len = chars.len();
    let mut i = 0usize;
    let mut out = Vec::new();

    while i < len {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        // Check prefixed string literal: f"...", r"...", b"...", u"...", fr"...", etc.
        if matches!(c, 'f' | 'F' | 'r' | 'R' | 'b' | 'B' | 'u' | 'U') {
            let mut p = i;
            let mut is_f = false;
            let mut is_raw = false;
            while p < len
                && (p - i) < 2
                && matches!(chars[p], 'f' | 'F' | 'r' | 'R' | 'b' | 'B' | 'u' | 'U')
            {
                if matches!(chars[p], 'f' | 'F') {
                    is_f = true;
                }
                if matches!(chars[p], 'r' | 'R') {
                    is_raw = true;
                }
                p += 1;
            }
            if p < len && (chars[p] == '"' || chars[p] == '\'') {
                let (s, next_i) = read_py_string(&chars, p, is_raw, line_no)?;
                i = next_i;
                if is_f {
                    out.push(PyTok::FStrLit(s));
                } else {
                    out.push(PyTok::StrLit(s));
                }
                continue;
            }
        }
        if c == '"' || c == '\'' {
            let (s, next_i) = read_py_string(&chars, i, false, line_no)?;
            i = next_i;
            out.push(PyTok::StrLit(s));
            continue;
        }
        // Numbers (including floats like 3.14, .5, 1e-3, underscores 1_000)
        if c.is_ascii_digit() || (c == '.' && chars.get(i + 1).is_some_and(|n| n.is_ascii_digit()))
        {
            let start = i;
            let mut is_float = c == '.';
            i += 1;
            while i < len && (chars[i].is_ascii_digit() || chars[i] == '_') {
                i += 1;
            }
            if !is_float && i < len && chars[i] == '.' {
                // Distinguish float `3.14` from method call if needed, in Python `3.` is float
                is_float = true;
                i += 1;
                while i < len && (chars[i].is_ascii_digit() || chars[i] == '_') {
                    i += 1;
                }
            }
            if i < len && matches!(chars[i], 'e' | 'E') {
                is_float = true;
                i += 1;
                if i < len && matches!(chars[i], '+' | '-') {
                    i += 1;
                }
                while i < len && (chars[i].is_ascii_digit() || chars[i] == '_') {
                    i += 1;
                }
            }
            let raw: String = chars[start..i].iter().filter(|&&ch| ch != '_').collect();
            if is_float {
                let val = raw
                    .parse::<f64>()
                    .map_err(|_| format!("Riga {line_no}: numero decimale non valido '{raw}'."))?;
                let formatted = if val.fract() == 0.0 && val.is_finite() && val.abs() < 1e15 {
                    format!("{val:.1}")
                } else {
                    format!("{val}")
                };
                out.push(PyTok::FloatLit(formatted));
            } else {
                let val = raw
                    .parse::<i64>()
                    .map_err(|_| format!("Riga {line_no}: numero intero non valido '{raw}'."))?;
                out.push(PyTok::IntLit(val));
            }
            continue;
        }
        if c.is_alphabetic() || c == '_' {
            let start = i;
            i += 1;
            while i < len && (chars[i].is_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            match word.as_str() {
                "True" => out.push(PyTok::BoolLit(true)),
                "False" => out.push(PyTok::BoolLit(false)),
                "None" => out.push(PyTok::NoneLit),
                "and" => out.push(PyTok::KwAnd),
                "or" => out.push(PyTok::KwOr),
                "not" => out.push(PyTok::KwNot),
                "if" => out.push(PyTok::KwIf),
                "else" => out.push(PyTok::KwElse),
                "for" => out.push(PyTok::KwFor),
                "in" => out.push(PyTok::KwIn),
                _ => out.push(PyTok::Ident(word)),
            }
            continue;
        }
        // Multi-char operators
        let c2 = chars.get(i + 1).copied();
        let c3 = chars.get(i + 2).copied();
        match (c, c2, c3) {
            ('*', Some('*'), Some('=')) => {
                out.push(PyTok::DoubleStarEq);
                i += 3;
            }
            ('/', Some('/'), Some('=')) => {
                out.push(PyTok::DoubleSlashEq);
                i += 3;
            }
            ('*', Some('*'), _) => {
                out.push(PyTok::DoubleStar);
                i += 2;
            }
            ('/', Some('/'), _) => {
                out.push(PyTok::DoubleSlash);
                i += 2;
            }
            ('=', Some('='), _) => {
                out.push(PyTok::EqEq);
                i += 2;
            }
            ('!', Some('='), _) => {
                out.push(PyTok::NotEq);
                i += 2;
            }
            ('<', Some('='), _) => {
                out.push(PyTok::LtEq);
                i += 2;
            }
            ('>', Some('='), _) => {
                out.push(PyTok::GtEq);
                i += 2;
            }
            ('+', Some('='), _) => {
                out.push(PyTok::PlusEq);
                i += 2;
            }
            ('-', Some('='), _) => {
                out.push(PyTok::MinusEq);
                i += 2;
            }
            ('*', Some('='), _) => {
                out.push(PyTok::StarEq);
                i += 2;
            }
            ('/', Some('='), _) => {
                out.push(PyTok::SlashEq);
                i += 2;
            }
            ('%', Some('='), _) => {
                out.push(PyTok::PercentEq);
                i += 2;
            }
            ('-', Some('>'), _) => {
                out.push(PyTok::Arrow);
                i += 2;
            }
            ('+', _, _) => {
                out.push(PyTok::Plus);
                i += 1;
            }
            ('-', _, _) => {
                out.push(PyTok::Minus);
                i += 1;
            }
            ('*', _, _) => {
                out.push(PyTok::Star);
                i += 1;
            }
            ('/', _, _) => {
                out.push(PyTok::Slash);
                i += 1;
            }
            ('%', _, _) => {
                out.push(PyTok::Percent);
                i += 1;
            }
            ('<', _, _) => {
                out.push(PyTok::Lt);
                i += 1;
            }
            ('>', _, _) => {
                out.push(PyTok::Gt);
                i += 1;
            }
            ('=', _, _) => {
                out.push(PyTok::Assign);
                i += 1;
            }
            ('(', _, _) => {
                out.push(PyTok::LParen);
                i += 1;
            }
            (')', _, _) => {
                out.push(PyTok::RParen);
                i += 1;
            }
            ('[', _, _) => {
                out.push(PyTok::LBracket);
                i += 1;
            }
            (']', _, _) => {
                out.push(PyTok::RBracket);
                i += 1;
            }
            (',', _, _) => {
                out.push(PyTok::Comma);
                i += 1;
            }
            (':', _, _) => {
                out.push(PyTok::Colon);
                i += 1;
            }
            ('.', _, _) => {
                out.push(PyTok::Dot);
                i += 1;
            }
            _ => {
                return Err(format!(
                    "Riga {line_no}: carattere non supportato nell'espressione: '{c}'."
                ));
            }
        }
    }

    Ok(out)
}

fn read_py_string(
    chars: &[char],
    start: usize,
    is_raw: bool,
    line_no: usize,
) -> Result<(String, usize), String> {
    let quote = chars[start];
    let is_triple = chars.get(start + 1) == Some(&quote) && chars.get(start + 2) == Some(&quote);
    let mut i = if is_triple { start + 3 } else { start + 1 };
    let mut s = String::new();

    while i < chars.len() {
        let c = chars[i];
        if c == '\\' && i + 1 < chars.len() {
            if is_raw {
                s.push(c);
                s.push(chars[i + 1]);
            } else {
                match chars[i + 1] {
                    'n' => s.push('\n'),
                    't' => s.push('\t'),
                    'r' => s.push('\r'),
                    '\\' => s.push('\\'),
                    '"' => s.push('"'),
                    '\'' => s.push('\''),
                    other => {
                        s.push('\\');
                        s.push(other);
                    }
                }
            }
            i += 2;
            continue;
        }
        if is_triple {
            if c == quote && chars.get(i + 1) == Some(&quote) && chars.get(i + 2) == Some(&quote) {
                return Ok((s, i + 3));
            }
        } else if c == quote {
            return Ok((s, i + 1));
        }
        s.push(c);
        i += 1;
    }

    Err(format!("Riga {line_no}: stringa letterale non chiusa."))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum UnaryOp {
    Neg,
    Pos,
    Not,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BinOp {
    Or,
    And,
    Add,
    Sub,
    Mul,
    Div,
    FloorDiv,
    Mod,
    Pow,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CmpOp {
    Eq,
    NotEq,
    Lt,
    LtEq,
    Gt,
    GtEq,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AugOp {
    Add,
    Sub,
    Mul,
    Div,
    FloorDiv,
    Mod,
    Pow,
}

#[derive(Clone, Debug)]
enum FStrPart {
    Literal(String),
    Interp {
        expr: PyExpr,
        fixed_digits: Option<usize>,
    },
}

#[derive(Clone, Debug)]
enum PyExpr {
    Int(i64),
    Float(String),
    Str(String),
    FStr(Vec<FStrPart>),
    Bool(bool),
    None,
    Var(String),
    Attr {
        object: Box<PyExpr>,
        attr: String,
    },
    Unary {
        op: UnaryOp,
        expr: Box<PyExpr>,
    },
    Binary {
        op: BinOp,
        left: Box<PyExpr>,
        right: Box<PyExpr>,
    },
    Compare {
        left: Box<PyExpr>,
        ops: Vec<(CmpOp, PyExpr)>,
    },
    Call {
        func: Box<PyExpr>,
        args: Vec<PyExpr>,
        kwargs: Vec<(String, PyExpr)>,
    },
    Index {
        target: Box<PyExpr>,
        index: Box<PyExpr>,
    },
    List(Vec<PyExpr>),
    ListComp {
        elem: Box<PyExpr>,
        var: String,
        iter: Box<PyExpr>,
    },
    Tuple(Vec<PyExpr>),
    Ternary {
        cond: Box<PyExpr>,
        then_expr: Box<PyExpr>,
        else_expr: Box<PyExpr>,
    },
}

struct PyExprParser {
    tokens: Vec<PyTok>,
    pos: usize,
    line_no: usize,
}

impl PyExprParser {
    fn new(tokens: Vec<PyTok>, line_no: usize) -> Self {
        Self {
            tokens,
            pos: 0,
            line_no,
        }
    }

    fn peek(&self) -> Option<&PyTok> {
        self.tokens.get(self.pos)
    }

    fn parse_expr_or_tuple(&mut self) -> Result<PyExpr, String> {
        let first = self.parse_ternary()?;
        if matches!(self.peek(), Some(PyTok::Comma)) {
            let mut items = vec![first];
            while matches!(self.peek(), Some(PyTok::Comma)) {
                self.pos += 1;
                if self.peek().is_none() {
                    break;
                }
                items.push(self.parse_ternary()?);
            }
            return Ok(PyExpr::Tuple(items));
        }
        Ok(first)
    }

    fn parse_expr(&mut self) -> Result<PyExpr, String> {
        self.parse_ternary()
    }

    fn parse_ternary(&mut self) -> Result<PyExpr, String> {
        let then_expr = self.parse_or()?;
        if matches!(self.peek(), Some(PyTok::KwIf)) {
            self.pos += 1;
            let cond = self.parse_or()?;
            if !matches!(self.peek(), Some(PyTok::KwElse)) {
                return Err(format!(
                    "Riga {}: atteso 'else' nell'espressione condizionale.",
                    self.line_no
                ));
            }
            self.pos += 1;
            let else_expr = self.parse_ternary()?;
            return Ok(PyExpr::Ternary {
                cond: Box::new(cond),
                then_expr: Box::new(then_expr),
                else_expr: Box::new(else_expr),
            });
        }
        Ok(then_expr)
    }

    fn parse_or(&mut self) -> Result<PyExpr, String> {
        let mut left = self.parse_and()?;
        while matches!(self.peek(), Some(PyTok::KwOr)) {
            self.pos += 1;
            let right = self.parse_and()?;
            left = PyExpr::Binary {
                op: BinOp::Or,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_and(&mut self) -> Result<PyExpr, String> {
        let mut left = self.parse_not()?;
        while matches!(self.peek(), Some(PyTok::KwAnd)) {
            self.pos += 1;
            let right = self.parse_not()?;
            left = PyExpr::Binary {
                op: BinOp::And,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_not(&mut self) -> Result<PyExpr, String> {
        if matches!(self.peek(), Some(PyTok::KwNot)) {
            self.pos += 1;
            let inner = self.parse_not()?;
            return Ok(PyExpr::Unary {
                op: UnaryOp::Not,
                expr: Box::new(inner),
            });
        }
        self.parse_compare()
    }

    fn parse_compare(&mut self) -> Result<PyExpr, String> {
        let left = self.parse_add()?;
        let mut ops = Vec::new();
        loop {
            let cmp = match self.peek() {
                Some(PyTok::EqEq) => CmpOp::Eq,
                Some(PyTok::NotEq) => CmpOp::NotEq,
                Some(PyTok::Lt) => CmpOp::Lt,
                Some(PyTok::LtEq) => CmpOp::LtEq,
                Some(PyTok::Gt) => CmpOp::Gt,
                Some(PyTok::GtEq) => CmpOp::GtEq,
                _ => break,
            };
            self.pos += 1;
            let rhs = self.parse_add()?;
            ops.push((cmp, rhs));
        }
        if ops.is_empty() {
            Ok(left)
        } else {
            Ok(PyExpr::Compare {
                left: Box::new(left),
                ops,
            })
        }
    }

    fn parse_add(&mut self) -> Result<PyExpr, String> {
        let mut left = self.parse_mul()?;
        loop {
            let op = match self.peek() {
                Some(PyTok::Plus) => BinOp::Add,
                Some(PyTok::Minus) => BinOp::Sub,
                _ => break,
            };
            self.pos += 1;
            let right = self.parse_mul()?;
            left = PyExpr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_mul(&mut self) -> Result<PyExpr, String> {
        let mut left = self.parse_unary()?;
        loop {
            let op = match self.peek() {
                Some(PyTok::Star) => BinOp::Mul,
                Some(PyTok::Slash) => BinOp::Div,
                Some(PyTok::DoubleSlash) => BinOp::FloorDiv,
                Some(PyTok::Percent) => BinOp::Mod,
                _ => break,
            };
            self.pos += 1;
            let right = self.parse_unary()?;
            left = PyExpr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<PyExpr, String> {
        match self.peek() {
            Some(PyTok::Minus) => {
                self.pos += 1;
                let inner = self.parse_unary()?;
                Ok(PyExpr::Unary {
                    op: UnaryOp::Neg,
                    expr: Box::new(inner),
                })
            }
            Some(PyTok::Plus) => {
                self.pos += 1;
                let inner = self.parse_unary()?;
                Ok(PyExpr::Unary {
                    op: UnaryOp::Pos,
                    expr: Box::new(inner),
                })
            }
            _ => self.parse_power(),
        }
    }

    fn parse_power(&mut self) -> Result<PyExpr, String> {
        let base = self.parse_postfix()?;
        if matches!(self.peek(), Some(PyTok::DoubleStar)) {
            self.pos += 1;
            let exp = self.parse_unary()?;
            return Ok(PyExpr::Binary {
                op: BinOp::Pow,
                left: Box::new(base),
                right: Box::new(exp),
            });
        }
        Ok(base)
    }

    fn parse_postfix(&mut self) -> Result<PyExpr, String> {
        let mut expr = self.parse_atom()?;
        loop {
            match self.peek() {
                Some(PyTok::LParen) => {
                    self.pos += 1;
                    let mut args = Vec::new();
                    let mut kwargs = Vec::new();
                    if !matches!(self.peek(), Some(PyTok::RParen)) {
                        loop {
                            // Check keyword argument `ident = expr`
                            if let (Some(PyTok::Ident(k)), Some(PyTok::Assign)) =
                                (self.tokens.get(self.pos), self.tokens.get(self.pos + 1))
                            {
                                let key = k.clone();
                                self.pos += 2;
                                let val = self.parse_expr()?;
                                kwargs.push((key, val));
                            } else {
                                args.push(self.parse_expr()?);
                            }
                            if matches!(self.peek(), Some(PyTok::Comma)) {
                                self.pos += 1;
                                if matches!(self.peek(), Some(PyTok::RParen)) {
                                    break;
                                }
                            } else {
                                break;
                            }
                        }
                    }
                    if !matches!(self.peek(), Some(PyTok::RParen)) {
                        return Err(format!(
                            "Riga {}: manca ')' nella chiamata di funzione.",
                            self.line_no
                        ));
                    }
                    self.pos += 1;
                    expr = PyExpr::Call {
                        func: Box::new(expr),
                        args,
                        kwargs,
                    };
                }
                Some(PyTok::LBracket) => {
                    self.pos += 1;
                    let idx = self.parse_expr()?;
                    if !matches!(self.peek(), Some(PyTok::RBracket)) {
                        return Err(format!(
                            "Riga {}: manca ']' nell'indicizzazione.",
                            self.line_no
                        ));
                    }
                    self.pos += 1;
                    expr = PyExpr::Index {
                        target: Box::new(expr),
                        index: Box::new(idx),
                    };
                }
                Some(PyTok::Dot) => {
                    self.pos += 1;
                    let Some(PyTok::Ident(attr)) = self.peek().cloned() else {
                        return Err(format!(
                            "Riga {}: atteso nome attributo dopo '.'.",
                            self.line_no
                        ));
                    };
                    self.pos += 1;
                    expr = PyExpr::Attr {
                        object: Box::new(expr),
                        attr,
                    };
                }
                _ => break,
            }
        }
        Ok(expr)
    }

    fn parse_atom(&mut self) -> Result<PyExpr, String> {
        let Some(tok) = self.peek().cloned() else {
            return Err(format!("Riga {}: espressione incompleta.", self.line_no));
        };
        match tok {
            PyTok::IntLit(n) => {
                self.pos += 1;
                Ok(PyExpr::Int(n))
            }
            PyTok::FloatLit(f) => {
                self.pos += 1;
                Ok(PyExpr::Float(f))
            }
            PyTok::StrLit(s) => {
                self.pos += 1;
                Ok(PyExpr::Str(s))
            }
            PyTok::FStrLit(raw) => {
                self.pos += 1;
                let parts = parse_fstring(&raw, self.line_no)?;
                Ok(PyExpr::FStr(parts))
            }
            PyTok::BoolLit(b) => {
                self.pos += 1;
                Ok(PyExpr::Bool(b))
            }
            PyTok::NoneLit => {
                self.pos += 1;
                Ok(PyExpr::None)
            }
            PyTok::Ident(name) => {
                self.pos += 1;
                Ok(PyExpr::Var(name))
            }
            PyTok::LParen => {
                self.pos += 1;
                if matches!(self.peek(), Some(PyTok::RParen)) {
                    self.pos += 1;
                    return Ok(PyExpr::Tuple(Vec::new()));
                }
                let first = self.parse_expr()?;
                if matches!(self.peek(), Some(PyTok::Comma)) {
                    let mut items = vec![first];
                    while matches!(self.peek(), Some(PyTok::Comma)) {
                        self.pos += 1;
                        if matches!(self.peek(), Some(PyTok::RParen)) {
                            break;
                        }
                        items.push(self.parse_expr()?);
                    }
                    if !matches!(self.peek(), Some(PyTok::RParen)) {
                        return Err(format!("Riga {}: manca ')' nella tupla.", self.line_no));
                    }
                    self.pos += 1;
                    Ok(PyExpr::Tuple(items))
                } else {
                    if !matches!(self.peek(), Some(PyTok::RParen)) {
                        return Err(format!("Riga {}: manca ')'.", self.line_no));
                    }
                    self.pos += 1;
                    Ok(first)
                }
            }
            PyTok::LBracket => {
                self.pos += 1;
                if matches!(self.peek(), Some(PyTok::RBracket)) {
                    self.pos += 1;
                    return Ok(PyExpr::List(Vec::new()));
                }
                let first = self.parse_expr()?;
                if matches!(self.peek(), Some(PyTok::KwFor)) {
                    self.pos += 1;
                    let Some(PyTok::Ident(var)) = self.peek().cloned() else {
                        return Err(format!(
                            "Riga {}: atteso nome variabile nella list comprehension.",
                            self.line_no
                        ));
                    };
                    self.pos += 1;
                    if !matches!(self.peek(), Some(PyTok::KwIn)) {
                        return Err(format!(
                            "Riga {}: atteso 'in' nella list comprehension.",
                            self.line_no
                        ));
                    }
                    self.pos += 1;
                    let iter = self.parse_or()?;
                    if !matches!(self.peek(), Some(PyTok::RBracket)) {
                        return Err(format!(
                            "Riga {}: manca ']' nella list comprehension.",
                            self.line_no
                        ));
                    }
                    self.pos += 1;
                    return Ok(PyExpr::ListComp {
                        elem: Box::new(first),
                        var,
                        iter: Box::new(iter),
                    });
                }
                let mut items = vec![first];
                while matches!(self.peek(), Some(PyTok::Comma)) {
                    self.pos += 1;
                    if matches!(self.peek(), Some(PyTok::RBracket)) {
                        break;
                    }
                    items.push(self.parse_expr()?);
                }
                if !matches!(self.peek(), Some(PyTok::RBracket)) {
                    return Err(format!("Riga {}: manca ']' nella lista.", self.line_no));
                }
                self.pos += 1;
                Ok(PyExpr::List(items))
            }
            other => Err(format!(
                "Riga {}: token inatteso nell'espressione: {other:?}.",
                self.line_no
            )),
        }
    }
}

fn parse_py_expr_str(src: &str, line_no: usize) -> Result<PyExpr, String> {
    let tokens = lex_py_expr(src, line_no)?;
    if tokens.is_empty() {
        return Err(format!("Riga {line_no}: espressione vuota."));
    }
    let mut parser = PyExprParser::new(tokens, line_no);
    let expr = parser.parse_expr_or_tuple()?;
    if parser.pos < parser.tokens.len() {
        return Err(format!(
            "Riga {line_no}: token inatteso nell'espressione: {:?}.",
            parser.tokens[parser.pos]
        ));
    }
    Ok(expr)
}

fn parse_fstring(raw: &str, line_no: usize) -> Result<Vec<FStrPart>, String> {
    let chars: Vec<char> = raw.chars().collect();
    let len = chars.len();
    let mut i = 0usize;
    let mut parts = Vec::new();
    let mut lit = String::new();

    while i < len {
        let c = chars[i];
        if c == '{' {
            if chars.get(i + 1) == Some(&'{') {
                lit.push('{');
                i += 2;
                continue;
            }
            if !lit.is_empty() {
                parts.push(FStrPart::Literal(std::mem::take(&mut lit)));
            }
            i += 1;
            let expr_start = i;
            let mut depth = 1i32;
            let mut in_quote: Option<char> = None;
            let mut colon_pos: Option<usize> = None;
            while i < len && depth > 0 {
                let ch = chars[i];
                if let Some(q) = in_quote {
                    if ch == '\\' && i + 1 < len {
                        i += 2;
                        continue;
                    }
                    if ch == q {
                        in_quote = None;
                    }
                } else {
                    match ch {
                        '\'' | '"' => in_quote = Some(ch),
                        '{' | '(' | '[' => depth += 1,
                        '}' | ')' | ']' => {
                            depth -= 1;
                            if depth == 0 {
                                break;
                            }
                        }
                        ':' if depth == 1 && colon_pos.is_none() => {
                            colon_pos = Some(i);
                        }
                        _ => {}
                    }
                }
                i += 1;
            }
            if depth != 0 {
                return Err(format!(
                    "Riga {line_no}: parentesi '{{' non chiusa nella f-string."
                ));
            }
            let (expr_str, fixed_digits) = if let Some(cpos) = colon_pos {
                let es: String = chars[expr_start..cpos].iter().collect();
                let spec: String = chars[cpos + 1..i].iter().collect();
                let digits = parse_fixed_format_spec(spec.trim());
                (es, digits)
            } else {
                let es: String = chars[expr_start..i].iter().collect();
                (es, None)
            };
            let expr = parse_py_expr_str(expr_str.trim(), line_no)?;
            parts.push(FStrPart::Interp { expr, fixed_digits });
            i += 1; // skip '}'
        } else if c == '}' {
            if chars.get(i + 1) == Some(&'}') {
                lit.push('}');
                i += 2;
            } else {
                return Err(format!("Riga {line_no}: '}}' non abbinata nella f-string."));
            }
        } else {
            lit.push(c);
            i += 1;
        }
    }
    if !lit.is_empty() {
        parts.push(FStrPart::Literal(lit));
    }
    Ok(parts)
}

fn parse_fixed_format_spec(spec: &str) -> Option<usize> {
    let s = spec.strip_prefix('.')?.strip_suffix('f')?;
    s.parse::<usize>().ok()
}

// =============================================================================
// 3. Python Statement AST & Indentation Block Parser
// =============================================================================

#[derive(Clone, Debug)]
struct PyTypeAnn {
    var_type: VarType,
    is_array: bool,
    is_matrix: bool,
}

#[derive(Clone, Debug)]
struct PyParam {
    name: String,
    ann: Option<PyTypeAnn>,
}

#[derive(Clone, Debug)]
enum PyStmt {
    Import {
        /// `(local_alias, module_or_symbol)` e.g. `("m", "math")` or `("sqrt", "math.sqrt")`
        aliases: Vec<(String, String)>,
    },
    Pass,
    Break,
    FuncDef {
        name: String,
        params: Vec<PyParam>,
        return_ann: Option<Option<VarType>>,
        body: Vec<PyStmt>,
    },
    If {
        cond: PyExpr,
        then_body: Vec<PyStmt>,
        elifs: Vec<(PyExpr, Vec<PyStmt>)>,
        else_body: Vec<PyStmt>,
    },
    While {
        cond: PyExpr,
        body: Vec<PyStmt>,
    },
    For {
        var: String,
        iter: PyExpr,
        body: Vec<PyStmt>,
    },
    Return(Option<PyExpr>),
    Assign {
        targets: Vec<PyExpr>,
        ann: Option<PyTypeAnn>,
        value: PyExpr,
    },
    AugAssign {
        target: PyExpr,
        op: AugOp,
        value: PyExpr,
    },
    ExprStmt(PyExpr),
}

struct BlockParser {
    lines: Vec<LogicalLine>,
    pos: usize,
}

impl BlockParser {
    fn new(lines: Vec<LogicalLine>) -> Self {
        Self { lines, pos: 0 }
    }

    fn peek(&self) -> Option<&LogicalLine> {
        self.lines.get(self.pos)
    }

    fn parse_block(&mut self, expected_indent: usize) -> Result<Vec<PyStmt>, String> {
        let mut stmts = Vec::new();
        while let Some(line) = self.peek() {
            if line.indent < expected_indent {
                break;
            }
            if line.indent > expected_indent {
                return Err(format!(
                    "Riga {}: indentazione inattesa ({} spazi invece di {}).",
                    line.line_no, line.indent, expected_indent
                ));
            }
            let stmt = self.parse_statement(expected_indent)?;
            stmts.push(stmt);
        }
        Ok(stmts)
    }

    fn parse_suite(
        &mut self,
        parent_indent: usize,
        inline_rest: &str,
        header_line_no: usize,
    ) -> Result<Vec<PyStmt>, String> {
        let trimmed = inline_rest.trim();
        if !trimmed.is_empty() {
            let s = self.parse_simple_line(trimmed, header_line_no)?;
            return Ok(vec![s]);
        }
        let Some(next) = self.peek() else {
            return Err(format!(
                "Riga {header_line_no}: atteso un blocco indentato dopo ':'."
            ));
        };
        if next.indent <= parent_indent {
            return Err(format!(
                "Riga {}: atteso un blocco indentato dopo la riga {header_line_no}.",
                next.line_no
            ));
        }
        let child_indent = next.indent;
        self.parse_block(child_indent)
    }

    fn parse_statement(&mut self, indent: usize) -> Result<PyStmt, String> {
        let line = self.lines[self.pos].clone();
        self.pos += 1;
        let text = line.text.as_str();
        let line_no = line.line_no;

        if let Some(rest) = strip_keyword(text, "def") {
            return self.parse_def(rest, indent, line_no);
        }
        if let Some(rest) = strip_keyword(text, "if") {
            return self.parse_if(rest, indent, line_no);
        }
        if let Some(rest) = strip_keyword(text, "while") {
            let (cond_str, inline) = split_header_colon(rest, line_no)?;
            let cond = parse_py_expr_str(cond_str, line_no)?;
            let body = self.parse_suite(indent, inline, line_no)?;
            return Ok(PyStmt::While { cond, body });
        }
        if let Some(rest) = strip_keyword(text, "for") {
            return self.parse_for(rest, indent, line_no);
        }
        if strip_keyword(text, "elif").is_some() || strip_keyword(text, "else").is_some() {
            return Err(format!(
                "Riga {line_no}: 'elif'/'else' senza un 'if' corrispondente."
            ));
        }

        self.parse_simple_line(text, line_no)
    }

    fn parse_def(&mut self, rest: &str, indent: usize, line_no: usize) -> Result<PyStmt, String> {
        let (header, inline) = split_header_colon(rest, line_no)?;
        let header = header.trim();
        let Some(open_paren) = header.find('(') else {
            return Err(format!(
                "Riga {line_no}: sintassi 'def' non valida (manca '(')."
            ));
        };
        let name = header[..open_paren].trim().to_string();
        if !is_valid_ident(&name) {
            return Err(format!(
                "Riga {line_no}: nome funzione Python non valido '{name}'."
            ));
        }
        // Find matching ')' for parameter list
        let mut depth = 0i32;
        let mut close_paren = None;
        for (idx, ch) in header[open_paren..].char_indices() {
            match ch {
                '(' | '[' => depth += 1,
                ')' | ']' => {
                    depth -= 1;
                    if depth == 0 {
                        close_paren = Some(open_paren + idx);
                        break;
                    }
                }
                _ => {}
            }
        }
        let Some(close_idx) = close_paren else {
            return Err(format!(
                "Riga {line_no}: manca ')' nella definizione di '{name}'."
            ));
        };
        let params_str = header[open_paren + 1..close_idx].trim();
        let mut params = Vec::new();
        if !params_str.is_empty() {
            for part in split_top_level(params_str, ',') {
                let p = part.trim();
                if p.is_empty() {
                    continue;
                }
                // Strip optional default value `= ...`
                let without_default = split_top_level_once(p, '=').map_or(p, |(lhs, _)| lhs.trim());
                let (pname, ann) = if let Some((n, ty)) = split_top_level_once(without_default, ':')
                {
                    (n.trim().to_string(), parse_type_annotation(ty.trim()))
                } else {
                    (without_default.trim().to_string(), None)
                };
                if !is_valid_ident(&pname) {
                    return Err(format!(
                        "Riga {line_no}: parametro non valido '{pname}' in '{name}'."
                    ));
                }
                params.push(PyParam { name: pname, ann });
            }
        }

        let after_paren = header[close_idx + 1..].trim();
        let return_ann = if let Some(ret_str) = after_paren.strip_prefix("->") {
            let rt = ret_str.trim();
            if rt == "None" {
                Some(None)
            } else {
                parse_type_annotation(rt).map(|a| Some(a.var_type))
            }
        } else {
            None
        };

        let body = self.parse_suite(indent, inline, line_no)?;
        Ok(PyStmt::FuncDef {
            name,
            params,
            return_ann,
            body,
        })
    }

    fn parse_if(&mut self, rest: &str, indent: usize, line_no: usize) -> Result<PyStmt, String> {
        let (cond_str, inline) = split_header_colon(rest, line_no)?;
        let cond = parse_py_expr_str(cond_str, line_no)?;
        let then_body = self.parse_suite(indent, inline, line_no)?;

        let mut elifs = Vec::new();
        let mut else_body = Vec::new();

        while let Some(next) = self.peek().cloned() {
            if next.indent != indent {
                break;
            }
            if let Some(elif_rest) = strip_keyword(&next.text, "elif") {
                self.pos += 1;
                let (econd_str, einline) = split_header_colon(elif_rest, next.line_no)?;
                let econd = parse_py_expr_str(econd_str, next.line_no)?;
                let ebody = self.parse_suite(indent, einline, next.line_no)?;
                elifs.push((econd, ebody));
            } else if let Some(else_rest) = strip_keyword(&next.text, "else") {
                self.pos += 1;
                let (before_colon, einline) = split_header_colon(else_rest, next.line_no)?;
                if !before_colon.trim().is_empty() {
                    return Err(format!(
                        "Riga {}: sintassi 'else:' non valida.",
                        next.line_no
                    ));
                }
                else_body = self.parse_suite(indent, einline, next.line_no)?;
                break;
            } else {
                break;
            }
        }

        Ok(PyStmt::If {
            cond,
            then_body,
            elifs,
            else_body,
        })
    }

    fn parse_for(&mut self, rest: &str, indent: usize, line_no: usize) -> Result<PyStmt, String> {
        let (header, inline) = split_header_colon(rest, line_no)?;
        let (var_part, iter_part) = split_for_in(header).ok_or_else(|| {
            format!("Riga {line_no}: sintassi 'for' non valida (atteso 'for <var> in <iter>:').")
        })?;
        let var = var_part.trim().to_string();
        if !is_valid_ident(&var) {
            return Err(format!(
                "Riga {line_no}: variabile del ciclo 'for' non valida: '{var}'."
            ));
        }
        let iter = parse_py_expr_str(iter_part.trim(), line_no)?;
        let body = self.parse_suite(indent, inline, line_no)?;
        Ok(PyStmt::For { var, iter, body })
    }

    fn parse_simple_line(&self, text: &str, line_no: usize) -> Result<PyStmt, String> {
        let trimmed = text.trim();
        if trimmed == "pass" {
            return Ok(PyStmt::Pass);
        }
        if trimmed == "break" {
            return Ok(PyStmt::Break);
        }
        if let Some(rest) = strip_keyword(trimmed, "import") {
            return Ok(parse_import(rest));
        }
        if let Some(rest) = strip_keyword(trimmed, "from") {
            return Ok(parse_from_import(rest));
        }
        if trimmed == "return" {
            return Ok(PyStmt::Return(None));
        }
        if let Some(rest) = strip_keyword(trimmed, "return") {
            let expr = parse_py_expr_str(rest.trim(), line_no)?;
            return Ok(PyStmt::Return(Some(expr)));
        }
        if let Some(rest) = strip_keyword(trimmed, "global") {
            let _ = rest;
            return Ok(PyStmt::Pass);
        }

        // Check for augmented assignment (`+=`, `-=`, `*=`, `/=`, `//=`, `%=`, `**=`)
        if let Some((lhs_str, op, rhs_str)) = split_top_level_aug_assign(trimmed) {
            let target = parse_py_expr_str(lhs_str.trim(), line_no)?;
            let value = parse_py_expr_str(rhs_str.trim(), line_no)?;
            return Ok(PyStmt::AugAssign { target, op, value });
        }

        // Check for regular assignment (`=`) — possibly with type annotation `x: float = 0` or tuple `a, b = b, a`
        if let Some((lhs_str, rhs_str)) = split_top_level_assign(trimmed) {
            let lhs_trim = lhs_str.trim();
            let value = parse_py_expr_str(rhs_str.trim(), line_no)?;

            // Check type annotation on single target: `x: float = 0`
            if let Some((var_part, ann_part)) = split_top_level_once(lhs_trim, ':') {
                let target = parse_py_expr_str(var_part.trim(), line_no)?;
                let ann = parse_type_annotation(ann_part.trim());
                return Ok(PyStmt::Assign {
                    targets: vec![target],
                    ann,
                    value,
                });
            }

            let target_parts = split_top_level(lhs_trim, ',');
            let mut targets = Vec::new();
            for tp in target_parts {
                let t = tp.trim();
                if !t.is_empty() {
                    targets.push(parse_py_expr_str(t, line_no)?);
                }
            }
            if targets.is_empty() {
                return Err(format!(
                    "Riga {line_no}: destinazione assegnazione mancante."
                ));
            }
            return Ok(PyStmt::Assign {
                targets,
                ann: None,
                value,
            });
        }

        // Standalone type annotation without value: `x: int` -> treat as Pass or ignore
        if let Some((lhs_part, ann_part)) = split_top_level_once(trimmed, ':') {
            if is_valid_ident(lhs_part.trim()) && parse_type_annotation(ann_part.trim()).is_some() {
                let ann = parse_type_annotation(ann_part.trim());
                return Ok(PyStmt::Assign {
                    targets: vec![PyExpr::Var(lhs_part.trim().to_string())],
                    ann,
                    value: PyExpr::None,
                });
            }
        }

        let expr = parse_py_expr_str(trimmed, line_no)?;
        Ok(PyStmt::ExprStmt(expr))
    }
}

fn parse_import(rest: &str) -> PyStmt {
    let mut aliases = Vec::new();
    for part in rest.split(',') {
        let p = part.trim();
        if p.is_empty() {
            continue;
        }
        let words: Vec<&str> = p.split_whitespace().collect();
        if words.len() == 3 && words[1] == "as" {
            aliases.push((words[2].to_string(), words[0].to_string()));
        } else if let Some(&first) = words.first() {
            aliases.push((first.to_string(), first.to_string()));
        }
    }
    PyStmt::Import { aliases }
}

fn parse_from_import(rest: &str) -> PyStmt {
    let mut aliases = Vec::new();
    if let Some((mod_part, imp_part)) = rest.split_once("import") {
        let module = mod_part.trim();
        let items = imp_part
            .trim()
            .trim_start_matches('(')
            .trim_end_matches(')');
        for part in items.split(',') {
            let p = part.trim();
            if p.is_empty() || p == "*" {
                continue;
            }
            let words: Vec<&str> = p.split_whitespace().collect();
            if words.len() == 3 && words[1] == "as" {
                aliases.push((words[2].to_string(), format!("{module}.{}", words[0])));
            } else if let Some(&sym) = words.first() {
                aliases.push((sym.to_string(), format!("{module}.{sym}")));
            }
        }
    }
    PyStmt::Import { aliases }
}

fn strip_keyword<'a>(text: &'a str, kw: &str) -> Option<&'a str> {
    let rest = text.strip_prefix(kw)?;
    match rest.chars().next() {
        None => Some(""),
        Some(c) if c.is_whitespace() || c == '(' || c == ':' => Some(rest),
        _ => None,
    }
}

fn is_valid_ident(s: &str) -> bool {
    let mut chars = s.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    (first.is_alphabetic() || first == '_') && chars.all(|c| c.is_alphanumeric() || c == '_')
}

fn parse_type_annotation(raw: &str) -> Option<PyTypeAnn> {
    let s = raw.trim();
    let lower = s.to_ascii_lowercase();
    if let Some(inner) = strip_generic(&lower, "list") {
        if let Some(inner2) = strip_generic(inner, "list") {
            let vt = VarType::parse(inner2).unwrap_or(VarType::Integer);
            return Some(PyTypeAnn {
                var_type: vt,
                is_array: true,
                is_matrix: true,
            });
        }
        let vt = VarType::parse(inner).unwrap_or(VarType::Integer);
        return Some(PyTypeAnn {
            var_type: vt,
            is_array: true,
            is_matrix: false,
        });
    }
    if lower == "list" {
        return Some(PyTypeAnn {
            var_type: VarType::Integer,
            is_array: true,
            is_matrix: false,
        });
    }
    VarType::parse(s).map(|vt| PyTypeAnn {
        var_type: vt,
        is_array: false,
        is_matrix: false,
    })
}

fn strip_generic<'a>(s: &'a str, container: &str) -> Option<&'a str> {
    let rest = s.strip_prefix(container)?.trim();
    rest.strip_prefix('[')?.strip_suffix(']').map(str::trim)
}

fn split_header_colon(text: &str, line_no: usize) -> Result<(&str, &str), String> {
    let mut depth = 0i32;
    let mut in_quote: Option<char> = None;
    let mut escaped = false;
    let mut last_top_colon = None;
    let bytes = text.as_bytes();
    let mut i = 0usize;
    // Track `->` return annotation or `:` inside parens (handled by depth > 0).
    // The block-terminating `:` is the last top-level `:` on the header line (unless inline suite has another, so take the first top-level `:`!).
    while i < bytes.len() {
        let ch = text[i..].chars().next().unwrap();
        let ch_len = ch.len_utf8();
        if let Some(q) = in_quote {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == q {
                in_quote = None;
            }
        } else {
            match ch {
                '\'' | '"' => in_quote = Some(ch),
                '(' | '[' | '{' => depth += 1,
                ')' | ']' | '}' => depth -= 1,
                ':' if depth == 0 => {
                    last_top_colon = Some(i);
                    break;
                }
                _ => {}
            }
        }
        i += ch_len;
    }
    let Some(pos) = last_top_colon else {
        return Err(format!(
            "Riga {line_no}: manca ':' alla fine dell'intestazione."
        ));
    };
    Ok((&text[..pos], &text[pos + 1..]))
}

fn split_for_in(header: &str) -> Option<(&str, &str)> {
    let mut depth = 0i32;
    let mut in_quote: Option<char> = None;
    let mut escaped = false;
    let chars: Vec<(usize, char)> = header.char_indices().collect();
    for idx in 0..chars.len() {
        let (byte_pos, ch) = chars[idx];
        if let Some(q) = in_quote {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == q {
                in_quote = None;
            }
            continue;
        }
        match ch {
            '\'' | '"' => in_quote = Some(ch),
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            'i' if depth == 0 => {
                let prev_ok = idx == 0 || chars[idx - 1].1.is_whitespace();
                let next_is_n = chars.get(idx + 1).is_some_and(|&(_, c)| c == 'n');
                let after_ok = chars
                    .get(idx + 2)
                    .is_some_and(|&(_, c)| c.is_whitespace() || c == '(');
                if prev_ok && next_is_n && after_ok {
                    return Some((&header[..byte_pos], &header[byte_pos + 2..]));
                }
            }
            _ => {}
        }
    }
    None
}

fn split_top_level(s: &str, delim: char) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut depth = 0i32;
    let mut in_quote: Option<char> = None;
    let mut escaped = false;
    let mut start = 0usize;
    for (i, ch) in s.char_indices() {
        if let Some(q) = in_quote {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == q {
                in_quote = None;
            }
            continue;
        }
        match ch {
            '\'' | '"' => in_quote = Some(ch),
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            c if c == delim && depth == 0 => {
                parts.push(&s[start..i]);
                start = i + ch.len_utf8();
            }
            _ => {}
        }
    }
    parts.push(&s[start..]);
    parts
}

fn split_top_level_once(s: &str, delim: char) -> Option<(&str, &str)> {
    let mut depth = 0i32;
    let mut in_quote: Option<char> = None;
    let mut escaped = false;
    for (i, ch) in s.char_indices() {
        if let Some(q) = in_quote {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == q {
                in_quote = None;
            }
            continue;
        }
        match ch {
            '\'' | '"' => in_quote = Some(ch),
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            c if c == delim && depth == 0 => {
                return Some((&s[..i], &s[i + ch.len_utf8()..]));
            }
            _ => {}
        }
    }
    None
}

fn split_top_level_aug_assign(s: &str) -> Option<(&str, AugOp, &str)> {
    let mut depth = 0i32;
    let mut in_quote: Option<char> = None;
    let mut escaped = false;
    let bytes = s.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        let ch = s[i..].chars().next().unwrap();
        let ch_len = ch.len_utf8();
        if let Some(q) = in_quote {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == q {
                in_quote = None;
            }
            i += ch_len;
            continue;
        }
        match ch {
            '\'' | '"' => in_quote = Some(ch),
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            _ if depth == 0 => {
                let rem = &s[i..];
                for (pat, op) in [
                    ("**=", AugOp::Pow),
                    ("//=", AugOp::FloorDiv),
                    ("+=", AugOp::Add),
                    ("-=", AugOp::Sub),
                    ("*=", AugOp::Mul),
                    ("/=", AugOp::Div),
                    ("%=", AugOp::Mod),
                ] {
                    if rem.starts_with(pat) {
                        return Some((&s[..i], op, &s[i + pat.len()..]));
                    }
                }
            }
            _ => {}
        }
        i += ch_len;
    }
    None
}

fn split_top_level_assign(s: &str) -> Option<(&str, &str)> {
    let mut depth = 0i32;
    let mut in_quote: Option<char> = None;
    let mut escaped = false;
    let chars: Vec<(usize, char)> = s.char_indices().collect();
    for idx in 0..chars.len() {
        let (byte_pos, ch) = chars[idx];
        if let Some(q) = in_quote {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == q {
                in_quote = None;
            }
            continue;
        }
        match ch {
            '\'' | '"' => in_quote = Some(ch),
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            '=' if depth == 0 => {
                let prev = idx.checked_sub(1).map(|p| chars[p].1);
                let next = chars.get(idx + 1).map(|&(_, c)| c);
                if next == Some('=')
                    || matches!(
                        prev,
                        Some('=' | '!' | '<' | '>' | '+' | '-' | '*' | '/' | '%')
                    )
                {
                    continue;
                }
                return Some((&s[..byte_pos], &s[byte_pos + 1..]));
            }
            _ => {}
        }
    }
    None
}

// =============================================================================
// 4. Semantic Analysis, Type Inference & Lowering to FlowgoCraft Program
// =============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct VarInfo {
    var_type: VarType,
    is_array: bool,
    is_matrix: bool,
    explicit_type: bool,
}

impl VarInfo {
    fn scalar(vt: VarType, explicit: bool) -> Self {
        Self {
            var_type: vt,
            is_array: false,
            is_matrix: false,
            explicit_type: explicit,
        }
    }
}

#[derive(Clone, Debug)]
struct FuncSig {
    name: String,
    params: Vec<Parameter>,
    return_type: Option<VarType>,
    return_var: String,
}

struct Lowerer {
    program: Program,
    /// Import aliases: local name -> canonical module/symbol (e.g. "m" -> "math", "sqrt" -> "math.sqrt")
    imports: HashMap<String, String>,
    /// Function signatures keyed by lowercase name
    func_sigs: HashMap<String, FuncSig>,
    /// Variables declared so far in the current function (lowercase -> VarInfo)
    vars: HashMap<String, VarInfo>,
    /// Pre-inferred types for variables in the current function (lowercase -> VarInfo)
    inferred_vars: HashMap<String, VarInfo>,
    /// Scalar declarations hoisted from nested blocks so they execute once before the enclosing block
    hoisted_decls: Vec<Statement>,
    /// Nesting depth inside `if`/`while`/`for` blocks (0 = top-level of function)
    block_depth: usize,
    /// Counter for unique synthetic variable names (`_i`, `_r`, `_c`, `_tmp`, etc.)
    tmp_counter: usize,
    /// Optional rename map when Python defines `def main():` alongside top-level code
    renamed_main: Option<String>,
}

struct FuncDefRecord {
    name: String,
    params: Vec<PyParam>,
    return_ann: Option<Option<VarType>>,
    body: Vec<PyStmt>,
}

impl Lowerer {
    fn new() -> Self {
        Self {
            program: Program::new(),
            imports: HashMap::new(),
            func_sigs: HashMap::new(),
            vars: HashMap::new(),
            inferred_vars: HashMap::new(),
            hoisted_decls: Vec::new(),
            block_depth: 0,
            tmp_counter: 0,
            renamed_main: None,
        }
    }

    fn lower_program(&mut self, top_stmts: Vec<PyStmt>) -> Result<Program, String> {
        let mut func_defs: Vec<FuncDefRecord> = Vec::new();
        let mut main_stmts: Vec<PyStmt> = Vec::new();

        for stmt in top_stmts {
            match stmt {
                PyStmt::Import { aliases } => {
                    for (local, target) in aliases {
                        self.imports.insert(local, target);
                    }
                }
                PyStmt::FuncDef {
                    name,
                    params,
                    return_ann,
                    body,
                } => {
                    func_defs.push(FuncDefRecord {
                        name,
                        params,
                        return_ann,
                        body,
                    });
                }
                PyStmt::If {
                    ref cond,
                    ref then_body,
                    ref elifs,
                    ref else_body,
                } if is_name_main_guard(cond) && elifs.is_empty() && else_body.is_empty() => {
                    for inner in then_body.clone() {
                        match inner {
                            PyStmt::Import { aliases } => {
                                for (local, target) in aliases {
                                    self.imports.insert(local, target);
                                }
                            }
                            other => main_stmts.push(other),
                        }
                    }
                }
                PyStmt::ExprStmt(PyExpr::Str(_)) | PyStmt::Pass => {
                    // Skip module docstring / top-level pass
                }
                other => main_stmts.push(other),
            }
        }

        // Handle Python `def main():` cleanly so it doesn't collide with Flowgorithm's `Main`
        if let Some(main_def_idx) = func_defs
            .iter()
            .position(|f| f.name.eq_ignore_ascii_case("main") && f.params.is_empty())
        {
            let only_calls_main = main_stmts.is_empty()
                || (main_stmts.len() == 1
                    && matches!(
                        &main_stmts[0],
                        PyStmt::ExprStmt(PyExpr::Call { func, args, kwargs })
                            if args.is_empty()
                                && kwargs.is_empty()
                                && matches!(func.as_ref(), PyExpr::Var(v) if v.eq_ignore_ascii_case("main"))
                    ));
            if only_calls_main {
                let rec = func_defs.remove(main_def_idx);
                main_stmts = rec.body;
            } else {
                let alias = "py_main".to_string();
                func_defs[main_def_idx].name = alias.clone();
                self.renamed_main = Some(alias);
            }
        }

        if main_stmts.is_empty() && func_defs.is_empty() {
            return Err("Nessuna istruzione eseguibile trovata nel file Python.".into());
        }

        // Pass 1: Pre-infer Main variables so call sites can inform user function parameter types
        let main_var_types = self.pre_infer_vars(&main_stmts, &HashMap::new());

        // Pass 2: Build FuncSigs for all user-defined functions (params + return type)
        for rec in &func_defs {
            let sig = self.infer_func_sig(
                &rec.name,
                &rec.params,
                rec.return_ann,
                &rec.body,
                &main_stmts,
                &main_var_types,
            );
            self.func_sigs.insert(rec.name.to_ascii_lowercase(), sig);
        }
        // Second quick pass for functions calling each other / recursive return type refinement
        for rec in &func_defs {
            let sig = self.infer_func_sig(
                &rec.name,
                &rec.params,
                rec.return_ann,
                &rec.body,
                &main_stmts,
                &main_var_types,
            );
            self.func_sigs.insert(rec.name.to_ascii_lowercase(), sig);
        }

        // Pass 3: Lower Main (index 0)
        self.program.functions.clear();
        self.vars.clear();
        self.inferred_vars = self.pre_infer_vars(&main_stmts, &HashMap::new());
        self.hoisted_decls.clear();
        self.block_depth = 0;
        let (main_body, _) = self.lower_stmts(&main_stmts, true, "")?;
        self.program.functions.push(Function {
            name: "Main".into(),
            params: Vec::new(),
            return_type: None,
            return_var: String::new(),
            body: main_body,
        });

        // Pass 4: Lower each user-defined function
        for rec in func_defs {
            let sig = self
                .func_sigs
                .get(&rec.name.to_ascii_lowercase())
                .cloned()
                .unwrap();
            self.vars.clear();
            let mut seed_vars = HashMap::new();
            for p in &sig.params {
                let info = VarInfo {
                    var_type: p.var_type,
                    is_array: p.is_array,
                    is_matrix: p.is_matrix,
                    explicit_type: true,
                };
                self.vars.insert(p.name.to_ascii_lowercase(), info);
                seed_vars.insert(p.name.to_ascii_lowercase(), info);
            }
            self.inferred_vars = self.pre_infer_vars(&rec.body, &seed_vars);
            self.hoisted_decls.clear();
            self.block_depth = 0;

            let (fn_body, _) = self.lower_stmts(&rec.body, false, &sig.return_var)?;
            self.program.functions.push(Function {
                name: sig.name,
                params: sig.params,
                return_type: sig.return_type,
                return_var: sig.return_var,
                body: fn_body,
            });
        }

        Ok(std::mem::replace(&mut self.program, Program::new()))
    }

    fn infer_func_sig(
        &self,
        name: &str,
        params: &[PyParam],
        return_ann: Option<Option<VarType>>,
        body: &[PyStmt],
        main_stmts: &[PyStmt],
        main_vars: &HashMap<String, VarInfo>,
    ) -> FuncSig {
        // Collect parameter usage hints from function body
        let mut param_infos: Vec<VarInfo> = params
            .iter()
            .map(|p| {
                if let Some(ann) = &p.ann {
                    VarInfo {
                        var_type: ann.var_type,
                        is_array: ann.is_array,
                        is_matrix: ann.is_matrix,
                        explicit_type: true,
                    }
                } else {
                    VarInfo::scalar(VarType::Integer, false)
                }
            })
            .collect();

        // Check call sites in main_stmts for argument types
        let mut call_args_samples: Vec<Vec<VarInfo>> = Vec::new();
        collect_call_arg_types(
            main_stmts,
            name,
            main_vars,
            &self.func_sigs,
            &self.imports,
            &mut call_args_samples,
        );

        for (idx, p) in params.iter().enumerate() {
            if param_infos[idx].explicit_type {
                continue;
            }
            // Prefer call-site evidence if available
            if let Some(sample) = call_args_samples.iter().find_map(|s| s.get(idx)) {
                param_infos[idx] = *sample;
            }
            // Inspect body usage (matrix indexing, array indexing, float/string/bool ops)
            let usage = infer_param_usage_in_stmts(&p.name, body);
            if usage.is_matrix {
                param_infos[idx].is_array = true;
                param_infos[idx].is_matrix = true;
            } else if usage.is_array {
                param_infos[idx].is_array = true;
            }
            if let Some(vt) = usage.var_type {
                if param_infos[idx].var_type == VarType::Integer {
                    param_infos[idx].var_type = vt;
                }
            }
        }

        let fg_params: Vec<Parameter> = params
            .iter()
            .zip(param_infos.iter())
            .map(|(p, info)| Parameter {
                name: p.name.clone(),
                var_type: info.var_type,
                is_array: info.is_array,
                is_matrix: info.is_matrix,
            })
            .collect();

        let mut seed_vars = HashMap::new();
        for p in &fg_params {
            seed_vars.insert(
                p.name.to_ascii_lowercase(),
                VarInfo {
                    var_type: p.var_type,
                    is_array: p.is_array,
                    is_matrix: p.is_matrix,
                    explicit_type: true,
                },
            );
        }
        let local_vars = self.pre_infer_vars(body, &seed_vars);

        let return_type = match return_ann {
            Some(explicit) => explicit,
            None => {
                let mut ret_exprs = Vec::new();
                collect_return_exprs(body, &mut ret_exprs);
                if ret_exprs.is_empty() {
                    None
                } else {
                    // Prefer non-self-recursive return expressions (e.g., base case `return 1`)
                    let mut chosen: Option<VarType> = None;
                    for re in &ret_exprs {
                        if !expr_calls_func(re, name) {
                            let vt =
                                infer_expr_type(re, &local_vars, &self.func_sigs, &self.imports);
                            chosen = Some(merge_var_type(chosen, vt));
                        }
                    }
                    if chosen.is_none() {
                        for re in &ret_exprs {
                            let vt =
                                infer_expr_type(re, &local_vars, &self.func_sigs, &self.imports);
                            chosen = Some(merge_var_type(chosen, vt));
                        }
                    }
                    Some(chosen.unwrap_or(VarType::Integer))
                }
            }
        };

        let return_var = if return_type.is_some() {
            pick_return_var_name(&local_vars, params)
        } else {
            String::new()
        };

        FuncSig {
            name: name.to_string(),
            params: fg_params,
            return_type,
            return_var,
        }
    }

    fn pre_infer_vars(
        &self,
        stmts: &[PyStmt],
        seed: &HashMap<String, VarInfo>,
    ) -> HashMap<String, VarInfo> {
        let mut map = seed.clone();
        // Run two passes so forward-propagated assignments stabilize
        for _ in 0..2 {
            self.scan_vars_in_stmts(stmts, &mut map);
        }
        map
    }

    fn scan_vars_in_stmts(&self, stmts: &[PyStmt], map: &mut HashMap<String, VarInfo>) {
        for stmt in stmts {
            match stmt {
                PyStmt::Assign {
                    targets,
                    ann,
                    value,
                } => {
                    if targets.len() == 1 {
                        if let PyExpr::Var(name) = &targets[0] {
                            let key = name.to_ascii_lowercase();
                            if let Some(a) = ann {
                                map.insert(
                                    key,
                                    VarInfo {
                                        var_type: a.var_type,
                                        is_array: a.is_array,
                                        is_matrix: a.is_matrix,
                                        explicit_type: true,
                                    },
                                );
                            } else {
                                let info =
                                    infer_rhs_var_info(value, map, &self.func_sigs, &self.imports);
                                update_var_map(map, &key, info);
                            }
                        } else if let PyExpr::Index { target, .. } = &targets[0] {
                            // Element assignment `a[i] = 3.14` or `m[i][j] = 3.14` can promote element type
                            if let Some((base, depth)) = extract_indexed_base(target) {
                                let key = base.to_ascii_lowercase();
                                let vt =
                                    infer_expr_type(value, map, &self.func_sigs, &self.imports);
                                if let Some(entry) = map.get_mut(&key) {
                                    if !entry.explicit_type
                                        && entry.var_type == VarType::Integer
                                        && vt == VarType::Real
                                    {
                                        entry.var_type = VarType::Real;
                                    }
                                    if depth >= 1 {
                                        entry.is_array = true;
                                        entry.is_matrix = true;
                                    }
                                }
                            }
                        }
                    } else if let PyExpr::Tuple(vals) = value {
                        for (t, v) in targets.iter().zip(vals.iter()) {
                            if let PyExpr::Var(name) = t {
                                let key = name.to_ascii_lowercase();
                                let info =
                                    infer_rhs_var_info(v, map, &self.func_sigs, &self.imports);
                                update_var_map(map, &key, info);
                            }
                        }
                    }
                }
                PyStmt::AugAssign {
                    target: PyExpr::Var(name),
                    op,
                    value,
                } => {
                    let key = name.to_ascii_lowercase();
                    let rhs_t = infer_expr_type(value, map, &self.func_sigs, &self.imports);
                    let res_t = match op {
                        AugOp::Div => VarType::Real,
                        AugOp::FloorDiv | AugOp::Mod => VarType::Integer,
                        _ => rhs_t,
                    };
                    update_var_map(map, &key, VarInfo::scalar(res_t, false));
                }
                PyStmt::For { var, iter, body } => {
                    let key = var.to_ascii_lowercase();
                    let loop_vt = if is_range_call(iter).is_some() {
                        VarType::Integer
                    } else if let PyExpr::Var(iter_name) = iter {
                        map.get(&iter_name.to_ascii_lowercase())
                            .map(|v| {
                                if v.is_array {
                                    v.var_type
                                } else {
                                    VarType::String
                                }
                            })
                            .unwrap_or(VarType::Integer)
                    } else {
                        VarType::Integer
                    };
                    update_var_map(map, &key, VarInfo::scalar(loop_vt, false));
                    self.scan_vars_in_stmts(body, map);
                }
                PyStmt::If {
                    then_body,
                    elifs,
                    else_body,
                    ..
                } => {
                    self.scan_vars_in_stmts(then_body, map);
                    for (_, eb) in elifs {
                        self.scan_vars_in_stmts(eb, map);
                    }
                    self.scan_vars_in_stmts(else_body, map);
                }
                PyStmt::While { body, .. } => {
                    self.scan_vars_in_stmts(body, map);
                }
                _ => {}
            }
        }
    }

    fn alloc_tmp_name(&mut self, prefix: &str) -> String {
        if !self.vars.contains_key(&prefix.to_ascii_lowercase())
            && !self
                .inferred_vars
                .contains_key(&prefix.to_ascii_lowercase())
        {
            return prefix.to_string();
        }
        loop {
            self.tmp_counter += 1;
            let cand = format!("{prefix}{}", self.tmp_counter);
            if !self.vars.contains_key(&cand.to_ascii_lowercase())
                && !self.inferred_vars.contains_key(&cand.to_ascii_lowercase())
            {
                return cand;
            }
        }
    }

    fn ensure_scalar_declared(
        &mut self,
        name: &str,
        fallback_type: VarType,
        out: &mut Vec<Statement>,
    ) {
        let key = name.to_ascii_lowercase();
        if self.vars.contains_key(&key) {
            return;
        }
        let vt = self
            .inferred_vars
            .get(&key)
            .map(|v| v.var_type)
            .unwrap_or(fallback_type);
        let info = VarInfo::scalar(vt, false);
        self.vars.insert(key, info);
        let id = self.program.alloc_id();
        let decl = Statement::new(
            id,
            StmtKind::Declare {
                names: vec![name.to_string()],
                var_type: vt,
                is_array: false,
                array_size: String::new(),
                array_cols: String::new(),
            },
        );
        if self.block_depth > 0 {
            self.hoisted_decls.push(decl);
        } else {
            out.push(decl);
        }
    }

    /// Lowers a slice of Python statements into FlowgoCraft statements.
    /// Returns `(statements, always_returns)`.
    fn lower_stmts(
        &mut self,
        stmts: &[PyStmt],
        is_main: bool,
        ret_var: &str,
    ) -> Result<(Vec<Statement>, bool), String> {
        let mut out = Vec::new();
        let mut idx = 0usize;

        while idx < stmts.len() {
            let stmt = &stmts[idx];
            match stmt {
                PyStmt::Import { aliases } => {
                    for (local, target) in aliases {
                        self.imports.insert(local.clone(), target.clone());
                    }
                    idx += 1;
                }
                PyStmt::Pass | PyStmt::Break => {
                    idx += 1;
                }
                PyStmt::FuncDef { .. } => {
                    // Nested def not supported in Flowgorithm; skip cleanly
                    idx += 1;
                }
                PyStmt::Return(expr_opt) => {
                    if !is_main && !ret_var.is_empty() {
                        if let Some(expr) = expr_opt {
                            let rhs = self.emit_expr(expr);
                            let id = self.program.alloc_id();
                            out.push(Statement::new(
                                id,
                                StmtKind::Assign {
                                    variable: ret_var.to_string(),
                                    expression: rhs,
                                },
                            ));
                        }
                    }
                    return Ok((out, true));
                }
                PyStmt::If {
                    cond,
                    then_body,
                    elifs,
                    else_body,
                } => {
                    let rest = &stmts[idx + 1..];
                    let (if_stmts, always_ret, consumed_rest) = self.lower_if_chain(
                        cond, then_body, elifs, else_body, rest, is_main, ret_var,
                    )?;
                    self.flush_hoisted_if_top(&mut out);
                    out.extend(if_stmts);
                    if consumed_rest {
                        return Ok((out, always_ret));
                    }
                    if always_ret {
                        return Ok((out, true));
                    }
                    idx += 1;
                }
                PyStmt::While { cond, body } => {
                    let mut stmts_for_loop = self.lower_while(cond, body, is_main, ret_var)?;
                    self.flush_hoisted_if_top(&mut out);
                    out.append(&mut stmts_for_loop);
                    idx += 1;
                }
                PyStmt::For { var, iter, body } => {
                    let mut stmts_for_loop = self.lower_for(var, iter, body, is_main, ret_var)?;
                    self.flush_hoisted_if_top(&mut out);
                    out.append(&mut stmts_for_loop);
                    idx += 1;
                }
                PyStmt::Assign {
                    targets,
                    ann,
                    value,
                } => {
                    let mut lowered = self.lower_assign(targets, ann.as_ref(), value)?;
                    self.flush_hoisted_if_top(&mut out);
                    out.append(&mut lowered);
                    idx += 1;
                }
                PyStmt::AugAssign { target, op, value } => {
                    let mut lowered = self.lower_aug_assign(target, *op, value)?;
                    self.flush_hoisted_if_top(&mut out);
                    out.append(&mut lowered);
                    idx += 1;
                }
                PyStmt::ExprStmt(expr) => {
                    let mut lowered = self.lower_expr_stmt(expr)?;
                    self.flush_hoisted_if_top(&mut out);
                    out.append(&mut lowered);
                    idx += 1;
                }
            }
        }

        Ok((out, false))
    }

    fn flush_hoisted_if_top(&mut self, out: &mut Vec<Statement>) {
        if self.block_depth == 0 && !self.hoisted_decls.is_empty() {
            out.append(&mut self.hoisted_decls);
        }
    }

    /// Lowers an `if / elif* / else?` chain, restructuring early `return`s so Flowgorithm
    /// executes the trailing statements only along non-returning branches.
    /// Returns `(stmts, always_returns, consumed_rest)`.
    #[allow(clippy::too_many_arguments)]
    fn lower_if_chain(
        &mut self,
        cond: &PyExpr,
        then_body: &[PyStmt],
        elifs: &[(PyExpr, Vec<PyStmt>)],
        else_body: &[PyStmt],
        rest: &[PyStmt],
        is_main: bool,
        ret_var: &str,
    ) -> Result<(Vec<Statement>, bool, bool), String> {
        let cond_str = self.emit_expr(cond);
        self.block_depth += 1;
        let (mut true_branch, true_ret) = self.lower_stmts(then_body, is_main, ret_var)?;
        self.block_depth -= 1;

        if !elifs.is_empty() {
            let (next_cond, next_body) = &elifs[0];
            self.block_depth += 1;
            let (mut false_branch, false_ret, consumed_rest) = self.lower_if_chain(
                next_cond,
                next_body,
                &elifs[1..],
                else_body,
                rest,
                is_main,
                ret_var,
            )?;
            self.block_depth -= 1;

            if consumed_rest {
                let final_true_ret = if !true_ret && !rest.is_empty() {
                    self.block_depth += 1;
                    let (mut rest_stmts, rest_ret) = self.lower_stmts(rest, is_main, ret_var)?;
                    self.block_depth -= 1;
                    true_branch.append(&mut rest_stmts);
                    rest_ret
                } else {
                    true_ret
                };
                let id = self.program.alloc_id();
                return Ok((
                    vec![Statement::new(
                        id,
                        StmtKind::If {
                            condition: cond_str,
                            true_branch,
                            false_branch,
                        },
                    )],
                    final_true_ret && false_ret,
                    true,
                ));
            }
            if true_ret && !false_ret && !rest.is_empty() {
                self.block_depth += 1;
                let (mut rest_stmts, rest_ret) = self.lower_stmts(rest, is_main, ret_var)?;
                self.block_depth -= 1;
                false_branch.append(&mut rest_stmts);
                let id = self.program.alloc_id();
                return Ok((
                    vec![Statement::new(
                        id,
                        StmtKind::If {
                            condition: cond_str,
                            true_branch,
                            false_branch,
                        },
                    )],
                    rest_ret,
                    true,
                ));
            }
            if !true_ret && false_ret && !rest.is_empty() {
                self.block_depth += 1;
                let (mut rest_stmts, rest_ret) = self.lower_stmts(rest, is_main, ret_var)?;
                self.block_depth -= 1;
                true_branch.append(&mut rest_stmts);
                let id = self.program.alloc_id();
                return Ok((
                    vec![Statement::new(
                        id,
                        StmtKind::If {
                            condition: cond_str,
                            true_branch,
                            false_branch,
                        },
                    )],
                    rest_ret,
                    true,
                ));
            }
            let id = self.program.alloc_id();
            return Ok((
                vec![Statement::new(
                    id,
                    StmtKind::If {
                        condition: cond_str,
                        true_branch,
                        false_branch,
                    },
                )],
                true_ret && false_ret,
                false,
            ));
        }

        // Base case: no more `elif`s
        if else_body.is_empty() {
            if true_ret && !rest.is_empty() {
                self.block_depth += 1;
                let (false_branch, rest_ret) = self.lower_stmts(rest, is_main, ret_var)?;
                self.block_depth -= 1;
                let id = self.program.alloc_id();
                return Ok((
                    vec![Statement::new(
                        id,
                        StmtKind::If {
                            condition: cond_str,
                            true_branch,
                            false_branch,
                        },
                    )],
                    rest_ret,
                    true,
                ));
            }
            let id = self.program.alloc_id();
            return Ok((
                vec![Statement::new(
                    id,
                    StmtKind::If {
                        condition: cond_str,
                        true_branch,
                        false_branch: Vec::new(),
                    },
                )],
                false,
                false,
            ));
        }

        self.block_depth += 1;
        let (mut false_branch, false_ret) = self.lower_stmts(else_body, is_main, ret_var)?;
        self.block_depth -= 1;

        if true_ret && !false_ret && !rest.is_empty() {
            self.block_depth += 1;
            let (mut rest_stmts, rest_ret) = self.lower_stmts(rest, is_main, ret_var)?;
            self.block_depth -= 1;
            false_branch.append(&mut rest_stmts);
            let id = self.program.alloc_id();
            return Ok((
                vec![Statement::new(
                    id,
                    StmtKind::If {
                        condition: cond_str,
                        true_branch,
                        false_branch,
                    },
                )],
                rest_ret,
                true,
            ));
        }
        if !true_ret && false_ret && !rest.is_empty() {
            self.block_depth += 1;
            let (mut rest_stmts, rest_ret) = self.lower_stmts(rest, is_main, ret_var)?;
            self.block_depth -= 1;
            true_branch.append(&mut rest_stmts);
            let id = self.program.alloc_id();
            return Ok((
                vec![Statement::new(
                    id,
                    StmtKind::If {
                        condition: cond_str,
                        true_branch,
                        false_branch,
                    },
                )],
                rest_ret,
                true,
            ));
        }

        let id = self.program.alloc_id();
        Ok((
            vec![Statement::new(
                id,
                StmtKind::If {
                    condition: cond_str,
                    true_branch,
                    false_branch,
                },
            )],
            true_ret && false_ret,
            false,
        ))
    }

    fn lower_while(
        &mut self,
        cond: &PyExpr,
        body: &[PyStmt],
        is_main: bool,
        ret_var: &str,
    ) -> Result<Vec<Statement>, String> {
        // Recognize FlowgoCraft do-while idiom: `while True: ... if not (cond): break`
        if matches!(cond, PyExpr::Bool(true)) {
            if let Some(PyStmt::If {
                cond: break_cond,
                then_body,
                elifs,
                else_body,
            }) = body.last()
            {
                if elifs.is_empty()
                    && else_body.is_empty()
                    && then_body.len() == 1
                    && matches!(then_body[0], PyStmt::Break)
                {
                    let do_cond = match break_cond {
                        PyExpr::Unary {
                            op: UnaryOp::Not,
                            expr,
                        } => self.emit_expr(expr),
                        other => self.emit_expr(&PyExpr::Unary {
                            op: UnaryOp::Not,
                            expr: Box::new(other.clone()),
                        }),
                    };
                    self.block_depth += 1;
                    let (do_body, _) =
                        self.lower_stmts(&body[..body.len() - 1], is_main, ret_var)?;
                    self.block_depth -= 1;
                    let id = self.program.alloc_id();
                    return Ok(vec![Statement::new(
                        id,
                        StmtKind::Do {
                            condition: do_cond,
                            body: do_body,
                        },
                    )]);
                }
            }
        }

        let cond_str = self.emit_expr(cond);
        self.block_depth += 1;
        let (while_body, _) = self.lower_stmts(body, is_main, ret_var)?;
        self.block_depth -= 1;
        let id = self.program.alloc_id();
        Ok(vec![Statement::new(
            id,
            StmtKind::While {
                condition: cond_str,
                body: while_body,
            },
        )])
    }

    fn lower_for(
        &mut self,
        var: &str,
        iter: &PyExpr,
        body: &[PyStmt],
        is_main: bool,
        ret_var: &str,
    ) -> Result<Vec<Statement>, String> {
        let mut out = Vec::new();

        if let Some(range_args) = is_range_call(iter) {
            self.ensure_scalar_declared(var, VarType::Integer, &mut out);
            let (start_expr, end_expr, direction, step_expr) = match range_args.len() {
                1 => (
                    PyExpr::Int(0),
                    simplify_add_offset(&range_args[0], -1),
                    ForDirection::Increasing,
                    PyExpr::Int(1),
                ),
                2 => (
                    range_args[0].clone(),
                    simplify_add_offset(&range_args[1], -1),
                    ForDirection::Increasing,
                    PyExpr::Int(1),
                ),
                3 => {
                    let step = &range_args[2];
                    if let Some(pos_step) = extract_negative_step(step) {
                        (
                            range_args[0].clone(),
                            simplify_add_offset(&range_args[1], 1),
                            ForDirection::Decreasing,
                            pos_step,
                        )
                    } else {
                        (
                            range_args[0].clone(),
                            simplify_add_offset(&range_args[1], -1),
                            ForDirection::Increasing,
                            step.clone(),
                        )
                    }
                }
                _ => {
                    return Err("range() accetta da 1 a 3 argomenti.".into());
                }
            };

            let start = self.emit_expr(&start_expr);
            let end = self.emit_expr(&end_expr);
            let step = self.emit_expr(&step_expr);

            self.block_depth += 1;
            let (for_body, _) = self.lower_stmts(body, is_main, ret_var)?;
            self.block_depth -= 1;

            let id = self.program.alloc_id();
            out.push(Statement::new(
                id,
                StmtKind::For {
                    variable: var.to_string(),
                    start,
                    end,
                    direction,
                    step,
                    body: for_body,
                },
            ));
            return Ok(out);
        }

        // Iterating over a 1D array or string: `for x in arr:` / `for ch in s:`
        if let PyExpr::Var(iter_name) = iter {
            let key = iter_name.to_ascii_lowercase();
            let iter_info = self
                .vars
                .get(&key)
                .or_else(|| self.inferred_vars.get(&key))
                .copied();
            let (is_str, elem_vt) = match iter_info {
                Some(info) if info.is_array => (false, info.var_type),
                Some(info) if info.var_type == VarType::String => (true, VarType::String),
                _ => (false, VarType::Integer),
            };
            let idx_var = self.alloc_tmp_name("_idx");
            self.ensure_scalar_declared(&idx_var, VarType::Integer, &mut out);
            self.ensure_scalar_declared(var, elem_vt, &mut out);

            let end_expr = if is_str {
                format!("Len({iter_name}) - 1")
            } else {
                format!("Size({iter_name}) - 1")
            };
            let fetch_expr = if is_str {
                format!("Char({iter_name}, {idx_var})")
            } else {
                format!("{iter_name}[{idx_var}]")
            };

            self.block_depth += 1;
            let mut for_body = vec![Statement::new(
                self.program.alloc_id(),
                StmtKind::Assign {
                    variable: var.to_string(),
                    expression: fetch_expr,
                },
            )];
            let (mut inner_body, _) = self.lower_stmts(body, is_main, ret_var)?;
            self.block_depth -= 1;
            for_body.append(&mut inner_body);

            let id = self.program.alloc_id();
            out.push(Statement::new(
                id,
                StmtKind::For {
                    variable: idx_var,
                    start: "0".into(),
                    end: end_expr,
                    direction: ForDirection::Increasing,
                    step: "1".into(),
                    body: for_body,
                },
            ));
            return Ok(out);
        }

        Err("Il ciclo 'for' supporta `range(...)` o iterazione su array/stringa.".into())
    }

    fn lower_assign(
        &mut self,
        targets: &[PyExpr],
        ann: Option<&PyTypeAnn>,
        value: &PyExpr,
    ) -> Result<Vec<Statement>, String> {
        // 1. Multiple / tuple assignment: `a, b = b, a` or `x, y = 1, 2`
        if targets.len() > 1 {
            return self.lower_tuple_assign(targets, value);
        }

        let target = &targets[0];

        // 2. Standalone type annotation (`x: int` represented with value None and ann present)
        if matches!(value, PyExpr::None) {
            if let Some(a) = ann {
                if let PyExpr::Var(name) = target {
                    let mut out = Vec::new();
                    self.ensure_scalar_declared(name, a.var_type, &mut out);
                    return Ok(out);
                }
                return Ok(Vec::new());
            }
        }

        // 3. Input patterns: `x = input(...)`, `x = int(input(...))`, `x = float(input(...))`, `a[i] = int(input(...))`
        if let Some((input_vt, prompt_opt)) = extract_input_call(value) {
            let mut out = Vec::new();
            let final_vt = ann.map(|a| a.var_type).unwrap_or(input_vt);
            if let PyExpr::Var(name) = target {
                self.ensure_scalar_declared(name, final_vt, &mut out);
            }
            if let Some(prompt_expr) = prompt_opt {
                if !is_empty_str_literal(prompt_expr) {
                    let id = self.program.alloc_id();
                    out.push(Statement::new(
                        id,
                        StmtKind::Output {
                            expression: self.emit_expr(prompt_expr),
                            newline: true,
                        },
                    ));
                }
            }
            let target_str = self.emit_target(target)?;
            let id = self.program.alloc_id();
            out.push(Statement::new(
                id,
                StmtKind::Input {
                    variable: target_str,
                },
            ));
            return Ok(out);
        }

        // 4. Conditional ternary assignment: `x = a if cond else b`
        if let PyExpr::Ternary {
            cond,
            then_expr,
            else_expr,
        } = value
        {
            let mut out = Vec::new();
            if let PyExpr::Var(name) = target {
                let vt = ann.map(|a| a.var_type).unwrap_or_else(|| {
                    infer_expr_type(then_expr, &self.vars, &self.func_sigs, &self.imports)
                });
                self.ensure_scalar_declared(name, vt, &mut out);
            }
            let t_str = self.emit_target(target)?;
            let cond_str = self.emit_expr(cond);
            let then_str = self.emit_expr(then_expr);
            let else_str = self.emit_expr(else_expr);
            let id_then = self.program.alloc_id();
            let id_else = self.program.alloc_id();
            let id_if = self.program.alloc_id();
            out.push(Statement::new(
                id_if,
                StmtKind::If {
                    condition: cond_str,
                    true_branch: vec![Statement::new(
                        id_then,
                        StmtKind::Assign {
                            variable: t_str.clone(),
                            expression: then_str,
                        },
                    )],
                    false_branch: vec![Statement::new(
                        id_else,
                        StmtKind::Assign {
                            variable: t_str,
                            expression: else_str,
                        },
                    )],
                },
            ));
            return Ok(out);
        }

        // 5. Array & 2D Matrix creation assigned to a variable
        if let PyExpr::Var(name) = target {
            if let Some(stmts) = self.try_lower_array_or_matrix_init(name, ann, value)? {
                return Ok(stmts);
            }
        }

        // 6. Standard scalar or indexed assignment
        let mut out = Vec::new();
        if let PyExpr::Var(name) = target {
            let fallback_vt = ann.map(|a| a.var_type).unwrap_or_else(|| {
                infer_expr_type(value, &self.vars, &self.func_sigs, &self.imports)
            });
            self.ensure_scalar_declared(name, fallback_vt, &mut out);
        }
        let lhs = self.emit_target(target)?;
        let rhs = self.emit_expr(value);
        let id = self.program.alloc_id();
        out.push(Statement::new(
            id,
            StmtKind::Assign {
                variable: lhs,
                expression: rhs,
            },
        ));
        Ok(out)
    }

    fn lower_tuple_assign(
        &mut self,
        targets: &[PyExpr],
        value: &PyExpr,
    ) -> Result<Vec<Statement>, String> {
        let values: Vec<&PyExpr> = match value {
            PyExpr::Tuple(vs) | PyExpr::List(vs) => vs.iter().collect(),
            _ => {
                return Err(
                    "L'assegnazione multipla richiede una tupla di valori a destra di '='.".into(),
                );
            }
        };
        if targets.len() != values.len() {
            return Err(format!(
                "Numero di variabili ({}) diverso dal numero di valori ({}) nell'assegnazione multipla.",
                targets.len(),
                values.len()
            ));
        }

        let mut out = Vec::new();
        let lhs_strs: Vec<String> = targets
            .iter()
            .map(|t| self.emit_target(t))
            .collect::<Result<_, _>>()?;
        let rhs_strs: Vec<String> = values.iter().map(|v| self.emit_expr(v)).collect();

        // Special-case clean 2-way swap: `a, b = b, a` (including `arr[i], arr[j] = arr[j], arr[i]`)
        if targets.len() == 2 && lhs_strs[0] == rhs_strs[1] && lhs_strs[1] == rhs_strs[0] {
            let elem_vt = infer_expr_type(&targets[0], &self.vars, &self.func_sigs, &self.imports);
            let tmp_name = self.pick_swap_temp_name(elem_vt);
            self.ensure_scalar_declared(&tmp_name, elem_vt, &mut out);

            let id1 = self.program.alloc_id();
            let id2 = self.program.alloc_id();
            let id3 = self.program.alloc_id();
            out.push(Statement::new(
                id1,
                StmtKind::Assign {
                    variable: tmp_name.clone(),
                    expression: lhs_strs[0].clone(),
                },
            ));
            out.push(Statement::new(
                id2,
                StmtKind::Assign {
                    variable: lhs_strs[0].clone(),
                    expression: lhs_strs[1].clone(),
                },
            ));
            out.push(Statement::new(
                id3,
                StmtKind::Assign {
                    variable: lhs_strs[1].clone(),
                    expression: tmp_name,
                },
            ));
            return Ok(out);
        }

        // Check if any RHS references any LHS variable (requiring temporary staging)
        let lhs_var_names: HashSet<String> = targets
            .iter()
            .filter_map(|t| extract_root_var_name(t).map(|s| s.to_ascii_lowercase()))
            .collect();
        let needs_temps = values
            .iter()
            .enumerate()
            .any(|(i, v)| i > 0 && expr_references_any(v, &lhs_var_names));

        if !needs_temps {
            for ((t, v), (lhs, rhs)) in targets
                .iter()
                .zip(values.iter())
                .zip(lhs_strs.into_iter().zip(rhs_strs))
            {
                if let PyExpr::Var(name) = t {
                    let vt = infer_expr_type(v, &self.vars, &self.func_sigs, &self.imports);
                    self.ensure_scalar_declared(name, vt, &mut out);
                }
                let id = self.program.alloc_id();
                out.push(Statement::new(
                    id,
                    StmtKind::Assign {
                        variable: lhs,
                        expression: rhs,
                    },
                ));
            }
            return Ok(out);
        }

        // General simultaneous assignment (e.g., `a, b = b, a + b`)
        let mut temp_names = Vec::with_capacity(values.len());
        for (v, rhs) in values.iter().zip(rhs_strs.iter()) {
            let vt = infer_expr_type(v, &self.vars, &self.func_sigs, &self.imports);
            let tmp = self.alloc_tmp_name("_tmp");
            self.ensure_scalar_declared(&tmp, vt, &mut out);
            let id = self.program.alloc_id();
            out.push(Statement::new(
                id,
                StmtKind::Assign {
                    variable: tmp.clone(),
                    expression: rhs.clone(),
                },
            ));
            temp_names.push(tmp);
        }
        for ((t, v), (lhs, tmp)) in targets
            .iter()
            .zip(values.iter())
            .zip(lhs_strs.into_iter().zip(temp_names))
        {
            if let PyExpr::Var(name) = t {
                let vt = infer_expr_type(v, &self.vars, &self.func_sigs, &self.imports);
                self.ensure_scalar_declared(name, vt, &mut out);
            }
            let id = self.program.alloc_id();
            out.push(Statement::new(
                id,
                StmtKind::Assign {
                    variable: lhs,
                    expression: tmp,
                },
            ));
        }

        Ok(out)
    }

    fn pick_swap_temp_name(&mut self, vt: VarType) -> String {
        if let Some(existing) = self.vars.get("temp") {
            if !existing.is_array && !existing.is_matrix && existing.var_type == vt {
                return "temp".to_string();
            }
            return self.alloc_tmp_name("_tmp");
        }
        if !self.inferred_vars.contains_key("temp") {
            return "temp".to_string();
        }
        self.alloc_tmp_name("_tmp")
    }

    fn try_lower_array_or_matrix_init(
        &mut self,
        name: &str,
        ann: Option<&PyTypeAnn>,
        value: &PyExpr,
    ) -> Result<Option<Vec<Statement>>, String> {
        let key = name.to_ascii_lowercase();

        // Case A: 2D Matrix comprehension:
        // `m = [[val] * cols for _ in range(rows)]` or `m = [[val for _ in range(cols)] for _ in range(rows)]`
        if let Some((fill_expr, cols_expr, rows_expr)) = extract_2d_matrix_comp(value) {
            let vt = ann
                .map(|a| a.var_type)
                .or_else(|| {
                    self.inferred_vars
                        .get(&key)
                        .filter(|v| {
                            v.var_type != VarType::Integer || matches!(fill_expr, PyExpr::None)
                        })
                        .map(|v| v.var_type)
                })
                .unwrap_or_else(|| {
                    if matches!(fill_expr, PyExpr::None) {
                        VarType::Integer
                    } else {
                        infer_expr_type(fill_expr, &self.vars, &self.func_sigs, &self.imports)
                    }
                });
            self.vars.insert(
                key,
                VarInfo {
                    var_type: vt,
                    is_array: true,
                    is_matrix: true,
                    explicit_type: ann.is_some(),
                },
            );
            let rows_str = self.emit_expr(rows_expr);
            let cols_str = self.emit_expr(cols_expr);
            let mut out = vec![Statement::new(
                self.program.alloc_id(),
                StmtKind::Declare {
                    names: vec![name.to_string()],
                    var_type: vt,
                    is_array: true,
                    array_size: rows_str,
                    array_cols: cols_str,
                },
            )];
            // Initialize cells when fill value is not `None` (so reading / `+=` before writing works!)
            if !matches!(fill_expr, PyExpr::None) {
                let r_var = self.alloc_tmp_name("_r");
                let c_var = self.alloc_tmp_name("_c");
                self.ensure_scalar_declared(&r_var, VarType::Integer, &mut out);
                self.ensure_scalar_declared(&c_var, VarType::Integer, &mut out);
                let fill_str = self.emit_expr(fill_expr);
                let rows_end = self.emit_expr(&simplify_add_offset(rows_expr, -1));
                let cols_end = self.emit_expr(&simplify_add_offset(cols_expr, -1));
                let assign_id = self.program.alloc_id();
                let inner_for_id = self.program.alloc_id();
                let outer_for_id = self.program.alloc_id();
                out.push(Statement::new(
                    outer_for_id,
                    StmtKind::For {
                        variable: r_var.clone(),
                        start: "0".into(),
                        end: rows_end,
                        direction: ForDirection::Increasing,
                        step: "1".into(),
                        body: vec![Statement::new(
                            inner_for_id,
                            StmtKind::For {
                                variable: c_var.clone(),
                                start: "0".into(),
                                end: cols_end,
                                direction: ForDirection::Increasing,
                                step: "1".into(),
                                body: vec![Statement::new(
                                    assign_id,
                                    StmtKind::Assign {
                                        variable: format!("{name}[{r_var}][{c_var}]"),
                                        expression: fill_str,
                                    },
                                )],
                            },
                        )],
                    },
                ));
            }
            return Ok(Some(out));
        }

        // Case B: 1D Array via `[val] * n` or `n * [val]`
        if let Some((fill_expr, size_expr)) = extract_1d_repeat_list(value) {
            let vt = ann
                .map(|a| a.var_type)
                .or_else(|| {
                    self.inferred_vars
                        .get(&key)
                        .filter(|v| {
                            v.var_type != VarType::Integer || matches!(fill_expr, PyExpr::None)
                        })
                        .map(|v| v.var_type)
                })
                .unwrap_or_else(|| {
                    if matches!(fill_expr, PyExpr::None) {
                        VarType::Integer
                    } else {
                        infer_expr_type(fill_expr, &self.vars, &self.func_sigs, &self.imports)
                    }
                });
            self.vars.insert(
                key,
                VarInfo {
                    var_type: vt,
                    is_array: true,
                    is_matrix: false,
                    explicit_type: ann.is_some(),
                },
            );
            let size_str = self.emit_expr(size_expr);
            let mut out = vec![Statement::new(
                self.program.alloc_id(),
                StmtKind::Declare {
                    names: vec![name.to_string()],
                    var_type: vt,
                    is_array: true,
                    array_size: size_str,
                    array_cols: String::new(),
                },
            )];
            if !matches!(fill_expr, PyExpr::None) {
                let i_var = self.alloc_tmp_name("_i");
                self.ensure_scalar_declared(&i_var, VarType::Integer, &mut out);
                let fill_str = self.emit_expr(fill_expr);
                let end_str = self.emit_expr(&simplify_add_offset(size_expr, -1));
                let assign_id = self.program.alloc_id();
                let for_id = self.program.alloc_id();
                out.push(Statement::new(
                    for_id,
                    StmtKind::For {
                        variable: i_var.clone(),
                        start: "0".into(),
                        end: end_str,
                        direction: ForDirection::Increasing,
                        step: "1".into(),
                        body: vec![Statement::new(
                            assign_id,
                            StmtKind::Assign {
                                variable: format!("{name}[{i_var}]"),
                                expression: fill_str,
                            },
                        )],
                    },
                ));
            }
            return Ok(Some(out));
        }

        // Case C: 1D List comprehension `[expr for i in range(n)]`
        if let PyExpr::ListComp { elem, var, iter } = value {
            if let Some(range_args) = is_range_call(iter) {
                if range_args.len() == 1 {
                    let size_expr = &range_args[0];
                    let vt = ann.map(|a| a.var_type).unwrap_or_else(|| {
                        let mut tmp_map = self.vars.clone();
                        tmp_map.insert(
                            var.to_ascii_lowercase(),
                            VarInfo::scalar(VarType::Integer, false),
                        );
                        infer_expr_type(elem, &tmp_map, &self.func_sigs, &self.imports)
                    });
                    self.vars.insert(
                        key,
                        VarInfo {
                            var_type: vt,
                            is_array: true,
                            is_matrix: false,
                            explicit_type: ann.is_some(),
                        },
                    );
                    let size_str = self.emit_expr(size_expr);
                    let mut out = vec![Statement::new(
                        self.program.alloc_id(),
                        StmtKind::Declare {
                            names: vec![name.to_string()],
                            var_type: vt,
                            is_array: true,
                            array_size: size_str,
                            array_cols: String::new(),
                        },
                    )];
                    if !matches!(elem.as_ref(), PyExpr::None) {
                        let loop_var = if var == "_" {
                            self.alloc_tmp_name("_i")
                        } else {
                            var.clone()
                        };
                        self.ensure_scalar_declared(&loop_var, VarType::Integer, &mut out);
                        let elem_str = self.emit_expr(elem);
                        let end_str = self.emit_expr(&simplify_add_offset(size_expr, -1));
                        let assign_id = self.program.alloc_id();
                        let for_id = self.program.alloc_id();
                        out.push(Statement::new(
                            for_id,
                            StmtKind::For {
                                variable: loop_var.clone(),
                                start: "0".into(),
                                end: end_str,
                                direction: ForDirection::Increasing,
                                step: "1".into(),
                                body: vec![Statement::new(
                                    assign_id,
                                    StmtKind::Assign {
                                        variable: format!("{name}[{loop_var}]"),
                                        expression: elem_str,
                                    },
                                )],
                            },
                        ));
                    }
                    return Ok(Some(out));
                }
            }
        }

        // Case D: 2D Literal list `m = [[1, 2, 3], [4, 5, 6]]`
        if let PyExpr::List(rows) = value {
            if !rows.is_empty()
                && rows
                    .iter()
                    .all(|r| matches!(r, PyExpr::List(c) if !c.is_empty()))
            {
                let num_rows = rows.len();
                let num_cols = rows
                    .iter()
                    .filter_map(|r| match r {
                        PyExpr::List(c) => Some(c.len()),
                        _ => None,
                    })
                    .max()
                    .unwrap_or(1);
                let mut elem_vt: Option<VarType> = ann.map(|a| a.var_type);
                if elem_vt.is_none() {
                    for r in rows {
                        if let PyExpr::List(cols) = r {
                            for c in cols {
                                let t =
                                    infer_expr_type(c, &self.vars, &self.func_sigs, &self.imports);
                                elem_vt = Some(merge_var_type(elem_vt, t));
                            }
                        }
                    }
                }
                let vt = elem_vt.unwrap_or(VarType::Integer);
                self.vars.insert(
                    key,
                    VarInfo {
                        var_type: vt,
                        is_array: true,
                        is_matrix: true,
                        explicit_type: ann.is_some(),
                    },
                );
                let mut out = vec![Statement::new(
                    self.program.alloc_id(),
                    StmtKind::Declare {
                        names: vec![name.to_string()],
                        var_type: vt,
                        is_array: true,
                        array_size: num_rows.to_string(),
                        array_cols: num_cols.to_string(),
                    },
                )];
                for (r_idx, r) in rows.iter().enumerate() {
                    if let PyExpr::List(cols) = r {
                        for (c_idx, item) in cols.iter().enumerate() {
                            let id = self.program.alloc_id();
                            out.push(Statement::new(
                                id,
                                StmtKind::Assign {
                                    variable: format!("{name}[{r_idx}][{c_idx}]"),
                                    expression: self.emit_expr(item),
                                },
                            ));
                        }
                    }
                }
                return Ok(Some(out));
            }

            // Case E: 1D Literal list `a = [1, 2, 3]`
            if !rows.is_empty() {
                let mut elem_vt: Option<VarType> = ann.map(|a| a.var_type);
                if elem_vt.is_none() {
                    for item in rows {
                        let t = infer_expr_type(item, &self.vars, &self.func_sigs, &self.imports);
                        elem_vt = Some(merge_var_type(elem_vt, t));
                    }
                }
                let vt = elem_vt.unwrap_or(VarType::Integer);
                self.vars.insert(
                    key,
                    VarInfo {
                        var_type: vt,
                        is_array: true,
                        is_matrix: false,
                        explicit_type: ann.is_some(),
                    },
                );
                let mut out = vec![Statement::new(
                    self.program.alloc_id(),
                    StmtKind::Declare {
                        names: vec![name.to_string()],
                        var_type: vt,
                        is_array: true,
                        array_size: rows.len().to_string(),
                        array_cols: String::new(),
                    },
                )];
                for (i, item) in rows.iter().enumerate() {
                    let id = self.program.alloc_id();
                    out.push(Statement::new(
                        id,
                        StmtKind::Assign {
                            variable: format!("{name}[{i}]"),
                            expression: self.emit_expr(item),
                        },
                    ));
                }
                return Ok(Some(out));
            }
        }

        Ok(None)
    }

    fn lower_aug_assign(
        &mut self,
        target: &PyExpr,
        op: AugOp,
        value: &PyExpr,
    ) -> Result<Vec<Statement>, String> {
        let lhs = self.emit_target(target)?;
        let rhs_raw = self.emit_expr(value);
        let rhs = if needs_parens_in_aug(value, op) {
            format!("({rhs_raw})")
        } else {
            rhs_raw
        };
        let is_str_target = matches!(target, PyExpr::Var(n)
            if self.vars.get(&n.to_ascii_lowercase()).is_some_and(|v| !v.is_array && v.var_type == VarType::String));

        let expr = match op {
            AugOp::Add if is_str_target => format!("{lhs} & {rhs}"),
            AugOp::Add => format!("{lhs} + {rhs}"),
            AugOp::Sub => format!("{lhs} - {rhs}"),
            AugOp::Mul => format!("{lhs} * {rhs}"),
            AugOp::Div => format!("{lhs} / {rhs}"),
            AugOp::FloorDiv => format!("Int(({lhs}) / ({rhs}))"),
            AugOp::Mod => format!("{lhs} % {rhs}"),
            AugOp::Pow => format!("({lhs}) ^ ({rhs})"),
        };

        let id = self.program.alloc_id();
        Ok(vec![Statement::new(
            id,
            StmtKind::Assign {
                variable: lhs,
                expression: expr,
            },
        )])
    }

    fn lower_expr_stmt(&mut self, expr: &PyExpr) -> Result<Vec<Statement>, String> {
        // Standalone docstring / string literal -> ignore
        if matches!(expr, PyExpr::Str(_) | PyExpr::FStr(_)) {
            return Ok(Vec::new());
        }

        if let PyExpr::Call { func, args, kwargs } = expr {
            // 1. `print(...)`
            if matches!(func.as_ref(), PyExpr::Var(v) if v == "print") {
                return Ok(vec![self.lower_print(args, kwargs)]);
            }

            // 2. Turtle graphics calls (`turtle.forward(d)`, `turtle.right(a)`, `turtle.home()`, etc.)
            if let Some(turtle_stmt) = self.try_lower_turtle(func, args) {
                return Ok(vec![turtle_stmt]);
            }

            // 3. Regular procedure call `foo(...)`
            let call_str = self.emit_expr(expr);
            let id = self.program.alloc_id();
            return Ok(vec![Statement::new(
                id,
                StmtKind::Call {
                    expression: call_str,
                },
            )]);
        }

        Ok(Vec::new())
    }

    fn lower_print(&mut self, args: &[PyExpr], kwargs: &[(String, PyExpr)]) -> Statement {
        let mut newline = true;
        let mut end_suffix: Option<String> = None;
        let mut sep_expr: Option<String> = Some("\" \"".to_string());

        for (k, v) in kwargs {
            if k == "end" {
                match v {
                    PyExpr::Str(s) if s == "\n" => {
                        newline = true;
                        end_suffix = None;
                    }
                    PyExpr::Str(s) if s.is_empty() => {
                        newline = false;
                        end_suffix = None;
                    }
                    PyExpr::Str(s) => {
                        newline = false;
                        end_suffix = Some(flowgorithm_string_expr(s));
                    }
                    other => {
                        newline = false;
                        end_suffix = Some(self.emit_expr(other));
                    }
                }
            } else if k == "sep" {
                match v {
                    PyExpr::Str(s) if s.is_empty() => sep_expr = None,
                    PyExpr::Str(s) => sep_expr = Some(flowgorithm_string_expr(s)),
                    other => sep_expr = Some(self.emit_expr(other)),
                }
            }
        }

        let mut pieces: Vec<String> = Vec::new();
        for (i, arg) in args.iter().enumerate() {
            if i > 0 {
                if let Some(ref sep) = sep_expr {
                    pieces.push(sep.clone());
                }
            }
            let rendered = self.emit_expr(arg);
            if args.len() > 1 || end_suffix.is_some() {
                if expr_needs_parens_for_concat(arg) {
                    pieces.push(format!("({rendered})"));
                } else {
                    pieces.push(rendered);
                }
            } else {
                pieces.push(rendered);
            }
        }

        if let Some(suf) = end_suffix {
            pieces.push(suf);
        }

        let expression = if pieces.is_empty() {
            "\"\"".to_string()
        } else {
            pieces.join(" & ")
        };

        let id = self.program.alloc_id();
        Statement::new(
            id,
            StmtKind::Output {
                expression,
                newline,
            },
        )
    }

    fn try_lower_turtle(&mut self, func: &PyExpr, args: &[PyExpr]) -> Option<Statement> {
        let PyExpr::Attr { object, attr } = func else {
            return None;
        };
        let PyExpr::Var(obj_name) = object.as_ref() else {
            return None;
        };
        let canonical = self
            .imports
            .get(obj_name)
            .map(String::as_str)
            .unwrap_or(obj_name.as_str());
        if canonical != "turtle" {
            return None;
        }
        let kind = match attr.as_str() {
            "forward" | "fd" if args.len() == 1 => StmtKind::TurtleForward {
                distance: self.emit_expr(&args[0]),
                pen_down: true,
            },
            "move" if args.len() == 1 => StmtKind::TurtleForward {
                distance: self.emit_expr(&args[0]),
                pen_down: false,
            },
            "right" | "rt" if args.len() == 1 => StmtKind::TurtleTurn {
                angle: self.emit_expr(&args[0]),
                direction: TurnDirection::Right,
            },
            "left" | "lt" if args.len() == 1 => StmtKind::TurtleTurn {
                angle: self.emit_expr(&args[0]),
                direction: TurnDirection::Left,
            },
            "home" if args.is_empty() => StmtKind::TurtleHome,
            _ => return None,
        };
        Some(Statement::new(self.program.alloc_id(), kind))
    }

    fn emit_target(&self, target: &PyExpr) -> Result<String, String> {
        match target {
            PyExpr::Var(name) => Ok(name.clone()),
            PyExpr::Index {
                target: inner,
                index,
            } => match inner.as_ref() {
                PyExpr::Var(name) => Ok(format!("{name}[{}]", self.emit_expr(index))),
                PyExpr::Index {
                    target: mat,
                    index: row,
                } => {
                    if let PyExpr::Var(name) = mat.as_ref() {
                        Ok(format!(
                            "{name}[{}][{}]",
                            self.emit_expr(row),
                            self.emit_expr(index)
                        ))
                    } else {
                        Err("Sono supportati al massimo 2 indici (vettore 1D o matrice 2D).".into())
                    }
                }
                _ => Err("Destinazione di indicizzazione non supportata.".into()),
            },
            _ => Err("Destinazione di assegnazione non valida.".into()),
        }
    }

    fn emit_expr(&self, expr: &PyExpr) -> String {
        self.emit_expr_prec(expr, 0)
    }

    /// Flowgorithm precedence levels (matching `src/eval.rs`):
    /// 1 = `||`
    /// 2 = `&&`
    /// 3 = relational (`==`, `!=`, `<`, `<=`, `>`, `>=`)
    /// 4 = `&`
    /// 5 = `+`, `-`
    /// 6 = `*`, `/`, `%`
    /// 7 = `^`
    /// 8 = unary (`-`, `+`, `!`)
    /// 9 = primary
    fn emit_expr_prec(&self, expr: &PyExpr, min_prec: u8) -> String {
        let (prec, text) = match expr {
            PyExpr::Int(n) => (9, n.to_string()),
            PyExpr::Float(s) => (9, s.clone()),
            PyExpr::Str(s) => {
                let rendered = flowgorithm_string_expr(s);
                let p = if rendered.contains(" & ") { 4 } else { 9 };
                (p, rendered)
            }
            PyExpr::FStr(parts) => self.emit_fstring(parts),
            PyExpr::Bool(b) => (9, if *b { "true" } else { "false" }.to_string()),
            PyExpr::None => (9, "\"\"".to_string()),
            PyExpr::Var(name) => {
                if let Some(target) = self.imports.get(name) {
                    match target.as_str() {
                        "math.pi" => return "pi".to_string(),
                        "math.e" => return "2.718281828459045".to_string(),
                        _ => {}
                    }
                }
                (9, name.clone())
            }
            PyExpr::Attr { object, attr } => {
                if let PyExpr::Var(obj) = object.as_ref() {
                    let canonical = self
                        .imports
                        .get(obj)
                        .map(String::as_str)
                        .unwrap_or(obj.as_str());
                    if canonical == "math" {
                        match attr.as_str() {
                            "pi" => return "pi".to_string(),
                            "e" => return "2.718281828459045".to_string(),
                            _ => {}
                        }
                    }
                }
                (9, format!("{}.{attr}", self.emit_expr_prec(object, 9)))
            }
            PyExpr::Unary { op, expr: inner } => match op {
                UnaryOp::Neg => {
                    // In Flowgorithm, `-x ^ 2` parses as `(-x) ^ 2`; in Python `-x ** 2` is `-(x ** 2)`.
                    let s = match inner.as_ref() {
                        PyExpr::Binary { op: BinOp::Pow, .. }
                        | PyExpr::Unary {
                            op: UnaryOp::Neg, ..
                        } => {
                            format!("-({})", self.emit_expr(inner))
                        }
                        PyExpr::Int(n) => format!("-{n}"),
                        PyExpr::Float(f) => format!("-{f}"),
                        _ => format!("-{}", self.emit_expr_prec(inner, 8)),
                    };
                    (8, s)
                }
                UnaryOp::Pos => (8, self.emit_expr_prec(inner, 8)),
                UnaryOp::Not => {
                    // In Flowgorithm `!` binds tighter than comparisons/&&/||, whereas Python `not` is looser than comparisons.
                    let needs_wrap = !matches!(
                        inner.as_ref(),
                        PyExpr::Var(_)
                            | PyExpr::Bool(_)
                            | PyExpr::Call { .. }
                            | PyExpr::Index { .. }
                            | PyExpr::Unary {
                                op: UnaryOp::Not,
                                ..
                            }
                    );
                    let s = if needs_wrap {
                        format!("!({})", self.emit_expr(inner))
                    } else {
                        format!("!{}", self.emit_expr_prec(inner, 8))
                    };
                    (8, s)
                }
            },
            PyExpr::Binary { op, left, right } => match op {
                BinOp::Or => (
                    1,
                    format!(
                        "{} || {}",
                        self.emit_expr_prec(left, 1),
                        self.emit_expr_prec(right, 2)
                    ),
                ),
                BinOp::And => (
                    2,
                    format!(
                        "{} && {}",
                        self.emit_expr_prec(left, 2),
                        self.emit_expr_prec(right, 3)
                    ),
                ),
                BinOp::Add => {
                    let is_str = infer_expr_type(left, &self.vars, &self.func_sigs, &self.imports)
                        == VarType::String
                        || infer_expr_type(right, &self.vars, &self.func_sigs, &self.imports)
                            == VarType::String;
                    if is_str {
                        (
                            4,
                            format!(
                                "{} & {}",
                                self.emit_expr_prec(left, 4),
                                self.emit_expr_prec(right, 5)
                            ),
                        )
                    } else {
                        (
                            5,
                            format!(
                                "{} + {}",
                                self.emit_expr_prec(left, 5),
                                self.emit_expr_prec(right, 6)
                            ),
                        )
                    }
                }
                BinOp::Sub => (
                    5,
                    format!(
                        "{} - {}",
                        self.emit_expr_prec(left, 5),
                        self.emit_expr_prec(right, 6)
                    ),
                ),
                BinOp::Mul => (
                    6,
                    format!(
                        "{} * {}",
                        self.emit_expr_prec(left, 6),
                        self.emit_expr_prec(right, 7)
                    ),
                ),
                BinOp::Div => (
                    6,
                    format!(
                        "{} / {}",
                        self.emit_expr_prec(left, 6),
                        self.emit_expr_prec(right, 7)
                    ),
                ),
                BinOp::FloorDiv => (
                    9,
                    format!(
                        "Int({} / {})",
                        self.emit_expr_prec(left, 6),
                        self.emit_expr_prec(right, 7)
                    ),
                ),
                BinOp::Mod => (
                    6,
                    format!(
                        "{} % {}",
                        self.emit_expr_prec(left, 6),
                        self.emit_expr_prec(right, 7)
                    ),
                ),
                BinOp::Pow => (
                    7,
                    format!(
                        "{} ^ {}",
                        self.emit_expr_prec(left, 8),
                        self.emit_expr_prec(right, 7)
                    ),
                ),
            },
            PyExpr::Compare { left, ops } => {
                if ops.len() == 1 {
                    let (op, rhs) = &ops[0];
                    let op_str = cmp_op_str(*op);
                    (
                        3,
                        format!(
                            "{} {op_str} {}",
                            self.emit_expr_prec(left, 4),
                            self.emit_expr_prec(rhs, 4)
                        ),
                    )
                } else {
                    // Desugar Python chained comparison `a < b < c` -> `(a < b) && (b < c)`
                    let mut parts = Vec::with_capacity(ops.len());
                    let mut cur_lhs = left.as_ref();
                    for (op, rhs) in ops {
                        let op_str = cmp_op_str(*op);
                        parts.push(format!(
                            "({} {op_str} {})",
                            self.emit_expr_prec(cur_lhs, 4),
                            self.emit_expr_prec(rhs, 4)
                        ));
                        cur_lhs = rhs;
                    }
                    (2, parts.join(" && "))
                }
            }
            PyExpr::Index { target, index } => {
                // Check if indexing a scalar String variable -> `Char(s, i)`
                if let PyExpr::Var(name) = target.as_ref() {
                    let key = name.to_ascii_lowercase();
                    let is_str_scalar = self
                        .vars
                        .get(&key)
                        .or_else(|| self.inferred_vars.get(&key))
                        .is_some_and(|v| {
                            !v.is_array && !v.is_matrix && v.var_type == VarType::String
                        });
                    if is_str_scalar {
                        return format!("Char({name}, {})", self.emit_expr(index));
                    }
                }
                (
                    9,
                    format!(
                        "{}[{}]",
                        self.emit_expr_prec(target, 9),
                        self.emit_expr(index)
                    ),
                )
            }
            PyExpr::Call { func, args, .. } => self.emit_call(func, args),
            PyExpr::List(items) => {
                let inner: Vec<String> = items.iter().map(|e| self.emit_expr(e)).collect();
                (9, format!("[{}]", inner.join(", ")))
            }
            PyExpr::ListComp { .. } => (9, "\"\"".to_string()),
            PyExpr::Tuple(items) => {
                let inner: Vec<String> = items.iter().map(|e| self.emit_expr(e)).collect();
                (9, format!("({})", inner.join(", ")))
            }
            PyExpr::Ternary { then_expr, .. } => (9, self.emit_expr(then_expr)),
        };

        if prec < min_prec {
            format!("({text})")
        } else {
            text
        }
    }

    fn emit_fstring(&self, parts: &[FStrPart]) -> (u8, String) {
        if parts.is_empty() {
            return (9, "\"\"".to_string());
        }
        let mut rendered = Vec::with_capacity(parts.len());
        for part in parts {
            match part {
                FStrPart::Literal(s) => {
                    if !s.is_empty() {
                        rendered.push(flowgorithm_string_expr(s));
                    }
                }
                FStrPart::Interp { expr, fixed_digits } => {
                    if let Some(d) = fixed_digits {
                        rendered.push(format!("ToFixed({}, {d})", self.emit_expr(expr)));
                    } else {
                        rendered.push(format!("ToString({})", self.emit_expr(expr)));
                    }
                }
            }
        }
        if rendered.is_empty() {
            (9, "\"\"".to_string())
        } else if rendered.len() == 1 {
            let s = rendered.pop().unwrap();
            let prec = if s.contains(" & ") { 4 } else { 9 };
            (prec, s)
        } else {
            (4, rendered.join(" & "))
        }
    }

    fn emit_call(&self, func: &PyExpr, args: &[PyExpr]) -> (u8, String) {
        let arg_strs: Vec<String> = args.iter().map(|a| self.emit_expr(a)).collect();

        // Module-qualified calls: `math.sqrt(x)`, `random.randint(a, b)`, etc.
        if let PyExpr::Attr { object, attr } = func {
            if let PyExpr::Var(obj) = object.as_ref() {
                let canonical = self
                    .imports
                    .get(obj)
                    .map(String::as_str)
                    .unwrap_or(obj.as_str());
                if canonical == "math" {
                    if let Some(res) = self.translate_math_call(attr, args, &arg_strs) {
                        return res;
                    }
                }
                if canonical == "random" {
                    if attr == "randrange" && arg_strs.len() == 1 {
                        return (9, format!("Random({})", arg_strs[0]));
                    }
                    if attr == "randint" && args.len() == 2 {
                        let lo = self.emit_expr_prec(&args[0], 5);
                        let span = self.emit_expr(&simplify_add_offset(
                            &PyExpr::Binary {
                                op: BinOp::Sub,
                                left: Box::new(args[1].clone()),
                                right: Box::new(args[0].clone()),
                            },
                            1,
                        ));
                        return (5, format!("{lo} + Random({span})"));
                    }
                }
            }
            return (
                9,
                format!(
                    "{}.{attr}({})",
                    self.emit_expr_prec(object, 9),
                    arg_strs.join(", ")
                ),
            );
        }

        if let PyExpr::Var(raw_name) = func {
            // Check `from math import sqrt` aliases
            if let Some(imported) = self.imports.get(raw_name) {
                if let Some(math_fn) = imported.strip_prefix("math.") {
                    if let Some(res) = self.translate_math_call(math_fn, args, &arg_strs) {
                        return res;
                    }
                }
                if imported == "random.randint" && args.len() == 2 {
                    let lo = self.emit_expr_prec(&args[0], 5);
                    let span = self.emit_expr(&simplify_add_offset(
                        &PyExpr::Binary {
                            op: BinOp::Sub,
                            left: Box::new(args[1].clone()),
                            right: Box::new(args[0].clone()),
                        },
                        1,
                    ));
                    return (5, format!("{lo} + Random({span})"));
                }
                if imported == "random.randrange" && arg_strs.len() == 1 {
                    return (9, format!("Random({})", arg_strs[0]));
                }
            }

            // Builtin Python functions -> Flowgorithm builtins
            match raw_name.as_str() {
                "len" if args.len() == 1 => {
                    return (9, self.emit_len_call(&args[0], &arg_strs[0]));
                }
                "abs" if arg_strs.len() == 1 => return (9, format!("Abs({})", arg_strs[0])),
                "int" if arg_strs.len() == 1 => return (9, format!("ToInteger({})", arg_strs[0])),
                "float" if arg_strs.len() == 1 => return (9, format!("ToReal({})", arg_strs[0])),
                "str" if arg_strs.len() == 1 => return (9, format!("ToString({})", arg_strs[0])),
                "ord" if arg_strs.len() == 1 => return (9, format!("ToCode({})", arg_strs[0])),
                "chr" if arg_strs.len() == 1 => return (9, format!("ToChar({})", arg_strs[0])),
                "pow" if args.len() == 2 => {
                    return (
                        7,
                        format!(
                            "{} ^ {}",
                            self.emit_expr_prec(&args[0], 8),
                            self.emit_expr_prec(&args[1], 7)
                        ),
                    );
                }
                "round" if arg_strs.len() == 2 => {
                    return (
                        9,
                        format!("ToReal(ToFixed({}, {}))", arg_strs[0], arg_strs[1]),
                    );
                }
                "round" if arg_strs.len() == 1 => {
                    return (9, format!("ToInteger(ToFixed({}, 0))", arg_strs[0]));
                }
                _ => {}
            }

            let fn_name = if raw_name.eq_ignore_ascii_case("main") {
                self.renamed_main
                    .as_deref()
                    .unwrap_or(raw_name.as_str())
                    .to_string()
            } else {
                raw_name.clone()
            };
            return (9, format!("{fn_name}({})", arg_strs.join(", ")));
        }

        (
            9,
            format!("{}({})", self.emit_expr_prec(func, 9), arg_strs.join(", ")),
        )
    }

    fn translate_math_call(
        &self,
        math_fn: &str,
        args: &[PyExpr],
        arg_strs: &[String],
    ) -> Option<(u8, String)> {
        match math_fn {
            "sqrt" if arg_strs.len() == 1 => Some((9, format!("Sqrt({})", arg_strs[0]))),
            "fabs" if arg_strs.len() == 1 => Some((9, format!("Abs({})", arg_strs[0]))),
            "sin" if arg_strs.len() == 1 => Some((9, format!("Sin({})", arg_strs[0]))),
            "cos" if arg_strs.len() == 1 => Some((9, format!("Cos({})", arg_strs[0]))),
            "tan" if arg_strs.len() == 1 => Some((9, format!("Tan({})", arg_strs[0]))),
            "asin" if arg_strs.len() == 1 => Some((9, format!("ArcSin({})", arg_strs[0]))),
            "acos" if arg_strs.len() == 1 => Some((9, format!("ArcCos({})", arg_strs[0]))),
            "atan" if arg_strs.len() == 1 => Some((9, format!("ArcTan({})", arg_strs[0]))),
            "log" if arg_strs.len() == 1 => Some((9, format!("Ln({})", arg_strs[0]))),
            "log10" if arg_strs.len() == 1 => Some((9, format!("Log10({})", arg_strs[0]))),
            "trunc" | "floor" if arg_strs.len() == 1 => Some((9, format!("Int({})", arg_strs[0]))),
            "pow" if args.len() == 2 => Some((
                7,
                format!(
                    "{} ^ {}",
                    self.emit_expr_prec(&args[0], 8),
                    self.emit_expr_prec(&args[1], 7)
                ),
            )),
            _ => None,
        }
    }

    fn emit_len_call(&self, arg: &PyExpr, rendered: &str) -> String {
        // `len(m[0])` / `len(m[i])` where `m` is a 2D matrix -> `Cols(m)`
        if let PyExpr::Index { target, .. } = arg {
            if let PyExpr::Var(name) = target.as_ref() {
                let key = name.to_ascii_lowercase();
                let is_mat = self
                    .vars
                    .get(&key)
                    .or_else(|| self.inferred_vars.get(&key))
                    .is_some_and(|v| v.is_matrix);
                if is_mat {
                    return format!("Cols({name})");
                }
            }
        }
        // `len(x)` where `x` is a 2D matrix -> `Rows(x)`, 1D array -> `Size(x)`, string -> `Len(x)`
        if let PyExpr::Var(name) = arg {
            let key = name.to_ascii_lowercase();
            if let Some(info) = self.vars.get(&key).or_else(|| self.inferred_vars.get(&key)) {
                if info.is_matrix {
                    return format!("Rows({name})");
                }
                if info.is_array {
                    return format!("Size({name})");
                }
            }
        }
        format!("Len({rendered})")
    }
}

// =============================================================================
// 5. Helper Utilities
// =============================================================================

fn cmp_op_str(op: CmpOp) -> &'static str {
    match op {
        CmpOp::Eq => "==",
        CmpOp::NotEq => "!=",
        CmpOp::Lt => "<",
        CmpOp::LtEq => "<=",
        CmpOp::Gt => ">",
        CmpOp::GtEq => ">=",
    }
}

fn flowgorithm_string_expr(s: &str) -> String {
    if !s.contains('"') && !s.contains('\n') && !s.contains('\t') {
        return format!("\"{s}\"");
    }
    let mut parts = Vec::new();
    let mut buf = String::new();
    for ch in s.chars() {
        match ch {
            '"' => {
                if !buf.is_empty() {
                    parts.push(format!("\"{}\"", std::mem::take(&mut buf)));
                }
                parts.push("ToChar(34)".to_string());
            }
            '\n' => {
                if !buf.is_empty() {
                    parts.push(format!("\"{}\"", std::mem::take(&mut buf)));
                }
                parts.push("ToChar(10)".to_string());
            }
            '\t' => {
                if !buf.is_empty() {
                    parts.push(format!("\"{}\"", std::mem::take(&mut buf)));
                }
                parts.push("ToChar(9)".to_string());
            }
            other => buf.push(other),
        }
    }
    if !buf.is_empty() {
        parts.push(format!("\"{buf}\""));
    }
    if parts.is_empty() {
        "\"\"".to_string()
    } else {
        parts.join(" & ")
    }
}

fn is_name_main_guard(cond: &PyExpr) -> bool {
    let PyExpr::Compare { left, ops } = cond else {
        return false;
    };
    if ops.len() != 1 || ops[0].0 != CmpOp::Eq {
        return false;
    }
    matches!(
        (left.as_ref(), &ops[0].1),
        (PyExpr::Var(v), PyExpr::Str(s)) | (PyExpr::Str(s), PyExpr::Var(v))
            if v == "__name__" && s == "__main__"
    )
}

fn is_range_call(expr: &PyExpr) -> Option<&[PyExpr]> {
    if let PyExpr::Call { func, args, .. } = expr {
        if matches!(func.as_ref(), PyExpr::Var(v) if v == "range") && !args.is_empty() {
            return Some(args.as_slice());
        }
    }
    None
}

fn simplify_add_offset(expr: &PyExpr, delta: i64) -> PyExpr {
    if delta == 0 {
        return expr.clone();
    }
    match expr {
        PyExpr::Int(k) => make_int_expr(*k + delta),
        PyExpr::Unary {
            op: UnaryOp::Neg,
            expr: inner,
        } => {
            if let PyExpr::Int(k) = inner.as_ref() {
                return make_int_expr(-(*k) + delta);
            }
            add_offset_raw(expr, delta)
        }
        PyExpr::Binary {
            op: BinOp::Add,
            left,
            right,
        } => {
            if let PyExpr::Int(k) = right.as_ref() {
                let sum = *k + delta;
                return if sum == 0 {
                    left.as_ref().clone()
                } else if sum > 0 {
                    PyExpr::Binary {
                        op: BinOp::Add,
                        left: left.clone(),
                        right: Box::new(PyExpr::Int(sum)),
                    }
                } else {
                    PyExpr::Binary {
                        op: BinOp::Sub,
                        left: left.clone(),
                        right: Box::new(PyExpr::Int(-sum)),
                    }
                };
            }
            add_offset_raw(expr, delta)
        }
        PyExpr::Binary {
            op: BinOp::Sub,
            left,
            right,
        } => {
            if let PyExpr::Int(k) = right.as_ref() {
                let net = -(*k) + delta;
                return if net == 0 {
                    left.as_ref().clone()
                } else if net > 0 {
                    PyExpr::Binary {
                        op: BinOp::Add,
                        left: left.clone(),
                        right: Box::new(PyExpr::Int(net)),
                    }
                } else {
                    PyExpr::Binary {
                        op: BinOp::Sub,
                        left: left.clone(),
                        right: Box::new(PyExpr::Int(-net)),
                    }
                };
            }
            add_offset_raw(expr, delta)
        }
        _ => add_offset_raw(expr, delta),
    }
}

fn make_int_expr(v: i64) -> PyExpr {
    if v < 0 {
        PyExpr::Unary {
            op: UnaryOp::Neg,
            expr: Box::new(PyExpr::Int(-v)),
        }
    } else {
        PyExpr::Int(v)
    }
}

fn add_offset_raw(expr: &PyExpr, delta: i64) -> PyExpr {
    if delta > 0 {
        PyExpr::Binary {
            op: BinOp::Add,
            left: Box::new(expr.clone()),
            right: Box::new(PyExpr::Int(delta)),
        }
    } else {
        PyExpr::Binary {
            op: BinOp::Sub,
            left: Box::new(expr.clone()),
            right: Box::new(PyExpr::Int(-delta)),
        }
    }
}

fn extract_negative_step(step: &PyExpr) -> Option<PyExpr> {
    match step {
        PyExpr::Unary {
            op: UnaryOp::Neg,
            expr,
        } => Some(expr.as_ref().clone()),
        PyExpr::Int(n) if *n < 0 => Some(PyExpr::Int(-*n)),
        _ => None,
    }
}

fn extract_input_call(expr: &PyExpr) -> Option<(VarType, Option<&PyExpr>)> {
    let PyExpr::Call { func, args, .. } = expr else {
        return None;
    };
    let PyExpr::Var(fname) = func.as_ref() else {
        return None;
    };
    if fname == "input" && args.len() <= 1 {
        return Some((VarType::String, args.first()));
    }
    if matches!(fname.as_str(), "int" | "float" | "str") && args.len() == 1 {
        if let Some((_, prompt)) = extract_input_call(&args[0]) {
            let vt = match fname.as_str() {
                "int" => VarType::Integer,
                "float" => VarType::Real,
                _ => VarType::String,
            };
            return Some((vt, prompt));
        }
    }
    None
}

fn is_empty_str_literal(expr: &PyExpr) -> bool {
    matches!(expr, PyExpr::Str(s) if s.is_empty())
}

fn extract_1d_repeat_list(expr: &PyExpr) -> Option<(&PyExpr, &PyExpr)> {
    let PyExpr::Binary {
        op: BinOp::Mul,
        left,
        right,
    } = expr
    else {
        return None;
    };
    if let PyExpr::List(items) = left.as_ref() {
        if items.len() == 1 && !matches!(items[0], PyExpr::List(_)) {
            return Some((&items[0], right.as_ref()));
        }
    }
    if let PyExpr::List(items) = right.as_ref() {
        if items.len() == 1 && !matches!(items[0], PyExpr::List(_)) {
            return Some((&items[0], left.as_ref()));
        }
    }
    None
}

fn extract_2d_matrix_comp(expr: &PyExpr) -> Option<(&PyExpr, &PyExpr, &PyExpr)> {
    let PyExpr::ListComp { elem, iter, .. } = expr else {
        return None;
    };
    let range_args = is_range_call(iter)?;
    if range_args.len() != 1 {
        return None;
    }
    let rows_expr = &range_args[0];

    // Pattern 1: `[[0] * cols for _ in range(rows)]`
    if let Some((fill, cols)) = extract_1d_repeat_list(elem) {
        return Some((fill, cols, rows_expr));
    }
    // Pattern 2: `[[0 for _ in range(cols)] for _ in range(rows)]`
    if let PyExpr::ListComp {
        elem: inner_elem,
        iter: inner_iter,
        ..
    } = elem.as_ref()
    {
        if let Some(inner_range) = is_range_call(inner_iter) {
            if inner_range.len() == 1 {
                return Some((inner_elem.as_ref(), &inner_range[0], rows_expr));
            }
        }
    }
    None
}

fn extract_root_var_name(expr: &PyExpr) -> Option<&str> {
    match expr {
        PyExpr::Var(n) => Some(n.as_str()),
        PyExpr::Index { target, .. } => extract_root_var_name(target),
        _ => None,
    }
}

fn extract_indexed_base(expr: &PyExpr) -> Option<(&str, usize)> {
    match expr {
        PyExpr::Var(n) => Some((n.as_str(), 0)),
        PyExpr::Index { target, .. } => {
            let (name, d) = extract_indexed_base(target)?;
            Some((name, d + 1))
        }
        _ => None,
    }
}

fn expr_references_any(expr: &PyExpr, names_lower: &HashSet<String>) -> bool {
    match expr {
        PyExpr::Var(n) => names_lower.contains(&n.to_ascii_lowercase()),
        PyExpr::Attr { object, .. } => expr_references_any(object, names_lower),
        PyExpr::Unary { expr: e, .. } => expr_references_any(e, names_lower),
        PyExpr::Binary { left, right, .. } => {
            expr_references_any(left, names_lower) || expr_references_any(right, names_lower)
        }
        PyExpr::Compare { left, ops } => {
            expr_references_any(left, names_lower)
                || ops.iter().any(|(_, r)| expr_references_any(r, names_lower))
        }
        PyExpr::Call { func, args, kwargs } => {
            expr_references_any(func, names_lower)
                || args.iter().any(|a| expr_references_any(a, names_lower))
                || kwargs
                    .iter()
                    .any(|(_, v)| expr_references_any(v, names_lower))
        }
        PyExpr::Index { target, index } => {
            expr_references_any(target, names_lower) || expr_references_any(index, names_lower)
        }
        PyExpr::List(items) | PyExpr::Tuple(items) => {
            items.iter().any(|e| expr_references_any(e, names_lower))
        }
        PyExpr::ListComp { elem, iter, .. } => {
            expr_references_any(elem, names_lower) || expr_references_any(iter, names_lower)
        }
        PyExpr::FStr(parts) => parts.iter().any(|p| match p {
            FStrPart::Literal(_) => false,
            FStrPart::Interp { expr: e, .. } => expr_references_any(e, names_lower),
        }),
        PyExpr::Ternary {
            cond,
            then_expr,
            else_expr,
        } => {
            expr_references_any(cond, names_lower)
                || expr_references_any(then_expr, names_lower)
                || expr_references_any(else_expr, names_lower)
        }
        _ => false,
    }
}

fn expr_needs_parens_for_concat(expr: &PyExpr) -> bool {
    matches!(
        expr,
        PyExpr::Compare { .. }
            | PyExpr::Binary {
                op: BinOp::Or | BinOp::And,
                ..
            }
    )
}

fn needs_parens_in_aug(value: &PyExpr, op: AugOp) -> bool {
    match op {
        AugOp::Add => matches!(
            value,
            PyExpr::Binary {
                op: BinOp::Or | BinOp::And,
                ..
            } | PyExpr::Compare { .. }
        ),
        AugOp::Sub => matches!(
            value,
            PyExpr::Binary {
                op: BinOp::Add | BinOp::Sub | BinOp::Or | BinOp::And,
                ..
            } | PyExpr::Compare { .. }
        ),
        AugOp::Mul | AugOp::Div | AugOp::Mod => matches!(
            value,
            PyExpr::Binary {
                op: BinOp::Add
                    | BinOp::Sub
                    | BinOp::Mul
                    | BinOp::Div
                    | BinOp::Mod
                    | BinOp::Or
                    | BinOp::And,
                ..
            } | PyExpr::Compare { .. }
        ),
        AugOp::FloorDiv | AugOp::Pow => false,
    }
}

fn merge_var_type(cur: Option<VarType>, next: VarType) -> VarType {
    match (cur, next) {
        (None, t) => t,
        (Some(VarType::Integer), VarType::Real) | (Some(VarType::Real), VarType::Integer) => {
            VarType::Real
        }
        (Some(c), _) => c,
    }
}

fn update_var_map(map: &mut HashMap<String, VarInfo>, key: &str, new_info: VarInfo) {
    if let Some(existing) = map.get_mut(key) {
        if existing.explicit_type {
            return;
        }
        if new_info.is_matrix {
            existing.is_array = true;
            existing.is_matrix = true;
        } else if new_info.is_array {
            existing.is_array = true;
        }
        if existing.var_type == VarType::Integer && new_info.var_type == VarType::Real {
            existing.var_type = VarType::Real;
        }
    } else {
        map.insert(key.to_string(), new_info);
    }
}

fn infer_rhs_var_info(
    value: &PyExpr,
    vars: &HashMap<String, VarInfo>,
    sigs: &HashMap<String, FuncSig>,
    imports: &HashMap<String, String>,
) -> VarInfo {
    if let Some((fill, _, _)) = extract_2d_matrix_comp(value) {
        let vt = if matches!(fill, PyExpr::None) {
            VarType::Integer
        } else {
            infer_expr_type(fill, vars, sigs, imports)
        };
        return VarInfo {
            var_type: vt,
            is_array: true,
            is_matrix: true,
            explicit_type: false,
        };
    }
    if let Some((fill, _)) = extract_1d_repeat_list(value) {
        let vt = if matches!(fill, PyExpr::None) {
            VarType::Integer
        } else {
            infer_expr_type(fill, vars, sigs, imports)
        };
        return VarInfo {
            var_type: vt,
            is_array: true,
            is_matrix: false,
            explicit_type: false,
        };
    }
    if let PyExpr::ListComp { elem, var, iter } = value {
        if is_range_call(iter).is_some() {
            let mut tmp = vars.clone();
            tmp.insert(
                var.to_ascii_lowercase(),
                VarInfo::scalar(VarType::Integer, false),
            );
            let vt = infer_expr_type(elem, &tmp, sigs, imports);
            return VarInfo {
                var_type: vt,
                is_array: true,
                is_matrix: false,
                explicit_type: false,
            };
        }
    }
    if let PyExpr::List(items) = value {
        if !items.is_empty()
            && items
                .iter()
                .all(|r| matches!(r, PyExpr::List(c) if !c.is_empty()))
        {
            let mut vt = None;
            for r in items {
                if let PyExpr::List(cols) = r {
                    for c in cols {
                        vt = Some(merge_var_type(vt, infer_expr_type(c, vars, sigs, imports)));
                    }
                }
            }
            return VarInfo {
                var_type: vt.unwrap_or(VarType::Integer),
                is_array: true,
                is_matrix: true,
                explicit_type: false,
            };
        }
        if !items.is_empty() {
            let mut vt = None;
            for item in items {
                vt = Some(merge_var_type(
                    vt,
                    infer_expr_type(item, vars, sigs, imports),
                ));
            }
            return VarInfo {
                var_type: vt.unwrap_or(VarType::Integer),
                is_array: true,
                is_matrix: false,
                explicit_type: false,
            };
        }
    }
    if let Some((vt, _)) = extract_input_call(value) {
        return VarInfo::scalar(vt, false);
    }
    VarInfo::scalar(infer_expr_type(value, vars, sigs, imports), false)
}

fn infer_expr_type(
    expr: &PyExpr,
    vars: &HashMap<String, VarInfo>,
    sigs: &HashMap<String, FuncSig>,
    imports: &HashMap<String, String>,
) -> VarType {
    match expr {
        PyExpr::Int(_) => VarType::Integer,
        PyExpr::Float(_) => VarType::Real,
        PyExpr::Str(_) | PyExpr::FStr(_) => VarType::String,
        PyExpr::Bool(_) => VarType::Boolean,
        PyExpr::None => VarType::Integer,
        PyExpr::Var(name) => {
            if let Some(t) = imports.get(name) {
                if matches!(t.as_str(), "math.pi" | "math.e") {
                    return VarType::Real;
                }
            }
            vars.get(&name.to_ascii_lowercase())
                .map(|v| v.var_type)
                .unwrap_or(VarType::Integer)
        }
        PyExpr::Attr { object, attr } => {
            if let PyExpr::Var(obj) = object.as_ref() {
                let canonical = imports.get(obj).map(String::as_str).unwrap_or(obj.as_str());
                if canonical == "math" && matches!(attr.as_str(), "pi" | "e") {
                    return VarType::Real;
                }
            }
            VarType::Real
        }
        PyExpr::Unary { op, expr: inner } => match op {
            UnaryOp::Not => VarType::Boolean,
            UnaryOp::Neg | UnaryOp::Pos => infer_expr_type(inner, vars, sigs, imports),
        },
        PyExpr::Compare { .. } => VarType::Boolean,
        PyExpr::Binary { op, left, right } => match op {
            BinOp::Or | BinOp::And => VarType::Boolean,
            BinOp::Div => VarType::Real,
            BinOp::FloorDiv | BinOp::Mod => VarType::Integer,
            BinOp::Pow => {
                let lt = infer_expr_type(left, vars, sigs, imports);
                let rt = infer_expr_type(right, vars, sigs, imports);
                if lt == VarType::Real
                    || rt == VarType::Real
                    || matches!(
                        right.as_ref(),
                        PyExpr::Unary {
                            op: UnaryOp::Neg,
                            ..
                        }
                    )
                {
                    VarType::Real
                } else {
                    VarType::Integer
                }
            }
            BinOp::Add => {
                let lt = infer_expr_type(left, vars, sigs, imports);
                let rt = infer_expr_type(right, vars, sigs, imports);
                if lt == VarType::String || rt == VarType::String {
                    VarType::String
                } else if lt == VarType::Real || rt == VarType::Real {
                    VarType::Real
                } else {
                    VarType::Integer
                }
            }
            BinOp::Sub | BinOp::Mul => {
                let lt = infer_expr_type(left, vars, sigs, imports);
                let rt = infer_expr_type(right, vars, sigs, imports);
                if lt == VarType::Real || rt == VarType::Real {
                    VarType::Real
                } else {
                    VarType::Integer
                }
            }
        },
        PyExpr::Index { target, .. } => {
            if let Some(root) = extract_root_var_name(target) {
                if let Some(info) = vars.get(&root.to_ascii_lowercase()) {
                    return info.var_type;
                }
            }
            VarType::Integer
        }
        PyExpr::Call { func, args, .. } => {
            if let PyExpr::Attr { object, attr } = func.as_ref() {
                if let PyExpr::Var(obj) = object.as_ref() {
                    let canonical = imports.get(obj).map(String::as_str).unwrap_or(obj.as_str());
                    if canonical == "math" {
                        return match attr.as_str() {
                            "trunc" | "floor" => VarType::Integer,
                            _ => VarType::Real,
                        };
                    }
                    if canonical == "random" {
                        return VarType::Integer;
                    }
                }
            }
            if let PyExpr::Var(fname) = func.as_ref() {
                if let Some(imp) = imports.get(fname) {
                    if let Some(mfn) = imp.strip_prefix("math.") {
                        return match mfn {
                            "trunc" | "floor" => VarType::Integer,
                            _ => VarType::Real,
                        };
                    }
                }
                match fname.as_str() {
                    "int" | "len" | "ord" => return VarType::Integer,
                    "float" => return VarType::Real,
                    "str" | "input" | "chr" => return VarType::String,
                    "bool" => return VarType::Boolean,
                    "abs" => {
                        return args
                            .first()
                            .map(|a| infer_expr_type(a, vars, sigs, imports))
                            .unwrap_or(VarType::Integer);
                    }
                    "round" => {
                        return if args.len() == 2 {
                            VarType::Real
                        } else {
                            VarType::Integer
                        };
                    }
                    _ => {}
                }
                if let Some(sig) = sigs.get(&fname.to_ascii_lowercase()) {
                    if let Some(rt) = sig.return_type {
                        return rt;
                    }
                }
            }
            VarType::Integer
        }
        PyExpr::Ternary { then_expr, .. } => infer_expr_type(then_expr, vars, sigs, imports),
        _ => VarType::Integer,
    }
}

#[derive(Default)]
struct ParamUsage {
    is_array: bool,
    is_matrix: bool,
    var_type: Option<VarType>,
}

fn infer_param_usage_in_stmts(param: &str, stmts: &[PyStmt]) -> ParamUsage {
    let mut usage = ParamUsage::default();
    for s in stmts {
        scan_param_usage_stmt(param, s, &mut usage);
    }
    usage
}

fn scan_param_usage_stmt(param: &str, stmt: &PyStmt, usage: &mut ParamUsage) {
    match stmt {
        PyStmt::Assign { targets, value, .. } => {
            for t in targets {
                scan_param_usage_expr(param, t, usage);
            }
            scan_param_usage_expr(param, value, usage);
        }
        PyStmt::AugAssign { target, value, .. } => {
            scan_param_usage_expr(param, target, usage);
            scan_param_usage_expr(param, value, usage);
        }
        PyStmt::Return(Some(e)) | PyStmt::ExprStmt(e) => scan_param_usage_expr(param, e, usage),
        PyStmt::If {
            cond,
            then_body,
            elifs,
            else_body,
        } => {
            if matches!(cond, PyExpr::Var(v) if v == param) {
                usage.var_type.get_or_insert(VarType::Boolean);
            }
            scan_param_usage_expr(param, cond, usage);
            for s in then_body {
                scan_param_usage_stmt(param, s, usage);
            }
            for (ec, eb) in elifs {
                scan_param_usage_expr(param, ec, usage);
                for s in eb {
                    scan_param_usage_stmt(param, s, usage);
                }
            }
            for s in else_body {
                scan_param_usage_stmt(param, s, usage);
            }
        }
        PyStmt::While { cond, body } => {
            scan_param_usage_expr(param, cond, usage);
            for s in body {
                scan_param_usage_stmt(param, s, usage);
            }
        }
        PyStmt::For { iter, body, .. } => {
            scan_param_usage_expr(param, iter, usage);
            for s in body {
                scan_param_usage_stmt(param, s, usage);
            }
        }
        _ => {}
    }
}

fn scan_param_usage_expr(param: &str, expr: &PyExpr, usage: &mut ParamUsage) {
    match expr {
        PyExpr::Index { target, index } => {
            if let PyExpr::Index {
                target: inner,
                index: inner_idx,
            } = target.as_ref()
            {
                if matches!(inner.as_ref(), PyExpr::Var(v) if v == param) {
                    usage.is_array = true;
                    usage.is_matrix = true;
                }
                scan_param_usage_expr(param, inner_idx, usage);
            } else if matches!(target.as_ref(), PyExpr::Var(v) if v == param) {
                usage.is_array = true;
            }
            scan_param_usage_expr(param, target, usage);
            scan_param_usage_expr(param, index, usage);
        }
        PyExpr::Unary { op, expr: inner } => {
            if *op == UnaryOp::Not && matches!(inner.as_ref(), PyExpr::Var(v) if v == param) {
                usage.var_type.get_or_insert(VarType::Boolean);
            }
            scan_param_usage_expr(param, inner, usage);
        }
        PyExpr::Binary { op, left, right } => {
            let p_is_l = matches!(left.as_ref(), PyExpr::Var(v) if v == param);
            let p_is_r = matches!(right.as_ref(), PyExpr::Var(v) if v == param);
            if p_is_l || p_is_r {
                let other = if p_is_l {
                    right.as_ref()
                } else {
                    left.as_ref()
                };
                match op {
                    BinOp::Add if matches!(other, PyExpr::Str(_) | PyExpr::FStr(_)) => {
                        usage.var_type = Some(VarType::String);
                    }
                    BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div
                        if matches!(other, PyExpr::Float(_)) =>
                    {
                        usage.var_type = Some(VarType::Real);
                    }
                    BinOp::And | BinOp::Or => {
                        usage.var_type.get_or_insert(VarType::Boolean);
                    }
                    _ => {}
                }
            }
            scan_param_usage_expr(param, left, usage);
            scan_param_usage_expr(param, right, usage);
        }
        PyExpr::Compare { left, ops } => {
            for (_, rhs) in ops {
                if matches!(left.as_ref(), PyExpr::Var(v) if v == param) {
                    match rhs {
                        PyExpr::Str(_) | PyExpr::FStr(_) => usage.var_type = Some(VarType::String),
                        PyExpr::Float(_) => usage.var_type = Some(VarType::Real),
                        PyExpr::Bool(_) => usage.var_type = Some(VarType::Boolean),
                        _ => {}
                    }
                }
                if matches!(rhs, PyExpr::Var(v) if v == param) {
                    match left.as_ref() {
                        PyExpr::Str(_) | PyExpr::FStr(_) => usage.var_type = Some(VarType::String),
                        PyExpr::Float(_) => usage.var_type = Some(VarType::Real),
                        PyExpr::Bool(_) => usage.var_type = Some(VarType::Boolean),
                        _ => {}
                    }
                }
                scan_param_usage_expr(param, rhs, usage);
            }
            scan_param_usage_expr(param, left, usage);
        }
        PyExpr::Call { func, args, kwargs } => {
            scan_param_usage_expr(param, func, usage);
            for a in args {
                scan_param_usage_expr(param, a, usage);
            }
            for (_, v) in kwargs {
                scan_param_usage_expr(param, v, usage);
            }
        }
        PyExpr::FStr(parts) => {
            for p in parts {
                if let FStrPart::Interp { expr: e, .. } = p {
                    scan_param_usage_expr(param, e, usage);
                }
            }
        }
        PyExpr::List(items) | PyExpr::Tuple(items) => {
            for it in items {
                scan_param_usage_expr(param, it, usage);
            }
        }
        PyExpr::ListComp { elem, iter, .. } => {
            scan_param_usage_expr(param, elem, usage);
            scan_param_usage_expr(param, iter, usage);
        }
        PyExpr::Ternary {
            cond,
            then_expr,
            else_expr,
        } => {
            scan_param_usage_expr(param, cond, usage);
            scan_param_usage_expr(param, then_expr, usage);
            scan_param_usage_expr(param, else_expr, usage);
        }
        _ => {}
    }
}

fn collect_call_arg_types(
    stmts: &[PyStmt],
    target_fn: &str,
    vars: &HashMap<String, VarInfo>,
    sigs: &HashMap<String, FuncSig>,
    imports: &HashMap<String, String>,
    out: &mut Vec<Vec<VarInfo>>,
) {
    for s in stmts {
        match s {
            PyStmt::Assign { value, .. } | PyStmt::AugAssign { value, .. } => {
                collect_call_arg_types_expr(value, target_fn, vars, sigs, imports, out);
            }
            PyStmt::Return(Some(e)) | PyStmt::ExprStmt(e) => {
                collect_call_arg_types_expr(e, target_fn, vars, sigs, imports, out);
            }
            PyStmt::If {
                cond,
                then_body,
                elifs,
                else_body,
            } => {
                collect_call_arg_types_expr(cond, target_fn, vars, sigs, imports, out);
                collect_call_arg_types(then_body, target_fn, vars, sigs, imports, out);
                for (ec, eb) in elifs {
                    collect_call_arg_types_expr(ec, target_fn, vars, sigs, imports, out);
                    collect_call_arg_types(eb, target_fn, vars, sigs, imports, out);
                }
                collect_call_arg_types(else_body, target_fn, vars, sigs, imports, out);
            }
            PyStmt::While { cond, body } => {
                collect_call_arg_types_expr(cond, target_fn, vars, sigs, imports, out);
                collect_call_arg_types(body, target_fn, vars, sigs, imports, out);
            }
            PyStmt::For { iter, body, .. } => {
                collect_call_arg_types_expr(iter, target_fn, vars, sigs, imports, out);
                collect_call_arg_types(body, target_fn, vars, sigs, imports, out);
            }
            _ => {}
        }
    }
}

fn collect_call_arg_types_expr(
    expr: &PyExpr,
    target_fn: &str,
    vars: &HashMap<String, VarInfo>,
    sigs: &HashMap<String, FuncSig>,
    imports: &HashMap<String, String>,
    out: &mut Vec<Vec<VarInfo>>,
) {
    match expr {
        PyExpr::Call { func, args, kwargs } => {
            if matches!(func.as_ref(), PyExpr::Var(v) if v.eq_ignore_ascii_case(target_fn)) {
                let sample: Vec<VarInfo> = args
                    .iter()
                    .map(|a| {
                        if let PyExpr::Var(an) = a {
                            if let Some(info) = vars.get(&an.to_ascii_lowercase()) {
                                return *info;
                            }
                        }
                        VarInfo::scalar(infer_expr_type(a, vars, sigs, imports), false)
                    })
                    .collect();
                out.push(sample);
            }
            for a in args {
                collect_call_arg_types_expr(a, target_fn, vars, sigs, imports, out);
            }
            for (_, v) in kwargs {
                collect_call_arg_types_expr(v, target_fn, vars, sigs, imports, out);
            }
        }
        PyExpr::Binary { left, right, .. } => {
            collect_call_arg_types_expr(left, target_fn, vars, sigs, imports, out);
            collect_call_arg_types_expr(right, target_fn, vars, sigs, imports, out);
        }
        PyExpr::Unary { expr: e, .. } => {
            collect_call_arg_types_expr(e, target_fn, vars, sigs, imports, out);
        }
        PyExpr::Compare { left, ops } => {
            collect_call_arg_types_expr(left, target_fn, vars, sigs, imports, out);
            for (_, r) in ops {
                collect_call_arg_types_expr(r, target_fn, vars, sigs, imports, out);
            }
        }
        PyExpr::FStr(parts) => {
            for p in parts {
                if let FStrPart::Interp { expr: e, .. } = p {
                    collect_call_arg_types_expr(e, target_fn, vars, sigs, imports, out);
                }
            }
        }
        PyExpr::Index { target, index } => {
            collect_call_arg_types_expr(target, target_fn, vars, sigs, imports, out);
            collect_call_arg_types_expr(index, target_fn, vars, sigs, imports, out);
        }
        _ => {}
    }
}

fn collect_return_exprs<'a>(stmts: &'a [PyStmt], out: &mut Vec<&'a PyExpr>) {
    for s in stmts {
        match s {
            PyStmt::Return(Some(e)) => out.push(e),
            PyStmt::If {
                then_body,
                elifs,
                else_body,
                ..
            } => {
                collect_return_exprs(then_body, out);
                for (_, eb) in elifs {
                    collect_return_exprs(eb, out);
                }
                collect_return_exprs(else_body, out);
            }
            PyStmt::While { body, .. } | PyStmt::For { body, .. } => {
                collect_return_exprs(body, out);
            }
            _ => {}
        }
    }
}

fn expr_calls_func(expr: &PyExpr, fname: &str) -> bool {
    match expr {
        PyExpr::Call { func, args, kwargs } => {
            matches!(func.as_ref(), PyExpr::Var(v) if v.eq_ignore_ascii_case(fname))
                || args.iter().any(|a| expr_calls_func(a, fname))
                || kwargs.iter().any(|(_, v)| expr_calls_func(v, fname))
        }
        PyExpr::Binary { left, right, .. } => {
            expr_calls_func(left, fname) || expr_calls_func(right, fname)
        }
        PyExpr::Unary { expr: e, .. } => expr_calls_func(e, fname),
        PyExpr::Compare { left, ops } => {
            expr_calls_func(left, fname) || ops.iter().any(|(_, r)| expr_calls_func(r, fname))
        }
        PyExpr::Index { target, index } => {
            expr_calls_func(target, fname) || expr_calls_func(index, fname)
        }
        PyExpr::FStr(parts) => parts.iter().any(|p| match p {
            FStrPart::Literal(_) => false,
            FStrPart::Interp { expr: e, .. } => expr_calls_func(e, fname),
        }),
        PyExpr::Ternary {
            cond,
            then_expr,
            else_expr,
        } => {
            expr_calls_func(cond, fname)
                || expr_calls_func(then_expr, fname)
                || expr_calls_func(else_expr, fname)
        }
        _ => false,
    }
}

fn pick_return_var_name(local_vars: &HashMap<String, VarInfo>, params: &[PyParam]) -> String {
    let mut used: HashSet<String> = local_vars.keys().cloned().collect();
    for p in params {
        used.insert(p.name.to_ascii_lowercase());
    }
    for cand in ["result", "_result", "risultato", "_ret"] {
        if !used.contains(cand) {
            return cand.to_string();
        }
    }
    "_ret_val".to_string()
}

// =============================================================================
// 6. Comprehensive Unit & End-to-End Interpreter Tests
// =============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::eval::{Interpreter, StepResult};

    fn run_py(source: &str, inputs: &[&str]) -> Vec<String> {
        let prog = import_python(source).expect("Python import failed");
        let mut interp = Interpreter::start(&prog);
        let mut in_idx = 0usize;
        loop {
            match interp.step(&prog) {
                StepResult::Continue | StepResult::BreakpointHit(_) => {}
                StepResult::WaitingInput => {
                    let val = inputs
                        .get(in_idx)
                        .unwrap_or_else(|| panic!("Missing test input #{in_idx}"));
                    in_idx += 1;
                    interp.submit_input(val).unwrap();
                }
                StepResult::Finished => break,
                StepResult::Error(e) => panic!("Runtime error executing imported Python: {e}"),
            }
        }
        interp.console.into_iter().map(|c| c.text).collect()
    }

    #[test]
    fn imports_and_executes_sum_loop_with_input_prompt() {
        let py = r#"
"""Calculate the sum of 1..n."""
# Read n from user
n = int(input("Enter n: "))
total = 0
for i in range(1, n + 1):
    total += i
print("Sum =", total)
"#;
        let out = run_py(py, &["5"]);
        assert_eq!(out[0], "Enter n: ");
        assert_eq!(out.last().unwrap(), "Sum = 15");
    }

    #[test]
    fn imports_and_executes_if_elif_else_and_logical_ops() {
        let py = r#"
def classify(score: int) -> str:
    if score >= 90:
        grade = "A"
    elif score >= 75 and not score >= 90:
        grade = "B"
    elif score >= 60 or score == 59:
        grade = "C"
    else:
        grade = "F"
    return grade

print(classify(95), classify(80), classify(59), classify(40), sep="-")
"#;
        let out = run_py(py, &[]);
        assert_eq!(out.last().unwrap(), "A-B-C-F");
    }

    #[test]
    fn imports_and_executes_while_loop_and_augmented_assigns() {
        let py = r#"
x = 1
total = 0
while x <= 5:
    total += x
    x += 1

a = 20
a -= 4
a *= 2
a //= 4
a %= 5
p = 2 ** 4
print(total, a, p)
"#;
        let out = run_py(py, &[]);
        // total = 15, a: 20 -> 16 -> 32 -> 8 -> 3, p = 16
        assert_eq!(out.last().unwrap(), "15 3 16");
    }

    #[test]
    fn imports_and_executes_for_range_positive_and_negative_steps() {
        let py = r#"
s1 = 0
for i in range(10):
    s1 += i

s2 = 0
for i in range(2, 10, 2):
    s2 += i

s3 = 0
for i in range(10, 0, -1):
    s3 += i

s4 = 0
for i in range(10, 0, -2):
    s4 += i

s5 = 0
for i in range(5, -1, -1):
    s5 += i

print(s1, s2, s3, s4, s5)
"#;
        // Verify range(10) simplified to 0..9 inclusive
        let prog = import_python(py).unwrap();
        let has_simplified_range = prog.functions[0].body.iter().any(|s| {
            matches!(
                &s.kind,
                StmtKind::For {
                    start,
                    end,
                    direction: ForDirection::Increasing,
                    step,
                    ..
                } if start == "0" && end == "9" && step == "1"
            )
        });
        assert!(has_simplified_range, "range(10) should simplify to 0..9");

        let has_decreasing_step2 = prog.functions[0].body.iter().any(|s| {
            matches!(
                &s.kind,
                StmtKind::For {
                    start,
                    end,
                    direction: ForDirection::Decreasing,
                    step,
                    ..
                } if start == "10" && end == "1" && step == "2"
            )
        });
        assert!(
            has_decreasing_step2,
            "range(10, 0, -2) should map to Decreasing 10..1 step 2"
        );

        let out = run_py(py, &[]);
        // s1 = 0..9 = 45
        // s2 = 2+4+6+8 = 20
        // s3 = 10..1 = 55
        // s4 = 10+8+6+4+2 = 30
        // s5 = 5+4+3+2+1+0 = 15
        assert_eq!(out.last().unwrap(), "45 20 55 30 15");
    }

    #[test]
    fn imports_and_executes_1d_arrays_and_2d_matrices() {
        let py = r#"
n = 4
a = [0] * n
for i in range(n):
    a[i] = (i + 1) * 10

b = [1, 2, 3, 4]
total_1d = 0
for i in range(len(a)):
    total_1d += a[i] + b[i]

rows = 2
cols = 3
m = [[0] * cols for _ in range(rows)]
for r in range(len(m)):
    for c in range(len(m[0])):
        m[r][c] = r * cols + c + 1

m[1][2] += 10
total_2d = 0
for r in range(rows):
    for c in range(cols):
        total_2d += m[r][c]

print(total_1d, total_2d)
"#;
        // Verify native 2D matrix Declare has array_size = rows and array_cols = cols
        let prog = import_python(py).unwrap();
        let has_native_matrix = prog.functions[0].body.iter().any(|s| {
            matches!(
                &s.kind,
                StmtKind::Declare {
                    names,
                    is_array: true,
                    array_size,
                    array_cols,
                    ..
                } if names == &vec!["m".to_string()] && array_size == "rows" && array_cols == "cols"
            )
        });
        assert!(has_native_matrix, "Expected native 2D matrix Declare for m");

        let out = run_py(py, &[]);
        // total_1d = (10+20+30+40) + (1+2+3+4) = 110
        // total_2d = (1+2+3+4+5+6) + 10 = 31
        assert_eq!(out.last().unwrap(), "110 31");
    }

    #[test]
    fn imports_and_executes_tuple_swap_and_bubble_sort() {
        let py = r#"
x = 10
y = 25
x, y = y, x

arr = [5, 1, 4, 2, 8]
for i in range(len(arr)):
    for j in range(0, len(arr) - i - 1):
        if arr[j] > arr[j + 1]:
            arr[j], arr[j + 1] = arr[j + 1], arr[j]

print(x, y, arr[0], arr[1], arr[2], arr[3], arr[4])
"#;
        let out = run_py(py, &[]);
        assert_eq!(out.last().unwrap(), "25 10 1 2 4 5 8");
    }

    #[test]
    fn imports_and_executes_recursive_factorial_and_fibonacci() {
        let py = r#"
def fact(n: int) -> int:
    if n <= 1:
        return 1
    return n * fact(n - 1)

def fib(n):
    if n <= 1:
        return n
    return fib(n - 1) + fib(n - 2)

print(fact(5), fib(7))
"#;
        let out = run_py(py, &[]);
        assert_eq!(out.last().unwrap(), "120 13");
    }

    #[test]
    fn imports_and_executes_fstrings_end_empty_and_math_builtins() {
        let py = r#"
import math

s = 42
name = "Alice"
val: float = math.sqrt(81) + abs(-3.5)
flag = True
if flag and len(name) == 5:
    print("A", end="")
    print("B")
    print(f"Sum = {s}, val = {val:.1f}, len = {len(name)}")
"#;
        let out = run_py(py, &[]);
        assert_eq!(out[0], "AB");
        assert_eq!(out[1], "Sum = 42, val = 12.5, len = 5");
    }

    #[test]
    fn supports_tabs_two_spaces_comments_in_strings_and_type_annotations() {
        let py = concat!(
            "# Leading comment\n",
            "def add_real(a: float, b: float) -> float:\n",
            "\t\"\"\"Docstring with # hash inside.\"\"\"\n",
            "\treturn a + b\n",
            "\n",
            "msg: str = \"color #ff00aa\"\n",
            "r: float = add_real(1.5, 2.25)\n",
            "if r > 3.0:\n",
            "  print(msg, r)\n",
        );
        let out = run_py(py, &[]);
        assert_eq!(out.last().unwrap(), "color #ff00aa 3.75");
    }

    #[test]
    fn imports_and_executes_early_returns_in_elif_and_chained_comparisons() {
        let py = r#"
def sign(x: int) -> int:
    if x < 0:
        return -1
    elif x == 0:
        return 0
    return 1

def in_range(v: int) -> bool:
    return 0 <= v < 10

def mixed_early(x: int) -> int:
    y = 0
    if x < 0:
        y = -x
    elif x == 0:
        return 99
    return y + x + 1

print(sign(-5), sign(0), sign(7), in_range(5), in_range(10), mixed_early(-3), mixed_early(0), mixed_early(4))
"#;
        let out = run_py(py, &[]);
        // sign: -1, 0, 1
        // in_range: true, false
        // mixed_early(-3): y=3, return 3 + (-3) + 1 = 1
        // mixed_early(0): return 99
        // mixed_early(4): y=0, return 0 + 4 + 1 = 5
        assert_eq!(out.last().unwrap(), "-1 0 1 true false 1 99 5");
    }

    #[test]
    fn imports_and_executes_matrix_literal_function_and_for_each() {
        let py = r#"
from math import sqrt as sq

def trace(mat):
    s = 0
    for i in range(len(mat)):
        s += mat[i][i]
    return s

grid = [
    [1, 2, 3],
    [4, 5, 6],
    [7, 8, 9],
]
tr = trace(grid)

nums = [3, 4, 5]
acc = 0
for v in nums:
    acc += v

hyp = sq(3 ** 2 + 4 ** 2)
print(f'tr={tr}, cols={len(grid[0])}, acc={acc}, hyp={hyp:.1f}')
"#;
        let out = run_py(py, &[]);
        // tr = 1+5+9 = 15, cols = 3, acc = 12, hyp = 5.0
        assert_eq!(out.last().unwrap(), "tr=15, cols=3, acc=12, hyp=5.0");
    }

    #[test]
    fn imports_and_executes_do_while_idiom_and_precedence_edge_cases() {
        let py = r#"
# Unary minus vs power: -2 ** 2 == -4 in Python
a = -2 ** 2
# not binds looser than comparison in Python
ok = not 3 == 4
# FlowgoCraft do-while idiom
cnt = 0
while True:
    cnt += 1
    if not (cnt < 3): break

# Simultaneous tuple assignment (Fibonacci step)
f0, f1 = 0, 1
for _ in range(6):
    f0, f1 = f1, f0 + f1

# Quotes inside f-string
who = "Ada"
quoted = f'Hi "{who}"'
print(a, ok, cnt, f0, quoted)
"#;
        let out = run_py(py, &[]);
        assert_eq!(out.last().unwrap(), "-4 true 3 8 Hi \"Ada\"");
    }

    #[test]
    fn supports_float_and_string_inputs_and_name_main_guard() {
        let py = r#"
def greet(who: str) -> str:
    return "Hi " + who

if __name__ == "__main__":
    name = input("Name?")
    price = float(input("Price?"))
    print(greet(name), price * 2)
"#;
        let out = run_py(py, &["Bob", "4.5"]);
        assert_eq!(out[0], "Name?");
        assert_eq!(out[2], "Price?");
        assert_eq!(out.last().unwrap(), "Hi Bob 9.0");
    }

    #[test]
    fn supports_def_main_pattern_without_infinite_recursion() {
        let py = r#"
def double(x: int) -> int:
    return x * 2

def main():
    v = double(21)
    print(v)

if __name__ == "__main__":
    main()
"#;
        let out = run_py(py, &[]);
        assert_eq!(out.last().unwrap(), "42");
    }

    #[test]
    fn rejects_empty_comment_only_and_invalid_syntax() {
        assert!(import_python("").is_err());
        assert!(import_python("   \n# just a comment\n\n").is_err());
        assert!(import_python("import math\n").is_err());
        assert!(import_python("if x > 0\n    print(x)\n").is_err());
        assert!(import_python("elif x > 0:\n    print(x)\n").is_err());
        assert!(import_python("x = \"unterminated\n").is_err());
        assert!(import_python("if True:\nprint(1)\n").is_err());
    }
}
