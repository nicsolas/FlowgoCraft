use crate::canvas::export_function_svg;
use crate::codegen::{generate_code, CodeLang};
use crate::cpp_import::import_cpp;
use crate::eval::{ConsoleKind, Interpreter, StepResult};
use crate::model::{read_text_lossy, Program, Statement, StmtKind};
use crate::theme::Palette;
use serde_json::{json, Value};
use std::fs;
use std::io::{self, BufRead, Write};
use std::path::Path;

/// Avvia il server MCP (Model Context Protocol) su stdio (JSON-RPC 2.0).
pub fn run_stdio_server() -> Result<(), String> {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut out = stdout.lock();

    for line_res in stdin.lock().lines() {
        let line = line_res.map_err(|e| format!("Errore lettura stdin MCP: {e}"))?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let req: Value = match serde_json::from_str(trimmed) {
            Ok(v) => v,
            Err(e) => {
                let err = json!({
                    "jsonrpc": "2.0",
                    "id": Value::Null,
                    "error": { "code": -32700, "message": format!("JSON non valido: {e}") }
                });
                writeln!(out, "{err}").map_err(|e| e.to_string())?;
                out.flush().map_err(|e| e.to_string())?;
                continue;
            }
        };
        if let Some(resp) = handle_jsonrpc_message(&req) {
            writeln!(out, "{resp}").map_err(|e| e.to_string())?;
            out.flush().map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

/// Gestisce un singolo messaggio JSON-RPC 2.0 MCP. Restituisce `None` per le notifiche.
pub fn handle_jsonrpc_message(req: &Value) -> Option<Value> {
    let id = req.get("id").cloned();
    let method = req.get("method").and_then(Value::as_str).unwrap_or("");
    let params = req.get("params").cloned().unwrap_or(Value::Null);

    // Le notifiche non hanno `id` e non richiedono risposta.
    if id.is_none() && method.starts_with("notifications/") {
        return None;
    }

    let id_val = id.unwrap_or(Value::Null);
    match method {
        "initialize" => Some(json!({
            "jsonrpc": "2.0",
            "id": id_val,
            "result": {
                "protocolVersion": "2024-11-05",
                "capabilities": {
                    "tools": {}
                },
                "serverInfo": {
                    "name": "flowgocraft",
                    "version": env!("CARGO_PKG_VERSION")
                }
            }
        })),
        "ping" => Some(json!({
            "jsonrpc": "2.0",
            "id": id_val,
            "result": {}
        })),
        "tools/list" => Some(json!({
            "jsonrpc": "2.0",
            "id": id_val,
            "result": {
                "tools": tool_definitions()
            }
        })),
        "tools/call" => {
            let name = params.get("name").and_then(Value::as_str).unwrap_or("");
            let args = params
                .get("arguments")
                .cloned()
                .unwrap_or_else(|| json!({}));
            let (text, is_error) = match call_tool(name, &args) {
                Ok(t) => (t, false),
                Err(e) => (e, true),
            };
            Some(json!({
                "jsonrpc": "2.0",
                "id": id_val,
                "result": {
                    "content": [{ "type": "text", "text": text }],
                    "isError": is_error
                }
            }))
        }
        _ => Some(json!({
            "jsonrpc": "2.0",
            "id": id_val,
            "error": {
                "code": -32601,
                "message": format!("Metodo MCP non supportato: {method}")
            }
        })),
    }
}

fn tool_definitions() -> Value {
    json!([
        {
            "name": "flowchart_inspect",
            "description": "Analizza un diagramma Flowgorithm (.fprg), un sorgente C++ (.cpp) o un file .flow restituendo funzioni, parametri, istruzioni e blocchi incompleti.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "Percorso del file .fprg, .cpp o .flow su disco." },
                    "source": { "type": "string", "description": "Contenuto XML .fprg o codice C++ diretto (alternativo a path)." },
                    "format": { "type": "string", "enum": ["auto", "fprg", "cpp", "flow"], "description": "Formato del campo source (default: auto)." }
                }
            }
        },
        {
            "name": "flowchart_run",
            "description": "Esegue un diagramma Flowgorithm (.fprg) o un sorgente C++ (.cpp) con una lista di input simulati e restituisce output della console, variabili finali, passi ed eventuali errori.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "Percorso del file .fprg, .cpp o .flow." },
                    "source": { "type": "string", "description": "Contenuto XML .fprg o codice C++ diretto." },
                    "format": { "type": "string", "enum": ["auto", "fprg", "cpp", "flow"] },
                    "inputs": {
                        "type": "array",
                        "items": { "type": "string" },
                        "description": "Valori di input simulati da fornire in ordine ai blocchi Leggi (Input)."
                    }
                }
            }
        },
        {
            "name": "flowchart_to_code",
            "description": "Genera il codice sorgente di un diagramma Flowgorithm in Python, C++, Java, JavaScript, C# o Pseudocodice.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "Percorso del file .fprg, .cpp o .flow." },
                    "source": { "type": "string", "description": "Contenuto XML .fprg o codice C++ diretto." },
                    "language": {
                        "type": "string",
                        "enum": ["python", "cpp", "java", "javascript", "csharp", "pseudocode"],
                        "description": "Linguaggio di destinazione (default: python)."
                    }
                }
            }
        },
        {
            "name": "flowchart_from_cpp",
            "description": "Converte codice C++ in un diagramma Flowgorithm XML (.fprg) valido e opzionalmente lo salva su disco.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "cpp_source": { "type": "string", "description": "Codice sorgente C++ da convertire." },
                    "cpp_path": { "type": "string", "description": "Percorso di un file .cpp da convertire (alternativo a cpp_source)." },
                    "output_path": { "type": "string", "description": "Percorso opzionale in cui salvare il file .fprg generato." }
                }
            }
        },
        {
            "name": "flowchart_export_svg",
            "description": "Esporta una funzione di un diagramma Flowgorithm in formato vettoriale SVG.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "path": { "type": "string", "description": "Percorso del file .fprg o .cpp." },
                    "source": { "type": "string", "description": "Contenuto XML .fprg o C++ diretto." },
                    "function_name": { "type": "string", "description": "Nome funzione (default: Main)." },
                    "output_path": { "type": "string", "description": "Percorso opzionale per salvare il file .svg." }
                }
            }
        }
    ])
}

