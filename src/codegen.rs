use std::collections::HashMap;

use crate::model::{
    FileMode, ForDirection, Function, Program, Statement, StmtKind, TurnDirection, VarType,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum CodeLang {
    #[default]
    Python,
    C,
    Cpp,
    Java,
    JavaScript,
    CSharp,
    Rust,
    Go,
    Pseudocode,
}

impl CodeLang {
    pub const ALL: [CodeLang; 9] = [
        Self::Python,
        Self::C,
        Self::Cpp,
        Self::Java,
        Self::JavaScript,
        Self::CSharp,
        Self::Rust,
        Self::Go,
        Self::Pseudocode,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Python => "Python",
            Self::C => "C",
            Self::Cpp => "C++",
            Self::Java => "Java",
            Self::JavaScript => "JavaScript",
            Self::CSharp => "C#",
            Self::Rust => "Rust",
            Self::Go => "Go",
            Self::Pseudocode => "Pseudocodice",
        }
    }

    #[allow(dead_code)]
    pub fn label_localized(self, english: bool) -> &'static str {
        match self {
            Self::Pseudocode if english => "Pseudocode",
            _ => self.label(),
        }
    }

    #[allow(dead_code)]
    pub fn file_extension(self) -> &'static str {
        match self {
            Self::Python => "py",
            Self::C => "c",
            Self::Cpp => "cpp",
            Self::Java => "java",
            Self::JavaScript => "js",
            Self::CSharp => "cs",
            Self::Rust => "rs",
            Self::Go => "go",
            Self::Pseudocode => "txt",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CodeTone {
    Plain,
    Terminator,
    Declare,
    Assign,
    Input,
    Output,
    Decision,
    Loop,
    Call,
    Comment,
}

#[derive(Clone, Debug)]
pub struct CodeLine {
    pub text: String,
    pub stmt_id: Option<usize>,
    pub tone: CodeTone,
}

#[derive(Clone, Copy, Debug)]
struct VarInfo {
    var_type: VarType,
    is_array: bool,
    is_matrix: bool,
    is_param: bool,
}

struct VarEnv {
    vars: HashMap<String, VarInfo>,
    func_returns: HashMap<String, VarType>,
}

impl VarEnv {
    fn for_function(program: &Program, func: &Function) -> Self {
        let mut func_returns = HashMap::new();
        for f in &program.functions {
            if let Some(rt) = f.return_type {
                func_returns.insert(f.name.to_ascii_lowercase(), rt);
            }
        }
        let mut vars = HashMap::new();
        for p in &func.params {
            vars.insert(
                p.name.trim().to_ascii_lowercase(),
                VarInfo {
                    var_type: p.var_type,
                    is_array: p.is_array || p.is_matrix,
                    is_matrix: p.is_matrix,
                    is_param: true,
                },
            );
        }
        collect_declared_vars(&func.body, &mut vars);
        Self { vars, func_returns }
    }

    fn get(&self, raw_var: &str) -> Option<VarInfo> {
        let base = base_ident(raw_var)?;
        self.vars.get(&base.to_ascii_lowercase()).copied()
    }
}

fn collect_declared_vars(stmts: &[Statement], vars: &mut HashMap<String, VarInfo>) {
    for stmt in stmts {
        match &stmt.kind {
            StmtKind::Declare {
                names,
                var_type,
                is_array,
                array_cols,
                ..
            } => {
                let is_matrix = *is_array && !array_cols.trim().is_empty();
                for name in names {
                    let trimmed = name.trim();
                    if !trimmed.is_empty() {
                        vars.insert(
                            trimmed.to_ascii_lowercase(),
                            VarInfo {
                                var_type: *var_type,
                                is_array: *is_array,
                                is_matrix,
                                is_param: false,
                            },
                        );
                    }
                }
            }
            StmtKind::If {
                true_branch,
                false_branch,
                ..
            } => {
                collect_declared_vars(true_branch, vars);
                collect_declared_vars(false_branch, vars);
            }
            StmtKind::While { body, .. }
            | StmtKind::Do { body, .. }
            | StmtKind::For { body, .. } => {
                collect_declared_vars(body, vars);
            }
            _ => {}
        }
    }
}

fn base_ident(raw: &str) -> Option<&str> {
    let trimmed = raw.trim();
    let head = trimmed.split('[').next()?.trim();
    if head.is_empty() {
        None
    } else {
        Some(head)
    }
}

fn stmts_have_input(stmts: &[Statement]) -> bool {
    stmts.iter().any(|s| match &s.kind {
        StmtKind::Input { .. } => true,
        StmtKind::If {
            true_branch,
            false_branch,
            ..
        } => stmts_have_input(true_branch) || stmts_have_input(false_branch),
        StmtKind::While { body, .. } | StmtKind::Do { body, .. } | StmtKind::For { body, .. } => {
            stmts_have_input(body)
        }
        _ => false,
    })
}

fn stmts_have_io(stmts: &[Statement]) -> bool {
    stmts.iter().any(|s| match &s.kind {
        StmtKind::Input { .. } | StmtKind::Output { .. } => true,
        StmtKind::If {
            true_branch,
            false_branch,
            ..
        } => stmts_have_io(true_branch) || stmts_have_io(false_branch),
        StmtKind::While { body, .. } | StmtKind::Do { body, .. } | StmtKind::For { body, .. } => {
            stmts_have_io(body)
        }
        _ => false,
    })
}

fn stmts_have_file_io(stmts: &[Statement]) -> bool {
    stmts.iter().any(|s| match &s.kind {
        StmtKind::Open { .. }
        | StmtKind::Read { .. }
        | StmtKind::Write { .. }
        | StmtKind::Close => true,
        StmtKind::If {
            true_branch,
            false_branch,
            ..
        } => stmts_have_file_io(true_branch) || stmts_have_file_io(false_branch),
        StmtKind::While { body, .. } | StmtKind::Do { body, .. } | StmtKind::For { body, .. } => {
            stmts_have_file_io(body)
        }
        _ => false,
    })
}

fn program_has_input(program: &Program) -> bool {
    program.functions.iter().any(|f| stmts_have_input(&f.body))
}

fn program_has_io(program: &Program) -> bool {
    program.functions.iter().any(|f| stmts_have_io(&f.body))
}

fn program_has_file_io(program: &Program) -> bool {
    program
        .functions
        .iter()
        .any(|f| stmts_have_file_io(&f.body))
}

pub fn generate_code(program: &Program, lang: CodeLang) -> Vec<CodeLine> {
    let mut lines = Vec::new();
    match lang {
        CodeLang::C => {
            push(&mut lines, "#include <stdio.h>", None, CodeTone::Plain);
            push(&mut lines, "#include <stdbool.h>", None, CodeTone::Plain);
            push(&mut lines, "#include <string.h>", None, CodeTone::Plain);
            push(&mut lines, "#include <math.h>", None, CodeTone::Plain);
            push(&mut lines, "", None, CodeTone::Plain);
            let mut has_proto = false;
            for func in &program.functions {
                if !func.name.eq_ignore_ascii_case("Main") {
                    push(
                        &mut lines,
                        format!("{};", c_function_signature(func)),
                        None,
                        CodeTone::Plain,
                    );
                    has_proto = true;
                }
            }
            if has_proto {
                push(&mut lines, "", None, CodeTone::Plain);
            }
        }
        CodeLang::Cpp => {
            push(&mut lines, "#include <iostream>", None, CodeTone::Plain);
            if program_has_file_io(program) {
                push(&mut lines, "#include <fstream>", None, CodeTone::Plain);
            }
            push(&mut lines, "#include <string>", None, CodeTone::Plain);
            push(&mut lines, "#include <cmath>", None, CodeTone::Plain);
            push(&mut lines, "using namespace std;", None, CodeTone::Plain);
            push(&mut lines, "", None, CodeTone::Plain);
        }
        CodeLang::Java => {
            push(&mut lines, "import java.util.*;", None, CodeTone::Plain);
            if program_has_file_io(program) {
                push(&mut lines, "import java.io.*;", None, CodeTone::Plain);
            }
            push(&mut lines, "", None, CodeTone::Plain);
            push(&mut lines, "public class Program {", None, CodeTone::Plain);
            push(
                &mut lines,
                "    private static Scanner input = new Scanner(System.in);",
                None,
                CodeTone::Plain,
            );
            push(&mut lines, "", None, CodeTone::Plain);
        }
        CodeLang::CSharp => {
            push(&mut lines, "using System;", None, CodeTone::Plain);
            if program_has_file_io(program) {
                push(&mut lines, "using System.IO;", None, CodeTone::Plain);
            }
            push(&mut lines, "", None, CodeTone::Plain);
            push(&mut lines, "public class Program {", None, CodeTone::Plain);
        }
        CodeLang::Rust => {
            let has_input = program_has_input(program);
            let has_file_io = program_has_file_io(program);
            if has_file_io {
                push(&mut lines, "use std::fs::File;", None, CodeTone::Plain);
                push(
                    &mut lines,
                    "use std::io::{self, BufRead, BufReader, Write};",
                    None,
                    CodeTone::Plain,
                );
                push(&mut lines, "", None, CodeTone::Plain);
            } else if has_input {
                push(&mut lines, "use std::io;", None, CodeTone::Plain);
                push(&mut lines, "", None, CodeTone::Plain);
            }
            if has_input {
                push(
                    &mut lines,
                    "fn read_line() -> String {",
                    None,
                    CodeTone::Plain,
                );
                push(
                    &mut lines,
                    "    let mut s = String::new();",
                    None,
                    CodeTone::Plain,
                );
                push(
                    &mut lines,
                    "    io::stdin().read_line(&mut s).expect(\"read error\");",
                    None,
                    CodeTone::Plain,
                );
                push(
                    &mut lines,
                    "    s.trim().to_string()",
                    None,
                    CodeTone::Plain,
                );
                push(&mut lines, "}", None, CodeTone::Plain);
                push(&mut lines, "", None, CodeTone::Plain);
            }
        }
        CodeLang::Go => {
            push(&mut lines, "package main", None, CodeTone::Plain);
            push(&mut lines, "", None, CodeTone::Plain);
            let has_io = program_has_io(program);
            let has_file_io = program_has_file_io(program);
            if has_file_io {
                push(&mut lines, "import (", None, CodeTone::Plain);
                push(&mut lines, "    \"fmt\"", None, CodeTone::Plain);
                push(&mut lines, "    \"os\"", None, CodeTone::Plain);
                push(&mut lines, ")", None, CodeTone::Plain);
                push(&mut lines, "", None, CodeTone::Plain);
            } else if has_io {
                push(&mut lines, "import \"fmt\"", None, CodeTone::Plain);
                push(&mut lines, "", None, CodeTone::Plain);
            }
        }
        CodeLang::Python | CodeLang::JavaScript | CodeLang::Pseudocode => {}
    }

    for (idx, func) in program.functions.iter().enumerate() {
        if idx > 0 {
            push(&mut lines, "", None, CodeTone::Plain);
        }
        let env = VarEnv::for_function(program, func);
        emit_function(func, lang, &env, &mut lines);
    }

    if matches!(lang, CodeLang::Java | CodeLang::CSharp) {
        push(&mut lines, "}", None, CodeTone::Plain);
    }
    lines
}

fn push(
    lines: &mut Vec<CodeLine>,
    text: impl Into<String>,
    stmt_id: Option<usize>,
    tone: CodeTone,
) {
    lines.push(CodeLine {
        text: text.into(),
        stmt_id,
        tone,
    });
}

fn c_return_type(vt: VarType) -> &'static str {
    match vt {
        VarType::Integer => "int",
        VarType::Real => "double",
        VarType::String => "const char*",
        VarType::Boolean => "bool",
    }
}

