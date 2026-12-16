//! Live static analyzer / linter, block search, and safe token-aware variable rename
//! for Flowgorithm programs.

use crate::model::{Function, Program, Statement, StmtKind};
use std::collections::{HashMap, HashSet};

/// Diagnostic severity reported by [`analyze_program`].
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiagSeverity {
    Error,
    Warning,
}

/// A single static-analysis finding associated with a function and optional statement.
#[allow(dead_code)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    pub func_name: String,
    pub stmt_id: Option<usize>,
    pub severity: DiagSeverity,
    pub code: &'static str,
    pub message_it: String,
    pub message_en: String,
}

/// A search hit returned by [`search_blocks`].
#[allow(dead_code)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchMatch {
    pub func_name: String,
    pub stmt_id: usize,
    pub snippet: String,
}

/// Diagnostic codes emitted by [`analyze_program`].
#[allow(dead_code)]
pub const CODE_UNDECLARED_VAR: &str = "E001";
#[allow(dead_code)]
pub const CODE_DUPLICATE_DECL: &str = "E002";
#[allow(dead_code)]
pub const CODE_UNKNOWN_FUNC: &str = "E003";
#[allow(dead_code)]
pub const CODE_ARG_COUNT_MISMATCH: &str = "E004";
#[allow(dead_code)]
pub const CODE_INCOMPLETE_BLOCK: &str = "W001";
#[allow(dead_code)]
pub const CODE_UNUSED_VAR: &str = "W002";
#[allow(dead_code)]
pub const CODE_WHILE_FALSE: &str = "W003";

/// Runs static analysis across all functions in `program`.
///
/// Checks performed:
/// - Incomplete blocks (`W001`, Warning)
/// - Use of undeclared variables (`E001`, Error)
/// - Duplicate variable declarations in the same/enclosing scope (`E002`, Error)
/// - Calls to unknown functions (`E003`, Error)
/// - Function call argument count mismatch (`E004`, Error)
/// - Unused declared variables (`W002`, Warning)
/// - Constant `While false` loops (`W003`, Warning)
#[allow(dead_code)]
pub fn analyze_program(program: &Program) -> Vec<Diagnostic> {
    let mut user_funcs: HashMap<String, (String, usize)> = HashMap::new();
    for f in &program.functions {
        let key = f.name.trim().to_ascii_lowercase();
        if !key.is_empty() {
            user_funcs
                .entry(key)
                .or_insert_with(|| (f.name.clone(), f.params.len()));
        }
    }

    let mut diagnostics = Vec::new();
    for func in &program.functions {
        let mut ctx = FuncAnalyzer::new(&func.name, &user_funcs, &mut diagnostics);
        ctx.analyze_function(func);
    }
    diagnostics
}

/// Case-insensitive search across all statements in all functions of `program`.
#[allow(dead_code)]
pub fn search_blocks(program: &Program, query: &str) -> Vec<SearchMatch> {
    let needle = query.trim().to_lowercase();
    if needle.is_empty() {
        return Vec::new();
    }
    let mut matches = Vec::new();
    for func in &program.functions {
        search_stmts(&func.name, &func.body, &needle, &mut matches);
    }
    matches
}

/// Safely renames a variable throughout `func` (parameters, return variable, and body),
/// skipping string literals, comments, function call names, and partial substrings.
///
/// Returns the total number of identifier occurrences replaced.
#[allow(dead_code)]
pub fn rename_variable_in_function(
    func: &mut Function,
    old_name: &str,
    new_name: &str,
) -> Result<usize, String> {
    let old_clean = old_name.trim();
    let new_clean = new_name.trim();

    if old_clean.is_empty() {
        return Err("Il nome della variabile da rinominare non può essere vuoto.".into());
    }
    validate_identifier(new_clean)?;

    // Check conflicts with any existing parameter, return variable, or declared variable
    // (a case-only rename of the same variable is allowed).
    let mut existing_names: Vec<String> = Vec::new();
    for p in &func.params {
        let n = p.name.trim();
        if !n.is_empty() {
            existing_names.push(n.to_string());
        }
    }
    if func.return_type.is_some() {
        let rv = func.return_var.trim();
        if !rv.is_empty() {
            existing_names.push(rv.to_string());
        }
    }
    collect_declared_names(&func.body, &mut existing_names);

    for existing in &existing_names {
        if existing.eq_ignore_ascii_case(new_clean) && !existing.eq_ignore_ascii_case(old_clean) {
            return Err(format!(
                "Il nome '{new_clean}' è già in uso nella funzione '{}'.",
                func.name
            ));
        }
    }

    if old_clean == new_clean {
        return Ok(0);
    }

    let mut total = 0usize;

    for param in &mut func.params {
        if param.name.trim().eq_ignore_ascii_case(old_clean) {
            param.name = new_clean.to_string();
            total += 1;
        }
    }

    if func.return_type.is_some() && func.return_var.trim().eq_ignore_ascii_case(old_clean) {
        func.return_var = new_clean.to_string();
        total += 1;
    }

    total += rename_in_stmts(&mut func.body, old_clean, new_clean);

    Ok(total)
}

// =============================================================================
// Static Analyzer internals
// =============================================================================

struct DeclEntry {
    display_name: String,
    stmt_id: Option<usize>,
    decl_order: usize,
    is_explicit_declare: bool,
    is_implicit_return_var: bool,
    used: bool,
}

struct FuncAnalyzer<'a> {
    func_name: &'a str,
    user_funcs: &'a HashMap<String, (String, usize)>,
    diagnostics: &'a mut Vec<Diagnostic>,
    scopes: Vec<HashMap<String, DeclEntry>>,
    next_decl_order: usize,
}

impl<'a> FuncAnalyzer<'a> {
    fn new(
        func_name: &'a str,
        user_funcs: &'a HashMap<String, (String, usize)>,
        diagnostics: &'a mut Vec<Diagnostic>,
    ) -> Self {
        Self {
            func_name,
            user_funcs,
            diagnostics,
            scopes: vec![HashMap::new()],
            next_decl_order: 0,
        }
    }

    fn alloc_order(&mut self) -> usize {
        let o = self.next_decl_order;
        self.next_decl_order += 1;
        o
    }

    fn push_diag(
        &mut self,
        stmt_id: Option<usize>,
        severity: DiagSeverity,
        code: &'static str,
        message_it: String,
        message_en: String,
    ) {
        self.diagnostics.push(Diagnostic {
            func_name: self.func_name.to_string(),
            stmt_id,
            severity,
            code,
            message_it,
            message_en,
        });
    }

