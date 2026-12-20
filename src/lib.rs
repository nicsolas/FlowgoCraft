mod analyzer;
mod canvas;
mod codegen;
mod cpp_import;
mod eval;
mod grader;
#[cfg(all(
    not(target_arch = "wasm32"),
    not(target_os = "android"),
    not(target_os = "ios")
))]
mod mcp;
mod model;
mod py_import;
mod settings;
mod share;
mod theme;
mod ui;
#[cfg(all(
    not(target_arch = "wasm32"),
    not(target_os = "android"),
    not(target_os = "ios")
))]
mod updater;
#[cfg(target_arch = "wasm32")]
mod web_io;

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(all(
    not(target_arch = "wasm32"),
    not(target_os = "android"),
    not(target_os = "ios")
))]
use crate::eval::{Interpreter, StepResult};
#[cfg(all(
    not(target_arch = "wasm32"),
    not(target_os = "android"),
    not(target_os = "ios")
))]
use crate::model::{read_text_lossy, Program, VarType};
#[cfg(all(
    not(target_arch = "wasm32"),
    not(target_os = "android"),
    not(target_os = "ios")
))]
use crate::settings::AppSettings;
use crate::settings::UiLang;
#[cfg(all(
    not(target_arch = "wasm32"),
    not(target_os = "android"),
    not(target_os = "ios")
))]
use std::io::{self, Write};
#[cfg(all(
    not(target_arch = "wasm32"),
    not(target_os = "android"),
    not(target_os = "ios")
))]
use std::path::Path;

#[cfg(all(
    not(target_arch = "wasm32"),
    not(target_os = "android"),
    not(target_os = "ios")
))]
fn var_type_label(vt: VarType, lang: UiLang) -> &'static str {
    match lang {
        UiLang::It => vt.label_it(),
        UiLang::En => vt.fprg_name(),
    }
}

pub(crate) fn parse_explicit_lang(val: &str) -> Option<UiLang> {
    let lower = val.trim().to_ascii_lowercase();
    if lower == "en" || lower.starts_with("en-") || lower.starts_with("en_") || lower == "english" {
        Some(UiLang::En)
    } else if lower == "it"
        || lower.starts_with("it-")
        || lower.starts_with("it_")
        || lower == "italian"
        || lower == "italiano"
    {
        Some(UiLang::It)
    } else {
        None
    }
}

/// Parses URL query parameters (`?exam=1&lang=en`) used by the WebAssembly entry point.
#[allow(dead_code)]
pub(crate) fn parse_url_query(search: &str) -> (bool, Option<UiLang>) {
    let trimmed = search.trim().strip_prefix('?').unwrap_or(search.trim());
    let mut exam_mode = false;
    let mut lang_override = None;
    for pair in trimmed.split('&') {
        if pair.is_empty() {
            continue;
        }
        let (key, val) = match pair.split_once('=') {
            Some((k, v)) => (k.trim(), v.trim()),
            None => (pair.trim(), ""),
        };
        if key.eq_ignore_ascii_case("exam") {
            let v = val.to_ascii_lowercase();
            if v.is_empty() || v == "1" || v == "true" || v == "yes" {
                exam_mode = true;
            }
        } else if key.eq_ignore_ascii_case("lang") {
            if let Some(parsed) = parse_explicit_lang(val) {
                lang_override = Some(parsed);
            }
        }
    }
    (exam_mode, lang_override)
}