fn load_program_from_args(args: &Value) -> Result<Program, String> {
    if let Some(path_str) = args.get("path").and_then(Value::as_str) {
        let path = Path::new(path_str);
        let text = read_text_lossy(path)?;
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if ext == "cpp" || ext == "cc" || ext == "cxx" {
            return import_cpp(&text);
        }
        if text.trim_start().starts_with("<?xml")
            || text.contains("<flowgorithm")
            || text.trim_start().starts_with("%PDF-")
        {
            return Program::from_fprg_xml(&text);
        }
        return Program::from_legacy_flow(&text);
    }

    if let Some(src) = args.get("source").and_then(Value::as_str) {
        let fmt = args
            .get("format")
            .and_then(Value::as_str)
            .unwrap_or("auto")
            .to_ascii_lowercase();
        return match fmt.as_str() {
            "cpp" => import_cpp(src),
            "fprg" => Program::from_fprg_xml(src),
            "flow" => Program::from_legacy_flow(src),
            _ => {
                let t = src.trim_start();
                if t.starts_with("<?xml") || t.contains("<flowgorithm") {
                    Program::from_fprg_xml(src)
                } else if t.starts_with("FLOWRUST1") {
                    Program::from_legacy_flow(src)
                } else {
                    import_cpp(src)
                }
            }
        };
    }

    Err("Specifica 'path' oppure 'source'.".into())
}