fn c_function_signature(func: &Function) -> String {
    let rt = func.return_type.map_or("void", c_return_type);
    if func.params.is_empty() {
        return format!("{rt} {}(void)", func.name);
    }
    let params: Vec<String> = func
        .params
        .iter()
        .map(|p| {
            let base = type_name(p.var_type, CodeLang::C);
            if p.is_matrix {
                if p.var_type == VarType::String {
                    format!("char*** {}", p.name)
                } else {
                    format!("{base}** {}", p.name)
                }
            } else if p.is_array {
                if p.var_type == VarType::String {
                    format!("char* {}[]", p.name)
                } else {
                    format!("{base} {}[]", p.name)
                }
            } else if p.var_type == VarType::String {
                format!("const char* {}", p.name)
            } else {
                format!("{base} {}", p.name)
            }
        })
        .collect();
    format!("{rt} {}({})", func.name, params.join(", "))
}

fn emit_function(func: &Function, lang: CodeLang, env: &VarEnv, lines: &mut Vec<CodeLine>) {
    let is_main = func.name.eq_ignore_ascii_case("Main");
    let base_indent = match lang {
        CodeLang::Java | CodeLang::CSharp => 1,
        _ => 0,
    };
    let pad = "    ".repeat(base_indent);

    match lang {
        CodeLang::Python => {
            if is_main {
                push(lines, "# Main", None, CodeTone::Terminator);
                emit_stmts(&func.body, lang, 0, env, lines);
            } else {
                let params: Vec<&str> = func.params.iter().map(|p| p.name.as_str()).collect();
                push(
                    lines,
                    format!("def {}({}):", func.name, params.join(", ")),
                    None,
                    CodeTone::Terminator,
                );
                if func.body.is_empty() && func.return_type.is_none() {
                    push(lines, "    pass", None, CodeTone::Plain);
                } else {
                    emit_stmts(&func.body, lang, 1, env, lines);
                    if func.return_type.is_some() && !func.return_var.trim().is_empty() {
                        push(
                            lines,
                            format!("    return {}", func.return_var.trim()),
                            None,
                            CodeTone::Terminator,
                        );
                    }
                }
            }
        }
        CodeLang::JavaScript => {
            let params: Vec<&str> = func.params.iter().map(|p| p.name.as_str()).collect();
            let header = if is_main {
                "function main() {".to_string()
            } else {
                format!("function {}({}) {{", func.name, params.join(", "))
            };
            push(lines, header, None, CodeTone::Terminator);
            emit_stmts(&func.body, lang, 1, env, lines);
            if func.return_type.is_some() && !func.return_var.trim().is_empty() {
                push(
                    lines,
                    format!("    return {};", func.return_var.trim()),
                    None,
                    CodeTone::Terminator,
                );
            }
            push(lines, "}", None, CodeTone::Terminator);
        }
        CodeLang::C => {
            if is_main {
                push(lines, "int main(void) {", None, CodeTone::Terminator);
                emit_stmts(&func.body, lang, 1, env, lines);
                push(lines, "    return 0;", None, CodeTone::Terminator);
                push(lines, "}", None, CodeTone::Terminator);
            } else {
                push(
                    lines,
                    format!("{} {{", c_function_signature(func)),
                    None,
                    CodeTone::Terminator,
                );
                emit_stmts(&func.body, lang, 1, env, lines);
                if func.return_type.is_some() && !func.return_var.trim().is_empty() {
                    push(
                        lines,
                        format!("    return {};", func.return_var.trim()),
                        None,
                        CodeTone::Terminator,
                    );
                }
                push(lines, "}", None, CodeTone::Terminator);
            }
        }
        CodeLang::Cpp => {
            if is_main {
                push(lines, "int main() {", None, CodeTone::Terminator);
                emit_stmts(&func.body, lang, 1, env, lines);
                push(lines, "    return 0;", None, CodeTone::Terminator);
                push(lines, "}", None, CodeTone::Terminator);
            } else {
                let rt = func.return_type.map_or("void", |t| type_name(t, lang));
                let params: Vec<String> = func
                    .params
                    .iter()
                    .map(|p| format!("{} {}", type_name(p.var_type, lang), p.name))
                    .collect();
                push(
                    lines,
                    format!("{rt} {}({}) {{", func.name, params.join(", ")),
                    None,
                    CodeTone::Terminator,
                );
                emit_stmts(&func.body, lang, 1, env, lines);
                if func.return_type.is_some() && !func.return_var.trim().is_empty() {
                    push(
                        lines,
                        format!("    return {};", func.return_var.trim()),
                        None,
                        CodeTone::Terminator,
                    );
                }
                push(lines, "}", None, CodeTone::Terminator);
            }
        }
        CodeLang::Java => {
            if is_main {
                push(
                    lines,
                    format!("{pad}public static void main(String[] args) {{"),
                    None,
                    CodeTone::Terminator,
                );
            } else {
                let rt = func.return_type.map_or("void", |t| type_name(t, lang));
                let params: Vec<String> = func
                    .params
                    .iter()
                    .map(|p| {
                        let arr = if p.is_matrix {
                            "[][]"
                        } else if p.is_array {
                            "[]"
                        } else {
                            ""
                        };
                        format!("{}{} {}", type_name(p.var_type, lang), arr, p.name)
                    })
                    .collect();
                push(
                    lines,
                    format!(
                        "{pad}public static {rt} {}({}) {{",
                        func.name,
                        params.join(", ")
                    ),
                    None,
                    CodeTone::Terminator,
                );
            }
            emit_stmts(&func.body, lang, base_indent + 1, env, lines);
            if !is_main && func.return_type.is_some() && !func.return_var.trim().is_empty() {
                push(
                    lines,
                    format!("{pad}    return {};", func.return_var.trim()),
                    None,
                    CodeTone::Terminator,
                );
            }
            push(lines, format!("{pad}}}"), None, CodeTone::Terminator);
        }
        CodeLang::CSharp => {
            if is_main {
                push(
                    lines,
                    format!("{pad}public static void Main(string[] args) {{"),
                    None,
                    CodeTone::Terminator,
                );
            } else {
                let rt = func.return_type.map_or("void", |t| type_name(t, lang));
                let params: Vec<String> = func
                    .params
                    .iter()
                    .map(|p| {
                        let arr = if p.is_matrix {
                            "[][]"
                        } else if p.is_array {
                            "[]"
                        } else {
                            ""
                        };
                        format!("{}{} {}", type_name(p.var_type, lang), arr, p.name)
                    })
                    .collect();
                push(
                    lines,
                    format!(
                        "{pad}public static {rt} {}({}) {{",
                        func.name,
                        params.join(", ")
                    ),
                    None,
                    CodeTone::Terminator,
                );
            }
            emit_stmts(&func.body, lang, base_indent + 1, env, lines);
            if !is_main && func.return_type.is_some() && !func.return_var.trim().is_empty() {
                push(
                    lines,
                    format!("{pad}    return {};", func.return_var.trim()),
                    None,
                    CodeTone::Terminator,
                );
            }
            push(lines, format!("{pad}}}"), None, CodeTone::Terminator);
        }
        CodeLang::Rust => {
            if is_main {
                push(lines, "fn main() {", None, CodeTone::Terminator);
            } else {
                let params: Vec<String> = func
                    .params
                    .iter()
                    .map(|p| {
                        let base = type_name(p.var_type, lang);
                        if p.is_matrix {
                            format!("{}: &mut Vec<Vec<{base}>>", p.name)
                        } else if p.is_array {
                            format!("{}: &mut Vec<{base}>", p.name)
                        } else {
                            format!("{}: {base}", p.name)
                        }
                    })
                    .collect();
                let ret_suffix = func
                    .return_type
                    .map_or_else(String::new, |t| format!(" -> {}", type_name(t, lang)));
                push(
                    lines,
                    format!("fn {}({}){ret_suffix} {{", func.name, params.join(", ")),
                    None,
                    CodeTone::Terminator,
                );
            }
            emit_stmts(&func.body, lang, 1, env, lines);
            if !is_main && func.return_type.is_some() && !func.return_var.trim().is_empty() {
                push(
                    lines,
                    format!("    return {};", func.return_var.trim()),
                    None,
                    CodeTone::Terminator,
                );
            }
            push(lines, "}", None, CodeTone::Terminator);
        }
        CodeLang::Go => {
            if is_main {
                push(lines, "func main() {", None, CodeTone::Terminator);
            } else {
                let params: Vec<String> = func
                    .params
                    .iter()
                    .map(|p| {
                        let base = type_name(p.var_type, lang);
                        if p.is_matrix {
                            format!("{} [][]{base}", p.name)
                        } else if p.is_array {
                            format!("{} []{base}", p.name)
                        } else {
                            format!("{} {base}", p.name)
                        }
                    })
                    .collect();
                let ret_suffix = func
                    .return_type
                    .map_or_else(String::new, |t| format!(" {}", type_name(t, lang)));
                push(
                    lines,
                    format!("func {}({}){ret_suffix} {{", func.name, params.join(", ")),
                    None,
                    CodeTone::Terminator,
                );
            }
            emit_stmts(&func.body, lang, 1, env, lines);
            if !is_main && func.return_type.is_some() && !func.return_var.trim().is_empty() {
                push(
                    lines,
                    format!("    return {}", func.return_var.trim()),
                    None,
                    CodeTone::Terminator,
                );
            }
            push(lines, "}", None, CodeTone::Terminator);
        }
        CodeLang::Pseudocode => {
            if is_main {
                push(lines, "Funzione Principale", None, CodeTone::Terminator);
            } else {
                let params: Vec<String> = func
                    .params
                    .iter()
                    .map(|p| format!("{} {}", p.var_type.label_it(), p.name))
                    .collect();
                push(
                    lines,
                    format!("Funzione {}({})", func.name, params.join(", ")),
                    None,
                    CodeTone::Terminator,
                );
            }
            emit_stmts(&func.body, lang, 1, env, lines);
            if func.return_type.is_some() && !func.return_var.trim().is_empty() {
                push(
                    lines,
                    format!("    Ritorna {}", func.return_var.trim()),
                    None,
                    CodeTone::Terminator,
                );
            }
            push(lines, "Fine", None, CodeTone::Terminator);
        }
    }
}