#[cfg(all(
    not(target_arch = "wasm32"),
    not(target_os = "android"),
    not(target_os = "ios")
))]
fn extract_lang_flag(raw_args: &[String]) -> Result<(Option<UiLang>, Vec<String>), String> {
    let mut lang_override: Option<UiLang> = None;
    let mut clean = Vec::with_capacity(raw_args.len());
    if let Some(first) = raw_args.first() {
        clean.push(first.clone());
    }
    let mut i = 1usize;
    while i < raw_args.len() {
        let arg = &raw_args[i];
        if arg == "--lang" {
            let Some(val) = raw_args.get(i + 1) else {
                return Err("Missing value after --lang (expected 'it' or 'en').".into());
            };
            let Some(parsed) = parse_explicit_lang(val) else {
                return Err(format!(
                    "Unsupported language '{val}' for --lang (expected 'it' or 'en')."
                ));
            };
            lang_override = Some(parsed);
            i += 2;
            continue;
        }
        if let Some(val) = arg.strip_prefix("--lang=") {
            let Some(parsed) = parse_explicit_lang(val) else {
                return Err(format!(
                    "Unsupported language '{val}' for --lang (expected 'it' or 'en')."
                ));
            };
            lang_override = Some(parsed);
            i += 1;
            continue;
        }
        clean.push(arg.clone());
        i += 1;
    }
    Ok((lang_override, clean))
}

#[cfg(all(
    not(target_arch = "wasm32"),
    not(target_os = "android"),
    not(target_os = "ios")
))]
fn fmt_points(v: f64) -> String {
    if (v - v.round()).abs() < 1e-6 {
        format!("{:.0}", v.round())
    } else {
        format!("{v:.2}")
    }
}

#[cfg(all(
    not(target_arch = "wasm32"),
    not(target_os = "android"),
    not(target_os = "ios")
))]
fn load_program_from_file(path: &Path) -> Result<Program, String> {
    let text = read_text_lossy(path)?;
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if ext == "cpp" || ext == "cc" || ext == "cxx" {
        cpp_import::import_cpp(&text)
    } else if ext == "py" {
        py_import::import_python(&text)
    } else if text.trim_start().starts_with("<?xml")
        || text.contains("<flowgorithm")
        || text.trim_start().starts_with("%PDF-")
    {
        Program::from_fprg_xml(&text)
    } else {
        Program::from_legacy_flow(&text)
    }
}

#[cfg(all(
    not(target_arch = "wasm32"),
    not(target_os = "android"),
    not(target_os = "ios")
))]
fn run_cli_file(path: &str, lang: UiLang) -> Result<(), String> {
    let program = load_program_from_file(Path::new(path))?;
    let mut interp = Interpreter::start(&program);
    let mut printed = 0usize;
    loop {
        match interp.step(&program) {
            StepResult::Continue | StepResult::BreakpointHit(_) => {
                while printed < interp.console.len() {
                    println!("{}", interp.console[printed].text);
                    printed += 1;
                }
            }
            StepResult::WaitingInput => {
                while printed < interp.console.len() {
                    println!("{}", interp.console[printed].text);
                    printed += 1;
                }
                if let Some(req) = &interp.pending_input {
                    let ty = var_type_label(req.var_type, lang);
                    match lang {
                        UiLang::It => print!("Inserisci {} ({ty}): ", req.var_name),
                        UiLang::En => print!("Enter {} ({ty}): ", req.var_name),
                    }
                    io::stdout().flush().map_err(|e| e.to_string())?;
                }
                let mut line = String::new();
                io::stdin().read_line(&mut line).map_err(|e| match lang {
                    UiLang::It => format!("Errore lettura input: {e}"),
                    UiLang::En => format!("Failed to read input: {e}"),
                })?;
                interp.submit_input(line.trim())?;
                printed = interp.console.len();
            }
            StepResult::Finished => {
                while printed < interp.console.len() {
                    println!("{}", interp.console[printed].text);
                    printed += 1;
                }
                break;
            }
            StepResult::Error(e) => return Err(e),
        }
    }
    Ok(())
}

