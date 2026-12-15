use crate::model::{ForDirection, Function, Parameter, Program, Statement, StmtKind, VarType};
use std::collections::HashSet;

/// Importa un file sorgente C++ (`.cpp`) convertendolo in un diagramma di flusso Flowgorithm.
pub fn import_cpp(source: &str) -> Result<Program, String> {
    let cleaned = strip_preprocessor_and_block_comments(source);
    let tokens = lex_cpp(&cleaned);
    let mut parser = CppParser {
        tokens,
        pos: 0,
        program: Program::new(),
        declared_in_func: HashSet::new(),
    };
    parser.program.functions.clear();
    parser.parse_translation_unit()?;
    if parser.program.functions.is_empty() {
        return Err("Nessuna funzione trovata nel file C++ (atteso almeno `int main()`).".into());
    }
    // Porta Main in posizione 0 se presente altrove
    if let Some(idx) = parser
        .program
        .functions
        .iter()
        .position(|f| f.name.eq_ignore_ascii_case("Main"))
    {
        if idx != 0 {
            let main_fn = parser.program.functions.remove(idx);
            parser.program.functions.insert(0, main_fn);
        }
    }
    Ok(parser.program)
}

fn strip_preprocessor_and_block_comments(src: &str) -> String {
    let mut out = String::with_capacity(src.len());
    let chars: Vec<char> = src.chars().collect();
    let mut i = 0;
    let mut line_start = true;
    while i < chars.len() {
        let c = chars[i];
        // Stringa letterale: copia intatta
        if c == '"' {
            out.push(c);
            i += 1;
            while i < chars.len() {
                let sc = chars[i];
                out.push(sc);
                i += 1;
                if sc == '\\' && i < chars.len() {
                    out.push(chars[i]);
                    i += 1;
                } else if sc == '"' {
                    break;
                }
            }
            line_start = false;
            continue;
        }
        // Carattere letterale: copia intatto (evita che '"' o '#' o '/' confondano lo stripping)
        if c == '\'' {
            out.push(c);
            i += 1;
            while i < chars.len() {
                let sc = chars[i];
                out.push(sc);
                i += 1;
                if sc == '\\' && i < chars.len() {
                    out.push(chars[i]);
                    i += 1;
                } else if sc == '\'' {
                    break;
                }
            }
            line_start = false;
            continue;
        }
        // Direttiva #include / #define / #pragma
        if line_start && c == '#' {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            continue;
        }
        // Commento a blocco /* ... */
        if c == '/' && chars.get(i + 1) == Some(&'*') {
            i += 2;
            while i + 1 < chars.len() && !(chars[i] == '*' && chars[i + 1] == '/') {
                i += 1;
            }
            i = (i + 2).min(chars.len());
            out.push(' ');
            continue;
        }
        // Commento di riga // ...
        if c == '/' && chars.get(i + 1) == Some(&'/') {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if c == '\n' {
            line_start = true;
        } else if !c.is_whitespace() {
            line_start = false;
        }
        out.push(c);
        i += 1;
    }
    out
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum CppTok {
    Ident(String),
    Number(String),
    Str(String),
    Char(String),
    Sym(String),
}

fn lex_cpp(src: &str) -> Vec<CppTok> {
    let chars: Vec<char> = src.chars().collect();
    let mut i = 0;
    let mut out = Vec::new();
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        if c == '"' {
            i += 1;
            let mut s = String::new();
            while i < chars.len() {
                if chars[i] == '\\' && i + 1 < chars.len() {
                    let next = chars[i + 1];
                    match next {
                        'n' => s.push_str("\\n"),
                        't' => s.push_str("\\t"),
                        '"' => s.push('"'),
                        '\\' => s.push('\\'),
                        other => s.push(other),
                    }
                    i += 2;
                } else if chars[i] == '"' {
                    i += 1;
                    break;
                } else {
                    s.push(chars[i]);
                    i += 1;
                }
            }
            out.push(CppTok::Str(s));
            continue;
        }
        if c == '\'' {
            i += 1;
            let mut s = String::new();
            while i < chars.len() && chars[i] != '\'' {
                if chars[i] == '\\' && i + 1 < chars.len() {
                    match chars[i + 1] {
                        'n' => s.push_str("\\n"),
                        't' => s.push_str("\\t"),
                        other => s.push(other),
                    }
                    i += 2;
                } else {
                    s.push(chars[i]);
                    i += 1;
                }
            }
            if i < chars.len() {
                i += 1;
            }
            out.push(CppTok::Char(s));
            continue;
        }
        if c.is_ascii_digit() {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                i += 1;
            }
            out.push(CppTok::Number(chars[start..i].iter().collect()));
            continue;
        }
        if c.is_alphabetic() || c == '_' {
            let start = i;
            while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let w: String = chars[start..i].iter().collect();
            // Salta prefisso std::
            if w == "std" && chars.get(i) == Some(&':') && chars.get(i + 1) == Some(&':') {
                i += 2;
                continue;
            }
            out.push(CppTok::Ident(w));
            continue;
        }
        // Operatori a 2 caratteri
        let two = chars.get(i + 1).map(|&c2| format!("{c}{c2}"));
        if let Some(ref s2) = two {
            if matches!(
                s2.as_str(),
                "<<" | ">>"
                    | "=="
                    | "!="
                    | "<="
                    | ">="
                    | "&&"
                    | "||"
                    | "++"
                    | "--"
                    | "+="
                    | "-="
                    | "*="
                    | "/="
                    | "%="
                    | "::"
            ) {
                out.push(CppTok::Sym(s2.clone()));
                i += 2;
                continue;
            }
        }
        out.push(CppTok::Sym(c.to_string()));
        i += 1;
    }
    out
}

struct CppParser {
    tokens: Vec<CppTok>,
    pos: usize,
    program: Program,
    declared_in_func: HashSet<String>,
}

impl CppParser {
    fn peek(&self) -> Option<&CppTok> {
        self.tokens.get(self.pos)
    }

    fn peek_ident(&self) -> Option<&str> {
        match self.peek() {
            Some(CppTok::Ident(s)) => Some(s.as_str()),
            _ => None,
        }
    }