    fn analyze_function(&mut self, func: &Function) {
        // Parameters live in the root scope.
        for param in &func.params {
            let clean = param.name.trim();
            if clean.is_empty() {
                continue;
            }
            let key = clean.to_ascii_lowercase();
            if self.scopes[0].contains_key(&key) {
                self.push_diag(
                    None,
                    DiagSeverity::Error,
                    CODE_DUPLICATE_DECL,
                    format!("Parametro '{clean}' dichiarato più volte."),
                    format!("Parameter '{clean}' is declared more than once."),
                );
            } else {
                let order = self.alloc_order();
                self.scopes[0].insert(
                    key,
                    DeclEntry {
                        display_name: clean.to_string(),
                        stmt_id: None,
                        decl_order: order,
                        is_explicit_declare: false,
                        is_implicit_return_var: false,
                        used: true,
                    },
                );
            }
        }

        // Return variable is implicitly available in FlowgoCraft's runtime frame.
        if func.return_type.is_some() {
            let rv = func.return_var.trim();
            if !rv.is_empty() {
                let key = rv.to_ascii_lowercase();
                if !self.scopes[0].contains_key(&key) {
                    let order = self.alloc_order();
                    self.scopes[0].insert(
                        key,
                        DeclEntry {
                            display_name: rv.to_string(),
                            stmt_id: None,
                            decl_order: order,
                            is_explicit_declare: false,
                            is_implicit_return_var: true,
                            used: true,
                        },
                    );
                }
            }
        }

        self.analyze_stmts(&func.body);
        self.pop_scope_and_report_unused();
    }

    fn push_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    fn pop_scope_and_report_unused(&mut self) {
        let Some(scope) = self.scopes.pop() else {
            return;
        };
        let mut unused: Vec<DeclEntry> = scope
            .into_values()
            .filter(|e| e.is_explicit_declare && !e.used)
            .collect();
        unused.sort_by_key(|e| e.decl_order);
        for entry in unused {
            self.push_diag(
                entry.stmt_id,
                DiagSeverity::Warning,
                CODE_UNUSED_VAR,
                format!(
                    "La variabile '{}' è dichiarata ma non viene mai utilizzata.",
                    entry.display_name
                ),
                format!(
                    "Variable '{}' is declared but never used.",
                    entry.display_name
                ),
            );
        }
    }

    fn declare_var(&mut self, name: &str, stmt_id: usize) {
        let clean = name.trim();
        if clean.is_empty() {
            return;
        }
        let key = clean.to_ascii_lowercase();

        for scope in self.scopes.iter_mut().rev() {
            if let Some(existing) = scope.get_mut(&key) {
                if existing.is_implicit_return_var {
                    // Explicit `Declare` for the function's return variable is standard in Flowgorithm.
                    existing.is_implicit_return_var = false;
                    existing.stmt_id = Some(stmt_id);
                    return;
                }
                self.push_diag(
                    Some(stmt_id),
                    DiagSeverity::Error,
                    CODE_DUPLICATE_DECL,
                    format!("La variabile '{clean}' è già stata dichiarata in questo ambito."),
                    format!("Variable '{clean}' is already declared in this scope."),
                );
                return;
            }
        }

        let order = self.alloc_order();
        if let Some(current) = self.scopes.last_mut() {
            current.insert(
                key,
                DeclEntry {
                    display_name: clean.to_string(),
                    stmt_id: Some(stmt_id),
                    decl_order: order,
                    is_explicit_declare: true,
                    is_implicit_return_var: false,
                    used: false,
                },
            );
        }
    }

    fn mark_or_report_var(&mut self, name: &str, stmt_id: usize, reported: &mut HashSet<String>) {
        let clean = name.trim();
        if clean.is_empty() {
            return;
        }
        let key = clean.to_ascii_lowercase();
        if is_keyword(&key)
            || is_builtin_constant(&key)
            || builtin_arity(&key).is_some()
            || self.user_funcs.contains_key(&key)
        {
            return;
        }

        for scope in self.scopes.iter_mut().rev() {
            if let Some(entry) = scope.get_mut(&key) {
                entry.used = true;
                return;
            }
        }

        if reported.insert(key) {
            self.push_diag(
                Some(stmt_id),
                DiagSeverity::Error,
                CODE_UNDECLARED_VAR,
                format!("La variabile '{clean}' non è stata dichiarata."),
                format!("Variable '{clean}' is not declared."),
            );
        }
    }

    fn check_expression(
        &mut self,
        expr: &str,
        stmt_id: usize,
        reported_vars: &mut HashSet<String>,
    ) {
        if expr.trim().is_empty() {
            return;
        }
        let scan = scan_expression(expr);
        for var in scan.vars {
            self.mark_or_report_var(&var, stmt_id, reported_vars);
        }
        for (callee, arg_count) in scan.calls {
            self.check_call(&callee, arg_count, stmt_id);
        }
    }

    fn check_call(&mut self, callee: &str, arg_count: usize, stmt_id: usize) {
        let key = callee.to_ascii_lowercase();
        if let Some(expected) = builtin_arity(&key) {
            if arg_count != expected {
                self.push_diag(
                    Some(stmt_id),
                    DiagSeverity::Error,
                    CODE_ARG_COUNT_MISMATCH,
                    format!(
                        "La funzione predefinita '{callee}' richiede {expected} argomento/i, forniti {arg_count}."
                    ),
                    format!(
                        "Built-in function '{callee}' expects {expected} argument(s), got {arg_count}."
                    ),
                );
            }
            return;
        }

        if let Some((orig_name, expected)) = self.user_funcs.get(&key) {
            if arg_count != *expected {
                self.push_diag(
                    Some(stmt_id),
                    DiagSeverity::Error,
                    CODE_ARG_COUNT_MISMATCH,
                    format!(
                        "La funzione '{orig_name}' richiede {expected} argomento/i, forniti {arg_count}."
                    ),
                    format!(
                        "Function '{orig_name}' expects {expected} argument(s), got {arg_count}."
                    ),
                );
            }
            return;
        }

        self.push_diag(
            Some(stmt_id),
            DiagSeverity::Error,
            CODE_UNKNOWN_FUNC,
            format!("Funzione sconosciuta: '{callee}'."),
            format!("Unknown function: '{callee}'."),
        );
    }

    fn analyze_stmts(&mut self, stmts: &[Statement]) {
        for stmt in stmts {
            self.analyze_stmt(stmt);
        }
    }