#[cfg(all(
    not(target_arch = "wasm32"),
    not(target_os = "android"),
    not(target_os = "ios")
))]
fn run_grade_cli(args: &[String], lang: UiLang) -> Result<(), String> {
    let Some(suite_path) = args.get(2) else {
        return Err(match lang {
            UiLang::It => "Uso: flowgocraft --grade <suite.fctest.json> <file1.fprg> [file2 ...] [--csv report.csv] [--html report.html]".into(),
            UiLang::En => "Usage: flowgocraft --grade <suite.fctest.json> <file1.fprg> [file2 ...] [--csv report.csv] [--html report.html]".into(),
        });
    };
    let suite_text = read_text_lossy(Path::new(suite_path))?;
    let suite = grader::TestSuite::from_json(&suite_text)?;
    let mut csv_out: Option<String> = None;
    let mut html_out: Option<String> = None;
    let mut files: Vec<String> = Vec::new();
    let mut i = 3usize;
    while i < args.len() {
        if args[i] == "--csv" {
            if let Some(p) = args.get(i + 1) {
                csv_out = Some(p.clone());
                i += 2;
                continue;
            } else {
                return Err(match lang {
                    UiLang::It => "Manca il percorso del file dopo --csv.".into(),
                    UiLang::En => "Missing file path after --csv.".into(),
                });
            }
        }
        if args[i] == "--html" {
            if let Some(p) = args.get(i + 1) {
                html_out = Some(p.clone());
                i += 2;
                continue;
            } else {
                return Err(match lang {
                    UiLang::It => "Manca il percorso del file dopo --html.".into(),
                    UiLang::En => "Missing file path after --html.".into(),
                });
            }
        }
        files.push(args[i].clone());
        i += 1;
    }
    if files.is_empty() {
        return Err(match lang {
            UiLang::It => "Specifica almeno un file .fprg / .cpp / .py da valutare.".into(),
            UiLang::En => "Specify at least one .fprg / .cpp / .py file to grade.".into(),
        });
    }

    let max_pts = suite.max_points();
    match lang {
        UiLang::It => println!(
            "=== Auto-Grader: {} ({} test · {} pt) ===",
            suite.title,
            suite.cases.len(),
            fmt_points(max_pts)
        ),
        UiLang::En => println!(
            "=== Auto-Grader: {} ({} tests · {} pts) ===",
            suite.title,
            suite.cases.len(),
            fmt_points(max_pts)
        ),
    }

    let mut weighted_rows: Vec<grader::WeightedStudentGradeRow> = Vec::new();
    let mut all_passed = true;
    for f in &files {
        match load_program_from_file(Path::new(f)) {
            Ok(prog) => {
                let rep = grader::run_test_suite(&prog, &suite);
                let ok = rep.passed == rep.total && rep.total > 0;
                if !ok {
                    all_passed = false;
                }
                let badge = if ok { "OK  " } else { "FAIL" };
                let pts_lbl = match lang {
                    UiLang::It => "pt",
                    UiLang::En => "pts",
                };
                println!(
                    "{badge} [{:>2}/{:<2}]  {}/{} {pts_lbl} ({:>5.1}%)  {f}",
                    rep.passed,
                    rep.total,
                    fmt_points(rep.earned_points),
                    fmt_points(rep.max_points),
                    rep.score_percent()
                );
                for c in &rep.results {
                    if !c.passed {
                        println!(
                            "       ✗ {} [0/{} {pts_lbl}]: {}",
                            c.name,
                            fmt_points(c.weight),
                            c.reason
                        );
                    }
                }
                weighted_rows.push(grader::WeightedStudentGradeRow::from_report(
                    f.clone(),
                    &rep,
                ));
            }
            Err(e) => {
                all_passed = false;
                let pts_lbl = match lang {
                    UiLang::It => "pt",
                    UiLang::En => "pts",
                };
                println!(
                    "ERR  [ 0/{:<2}]  0/{} {pts_lbl} (  0.0%)  {f}: {e}",
                    suite.cases.len(),
                    fmt_points(max_pts)
                );
                weighted_rows.push(grader::WeightedStudentGradeRow::from_error(
                    f.clone(),
                    &suite,
                    e,
                ));
            }
        }
    }
    if let Some(csv_path) = csv_out {
        let csv = grader::weighted_class_report_to_csv(&weighted_rows);
        std::fs::write(&csv_path, csv).map_err(|e| match lang {
            UiLang::It => format!("Impossibile salvare il report CSV '{csv_path}': {e}"),
            UiLang::En => format!("Unable to save CSV report '{csv_path}': {e}"),
        })?;
        match lang {
            UiLang::It => println!("Report CSV salvato in: {csv_path}"),
            UiLang::En => println!("CSV report saved to: {csv_path}"),
        }
    }
    if let Some(html_path) = html_out {
        let html = grader::export_weighted_class_html_report(&suite, &weighted_rows);
        std::fs::write(&html_path, html).map_err(|e| match lang {
            UiLang::It => format!("Impossibile salvare il report HTML '{html_path}': {e}"),
            UiLang::En => format!("Unable to save HTML report '{html_path}': {e}"),
        })?;
        match lang {
            UiLang::It => println!("Report HTML salvato in: {html_path}"),
            UiLang::En => println!("HTML report saved to: {html_path}"),
        }
    }
    if !all_passed {
        std::process::exit(1);
    }
    Ok(())
}