    fn is_sym(&self, s: &str) -> bool {
        matches!(self.peek(), Some(CppTok::Sym(x)) if x == s)
    }

    fn eat_sym(&mut self, s: &str) -> bool {
        if self.is_sym(s) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn parse_cpp_type(&mut self) -> Option<Option<VarType>> {
        let save = self.pos;
        let mut saw_int_modifier = false;
        // Salta eventuali qualificatori const / unsigned / long / short
        while let Some(kw) = self.peek_ident() {
            match kw {
                "const" | "static" => self.pos += 1,
                "unsigned" | "signed" | "short" | "long" => {
                    saw_int_modifier = true;
                    self.pos += 1;
                }
                _ => break,
            }
        }
        let vt = match self.peek_ident() {
            Some("void") => {
                self.pos += 1;
                Some(None)
            }
            Some("int" | "size_t") => {
                self.pos += 1;
                Some(Some(VarType::Integer))
            }
            Some("float" | "double") => {
                self.pos += 1;
                Some(Some(VarType::Real))
            }
            Some("string" | "char") => {
                self.pos += 1;
                Some(Some(VarType::String))
            }
            Some("bool") => {
                self.pos += 1;
                Some(Some(VarType::Boolean))
            }
            _ if saw_int_modifier => Some(Some(VarType::Integer)),
            _ => {
                self.pos = save;
                None
            }
        };
        vt
    }

    fn parse_translation_unit(&mut self) -> Result<(), String> {
        while self.pos < self.tokens.len() {
            // Salta `using namespace std;`
            if self.peek_ident() == Some("using") {
                self.skip_until_semicolon();
                continue;
            }
            let save = self.pos;
            if let Some(ret_type) = self.parse_cpp_type() {
                if let Some(CppTok::Ident(name)) = self.peek().cloned() {
                    self.pos += 1;
                    if self.eat_sym("(") {
                        let params = self.parse_params();
                        if self.eat_sym(";") {
                            // Prototipo di funzione, ignora
                            continue;
                        }
                        if self.eat_sym("{") {
                            let is_main = name.eq_ignore_ascii_case("main");
                            let fn_name = if is_main { "Main".to_string() } else { name };
                            let fn_ret = if is_main { None } else { ret_type };
                            let ret_var = if fn_ret.is_some() {
                                "risultato".to_string()
                            } else {
                                String::new()
                            };
                            self.declared_in_func.clear();
                            for p in &params {
                                self.declared_in_func.insert(p.name.to_ascii_lowercase());
                            }
                            let body = self.parse_block_contents(is_main, &ret_var)?;
                            self.program.functions.push(Function {
                                name: fn_name,
                                params,
                                return_type: fn_ret,
                                return_var: ret_var,
                                body,
                            });
                            continue;
                        }
                    }
                }
            }
            self.pos = save + 1;
        }
        Ok(())
    }

    fn parse_params(&mut self) -> Vec<Parameter> {
        let mut params = Vec::new();
        while self.pos < self.tokens.len() && !self.is_sym(")") {
            if let Some(Some(vt)) = self.parse_cpp_type() {
                self.eat_sym("&"); // ignora passaggio per riferimento nel prototipo
                if let Some(CppTok::Ident(pname)) = self.peek().cloned() {
                    self.pos += 1;
                    let mut is_array = false;
                    let mut is_matrix = false;
                    if self.eat_sym("[") {
                        is_array = true;
                        while self.pos < self.tokens.len() && !self.is_sym("]") {
                            self.pos += 1;
                        }
                        self.eat_sym("]");
                        if self.eat_sym("[") {
                            is_matrix = true;
                            while self.pos < self.tokens.len() && !self.is_sym("]") {
                                self.pos += 1;
                            }
                            self.eat_sym("]");
                        }
                    }
                    params.push(Parameter {
                        name: pname,
                        var_type: vt,
                        is_array,
                        is_matrix,
                    });
                }
            } else {
                self.pos += 1;
            }
            self.eat_sym(",");
        }
        self.eat_sym(")");
        params
    }

    fn parse_block_contents(
        &mut self,
        is_main: bool,
        ret_var: &str,
    ) -> Result<Vec<Statement>, String> {
        let (stmts, _) = self.parse_block_contents_ex(is_main, ret_var)?;
        Ok(stmts)
    }

    fn parse_block_contents_ex(
        &mut self,
        is_main: bool,
        ret_var: &str,
    ) -> Result<(Vec<Statement>, bool), String> {
        let mut stmts = Vec::new();
        let mut returned = false;
        while self.pos < self.tokens.len() && !self.is_sym("}") {
            let (mut parsed, stmt_returns, if_true_returns_no_else) =
                self.parse_statement_ex(is_main, ret_var)?;
            if !returned {
                if if_true_returns_no_else && parsed.len() == 1 {
                    let (rest, rest_returns) = self.parse_block_contents_ex(is_main, ret_var)?;
                    if let Some(StmtKind::If { false_branch, .. }) =
                        parsed.first_mut().map(|s| &mut s.kind)
                    {
                        *false_branch = rest;
                    }
                    stmts.append(&mut parsed);
                    return Ok((stmts, rest_returns));
                }
                stmts.append(&mut parsed);
                if stmt_returns {
                    returned = true;
                }
            }
        }
        self.eat_sym("}");
        Ok((stmts, returned))
    }

    fn parse_block_or_single_ex(
        &mut self,
        is_main: bool,
        ret_var: &str,
    ) -> Result<(Vec<Statement>, bool), String> {
        if self.eat_sym("{") {
            self.parse_block_contents_ex(is_main, ret_var)
        } else {
            let (stmts, returns, _) = self.parse_statement_ex(is_main, ret_var)?;
            Ok((stmts, returns))
        }
    }

    fn parse_block_or_single(
        &mut self,
        is_main: bool,
        ret_var: &str,
    ) -> Result<Vec<Statement>, String> {
        let (stmts, _) = self.parse_block_or_single_ex(is_main, ret_var)?;
        Ok(stmts)
    }

    /// Restituisce `(istruzioni, termina_sempre_con_return, if_senza_else_che_ritorna_nel_ramo_vero)`.
    fn parse_statement_ex(
        &mut self,
        is_main: bool,
        ret_var: &str,
    ) -> Result<(Vec<Statement>, bool, bool), String> {
        if self.eat_sym(";") {
            return Ok((Vec::new(), false, false));
        }
        if self.is_sym("{") {
            self.pos += 1;
            let (stmts, ret) = self.parse_block_contents_ex(is_main, ret_var)?;
            return Ok((stmts, ret, false));
        }

        // Parole chiave di controllo
        match self.peek_ident() {
            Some("if") => return self.parse_if(is_main, ret_var),
            Some("while") => {
                return self
                    .parse_while(is_main, ret_var)
                    .map(|s| (s, false, false))
            }
            Some("do") => return self.parse_do(is_main, ret_var).map(|s| (s, false, false)),
            Some("for") => return self.parse_for(is_main, ret_var).map(|s| (s, false, false)),
            Some("return") => {
                self.pos += 1;
                let expr_toks = self.collect_until_semicolon();
                if is_main || expr_toks.is_empty() || ret_var.is_empty() {
                    return Ok((Vec::new(), true, false));
                }
                let id = self.program.alloc_id();
                return Ok((
                    vec![Statement::new(
                        id,
                        StmtKind::Assign {
                            variable: ret_var.to_string(),
                            expression: tokens_to_expr(&expr_toks),
                        },
                    )],
                    true,
                    false,
                ));
            }
            Some("cin") => return self.parse_cin().map(|s| (s, false, false)),
            Some("cout") => return self.parse_cout().map(|s| (s, false, false)),
            Some("system") => {
                self.skip_until_semicolon();
                return Ok((Vec::new(), false, false));
            }
            Some("swap") => return self.parse_swap().map(|s| (s, false, false)),
            _ => {}
        }

        // Dichiarazione di variabili/array?
        let save = self.pos;
        if let Some(Some(vt)) = self.parse_cpp_type() {
            return self.parse_declaration(vt).map(|s| (s, false, false));
        }
        self.pos = save;

        // Assegnazione, incremento/decremento o chiamata funzione
        let line_toks = self.collect_until_semicolon();
        Ok((self.parse_expr_statement(&line_toks), false, false))
    }

    fn parse_declaration(&mut self, var_type: VarType) -> Result<Vec<Statement>, String> {
        let mut out = Vec::new();
        let mut scalar_names = Vec::new();
        let mut init_assigns: Vec<(String, String)> = Vec::new();

        while self.pos < self.tokens.len() && !self.is_sym(";") {
            let Some(CppTok::Ident(name)) = self.peek().cloned() else {
                self.pos += 1;
                continue;
            };
            self.pos += 1;
            self.declared_in_func.insert(name.to_ascii_lowercase());

            if self.eat_sym("[") {
                let mut size_toks = Vec::new();
                while self.pos < self.tokens.len() && !self.is_sym("]") {
                    size_toks.push(self.tokens[self.pos].clone());
                    self.pos += 1;
                }
                self.eat_sym("]");
                let mut size_expr = if size_toks.is_empty() {
                    "10".to_string()
                } else {
                    tokens_to_expr(&size_toks)
                };
                // Eventuale seconda dimensione per Matrice 2D: `int m[r][c];`
                let mut cols_expr = String::new();
                if self.eat_sym("[") {
                    let mut col_toks = Vec::new();
                    while self.pos < self.tokens.len() && !self.is_sym("]") {
                        col_toks.push(self.tokens[self.pos].clone());
                        self.pos += 1;
                    }
                    self.eat_sym("]");
                    cols_expr = if col_toks.is_empty() {
                        "10".to_string()
                    } else {
                        tokens_to_expr(&col_toks)
                    };
                }
                // Eventuale inizializzatore `= { ... }` (1D e 2D `{{...}, {...}}`)
                if self.eat_sym("=") && self.eat_sym("{") {
                    if cols_expr.is_empty() {
                        let mut idx = 0usize;
                        let mut elem_toks = Vec::new();
                        let mut brace_depth = 0i32;
                        while self.pos < self.tokens.len() {
                            if brace_depth == 0 && self.is_sym("}") {
                                break;
                            }
                            if self.is_sym("{") {
                                brace_depth += 1;
                                self.pos += 1;
                            } else if self.is_sym("}") {
                                brace_depth -= 1;
                                self.pos += 1;
                            } else if brace_depth == 0 && self.eat_sym(",") {
                                if !elem_toks.is_empty() {
                                    init_assigns.push((
                                        format!("{name}[{idx}]"),
                                        tokens_to_expr(&elem_toks),
                                    ));
                                    elem_toks.clear();
                                    idx += 1;
                                }
                            } else {
                                elem_toks.push(self.tokens[self.pos].clone());
                                self.pos += 1;
                            }
                        }
                        if !elem_toks.is_empty() {
                            init_assigns
                                .push((format!("{name}[{idx}]"), tokens_to_expr(&elem_toks)));
                            idx += 1;
                        }
                        if size_toks.is_empty() && idx > 0 {
                            size_expr = idx.to_string();
                        }
                        self.eat_sym("}");
                    } else {
                        let mut row_idx = 0usize;
                        let mut col_idx = 0usize;
                        let mut elem_toks = Vec::new();
                        let mut brace_depth = 0i32;
                        while self.pos < self.tokens.len() {
                            if brace_depth == 0 && self.is_sym("}") {
                                break;
                            }
                            if self.is_sym("{") {
                                brace_depth += 1;
                                self.pos += 1;
                            } else if self.is_sym("}") {
                                if brace_depth == 1 {
                                    if !elem_toks.is_empty() {
                                        init_assigns.push((
                                            format!("{name}[{row_idx}][{col_idx}]"),
                                            tokens_to_expr(&elem_toks),
                                        ));
                                        elem_toks.clear();
                                    }
                                    row_idx += 1;
                                    col_idx = 0;
                                }
                                brace_depth -= 1;
                                self.pos += 1;
                            } else if brace_depth == 1 && self.eat_sym(",") {
                                if !elem_toks.is_empty() {
                                    init_assigns.push((
                                        format!("{name}[{row_idx}][{col_idx}]"),
                                        tokens_to_expr(&elem_toks),
                                    ));
                                    elem_toks.clear();
                                    col_idx += 1;
                                }
                            } else if brace_depth == 0 && self.eat_sym(",") {
                                // separatore tra righe `{...}, {...}`
                            } else {
                                elem_toks.push(self.tokens[self.pos].clone());
                                self.pos += 1;
                            }
                        }
                        if size_toks.is_empty() && row_idx > 0 {
                            size_expr = row_idx.to_string();
                        }
                        self.eat_sym("}");
                    }
                }
                let id = self.program.alloc_id();
                out.push(Statement::new(
                    id,
                    StmtKind::Declare {
                        names: vec![name],
                        var_type,
                        is_array: true,
                        array_size: size_expr,
                        array_cols: cols_expr,
                    },
                ));
            } else {
                scalar_names.push(name.clone());
                if self.eat_sym("=") {
                    let mut expr_toks = Vec::new();
                    let mut depth = 0i32;
                    while self.pos < self.tokens.len() {
                        if depth == 0 && (self.is_sym(",") || self.is_sym(";")) {
                            break;
                        }
                        if self.is_sym("(") || self.is_sym("[") {
                            depth += 1;
                        } else if self.is_sym(")") || self.is_sym("]") {
                            depth -= 1;
                        }
                        expr_toks.push(self.tokens[self.pos].clone());
                        self.pos += 1;
                    }
                    if !expr_toks.is_empty() {
                        init_assigns.push((name, tokens_to_expr(&expr_toks)));
                    }
                }
            }
            self.eat_sym(",");
        }
        self.eat_sym(";");

        if !scalar_names.is_empty() {
            let id = self.program.alloc_id();
            out.insert(
                0,
                Statement::new(
                    id,
                    StmtKind::Declare {
                        names: scalar_names,
                        var_type,
                        is_array: false,
                        array_size: String::new(),
                        array_cols: String::new(),
                    },
                ),
            );
        }
        for (v, e) in init_assigns {
            let id = self.program.alloc_id();
            out.push(Statement::new(
                id,
                StmtKind::Assign {
                    variable: v,
                    expression: e,
                },
            ));
        }
        Ok(out)
    }

    fn parse_cin(&mut self) -> Result<Vec<Statement>, String> {
        self.pos += 1; // salta `cin`
        let mut out = Vec::new();
        while self.pos < self.tokens.len() && !self.is_sym(";") {
            if self.eat_sym(">>") {
                let mut target_toks = Vec::new();
                while self.pos < self.tokens.len() && !self.is_sym(">>") && !self.is_sym(";") {
                    target_toks.push(self.tokens[self.pos].clone());
                    self.pos += 1;
                }
                let var = tokens_to_expr(&target_toks);
                if !var.is_empty() {
                    let id = self.program.alloc_id();
                    out.push(Statement::new(id, StmtKind::Input { variable: var }));
                }
            } else {
                self.pos += 1;
            }
        }
        self.eat_sym(";");
        Ok(out)
    }

    fn parse_cout(&mut self) -> Result<Vec<Statement>, String> {
        self.pos += 1; // salta `cout`
        let mut out = Vec::new();
        let mut parts: Vec<String> = Vec::new();

        while self.pos < self.tokens.len() && !self.is_sym(";") {
            if self.eat_sym("<<") {
                let mut seg = Vec::new();
                let mut depth = 0i32;
                while self.pos < self.tokens.len() {
                    if depth == 0 && (self.is_sym("<<") || self.is_sym(";")) {
                        break;
                    }
                    if self.is_sym("(") || self.is_sym("[") {
                        depth += 1;
                    } else if self.is_sym(")") || self.is_sym("]") {
                        depth -= 1;
                    }
                    seg.push(self.tokens[self.pos].clone());
                    self.pos += 1;
                }
                let is_endl = seg.len() == 1
                    && (matches!(&seg[0], CppTok::Ident(s) if s == "endl")
                        || matches!(&seg[0], CppTok::Str(s) if s == "\\n")
                        || matches!(&seg[0], CppTok::Char(s) if s == "\\n"));
                if is_endl {
                    let expr = if parts.is_empty() {
                        "\"\"".to_string()
                    } else {
                        parts.join(" & ")
                    };
                    let id = self.program.alloc_id();
                    out.push(Statement::new(
                        id,
                        StmtKind::Output {
                            expression: expr,
                            newline: true,
                        },
                    ));
                    parts.clear();
                } else if !seg.is_empty() {
                    parts.push(tokens_to_expr(&seg));
                }
            } else {
                self.pos += 1;
            }
        }
        self.eat_sym(";");

        if !parts.is_empty() {
            let id = self.program.alloc_id();
            out.push(Statement::new(
                id,
                StmtKind::Output {
                    expression: parts.join(" & "),
                    newline: false,
                },
            ));
        }
        Ok(out)
    }

    fn parse_swap(&mut self) -> Result<Vec<Statement>, String> {
        self.pos += 1; // salta `swap`
        let inner = self.collect_paren_group();
        self.eat_sym(";");
        let mut comma = None;
        let mut depth = 0i32;
        for (i, t) in inner.iter().enumerate() {
            match t {
                CppTok::Sym(s) if s == "(" || s == "[" => depth += 1,
                CppTok::Sym(s) if s == ")" || s == "]" => depth -= 1,
                CppTok::Sym(s) if s == "," && depth == 0 => {
                    comma = Some(i);
                    break;
                }
                _ => {}
            }
        }
        let Some(cidx) = comma else {
            return Ok(Vec::new());
        };
        let a = tokens_to_expr(&inner[..cidx]);
        let b = tokens_to_expr(&inner[cidx + 1..]);
        let mut out = Vec::new();
        if self.declared_in_func.insert("temp".into()) {
            let id = self.program.alloc_id();
            out.push(Statement::new(
                id,
                StmtKind::Declare {
                    names: vec!["temp".into()],
                    var_type: VarType::Integer,
                    is_array: false,
                    array_size: String::new(),
                    array_cols: String::new(),
                },
            ));
        }
        let id1 = self.program.alloc_id();
        let id2 = self.program.alloc_id();
        let id3 = self.program.alloc_id();
        out.push(Statement::new(
            id1,
            StmtKind::Assign {
                variable: "temp".into(),
                expression: a.clone(),
            },
        ));
        out.push(Statement::new(
            id2,
            StmtKind::Assign {
                variable: a,
                expression: b.clone(),
            },
        ));
        out.push(Statement::new(
            id3,
            StmtKind::Assign {
                variable: b,
                expression: "temp".into(),
            },
        ));
        Ok(out)
    }

    fn parse_if(
        &mut self,
        is_main: bool,
        ret_var: &str,
    ) -> Result<(Vec<Statement>, bool, bool), String> {
        self.pos += 1; // salta `if`
        let cond_toks = self.collect_paren_group();
        let (true_branch, true_returns) = self.parse_block_or_single_ex(is_main, ret_var)?;
        let (has_else, false_branch, false_returns) = if self.peek_ident() == Some("else") {
            self.pos += 1;
            let (fb, fr) = self.parse_block_or_single_ex(is_main, ret_var)?;
            (true, fb, fr)
        } else {
            (false, Vec::new(), false)
        };
        let id = self.program.alloc_id();
        let always_returns = has_else && true_returns && false_returns;
        let true_returns_no_else = !has_else && true_returns;
        Ok((
            vec![Statement::new(
                id,
                StmtKind::If {
                    condition: tokens_to_expr(&cond_toks),
                    true_branch,
                    false_branch,
                },
            )],
            always_returns,
            true_returns_no_else,
        ))
    }

    fn parse_while(&mut self, is_main: bool, ret_var: &str) -> Result<Vec<Statement>, String> {
        self.pos += 1; // salta `while`
        let cond_toks = self.collect_paren_group();
        let body = self.parse_block_or_single(is_main, ret_var)?;
        let id = self.program.alloc_id();
        Ok(vec![Statement::new(
            id,
            StmtKind::While {
                condition: tokens_to_expr(&cond_toks),
                body,
            },
        )])
    }

    fn parse_do(&mut self, is_main: bool, ret_var: &str) -> Result<Vec<Statement>, String> {
        self.pos += 1; // salta `do`
        let body = self.parse_block_or_single(is_main, ret_var)?;
        if self.peek_ident() == Some("while") {
            self.pos += 1;
        }
        let cond_toks = self.collect_paren_group();
        self.eat_sym(";");
        let id = self.program.alloc_id();
        Ok(vec![Statement::new(
            id,
            StmtKind::Do {
                condition: tokens_to_expr(&cond_toks),
                body,
            },
        )])
    }

    fn parse_for(&mut self, is_main: bool, ret_var: &str) -> Result<Vec<Statement>, String> {
        self.pos += 1; // salta `for`
        let header = self.collect_paren_group();
        let body = self.parse_block_or_single(is_main, ret_var)?;

        // Suddivide header in 3 parti separate da `;`
        let mut parts: Vec<Vec<CppTok>> = vec![Vec::new()];
        for t in header {
            if matches!(&t, CppTok::Sym(s) if s == ";") {
                parts.push(Vec::new());
            } else if let Some(last) = parts.last_mut() {
                last.push(t);
            }
        }
        if parts.len() == 3 {
            if let Some((decl_var, var, start, end, dir, step)) =
                try_extract_for_parts(&parts[0], &parts[1], &parts[2])
            {
                let mut out = Vec::new();
                if decl_var && self.declared_in_func.insert(var.to_ascii_lowercase()) {
                    let did = self.program.alloc_id();
                    out.push(Statement::new(
                        did,
                        StmtKind::Declare {
                            names: vec![var.clone()],
                            var_type: VarType::Integer,
                            is_array: false,
                            array_size: String::new(),
                            array_cols: String::new(),
                        },
                    ));
                }
                let fid = self.program.alloc_id();
                out.push(Statement::new(
                    fid,
                    StmtKind::For {
                        variable: var,
                        start,
                        end,
                        direction: dir,
                        step,
                        body,
                    },
                ));
                return Ok(out);
            }
        }

        // Fallback pulito a While per cicli for non standard
        let mut out = self.parse_for_init_fallback(&parts[0]);
        let mut while_body = body;
        if parts.len() >= 3 {
            while_body.extend(self.parse_expr_statement(&parts[2]));
        }
        let cond = if parts.len() >= 2 && !parts[1].is_empty() {
            tokens_to_expr(&parts[1])
        } else {
            "true".into()
        };
        let wid = self.program.alloc_id();
        out.push(Statement::new(
            wid,
            StmtKind::While {
                condition: cond,
                body: while_body,
            },
        ));
        Ok(out)
    }

    fn parse_for_init_fallback(&mut self, init_toks: &[CppTok]) -> Vec<Statement> {
        if init_toks.is_empty() {
            return Vec::new();
        }
        // Riconosce dichiarazioni nell'header del `for` (es. `int i = 1` o `double x = 0.5`)
        let mut idx = 0usize;
        let mut saw_int_mod = false;
        while let Some(CppTok::Ident(kw)) = init_toks.get(idx) {
            match kw.as_str() {
                "const" | "static" => idx += 1,
                "unsigned" | "signed" | "short" | "long" => {
                    saw_int_mod = true;
                    idx += 1;
                }
                _ => break,
            }
        }
        let decl_type = match init_toks.get(idx) {
            Some(CppTok::Ident(t)) if matches!(t.as_str(), "int" | "size_t") => {
                idx += 1;
                Some(VarType::Integer)
            }
            Some(CppTok::Ident(t)) if matches!(t.as_str(), "float" | "double") => {
                idx += 1;
                Some(VarType::Real)
            }
            Some(CppTok::Ident(t)) if matches!(t.as_str(), "string" | "char") => {
                idx += 1;
                Some(VarType::String)
            }
            Some(CppTok::Ident(t)) if t == "bool" => {
                idx += 1;
                Some(VarType::Boolean)
            }
            _ if saw_int_mod => Some(VarType::Integer),
            _ => None,
        };
        if let Some(vt) = decl_type {
            let mut out = Vec::new();
            if let Some(CppTok::Ident(var)) = init_toks.get(idx) {
                if self.declared_in_func.insert(var.to_ascii_lowercase()) {
                    let did = self.program.alloc_id();
                    out.push(Statement::new(
                        did,
                        StmtKind::Declare {
                            names: vec![var.clone()],
                            var_type: vt,
                            is_array: false,
                            array_size: String::new(),
                            array_cols: String::new(),
                        },
                    ));
                }
                out.extend(self.parse_expr_statement(&init_toks[idx..]));
                return out;
            }
        }
        self.parse_expr_statement(init_toks)
    }

    fn parse_expr_statement(&mut self, toks: &[CppTok]) -> Vec<Statement> {
        if toks.is_empty() {
            return Vec::new();
        }
        // `x++`, `++x`, `arr[i]++`, `m[r][c]--`, ecc.
        if toks.len() >= 2 {
            if let Some(CppTok::Sym(op)) = toks.last() {
                if op == "++" || op == "--" {
                    let target = tokens_to_expr(&toks[..toks.len() - 1]);
                    if !target.is_empty() {
                        let sign = if op == "++" { "+" } else { "-" };
                        let id = self.program.alloc_id();
                        return vec![Statement::new(
                            id,
                            StmtKind::Assign {
                                variable: target.clone(),
                                expression: format!("{target} {sign} 1"),
                            },
                        )];
                    }
                }
            }
            if let Some(CppTok::Sym(op)) = toks.first() {
                if op == "++" || op == "--" {
                    let target = tokens_to_expr(&toks[1..]);
                    if !target.is_empty() {
                        let sign = if op == "++" { "+" } else { "-" };
                        let id = self.program.alloc_id();
                        return vec![Statement::new(
                            id,
                            StmtKind::Assign {
                                variable: target.clone(),
                                expression: format!("{target} {sign} 1"),
                            },
                        )];
                    }
                }
            }
        }
        // Cerca operatore di assegnazione (=, +=, -=, *=, /=, %=)
        let mut depth = 0i32;
        for (i, t) in toks.iter().enumerate() {
            match t {
                CppTok::Sym(s) if s == "(" || s == "[" => depth += 1,
                CppTok::Sym(s) if s == ")" || s == "]" => depth -= 1,
                CppTok::Sym(s)
                    if depth == 0
                        && matches!(s.as_str(), "=" | "+=" | "-=" | "*=" | "/=" | "%=") =>
                {
                    let lhs = tokens_to_expr(&toks[..i]);
                    let rhs = tokens_to_expr(&toks[i + 1..]);
                    let expr = match s.as_str() {
                        "=" => rhs,
                        "+=" => format!("{lhs} + ({rhs})"),
                        "-=" => format!("{lhs} - ({rhs})"),
                        "*=" => format!("{lhs} * ({rhs})"),
                        "/=" => format!("{lhs} / ({rhs})"),
                        "%=" => format!("{lhs} % ({rhs})"),
                        _ => rhs,
                    };
                    let id = self.program.alloc_id();
                    return vec![Statement::new(
                        id,
                        StmtKind::Assign {
                            variable: lhs,
                            expression: expr,
                        },
                    )];
                }
                _ => {}
            }
        }
        // Chiamata a funzione: `foo(...)`
        if matches!(toks.first(), Some(CppTok::Ident(_)))
            && matches!(toks.get(1), Some(CppTok::Sym(s)) if s == "(")
        {
            let id = self.program.alloc_id();
            return vec![Statement::new(
                id,
                StmtKind::Call {
                    expression: tokens_to_expr(toks),
                },
            )];
        }
        Vec::new()
    }

    fn collect_paren_group(&mut self) -> Vec<CppTok> {
        let mut out = Vec::new();
        if !self.eat_sym("(") {
            return out;
        }
        let mut depth = 1i32;
        while self.pos < self.tokens.len() && depth > 0 {
            let t = self.tokens[self.pos].clone();
            self.pos += 1;
            if matches!(&t, CppTok::Sym(s) if s == "(") {
                depth += 1;
                out.push(t);
            } else if matches!(&t, CppTok::Sym(s) if s == ")") {
                depth -= 1;
                if depth > 0 {
                    out.push(t);
                }
            } else {
                out.push(t);
            }
        }
        out
    }

    fn collect_until_semicolon(&mut self) -> Vec<CppTok> {
        let mut out = Vec::new();
        while self.pos < self.tokens.len() && !self.is_sym(";") {
            out.push(self.tokens[self.pos].clone());
            self.pos += 1;
        }
        self.eat_sym(";");
        out
    }

    fn skip_until_semicolon(&mut self) {
        while self.pos < self.tokens.len() && !self.is_sym(";") {
            self.pos += 1;
        }
        self.eat_sym(";");
    }
}

fn try_extract_for_parts(
    init: &[CppTok],
    cond: &[CppTok],
    upd: &[CppTok],
) -> Option<(bool, String, String, String, ForDirection, String)> {
    // Init: `[int] i = start`
    let (has_type, rest) = if matches!(init.first(), Some(CppTok::Ident(t)) if matches!(t.as_str(), "int" | "size_t"))
    {
        (true, &init[1..])
    } else {
        (false, init)
    };
    let CppTok::Ident(var) = rest.first()? else {
        return None;
    };
    if !matches!(rest.get(1), Some(CppTok::Sym(s)) if s == "=") {
        return None;
    }
    let start = tokens_to_expr(&rest[2..]);

    // Cond: `i < end` | `i <= end` | `i > end` | `i >= end` (senza operatori logici/relazionali composti)
    if !matches!(cond.first(), Some(CppTok::Ident(v)) if v == var) {
        return None;
    }
    let CppTok::Sym(op) = cond.get(1)? else {
        return None;
    };
    let end_toks = &cond[2..];
    if end_toks.is_empty() {
        return None;
    }
    let mut depth = 0i32;
    for t in end_toks {
        match t {
            CppTok::Sym(s) if s == "(" || s == "[" => depth += 1,
            CppTok::Sym(s) if s == ")" || s == "]" => depth -= 1,
            CppTok::Sym(s)
                if depth == 0
                    && matches!(
                        s.as_str(),
                        "&&" | "||" | "==" | "!=" | "<" | "<=" | ">" | ">="
                    ) =>
            {
                return None;
            }
            _ => {}
        }
    }
    let raw_end = tokens_to_expr(end_toks);
    let (dir, end) = match op.as_str() {
        "<" => (ForDirection::Increasing, format!("{raw_end} - 1")),
        "<=" => (ForDirection::Increasing, raw_end),
        ">" => (ForDirection::Decreasing, format!("{raw_end} + 1")),
        ">=" => (ForDirection::Decreasing, raw_end),
        _ => return None,
    };

    // Update: `i++`, `++i`, `i += k`, `i = i + k` (per Increasing) o corrispondenti `--`/`-=`/`-` (per Decreasing)
    let expected_inc = matches!(dir, ForDirection::Increasing);
    let step = if upd.len() == 2 {
        match (&upd[0], &upd[1]) {
            (CppTok::Ident(v), CppTok::Sym(s)) | (CppTok::Sym(s), CppTok::Ident(v))
                if v == var && ((expected_inc && s == "++") || (!expected_inc && s == "--")) =>
            {
                "1".to_string()
            }
            _ => return None,
        }
    } else if upd.len() >= 3
        && matches!(&upd[0], CppTok::Ident(v) if v == var)
        && matches!(&upd[1], CppTok::Sym(s) if (expected_inc && s == "+=") || (!expected_inc && s == "-="))
    {
        tokens_to_expr(&upd[2..])
    } else if upd.len() >= 5
        && matches!(&upd[0], CppTok::Ident(v) if v == var)
        && matches!(&upd[1], CppTok::Sym(s) if s == "=")
        && matches!(&upd[2], CppTok::Ident(v) if v == var)
        && matches!(&upd[3], CppTok::Sym(s) if (expected_inc && s == "+") || (!expected_inc && s == "-"))
    {
        tokens_to_expr(&upd[4..])
    } else {
        return None;
    };

    Some((has_type, var.clone(), start, end, dir, step))
}

fn flowgorithm_string_expr(s: &str) -> String {
    if !s.contains('"') {
        return format!("\"{s}\"");
    }
    let mut parts = Vec::new();
    for (i, seg) in s.split('"').enumerate() {
        if i > 0 {
            parts.push("ToChar(34)".to_string());
        }
        if !seg.is_empty() {
            parts.push(format!("\"{seg}\""));
        }
    }
    if parts.is_empty() {
        "\"\"".to_string()
    } else {
        parts.join(" & ")
    }
}

fn tokens_to_expr(toks: &[CppTok]) -> String {
    let mut out = String::new();
    for (i, t) in toks.iter().enumerate() {
        let piece = match t {
            CppTok::Ident(s) => match s.as_str() {
                "sqrt" => "Sqrt".to_string(),
                "abs" | "fabs" => "Abs".to_string(),
                _ => s.clone(),
            },
            CppTok::Number(n) => n.clone(),
            CppTok::Str(s) => flowgorithm_string_expr(&s.replace("\\n", "")),
            CppTok::Char(s) => flowgorithm_string_expr(s),
            CppTok::Sym(s) => s.clone(),
        };
        if i > 0 {
            let prev = &toks[i - 1];
            let no_space = matches!(t, CppTok::Sym(s) if matches!(s.as_str(), ")" | "[" | "]" | ","))
                || (matches!(t, CppTok::Sym(s) if s == "(") && matches!(prev, CppTok::Ident(_)))
                || matches!(prev, CppTok::Sym(s) if matches!(s.as_str(), "(" | "[" | "!"));
            if !no_space {
                out.push(' ');
            }
        }
        out.push_str(&piece);
    }
    out.trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::eval::{Interpreter, StepResult};

    #[test]
    fn imports_and_executes_cpp_bubble_sort_style_program() {
        let cpp = r#"
#include <iostream>
using namespace std;
int main() {
    int n = 4;
    int somma = 0;
    for (int i = 1; i <= n; i++) {
        somma += i;
    }
    cout << "Somma: " << somma << endl;
    return 0;
}
"#;
        let prog = import_cpp(cpp).unwrap();
        let mut interp = Interpreter::start(&prog);
        while !matches!(interp.step(&prog), StepResult::Finished) {}
        assert_eq!(interp.console.last().unwrap().text, "Somma: 10");
    }

    #[test]
    fn imports_cpp_swap_and_while_else_if() {
        let cpp = r#"
#include <iostream>
using namespace std;
int main() {
    int a = 5, b = 2;
    if (a > b) {
        swap(a, b);
    }
    cout << a << " " << b << endl;
    return 0;
}
"#;
        let prog = import_cpp(cpp).unwrap();
        let mut interp = Interpreter::start(&prog);
        while !matches!(interp.step(&prog), StepResult::Finished) {}
        assert_eq!(interp.console.last().unwrap().text, "2 5");
    }

    fn run_cpp(source: &str, inputs: &[&str]) -> Vec<String> {
        let prog = import_cpp(source).expect("Import C++ fallito");
        let mut interp = Interpreter::start(&prog);
        let mut in_idx = 0usize;
        loop {
            match interp.step(&prog) {
                StepResult::Continue | StepResult::BreakpointHit(_) => {}
                StepResult::WaitingInput => {
                    let val = inputs
                        .get(in_idx)
                        .unwrap_or_else(|| panic!("Input #{in_idx} mancante nel test C++"));
                    in_idx += 1;
                    interp.submit_input(val).unwrap();
                }
                StepResult::Finished => break,
                StepResult::Error(e) => panic!("Errore esecuzione C++ importato: {e}"),
            }
        }
        interp.console.into_iter().map(|c| c.text).collect()
    }

    #[test]
    fn imports_and_executes_nested_for_while_and_do_while_loops() {
        let cpp = r#"
#include <iostream>
using namespace std;
int main() {
    // Nested for: somma tabella 3x3
    int total = 0;
    for (int i = 1; i <= 3; i++) {
        for (int j = 1; j <= 3; j++) {
            total += i * j;
        }
    }

    // Decreasing for con passo 2
    int dec_sum = 0;
    for (int k = 10; k >= 2; k -= 2) {
        dec_sum += k;
    }

    // For non standard (moltiplicativo) -> fallback a While con dichiarazione int
    int pow_count = 0;
    for (int p = 1; p <= 16; p *= 2) {
        pow_count++;
    }

    // For con condizione composta -> fallback a While
    int early = 0;
    for (int m = 0; m < 10 && early < 6; m++) {
        early += m;
    }

    // While annidato e do-while (esegue almeno una volta anche se condizione falsa)
    int w = 0;
    int outer = 0;
    while (outer < 3) {
        int inner = 0;
        while (inner < 2) {
            w++;
            inner++;
        }
        outer++;
    }

    int dw = 0;
    do {
        dw += 5;
    } while (dw < 5);

    int dw_once = 0;
    do {
        dw_once++;
    } while (false);

    cout << total << "," << dec_sum << "," << pow_count << "," << early << "," << w << "," << dw << "," << dw_once << endl;
    return 0;
}
"#;
        let out = run_cpp(cpp, &[]);
        // total = (1+2+3)*(1+2+3) = 36
        // dec_sum = 10+8+6+4+2 = 30
        // pow_count = 5 (1,2,4,8,16)
        // early = 0+1+2+3 = 6
        // w = 3*2 = 6, dw = 5, dw_once = 1
        assert_eq!(out.last().unwrap(), "36,30,5,6,6,5,1");
    }

    #[test]
    fn imports_and_executes_if_else_if_else_chains() {
        let cpp = r#"
#include <iostream>
using namespace std;

string classify(int score) {
    string grade = "";
    if (score >= 90) {
        grade = "A";
    } else if (score >= 75) {
        grade = "B";
    } else if (score >= 60)
        grade = "C";
    else {
        grade = "F";
    }
    return grade;
}

int main() {
    cout << classify(95) << "-" << classify(80) << "-" << classify(60) << "-" << classify(42) << endl;
    return 0;
}
"#;
        let out = run_cpp(cpp, &[]);
        assert_eq!(out.last().unwrap(), "A-B-C-F");
    }

    #[test]
    fn strips_comments_preserving_strings_and_char_literals() {
        let cpp = r#"
// Commento iniziale di riga
#include <iostream>
/* Commento a blocco
   su più righe con int fake() {} e #define ignorati */
using namespace std;

int main() {
    string url = "http://example.com /* keep */"; // commento inline
    /* commento prima */ int x = 10; /* commento dopo */
    char quote = '"';
    char slash = '/';
    char letter_n = 'n';
    cout << url << endl;
    cout << quote << slash << letter_n << '\n';
    cout << x << endl;
    return 0;
}
"#;
        let out = run_cpp(cpp, &[]);
        assert_eq!(out[0], "http://example.com /* keep */");
        assert_eq!(out[1], "\"/n");
        assert_eq!(out[2], "10");
    }

    #[test]
    fn imports_and_executes_compound_expressions_and_operators() {
        let cpp = r#"
#include <iostream>
#include <cmath>
using namespace std;
int main() {
    int a = 10, b = 3;
    int r = (a + b) * 2 - (a % b);
    a += 5;
    a -= 3;
    a *= 2;
    a /= 4;
    a %= 4;

    bool ok = (r == 25) && !(b > 10 || a != 2);
    double root = sqrt(81.0) + fabs(-3.5);

    int counts[] = {1, 2, 3};
    counts[1]++;
    --counts[2];

    long big = 100;
    big += counts[0] + counts[1] + counts[2];

    cout << r << "|" << a << "|" << ok << "|" << root << "|" << big << endl;
    return 0;
}
"#;
        let out = run_cpp(cpp, &[]);
        // r = 13*2 - 1 = 25
        // a: 10 -> 15 -> 12 -> 24 -> 6 -> 2
        // ok = true
        // root = 9.0 + 3.5 = 12.5
        // counts = {1, 3, 2} -> sum 6 -> big = 106
        assert_eq!(out.last().unwrap(), "25|2|true|12.5|106");
    }

    #[test]
    fn imports_and_executes_2d_matrix_declaration_init_indexing_and_function() {
        let cpp = r#"
#include <iostream>
using namespace std;

int trace2d(int m[3][3], int n) {
    int sum = 0;
    for (int i = 0; i < n; i++) {
        sum += m[i][i];
    }
    return sum;
}

int main() {
    int a[2][3] = {{1, 2, 3}, {4, 5, 6}};
    a[1][2] += 10;
    int s1 = 0;
    for (int r = 0; r < 2; r++) {
        for (int c = 0; c < 3; c++) {
            s1 += a[r][c];
        }
    }

    int mat[3][3];
    for (int i = 0; i < 3; i++) {
        for (int j = 0; j < 3; j++) {
            mat[i][j] = (i + 1) * 10 + (j + 1);
        }
    }
    int tr = trace2d(mat, 3);
    cout << s1 << ":" << tr << endl;
    return 0;
}
"#;
        let out = run_cpp(cpp, &[]);
        // s1 = 1+2+3+4+5+16 = 31
        // mat diagonal = 11 + 22 + 33 = 66
        assert_eq!(out.last().unwrap(), "31:66");
    }

    #[test]
    fn imports_and_executes_user_functions_prototypes_and_recursion() {
        let cpp = r#"
#include <iostream>
using namespace std;

int fact(int n);
int fib(int n);

void announce(string label, int val) {
    cout << label << "=" << val << endl;
}

int main() {
    int n;
    cin >> n;
    int f = fact(n);
    int g = fib(n + 1);
    announce("fact", f);
    announce("fib", g);
    return 0;
}

int fact(int n) {
    if (n <= 1) return 1;
    return n * fact(n - 1);
}

int fib(int n) {
    if (n <= 1) {
        return n;
    }
    return fib(n - 1) + fib(n - 2);
}
"#;
        let prog = import_cpp(cpp).unwrap();
        // Main deve essere sempre in posizione 0 anche se preceduta da `announce`
        assert_eq!(prog.functions[0].name, "Main");
        assert_eq!(prog.functions.len(), 4);

        let out = run_cpp(cpp, &["5"]);
        // fact(5) = 120, fib(6) = 8
        assert_eq!(out, vec!["5", "fact=120", "fib=8"]);
    }

    #[test]
    fn rejects_cpp_without_functions() {
        let err = import_cpp("// solo commenti\n#include <iostream>\nusing namespace std;\n")
            .unwrap_err();
        assert!(err.contains("Nessuna funzione trovata"));
    }
}
