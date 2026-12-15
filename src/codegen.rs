use crate::model::{ForDirection, Function, Program, Statement, StmtKind, TurnDirection, VarType};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum CodeLang {
    #[default]
    Python,
    Cpp,
    Java,
    JavaScript,
    CSharp,
    Pseudocode,
}

impl CodeLang {
    pub const ALL: [CodeLang; 6] = [
        Self::Python,
        Self::Cpp,
        Self::Java,
        Self::JavaScript,
        Self::CSharp,
        Self::Pseudocode,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Python => "Python",
            Self::Cpp => "C++",
            Self::Java => "Java",
            Self::JavaScript => "JavaScript",
            Self::CSharp => "C#",
            Self::Pseudocode => "Pseudocodice",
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

pub fn generate_code(program: &Program, lang: CodeLang) -> Vec<CodeLine> {
    let mut lines = Vec::new();
    match lang {
        CodeLang::Cpp => {
            push(&mut lines, "#include <iostream>", None, CodeTone::Plain);
            push(&mut lines, "#include <string>", None, CodeTone::Plain);
            push(&mut lines, "#include <cmath>", None, CodeTone::Plain);
            push(&mut lines, "using namespace std;", None, CodeTone::Plain);
            push(&mut lines, "", None, CodeTone::Plain);
        }
        CodeLang::Java => {
            push(&mut lines, "import java.util.*;", None, CodeTone::Plain);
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
            push(&mut lines, "", None, CodeTone::Plain);
            push(&mut lines, "public class Program {", None, CodeTone::Plain);
        }
        _ => {}
    }

    for (idx, func) in program.functions.iter().enumerate() {
        if idx > 0 {
            push(&mut lines, "", None, CodeTone::Plain);
        }
        emit_function(func, lang, &mut lines);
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

fn emit_function(func: &Function, lang: CodeLang, lines: &mut Vec<CodeLine>) {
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
                emit_stmts(&func.body, lang, 0, lines);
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
                    emit_stmts(&func.body, lang, 1, lines);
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
            emit_stmts(&func.body, lang, 1, lines);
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
        CodeLang::Cpp => {
            if is_main {
                push(lines, "int main() {", None, CodeTone::Terminator);
                emit_stmts(&func.body, lang, 1, lines);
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
                emit_stmts(&func.body, lang, 1, lines);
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
            emit_stmts(&func.body, lang, base_indent + 1, lines);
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
            emit_stmts(&func.body, lang, base_indent + 1, lines);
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
            emit_stmts(&func.body, lang, 1, lines);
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

fn emit_stmts(stmts: &[Statement], lang: CodeLang, indent: usize, lines: &mut Vec<CodeLine>) {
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
                let line = match lang {
                    CodeLang::Python => {
                        if is_mat {
                            format!("{pad}{joined} = [[None] * ({c}) for _ in range({r})]")
                        } else if *is_array {
                            format!("{pad}{joined} = [None] * ({r})")
                        } else {
                            format!("{pad}# {}: {joined}", var_type.label_it())
                        }
                    }
                    CodeLang::JavaScript => {
                        if is_mat {
                            format!(
                                "{pad}let {joined} = Array.from({{ length: {r} }}, () => new Array({c}));"
                            )
                        } else if *is_array {
                            format!("{pad}let {joined} = new Array({r});")
                        } else {
                            format!("{pad}let {joined};")
                        }
                    }
                    CodeLang::Cpp => {
                        let t = type_name(*var_type, lang);
                        if is_mat {
                            format!("{pad}{t} {joined}[{r}][{c}];")
                        } else if *is_array {
                            format!("{pad}{t} {joined}[{r}];")
                        } else {
                            format!("{pad}{t} {joined};")
                        }
                    }
                    CodeLang::Java | CodeLang::CSharp => {
                        let t = type_name(*var_type, lang);
                        if is_mat {
                            format!("{pad}{t}[][] {joined} = new {t}[{r}][{c}];")
                        } else if *is_array {
                            format!("{pad}{t}[] {joined} = new {t}[{r}];")
                        } else {
                            format!("{pad}{t} {joined};")
                        }
                    }
                    CodeLang::Pseudocode => {
                        if is_mat {
                            format!(
                                "{pad}Dichiara Matrice {} {joined}[{r}][{c}]",
                                var_type.label_it()
                            )
                        } else if *is_array {
                            format!("{pad}Dichiara Array {} {joined}[{r}]", var_type.label_it())
                        } else {
                            format!("{pad}Dichiara {} {joined}", var_type.label_it())
                        }
                    }
                };
                push(lines, line, id, CodeTone::Declare);
            }
            StmtKind::Assign {
                variable,
                expression,
            } => {
                let expr = translate_expr(expression, lang);
                let line = match lang {
                    CodeLang::Python => format!("{pad}{} = {expr}", variable.trim()),
                    CodeLang::Pseudocode => format!("{pad}Assegna {} = {expr}", variable.trim()),
                    _ => format!("{pad}{} = {expr};", variable.trim()),
                };
                push(lines, line, id, CodeTone::Assign);
            }
            StmtKind::Input { variable } => {
                let v = variable.trim();
                let line = match lang {
                    CodeLang::Python => format!("{pad}{v} = input()"),
                    CodeLang::Cpp => format!("{pad}cin >> {v};"),
                    CodeLang::Java => format!("{pad}{v} = input.nextLine();"),
                    CodeLang::JavaScript => format!("{pad}{v} = prompt(\"Inserisci {v}:\");"),
                    CodeLang::CSharp => format!("{pad}{v} = Console.ReadLine();"),
                    CodeLang::Pseudocode => format!("{pad}Leggi {v}"),
                };
                push(lines, line, id, CodeTone::Input);
            }
            StmtKind::Output {
                expression,
                newline,
            } => {
                let expr = translate_expr(expression, lang);
                let line = match lang {
                    CodeLang::Python => {
                        if *newline {
                            format!("{pad}print({expr})")
                        } else {
                            format!("{pad}print({expr}, end=\"\")")
                        }
                    }
                    CodeLang::Cpp => {
                        if *newline {
                            format!("{pad}cout << {expr} << endl;")
                        } else {
                            format!("{pad}cout << {expr};")
                        }
                    }
                    CodeLang::Java => {
                        let m = if *newline { "println" } else { "print" };
                        format!("{pad}System.out.{m}({expr});")
                    }
                    CodeLang::JavaScript => format!("{pad}console.log({expr});"),
                    CodeLang::CSharp => {
                        let m = if *newline { "WriteLine" } else { "Write" };
                        format!("{pad}Console.{m}({expr});")
                    }
                    CodeLang::Pseudocode => format!("{pad}Scrivi {expr}"),
                };
                push(lines, line, id, CodeTone::Output);
            }
            StmtKind::If {
                condition,
                true_branch,
                false_branch,
            } => {
                let cond = translate_expr(condition, lang);
                match lang {
                    CodeLang::Python => {
                        push(lines, format!("{pad}if {cond}:"), id, CodeTone::Decision);
                        if true_branch.is_empty() {
                            push(lines, format!("{pad}    pass"), id, CodeTone::Plain);
                        } else {
                            emit_stmts(true_branch, lang, indent + 1, lines);
                        }
                        if !false_branch.is_empty() {
                            push(lines, format!("{pad}else:"), id, CodeTone::Decision);
                            emit_stmts(false_branch, lang, indent + 1, lines);
                        }
                    }
                    CodeLang::Pseudocode => {
                        push(
                            lines,
                            format!("{pad}Se {cond} Allora"),
                            id,
                            CodeTone::Decision,
                        );
                        emit_stmts(true_branch, lang, indent + 1, lines);
                        if !false_branch.is_empty() {
                            push(lines, format!("{pad}Altrimenti"), id, CodeTone::Decision);
                            emit_stmts(false_branch, lang, indent + 1, lines);
                        }
                        push(lines, format!("{pad}Fine Se"), id, CodeTone::Decision);
                    }
                    _ => {
                        push(
                            lines,
                            format!("{pad}if ({cond}) {{"),
                            id,
                            CodeTone::Decision,
                        );
                        emit_stmts(true_branch, lang, indent + 1, lines);
                        if !false_branch.is_empty() {
                            push(lines, format!("{pad}}} else {{"), id, CodeTone::Decision);
                            emit_stmts(false_branch, lang, indent + 1, lines);
                        }
                        push(lines, format!("{pad}}}"), id, CodeTone::Decision);
                    }
                }
            }
            StmtKind::While { condition, body } => {
                let cond = translate_expr(condition, lang);
                match lang {
                    CodeLang::Python => {
                        push(lines, format!("{pad}while {cond}:"), id, CodeTone::Loop);
                        if body.is_empty() {
                            push(lines, format!("{pad}    pass"), id, CodeTone::Plain);
                        } else {
                            emit_stmts(body, lang, indent + 1, lines);
                        }
                    }
                    CodeLang::Pseudocode => {
                        push(lines, format!("{pad}Mentre {cond}"), id, CodeTone::Loop);
                        emit_stmts(body, lang, indent + 1, lines);
                        push(lines, format!("{pad}Fine Mentre"), id, CodeTone::Loop);
                    }
                    _ => {
                        push(lines, format!("{pad}while ({cond}) {{"), id, CodeTone::Loop);
                        emit_stmts(body, lang, indent + 1, lines);
                        push(lines, format!("{pad}}}"), id, CodeTone::Loop);
                    }
                }
            }
            StmtKind::Do { condition, body } => {
                let cond = translate_expr(condition, lang);
                match lang {
                    CodeLang::Python => {
                        push(lines, format!("{pad}while True:"), id, CodeTone::Loop);
                        emit_stmts(body, lang, indent + 1, lines);
                        push(
                            lines,
                            format!("{pad}    if not ({cond}): break"),
                            id,
                            CodeTone::Loop,
                        );
                    }
                    CodeLang::Pseudocode => {
                        push(lines, format!("{pad}Ripeti"), id, CodeTone::Loop);
                        emit_stmts(body, lang, indent + 1, lines);
                        push(lines, format!("{pad}Finché {cond}"), id, CodeTone::Loop);
                    }
                    _ => {
                        push(lines, format!("{pad}do {{"), id, CodeTone::Loop);
                        emit_stmts(body, lang, indent + 1, lines);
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
                let s = translate_expr(start, lang);
                let e = translate_expr(end, lang);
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
                            emit_stmts(body, lang, indent + 1, lines);
                        }
                    }
                    CodeLang::Pseudocode => {
                        push(
                            lines,
                            format!("{pad}Per {v} = {s} a {e} (passo {st})"),
                            id,
                            CodeTone::Loop,
                        );
                        emit_stmts(body, lang, indent + 1, lines);
                        push(lines, format!("{pad}Fine Per"), id, CodeTone::Loop);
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
                        emit_stmts(body, lang, indent + 1, lines);
                        push(lines, format!("{pad}}}"), id, CodeTone::Loop);
                    }
                }
            }
            StmtKind::Call { expression } => {
                let expr = translate_expr(expression, lang);
                let line = match lang {
                    CodeLang::Python => format!("{pad}{expr}"),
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
                let d = translate_expr(distance, lang);
                let cmd = if *pen_down { "forward" } else { "move" };
                push(lines, format!("{pad}turtle.{cmd}({d})"), id, CodeTone::Call);
            }
            StmtKind::TurtleTurn { angle, direction } => {
                let a = translate_expr(angle, lang);
                let cmd = match direction {
                    TurnDirection::Right => "right",
                    TurnDirection::Left => "left",
                };
                push(lines, format!("{pad}turtle.{cmd}({a})"), id, CodeTone::Call);
            }
            StmtKind::TurtleHome => {
                push(lines, format!("{pad}turtle.home()"), id, CodeTone::Call);
            }
        }
    }
}

fn type_name(vt: VarType, lang: CodeLang) -> &'static str {
    match (vt, lang) {
        (VarType::Integer, _) => "int",
        (VarType::Real, _) => "double",
        (VarType::String, CodeLang::Java) => "String",
        (VarType::String, _) => "string",
        (VarType::Boolean, CodeLang::Java) => "boolean",
        (VarType::Boolean, _) => "bool",
    }
}

fn translate_expr(expr: &str, lang: CodeLang) -> String {
    let mut out = expr.trim().to_string();
    match lang {
        CodeLang::Python => {
            out = out.replace("&&", " and ").replace("||", " or ");
            out = out.replace(" & ", " + ").replace("^", "**");
        }
        CodeLang::Cpp | CodeLang::Java | CodeLang::JavaScript | CodeLang::CSharp => {
            out = out.replace(" & ", " + ");
        }
        CodeLang::Pseudocode => {}
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_code_in_all_supported_languages() {
        let prog = Program::example_sum_loop();
        for lang in CodeLang::ALL {
            let lines = generate_code(&prog, lang);
            assert!(!lines.is_empty(), "codice vuoto per {:?}", lang);
            assert!(lines.iter().any(|l| l.stmt_id.is_some()));
        }
    }
}