fn emit_stmts(
    stmts: &[Statement],
    lang: CodeLang,
    indent: usize,
    env: &VarEnv,
    lines: &mut Vec<CodeLine>,
) {
    let pad = "    ".repeat(indent);
    for stmt in stmts {
        let id = Some(stmt.id);
        match &stmt.kind {
            StmtKind::Declare {
                names,
                var_type,
                is_array,
                array_size,
                array_cols,
            } => {
                let joined = names.join(", ");
                let is_mat = *is_array && !array_cols.trim().is_empty();
                let r = array_size.trim();
                let c = array_cols.trim();
                match lang {
                    CodeLang::Python => {
                        let line = if is_mat {
                            format!("{pad}{joined} = [[None] * ({c}) for _ in range({r})]")
                        } else if *is_array {
                            format!("{pad}{joined} = [None] * ({r})")
                        } else {
                            format!("{pad}# {}: {joined}", var_type.label_it())
                        };
                        push(lines, line, id, CodeTone::Declare);
                    }
                    CodeLang::C => {
                        let line = if *var_type == VarType::String {
                            let decls: Vec<String> = names
                                .iter()
                                .map(|n| {
                                    let n = n.trim();
                                    if is_mat {
                                        format!("{n}[{r}][{c}][256]")
                                    } else if *is_array {
                                        format!("{n}[{r}][256]")
                                    } else {
                                        format!("{n}[256]")
                                    }
                                })
                                .collect();
                            format!("{pad}char {};", decls.join(", "))
                        } else {
                            let t = type_name(*var_type, lang);
                            let decls: Vec<String> = names
                                .iter()
                                .map(|n| {
                                    let n = n.trim();
                                    if is_mat {
                                        format!("{n}[{r}][{c}]")
                                    } else if *is_array {
                                        format!("{n}[{r}]")
                                    } else {
                                        n.to_string()
                                    }
                                })
                                .collect();
                            format!("{pad}{t} {};", decls.join(", "))
                        };
                        push(lines, line, id, CodeTone::Declare);
                    }
                    CodeLang::JavaScript => {
                        let line = if is_mat {
                            format!(
                                "{pad}let {joined} = Array.from({{ length: {r} }}, () => new Array({c}));"
                            )
                        } else if *is_array {
                            format!("{pad}let {joined} = new Array({r});")
                        } else {
                            format!("{pad}let {joined};")
                        };
                        push(lines, line, id, CodeTone::Declare);
                    }
                    CodeLang::Cpp => {
                        let t = type_name(*var_type, lang);
                        let line = if is_mat {
                            format!("{pad}{t} {joined}[{r}][{c}];")
                        } else if *is_array {
                            format!("{pad}{t} {joined}[{r}];")
                        } else {
                            format!("{pad}{t} {joined};")
                        };
                        push(lines, line, id, CodeTone::Declare);
                    }
                    CodeLang::Java | CodeLang::CSharp => {
                        let t = type_name(*var_type, lang);
                        let line = if is_mat {
                            format!("{pad}{t}[][] {joined} = new {t}[{r}][{c}];")
                        } else if *is_array {
                            format!("{pad}{t}[] {joined} = new {t}[{r}];")
                        } else {
                            format!("{pad}{t} {joined};")
                        };
                        push(lines, line, id, CodeTone::Declare);
                    }
                    CodeLang::Rust => {
                        let t = type_name(*var_type, lang);
                        let def = rust_default_value(*var_type);
                        let r_tr = translate_expr_with_env(r, lang, env);
                        let c_tr = translate_expr_with_env(c, lang, env);
                        let r_u = rust_usize_expr(&r_tr);
                        let c_u = rust_usize_expr(&c_tr);
                        for name in names {
                            let n = name.trim();
                            let line = if is_mat {
                                format!(
                                    "{pad}let mut {n}: Vec<Vec<{t}>> = vec![vec![{def}; {c_u}]; {r_u}];"
                                )
                            } else if *is_array {
                                format!("{pad}let mut {n}: Vec<{t}> = vec![{def}; {r_u}];")
                            } else {
                                format!("{pad}let mut {n}: {t} = {def};")
                            };
                            push(lines, line, id, CodeTone::Declare);
                        }
                    }
                    CodeLang::Go => {
                        let t = type_name(*var_type, lang);
                        if is_mat {
                            let r_tr = translate_expr_with_env(r, lang, env);
                            let c_tr = translate_expr_with_env(c, lang, env);
                            for name in names {
                                let n = name.trim();
                                push(
                                    lines,
                                    format!("{pad}{n} := make([][]{t}, {r_tr})"),
                                    id,
                                    CodeTone::Declare,
                                );
                                push(
                                    lines,
                                    format!("{pad}for _r := range {n} {{"),
                                    id,
                                    CodeTone::Declare,
                                );
                                push(
                                    lines,
                                    format!("{pad}    {n}[_r] = make([]{t}, {c_tr})"),
                                    id,
                                    CodeTone::Declare,
                                );
                                push(lines, format!("{pad}}}"), id, CodeTone::Declare);
                            }
                        } else if *is_array {
                            let r_tr = translate_expr_with_env(r, lang, env);
                            for name in names {
                                let n = name.trim();
                                push(
                                    lines,
                                    format!("{pad}{n} := make([]{t}, {r_tr})"),
                                    id,
                                    CodeTone::Declare,
                                );
                            }
                        } else {
                            push(
                                lines,
                                format!("{pad}var {joined} {t}"),
                                id,
                                CodeTone::Declare,
                            );
                        }
                    }
                    CodeLang::Pseudocode => {
                        let line = if is_mat {
                            format!(
                                "{pad}Dichiara Matrice {} {joined}[{r}][{c}]",
                                var_type.label_it()
                            )
                        } else if *is_array {
                            format!("{pad}Dichiara Array {} {joined}[{r}]", var_type.label_it())
                        } else {
                            format!("{pad}Dichiara {} {joined}", var_type.label_it())
                        };
                        push(lines, line, id, CodeTone::Declare);
                    }
                }
            }
            StmtKind::Assign {
                variable,
                expression,
            } => {
                let v = variable.trim();
                let line = match lang {
                    CodeLang::Python => {
                        let expr = translate_expr_with_env(expression, lang, env);
                        format!("{pad}{v} = {expr}")
                    }
                    CodeLang::Pseudocode => {
                        let expr = translate_expr_with_env(expression, lang, env);
                        format!("{pad}Assegna {v} = {expr}")
                    }
                    CodeLang::C => c_assign_line(&pad, v, expression, env),
                    CodeLang::Rust => rust_assign_line(&pad, v, expression, env),
                    CodeLang::Go => {
                        let expr = translate_expr_with_env(expression, lang, env);
                        format!("{pad}{v} = {expr}")
                    }
                    _ => {
                        let expr = translate_expr_with_env(expression, lang, env);
                        format!("{pad}{v} = {expr};")
                    }
                };
                push(lines, line, id, CodeTone::Assign);
            }
            StmtKind::Input { variable } => {
                let v = variable.trim();
                let line = match lang {
                    CodeLang::Python => format!("{pad}{v} = input()"),
                    CodeLang::C => c_scanf_line(&pad, v, env),
                    CodeLang::Cpp => format!("{pad}cin >> {v};"),
                    CodeLang::Java => format!("{pad}{v} = input.nextLine();"),
                    CodeLang::JavaScript => format!("{pad}{v} = prompt(\"Inserisci {v}:\");"),
                    CodeLang::CSharp => format!("{pad}{v} = Console.ReadLine();"),
                    CodeLang::Rust => rust_input_line(&pad, v, env),
                    CodeLang::Go => format!("{pad}fmt.Scan(&{v})"),
                    CodeLang::Pseudocode => format!("{pad}Leggi {v}"),
                };
                push(lines, line, id, CodeTone::Input);
            }
            StmtKind::Output {
                expression,
                newline,
            } => {
                let line = match lang {
                    CodeLang::Python => {
                        let expr = translate_expr_with_env(expression, lang, env);
                        if *newline {
                            format!("{pad}print({expr})")
                        } else {
                            format!("{pad}print({expr}, end=\"\")")
                        }
                    }
                    CodeLang::C => c_printf_line(&pad, expression, *newline, env),
                    CodeLang::Cpp => {
                        let expr = translate_expr_with_env(expression, lang, env);
                        if *newline {
                            format!("{pad}cout << {expr} << endl;")
                        } else {
                            format!("{pad}cout << {expr};")
                        }
                    }
                    CodeLang::Java => {
                        let expr = translate_expr_with_env(expression, lang, env);
                        let m = if *newline { "println" } else { "print" };
                        format!("{pad}System.out.{m}({expr});")
                    }
                    CodeLang::JavaScript => {
                        let expr = translate_expr_with_env(expression, lang, env);
                        format!("{pad}console.log({expr});")
                    }
                    CodeLang::CSharp => {
                        let expr = translate_expr_with_env(expression, lang, env);
                        let m = if *newline { "WriteLine" } else { "Write" };
                        format!("{pad}Console.{m}({expr});")
                    }
                    CodeLang::Rust => rust_print_line(&pad, expression, *newline, env),
                    CodeLang::Go => go_print_line(&pad, expression, *newline, env),
                    CodeLang::Pseudocode => {
                        let expr = translate_expr_with_env(expression, lang, env);
                        format!("{pad}Scrivi {expr}")
                    }
                };
                push(lines, line, id, CodeTone::Output);
            }
            StmtKind::If {
                condition,
                true_branch,
                false_branch,
            } => {
                let cond = translate_expr_with_env(condition, lang, env);
                match lang {
                    CodeLang::Python => {
                        push(lines, format!("{pad}if {cond}:"), id, CodeTone::Decision);
                        if true_branch.is_empty() {
                            push(lines, format!("{pad}    pass"), id, CodeTone::Plain);
                        } else {
                            emit_stmts(true_branch, lang, indent + 1, env, lines);
                        }
                        if !false_branch.is_empty() {
                            push(lines, format!("{pad}else:"), id, CodeTone::Decision);
                            emit_stmts(false_branch, lang, indent + 1, env, lines);
                        }
                    }
                    CodeLang::Pseudocode => {
                        push(
                            lines,
                            format!("{pad}Se {cond} Allora"),
                            id,
                            CodeTone::Decision,
                        );
                        emit_stmts(true_branch, lang, indent + 1, env, lines);
                        if !false_branch.is_empty() {
                            push(lines, format!("{pad}Altrimenti"), id, CodeTone::Decision);
                            emit_stmts(false_branch, lang, indent + 1, env, lines);
                        }
                        push(lines, format!("{pad}Fine Se"), id, CodeTone::Decision);
                    }
                    CodeLang::Rust | CodeLang::Go => {
                        push(lines, format!("{pad}if {cond} {{"), id, CodeTone::Decision);
                        emit_stmts(true_branch, lang, indent + 1, env, lines);
                        if !false_branch.is_empty() {
                            push(lines, format!("{pad}}} else {{"), id, CodeTone::Decision);
                            emit_stmts(false_branch, lang, indent + 1, env, lines);
                        }
                        push(lines, format!("{pad}}}"), id, CodeTone::Decision);
                    }
                    _ => {
                        push(
                            lines,
                            format!("{pad}if ({cond}) {{"),
                            id,
                            CodeTone::Decision,
                        );
                        emit_stmts(true_branch, lang, indent + 1, env, lines);
                        if !false_branch.is_empty() {
                            push(lines, format!("{pad}}} else {{"), id, CodeTone::Decision);
                            emit_stmts(false_branch, lang, indent + 1, env, lines);
                        }
                        push(lines, format!("{pad}}}"), id, CodeTone::Decision);
                    }
                }
            }
            StmtKind::While { condition, body } => {
                let cond = translate_expr_with_env(condition, lang, env);
                match lang {
                    CodeLang::Python => {
                        push(lines, format!("{pad}while {cond}:"), id, CodeTone::Loop);
                        if body.is_empty() {
                            push(lines, format!("{pad}    pass"), id, CodeTone::Plain);
                        } else {
                            emit_stmts(body, lang, indent + 1, env, lines);
                        }
                    }
                    CodeLang::Pseudocode => {
                        push(lines, format!("{pad}Mentre {cond}"), id, CodeTone::Loop);
                        emit_stmts(body, lang, indent + 1, env, lines);
                        push(lines, format!("{pad}Fine Mentre"), id, CodeTone::Loop);
                    }
                    CodeLang::Rust => {
                        push(lines, format!("{pad}while {cond} {{"), id, CodeTone::Loop);
                        emit_stmts(body, lang, indent + 1, env, lines);
                        push(lines, format!("{pad}}}"), id, CodeTone::Loop);
                    }
                    CodeLang::Go => {
                        push(lines, format!("{pad}for {cond} {{"), id, CodeTone::Loop);
                        emit_stmts(body, lang, indent + 1, env, lines);
                        push(lines, format!("{pad}}}"), id, CodeTone::Loop);
                    }
                    _ => {
                        push(lines, format!("{pad}while ({cond}) {{"), id, CodeTone::Loop);
                        emit_stmts(body, lang, indent + 1, env, lines);
                        push(lines, format!("{pad}}}"), id, CodeTone::Loop);
                    }
                }
            }
            StmtKind::Do { condition, body } => {
                let cond = translate_expr_with_env(condition, lang, env);
                match lang {
                    CodeLang::Python => {
                        push(lines, format!("{pad}while True:"), id, CodeTone::Loop);
                        emit_stmts(body, lang, indent + 1, env, lines);
                        push(
                            lines,
                            format!("{pad}    if not ({cond}): break"),
                            id,
                            CodeTone::Loop,
                        );
                    }
                    CodeLang::Pseudocode => {
                        push(lines, format!("{pad}Ripeti"), id, CodeTone::Loop);
                        emit_stmts(body, lang, indent + 1, env, lines);
                        push(lines, format!("{pad}Finché {cond}"), id, CodeTone::Loop);
                    }
                    CodeLang::Rust => {
                        push(lines, format!("{pad}loop {{"), id, CodeTone::Loop);
                        emit_stmts(body, lang, indent + 1, env, lines);
                        push(
                            lines,
                            format!("{pad}    if !({cond}) {{"),
                            id,
                            CodeTone::Loop,
                        );
                        push(lines, format!("{pad}        break;"), id, CodeTone::Loop);
                        push(lines, format!("{pad}    }}"), id, CodeTone::Loop);
                        push(lines, format!("{pad}}}"), id, CodeTone::Loop);
                    }
                    CodeLang::Go => {
                        push(lines, format!("{pad}for {{"), id, CodeTone::Loop);
                        emit_stmts(body, lang, indent + 1, env, lines);
                        push(
                            lines,
                            format!("{pad}    if !({cond}) {{"),
                            id,
                            CodeTone::Loop,
                        );
                        push(lines, format!("{pad}        break"), id, CodeTone::Loop);
                        push(lines, format!("{pad}    }}"), id, CodeTone::Loop);
                        push(lines, format!("{pad}}}"), id, CodeTone::Loop);
                    }
                    _ => {
                        push(lines, format!("{pad}do {{"), id, CodeTone::Loop);
                        emit_stmts(body, lang, indent + 1, env, lines);
                        push(
                            lines,
                            format!("{pad}}} while ({cond});"),
                            id,
                            CodeTone::Loop,
                        );
                    }
                }
            }
            StmtKind::For {
                variable,
                start,
                end,
                direction,
                step,
                body,
            } => {
                let v = variable.trim();
                let s = translate_expr_with_env(start, lang, env);
                let e = translate_expr_with_env(end, lang, env);
                let st = if step.trim().is_empty() {
                    "1"
                } else {
                    step.trim()
                };
                match lang {
                    CodeLang::Python => {
                        let header = match direction {
                            ForDirection::Increasing => {
                                format!("{pad}for {v} in range({s}, {e} + 1, {st}):")
                            }
                            ForDirection::Decreasing => {
                                format!("{pad}for {v} in range({s}, {e} - 1, -{st}):")
                            }
                        };
                        push(lines, header, id, CodeTone::Loop);
                        if body.is_empty() {
                            push(lines, format!("{pad}    pass"), id, CodeTone::Plain);
                        } else {
                            emit_stmts(body, lang, indent + 1, env, lines);
                        }
                    }
                    CodeLang::Pseudocode => {
                        push(
                            lines,
                            format!("{pad}Per {v} = {s} a {e} (passo {st})"),
                            id,
                            CodeTone::Loop,
                        );
                        emit_stmts(body, lang, indent + 1, env, lines);
                        push(lines, format!("{pad}Fine Per"), id, CodeTone::Loop);
                    }
                    CodeLang::Rust => {
                        let header = match (direction, st == "1") {
                            (ForDirection::Increasing, true) => {
                                format!("{pad}for {v} in {s}..={e} {{")
                            }
                            (ForDirection::Increasing, false) => {
                                let step_u = rust_usize_expr(st);
                                format!("{pad}for {v} in ({s}..={e}).step_by({step_u}) {{")
                            }
                            (ForDirection::Decreasing, true) => {
                                format!("{pad}for {v} in ({e}..={s}).rev() {{")
                            }
                            (ForDirection::Decreasing, false) => {
                                let step_u = rust_usize_expr(st);
                                format!("{pad}for {v} in ({e}..={s}).rev().step_by({step_u}) {{")
                            }
                        };
                        push(lines, header, id, CodeTone::Loop);
                        emit_stmts(body, lang, indent + 1, env, lines);
                        push(lines, format!("{pad}}}"), id, CodeTone::Loop);
                    }
                    CodeLang::Go => {
                        let (cmp, upd) = match (direction, st == "1") {
                            (ForDirection::Increasing, true) => ("<=", format!("{v}++")),
                            (ForDirection::Increasing, false) => ("<=", format!("{v} += {st}")),
                            (ForDirection::Decreasing, true) => (">=", format!("{v}--")),
                            (ForDirection::Decreasing, false) => (">=", format!("{v} -= {st}")),
                        };
                        push(
                            lines,
                            format!("{pad}for {v} = {s}; {v} {cmp} {e}; {upd} {{"),
                            id,
                            CodeTone::Loop,
                        );
                        emit_stmts(body, lang, indent + 1, env, lines);
                        push(lines, format!("{pad}}}"), id, CodeTone::Loop);
                    }
                    _ => {
                        let (cmp, upd) = match direction {
                            ForDirection::Increasing => ("<=", format!("{v} += {st}")),
                            ForDirection::Decreasing => (">=", format!("{v} -= {st}")),
                        };
                        push(
                            lines,
                            format!("{pad}for ({v} = {s}; {v} {cmp} {e}; {upd}) {{"),
                            id,
                            CodeTone::Loop,
                        );
                        emit_stmts(body, lang, indent + 1, env, lines);
                        push(lines, format!("{pad}}}"), id, CodeTone::Loop);
                    }
                }
            }
            StmtKind::Call { expression } => {
                let expr = translate_expr_with_env(expression, lang, env);
                let line = match lang {
                    CodeLang::Python | CodeLang::Go => format!("{pad}{expr}"),
                    CodeLang::Pseudocode => format!("{pad}Chiama {expr}"),
                    _ => format!("{pad}{expr};"),
                };
                push(lines, line, id, CodeTone::Call);
            }
            StmtKind::Comment { text } => {
                let prefix = match lang {
                    CodeLang::Python => "#",
                    _ => "//",
                };
                push(
                    lines,
                    format!("{pad}{prefix} {}", text.trim()),
                    id,
                    CodeTone::Comment,
                );
            }
            StmtKind::Breakpoint { condition } => {
                let prefix = match lang {
                    CodeLang::Python => "#",
                    _ => "//",
                };
                let cond = if condition.trim().is_empty() {
                    "Breakpoint".to_string()
                } else {
                    format!("Breakpoint se {}", condition.trim())
                };
                push(
                    lines,
                    format!("{pad}{prefix} {cond}"),
                    id,
                    CodeTone::Comment,
                );
            }
            StmtKind::TurtleForward { distance, pen_down } => {
                let d = translate_expr_with_env(distance, lang, env);
                let cmd = if *pen_down { "forward" } else { "move" };
                let line = match lang {
                    CodeLang::C | CodeLang::Rust | CodeLang::Go => {
                        format!("{pad}// turtle.{cmd}({d})")
                    }
                    _ => format!("{pad}turtle.{cmd}({d})"),
                };
                push(lines, line, id, CodeTone::Call);
            }
            StmtKind::TurtleTurn { angle, direction } => {
                let a = translate_expr_with_env(angle, lang, env);
                let cmd = match direction {
                    TurnDirection::Right => "right",
                    TurnDirection::Left => "left",
                };
                let line = match lang {
                    CodeLang::C | CodeLang::Rust | CodeLang::Go => {
                        format!("{pad}// turtle.{cmd}({a})")
                    }
                    _ => format!("{pad}turtle.{cmd}({a})"),
                };
                push(lines, line, id, CodeTone::Call);
            }
            StmtKind::TurtleHome => {
                let line = match lang {
                    CodeLang::C | CodeLang::Rust | CodeLang::Go => format!("{pad}// turtle.home()"),
                    _ => format!("{pad}turtle.home()"),
                };
                push(lines, line, id, CodeTone::Call);
            }
            StmtKind::Open { expression, mode } => {
                let expr = translate_expr_with_env(expression, lang, env);
                let is_write = *mode == FileMode::Write;
                let tone = if is_write {
                    CodeTone::Output
                } else {
                    CodeTone::Input
                };
                let line = match lang {
                    CodeLang::Python => {
                        let m = if is_write { "w" } else { "r" };
                        format!("{pad}file = open({expr}, \"{m}\")")
                    }
                    CodeLang::C => {
                        let m = if is_write { "w" } else { "r" };
                        format!("{pad}FILE *file = fopen({expr}, \"{m}\");")
                    }
                    CodeLang::Cpp => {
                        if is_write {
                            format!("{pad}ofstream file({expr});")
                        } else {
                            format!("{pad}ifstream file({expr});")
                        }
                    }
                    CodeLang::Java => {
                        if is_write {
                            format!(
                                "{pad}PrintWriter file = new PrintWriter(new FileWriter({expr}));"
                            )
                        } else {
                            format!("{pad}Scanner file = new Scanner(new File({expr}));")
                        }
                    }
                    CodeLang::JavaScript => {
                        if is_write {
                            format!("{pad}let file = []; // open {expr} for write")
                        } else {
                            format!(
                                "{pad}let file = fs.readFileSync({expr}, \"utf8\").split(/\\r?\\n/);"
                            )
                        }
                    }
                    CodeLang::CSharp => {
                        if is_write {
                            format!("{pad}StreamWriter file = new StreamWriter({expr});")
                        } else {
                            format!("{pad}StreamReader file = new StreamReader({expr});")
                        }
                    }
                    CodeLang::Rust => {
                        if is_write {
                            format!(
                                "{pad}let mut file = File::create({expr}).expect(\"create error\");"
                            )
                        } else {
                            format!(
                                "{pad}let mut file = BufReader::new(File::open({expr}).expect(\"open error\"));"
                            )
                        }
                    }
                    CodeLang::Go => {
                        if is_write {
                            format!("{pad}file, _ := os.Create({expr})")
                        } else {
                            format!("{pad}file, _ := os.Open({expr})")
                        }
                    }
                    CodeLang::Pseudocode => {
                        let m = if is_write { "scrittura" } else { "lettura" };
                        format!("{pad}Apri {expr} in {m}")
                    }
                };
                push(lines, line, id, tone);
            }
            StmtKind::Read { variable } => {
                let raw_var = variable.trim();
                let var = if lang == CodeLang::Rust {
                    rust_cast_indices(raw_var)
                } else {
                    raw_var.to_string()
                };
                let vt = base_ident(raw_var)
                    .and_then(|b| env.get(b))
                    .map(|i| i.var_type);
                let line = match lang {
                    CodeLang::Python => match vt {
                        Some(VarType::Integer) => format!("{pad}{var} = int(file.readline())"),
                        Some(VarType::Real) => format!("{pad}{var} = float(file.readline())"),
                        _ => format!("{pad}{var} = file.readline().rstrip(\"\\n\")"),
                    },
                    CodeLang::C => match vt {
                        Some(VarType::Integer) => format!("{pad}fscanf(file, \"%d\", &{var});"),
                        Some(VarType::Real) => format!("{pad}fscanf(file, \"%lf\", &{var});"),
                        Some(VarType::Boolean) => format!("{pad}fscanf(file, \"%d\", (int*)&{var});"),
                        _ => format!("{pad}fgets({var}, sizeof({var}), file);"),
                    },
                    CodeLang::Cpp => match vt {
                        Some(VarType::String) => format!("{pad}getline(file, {var});"),
                        _ => format!("{pad}file >> {var};"),
                    },
                    CodeLang::Java => match vt {
                        Some(VarType::Integer) => format!("{pad}{var} = file.nextInt();"),
                        Some(VarType::Real) => format!("{pad}{var} = file.nextDouble();"),
                        Some(VarType::Boolean) => format!("{pad}{var} = file.nextBoolean();"),
                        _ => format!("{pad}{var} = file.nextLine();"),
                    },
                    CodeLang::JavaScript => format!("{pad}{var} = file.shift();"),
                    CodeLang::CSharp => match vt {
                        Some(VarType::Integer) => {
                            format!("{pad}{var} = int.Parse(file.ReadLine());")
                        }
                        Some(VarType::Real) => {
                            format!("{pad}{var} = double.Parse(file.ReadLine());")
                        }
                        Some(VarType::Boolean) => {
                            format!("{pad}{var} = bool.Parse(file.ReadLine());")
                        }
                        _ => format!("{pad}{var} = file.ReadLine();"),
                    },
                    CodeLang::Rust => match vt {
                        Some(VarType::String) | None => format!(
                            "{pad}{{ let mut _l = String::new(); file.read_line(&mut _l).expect(\"read error\"); {var} = _l.trim_end().to_string(); }}"
                        ),
                        Some(_) => format!(
                            "{pad}{{ let mut _l = String::new(); file.read_line(&mut _l).expect(\"read error\"); {var} = _l.trim().parse().expect(\"parse error\"); }}"
                        ),
                    },
                    CodeLang::Go => format!("{pad}fmt.Fscanln(file, &{var})"),
                    CodeLang::Pseudocode => format!("{pad}Leggi da file {var}"),
                };
                push(lines, line, id, CodeTone::Input);
            }
            StmtKind::Write { expression } => {
                let expr = translate_expr_with_env(expression, lang, env);
                let line = match lang {
                    CodeLang::Python => format!("{pad}file.write(str({expr}) + \"\\n\")"),
                    CodeLang::C => format!("{pad}fprintf(file, \"%s\\n\", {expr});"),
                    CodeLang::Cpp => format!("{pad}file << {expr} << endl;"),
                    CodeLang::Java => format!("{pad}file.println({expr});"),
                    CodeLang::JavaScript => format!("{pad}file.push(String({expr}));"),
                    CodeLang::CSharp => format!("{pad}file.WriteLine({expr});"),
                    CodeLang::Rust => {
                        format!("{pad}writeln!(file, \"{{}}\", {expr}).expect(\"write error\");")
                    }
                    CodeLang::Go => format!("{pad}fmt.Fprintln(file, {expr})"),
                    CodeLang::Pseudocode => format!("{pad}Scrivi su file {expr}"),
                };
                push(lines, line, id, CodeTone::Output);
            }
            StmtKind::Close => {
                let line = match lang {
                    CodeLang::Python => format!("{pad}file.close()"),
                    CodeLang::C => format!("{pad}fclose(file);"),
                    CodeLang::Cpp | CodeLang::Java => format!("{pad}file.close();"),
                    CodeLang::JavaScript => format!("{pad}// close file"),
                    CodeLang::CSharp => format!("{pad}file.Close();"),
                    CodeLang::Rust => format!("{pad}drop(file);"),
                    CodeLang::Go => format!("{pad}file.Close()"),
                    CodeLang::Pseudocode => format!("{pad}Chiudi file"),
                };
                push(lines, line, id, CodeTone::Call);
            }
        }
    }
}