#[cfg(all(
    not(target_arch = "wasm32"),
    not(target_os = "android"),
    not(target_os = "ios")
))]
fn print_usage(lang: UiLang) {
    match lang {
        UiLang::It => println!(
            "FlowgoCraft v{}\n\
             \n\
             Uso:\n\
             \x20 flowgocraft [file.fprg|file.cpp|file.py|file.flow] Avvia l'editor grafico\n\
             \x20 flowgocraft --exam [file.fprg]                     Avvia in Modalità Verifica (blocca Codifica, C++/Python, AI/MCP)\n\
             \x20 flowgocraft --cli <file>                           Esegue il diagramma da terminale\n\
             \x20 flowgocraft --check <file1> [file2 ...]            Valida in batch file .fprg / .cpp / .py\n\
             \x20 flowgocraft --grade <suite.json> <file...>         Valuta consegne (--csv report.csv, --html report.html)\n\
             \x20 flowgocraft --mcp                                  Avvia il server MCP su stdio\n\
             \x20 flowgocraft --lang <it|en> ...                     Imposta lingua interfaccia / CLI (Italiano o English)\n\
             \x20 flowgocraft --version                              Mostra la versione corrente\n\
             \x20 flowgocraft --help                                 Mostra questo messaggio",
            updater::CURRENT_VERSION
        ),
        UiLang::En => println!(
            "FlowgoCraft v{}\n\
             \n\
             Usage:\n\
             \x20 flowgocraft [file.fprg|file.cpp|file.py|file.flow] Launch the graphical editor\n\
             \x20 flowgocraft --exam [file.fprg]                     Launch in Exam Mode (locks Code, C++/Python, AI/MCP)\n\
             \x20 flowgocraft --cli <file>                           Execute a flowchart in the terminal\n\
             \x20 flowgocraft --check <file1> [file2 ...]            Batch-validate .fprg / .cpp / .py files\n\
             \x20 flowgocraft --grade <suite.json> <file...>         Auto-grade submissions (--csv report.csv, --html report.html)\n\
             \x20 flowgocraft --mcp                                  Start the stdio MCP server\n\
             \x20 flowgocraft --lang <it|en> ...                     Set UI / CLI language (Italian or English)\n\
             \x20 flowgocraft --version                              Show current version\n\
             \x20 flowgocraft --help                                 Show this help message",
            updater::CURRENT_VERSION
        ),
    }
}