fn call_tool(name: &str, args: &Value) -> Result<String, String> {
    match name {
        "flowchart_inspect" => {
            let prog = load_program_from_args(args)?;
            let mut summary = String::new();
            if !prog.metadata.name.is_empty() {
                summary.push_str(&format!("Programma: {}\n", prog.metadata.name));
            }
            for (idx, func) in prog.functions.iter().enumerate() {
                summary.push_str(&format!(
                    "Funzione {}: {} (ritorno: {}, istruzioni: {})\n",
                    idx + 1,
                    func.display_header(),
                    func.return_type.map_or("Nessuno", |t| t.label_it()),
                    prog.count_statements(idx)
                ));
                format_stmt_tree(&func.body, 1, &mut summary);
            }
            Ok(summary)
        }
        "flowchart_run" => {
            let prog = load_program_from_args(args)?;
            let inputs: Vec<String> = args
                .get("inputs")
                .and_then(Value::as_array)
                .map(|arr| {
                    arr.iter()
                        .map(|v| match v {
                            Value::String(s) => s.clone(),
                            other => other.to_string(),
                        })
                        .collect()
                })
                .unwrap_or_default();
            let mut input_idx = 0usize;
            let mut interp = Interpreter::start(&prog);
            let mut runtime_err: Option<String> = None;

            loop {
                match interp.step(&prog) {
                    StepResult::Continue | StepResult::BreakpointHit(_) => {}
                    StepResult::WaitingInput => {
                        if let Some(val) = inputs.get(input_idx) {
                            input_idx += 1;
                            if let Err(e) = interp.submit_input(val) {
                                runtime_err = Some(e);
                                break;
                            }
                        } else {
                            let missing = interp
                                .pending_input
                                .as_ref()
                                .map(|p| p.var_name.as_str())
                                .unwrap_or("variabile");
                            runtime_err = Some(format!(
                                "Input mancante per '{missing}': forniti solo {} valori in `inputs`.",
                                inputs.len()
                            ));
                            break;
                        }
                    }
                    StepResult::Finished => break,
                    StepResult::Error(e) => {
                        runtime_err = Some(e);
                        break;
                    }
                }
            }

            let outputs: Vec<&str> = interp
                .console
                .iter()
                .filter(|c| c.kind == ConsoleKind::Output)
                .map(|c| c.text.as_str())
                .collect();
            let mut vars = serde_json::Map::new();
            if let Some(frame) = interp.call_stack.first() {
                for key in &frame.var_order {
                    if let Some(entry) = frame.vars.get(key) {
                        vars.insert(
                            entry.display_name.clone(),
                            json!({
                                "type": entry.var_type.label_it(),
                                "value": entry.value.display_string()
                            }),
                        );
                    }
                }
            }

            let report = json!({
                "ok": runtime_err.is_none(),
                "error": runtime_err,
                "steps": interp.steps,
                "outputs": outputs,
                "variables": vars,
                "turtle_segments": interp.turtle.segments.len()
            });
            serde_json::to_string_pretty(&report).map_err(|e| e.to_string())
        }
        "flowchart_to_code" => {
            let prog = load_program_from_args(args)?;
            let lang_str = args
                .get("language")
                .and_then(Value::as_str)
                .unwrap_or("python")
                .to_ascii_lowercase();
            let lang = match lang_str.as_str() {
                "python" | "py" => CodeLang::Python,
                "cpp" | "c++" => CodeLang::Cpp,
                "java" => CodeLang::Java,
                "javascript" | "js" => CodeLang::JavaScript,
                "csharp" | "c#" | "cs" => CodeLang::CSharp,
                "pseudocode" | "pseudocodice" => CodeLang::Pseudocode,
                other => return Err(format!("Linguaggio non supportato: {other}")),
            };
            let lines = generate_code(&prog, lang);
            Ok(lines
                .into_iter()
                .map(|l| l.text)
                .collect::<Vec<_>>()
                .join("\n"))
        }
        "flowchart_from_cpp" => {
            let cpp_src = if let Some(s) = args.get("cpp_source").and_then(Value::as_str) {
                s.to_string()
            } else if let Some(p) = args.get("cpp_path").and_then(Value::as_str) {
                read_text_lossy(Path::new(p))?
            } else {
                return Err("Specifica 'cpp_source' oppure 'cpp_path'.".into());
            };
            let prog = import_cpp(&cpp_src)?;
            let xml = prog.to_fprg_xml();
            if let Some(out_path) = args.get("output_path").and_then(Value::as_str) {
                fs::write(out_path, &xml)
                    .map_err(|e| format!("Impossibile salvare '{out_path}': {e}"))?;
                return Ok(format!(
                    "Diagramma .fprg salvato in {out_path} ({} funzioni, {} istruzioni in Main).",
                    prog.functions.len(),
                    prog.count_statements(0)
                ));
            }
            Ok(xml)
        }
        "flowchart_export_svg" => {
            let prog = load_program_from_args(args)?;
            let fn_name = args
                .get("function_name")
                .and_then(Value::as_str)
                .unwrap_or("Main");
            let func = prog
                .functions
                .iter()
                .find(|f| f.name.eq_ignore_ascii_case(fn_name))
                .or_else(|| prog.functions.first())
                .ok_or("Nessuna funzione nel diagramma.")?;
            let svg = export_function_svg(func, &Palette::classic(), false);
            if let Some(out_path) = args.get("output_path").and_then(Value::as_str) {
                fs::write(out_path, &svg)
                    .map_err(|e| format!("Impossibile salvare '{out_path}': {e}"))?;
                return Ok(format!("SVG esportato in {out_path}."));
            }
            Ok(svg)
        }
        other => Err(format!("Tool MCP sconosciuto: {other}")),
    }
}