fn type_name(vt: VarType, lang: CodeLang) -> &'static str {
    match (vt, lang) {
        (VarType::Integer, CodeLang::Rust) => "i64",
        (VarType::Integer, _) => "int",
        (VarType::Real, CodeLang::Rust) => "f64",
        (VarType::Real, CodeLang::Go) => "float64",
        (VarType::Real, _) => "double",
        (VarType::String, CodeLang::Java | CodeLang::Rust) => "String",
        (VarType::String, CodeLang::C) => "char*",
        (VarType::String, _) => "string",
        (VarType::Boolean, CodeLang::Java) => "boolean",
        (VarType::Boolean, _) => "bool",
    }
}

fn rust_default_value(vt: VarType) -> &'static str {
    match vt {
        VarType::Integer => "0",
        VarType::Real => "0.0",
        VarType::String => "String::new()",
        VarType::Boolean => "false",
    }
}

fn rust_usize_expr(expr: &str) -> String {
    let t = expr.trim();
    if t.is_empty() {
        return "0".to_string();
    }
    if t.chars().all(|c| c.is_ascii_digit()) {
        return t.to_string();
    }
    if t.ends_with("as usize") {
        return t.to_string();
    }
    if t.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        format!("{t} as usize")
    } else {
        format!("({t}) as usize")
    }
}