#[cfg(all(
    not(target_arch = "wasm32"),
    not(target_os = "android"),
    not(target_os = "ios")
))]
pub fn desktop_main() {
    updater::cleanup_old_binary();
    let raw_args: Vec<String> = std::env::args().collect();
    let (lang_override, args) = match extract_lang_flag(&raw_args) {
        Ok(res) => res,
        Err(e) => {
            eprintln!("Error: {e}");
            std::process::exit(1);
        }
    };
    let cli_lang = lang_override.unwrap_or_else(AppSettings::load_language);

    match args.get(1).map(String::as_str) {
        Some("--help" | "-h") => {
            print_usage(cli_lang);
        }
        Some("--version" | "-V") => {
            println!("flowgocraft {}", updater::CURRENT_VERSION);
        }
        Some("--mcp") => {
            if let Err(e) = mcp::run_stdio_server() {
                match cli_lang {
                    UiLang::It => eprintln!("Errore server MCP: {e}"),
                    UiLang::En => eprintln!("MCP server error: {e}"),
                }
                std::process::exit(1);
            }
        }
        Some("--cli") => {
            if let Some(path) = args.get(2) {
                if let Err(e) = run_cli_file(path, cli_lang) {
                    match cli_lang {
                        UiLang::It => eprintln!("Errore: {e}"),
                        UiLang::En => eprintln!("Error: {e}"),
                    }
                    std::process::exit(1);
                }
            } else {
                match cli_lang {
                    UiLang::It => {
                        eprintln!("Uso: flowgocraft --cli <file.fprg|file.cpp|file.flow>")
                    }
                    UiLang::En => {
                        eprintln!("Usage: flowgocraft --cli <file.fprg|file.cpp|file.flow>")
                    }
                }
                std::process::exit(1);
            }
        }
        Some("--check") => {
            let mut ok = 0usize;
            let mut fail = 0usize;
            for path in args.iter().skip(2) {
                match load_program_from_file(Path::new(path)) {
                    Ok(prog) => {
                        let count: usize = (0..prog.functions.len())
                            .map(|i| prog.count_statements(i))
                            .sum();
                        ok += 1;
                        println!("OK  ({count:>3} stmt) {path}");
                    }
                    Err(e) => {
                        fail += 1;
                        eprintln!("ERR {path}: {e}");
                    }
                }
            }
            match cli_lang {
                UiLang::It => println!("Totale: {ok} OK, {fail} errori"),
                UiLang::En => println!("Total: {ok} OK, {fail} errors"),
            }
            if fail > 0 {
                std::process::exit(1);
            }
        }
        Some("--grade") => {
            if let Err(e) = run_grade_cli(&args, cli_lang) {
                match cli_lang {
                    UiLang::It => eprintln!("Errore: {e}"),
                    UiLang::En => eprintln!("Error: {e}"),
                }
                std::process::exit(1);
            }
        }
        _ => {
            let exam_mode = args.iter().skip(1).any(|a| a == "--exam");
            let initial_file = args
                .iter()
                .skip(1)
                .find(|a| !a.starts_with('-'))
                .map(|s| normalize_cli_path(s));
            if let Err(error) = ui::run_with_lang(initial_file, exam_mode, lang_override) {
                match cli_lang {
                    UiLang::It => eprintln!("Impossibile avviare l'editor grafico: {error}"),
                    UiLang::En => eprintln!("Unable to start graphical editor: {error}"),
                }
            }
        }
    }
}

#[cfg(target_os = "android")]
#[no_mangle]
pub fn android_main(app: android_activity::AndroidApp) {
    settings::init_android_paths(app.internal_data_path(), app.external_data_path());
    let _ = ui::run_android(app);
}

#[cfg(target_os = "ios")]
pub fn ios_main() {
    let _ = ui::run_ios();
}