    fn analyze_stmt(&mut self, stmt: &Statement) {
        if stmt.is_incomplete() {
            self.push_diag(
                Some(stmt.id),
                DiagSeverity::Warning,
                CODE_INCOMPLETE_BLOCK,
                format!("Blocco incompleto ({}).", stmt.display_text()),
                format!("Incomplete block ({}).", stmt.display_text()),
            );
        }

        let mut reported_vars = HashSet::new();

        match &stmt.kind {
            StmtKind::Declare {
                names,
                is_array,
                array_size,
                array_cols,
                ..
            } => {
                if *is_array {
                    self.check_expression(array_size, stmt.id, &mut reported_vars);
                    self.check_expression(array_cols, stmt.id, &mut reported_vars);
                }
                for name in names {
                    self.declare_var(name, stmt.id);
                }
            }
            StmtKind::Assign {
                variable,
                expression,
            } => {
                self.check_expression(variable, stmt.id, &mut reported_vars);
                self.check_expression(expression, stmt.id, &mut reported_vars);
            }
            StmtKind::Input { variable } => {
                self.check_expression(variable, stmt.id, &mut reported_vars);
            }
            StmtKind::Output { expression, .. } => {
                self.check_expression(expression, stmt.id, &mut reported_vars);
            }
            StmtKind::If {
                condition,
                true_branch,
                false_branch,
            } => {
                self.check_expression(condition, stmt.id, &mut reported_vars);
                self.push_scope();
                self.analyze_stmts(true_branch);
                self.pop_scope_and_report_unused();

                self.push_scope();
                self.analyze_stmts(false_branch);
                self.pop_scope_and_report_unused();
            }
            StmtKind::While { condition, body } => {
                self.check_expression(condition, stmt.id, &mut reported_vars);
                if eval_const_bool(condition) == Some(false) {
                    self.push_diag(
                        Some(stmt.id),
                        DiagSeverity::Warning,
                        CODE_WHILE_FALSE,
                        "Il ciclo Mentre ha una condizione sempre falsa e non verrà mai eseguito."
                            .into(),
                        "While loop condition is always false and its body will never execute."
                            .into(),
                    );
                }
                self.push_scope();
                self.analyze_stmts(body);
                self.pop_scope_and_report_unused();
            }
            StmtKind::Do { condition, body } => {
                self.push_scope();
                self.analyze_stmts(body);
                self.check_expression(condition, stmt.id, &mut reported_vars);
                self.pop_scope_and_report_unused();
            }
            StmtKind::For {
                variable,
                start,
                end,
                step,
                body,
                ..
            } => {
                self.check_expression(variable, stmt.id, &mut reported_vars);
                self.check_expression(start, stmt.id, &mut reported_vars);
                self.check_expression(end, stmt.id, &mut reported_vars);
                self.check_expression(step, stmt.id, &mut reported_vars);
                self.push_scope();
                self.analyze_stmts(body);
                self.pop_scope_and_report_unused();
            }
            StmtKind::Call { expression } => {
                let trimmed = expression.trim();
                if !trimmed.is_empty() {
                    let scan = scan_expression(trimmed);
                    if scan.calls.is_empty() && is_valid_ident_syntax(trimmed) {
                        self.check_call(trimmed, 0, stmt.id);
                    } else {
                        for var in scan.vars {
                            self.mark_or_report_var(&var, stmt.id, &mut reported_vars);
                        }
                        for (callee, arg_count) in scan.calls {
                            self.check_call(&callee, arg_count, stmt.id);
                        }
                    }
                }
            }
            StmtKind::Comment { .. } | StmtKind::TurtleHome | StmtKind::Close => {}
            StmtKind::Breakpoint { condition } => {
                self.check_expression(condition, stmt.id, &mut reported_vars);
            }
            StmtKind::TurtleForward { distance, .. } => {
                self.check_expression(distance, stmt.id, &mut reported_vars);
            }
            StmtKind::TurtleTurn { angle, .. } => {
                self.check_expression(angle, stmt.id, &mut reported_vars);
            }
            StmtKind::Open { expression, .. } | StmtKind::Write { expression } => {
                self.check_expression(expression, stmt.id, &mut reported_vars);
            }
            StmtKind::Read { variable } => {
                self.check_expression(variable, stmt.id, &mut reported_vars);
            }
        }
    }
}

// =============================================================================
// Expression scanning, built-in tables, and constant boolean evaluation
// =============================================================================

struct ExprScan {
    vars: Vec<String>,
    calls: Vec<(String, usize)>,
}

fn is_keyword(lower: &str) -> bool {
    matches!(lower, "and" | "or" | "not" | "mod")
}

fn is_builtin_constant(lower: &str) -> bool {
    matches!(lower, "true" | "false" | "vero" | "falso" | "pi")
}

fn builtin_arity(lower: &str) -> Option<usize> {
    match lower {
        "eof" => Some(0),
        "abs" | "sqrt" | "sin" | "cos" | "tan" | "arcsin" | "arccos" | "arctan" | "int" | "ln"
        | "log" | "log10" | "sgn" | "len" | "tochar" | "tocode" | "tointeger" | "toreal"
        | "tostring" | "random" | "size" | "rows" | "righe" | "cols" | "colonne" => Some(1),
        "char" | "tofixed" => Some(2),
        _ => None,
    }
}

fn is_ident_start(c: char) -> bool {
    (c.is_alphabetic() || c == '_') && c != 'π'
}

fn is_ident_continue(c: char) -> bool {
    (c.is_alphanumeric() || c == '_') && c != 'π'
}

fn is_valid_ident_syntax(s: &str) -> bool {
    let mut chars = s.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    is_ident_start(first) && chars.all(is_ident_continue)
}

fn validate_identifier(name: &str) -> Result<(), String> {
    if !is_valid_ident_syntax(name) {
        return Err(format!(
            "'{name}' non è un identificatore valido (usa lettere, cifre e '_', non iniziando con una cifra)."
        ));
    }
    let lower = name.to_ascii_lowercase();
    if is_keyword(&lower) || is_builtin_constant(&lower) || builtin_arity(&lower).is_some() {
        return Err(format!(
            "'{name}' è una parola riservata o funzione predefinita di Flowgorithm."
        ));
    }
    Ok(())
}