fn c_format_spec(vt: VarType) -> &'static str {
    match vt {
        VarType::Integer | VarType::Boolean => "%d",
        VarType::Real => "%g",
        VarType::String => "%s",
    }
}

fn c_scanf_line(pad: &str, v: &str, env: &VarEnv) -> String {
    match env.get(v).map(|info| info.var_type) {
        Some(VarType::Real) => format!("{pad}scanf(\"%lf\", &{v});"),
        Some(VarType::String) => format!("{pad}scanf(\"%255s\", {v});"),
        Some(VarType::Boolean) => {
            format!("{pad}{{ int _tmp; scanf(\"%d\", &_tmp); {v} = (_tmp != 0); }}")
        }
        Some(VarType::Integer) | None => format!("{pad}scanf(\"%d\", &{v});"),
    }
}

fn c_assign_line(pad: &str, v: &str, raw_expr: &str, env: &VarEnv) -> String {
    if env
        .get(v)
        .is_some_and(|info| info.var_type == VarType::String)
    {
        let parts = split_concat_parts(raw_expr);
        if parts.len() > 1 {
            let (fmt, args) = build_c_format(&parts, false, env);
            return format!(
                "{pad}snprintf({v}, sizeof({v}), \"{fmt}\", {});",
                args.join(", ")
            );
        }
        let expr = translate_expr_with_env(raw_expr, CodeLang::C, env);
        return format!("{pad}strcpy({v}, {expr});");
    }
    let expr = translate_expr_with_env(raw_expr, CodeLang::C, env);
    format!("{pad}{v} = {expr};")
}

fn build_c_format(parts: &[String], newline: bool, env: &VarEnv) -> (String, Vec<String>) {
    let mut fmt = String::new();
    let mut args = Vec::new();
    for part in parts {
        if let Some(lit) = unquote_string_literal(part) {
            fmt.push_str(&lit.replace('%', "%%"));
        } else {
            let translated = translate_expr_with_env(part, CodeLang::C, env);
            let vt = infer_expr_type(part, env).unwrap_or(VarType::Integer);
            fmt.push_str(c_format_spec(vt));
            args.push(translated);
        }
    }
    if newline {
        fmt.push_str("\\n");
    }
    (fmt, args)
}