#[cfg(target_arch = "wasm32")]
pub fn web_main() {
    use wasm_bindgen::JsCast as _;

    console_error_panic_hook::set_once();

    let (exam_mode, lang_override) = web_io::parse_url_params();
    let hash = web_io::location_hash();
    let shared_program =
        share::extract_share_payload_from_hash(&hash).map(share::decode_share_payload);

    wasm_bindgen_futures::spawn_local(async move {
        let Some(window) = web_sys::window() else {
            return;
        };
        let Some(document) = window.document() else {
            return;
        };
        let Some(canvas_el) = document.get_element_by_id("flowgocraft_canvas") else {
            web_io::show_loading_error("Missing #flowgocraft_canvas element.");
            return;
        };
        let Ok(canvas) = canvas_el.dyn_into::<web_sys::HtmlCanvasElement>() else {
            web_io::show_loading_error("#flowgocraft_canvas is not a <canvas> element.");
            return;
        };

        let web_options = eframe::WebOptions::default();
        let start_result = eframe::WebRunner::new()
            .start(
                canvas,
                web_options,
                Box::new(move |cc| {
                    Ok(Box::new(ui::FlowApp::new_web(
                        cc,
                        exam_mode,
                        lang_override,
                        shared_program,
                    )))
                }),
            )
            .await;

        match start_result {
            Ok(()) => web_io::hide_loading_overlay(),
            Err(err) => {
                web_io::show_loading_error(&format!("Failed to start FlowgoCraft: {err:?}"));
            }
        }
    });
}

#[cfg(all(
    not(target_arch = "wasm32"),
    not(target_os = "android"),
    not(target_os = "ios")
))]
fn normalize_cli_path(raw: &str) -> std::path::PathBuf {
    if let Some(rest) = raw.strip_prefix("file://") {
        let path_part = rest.strip_prefix("localhost").unwrap_or(rest);
        std::path::PathBuf::from(percent_decode(path_part))
    } else {
        std::path::PathBuf::from(raw)
    }
}

#[cfg(all(
    not(target_arch = "wasm32"),
    not(target_os = "android"),
    not(target_os = "ios")
))]
fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(h), Some(l)) = (
                (bytes[i + 1] as char).to_digit(16),
                (bytes[i + 2] as char).to_digit(16),
            ) {
                out.push(((h << 4) | l) as u8);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_lang_flag_variants() {
        let args: Vec<String> = ["flowgocraft", "--lang", "en", "--help"]
            .into_iter()
            .map(String::from)
            .collect();
        let (lang, clean) = extract_lang_flag(&args).unwrap();
        assert_eq!(lang, Some(UiLang::En));
        assert_eq!(clean, vec!["flowgocraft", "--help"]);

        let args2: Vec<String> = [
            "flowgocraft",
            "--grade",
            "suite.json",
            "--lang=it",
            "a.fprg",
        ]
        .into_iter()
        .map(String::from)
        .collect();
        let (lang2, clean2) = extract_lang_flag(&args2).unwrap();
        assert_eq!(lang2, Some(UiLang::It));
        assert_eq!(
            clean2,
            vec!["flowgocraft", "--grade", "suite.json", "a.fprg"]
        );

        let bad: Vec<String> = ["flowgocraft", "--lang", "xx"]
            .into_iter()
            .map(String::from)
            .collect();
        assert!(extract_lang_flag(&bad).is_err());

        let missing: Vec<String> = ["flowgocraft", "--lang"]
            .into_iter()
            .map(String::from)
            .collect();
        assert!(extract_lang_flag(&missing).is_err());
    }

    #[test]
    fn parses_web_url_query_params() {
        assert_eq!(parse_url_query(""), (false, None));
        assert_eq!(parse_url_query("?exam=1"), (true, None));
        assert_eq!(
            parse_url_query("?exam=true&lang=en"),
            (true, Some(UiLang::En))
        );
        assert_eq!(
            parse_url_query("?lang=it&exam=0"),
            (false, Some(UiLang::It))
        );
        assert_eq!(
            parse_url_query("?exam&lang=en-US"),
            (true, Some(UiLang::En))
        );
        assert_eq!(parse_url_query("?lang=invalid"), (false, None));
    }
}