/// Scans an expression for variable identifiers and function calls, completely
/// skipping string literals (`"..."` and `“...”`).
fn scan_expression(src: &str) -> ExprScan {
    let chars: Vec<char> = src.chars().collect();
    let mut i = 0usize;
    let mut vars = Vec::new();
    let mut calls = Vec::new();

    while i < chars.len() {
        let c = chars[i];
        if c == '"' || c == '“' {
            i += 1;
            while i < chars.len() {
                let sc = chars[i];
                i += 1;
                if sc == '"' || sc == '”' {
                    break;
                }
            }
            continue;
        }
        if c == 'π' {
            i += 1;
            continue;
        }
        if is_ident_start(c) {
            let start = i;
            i += 1;
            while i < chars.len() && is_ident_continue(chars[i]) {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            let lower = word.to_ascii_lowercase();
            if is_keyword(&lower) || is_builtin_constant(&lower) {
                continue;
            }

            let mut j = i;
            while j < chars.len() && chars[j].is_whitespace() {
                j += 1;
            }
            if chars.get(j) == Some(&'(') {
                let arg_count = count_call_args(&chars, j);
                calls.push((word, arg_count));
                i = j + 1;
            } else {
                vars.push(word);
            }
            continue;
        }
        i += 1;
    }

    ExprScan { vars, calls }
}

/// Counts top-level comma-separated arguments starting at the `'('` at `open_idx`.
fn count_call_args(chars: &[char], open_idx: usize) -> usize {
    let mut i = open_idx + 1;
    let mut depth = 0i32;
    let mut commas = 0usize;
    let mut has_non_ws = false;

    while i < chars.len() {
        let c = chars[i];
        if c == '"' || c == '“' {
            has_non_ws = true;
            i += 1;
            while i < chars.len() {
                let sc = chars[i];
                i += 1;
                if sc == '"' || sc == '”' {
                    break;
                }
            }
            continue;
        }
        match c {
            '(' | '[' => {
                has_non_ws = true;
                depth += 1;
            }
            ')' => {
                if depth == 0 {
                    break;
                }
                depth -= 1;
            }
            ']' => {
                if depth > 0 {
                    depth -= 1;
                }
            }
            ',' if depth == 0 => {
                commas += 1;
            }
            ch if !ch.is_whitespace() => {
                has_non_ws = true;
            }
            _ => {}
        }
        i += 1;
    }

    if !has_non_ws && commas == 0 {
        0
    } else {
        commas + 1
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BoolTok {
    True,
    False,
    Not,
    And,
    Or,
    LParen,
    RParen,
}

/// Evaluates purely constant boolean expressions (e.g. `false`, `falso`, `(false)`,
/// `not true`, `!true`, `false and true`). Returns `None` for any non-constant expression.
fn eval_const_bool(src: &str) -> Option<bool> {
    let chars: Vec<char> = src.chars().collect();
    let mut tokens = Vec::new();
    let mut i = 0usize;

    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        match c {
            '(' => {
                tokens.push(BoolTok::LParen);
                i += 1;
            }
            ')' => {
                tokens.push(BoolTok::RParen);
                i += 1;
            }
            '!' | '¬' => {
                tokens.push(BoolTok::Not);
                i += 1;
            }
            '∧' => {
                tokens.push(BoolTok::And);
                i += 1;
            }
            '∨' => {
                tokens.push(BoolTok::Or);
                i += 1;
            }
            '&' if chars.get(i + 1) == Some(&'&') => {
                tokens.push(BoolTok::And);
                i += 2;
            }
            '|' if chars.get(i + 1) == Some(&'|') => {
                tokens.push(BoolTok::Or);
                i += 2;
            }
            ch if is_ident_start(ch) => {
                let start = i;
                i += 1;
                while i < chars.len() && is_ident_continue(chars[i]) {
                    i += 1;
                }
                let word: String = chars[start..i].iter().collect();
                match word.to_ascii_lowercase().as_str() {
                    "true" | "vero" => tokens.push(BoolTok::True),
                    "false" | "falso" => tokens.push(BoolTok::False),
                    "not" => tokens.push(BoolTok::Not),
                    "and" => tokens.push(BoolTok::And),
                    "or" => tokens.push(BoolTok::Or),
                    _ => return None,
                }
            }
            _ => return None,
        }
    }

    if tokens.is_empty() {
        return None;
    }

    fn parse_or(toks: &[BoolTok], pos: &mut usize) -> Option<bool> {
        let mut left = parse_and(toks, pos)?;
        while toks.get(*pos) == Some(&BoolTok::Or) {
            *pos += 1;
            let right = parse_and(toks, pos)?;
            left = left || right;
        }
        Some(left)
    }

    fn parse_and(toks: &[BoolTok], pos: &mut usize) -> Option<bool> {
        let mut left = parse_not(toks, pos)?;
        while toks.get(*pos) == Some(&BoolTok::And) {
            *pos += 1;
            let right = parse_not(toks, pos)?;
            left = left && right;
        }
        Some(left)
    }

    fn parse_not(toks: &[BoolTok], pos: &mut usize) -> Option<bool> {
        if toks.get(*pos) == Some(&BoolTok::Not) {
            *pos += 1;
            return Some(!parse_not(toks, pos)?);
        }
        match toks.get(*pos) {
            Some(BoolTok::True) => {
                *pos += 1;
                Some(true)
            }
            Some(BoolTok::False) => {
                *pos += 1;
                Some(false)
            }
            Some(BoolTok::LParen) => {
                *pos += 1;
                let inner = parse_or(toks, pos)?;
                if toks.get(*pos) != Some(&BoolTok::RParen) {
                    return None;
                }
                *pos += 1;
                Some(inner)
            }
            _ => None,
        }
    }

    let mut pos = 0;
    let val = parse_or(&tokens, &mut pos)?;
    if pos == tokens.len() {
        Some(val)
    } else {
        None
    }
}

// =============================================================================
// Search helpers
// =============================================================================

fn search_stmts(
    func_name: &str,
    stmts: &[Statement],
    needle_lower: &str,
    out: &mut Vec<SearchMatch>,
) {
    for stmt in stmts {
        if stmt_matches_query(stmt, needle_lower) {
            let snippet = stmt.display_text().replace('\n', " ");
            out.push(SearchMatch {
                func_name: func_name.to_string(),
                stmt_id: stmt.id,
                snippet,
            });
        }
        match &stmt.kind {
            StmtKind::If {
                true_branch,
                false_branch,
                ..
            } => {
                search_stmts(func_name, true_branch, needle_lower, out);
                search_stmts(func_name, false_branch, needle_lower, out);
            }
            StmtKind::While { body, .. }
            | StmtKind::Do { body, .. }
            | StmtKind::For { body, .. } => {
                search_stmts(func_name, body, needle_lower, out);
            }
            _ => {}
        }
    }
}

fn stmt_matches_query(stmt: &Statement, needle_lower: &str) -> bool {
    if stmt.display_text().to_lowercase().contains(needle_lower) {
        return true;
    }
    match &stmt.kind {
        StmtKind::Declare {
            names,
            array_size,
            array_cols,
            ..
        } => {
            names
                .iter()
                .any(|n| n.to_lowercase().contains(needle_lower))
                || array_size.to_lowercase().contains(needle_lower)
                || array_cols.to_lowercase().contains(needle_lower)
        }
        StmtKind::Assign {
            variable,
            expression,
        } => {
            variable.to_lowercase().contains(needle_lower)
                || expression.to_lowercase().contains(needle_lower)
        }
        StmtKind::Input { variable } | StmtKind::Read { variable } => {
            variable.to_lowercase().contains(needle_lower)
        }
        StmtKind::Output { expression, .. }
        | StmtKind::Call { expression }
        | StmtKind::Open { expression, .. }
        | StmtKind::Write { expression } => expression.to_lowercase().contains(needle_lower),
        StmtKind::If { condition, .. }
        | StmtKind::While { condition, .. }
        | StmtKind::Do { condition, .. }
        | StmtKind::Breakpoint { condition } => condition.to_lowercase().contains(needle_lower),
        StmtKind::For {
            variable,
            start,
            end,
            step,
            ..
        } => {
            variable.to_lowercase().contains(needle_lower)
                || start.to_lowercase().contains(needle_lower)
                || end.to_lowercase().contains(needle_lower)
                || step.to_lowercase().contains(needle_lower)
        }
        StmtKind::Comment { text } => text.to_lowercase().contains(needle_lower),
        StmtKind::TurtleForward { distance, .. } => distance.to_lowercase().contains(needle_lower),
        StmtKind::TurtleTurn { angle, .. } => angle.to_lowercase().contains(needle_lower),
        StmtKind::TurtleHome | StmtKind::Close => false,
    }
}

// =============================================================================
// Safe variable rename helpers
// =============================================================================

fn collect_declared_names(stmts: &[Statement], out: &mut Vec<String>) {
    for stmt in stmts {
        match &stmt.kind {
            StmtKind::Declare { names, .. } => {
                for n in names {
                    let clean = n.trim();
                    if !clean.is_empty() {
                        out.push(clean.to_string());
                    }
                }
            }
            StmtKind::If {
                true_branch,
                false_branch,
                ..
            } => {
                collect_declared_names(true_branch, out);
                collect_declared_names(false_branch, out);
            }
            StmtKind::While { body, .. }
            | StmtKind::Do { body, .. }
            | StmtKind::For { body, .. } => {
                collect_declared_names(body, out);
            }
            _ => {}
        }
    }
}

fn rename_in_stmts(stmts: &mut [Statement], old_name: &str, new_name: &str) -> usize {
    let mut total = 0usize;
    for stmt in stmts {
        match &mut stmt.kind {
            StmtKind::Declare {
                names,
                array_size,
                array_cols,
                ..
            } => {
                for n in names {
                    if n.trim().eq_ignore_ascii_case(old_name) {
                        *n = new_name.to_string();
                        total += 1;
                    }
                }
                total += replace_ident_in_place(array_size, old_name, new_name);
                total += replace_ident_in_place(array_cols, old_name, new_name);
            }
            StmtKind::Assign {
                variable,
                expression,
            } => {
                total += replace_ident_in_place(variable, old_name, new_name);
                total += replace_ident_in_place(expression, old_name, new_name);
            }
            StmtKind::Input { variable } | StmtKind::Read { variable } => {
                total += replace_ident_in_place(variable, old_name, new_name);
            }
            StmtKind::Output { expression, .. }
            | StmtKind::Call { expression }
            | StmtKind::Open { expression, .. }
            | StmtKind::Write { expression } => {
                total += replace_ident_in_place(expression, old_name, new_name);
            }
            StmtKind::If {
                condition,
                true_branch,
                false_branch,
            } => {
                total += replace_ident_in_place(condition, old_name, new_name);
                total += rename_in_stmts(true_branch, old_name, new_name);
                total += rename_in_stmts(false_branch, old_name, new_name);
            }
            StmtKind::While { condition, body } | StmtKind::Do { condition, body } => {
                total += replace_ident_in_place(condition, old_name, new_name);
                total += rename_in_stmts(body, old_name, new_name);
            }
            StmtKind::For {
                variable,
                start,
                end,
                step,
                body,
                ..
            } => {
                total += replace_ident_in_place(variable, old_name, new_name);
                total += replace_ident_in_place(start, old_name, new_name);
                total += replace_ident_in_place(end, old_name, new_name);
                total += replace_ident_in_place(step, old_name, new_name);
                total += rename_in_stmts(body, old_name, new_name);
            }
            StmtKind::Comment { .. } | StmtKind::TurtleHome | StmtKind::Close => {}
            StmtKind::Breakpoint { condition } => {
                total += replace_ident_in_place(condition, old_name, new_name);
            }
            StmtKind::TurtleForward { distance, .. } => {
                total += replace_ident_in_place(distance, old_name, new_name);
            }
            StmtKind::TurtleTurn { angle, .. } => {
                total += replace_ident_in_place(angle, old_name, new_name);
            }
        }
    }
    total
}

/// Replaces whole-token identifier matches (case-insensitive) in `target`,
/// skipping string literals (`"..."`, `“...”`) and function call names (`ident(...)`).
fn replace_ident_in_place(target: &mut String, old_name: &str, new_name: &str) -> usize {
    if target.is_empty() {
        return 0;
    }
    let chars: Vec<char> = target.chars().collect();
    let mut out = String::with_capacity(target.len());
    let mut i = 0usize;
    let mut count = 0usize;

    while i < chars.len() {
        let c = chars[i];
        if c == '"' || c == '“' {
            out.push(c);
            i += 1;
            while i < chars.len() {
                let sc = chars[i];
                out.push(sc);
                i += 1;
                if sc == '"' || sc == '”' {
                    break;
                }
            }
            continue;
        }
        if is_ident_start(c) {
            let start = i;
            i += 1;
            while i < chars.len() && is_ident_continue(chars[i]) {
                i += 1;
            }
            let ident: String = chars[start..i].iter().collect();

            // Do not rename function call names (identifier followed by '(').
            let mut j = i;
            while j < chars.len() && chars[j].is_whitespace() {
                j += 1;
            }
            let is_call_name = chars.get(j) == Some(&'(');

            if !is_call_name && ident.eq_ignore_ascii_case(old_name) {
                out.push_str(new_name);
                count += 1;
            } else {
                out.push_str(&ident);
            }
            continue;
        }
        out.push(c);
        i += 1;
    }

    if count > 0 {
        *target = out;
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{ForDirection, Parameter, TurnDirection, VarType};

    fn declare(id: usize, names: &[&str]) -> Statement {
        Statement::new(
            id,
            StmtKind::Declare {
                names: names.iter().map(|s| (*s).to_string()).collect(),
                var_type: VarType::Integer,
                is_array: false,
                array_size: String::new(),
                array_cols: String::new(),
            },
        )
    }

    #[test]
    fn builtin_examples_have_zero_diagnostics() {
        let examples = [
            Program::new(),
            Program::example_sum_loop(),
            Program::example_turtle_star(),
            Program::example_even_odd(),
            Program::example_max_of_n(),
            Program::example_array_average(),
            Program::example_matrix_2d(),
        ];
        for prog in &examples {
            let diags = analyze_program(prog);
            assert!(
                diags.is_empty(),
                "Expected no diagnostics for '{}', got: {diags:#?}",
                prog.metadata.name
            );
        }
    }

    #[test]
    fn detects_incomplete_blocks() {
        let mut prog = Program::new();
        let s1 = prog.alloc_id();
        let s2 = prog.alloc_id();
        prog.functions[0].body = vec![
            Statement::new(
                s1,
                StmtKind::Assign {
                    variable: String::new(),
                    expression: String::new(),
                },
            ),
            Statement::new(
                s2,
                StmtKind::Output {
                    expression: "   ".into(),
                    newline: true,
                },
            ),
        ];

        let diags = analyze_program(&prog);
        assert_eq!(diags.len(), 2);
        assert!(diags
            .iter()
            .all(|d| d.severity == DiagSeverity::Warning && d.code == CODE_INCOMPLETE_BLOCK));
        assert_eq!(diags[0].stmt_id, Some(s1));
        assert_eq!(diags[1].stmt_id, Some(s2));
    }

    #[test]
    fn detects_undeclared_variables_and_ignores_builtins_constants_and_strings() {
        let mut prog = Program::new();
        let s1 = prog.alloc_id();
        let s2 = prog.alloc_id();
        let s3 = prog.alloc_id();
        let s4 = prog.alloc_id();
        let s5 = prog.alloc_id();
        prog.functions[0].body = vec![
            declare(s1, &["X"]),
            // Case-insensitive reference to X + built-in constants & functions + string literals
            Statement::new(
                s2,
                StmtKind::Output {
                    expression: "\"notAvar fakeVar\" & x & true & false & pi & Abs(-5) & (not (x == 0) and vero)"
                        .into(),
                    newline: true,
                },
            ),
            // Undeclared variable in Assign target & expression
            Statement::new(
                s3,
                StmtKind::Assign {
                    variable: "ghostTarget".into(),
                    expression: "ghostRhs + 1".into(),
                },
            ),
            // Undeclared variable in Input
            Statement::new(
                s4,
                StmtKind::Input {
                    variable: "missingIn".into(),
                },
            ),
            // Undeclared loop variable in For
            Statement::new(
                s5,
                StmtKind::For {
                    variable: "k".into(),
                    start: "0".into(),
                    end: "limit".into(),
                    direction: ForDirection::Increasing,
                    step: "1".into(),
                    body: Vec::new(),
                },
            ),
        ];

        let diags = analyze_program(&prog);
        let undeclared: Vec<&Diagnostic> = diags
            .iter()
            .filter(|d| d.code == CODE_UNDECLARED_VAR)
            .collect();
        assert_eq!(undeclared.len(), 5, "Got diagnostics: {diags:#?}");
        assert!(undeclared.iter().all(|d| d.severity == DiagSeverity::Error));
        // Ensure string literal words were never reported
        assert!(!diags
            .iter()
            .any(|d| d.message_en.contains("notAvar") || d.message_en.contains("fakeVar")));
        // Ensure `x` matched `X` case-insensitively and is not unused
        assert!(!diags.iter().any(|d| d.code == CODE_UNUSED_VAR));
    }

    #[test]
    fn detects_unused_declared_variables_and_duplicate_declarations() {
        let mut prog = Program::new();
        let s1 = prog.alloc_id();
        let s2 = prog.alloc_id();
        let s3 = prog.alloc_id();
        let s4 = prog.alloc_id();
        prog.functions[0].body = vec![
            declare(s1, &["a", "unusedVar"]),
            // Duplicate declaration with different casing in same scope
            declare(s2, &["A"]),
            Statement::new(
                s3,
                StmtKind::Assign {
                    variable: "a".into(),
                    expression: "10".into(),
                },
            ),
            // Sibling If/Else branches declaring the same local name should NOT be duplicate
            Statement::new(
                s4,
                StmtKind::If {
                    condition: "a > 0".into(),
                    true_branch: vec![
                        declare(prog.alloc_id(), &["tmp"]),
                        Statement::new(
                            prog.alloc_id(),
                            StmtKind::Output {
                                expression: "tmp".into(),
                                newline: true,
                            },
                        ),
                    ],
                    false_branch: vec![
                        declare(prog.alloc_id(), &["tmp"]),
                        Statement::new(
                            prog.alloc_id(),
                            StmtKind::Output {
                                expression: "tmp".into(),
                                newline: true,
                            },
                        ),
                    ],
                },
            ),
        ];

        let diags = analyze_program(&prog);
        let dups: Vec<&Diagnostic> = diags
            .iter()
            .filter(|d| d.code == CODE_DUPLICATE_DECL)
            .collect();
        assert_eq!(dups.len(), 1, "Expected 1 duplicate error, got: {diags:#?}");
        assert_eq!(dups[0].severity, DiagSeverity::Error);
        assert_eq!(dups[0].stmt_id, Some(s2));

        let unused: Vec<&Diagnostic> = diags.iter().filter(|d| d.code == CODE_UNUSED_VAR).collect();
        assert_eq!(
            unused.len(),
            1,
            "Expected 1 unused warning, got: {diags:#?}"
        );
        assert_eq!(unused[0].severity, DiagSeverity::Warning);
        assert_eq!(unused[0].stmt_id, Some(s1));
        assert!(unused[0].message_en.contains("unusedVar"));
    }

    #[test]
    fn detects_unknown_functions_and_argument_count_mismatches() {
        let mut prog = Program::new();
        let f_add = Function {
            name: "SommaDue".into(),
            params: vec![
                Parameter {
                    name: "a".into(),
                    var_type: VarType::Integer,
                    is_array: false,
                    is_matrix: false,
                },
                Parameter {
                    name: "b".into(),
                    var_type: VarType::Integer,
                    is_array: false,
                    is_matrix: false,
                },
            ],
            return_type: Some(VarType::Integer),
            return_var: "ris".into(),
            body: vec![Statement::new(
                prog.alloc_id(),
                StmtKind::Assign {
                    variable: "ris".into(),
                    expression: "a + b".into(),
                },
            )],
        };
        prog.functions.push(f_add);

        let d1 = prog.alloc_id();
        let c_ok = prog.alloc_id();
        let c_bad_arity = prog.alloc_id();
        let c_unknown = prog.alloc_id();
        let c_stmt_bad = prog.alloc_id();
        prog.functions[0].body = vec![
            declare(d1, &["res"]),
            Statement::new(
                c_ok,
                StmtKind::Assign {
                    variable: "res".into(),
                    expression: "sommadue(1, 2) + Abs(-3)".into(),
                },
            ),
            Statement::new(
                c_bad_arity,
                StmtKind::Output {
                    expression: "SommaDue(res)".into(),
                    newline: true,
                },
            ),
            Statement::new(
                c_unknown,
                StmtKind::Output {
                    expression: "NonEsiste(res, 1)".into(),
                    newline: true,
                },
            ),
            Statement::new(
                c_stmt_bad,
                StmtKind::Call {
                    expression: "SommaDue(1, 2, 3)".into(),
                },
            ),
        ];

        let diags = analyze_program(&prog);
        let unknown: Vec<&Diagnostic> = diags
            .iter()
            .filter(|d| d.code == CODE_UNKNOWN_FUNC)
            .collect();
        assert_eq!(unknown.len(), 1, "Got diagnostics: {diags:#?}");
        assert_eq!(unknown[0].stmt_id, Some(c_unknown));
        assert_eq!(unknown[0].severity, DiagSeverity::Error);

        let mismatches: Vec<&Diagnostic> = diags
            .iter()
            .filter(|d| d.code == CODE_ARG_COUNT_MISMATCH)
            .collect();
        assert_eq!(mismatches.len(), 2, "Got diagnostics: {diags:#?}");
        assert!(mismatches.iter().all(|d| d.severity == DiagSeverity::Error));
        assert_eq!(mismatches[0].stmt_id, Some(c_bad_arity));
        assert_eq!(mismatches[1].stmt_id, Some(c_stmt_bad));
    }

    #[test]
    fn detects_constant_while_false_loops() {
        let mut prog = Program::new();
        let w1 = prog.alloc_id();
        let w2 = prog.alloc_id();
        let w3 = prog.alloc_id();
        let w4 = prog.alloc_id();
        prog.functions[0].body = vec![
            Statement::new(
                w1,
                StmtKind::While {
                    condition: "false".into(),
                    body: Vec::new(),
                },
            ),
            Statement::new(
                w2,
                StmtKind::While {
                    condition: "not True".into(),
                    body: Vec::new(),
                },
            ),
            Statement::new(
                w3,
                StmtKind::While {
                    condition: "(Falso)".into(),
                    body: Vec::new(),
                },
            ),
            Statement::new(
                w4,
                StmtKind::While {
                    condition: "true".into(),
                    body: Vec::new(),
                },
            ),
        ];

        let diags = analyze_program(&prog);
        let wf: Vec<&Diagnostic> = diags
            .iter()
            .filter(|d| d.code == CODE_WHILE_FALSE)
            .collect();
        assert_eq!(wf.len(), 3, "Got diagnostics: {diags:#?}");
        assert!(wf.iter().all(|d| d.severity == DiagSeverity::Warning));
        assert_eq!(wf[0].stmt_id, Some(w1));
        assert_eq!(wf[1].stmt_id, Some(w2));
        assert_eq!(wf[2].stmt_id, Some(w3));
    }

    #[test]
    fn searches_blocks_case_insensitively_across_functions_and_branches() {
        let mut prog = Program::example_matrix_2d();
        let helper = Function {
            name: "Helper".into(),
            params: Vec::new(),
            return_type: None,
            return_var: String::new(),
            body: vec![Statement::new(
                prog.alloc_id(),
                StmtKind::Comment {
                    text: "Calcola DIAGonale".into(),
                },
            )],
        };
        prog.functions.push(helper);

        assert!(search_blocks(&prog, "").is_empty());
        assert!(search_blocks(&prog, "   ").is_empty());

        let hits = search_blocks(&prog, "DIAG");
        assert!(
            hits.len() >= 5,
            "Expected matches in Main and Helper, got: {hits:#?}"
        );
        assert!(hits.iter().any(|h| h.func_name == "Main"));
        assert!(hits.iter().any(|h| h.func_name == "Helper"));
        assert!(hits.iter().all(|h| !h.snippet.is_empty()));
    }

    #[test]
    fn renames_variable_safely_without_touching_strings_substrings_or_calls() {
        let mut prog = Program::new();
        let mut func = Function {
            name: "Calcola".into(),
            params: vec![
                Parameter {
                    name: "i".into(),
                    var_type: VarType::Integer,
                    is_array: false,
                    is_matrix: false,
                },
                Parameter {
                    name: "idx".into(),
                    var_type: VarType::Integer,
                    is_array: true,
                    is_matrix: false,
                },
            ],
            return_type: Some(VarType::Integer),
            return_var: "i".into(),
            body: vec![
                Statement::new(
                    prog.alloc_id(),
                    StmtKind::Assign {
                        variable: "idx[i]".into(),
                        expression: "i + idx[0] + i(1)".into(),
                    },
                ),
                Statement::new(
                    prog.alloc_id(),
                    StmtKind::Output {
                        expression: "\"i is not idx: \" & I".into(),
                        newline: true,
                    },
                ),
                Statement::new(
                    prog.alloc_id(),
                    StmtKind::If {
                        condition: "i > 0".into(),
                        true_branch: vec![Statement::new(
                            prog.alloc_id(),
                            StmtKind::TurtleTurn {
                                angle: "i * 10".into(),
                                direction: TurnDirection::Right,
                            },
                        )],
                        false_branch: vec![Statement::new(
                            prog.alloc_id(),
                            StmtKind::Comment {
                                text: "i stays unchanged in comment".into(),
                            },
                        )],
                    },
                ),
            ],
        };

        // Validation errors: invalid identifier, keyword, builtin, conflict with existing param
        assert!(rename_variable_in_function(&mut func, "i", "").is_err());
        assert!(rename_variable_in_function(&mut func, "i", "1bad").is_err());
        assert!(rename_variable_in_function(&mut func, "i", "a b").is_err());
        assert!(rename_variable_in_function(&mut func, "i", "true").is_err());
        assert!(rename_variable_in_function(&mut func, "i", "and").is_err());
        assert!(rename_variable_in_function(&mut func, "i", "Sqrt").is_err());
        assert!(rename_variable_in_function(&mut func, "i", "idx").is_err());
        assert!(rename_variable_in_function(&mut func, "i", "IDX").is_err());

        // Safe rename `i` -> `counter`
        let replaced = rename_variable_in_function(&mut func, "i", "counter").unwrap();
        // param(1) + return_var(1) + idx[i](1) + RHS i(1) + Output I(1) + If cond i(1) + TurtleTurn i(1) = 7
        assert_eq!(replaced, 7);
        assert_eq!(func.params[0].name, "counter");
        assert_eq!(func.params[1].name, "idx");
        assert_eq!(func.return_var, "counter");

        if let StmtKind::Assign {
            variable,
            expression,
        } = &func.body[0].kind
        {
            assert_eq!(variable, "idx[counter]");
            assert_eq!(expression, "counter + idx[0] + i(1)");
        } else {
            panic!("expected Assign");
        }

        if let StmtKind::Output { expression, .. } = &func.body[1].kind {
            assert_eq!(expression, "\"i is not idx: \" & counter");
        } else {
            panic!("expected Output");
        }

        if let StmtKind::If {
            condition,
            true_branch,
            false_branch,
        } = &func.body[2].kind
        {
            assert_eq!(condition, "counter > 0");
            if let StmtKind::TurtleTurn { angle, .. } = &true_branch[0].kind {
                assert_eq!(angle, "counter * 10");
            } else {
                panic!("expected TurtleTurn");
            }
            if let StmtKind::Comment { text } = &false_branch[0].kind {
                assert_eq!(text, "i stays unchanged in comment");
            } else {
                panic!("expected Comment");
            }
        } else {
            panic!("expected If");
        }
    }

    #[test]
    fn rename_handles_declare_arrays_loops_calls_and_case_only_rename() {
        let mut prog = Program::new();
        let mut func = Function {
            name: "Main".into(),
            params: Vec::new(),
            return_type: None,
            return_var: String::new(),
            body: vec![
                declare(prog.alloc_id(), &["n", "other"]),
                Statement::new(
                    prog.alloc_id(),
                    StmtKind::Declare {
                        names: vec!["mat".into()],
                        var_type: VarType::Integer,
                        is_array: true,
                        array_size: "n".into(),
                        array_cols: "n + 1".into(),
                    },
                ),
                Statement::new(
                    prog.alloc_id(),
                    StmtKind::Input {
                        variable: "mat[n][0]".into(),
                    },
                ),
                Statement::new(
                    prog.alloc_id(),
                    StmtKind::For {
                        variable: "n".into(),
                        start: "0".into(),
                        end: "n".into(),
                        direction: ForDirection::Increasing,
                        step: "n".into(),
                        body: vec![
                            Statement::new(
                                prog.alloc_id(),
                                StmtKind::Call {
                                    expression: "Helper(n)".into(),
                                },
                            ),
                            Statement::new(
                                prog.alloc_id(),
                                StmtKind::Breakpoint {
                                    condition: "n == 1".into(),
                                },
                            ),
                            Statement::new(
                                prog.alloc_id(),
                                StmtKind::TurtleForward {
                                    distance: "n * 2".into(),
                                    pen_down: true,
                                },
                            ),
                        ],
                    },
                ),
                Statement::new(
                    prog.alloc_id(),
                    StmtKind::While {
                        condition: "n > 0".into(),
                        body: Vec::new(),
                    },
                ),
                Statement::new(
                    prog.alloc_id(),
                    StmtKind::Do {
                        condition: "n > 0".into(),
                        body: Vec::new(),
                    },
                ),
            ],
        };

        // Conflict with body-declared variable `other`
        assert!(rename_variable_in_function(&mut func, "n", "other").is_err());
        assert!(rename_variable_in_function(&mut func, "n", "OTHER").is_err());

        // Exact same name is a no-op returning 0
        assert_eq!(rename_variable_in_function(&mut func, "n", "n").unwrap(), 0);

        // Full rename across all statement kinds
        let count = rename_variable_in_function(&mut func, "n", "limit").unwrap();
        // declare(1) + array_size(1) + array_cols(1) + input(1) + for(var+end+step=3)
        // + call(1) + breakpoint(1) + turtle_fwd(1) + while(1) + do(1) = 12
        assert_eq!(count, 12);

        // Case-only rename of the same variable is allowed
        let case_count = rename_variable_in_function(&mut func, "limit", "Limit").unwrap();
        assert_eq!(case_count, 12);
    }

    #[test]
    fn allows_single_explicit_return_var_declare_and_flags_second() {
        let mut prog = Program::new();
        let d1 = prog.alloc_id();
        let d2 = prog.alloc_id();
        let a1 = prog.alloc_id();
        prog.functions.push(Function {
            name: "Calc".into(),
            params: Vec::new(),
            return_type: Some(VarType::Integer),
            return_var: "ris".into(),
            body: vec![
                declare(d1, &["ris"]),
                Statement::new(
                    a1,
                    StmtKind::Assign {
                        variable: "ris".into(),
                        expression: "42".into(),
                    },
                ),
            ],
        });
        assert!(analyze_program(&prog).is_empty());

        // Adding a second Declare of `ris` must be reported as duplicate
        prog.functions[1].body.insert(1, declare(d2, &["RIS"]));
        let diags = analyze_program(&prog);
        assert_eq!(diags.len(), 1);
        assert_eq!(diags[0].code, CODE_DUPLICATE_DECL);
        assert_eq!(diags[0].stmt_id, Some(d2));
    }

    #[test]
    fn ignores_identifiers_and_calls_inside_straight_and_curly_string_literals() {
        let mut prog = Program::new();
        prog.functions[0].body = vec![Statement::new(
            prog.alloc_id(),
            StmtKind::Output {
                expression: "\"FakeFn(undeclared) + x\" & “OtherFake(y)”".into(),
                newline: true,
            },
        )];
        let diags = analyze_program(&prog);
        assert!(diags.is_empty(), "Unexpected diagnostics: {diags:#?}");
    }

    #[test]
    fn analyzes_searches_and_renames_file_io_with_eof_builtin() {
        use crate::model::FileMode;

        let mut prog = Program::new();
        let d_id = prog.alloc_id();
        let a_id = prog.alloc_id();
        let o_id = prog.alloc_id();
        let w_id = prog.alloc_id();
        let r_id = prog.alloc_id();
        let wr_id = prog.alloc_id();
        let c_id = prog.alloc_id();
        prog.functions[0].body = vec![
            Statement::new(
                d_id,
                StmtKind::Declare {
                    names: vec!["percorso".into(), "riga".into()],
                    var_type: VarType::String,
                    is_array: false,
                    array_size: String::new(),
                    array_cols: String::new(),
                },
            ),
            Statement::new(
                a_id,
                StmtKind::Assign {
                    variable: "percorso".into(),
                    expression: "\"dati.txt\"".into(),
                },
            ),
            Statement::new(
                o_id,
                StmtKind::Open {
                    expression: "percorso".into(),
                    mode: FileMode::Read,
                },
            ),
            Statement::new(
                w_id,
                StmtKind::While {
                    condition: "!EOF()".into(),
                    body: vec![
                        Statement::new(
                            r_id,
                            StmtKind::Read {
                                variable: "riga".into(),
                            },
                        ),
                        Statement::new(
                            wr_id,
                            StmtKind::Write {
                                expression: "riga".into(),
                            },
                        ),
                    ],
                },
            ),
            Statement::new(c_id, StmtKind::Close),
        ];

        // EOF() is recognized as a 0-arg builtin; all variables declared & used
        let diags = analyze_program(&prog);
        assert!(
            diags.is_empty(),
            "Unexpected diagnostics for File I/O: {diags:#?}"
        );

        // Search finds File I/O statements
        let hits = search_blocks(&prog, "percorso");
        assert!(hits.iter().any(|h| h.stmt_id == o_id));

        // Safe rename renames `riga` inside Read and Write
        let count = rename_variable_in_function(&mut prog.functions[0], "riga", "linea").unwrap();
        assert_eq!(count, 3); // Declare + Read + Write
        assert!(analyze_program(&prog).is_empty());
    }
}