fn c_printf_line(pad: &str, raw_expr: &str, newline: bool, env: &VarEnv) -> String {
    let parts = split_concat_parts(raw_expr);
    let (fmt, args) = build_c_format(&parts, newline, env);
    if args.is_empty() {
        format!("{pad}printf(\"{fmt}\");")
    } else {
        format!("{pad}printf(\"{fmt}\", {});", args.join(", "))
    }
}

fn rust_input_line(pad: &str, v: &str, env: &VarEnv) -> String {
    let target = rust_cast_indices(v);
    match env.get(v).map(|info| info.var_type) {
        Some(VarType::Integer) => {
            format!("{pad}{target} = read_line().parse::<i64>().unwrap_or(0);")
        }
        Some(VarType::Real) => {
            format!("{pad}{target} = read_line().parse::<f64>().unwrap_or(0.0);")
        }
        Some(VarType::Boolean) => {
            format!("{pad}{target} = read_line().parse::<bool>().unwrap_or(false);")
        }
        Some(VarType::String) => format!("{pad}{target} = read_line();"),
        None => format!("{pad}{target} = read_line().parse().unwrap_or_default();"),
    }
}

fn build_rust_format(parts: &[String], env: &VarEnv) -> (String, Vec<String>) {
    let mut fmt = String::new();
    let mut args = Vec::new();
    for part in parts {
        if let Some(lit) = unquote_string_literal(part) {
            fmt.push_str(&lit.replace('{', "{{").replace('}', "}}"));
        } else {
            let translated = translate_expr_with_env(part, CodeLang::Rust, env);
            fmt.push_str("{}");
            args.push(translated);
        }
    }
    (fmt, args)
}

fn rust_assign_line(pad: &str, v: &str, raw_expr: &str, env: &VarEnv) -> String {
    let target = rust_cast_indices(v);
    if env
        .get(v)
        .is_some_and(|info| info.var_type == VarType::String)
    {
        let parts = split_concat_parts(raw_expr);
        if parts.len() > 1 {
            let (fmt, args) = build_rust_format(&parts, env);
            return format!("{pad}{target} = format!(\"{fmt}\", {});", args.join(", "));
        }
        let expr = translate_expr_with_env(raw_expr, CodeLang::Rust, env);
        if unquote_string_literal(raw_expr.trim()).is_some() {
            return format!("{pad}{target} = {expr}.to_string();");
        }
        return format!("{pad}{target} = {expr};");
    }
    let expr = translate_expr_with_env(raw_expr, CodeLang::Rust, env);
    format!("{pad}{target} = {expr};")
}

fn rust_print_line(pad: &str, raw_expr: &str, newline: bool, env: &VarEnv) -> String {
    let macro_name = if newline { "println!" } else { "print!" };
    let parts = split_concat_parts(raw_expr);
    let (fmt, args) = build_rust_format(&parts, env);
    if args.is_empty() {
        format!("{pad}{macro_name}(\"{fmt}\");")
    } else {
        format!("{pad}{macro_name}(\"{fmt}\", {});", args.join(", "))
    }
}

fn go_print_line(pad: &str, raw_expr: &str, newline: bool, env: &VarEnv) -> String {
    let parts = split_concat_parts(raw_expr);
    if parts.len() == 1 {
        let func_name = if newline { "Println" } else { "Print" };
        let expr = translate_expr_with_env(&parts[0], CodeLang::Go, env);
        return format!("{pad}fmt.{func_name}({expr})");
    }
    let mut fmt = String::new();
    let mut args = Vec::new();
    for part in &parts {
        if let Some(lit) = unquote_string_literal(part) {
            fmt.push_str(&lit.replace('%', "%%"));
        } else {
            let translated = translate_expr_with_env(part, CodeLang::Go, env);
            fmt.push_str("%v");
            args.push(translated);
        }
    }
    if newline {
        fmt.push_str("\\n");
    }
    if args.is_empty() {
        format!("{pad}fmt.Printf(\"{fmt}\")")
    } else {
        format!("{pad}fmt.Printf(\"{fmt}\", {})", args.join(", "))
    }
}

fn split_concat_parts(expr: &str) -> Vec<String> {
    let trimmed = expr.trim();
    let bytes = trimmed.as_bytes();
    let mut parts = Vec::new();
    let mut start = 0usize;
    let mut i = 0usize;
    let mut in_string = false;
    let mut escaped = false;
    let mut paren_depth = 0usize;
    let mut bracket_depth = 0usize;

    while i < bytes.len() {
        let b = bytes[i];
        if in_string {
            if escaped {
                escaped = false;
            } else if b == b'\\' {
                escaped = true;
            } else if b == b'"' {
                in_string = false;
            }
            i += 1;
            continue;
        }
        match b {
            b'"' => in_string = true,
            b'(' => paren_depth += 1,
            b')' => paren_depth = paren_depth.saturating_sub(1),
            b'[' => bracket_depth += 1,
            b']' => bracket_depth = bracket_depth.saturating_sub(1),
            b'&' if paren_depth == 0 && bracket_depth == 0 => {
                let prev_amp = i > 0 && bytes[i - 1] == b'&';
                let next_amp = i + 1 < bytes.len() && bytes[i + 1] == b'&';
                if !prev_amp && !next_amp {
                    let seg = trimmed[start..i].trim();
                    if !seg.is_empty() {
                        parts.push(seg.to_string());
                    }
                    start = i + 1;
                }
            }
            _ => {}
        }
        i += 1;
    }

    let tail = trimmed[start..].trim();
    if !tail.is_empty() {
        parts.push(tail.to_string());
    }
    if parts.is_empty() {
        parts.push(trimmed.to_string());
    }
    parts
}

fn unquote_string_literal(s: &str) -> Option<&str> {
    let t = s.trim();
    if t.len() < 2 || !t.starts_with('"') || !t.ends_with('"') {
        return None;
    }
    let inner = &t[1..t.len() - 1];
    let mut escaped = false;
    for ch in inner.chars() {
        if escaped {
            escaped = false;
        } else if ch == '\\' {
            escaped = true;
        } else if ch == '"' {
            return None;
        }
    }
    if escaped {
        return None;
    }
    Some(inner)
}

fn infer_expr_type(expr: &str, env: &VarEnv) -> Option<VarType> {
    let t = expr.trim();
    if t.is_empty() {
        return None;
    }
    if unquote_string_literal(t).is_some() {
        return Some(VarType::String);
    }
    if t.eq_ignore_ascii_case("true") || t.eq_ignore_ascii_case("false") {
        return Some(VarType::Boolean);
    }
    if t.parse::<i64>().is_ok() {
        return Some(VarType::Integer);
    }
    if t.parse::<f64>().is_ok() {
        return Some(VarType::Real);
    }
    if t.starts_with('(') && t.ends_with(')') && is_balanced_outer_parens(t) {
        return infer_expr_type(&t[1..t.len() - 1], env);
    }
    if let Some(paren_pos) = t.find('(') {
        let fname = t[..paren_pos].trim();
        if !fname.is_empty()
            && fname.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
            && t.ends_with(')')
        {
            let lower = fname.to_ascii_lowercase();
            if let Some(&rt) = env.func_returns.get(&lower) {
                return Some(rt);
            }
            return match lower.as_str() {
                "sqrt" | "sin" | "cos" | "tan" | "abs" | "toreal" | "log" | "log10" => {
                    Some(VarType::Real)
                }
                "tostring" | "tochar" => Some(VarType::String),
                "len" | "size" | "rows" | "cols" | "tointeger" | "tocode" | "random" => {
                    Some(VarType::Integer)
                }
                _ => None,
            };
        }
    }
    if let Some(info) = env.get(t) {
        let after_base = t[base_ident(t).map_or(0, str::len)..].trim();
        if after_base.is_empty() || after_base.starts_with('[') {
            return Some(info.var_type);
        }
    }
    // Scan tokens for any Real variable or floating-point indicator.
    let mut saw_real = false;
    let mut in_string = false;
    let mut escaped = false;
    let mut tok = String::new();
    for ch in t.chars() {
        if in_string {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_string = false;
            }
            continue;
        }
        if ch == '"' {
            in_string = true;
            continue;
        }
        if ch == '.' {
            saw_real = true;
        }
        if ch.is_ascii_alphanumeric() || ch == '_' {
            tok.push(ch);
        } else {
            if !tok.is_empty() {
                if env
                    .get(&tok)
                    .is_some_and(|info| info.var_type == VarType::Real)
                {
                    saw_real = true;
                }
                tok.clear();
            }
        }
    }
    if !tok.is_empty()
        && env
            .get(&tok)
            .is_some_and(|info| info.var_type == VarType::Real)
    {
        saw_real = true;
    }
    if saw_real {
        Some(VarType::Real)
    } else {
        Some(VarType::Integer)
    }
}

fn is_balanced_outer_parens(s: &str) -> bool {
    let mut depth = 0usize;
    let mut in_string = false;
    let mut escaped = false;
    let chars: Vec<char> = s.chars().collect();
    for (idx, &ch) in chars.iter().enumerate() {
        if in_string {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_string = false;
            }
            continue;
        }
        match ch {
            '"' => in_string = true,
            '(' => depth += 1,
            ')' => {
                depth = depth.saturating_sub(1);
                if depth == 0 && idx + 1 < chars.len() {
                    return false;
                }
            }
            _ => {}
        }
    }
    depth == 0
}