fn format_stmt_tree(stmts: &[Statement], indent: usize, out: &mut String) {
    let pad = "  ".repeat(indent);
    for s in stmts {
        let incomplete = if s.is_incomplete() {
            " [INCOMPLETO]"
        } else {
            ""
        };
        out.push_str(&format!("{pad}- {}{incomplete}\n", s.display_text()));
        match &s.kind {
            StmtKind::If {
                true_branch,
                false_branch,
                ..
            } => {
                if !true_branch.is_empty() {
                    out.push_str(&format!("{pad}  Vero:\n"));
                    format_stmt_tree(true_branch, indent + 2, out);
                }
                if !false_branch.is_empty() {
                    out.push_str(&format!("{pad}  Falso:\n"));
                    format_stmt_tree(false_branch, indent + 2, out);
                }
            }
            StmtKind::While { body, .. }
            | StmtKind::Do { body, .. }
            | StmtKind::For { body, .. } => {
                format_stmt_tree(body, indent + 1, out);
            }
            _ => {}
        }
    }
}

/// Genera lo snippet JSON pronto da copiare nei client MCP (Claude Desktop, Antigravity, Cursor, ecc.).
pub fn mcp_client_config_json() -> String {
    let exe = std::env::current_exe()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|_| "flowgocraft".into());
    let cfg = json!({
        "mcpServers": {
            "flowgocraft": {
                "command": exe,
                "args": ["--mcp"]
            }
        }
    });
    serde_json::to_string_pretty(&cfg).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mcp_initialize_list_and_run_tool_work() {
        let init = handle_jsonrpc_message(&json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {}
        }))
        .unwrap();
        assert_eq!(init["result"]["serverInfo"]["name"], "flowgocraft");

        let list = handle_jsonrpc_message(&json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "tools/list"
        }))
        .unwrap();
        let tools = list["result"]["tools"].as_array().unwrap();
        assert_eq!(tools.len(), 5);

        let xml = Program::example_sum_loop().to_fprg_xml();
        let call = handle_jsonrpc_message(&json!({
            "jsonrpc": "2.0",
            "id": 3,
            "method": "tools/call",
            "params": {
                "name": "flowchart_run",
                "arguments": {
                    "source": xml,
                    "inputs": ["5"]
                }
            }
        }))
        .unwrap();
        assert_eq!(call["result"]["isError"], false);
        let text = call["result"]["content"][0]["text"].as_str().unwrap();
        assert!(text.contains("15"));
    }
}