fn replace_single_arg_call<F>(expr: &str, name: &str, mut replacer: F) -> String
where
    F: FnMut(&str) -> Option<String>,
{
    let name_lower = name.to_ascii_lowercase();
    let bytes = expr.as_bytes();
    let mut out = String::with_capacity(expr.len());
    let mut i = 0usize;
    let mut in_string = false;
    let mut escaped = false;

    while i < bytes.len() {
        let ch = expr[i..].chars().next().unwrap();
        if in_string {
            out.push(ch);
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_string = false;
            }
            i += ch.len_utf8();
            continue;
        }
        if ch == '"' {
            in_string = true;
            out.push(ch);
            i += 1;
            continue;
        }

        let prev_is_ident = i > 0
            && expr[..i]
                .chars()
                .next_back()
                .is_some_and(|c| c.is_ascii_alphanumeric() || c == '_');
        if !prev_is_ident
            && i + name_lower.len() < bytes.len()
            && expr.is_char_boundary(i + name_lower.len())
            && expr[i..i + name_lower.len()].eq_ignore_ascii_case(&name_lower)
            && bytes[i + name_lower.len()] == b'('
        {
            // Find matching closing paren
            let arg_start = i + name_lower.len() + 1;
            let mut depth = 1usize;
            let mut j = arg_start;
            let mut arg_in_str = false;
            let mut arg_esc = false;
            while j < bytes.len() && depth > 0 {
                let c = bytes[j];
                if arg_in_str {
                    if arg_esc {
                        arg_esc = false;
                    } else if c == b'\\' {
                        arg_esc = true;
                    } else if c == b'"' {
                        arg_in_str = false;
                    }
                } else {
                    match c {
                        b'"' => arg_in_str = true,
                        b'(' => depth += 1,
                        b')' => depth -= 1,
                        _ => {}
                    }
                }
                j += 1;
            }
            if depth == 0 {
                let arg = expr[arg_start..j - 1].trim();
                if let Some(replacement) = replacer(arg) {
                    out.push_str(&replacement);
                    i = j;
                    continue;
                }
            }
        }

        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

fn rust_cast_indices(expr: &str) -> String {
    let bytes = expr.as_bytes();
    let mut out = String::with_capacity(expr.len() + 8);
    let mut i = 0usize;
    let mut in_string = false;
    let mut escaped = false;

    while i < bytes.len() {
        let ch = expr[i..].chars().next().unwrap();
        if in_string {
            out.push(ch);
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_string = false;
            }
            i += ch.len_utf8();
            continue;
        }
        if ch == '"' {
            in_string = true;
            out.push(ch);
            i += 1;
            continue;
        }
        if ch == '[' {
            let mut depth = 1usize;
            let mut j = i + 1;
            let mut inner_str = false;
            let mut inner_esc = false;
            while j < bytes.len() && depth > 0 {
                let c = bytes[j];
                if inner_str {
                    if inner_esc {
                        inner_esc = false;
                    } else if c == b'\\' {
                        inner_esc = true;
                    } else if c == b'"' {
                        inner_str = false;
                    }
                } else {
                    match c {
                        b'"' => inner_str = true,
                        b'[' => depth += 1,
                        b']' => depth -= 1,
                        _ => {}
                    }
                }
                j += 1;
            }
            if depth == 0 {
                let inner_raw = &expr[i + 1..j - 1];
                let inner_rec = rust_cast_indices(inner_raw);
                let idx_expr = rust_usize_expr(&inner_rec);
                out.push('[');
                out.push_str(&idx_expr);
                out.push(']');
                i = j;
                continue;
            }
        }
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

fn translate_expr_with_env(expr: &str, lang: CodeLang, env: &VarEnv) -> String {
    let mut out = expr.trim().to_string();
    match lang {
        CodeLang::Python => {
            out = out.replace("&&", " and ").replace("||", " or ");
            out = out.replace(" & ", " + ").replace('^', "**");
        }
        CodeLang::C => {
            out = out.replace(" & ", " + ");
            out = replace_single_arg_call(&out, "Rows", |arg| {
                env.get(arg)
                    .filter(|info| !info.is_param && info.is_matrix)
                    .map(|_| format!("(int)(sizeof({arg}) / sizeof({arg}[0]))"))
            });
            out = replace_single_arg_call(&out, "Cols", |arg| {
                env.get(arg)
                    .filter(|info| !info.is_param && info.is_matrix)
                    .map(|_| format!("(int)(sizeof({arg}[0]) / sizeof({arg}[0][0]))"))
            });
            out = replace_single_arg_call(&out, "Size", |arg| {
                env.get(arg)
                    .filter(|info| !info.is_param && info.is_array)
                    .map(|_| format!("(int)(sizeof({arg}) / sizeof({arg}[0]))"))
            });
        }
        CodeLang::Cpp | CodeLang::Java | CodeLang::JavaScript | CodeLang::CSharp => {
            out = out.replace(" & ", " + ");
        }
        CodeLang::Rust => {
            out = out.replace(" & ", " + ");
            out = replace_single_arg_call(&out, "Rows", |arg| Some(format!("{arg}.len() as i64")));
            out =
                replace_single_arg_call(&out, "Cols", |arg| Some(format!("{arg}[0].len() as i64")));
            out = replace_single_arg_call(&out, "Size", |arg| Some(format!("{arg}.len() as i64")));
            out = rust_cast_indices(&out);
        }
        CodeLang::Go => {
            out = out.replace(" & ", " + ");
            out = replace_single_arg_call(&out, "Rows", |arg| Some(format!("len({arg})")));
            out = replace_single_arg_call(&out, "Cols", |arg| Some(format!("len({arg}[0])")));
            out = replace_single_arg_call(&out, "Size", |arg| Some(format!("len({arg})")));
        }
        CodeLang::Pseudocode => {}
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Parameter;

    fn joined_code(program: &Program, lang: CodeLang) -> String {
        generate_code(program, lang)
            .into_iter()
            .map(|l| l.text)
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn example_recursive_factorial() -> Program {
        let mut p = Program::new();
        let main_stmts = vec![
            Statement::new(
                p.alloc_id(),
                StmtKind::Comment {
                    text: "Calcolo fattoriale ricorsivo".into(),
                },
            ),
            Statement::new(
                p.alloc_id(),
                StmtKind::Declare {
                    names: vec!["n".into(), "ris".into()],
                    var_type: VarType::Integer,
                    is_array: false,
                    array_size: String::new(),
                    array_cols: String::new(),
                },
            ),
            Statement::new(
                p.alloc_id(),
                StmtKind::Input {
                    variable: "n".into(),
                },
            ),
            Statement::new(
                p.alloc_id(),
                StmtKind::Assign {
                    variable: "ris".into(),
                    expression: "fattoriale(n)".into(),
                },
            ),
            Statement::new(
                p.alloc_id(),
                StmtKind::Output {
                    expression: "\"Fattoriale: \" & ris".into(),
                    newline: true,
                },
            ),
        ];
        p.functions[0].body = main_stmts;

        let func_body = vec![
            Statement::new(
                p.alloc_id(),
                StmtKind::Declare {
                    names: vec!["r".into()],
                    var_type: VarType::Integer,
                    is_array: false,
                    array_size: String::new(),
                    array_cols: String::new(),
                },
            ),
            Statement::new(
                p.alloc_id(),
                StmtKind::If {
                    condition: "n <= 1".into(),
                    true_branch: vec![Statement::new(
                        p.alloc_id(),
                        StmtKind::Assign {
                            variable: "r".into(),
                            expression: "1".into(),
                        },
                    )],
                    false_branch: vec![Statement::new(
                        p.alloc_id(),
                        StmtKind::Assign {
                            variable: "r".into(),
                            expression: "n * fattoriale(n - 1)".into(),
                        },
                    )],
                },
            ),
        ];
        p.functions.push(Function {
            name: "fattoriale".into(),
            params: vec![Parameter {
                name: "n".into(),
                var_type: VarType::Integer,
                is_array: false,
                is_matrix: false,
            }],
            return_type: Some(VarType::Integer),
            return_var: "r".into(),
            body: func_body,
        });
        p
    }

    fn example_all_loops_and_types() -> Program {
        let mut p = Program::new();
        let stmts = vec![
            Statement::new(
                p.alloc_id(),
                StmtKind::Declare {
                    names: vec!["k".into()],
                    var_type: VarType::Integer,
                    is_array: false,
                    array_size: String::new(),
                    array_cols: String::new(),
                },
            ),
            Statement::new(
                p.alloc_id(),
                StmtKind::Declare {
                    names: vec!["nome".into()],
                    var_type: VarType::String,
                    is_array: false,
                    array_size: String::new(),
                    array_cols: String::new(),
                },
            ),
            Statement::new(
                p.alloc_id(),
                StmtKind::Declare {
                    names: vec!["attivo".into()],
                    var_type: VarType::Boolean,
                    is_array: false,
                    array_size: String::new(),
                    array_cols: String::new(),
                },
            ),
            Statement::new(
                p.alloc_id(),
                StmtKind::Assign {
                    variable: "nome".into(),
                    expression: "\"Ada\"".into(),
                },
            ),
            Statement::new(
                p.alloc_id(),
                StmtKind::Assign {
                    variable: "attivo".into(),
                    expression: "true".into(),
                },
            ),
            Statement::new(
                p.alloc_id(),
                StmtKind::Assign {
                    variable: "k".into(),
                    expression: "5".into(),
                },
            ),
            Statement::new(
                p.alloc_id(),
                StmtKind::While {
                    condition: "k > 0".into(),
                    body: vec![Statement::new(
                        p.alloc_id(),
                        StmtKind::Assign {
                            variable: "k".into(),
                            expression: "k - 1".into(),
                        },
                    )],
                },
            ),
            Statement::new(
                p.alloc_id(),
                StmtKind::Do {
                    condition: "k < 3".into(),
                    body: vec![Statement::new(
                        p.alloc_id(),
                        StmtKind::Assign {
                            variable: "k".into(),
                            expression: "k + 1".into(),
                        },
                    )],
                },
            ),
            Statement::new(
                p.alloc_id(),
                StmtKind::For {
                    variable: "k".into(),
                    start: "10".into(),
                    end: "2".into(),
                    direction: ForDirection::Decreasing,
                    step: "2".into(),
                    body: vec![Statement::new(
                        p.alloc_id(),
                        StmtKind::Output {
                            expression: "nome & \": \" & k".into(),
                            newline: false,
                        },
                    )],
                },
            ),
        ];
        p.functions[0].body = stmts;
        p
    }

    #[test]
    fn code_lang_metadata_and_localization() {
        assert_eq!(CodeLang::ALL.len(), 9);
        assert_eq!(
            CodeLang::ALL,
            [
                CodeLang::Python,
                CodeLang::C,
                CodeLang::Cpp,
                CodeLang::Java,
                CodeLang::JavaScript,
                CodeLang::CSharp,
                CodeLang::Rust,
                CodeLang::Go,
                CodeLang::Pseudocode,
            ]
        );
        // label() keeps Italian "Pseudocodice" for settings backward-compatibility
        assert_eq!(CodeLang::Pseudocode.label(), "Pseudocodice");
        assert_eq!(CodeLang::Pseudocode.label_localized(false), "Pseudocodice");
        assert_eq!(CodeLang::Pseudocode.label_localized(true), "Pseudocode");
        assert_eq!(CodeLang::C.label_localized(true), "C");
        assert_eq!(CodeLang::Rust.label_localized(true), "Rust");
        assert_eq!(CodeLang::Go.label_localized(true), "Go");

        let exts: Vec<&str> = CodeLang::ALL.iter().map(|l| l.file_extension()).collect();
        assert_eq!(
            exts,
            vec!["py", "c", "cpp", "java", "js", "cs", "rs", "go", "txt"]
        );
    }

    #[test]
    fn generates_code_in_all_supported_languages() {
        let examples = [
            ("sum_loop", Program::example_sum_loop()),
            ("even_odd", Program::example_even_odd()),
            ("max_of_n", Program::example_max_of_n()),
            ("array_average", Program::example_array_average()),
            ("matrix_2d", Program::example_matrix_2d()),
            ("turtle_star", Program::example_turtle_star()),
            ("recursive_factorial", example_recursive_factorial()),
            ("all_loops_and_types", example_all_loops_and_types()),
        ];
        for (name, prog) in &examples {
            for lang in CodeLang::ALL {
                let lines = generate_code(prog, lang);
                assert!(!lines.is_empty(), "empty code for {name} in {lang:?}");
                assert!(
                    lines.iter().any(|l| l.stmt_id.is_some()),
                    "missing stmt_id sync for {name} in {lang:?}"
                );
            }
        }
    }

    #[test]
    fn c_codegen_sum_loop_and_arrays() {
        let sum_c = joined_code(&Program::example_sum_loop(), CodeLang::C);
        assert!(sum_c.contains("#include <stdio.h>"));
        assert!(sum_c.contains("int main(void) {"));
        assert!(sum_c.contains("int n, i, somma;"));
        assert!(sum_c.contains("scanf(\"%d\", &n);"));
        assert!(sum_c.contains("printf(\"La somma da 1 a %d è %d\\n\", n, somma);"));

        let arr_c = joined_code(&Program::example_array_average(), CodeLang::C);
        assert!(arr_c.contains("double voti[n];"));
        assert!(arr_c.contains("scanf(\"%lf\", &voti[i]);"));
        assert!(arr_c.contains("printf(\"La media dei voti è: %g\\n\", media);"));

        let mat_c = joined_code(&Program::example_matrix_2d(), CodeLang::C);
        assert!(mat_c.contains("int mat[3][3];"));
        assert!(mat_c.contains("sizeof(mat) / sizeof(mat[0])"));
        assert!(mat_c.contains("sizeof(mat[0]) / sizeof(mat[0][0])"));
        assert!(mat_c.contains("mat[i][j] = (i + 1) * (j + 1);"));
    }

    #[test]
    fn rust_codegen_sum_loop_arrays_and_matrix() {
        let sum_rs = joined_code(&Program::example_sum_loop(), CodeLang::Rust);
        assert!(sum_rs.contains("use std::io;"));
        assert!(sum_rs.contains("fn read_line() -> String"));
        assert!(sum_rs.contains("fn main() {"));
        assert!(sum_rs.contains("let mut somma: i64 = 0;"));
        assert!(sum_rs.contains("n = read_line().parse::<i64>().unwrap_or(0);"));
        assert!(sum_rs.contains("for i in 1..=n {"));
        assert!(sum_rs.contains("println!(\"La somma da 1 a {} è {}\", n, somma);"));

        let arr_rs = joined_code(&Program::example_array_average(), CodeLang::Rust);
        assert!(arr_rs.contains("let mut voti: Vec<f64> = vec![0.0; n as usize];"));
        assert!(arr_rs.contains("voti[i as usize] = read_line().parse::<f64>().unwrap_or(0.0);"));

        let mat_rs = joined_code(&Program::example_matrix_2d(), CodeLang::Rust);
        assert!(
            !mat_rs.contains("fn read_line"),
            "unused helper should be omitted"
        );
        assert!(mat_rs.contains("let mut mat: Vec<Vec<i64>> = vec![vec![0; 3]; 3];"));
        assert!(mat_rs.contains("mat.len() as i64 - 1"));
        assert!(mat_rs.contains("mat[0].len() as i64 - 1"));
        assert!(mat_rs.contains("mat[i as usize][j as usize] = (i + 1) * (j + 1);"));
    }

    #[test]
    fn go_codegen_sum_loop_arrays_and_matrix() {
        let sum_go = joined_code(&Program::example_sum_loop(), CodeLang::Go);
        assert!(sum_go.contains("package main"));
        assert!(sum_go.contains("import \"fmt\""));
        assert!(sum_go.contains("func main() {"));
        assert!(sum_go.contains("var n, i, somma int"));
        assert!(sum_go.contains("fmt.Scan(&n)"));
        assert!(sum_go.contains("for i = 1; i <= n; i++ {"));
        assert!(sum_go.contains("fmt.Printf(\"La somma da 1 a %v è %v\\n\", n, somma)"));

        let arr_go = joined_code(&Program::example_array_average(), CodeLang::Go);
        assert!(arr_go.contains("voti := make([]float64, n)"));
        assert!(arr_go.contains("fmt.Scan(&voti[i])"));

        let mat_go = joined_code(&Program::example_matrix_2d(), CodeLang::Go);
        assert!(mat_go.contains("mat := make([][]int, 3)"));
        assert!(mat_go.contains("mat[_r] = make([]int, 3)"));
        assert!(mat_go.contains("len(mat) - 1"));
        assert!(mat_go.contains("len(mat[0]) - 1"));
    }

    #[test]
    fn functions_recursion_loops_and_turtle_comments() {
        let rec = example_recursive_factorial();
        let rec_c = joined_code(&rec, CodeLang::C);
        assert!(rec_c.contains("int fattoriale(int n);"));
        assert!(rec_c.contains("int fattoriale(int n) {"));
        assert!(rec_c.contains("return r;"));

        let rec_rs = joined_code(&rec, CodeLang::Rust);
        assert!(rec_rs.contains("fn fattoriale(n: i64) -> i64 {"));
        assert!(rec_rs.contains("if n <= 1 {"));
        assert!(rec_rs.contains("return r;"));

        let rec_go = joined_code(&rec, CodeLang::Go);
        assert!(rec_go.contains("func fattoriale(n int) int {"));
        assert!(rec_go.contains("if n <= 1 {"));
        assert!(rec_go.contains("return r"));

        let loops = example_all_loops_and_types();
        let loops_c = joined_code(&loops, CodeLang::C);
        assert!(loops_c.contains("char nome[256];"));
        assert!(loops_c.contains("strcpy(nome, \"Ada\");"));
        assert!(loops_c.contains("do {"));
        assert!(loops_c.contains("printf(\"%s: %d\", nome, k);"));

        let loops_rs = joined_code(&loops, CodeLang::Rust);
        assert!(loops_rs.contains("nome = \"Ada\".to_string();"));
        assert!(loops_rs.contains("while k > 0 {"));
        assert!(loops_rs.contains("loop {"));
        assert!(loops_rs.contains("for k in (2..=10).rev().step_by(2) {"));
        assert!(loops_rs.contains("print!(\"{}: {}\", nome, k);"));

        let loops_go = joined_code(&loops, CodeLang::Go);
        assert!(loops_go.contains("for k > 0 {"));
        assert!(loops_go.contains("for {"));
        assert!(loops_go.contains("for k = 10; k >= 2; k -= 2 {"));
        assert!(loops_go.contains("fmt.Printf(\"%v: %v\", nome, k)"));

        let turtle = Program::example_turtle_star();
        for lang in [CodeLang::C, CodeLang::Rust, CodeLang::Go] {
            let lines = generate_code(&turtle, lang);
            let joined: String = lines
                .iter()
                .map(|l| l.text.as_str())
                .collect::<Vec<_>>()
                .join("\n");
            assert!(joined.contains("// turtle.home()"), "{lang:?}");
            assert!(joined.contains("// turtle.forward(120)"), "{lang:?}");
            assert!(joined.contains("// turtle.right(170)"), "{lang:?}");
            assert!(
                lines
                    .iter()
                    .any(|l| l.text.contains("turtle.forward") && l.stmt_id.is_some()),
                "turtle line must stay synchronized with stmt_id for {lang:?}"
            );
        }
        // Go turtle program has no I/O, so no unused fmt import
        let turtle_go = joined_code(&turtle, CodeLang::Go);
        assert!(!turtle_go.contains("import \"fmt\""));
    }

    #[test]
    fn synchronized_stmt_ids_cover_every_statement_in_all_languages() {
        let prog = Program::example_matrix_2d();
        let expected_ids = [1usize, 2, 3, 4, 5, 6, 7, 8, 9];
        for lang in CodeLang::ALL {
            let lines = generate_code(&prog, lang);
            for id in expected_ids {
                assert!(
                    lines.iter().any(|l| l.stmt_id == Some(id)),
                    "stmt_id {id} missing from {lang:?} codegen"
                );
            }
        }
    }

    #[test]
    fn generates_file_io_in_all_nine_languages() {
        let mut prog = Program::new();
        let d_id = prog.alloc_id();
        let ow_id = prog.alloc_id();
        let w_id = prog.alloc_id();
        let c1_id = prog.alloc_id();
        let or_id = prog.alloc_id();
        let r_id = prog.alloc_id();
        let c2_id = prog.alloc_id();
        prog.functions[0].body = vec![
            Statement::new(
                d_id,
                StmtKind::Declare {
                    names: vec!["riga".into()],
                    var_type: VarType::String,
                    is_array: false,
                    array_size: String::new(),
                    array_cols: String::new(),
                },
            ),
            Statement::new(
                ow_id,
                StmtKind::Open {
                    expression: "\"dati.txt\"".into(),
                    mode: FileMode::Write,
                },
            ),
            Statement::new(
                w_id,
                StmtKind::Write {
                    expression: "\"ciao\"".into(),
                },
            ),
            Statement::new(c1_id, StmtKind::Close),
            Statement::new(
                or_id,
                StmtKind::Open {
                    expression: "\"dati.txt\"".into(),
                    mode: FileMode::Read,
                },
            ),
            Statement::new(
                r_id,
                StmtKind::Read {
                    variable: "riga".into(),
                },
            ),
            Statement::new(c2_id, StmtKind::Close),
        ];

        for lang in CodeLang::ALL {
            let lines = generate_code(&prog, lang);
            for sid in [d_id, ow_id, w_id, c1_id, or_id, r_id, c2_id] {
                assert!(
                    lines.iter().any(|l| l.stmt_id == Some(sid)),
                    "File I/O stmt_id {sid} missing in {lang:?}"
                );
            }
            let code = joined_code(&prog, lang);
            assert!(code.contains("dati.txt"), "filename missing in {lang:?}");
        }
        assert!(joined_code(&prog, CodeLang::Python).contains("open(\"dati.txt\", \"w\")"));
        assert!(joined_code(&prog, CodeLang::C).contains("fopen(\"dati.txt\", \"w\")"));
        assert!(joined_code(&prog, CodeLang::Cpp).contains("#include <fstream>"));
        assert!(joined_code(&prog, CodeLang::Java).contains("import java.io.*;"));
        assert!(joined_code(&prog, CodeLang::CSharp).contains("using System.IO;"));
        assert!(joined_code(&prog, CodeLang::Rust).contains("use std::fs::File;"));
        assert!(joined_code(&prog, CodeLang::Go).contains("\"os\""));
        assert!(joined_code(&prog, CodeLang::Pseudocode).contains("Chiudi file"));
    }
}
