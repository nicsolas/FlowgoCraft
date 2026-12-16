use crate::model::VarType;
use crate::settings::UiLang;
use crate::theme::BlockStyleKind;
use crate::ui::ExecutionSpeed;

/// Lingua dell'interfaccia utente (Italiano / English).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Lang {
    #[default]
    It,
    En,
}

#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
impl Lang {
    pub const fn code(self) -> &'static str {
        match self {
            Self::It => "IT",
            Self::En => "EN",
        }
    }

    pub const fn toggle(self) -> Self {
        match self {
            Self::It => Self::En,
            Self::En => Self::It,
        }
    }

    pub const fn is_en(self) -> bool {
        matches!(self, Self::En)
    }

    pub const fn from_ui_lang(lang: UiLang) -> Self {
        match lang {
            UiLang::It => Self::It,
            UiLang::En => Self::En,
        }
    }

    pub const fn to_ui_lang(self) -> UiLang {
        match self {
            Self::It => UiLang::It,
            Self::En => UiLang::En,
        }
    }

    pub fn block_style_label(self, kind: BlockStyleKind) -> &'static str {
        match self {
            Self::It => kind.label_it(),
            Self::En => kind.label_en(),
        }
    }

    pub const fn tr(self) -> &'static Strings {
        match self {
            Self::It => &IT,
            Self::En => &EN,
        }
    }

    pub fn var_type(self, vt: VarType) -> &'static str {
        match self {
            Self::It => vt.label_it(),
            Self::En => vt.fprg_name(),
        }
    }

    pub fn speed(self, sp: ExecutionSpeed) -> &'static str {
        let t = self.tr();
        match sp {
            ExecutionSpeed::Instant => t.speed_instant,
            ExecutionSpeed::Fast => t.speed_fast,
            ExecutionSpeed::Normal => t.speed_normal,
            ExecutionSpeed::Slow => t.speed_slow,
        }
    }

    pub fn category_label(self, cat: &str) -> &str {
        match (self, cat) {
            (Self::En, "Predefiniti") => "Built-in",
            (Self::En, "Importati") => "Imported",
            _ => cat,
        }
    }

    // -------------------------------------------------------------------------
    // Dynamic message formatters
    // -------------------------------------------------------------------------

    pub fn fmt_current_version(self, ver: &str) -> String {
        match self {
            Self::It => format!("Versione corrente: v{ver}"),
            Self::En => format!("Current version: v{ver}"),
        }
    }

    pub fn fmt_installed_version(self, ver: &str) -> String {
        match self {
            Self::It => format!("Versione installata: v{ver}"),
            Self::En => format!("Installed version: v{ver}"),
        }
    }

    pub fn fmt_cannot_open_file(self, err: &str) -> String {
        match self {
            Self::It => format!("Impossibile aprire il file: {err}"),
            Self::En => format!("Unable to open file: {err}"),
        }
    }

    pub fn fmt_open_error(self, err: &str) -> String {
        match self {
            Self::It => format!("Errore apertura: {err}"),
            Self::En => format!("Open error: {err}"),
        }
    }

    pub fn fmt_dropped_open_error(self, err: &str) -> String {
        match self {
            Self::It => format!("Errore apertura file trascinato: {err}"),
            Self::En => format!("Error opening dropped file: {err}"),
        }
    }

    pub fn fmt_cpp_import_error(self, err: &str) -> String {
        match self {
            Self::It => format!("Errore importazione C++: {err}"),
            Self::En => format!("C++ import error: {err}"),
        }
    }

    pub fn fmt_imported_cpp(self, fname: &str) -> String {
        match self {
            Self::It => {
                format!(
                    "Importato da C++: {fname} (pronto per l'esecuzione o il salvataggio .fprg)"
                )
            }
            Self::En => {
                format!("Imported from C++: {fname} (ready to run or save as .fprg)")
            }
        }
    }

    pub fn fmt_opened(self, fname: &str) -> String {
        match self {
            Self::It => format!("Aperto: {fname}"),
            Self::En => format!("Opened: {fname}"),
        }
    }

    pub fn fmt_saved(self, fname: &str) -> String {
        match self {
            Self::It => format!("Salvato: {fname}"),
            Self::En => format!("Saved: {fname}"),
        }
    }

    pub fn fmt_save_error(self, err: &str) -> String {
        match self {
            Self::It => format!("Impossibile salvare: {err}"),
            Self::En => format!("Unable to save: {err}"),
        }
    }

    pub fn fmt_example_loaded(self, label: &str) -> String {
        match self {
            Self::It => format!("Caricato esempio: {label}."),
            Self::En => format!("Loaded example: {label}."),
        }
    }

    pub fn fmt_palette_selected(self, name: &str) -> String {
        match self {
            Self::It => format!("Combinazione di colori: {name}"),
            Self::En => format!("Color scheme: {name}"),
        }
    }

    pub fn fmt_update_downloading(self, ver: &str) -> String {
        match self {
            Self::It => format!("Download e installazione di {ver} in corso…"),
            Self::En => format!("Downloading and installing {ver}…"),
        }
    }

    pub fn fmt_update_available_modal(self, new_ver: &str, cur_ver: &str) -> String {
        match self {
            Self::It => format!("Nuova versione disponibile: {new_ver} (installata: v{cur_ver})"),
            Self::En => format!("New version available: {new_ver} (installed: v{cur_ver})"),
        }
    }

    pub fn fmt_update_available_status(self, ver: &str) -> String {
        match self {
            Self::It => format!("Aggiornamento {ver} disponibile su GitHub!"),
            Self::En => format!("Update {ver} available on GitHub!"),
        }
    }

    pub fn fmt_update_up_to_date(self, cur_ver: &str) -> String {
        match self {
            Self::It => format!("FlowgoCraft è già aggiornato (v{cur_ver})."),
            Self::En => format!("FlowgoCraft is up to date (v{cur_ver})."),
        }
    }

    pub fn fmt_update_check_failed(self, err: &str) -> String {
        match self {
            Self::It => format!("Controllo aggiornamenti non riuscito: {err}"),
            Self::En => format!("Update check failed: {err}"),
        }
    }

    pub fn fmt_update_install_error(self, err: &str) -> String {
        match self {
            Self::It => format!("Errore installazione aggiornamento: {err}"),
            Self::En => format!("Update installation error: {err}"),
        }
    }

    pub fn fmt_update_menu_badge(self, ver: &str) -> String {
        match self {
            Self::It => format!("Aggiornamenti (● {ver})"),
            Self::En => format!("Updates (● {ver})"),
        }
    }

    pub fn fmt_update_status_btn(self, ver: &str) -> String {
        match self {
            Self::It => format!("⬆ Aggiorna a {ver}"),
            Self::En => format!("⬆ Update to {ver}"),
        }
    }

    pub fn fmt_update_package(self, asset: &str) -> String {
        match self {
            Self::It => format!("Pacchetto: {asset}"),
            Self::En => format!("Package: {asset}"),
        }
    }

    pub fn fmt_exported_svg(self, fname: &str) -> String {
        match self {
            Self::It => format!("Esportato SVG: {fname}"),
            Self::En => format!("Exported SVG: {fname}"),
        }
    }

    pub fn fmt_export_svg_error(self, err: &str) -> String {
        match self {
            Self::It => format!("Errore esportazione SVG: {err}"),
            Self::En => format!("SVG export error: {err}"),
        }
    }

    pub fn fmt_exported_html(self, fname: &str) -> String {
        match self {
            Self::It => format!("Esportata scheda HTML/PDF/PNG: {fname}"),
            Self::En => format!("Exported HTML/PDF/PNG sheet: {fname}"),
        }
    }

    pub fn fmt_export_html_error(self, err: &str) -> String {
        match self {
            Self::It => format!("Errore esportazione scheda: {err}"),
            Self::En => format!("HTML sheet export error: {err}"),
        }
    }

    pub fn fmt_exported_csv(self, fname: &str) -> String {
        match self {
            Self::It => format!("Esportata Tabella di Traccia CSV: {fname}"),
            Self::En => format!("Exported Trace Table CSV: {fname}"),
        }
    }

    pub fn fmt_export_csv_error(self, err: &str) -> String {
        match self {
            Self::It => format!("Errore esportazione CSV: {err}"),
            Self::En => format!("CSV export error: {err}"),
        }
    }

    pub fn fmt_fclr_error(self, err: &str) -> String {
        match self {
            Self::It => format!("Errore lettura .fclr: {err}"),
            Self::En => format!("Error reading .fclr: {err}"),
        }
    }

    pub fn fmt_schemes_imported(self, n: usize) -> String {
        match self {
            Self::It => format!("Importati {n} schemi colori."),
            Self::En => format!("Imported {n} color schemes."),
        }
    }

    pub fn fmt_zip_error(self, err: &str) -> String {
        match self {
            Self::It => format!("Errore importazione ZIP: {err}"),
            Self::En => format!("ZIP import error: {err}"),
        }
    }

    pub fn fmt_step_running(self, steps: usize) -> String {
        match self {
            Self::It => format!("Passo {steps} · Esecuzione…"),
            Self::En => format!("Step {steps} · Running…"),
        }
    }

    pub fn fmt_waiting_input(self, var_name: &str, vt: VarType) -> String {
        let ty = self.var_type(vt);
        match self {
            Self::It => format!("In attesa di input per '{var_name}' ({ty})…"),
            Self::En => format!("Waiting for input for '{var_name}' ({ty})…"),
        }
    }

    pub fn fmt_console_input_hint(self, var_name: &str, vt: VarType) -> String {
        let ty = self.var_type(vt);
        match self {
            Self::It => format!("Inserisci {var_name} ({ty}) e premi Invio…"),
            Self::En => format!("Enter {var_name} ({ty}) and press Enter…"),
        }
    }

    pub fn fmt_finished_steps(self, steps: usize) -> String {
        match self {
            Self::It => format!("Esecuzione terminata in {steps} passaggi."),
            Self::En => format!("Execution finished in {steps} steps."),
        }
    }

    pub fn fmt_runtime_error(self, msg: &str) -> String {
        match self {
            Self::It => format!("Errore: {msg}"),
            Self::En => format!("Error: {msg}"),
        }
    }

    pub fn fmt_breakpoints_removed(self, n: usize) -> String {
        match self {
            Self::It => format!("Rimossi {n} punti di arresto."),
            Self::En => format!("Removed {n} breakpoints."),
        }
    }

    pub fn fmt_stmt_count(self, n: usize) -> String {
        match self {
            Self::It => format!("{n} istruzioni"),
            Self::En => {
                if n == 1 {
                    "1 statement".into()
                } else {
                    format!("{n} statements")
                }
            }
        }
    }

    pub fn fmt_steps_badge(self, steps: usize) -> String {
        match self {
            Self::It => format!("Passi: {steps}"),
            Self::En => format!("Steps: {steps}"),
        }
    }

    pub fn fmt_matrix_dims(self, rows: usize, cols: usize) -> String {
        match self {
            Self::It => format!("Matrice {rows}×{cols}"),
            Self::En => format!("Matrix {rows}×{cols}"),
        }
    }

    pub fn fmt_trace_rows(self, n: usize) -> String {
        match self {
            Self::It => format!("{n} righe"),
            Self::En => {
                if n == 1 {
                    "1 row".into()
                } else {
                    format!("{n} rows")
                }
            }
        }
    }

    pub fn fmt_code_copied(self, lang_label: &str) -> String {
        match self {
            Self::It => format!("Codice {lang_label} copiato negli appunti."),
            Self::En => format!("{lang_label} code copied to clipboard."),
        }
    }

    pub fn fmt_theme_count(self, shown: usize, total: usize, filtered: bool) -> String {
        match self {
            Self::It => {
                if filtered {
                    format!("{shown} / {total} schemi")
                } else {
                    format!("{total} schemi")
                }
            }
            Self::En => {
                if filtered {
                    format!("{shown} / {total} schemes")
                } else {
                    format!("{total} schemes")
                }
            }
        }
    }

    pub fn fmt_theme_no_match(self, query: &str) -> String {
        match self {
            Self::It => format!("Nessuno schema trovato per \"{query}\"."),
            Self::En => format!("No color scheme matches \"{query}\"."),
        }
    }

    pub fn fmt_about_schemes(self, n: usize) -> String {
        match self {
            Self::It => format!("• {n} schemi colori .fclr inclusi"),
            Self::En => format!("• {n} bundled .fclr color schemes"),
        }
    }

    pub fn fmt_grader_case_summary(self, inputs: &[String], expected: &[String]) -> String {
        match self {
            Self::It => format!(
                "in=[{}]  atteso=[{}]",
                inputs.join(", "),
                expected.join(", ")
            ),
            Self::En => format!(
                "in=[{}]  expected=[{}]",
                inputs.join(", "),
                expected.join(", ")
            ),
        }
    }

    pub fn fmt_grader_fail_detail(self, reason: &str, actual: &str) -> String {
        let flat = actual.replace('\n', " | ");
        match self {
            Self::It => format!("   → {reason} (ottenuto: '{flat}')"),
            Self::En => format!("   → {reason} (got: '{flat}')"),
        }
    }

    pub fn fmt_grader_load_error(self, err: &str) -> String {
        match self {
            Self::It => format!("Errore caricamento test suite: {err}"),
            Self::En => format!("Failed to load test suite: {err}"),
        }
    }

    pub fn fmt_grader_save_error(self, err: &str) -> String {
        match self {
            Self::It => format!("Errore salvataggio suite: {err}"),
            Self::En => format!("Failed to save test suite: {err}"),
        }
    }

    pub fn fmt_call_stack_header(self, count: usize) -> String {
        match self {
            Self::It => format!("Stack di chiamate ({count})"),
            Self::En => {
                if count == 1 {
                    "Call Stack (1 frame)".into()
                } else {
                    format!("Call Stack ({count} frames)")
                }
            }
        }
    }

    pub fn fmt_grader_case_weight(self, weight: f64) -> String {
        let w = fmt_pts(weight);
        match self {
            Self::It => format!("[{w} pt]"),
            Self::En => format!("[{w} pts]"),
        }
    }

    pub fn fmt_grader_case_points(self, earned: f64, weight: f64) -> String {
        let e = fmt_pts(earned);
        let w = fmt_pts(weight);
        match self {
            Self::It => format!("[{e}/{w} pt]"),
            Self::En => format!("[{e}/{w} pts]"),
        }
    }

    pub fn fmt_grader_weighted_outcome(
        self,
        passed: usize,
        total: usize,
        earned: f64,
        max: f64,
        pct: f64,
    ) -> String {
        let e = fmt_pts(earned);
        let m = fmt_pts(max);
        match self {
            Self::It => format!("Esito: {passed}/{total} test · {e}/{m} pt ({pct:.1}%)"),
            Self::En => format!("Result: {passed}/{total} tests · {e}/{m} pts ({pct:.1}%)"),
        }
    }

    pub fn fmt_grader_weighted_status(
        self,
        passed: usize,
        total: usize,
        earned: f64,
        max: f64,
        pct: f64,
    ) -> String {
        let e = fmt_pts(earned);
        let m = fmt_pts(max);
        match self {
            Self::It => format!("Auto-Grader: {passed}/{total} test · {e}/{m} pt ({pct:.1}%)."),
            Self::En => format!("Auto-Grader: {passed}/{total} tests · {e}/{m} pts ({pct:.1}%)."),
        }
    }

    pub fn fmt_grader_class_html_saved(self, students: usize, fname: &str) -> String {
        match self {
            Self::It => format!("Report HTML classe ({students} studenti) salvato in: {fname}"),
            Self::En => format!("Class HTML report ({students} students) saved to: {fname}"),
        }
    }

    pub fn fmt_grader_class_html_error(self, err: &str) -> String {
        match self {
            Self::It => format!("Errore salvataggio report HTML classe: {err}"),
            Self::En => format!("Failed to save class HTML report: {err}"),
        }
    }

    pub fn fmt_py_import_error(self, err: &str) -> String {
        match self {
            Self::It => format!("Errore importazione Python: {err}"),
            Self::En => format!("Python import error: {err}"),
        }
    }

    pub fn fmt_imported_py(self, fname: &str) -> String {
        match self {
            Self::It => {
                format!(
                    "Importato da Python: {fname} (pronto per l'esecuzione o il salvataggio .fprg)"
                )
            }
            Self::En => {
                format!("Imported from Python: {fname} (ready to run or save as .fprg)")
            }
        }
    }

    pub fn fmt_share_error(self, err: &str) -> String {
        match self {
            Self::It => format!("Impossibile creare il link condivisibile: {err}"),
            Self::En => format!("Unable to create shareable link: {err}"),
        }
    }

    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub fn fmt_share_loaded(self, name: &str) -> String {
        let label = if name.trim().is_empty() {
            match self {
                Self::It => "diagramma condiviso",
                Self::En => "shared flowchart",
            }
        } else {
            name.trim()
        };
        match self {
            Self::It => format!("Caricato da link condiviso: {label}."),
            Self::En => format!("Loaded from shared link: {label}."),
        }
    }

    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub fn fmt_share_decode_error(self, err: &str) -> String {
        match self {
            Self::It => format!("Link condiviso non valido: {err}"),
            Self::En => format!("Invalid shared link: {err}"),
        }
    }

    pub fn fmt_step_back_tooltip(self, history_len: usize) -> String {
        match self {
            Self::It => {
                format!("Passo indietro (Shift+F10 / Alt+← · {history_len} stati in cronologia)")
            }
            Self::En => {
                format!("Step Back (Shift+F10 / Alt+← · {history_len} states in history)")
            }
        }
    }

    pub fn fmt_step_back_status(self, steps: usize) -> String {
        match self {
            Self::It => format!("Passo indietro · Passo {steps}"),
            Self::En => format!("Stepped back · Step {steps}"),
        }
    }

    pub fn fmt_problems_badge(self, errors: usize, warnings: usize) -> String {
        let total = errors + warnings;
        match self {
            Self::It => {
                if total == 0 {
                    "0 problemi".into()
                } else {
                    format!("{errors} err · {warnings} avv")
                }
            }
            Self::En => {
                if total == 0 {
                    "0 problems".into()
                } else {
                    format!("{errors} err · {warnings} warn")
                }
            }
        }
    }

    pub fn fmt_renamed_var(self, old: &str, new: &str, count: usize) -> String {
        match self {
            Self::It => format!("Rinominata '{old}' → '{new}' ({count} occorrenze)."),
            Self::En => format!("Renamed '{old}' → '{new}' ({count} occurrences)."),
        }
    }

    pub fn fmt_find_matches(self, count: usize) -> String {
        match self {
            Self::It => format!("{count} risultati"),
            Self::En => {
                if count == 1 {
                    "1 match".into()
                } else {
                    format!("{count} matches")
                }
            }
        }
    }
}

fn fmt_pts(v: f64) -> String {
    if (v - v.round()).abs() < 1e-6 {
        format!("{:.0}", v.round())
    } else {
        format!("{v:.2}")
    }
}

/// Tabella completa di tutte le stringhe statiche dell'interfaccia.
/// La tipizzazione forte garantisce a compile-time che ogni chiave esista in IT e EN.
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
pub struct Strings {
    // Speeds
    pub speed_instant: &'static str,
    pub speed_fast: &'static str,
    pub speed_normal: &'static str,
    pub speed_slow: &'static str,

    // General / Common
    pub main_short: &'static str,
    pub main_full: &'static str,
    pub untitled_file: &'static str,
    pub ok: &'static str,
    pub cancel: &'static str,
    pub close: &'static str,
    pub add: &'static str,
    pub delete: &'static str,
    pub edit: &'static str,
    pub copy: &'static str,
    pub clear: &'static str,
    pub paste: &'static str,

    // Status messages
    pub status_ready: &'static str,
    pub status_exam_active: &'static str,
    pub status_exam_locked: &'static str,
    pub status_exam_enabled: &'static str,
    pub status_exam_disabled: &'static str,
    pub status_session_restored: &'static str,
    pub status_lang_switched: &'static str,
    pub status_undone: &'static str,
    pub status_redone: &'static str,
    pub status_new_diagram: &'static str,
    pub status_cpp_exam_disabled: &'static str,
    pub status_running: &'static str,
    pub status_paused: &'static str,
    pub status_stopped: &'static str,
    pub status_breakpoint_hit: &'static str,
    pub status_input_recorded: &'static str,
    pub status_stmt_inserted: &'static str,
    pub status_stmt_cut: &'static str,
    pub status_stmt_copied: &'static str,
    pub status_stmt_deleted: &'static str,
    pub status_stmt_pasted: &'static str,
    pub status_stmt_moved: &'static str,
    pub status_stmt_updated: &'static str,
    pub status_trace_run_first: &'static str,
    pub status_console_copied: &'static str,
    pub status_mcp_copied: &'static str,
    pub status_suite_loaded: &'static str,
    pub status_suite_saved: &'static str,
    pub update_checking: &'static str,
    pub update_installed_restarting: &'static str,

    // File dialog filters
    pub filter_diagrams_exam: &'static str,
    pub filter_diagrams_all: &'static str,
    pub filter_fprg: &'static str,
    pub filter_cpp: &'static str,
    pub filter_cpp_source: &'static str,
    pub filter_all_files: &'static str,
    pub filter_svg: &'static str,
    pub filter_html_sheet: &'static str,
    pub filter_trace_csv: &'static str,
    pub filter_color_schemes: &'static str,
    pub filter_images: &'static str,
    pub filter_test_suite: &'static str,
    pub filter_html_report: &'static str,
    pub default_diagram_name: &'static str,
    pub default_suite_name: &'static str,
    pub default_class_report_name: &'static str,

    // Top Menu Bar
    pub menu_file: &'static str,
    pub menu_new: &'static str,
    pub menu_open: &'static str,
    pub menu_import_cpp: &'static str,
    pub menu_examples: &'static str,
    pub ex_even_odd_menu: &'static str,
    pub ex_even_odd_lbl: &'static str,
    pub ex_sum_menu: &'static str,
    pub ex_sum_lbl: &'static str,
    pub ex_max_menu: &'static str,
    pub ex_max_lbl: &'static str,
    pub ex_array_avg_menu: &'static str,
    pub ex_array_avg_lbl: &'static str,
    pub ex_matrix_menu: &'static str,
    pub ex_matrix_lbl: &'static str,
    pub ex_turtle_menu: &'static str,
    pub ex_turtle_lbl: &'static str,
    pub menu_save: &'static str,
    pub menu_save_as: &'static str,
    pub menu_export_svg: &'static str,
    pub menu_export_html: &'static str,
    pub menu_exit: &'static str,

    pub menu_edit: &'static str,
    pub menu_undo: &'static str,
    pub menu_redo: &'static str,
    pub menu_cut: &'static str,
    pub menu_copy: &'static str,
    pub menu_delete: &'static str,

    pub menu_program: &'static str,
    pub menu_run: &'static str,
    pub menu_step: &'static str,
    pub menu_pause: &'static str,
    pub menu_stop: &'static str,
    pub menu_speed: &'static str,
    pub menu_clear_breakpoints: &'static str,
    pub menu_new_func: &'static str,
    pub menu_manage_funcs: &'static str,
    pub menu_program_info: &'static str,
    pub menu_grader: &'static str,

    pub menu_appearance: &'static str,
    pub menu_zoom_in: &'static str,
    pub menu_zoom_out: &'static str,
    pub menu_zoom_reset: &'static str,
    pub menu_show_minimap: &'static str,
    pub menu_choose_theme: &'static str,
    pub menu_edit_theme: &'static str,
    pub menu_import_schemes: &'static str,
    pub menu_language: &'static str,

    pub menu_tools: &'static str,
    pub menu_layout: &'static str,
    pub layout_diagram_only: &'static str,
    pub layout_vars_console: &'static str,
    pub layout_code_console: &'static str,
    pub layout_turtle_console: &'static str,
    pub win_variables: &'static str,
    pub win_console: &'static str,
    pub win_code: &'static str,
    pub win_turtle: &'static str,
    pub exam_mode_checkbox: &'static str,
    pub exam_mode_locked_hover: &'static str,
    pub menu_tools_export_svg: &'static str,

    pub menu_help: &'static str,
    pub menu_quick_guide: &'static str,
    pub menu_check_updates: &'static str,
    pub menu_about: &'static str,
    pub menu_mcp_ai: &'static str,
    pub menu_updates_btn: &'static str,

    // Toolbar tooltips & badges
    pub tb_open: &'static str,
    pub tb_save: &'static str,
    pub tb_run: &'static str,
    pub tb_step: &'static str,
    pub tb_pause: &'static str,
    pub tb_stop: &'static str,
    pub tb_funcs: &'static str,
    pub tb_zoom_in: &'static str,
    pub tb_zoom_out: &'static str,
    pub tb_minimap: &'static str,
    pub tb_vars_console: &'static str,
    pub tb_code: &'static str,
    pub tb_turtle: &'static str,
    pub tb_palette: &'static str,
    pub exam_badge: &'static str,
    pub lang_badge_tooltip: &'static str,

    // Right Panel
    pub tab_variables: &'static str,
    pub tab_trace: &'static str,
    pub tab_code: &'static str,
    pub tab_turtle: &'static str,
    pub close_panel_tooltip: &'static str,

    pub vars_empty_hint: &'static str,
    pub vars_none_declared: &'static str,
    pub call_stack_active_badge: &'static str,
    pub call_stack_no_locals: &'static str,

    pub trace_title: &'static str,
    pub trace_export_csv: &'static str,
    pub trace_empty_run_hint: &'static str,
    pub trace_no_steps_yet: &'static str,
    pub trace_col_stmt: &'static str,
    pub trace_col_output: &'static str,

    pub code_line_nums_tip: &'static str,
    pub code_colors: &'static str,
    pub code_colors_tip: &'static str,
    pub code_spaced: &'static str,
    pub code_spaced_tip: &'static str,

    pub turtle_title: &'static str,
    pub turtle_empty_hint: &'static str,

    pub console_title: &'static str,
    pub console_bubbles: &'static str,
    pub console_text: &'static str,
    pub console_start_hint: &'static str,
    pub console_no_output: &'static str,
    pub console_err_prefix: &'static str,
    pub console_idle_hint: &'static str,
    pub console_send_tip: &'static str,

    // Insert Popup
    pub insert_title: &'static str,
    pub insert_sec_io: &'static str,
    pub insert_sec_vars: &'static str,
    pub insert_sec_ctrl: &'static str,
    pub insert_sec_more: &'static str,
    pub shape_input: &'static str,
    pub shape_output: &'static str,
    pub shape_declare: &'static str,
    pub shape_assign: &'static str,
    pub shape_if_popup: &'static str,
    pub shape_while_popup: &'static str,
    pub shape_for_popup: &'static str,
    pub shape_do_popup: &'static str,
    pub shape_call: &'static str,
    pub shape_comment: &'static str,
    pub shape_breakpoint: &'static str,
    pub shape_turtle_fwd: &'static str,
    pub shape_turtle_turn: &'static str,
    pub shape_turtle_home: &'static str,

    // Context Menu
    pub ctx_title: &'static str,
    pub ctx_edit_props: &'static str,
    pub ctx_zoom_in: &'static str,
    pub ctx_zoom_out: &'static str,
    pub ctx_color_schemes: &'static str,
    pub ctx_export_svg: &'static str,

    // Statement Editor Modal
    pub ed_declare_title: &'static str,
    pub ed_declare_help: &'static str,
    pub ed_assign_title: &'static str,
    pub ed_assign_help: &'static str,
    pub ed_input_title: &'static str,
    pub ed_input_help: &'static str,
    pub ed_output_title: &'static str,
    pub ed_output_help: &'static str,
    pub ed_if_title: &'static str,
    pub ed_if_lbl: &'static str,
    pub ed_if_help: &'static str,
    pub ed_while_title: &'static str,
    pub ed_while_lbl: &'static str,
    pub ed_while_help: &'static str,
    pub ed_do_title: &'static str,
    pub ed_do_lbl: &'static str,
    pub ed_do_help: &'static str,
    pub ed_for_title: &'static str,
    pub ed_for_lbl: &'static str,
    pub ed_for_help: &'static str,
    pub ed_call_title: &'static str,
    pub ed_call_help: &'static str,
    pub ed_comment_title: &'static str,
    pub ed_comment_help: &'static str,
    pub ed_break_title: &'static str,
    pub ed_break_lbl: &'static str,
    pub ed_break_help: &'static str,
    pub ed_tfwd_title: &'static str,
    pub ed_tfwd_lbl: &'static str,
    pub ed_tfwd_help: &'static str,
    pub ed_tturn_title: &'static str,
    pub ed_tturn_lbl: &'static str,
    pub ed_tturn_help: &'static str,
    pub ed_thome_title: &'static str,

    pub ed_declare_names: &'static str,
    pub ed_declare_names_hint: &'static str,
    pub ed_type: &'static str,
    pub ed_structure: &'static str,
    pub ed_scalar: &'static str,
    pub ed_array_1d: &'static str,
    pub ed_matrix_2d: &'static str,
    pub ed_array_size: &'static str,
    pub ed_rows: &'static str,
    pub ed_cols: &'static str,
    pub ed_variable: &'static str,
    pub ed_expression: &'static str,
    pub ed_assign_hint: &'static str,
    pub ed_input_var: &'static str,
    pub ed_input_hint: &'static str,
    pub ed_output_expr: &'static str,
    pub ed_output_hint: &'static str,
    pub ed_output_newline: &'static str,
    pub ed_condition: &'static str,
    pub ed_condition_hint: &'static str,
    pub ed_for_var: &'static str,
    pub ed_for_start: &'static str,
    pub ed_for_end: &'static str,
    pub ed_for_step: &'static str,
    pub ed_direction: &'static str,
    pub ed_increasing: &'static str,
    pub ed_decreasing: &'static str,
    pub ed_call_expr: &'static str,
    pub ed_comment_text: &'static str,
    pub ed_break_cond: &'static str,
    pub ed_break_hint: &'static str,
    pub ed_turtle_dist: &'static str,
    pub ed_turtle_pen_down: &'static str,
    pub ed_turtle_angle: &'static str,
    pub ed_turn_right: &'static str,
    pub ed_turn_left: &'static str,

    // Function Manager & Editor
    pub func_mgr_title: &'static str,
    pub func_mgr_new_btn: &'static str,
    pub func_ed_props_title: &'static str,
    pub func_ed_new_title: &'static str,
    pub func_ed_name: &'static str,
    pub func_ed_params: &'static str,
    pub func_ed_param_hint: &'static str,
    pub func_ed_array: &'static str,
    pub func_ed_matrix: &'static str,
    pub func_ed_returns: &'static str,
    pub func_ed_return_var: &'static str,
    pub func_ed_default_ret_var: &'static str,
    pub func_ed_invalid_name: &'static str,

    // Theme Picker & Editor
    pub theme_picker_title: &'static str,
    pub theme_search_label: &'static str,
    pub theme_search_hint: &'static str,
    pub theme_filter_all: &'static str,
    pub theme_filter_light: &'static str,
    pub theme_filter_dark: &'static str,
    pub theme_clear_filter: &'static str,
    pub theme_editor_title: &'static str,
    pub theme_col_page: &'static str,
    pub theme_col_line: &'static str,
    pub theme_col_term: &'static str,
    pub theme_col_end_fill: &'static str,
    pub theme_col_end_border: &'static str,
    pub theme_col_end_text: &'static str,
    pub theme_col_declare: &'static str,
    pub theme_col_assign: &'static str,
    pub theme_col_input: &'static str,
    pub theme_col_output: &'static str,
    pub theme_col_decision: &'static str,
    pub theme_col_loop: &'static str,
    pub theme_col_call: &'static str,
    pub theme_col_exec: &'static str,
    pub theme_bg_image_hdr: &'static str,
    pub theme_bg_image_none: &'static str,
    pub theme_bg_image_choose: &'static str,
    pub theme_bg_image_opacity: &'static str,
    pub theme_block_style_hdr: &'static str,
    pub theme_block_kind_lbl: &'static str,
    pub theme_gradient_enable: &'static str,
    pub theme_gradient_angle: &'static str,
    pub theme_gradient_stops: &'static str,
    pub theme_gradient_add_stop: &'static str,
    pub theme_block_opacity: &'static str,
    pub theme_reset_block_style: &'static str,
    pub theme_reset_classic: &'static str,

    // Program Info, Help, About, MCP, Updates
    pub info_title: &'static str,
    pub info_name: &'static str,
    pub info_authors: &'static str,
    pub info_about: &'static str,

    pub help_title: &'static str,
    pub help_tip1: &'static str,
    pub help_tip2: &'static str,
    pub help_tip3: &'static str,
    pub help_tip4: &'static str,
    pub help_shortcuts_hdr: &'static str,
    pub help_sc1: &'static str,
    pub help_sc2: &'static str,
    pub help_sc3: &'static str,
    pub help_sc4: &'static str,
    pub help_sc5: &'static str,

    pub about_title: &'static str,
    pub about_desc: &'static str,
    pub about_f1: &'static str,
    pub about_f2: &'static str,
    pub about_f3: &'static str,
    pub about_f4: &'static str,
    pub about_credit: &'static str,

    pub mcp_title: &'static str,
    pub mcp_p1: &'static str,
    pub mcp_p2: &'static str,
    pub mcp_tools_hdr: &'static str,
    pub mcp_t1: &'static str,
    pub mcp_t2: &'static str,
    pub mcp_t3: &'static str,
    pub mcp_t4: &'static str,
    pub mcp_t5: &'static str,
    pub mcp_cfg_hdr: &'static str,
    pub mcp_copy_btn: &'static str,

    pub upd_title: &'static str,
    pub upd_open_github: &'static str,
    pub upd_auto_check: &'static str,
    pub upd_check_now: &'static str,
    pub upd_download_install: &'static str,

    // Auto-Grader Modal
    pub grader_title: &'static str,
    pub grader_suite_title: &'static str,
    pub grader_load_btn: &'static str,
    pub grader_save_btn: &'static str,
    pub grader_cases_hdr: &'static str,
    pub grader_add_hdr: &'static str,
    pub grader_name_hint: &'static str,
    pub grader_inputs_hint: &'static str,
    pub grader_expected_hint: &'static str,
    pub grader_weight_lbl: &'static str,
    pub grader_tol_lbl: &'static str,
    pub grader_tol_hint: &'static str,
    pub grader_exact_lbl: &'static str,
    pub grader_exact_hint: &'static str,
    pub grader_pattern_lbl: &'static str,
    pub grader_pattern_hint: &'static str,
    pub grader_options_btn: &'static str,
    pub grader_export_class_html: &'static str,
    pub grader_export_class_html_tip: &'static str,
    pub grader_run_all: &'static str,
    pub grader_cli_tip: &'static str,

    // HTML export report
    pub html_lang_attr: &'static str,
    pub html_print_btn: &'static str,
    pub html_png_btn: &'static str,
    pub html_console_hdr: &'static str,
    pub html_trace_hdr: &'static str,
    pub html_trace_step: &'static str,

    // v0.8.0: Python import, Share URL, Time-Travel, Zoom-to-Fit, Find/Rename, Problems, File I/O
    pub menu_import_py: &'static str,
    pub filter_py_source: &'static str,
    pub status_py_exam_disabled: &'static str,
    pub menu_copy_share_link: &'static str,
    pub tb_share_link: &'static str,
    pub status_share_copied: &'static str,
    pub status_share_exam_disabled: &'static str,
    pub menu_step_back: &'static str,
    pub tb_step_back_disabled: &'static str,
    pub menu_zoom_fit: &'static str,
    pub tb_zoom_fit: &'static str,
    pub menu_find_block: &'static str,
    pub menu_rename_var: &'static str,
    pub find_title: &'static str,
    pub find_query_hint: &'static str,
    pub find_no_matches: &'static str,
    pub rename_title: &'static str,
    pub rename_old_lbl: &'static str,
    pub rename_new_lbl: &'static str,
    pub rename_btn: &'static str,
    pub rename_hint: &'static str,
    pub tab_problems: &'static str,
    pub problems_title: &'static str,
    pub problems_none: &'static str,
    pub problems_click_hint: &'static str,
    pub vfiles_header: &'static str,
    pub vfiles_empty: &'static str,
    pub vfiles_add_hdr: &'static str,
    pub vfiles_name_hint: &'static str,
    pub vfiles_content_hint: &'static str,
    pub vfiles_save_btn: &'static str,
    pub status_vfile_saved: &'static str,
    pub insert_sec_file_io: &'static str,
    pub shape_file_open: &'static str,
    pub shape_file_read: &'static str,
    pub shape_file_write: &'static str,
    pub shape_file_close: &'static str,
    pub ed_open_title: &'static str,
    pub ed_open_help: &'static str,
    pub ed_open_expr: &'static str,
    pub ed_open_mode: &'static str,
    pub ed_open_mode_read: &'static str,
    pub ed_open_mode_write: &'static str,
    pub ed_read_title: &'static str,
    pub ed_read_help: &'static str,
    pub ed_write_title: &'static str,
    pub ed_write_help: &'static str,
    pub ed_close_title: &'static str,
}

pub const IT: Strings = Strings {
    speed_instant: "Istantaneo",
    speed_fast: "Veloce",
    speed_normal: "Normale",
    speed_slow: "Lento",

    main_short: "Inizio",
    main_full: "Inizio (Main)",
    untitled_file: "Senza nome.fprg",
    ok: "  OK  ",
    cancel: "Annulla",
    close: "Chiudi",
    add: "Aggiungi",
    delete: "Elimina",
    edit: "Modifica",
    copy: "Copia",
    clear: "Pulisci",
    paste: "Incolla",

    status_ready: "Pronto · Clicca su una freccia del diagramma per inserire un'istruzione.",
    status_exam_active:
        "MODALITÀ VERIFICA attiva (Codifica sorgente, importazione C++ e AI/MCP disabilitati).",
    status_exam_locked:
        "Modalità Verifica bloccata da avvio con --exam: impossibile disattivarla.",
    status_exam_enabled:
        "MODALITÀ VERIFICA attivata (Codifica sorgente, importazione C++ e AI/MCP bloccati).",
    status_exam_disabled: "Modalità Verifica disattivata.",
    status_session_restored: "Ultima sessione e aspetto ripristinati automaticamente.",
    status_lang_switched: "Lingua interfaccia: Italiano.",
    status_undone: "Azione annullata.",
    status_redone: "Azione ripristinata.",
    status_new_diagram: "Nuovo diagramma creato (Inizio → Fine).",
    status_cpp_exam_disabled: "Importazione C++ disabilitata in Modalità Verifica.",
    status_running: "Esecuzione in corso…",
    status_paused: "Esecuzione in pausa.",
    status_stopped: "Esecuzione fermata.",
    status_breakpoint_hit: "Punto di arresto raggiunto. Premi Passo o Esegui per continuare.",
    status_input_recorded: "Valore registrato. Premi Passo (F10) o Esegui.",
    status_stmt_inserted: "Istruzione inserita. Fai doppio clic per modificarla.",
    status_stmt_cut: "Istruzione tagliata negli appunti.",
    status_stmt_copied: "Istruzione copiata negli appunti.",
    status_stmt_deleted: "Istruzione eliminata.",
    status_stmt_pasted: "Istruzione incollata.",
    status_stmt_moved: "Istruzione spostata.",
    status_stmt_updated: "Proprietà istruzione aggiornate.",
    status_trace_run_first: "Esegui prima il diagramma per generare la Tabella di Traccia.",
    status_console_copied: "Contenuto della console copiato.",
    status_mcp_copied: "Configurazione MCP copiata negli appunti.",
    status_suite_loaded: "Suite di test caricata.",
    status_suite_saved: "Suite di test salvata.",
    update_checking: "Controllo nuove release su GitHub…",
    update_installed_restarting: "Aggiornamento installato! Riavvio in corso…",

    filter_diagrams_exam: "Diagrammi Flowgorithm (.fprg)",
    filter_diagrams_all: "Diagrammi Flowgorithm e C++",
    filter_fprg: "Flowgorithm XML (.fprg)",
    filter_cpp: "Codice C++ (.cpp)",
    filter_cpp_source: "Sorgente C++ (.cpp)",
    filter_all_files: "Tutti i file",
    filter_svg: "Immagine vettoriale SVG",
    filter_html_sheet: "Scheda stampabile HTML (PDF / PNG)",
    filter_trace_csv: "Tabella di Traccia CSV",
    filter_color_schemes: "Schemi colori Flowgorithm",
    filter_images: "Immagini (PNG, JPG, WEBP)",
    filter_test_suite: "Test Suite FlowgoCraft (.fctest.json)",
    filter_html_report: "Report HTML classe (.html)",
    default_diagram_name: "diagramma.fprg",
    default_suite_name: "verifica.fctest.json",
    default_class_report_name: "report_classe.html",

    menu_file: "File",
    menu_new: "Nuovo (Ctrl+N)",
    menu_open: "Apri… (Ctrl+O)",
    menu_import_cpp: "Importa codice C++ (.cpp)…",
    menu_examples: "Esempi pronti",
    ex_even_odd_menu: "Pari o Dispari (Se / Else)",
    ex_even_odd_lbl: "Pari o Dispari",
    ex_sum_menu: "Somma dei primi N numeri (Ciclo Per)",
    ex_sum_lbl: "Somma dei primi N numeri",
    ex_max_menu: "Massimo di N numeri (Per + Se)",
    ex_max_lbl: "Massimo di N numeri",
    ex_array_avg_menu: "Media voti con Array 1D",
    ex_array_avg_lbl: "Media voti (Array 1D)",
    ex_matrix_menu: "Matrice 2D (Diagonale 3×3)",
    ex_matrix_lbl: "Matrice 2D (Diagonale 3×3)",
    ex_turtle_menu: "Stella con Grafica Tartaruga",
    ex_turtle_lbl: "Stella Tartaruga",
    menu_save: "Salva (Ctrl+S)",
    menu_save_as: "Salva come…",
    menu_export_svg: "Esporta immagine SVG…",
    menu_export_html: "Esporta scheda stampabile (.html / PDF / PNG)…",
    menu_exit: "Esci",

    menu_edit: "Modifica",
    menu_undo: "Annulla Azione (Ctrl+Z)",
    menu_redo: "Ripristina Azione (Ctrl+Y)",
    menu_cut: "Taglia (Ctrl+X)",
    menu_copy: "Copia (Ctrl+C)",
    menu_delete: "Cancella (Canc)",

    menu_program: "Programma",
    menu_run: "Esegui (F5)",
    menu_step: "Passo successivo (F10)",
    menu_pause: "Pausa",
    menu_stop: "Ferma",
    menu_speed: "Velocità di esecuzione",
    menu_clear_breakpoints: "Rimuovi tutti i punti di arresto",
    menu_new_func: "Nuova funzione…",
    menu_manage_funcs: "Gestione funzioni utente…",
    menu_program_info: "Informazioni programma… (F4)",
    menu_grader: "Test automatici (Auto-Grader)…",

    menu_appearance: "Aspetto",
    menu_zoom_in: "Aumenta ingrandimento (Ctrl++)",
    menu_zoom_out: "Diminuisci ingrandimento (Ctrl+-)",
    menu_zoom_reset: "Reimposta zoom (100%)",
    menu_show_minimap: "Mostra minimappa",
    menu_choose_theme: "Scegli combinazione di colori… (127+ temi)",
    menu_edit_theme: "Modifica schema colori corrente…",
    menu_import_schemes: "Importa schemi (.zip / .fclr)…",
    menu_language: "Lingua (IT / EN)",

    menu_tools: "Strumenti",
    menu_layout: "Disposizione finestre",
    layout_diagram_only: "Solo Diagramma",
    layout_vars_console: "Variabili e Console (Classica)",
    layout_code_console: "Codifica Sorgente e Console",
    layout_turtle_console: "Grafica Tartaruga e Console",
    win_variables: "Finestra Variabili",
    win_console: "Finestra Esecuzione (Console)",
    win_code: "Finestra Codifica",
    win_turtle: "Finestra Grafica Tartaruga",
    exam_mode_checkbox: "Modalità Verifica (blocca Codifica / C++ / AI)",
    exam_mode_locked_hover: "Avviata con --exam: disattivabile solo riavviando normalmente.",
    menu_tools_export_svg: "Esporta immagine in formato vettoriale (.svg)…",

    menu_help: "Aiuto",
    menu_quick_guide: "Guida rapida e scorciatoie",
    menu_check_updates: "Verifica aggiornamenti…",
    menu_about: "Informazioni su FlowgoCraft",
    menu_mcp_ai: "Integrazione AI (Server MCP)…",
    menu_updates_btn: "Aggiornamenti",

    tb_open: "Apri diagramma (Ctrl+O)",
    tb_save: "Salva diagramma (Ctrl+S)",
    tb_run: "Esegui (F5)",
    tb_step: "Passo successivo (F10)",
    tb_pause: "Pausa",
    tb_stop: "Ferma esecuzione",
    tb_funcs: "Gestione funzioni utente",
    tb_zoom_in: "Aumenta ingrandimento",
    tb_zoom_out: "Diminuisci ingrandimento",
    tb_minimap: "Mostra / nascondi minimappa",
    tb_vars_console: "Finestra Variabili + Console",
    tb_code: "Finestra Codifica Sorgente",
    tb_turtle: "Finestra Grafica Tartaruga",
    tb_palette: "Scegli combinazione di colori (127+ schemi)",
    exam_badge: "MODALITÀ VERIFICA",
    lang_badge_tooltip: "Cambia lingua interfaccia (Italiano / English)",

    tab_variables: "Variabili",
    tab_trace: "Traccia",
    tab_code: "Codifica",
    tab_turtle: "Tartaruga",
    close_panel_tooltip: "Chiudi pannello",

    vars_empty_hint:
        "Avvia l'esecuzione (Esegui o Passo F10) per osservare le variabili in memoria.",
    vars_none_declared: "Nessuna variabile dichiarata.",
    call_stack_active_badge: "ATTIVO",
    call_stack_no_locals: "(nessuna locale)",

    trace_title: "Tabella di Traccia",
    trace_export_csv: "Esporta CSV…",
    trace_empty_run_hint:
        "Avvia l'esecuzione (F5 o Passo F10) per generare la Tabella di Traccia.",
    trace_no_steps_yet: "Nessun passo ancora registrato.",
    trace_col_stmt: "Istruzione",
    trace_col_output: "Output",

    code_line_nums_tip: "Mostra/nascondi numeri di riga",
    code_colors: "Colori",
    code_colors_tip: "Evidenzia blocchi con i colori del diagramma",
    code_spaced: "Spazi",
    code_spaced_tip: "Interlinea ampia",

    turtle_title: "Grafica Tartaruga",
    turtle_empty_hint: "Esegui un programma con comandi Tartaruga",

    console_title: "Console",
    console_bubbles: "Fumetti",
    console_text: "Testo",
    console_start_hint: "Premi ▶ Esegui (F5) o ⏭ Passo (F10) per avviare il diagramma.",
    console_no_output: "Nessun output ancora prodotto.",
    console_err_prefix: "ERRORE: ",
    console_idle_hint: "Input disponibile quando il programma raggiunge un blocco Leggi",
    console_send_tip: "Invia valore (Invio)",

    insert_title: "Aggiungi istruzione",
    insert_sec_io: "Input / Output",
    insert_sec_vars: "Variabili",
    insert_sec_ctrl: "Controllo e Cicli",
    insert_sec_more: "Funzioni e Altro",
    shape_input: "Leggi",
    shape_output: "Scrivi",
    shape_declare: "Dichiarazione",
    shape_assign: "Assegnazione",
    shape_if_popup: "Se (If)",
    shape_while_popup: "Mentre (While)",
    shape_for_popup: "Per (For)",
    shape_do_popup: "Fai (Do)",
    shape_call: "Chiamata",
    shape_comment: "Commento",
    shape_breakpoint: "Interruzione",
    shape_turtle_fwd: "Tartaruga: Avanza",
    shape_turtle_turn: "Tartaruga: Ruota",
    shape_turtle_home: "Punto iniziale",

    ctx_title: "Azioni",
    ctx_edit_props: "Modifica proprietà…",
    ctx_zoom_in: "Aumenta ingrandimento",
    ctx_zoom_out: "Diminuisci ingrandimento",
    ctx_color_schemes: "Combinazioni di colori…",
    ctx_export_svg: "Esporta immagine SVG…",

    ed_declare_title: "Proprietà Dichiarazione",
    ed_declare_help:
        "Una Dichiarazione crea variabili e array usati per memorizzare i dati durante l'esecuzione.",
    ed_assign_title: "Proprietà Assegnazione",
    ed_assign_help:
        "Calcola un'espressione e memorizza il risultato nella variabile indicata.",
    ed_input_title: "Proprietà Lettura (Input)",
    ed_input_help:
        "Legge un valore dalla tastiera (Console) e lo salva nella variabile indicata.",
    ed_output_title: "Proprietà Scrittura (Output)",
    ed_output_help:
        "Valuta un'espressione e visualizza il risultato nella Console. Usa le virgolette per il testo e & per concatenare.",
    ed_if_title: "Proprietà Condizione (Se)",
    ed_if_lbl: "Se",
    ed_if_help: "Valuta un'espressione booleana e prosegue nel ramo Vero oppure Falso.",
    ed_while_title: "Proprietà Ciclo Mentre (While)",
    ed_while_lbl: "Mentre",
    ed_while_help:
        "Ripete il blocco interno finché la condizione booleana risulta vera (controllo in testa).",
    ed_do_title: "Proprietà Ciclo Fai (Do)",
    ed_do_lbl: "Fai",
    ed_do_help:
        "Esegue il blocco almeno una volta e lo ripete finché la condizione è vera (controllo in coda).",
    ed_for_title: "Proprietà Ciclo Per (For)",
    ed_for_lbl: "Per",
    ed_for_help:
        "Itera una variabile intera da un valore iniziale a un valore finale con passo configurabile.",
    ed_call_title: "Proprietà Chiamata Funzione",
    ed_call_help: "Trasferisce il controllo a una funzione o procedura definita dall'utente.",
    ed_comment_title: "Proprietà Commento",
    ed_comment_help:
        "Aggiunge una nota esplicativa al diagramma senza influenzare l'esecuzione.",
    ed_break_title: "Proprietà Punto di arresto",
    ed_break_lbl: "Stop",
    ed_break_help:
        "Sospende l'esecuzione. Se lasci la condizione vuota si ferma sempre (Manuale p. 59).",
    ed_tfwd_title: "Proprietà Tartaruga: Avanza",
    ed_tfwd_lbl: "Avanza",
    ed_tfwd_help:
        "Sposta la tartaruga della distanza specificata, con penna giù (disegna) o penna su.",
    ed_tturn_title: "Proprietà Tartaruga: Ruota",
    ed_tturn_lbl: "Ruota",
    ed_tturn_help:
        "Ruota l'angolo della tartaruga verso destra o sinistra del numero di gradi indicato.",
    ed_thome_title: "Punto iniziale",

    ed_declare_names: "Nomi variabili (separati da virgola, es. a, b, somma):",
    ed_declare_names_hint: "es. n, somma",
    ed_type: "Tipo:",
    ed_structure: "Struttura:",
    ed_scalar: "Scalare",
    ed_array_1d: "Array (vettore 1D)",
    ed_matrix_2d: "Matrice 2D (righe × colonne)",
    ed_array_size: "Dimensione array:",
    ed_rows: "Righe:",
    ed_cols: "Colonne:",
    ed_variable: "Variabile:",
    ed_expression: "Espressione:",
    ed_assign_hint: "es. somma + 1",
    ed_input_var: "Nome della variabile da leggere:",
    ed_input_hint: "es. eta oppure numeri[i]",
    ed_output_expr: "Espressione da visualizzare:",
    ed_output_hint: "es. \"Ciao mondo!\" oppure \"Somma: \" & somma",
    ed_output_newline: "Ritorno a capo (New Line)",
    ed_condition: "Espressione condizionale:",
    ed_condition_hint: "es. eta >= 18 and attivo == true",
    ed_for_var: "Variabile contatore:",
    ed_for_start: "Valore iniziale:",
    ed_for_end: "Valore finale:",
    ed_for_step: "Passo:",
    ed_direction: "Direzione:",
    ed_increasing: "Crescente",
    ed_decreasing: "Decrescente",
    ed_call_expr: "Espressione di chiamata (es. Saluta(nome)):",
    ed_comment_text: "Testo del commento:",
    ed_break_cond: "Condizione opzionale (vuoto = interrompi sempre):",
    ed_break_hint: "es. i == 5",
    ed_turtle_dist: "Distanza (espressione numerica):",
    ed_turtle_pen_down: "Penna giù (disegna linea)",
    ed_turtle_angle: "Angolo in gradi:",
    ed_turn_right: "Destra",
    ed_turn_left: "Sinistra",

    func_mgr_title: "Gestione funzioni utente",
    func_mgr_new_btn: "＋ Nuova funzione…",
    func_ed_props_title: "Proprietà funzione",
    func_ed_new_title: "Nuova funzione",
    func_ed_name: "Nome funzione:",
    func_ed_params: "Parametri:",
    func_ed_param_hint: "nome",
    func_ed_array: "Array",
    func_ed_matrix: "Matrice 2D",
    func_ed_returns: "Restituisce un valore",
    func_ed_return_var: "Variabile di ritorno:",
    func_ed_default_ret_var: "risultato",
    func_ed_invalid_name: "Inserisci un nome valido (diverso da Main).",

    theme_picker_title: "Scegli combinazione di colori",
    theme_search_label: "Cerca:",
    theme_search_hint: "Filtra per nome, categoria o autore…",
    theme_filter_all: "Tutti",
    theme_filter_light: "Chiari",
    theme_filter_dark: "Scuri",
    theme_clear_filter: "Ripristina filtro",
    theme_editor_title: "Modifica schema colori",
    theme_col_page: "Sfondo pagina",
    theme_col_line: "Linee / Frecce",
    theme_col_term: "Terminatore Inizio (Main)",
    theme_col_end_fill: "Terminatore Fine (End)",
    theme_col_end_border: "Bordo Fine",
    theme_col_end_text: "Testo Fine",
    theme_col_declare: "Dichiarazione",
    theme_col_assign: "Assegnazione",
    theme_col_input: "Lettura (Input)",
    theme_col_output: "Scrittura (Output)",
    theme_col_decision: "Condizione (Se)",
    theme_col_loop: "Cicli (Mentre/Per/Fai)",
    theme_col_call: "Chiamata / Tartaruga",
    theme_col_exec: "Blocco in esecuzione",
    theme_bg_image_hdr: "Immagine di sfondo (.fclr)",
    theme_bg_image_none: "(Nessuna immagine)",
    theme_bg_image_choose: "Scegli immagine…",
    theme_bg_image_opacity: "Opacità sfondo:",
    theme_block_style_hdr: "Stile avanzato per blocco",
    theme_block_kind_lbl: "Blocco:",
    theme_gradient_enable: "Attiva sfumatura (gradient)",
    theme_gradient_angle: "Angolo:",
    theme_gradient_stops: "Colori extra:",
    theme_gradient_add_stop: "＋ Stop",
    theme_block_opacity: "Opacità blocco:",
    theme_reset_block_style: "Ripristina stile blocco",
    theme_reset_classic: "Ripristina Pastel (Classico)",

    info_title: "Informazioni programma",
    info_name: "Nome del programma:",
    info_authors: "Autore/i:",
    info_about: "Descrizione:",

    help_title: "Guida rapida e scorciatoie",
    help_tip1:
        "• Passa il mouse su una freccia: diventa arancione. Clicca per aggiungere un'istruzione.",
    help_tip2: "• Fai doppio clic su una forma per modificarne le proprietà.",
    help_tip3: "• Usa tasto destro su una forma per tagliare, copiare o eliminare.",
    help_tip4: "• Le stringhe vanno tra doppi apici (\"Ciao\") e si concatenano con &.",
    help_shortcuts_hdr: "Scorciatoie da tastiera:",
    help_sc1: "  Ctrl+N: Nuovo  ·  Ctrl+O: Apri  ·  Ctrl+S: Salva",
    help_sc2: "  Ctrl+Z / Ctrl+Y: Annulla / Ripristina",
    help_sc3: "  Ctrl+X / Ctrl+C / Canc: Taglia / Copia / Elimina blocco",
    help_sc4: "  F5: Esegui  ·  F10: Passo successivo  ·  F4: Info programma",
    help_sc5: "  Ctrl++ / Ctrl+- / Ctrl+0: Zoom",

    about_title: "Informazioni",
    about_desc:
        "Editor ed esecutore multipiattaforma in Rust (egui/eframe), compatibile al 100% con i file .fprg di Flowgorithm v3.",
    about_f1: "• Diagrammi strutturati, formato XML .fprg, importazione C++ ed esportazione SVG",
    about_f2: "• Tipi Intero, Reale, Stringa, Booleano, Array 1D/2D e Funzioni utente",
    about_f3: "• Finestra Variabili, Console a fumetti, Codifica multilingua e Grafica Tartaruga",
    about_f4: "• Modalità Verifica (--exam) per laboratori e verifiche in classe",
    about_credit: "Sviluppato da @nicsolas · Open-source con licenza MIT",

    mcp_title: "Integrazione AI (Server MCP)",
    mcp_p1:
        "Questa app integra un server MCP (Model Context Protocol) su stdio avviabile con il flag `--mcp`.",
    mcp_p2:
        "Gli studenti o i docenti possono collegarlo a un assistente AI compatibile (Antigravity, Claude Desktop, Cursor, VS Code) per analizzare, testare o convertire diagrammi.",
    mcp_tools_hdr: "Tool MCP esposti:",
    mcp_t1: "• flowchart_inspect  ·  analizza struttura e blocchi incompleti (.fprg / .cpp)",
    mcp_t2: "• flowchart_run      ·  esegue il diagramma con input simulati e legge le variabili",
    mcp_t3: "• flowchart_to_code  ·  converte in Python, C++, Java, JS, C#, Pseudocodice",
    mcp_t4: "• flowchart_from_cpp ·  converte codice C++ in un file .fprg",
    mcp_t5: "• flowchart_export_svg · esporta il diagramma in SVG vettoriale",
    mcp_cfg_hdr: "Configurazione JSON da incollare nel client MCP:",
    mcp_copy_btn: "Copia configurazione JSON",

    upd_title: "Aggiornamenti FlowgoCraft",
    upd_open_github: "Apri release su GitHub",
    upd_auto_check: "Controlla aggiornamenti automaticamente all'avvio",
    upd_check_now: "Controlla ora",
    upd_download_install: "⬇ Scarica e installa aggiornamento",

    grader_title: "Test automatici (Auto-Grader)",
    grader_suite_title: "Titolo suite:",
    grader_load_btn: "Carica .fctest.json…",
    grader_save_btn: "Salva suite…",
    grader_cases_hdr: "Casi di test:",
    grader_add_hdr: "Aggiungi caso di test:",
    grader_name_hint: "Nome test",
    grader_inputs_hint: "Input (es. 5, 10)",
    grader_expected_hint: "Output atteso (es. 15)",
    grader_weight_lbl: "Peso:",
    grader_tol_lbl: "Tolleranza:",
    grader_tol_hint: "es. 0.01",
    grader_exact_lbl: "Esatto:",
    grader_exact_hint: "Output esatto opzionale (\\n per a capo)",
    grader_pattern_lbl: "Pattern:",
    grader_pattern_hint: "Pattern glob/regex opzionale (es. *15*)",
    grader_options_btn: "Opzioni",
    grader_export_class_html: "Report HTML classe…",
    grader_export_class_html_tip:
        "Seleziona più file .fprg / .cpp degli studenti ed esporta un report HTML stampabile",
    grader_run_all: "▶ Esegui tutti i test",
    grader_cli_tip:
        "CLI classe: flowgocraft --grade suite.fctest.json consegne/*.fprg --csv voti.csv --html report.html",

    html_lang_attr: "it",
    html_print_btn: "Stampa / Salva PDF",
    html_png_btn: "Scarica Diagramma PNG (2x HD)",
    html_console_hdr: "Output Console",
    html_trace_hdr: "Tabella di Traccia",
    html_trace_step: "Passo",

    menu_import_py: "Importa Python (.py)…",
    filter_py_source: "Sorgente Python (.py)",
    status_py_exam_disabled: "Importazione Python disattivata in Modalità Verifica.",
    menu_copy_share_link: "Copia link condivisibile",
    tb_share_link: "Copia link condivisibile (#share=...)",
    status_share_copied: "Link condivisibile copiato negli appunti.",
    status_share_exam_disabled: "Condivisione link disattivata in Modalità Verifica.",
    menu_step_back: "Passo indietro (Shift+F10)",
    tb_step_back_disabled: "Passo indietro (Shift+F10 / Alt+← · nessuna cronologia)",
    menu_zoom_fit: "Adatta alla finestra (Ctrl+0)",
    tb_zoom_fit: "Adatta alla finestra (Ctrl+0)",
    menu_find_block: "Trova blocco… (Ctrl+F)",
    menu_rename_var: "Rinomina variabile… (F2)",
    find_title: "Trova blocco",
    find_query_hint: "Cerca variabile, espressione, commento…",
    find_no_matches: "Nessun blocco corrispondente.",
    rename_title: "Rinomina variabile (sicuro)",
    rename_old_lbl: "Variabile esistente:",
    rename_new_lbl: "Nuovo nome:",
    rename_btn: "Rinomina",
    rename_hint:
        "Sostituisce solo l'identificatore nella funzione corrente, preservando stringhe e chiamate.",
    tab_problems: "Problemi",
    problems_title: "Analisi statica (Problemi)",
    problems_none: "Nessun problema rilevato nel diagramma.",
    problems_click_hint: "Clicca un elemento per saltare al blocco.",
    vfiles_header: "File virtuali",
    vfiles_empty: "Nessun file virtuale presente.",
    vfiles_add_hdr: "Aggiungi / Modifica file virtuale (per Apri/Leggi):",
    vfiles_name_hint: "es. dati.txt",
    vfiles_content_hint: "Una riga per valore…",
    vfiles_save_btn: "Imposta file",
    status_vfile_saved: "File virtuale salvato.",
    insert_sec_file_io: "File I/O (v3)",
    shape_file_open: "Apri file",
    shape_file_read: "Leggi file",
    shape_file_write: "Scrivi file",
    shape_file_close: "Chiudi file",
    ed_open_title: "Proprietà Apri file",
    ed_open_help: "Apre un file virtuale in lettura o scrittura (Flowgorithm v3).",
    ed_open_expr: "Espressione nome file (es. \"dati.txt\"):",
    ed_open_mode: "Modalità:",
    ed_open_mode_read: "Lettura (read)",
    ed_open_mode_write: "Scrittura (write)",
    ed_read_title: "Proprietà Leggi da file",
    ed_read_help:
        "Legge la riga successiva dal file aperto in lettura nella variabile indicata. Usa EOF() per verificare la fine del file.",
    ed_write_title: "Proprietà Scrivi su file",
    ed_write_help: "Scrive una riga nel file virtuale aperto in scrittura.",
    ed_close_title: "Chiudi file",
};

pub const EN: Strings = Strings {
    speed_instant: "Instant",
    speed_fast: "Fast",
    speed_normal: "Normal",
    speed_slow: "Slow",

    main_short: "Main",
    main_full: "Main",
    untitled_file: "Untitled.fprg",
    ok: "  OK  ",
    cancel: "Cancel",
    close: "Close",
    add: "Add",
    delete: "Delete",
    edit: "Edit",
    copy: "Copy",
    clear: "Clear",
    paste: "Paste",

    status_ready: "Ready · Click any arrow on the flowchart to insert a statement.",
    status_exam_active:
        "EXAM MODE active (Source Code, C++ import, and AI/MCP disabled).",
    status_exam_locked:
        "Exam Mode is locked via the --exam launch flag and cannot be disabled.",
    status_exam_enabled:
        "EXAM MODE enabled (Source Code, C++ import, and AI/MCP locked).",
    status_exam_disabled: "Exam Mode disabled.",
    status_session_restored: "Previous session and appearance automatically restored.",
    status_lang_switched: "Interface language: English.",
    status_undone: "Action undone.",
    status_redone: "Action redone.",
    status_new_diagram: "New flowchart created (Main → End).",
    status_cpp_exam_disabled: "C++ import is disabled in Exam Mode.",
    status_running: "Running…",
    status_paused: "Execution paused.",
    status_stopped: "Execution stopped.",
    status_breakpoint_hit: "Breakpoint reached. Press Step or Run to continue.",
    status_input_recorded: "Value recorded. Press Step (F10) or Run.",
    status_stmt_inserted: "Statement inserted. Double-click to edit its properties.",
    status_stmt_cut: "Statement cut to clipboard.",
    status_stmt_copied: "Statement copied to clipboard.",
    status_stmt_deleted: "Statement deleted.",
    status_stmt_pasted: "Statement pasted.",
    status_stmt_moved: "Statement moved.",
    status_stmt_updated: "Statement properties updated.",
    status_trace_run_first: "Run the flowchart first to generate the Trace Table.",
    status_console_copied: "Console output copied to clipboard.",
    status_mcp_copied: "MCP configuration copied to clipboard.",
    status_suite_loaded: "Test suite loaded.",
    status_suite_saved: "Test suite saved.",
    update_checking: "Checking GitHub for new releases…",
    update_installed_restarting: "Update installed! Restarting…",

    filter_diagrams_exam: "Flowgorithm Diagrams (.fprg)",
    filter_diagrams_all: "Flowgorithm Diagrams & C++",
    filter_fprg: "Flowgorithm XML (.fprg)",
    filter_cpp: "C++ Code (.cpp)",
    filter_cpp_source: "C++ Source (.cpp)",
    filter_all_files: "All files",
    filter_svg: "SVG Vector Image",
    filter_html_sheet: "Printable HTML Sheet (PDF / PNG)",
    filter_trace_csv: "Trace Table CSV",
    filter_color_schemes: "Flowgorithm Color Schemes",
    filter_images: "Images (PNG, JPG, WEBP)",
    filter_test_suite: "FlowgoCraft Test Suite (.fctest.json)",
    filter_html_report: "HTML Class Report (.html)",
    default_diagram_name: "flowchart.fprg",
    default_suite_name: "exam.fctest.json",
    default_class_report_name: "class_report.html",

    menu_file: "File",
    menu_new: "New (Ctrl+N)",
    menu_open: "Open… (Ctrl+O)",
    menu_import_cpp: "Import C++ Code (.cpp)…",
    menu_examples: "Built-in Examples",
    ex_even_odd_menu: "Even or Odd (If / Else)",
    ex_even_odd_lbl: "Even or Odd",
    ex_sum_menu: "Sum of first N numbers (For Loop)",
    ex_sum_lbl: "Sum of first N numbers",
    ex_max_menu: "Maximum of N numbers (For + If)",
    ex_max_lbl: "Maximum of N numbers",
    ex_array_avg_menu: "Grade Average with 1D Array",
    ex_array_avg_lbl: "Grade Average (1D Array)",
    ex_matrix_menu: "2D Matrix (3×3 Diagonal)",
    ex_matrix_lbl: "2D Matrix (3×3 Diagonal)",
    ex_turtle_menu: "Star with Turtle Graphics",
    ex_turtle_lbl: "Turtle Star",
    menu_save: "Save (Ctrl+S)",
    menu_save_as: "Save As…",
    menu_export_svg: "Export SVG Image…",
    menu_export_html: "Export Printable Sheet (.html / PDF / PNG)…",
    menu_exit: "Exit",

    menu_edit: "Edit",
    menu_undo: "Undo (Ctrl+Z)",
    menu_redo: "Redo (Ctrl+Y)",
    menu_cut: "Cut (Ctrl+X)",
    menu_copy: "Copy (Ctrl+C)",
    menu_delete: "Delete (Del)",

    menu_program: "Program",
    menu_run: "Run (F5)",
    menu_step: "Next Step (F10)",
    menu_pause: "Pause",
    menu_stop: "Stop",
    menu_speed: "Execution Speed",
    menu_clear_breakpoints: "Remove All Breakpoints",
    menu_new_func: "New Function…",
    menu_manage_funcs: "User Functions Manager…",
    menu_program_info: "Program Properties… (F4)",
    menu_grader: "Automated Tests (Auto-Grader)…",

    menu_appearance: "Appearance",
    menu_zoom_in: "Zoom In (Ctrl++)",
    menu_zoom_out: "Zoom Out (Ctrl+-)",
    menu_zoom_reset: "Reset Zoom (100%)",
    menu_show_minimap: "Show Minimap",
    menu_choose_theme: "Choose Color Scheme… (127+ themes)",
    menu_edit_theme: "Edit Current Color Scheme…",
    menu_import_schemes: "Import Schemes (.zip / .fclr)…",
    menu_language: "Language (IT / EN)",

    menu_tools: "Tools",
    menu_layout: "Window Layout",
    layout_diagram_only: "Flowchart Only",
    layout_vars_console: "Variables & Console (Classic)",
    layout_code_console: "Source Code & Console",
    layout_turtle_console: "Turtle Graphics & Console",
    win_variables: "Variables Watch Window",
    win_console: "Execution Console Window",
    win_code: "Source Code Viewer",
    win_turtle: "Turtle Graphics Window",
    exam_mode_checkbox: "Exam Mode (locks Code / C++ / AI)",
    exam_mode_locked_hover: "Launched with --exam: restart normally to disable.",
    menu_tools_export_svg: "Export Vector Image (.svg)…",

    menu_help: "Help",
    menu_quick_guide: "Quick Guide & Shortcuts",
    menu_check_updates: "Check for Updates…",
    menu_about: "About FlowgoCraft",
    menu_mcp_ai: "AI Integration (MCP Server)…",
    menu_updates_btn: "Updates",

    tb_open: "Open flowchart (Ctrl+O)",
    tb_save: "Save flowchart (Ctrl+S)",
    tb_run: "Run (F5)",
    tb_step: "Next step (F10)",
    tb_pause: "Pause",
    tb_stop: "Stop execution",
    tb_funcs: "Manage user functions",
    tb_zoom_in: "Zoom in",
    tb_zoom_out: "Zoom out",
    tb_minimap: "Toggle minimap overlay",
    tb_vars_console: "Variables + Console panel",
    tb_code: "Source Code panel",
    tb_turtle: "Turtle Graphics panel",
    tb_palette: "Choose color scheme (127+ themes)",
    exam_badge: "EXAM MODE",
    lang_badge_tooltip: "Switch interface language (Italian / English)",

    tab_variables: "Variables",
    tab_trace: "Trace",
    tab_code: "Code",
    tab_turtle: "Turtle",
    close_panel_tooltip: "Close panel",

    vars_empty_hint: "Start execution (Run or Step F10) to inspect variables in memory.",
    vars_none_declared: "No variables declared.",
    call_stack_active_badge: "ACTIVE",
    call_stack_no_locals: "(no locals)",

    trace_title: "Trace Table",
    trace_export_csv: "Export CSV…",
    trace_empty_run_hint: "Start execution (F5 or Step F10) to build the Trace Table.",
    trace_no_steps_yet: "No steps recorded yet.",
    trace_col_stmt: "Statement",
    trace_col_output: "Output",

    code_line_nums_tip: "Toggle line numbers",
    code_colors: "Colors",
    code_colors_tip: "Highlight blocks using flowchart palette colors",
    code_spaced: "Spaced",
    code_spaced_tip: "Extra line spacing",

    turtle_title: "Turtle Graphics",
    turtle_empty_hint: "Run a program containing Turtle commands",

    console_title: "Console",
    console_bubbles: "Bubbles",
    console_text: "Text",
    console_start_hint: "Press ▶ Run (F5) or ⏭ Step (F10) to start the flowchart.",
    console_no_output: "No output produced yet.",
    console_err_prefix: "ERROR: ",
    console_idle_hint: "Input becomes available when execution hits an Input block",
    console_send_tip: "Submit value (Enter)",

    insert_title: "Add Statement",
    insert_sec_io: "Input / Output",
    insert_sec_vars: "Variables",
    insert_sec_ctrl: "Control & Loops",
    insert_sec_more: "Functions & More",
    shape_input: "Input",
    shape_output: "Output",
    shape_declare: "Declare",
    shape_assign: "Assign",
    shape_if_popup: "If",
    shape_while_popup: "While",
    shape_for_popup: "For",
    shape_do_popup: "Do",
    shape_call: "Call",
    shape_comment: "Comment",
    shape_breakpoint: "Breakpoint",
    shape_turtle_fwd: "Turtle: Forward",
    shape_turtle_turn: "Turtle: Turn",
    shape_turtle_home: "Turtle: Home",

    ctx_title: "Actions",
    ctx_edit_props: "Edit properties…",
    ctx_zoom_in: "Zoom in",
    ctx_zoom_out: "Zoom out",
    ctx_color_schemes: "Color schemes…",
    ctx_export_svg: "Export SVG image…",

    ed_declare_title: "Declare Properties",
    ed_declare_help:
        "A Declare statement creates variables and arrays used to store data during execution.",
    ed_assign_title: "Assign Properties",
    ed_assign_help: "Evaluates an expression and stores the result in the target variable.",
    ed_input_title: "Input Properties",
    ed_input_help: "Reads a value from the keyboard (Console) and stores it into the variable.",
    ed_output_title: "Output Properties",
    ed_output_help:
        "Evaluates an expression and prints the result in the Console. Wrap text in quotes and concatenate with &.",
    ed_if_title: "If Condition Properties",
    ed_if_lbl: "If",
    ed_if_help: "Evaluates a boolean expression and follows either the True or False branch.",
    ed_while_title: "While Loop Properties",
    ed_while_lbl: "While",
    ed_while_help:
        "Repeats the inner block while the boolean condition evaluates to true (pre-test loop).",
    ed_do_title: "Do Loop Properties",
    ed_do_lbl: "Do",
    ed_do_help:
        "Executes the block at least once and repeats while the condition is true (post-test loop).",
    ed_for_title: "For Loop Properties",
    ed_for_lbl: "For",
    ed_for_help:
        "Iterates an integer variable from a start value to an end value with a configurable step.",
    ed_call_title: "Function Call Properties",
    ed_call_help: "Transfers control to a user-defined function or procedure.",
    ed_comment_title: "Comment Properties",
    ed_comment_help: "Adds an explanatory note to the flowchart without affecting execution.",
    ed_break_title: "Breakpoint Properties",
    ed_break_lbl: "Stop",
    ed_break_help:
        "Pauses execution. Leave the condition empty to always break (Manual p. 59).",
    ed_tfwd_title: "Turtle Forward Properties",
    ed_tfwd_lbl: "Forward",
    ed_tfwd_help:
        "Moves the turtle forward by the given distance, with pen down (drawing) or pen up.",
    ed_tturn_title: "Turtle Turn Properties",
    ed_tturn_lbl: "Turn",
    ed_tturn_help: "Rotates the turtle right or left by the specified number of degrees.",
    ed_thome_title: "Turtle Home",

    ed_declare_names: "Variable names (comma-separated, e.g. a, b, sum):",
    ed_declare_names_hint: "e.g. n, sum",
    ed_type: "Type:",
    ed_structure: "Structure:",
    ed_scalar: "Scalar",
    ed_array_1d: "Array (1D vector)",
    ed_matrix_2d: "2D Matrix (rows × cols)",
    ed_array_size: "Array size:",
    ed_rows: "Rows:",
    ed_cols: "Cols:",
    ed_variable: "Variable:",
    ed_expression: "Expression:",
    ed_assign_hint: "e.g. sum + 1",
    ed_input_var: "Variable name to read:",
    ed_input_hint: "e.g. age or numbers[i]",
    ed_output_expr: "Expression to output:",
    ed_output_hint: "e.g. \"Hello world!\" or \"Sum: \" & sum",
    ed_output_newline: "New Line",
    ed_condition: "Conditional expression:",
    ed_condition_hint: "e.g. age >= 18 and active == true",
    ed_for_var: "Counter variable:",
    ed_for_start: "Start value:",
    ed_for_end: "End value:",
    ed_for_step: "Step:",
    ed_direction: "Direction:",
    ed_increasing: "Increasing",
    ed_decreasing: "Decreasing",
    ed_call_expr: "Call expression (e.g. Greet(name)):",
    ed_comment_text: "Comment text:",
    ed_break_cond: "Optional condition (empty = always break):",
    ed_break_hint: "e.g. i == 5",
    ed_turtle_dist: "Distance (numeric expression):",
    ed_turtle_pen_down: "Pen down (draw line)",
    ed_turtle_angle: "Angle in degrees:",
    ed_turn_right: "Right",
    ed_turn_left: "Left",

    func_mgr_title: "User Functions Manager",
    func_mgr_new_btn: "＋ New Function…",
    func_ed_props_title: "Function Properties",
    func_ed_new_title: "New Function",
    func_ed_name: "Function name:",
    func_ed_params: "Parameters:",
    func_ed_param_hint: "name",
    func_ed_array: "Array",
    func_ed_matrix: "2D Matrix",
    func_ed_returns: "Returns a value",
    func_ed_return_var: "Return variable:",
    func_ed_default_ret_var: "result",
    func_ed_invalid_name: "Enter a valid name (different from Main).",

    theme_picker_title: "Choose Color Scheme",
    theme_search_label: "Search:",
    theme_search_hint: "Filter by name, category or author…",
    theme_filter_all: "All",
    theme_filter_light: "Light",
    theme_filter_dark: "Dark",
    theme_clear_filter: "Clear filter",
    theme_editor_title: "Edit Color Scheme",
    theme_col_page: "Page Background",
    theme_col_line: "Lines / Arrows",
    theme_col_term: "Start Terminator (Main)",
    theme_col_end_fill: "End Terminator (End)",
    theme_col_end_border: "End Border",
    theme_col_end_text: "End Text",
    theme_col_declare: "Declare",
    theme_col_assign: "Assign",
    theme_col_input: "Input",
    theme_col_output: "Output",
    theme_col_decision: "Decision (If)",
    theme_col_loop: "Loops (While/For/Do)",
    theme_col_call: "Call / Turtle",
    theme_col_exec: "Executing Block",
    theme_bg_image_hdr: "Background Image (.fclr)",
    theme_bg_image_none: "(No image)",
    theme_bg_image_choose: "Choose image…",
    theme_bg_image_opacity: "Background opacity:",
    theme_block_style_hdr: "Extended Per-Block Style",
    theme_block_kind_lbl: "Block:",
    theme_gradient_enable: "Enable gradient",
    theme_gradient_angle: "Angle:",
    theme_gradient_stops: "Extra stops:",
    theme_gradient_add_stop: "＋ Stop",
    theme_block_opacity: "Block opacity:",
    theme_reset_block_style: "Reset block style",
    theme_reset_classic: "Reset to Pastel (Classic)",

    info_title: "Program Properties",
    info_name: "Program name:",
    info_authors: "Author(s):",
    info_about: "Description:",

    help_title: "Quick Guide & Shortcuts",
    help_tip1: "• Hover over an arrow: it turns orange. Click to add a statement.",
    help_tip2: "• Double-click any shape to edit its properties.",
    help_tip3: "• Right-click a shape to cut, copy, or delete it.",
    help_tip4: "• Wrap strings in double quotes (\"Hello\") and concatenate with &.",
    help_shortcuts_hdr: "Keyboard shortcuts:",
    help_sc1: "  Ctrl+N: New  ·  Ctrl+O: Open  ·  Ctrl+S: Save",
    help_sc2: "  Ctrl+Z / Ctrl+Y: Undo / Redo",
    help_sc3: "  Ctrl+X / Ctrl+C / Del: Cut / Copy / Delete block",
    help_sc4: "  F5: Run  ·  F10: Next Step  ·  F4: Program Info",
    help_sc5: "  Ctrl++ / Ctrl+- / Ctrl+0: Zoom",

    about_title: "About",
    about_desc:
        "Cross-platform flowchart editor & runner in Rust (egui/eframe), 100% compatible with Flowgorithm v3 .fprg files.",
    about_f1: "• Structured flowcharts, .fprg XML format, C++ import, and SVG export",
    about_f2: "• Integer, Real, String, Boolean types, 1D/2D Arrays, and user Functions",
    about_f3: "• Variables Watch, chat-bubble Console, multi-language Code, and Turtle Graphics",
    about_f4: "• Exam Mode (--exam) for computer labs and classroom tests",
    about_credit: "Developed by @nicsolas · Open-source under MIT license",

    mcp_title: "AI Integration (MCP Server)",
    mcp_p1:
        "This app bundles an MCP (Model Context Protocol) server over stdio launched with `--mcp`.",
    mcp_p2:
        "Students or teachers can connect it to any compatible AI assistant (Antigravity, Claude Desktop, Cursor, VS Code) to inspect, test, or convert flowcharts.",
    mcp_tools_hdr: "Exposed MCP tools:",
    mcp_t1: "• flowchart_inspect    · inspect structure and incomplete blocks (.fprg / .cpp)",
    mcp_t2: "• flowchart_run        · run the flowchart with simulated inputs and read variables",
    mcp_t3: "• flowchart_to_code    · convert to Python, C++, Java, JS, C#, Pseudocode",
    mcp_t4: "• flowchart_from_cpp   · convert C++ code into an .fprg flowchart",
    mcp_t5: "• flowchart_export_svg · export the flowchart to vector SVG",
    mcp_cfg_hdr: "JSON configuration to paste into your MCP client:",
    mcp_copy_btn: "Copy JSON Configuration",

    upd_title: "FlowgoCraft Updates",
    upd_open_github: "Open release on GitHub",
    upd_auto_check: "Automatically check for updates on startup",
    upd_check_now: "Check now",
    upd_download_install: "⬇ Download and install update",

    grader_title: "Automated Tests (Auto-Grader)",
    grader_suite_title: "Suite title:",
    grader_load_btn: "Load .fctest.json…",
    grader_save_btn: "Save suite…",
    grader_cases_hdr: "Test cases:",
    grader_add_hdr: "Add test case:",
    grader_name_hint: "Test name",
    grader_inputs_hint: "Inputs (e.g. 5, 10)",
    grader_expected_hint: "Expected output (e.g. 15)",
    grader_weight_lbl: "Weight:",
    grader_tol_lbl: "Tolerance:",
    grader_tol_hint: "e.g. 0.01",
    grader_exact_lbl: "Exact:",
    grader_exact_hint: "Optional exact output (\\n for newline)",
    grader_pattern_lbl: "Pattern:",
    grader_pattern_hint: "Optional glob/pattern (e.g. *15*)",
    grader_options_btn: "Options",
    grader_export_class_html: "Export Class HTML Report…",
    grader_export_class_html_tip:
        "Pick multiple student .fprg / .cpp files and export a printable HTML class report",
    grader_run_all: "▶ Run all tests",
    grader_cli_tip:
        "Class CLI: flowgocraft --grade suite.fctest.json submissions/*.fprg --csv grades.csv --html report.html",

    html_lang_attr: "en",
    html_print_btn: "Print / Save PDF",
    html_png_btn: "Download Diagram PNG (2x HD)",
    html_console_hdr: "Console Output",
    html_trace_hdr: "Trace Table",
    html_trace_step: "Step",

    menu_import_py: "Import Python (.py)…",
    filter_py_source: "Python Source (.py)",
    status_py_exam_disabled: "Python import is disabled in Exam Mode.",
    menu_copy_share_link: "Copy Shareable Link",
    tb_share_link: "Copy shareable link (#share=...)",
    status_share_copied: "Shareable link copied to clipboard.",
    status_share_exam_disabled: "Shareable link is disabled in Exam Mode.",
    menu_step_back: "Step Back (Shift+F10)",
    tb_step_back_disabled: "Step Back (Shift+F10 / Alt+← · no history)",
    menu_zoom_fit: "Zoom to Fit (Ctrl+0)",
    tb_zoom_fit: "Zoom to Fit (Ctrl+0)",
    menu_find_block: "Find Block… (Ctrl+F)",
    menu_rename_var: "Rename Variable… (F2)",
    find_title: "Find Block",
    find_query_hint: "Search variable, expression, comment…",
    find_no_matches: "No matching blocks.",
    rename_title: "Safe Rename Variable",
    rename_old_lbl: "Existing variable:",
    rename_new_lbl: "New name:",
    rename_btn: "Rename",
    rename_hint:
        "Replaces whole identifier tokens in the current function only, preserving strings and calls.",
    tab_problems: "Problems",
    problems_title: "Static Analysis (Problems)",
    problems_none: "No issues detected in the flowchart.",
    problems_click_hint: "Click an item to jump to that block.",
    vfiles_header: "Virtual Files",
    vfiles_empty: "No virtual files yet.",
    vfiles_add_hdr: "Add / Edit virtual file (for Open/Read):",
    vfiles_name_hint: "e.g. data.txt",
    vfiles_content_hint: "One line per value…",
    vfiles_save_btn: "Set File",
    status_vfile_saved: "Virtual file saved.",
    insert_sec_file_io: "File I/O (v3)",
    shape_file_open: "Open File",
    shape_file_read: "Read File",
    shape_file_write: "Write File",
    shape_file_close: "Close File",
    ed_open_title: "Open File Properties",
    ed_open_help: "Opens a virtual file for reading or writing (Flowgorithm v3).",
    ed_open_expr: "Filename expression (e.g. \"data.txt\"):",
    ed_open_mode: "Mode:",
    ed_open_mode_read: "Read",
    ed_open_mode_write: "Write",
    ed_read_title: "Read File Properties",
    ed_read_help:
        "Reads the next line from the open read file into the target variable. Use EOF() to check for end of file.",
    ed_write_title: "Write File Properties",
    ed_write_help: "Writes a line to the open write virtual file.",
    ed_close_title: "Close File",
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lang_toggle_and_codes() {
        assert_eq!(Lang::default(), Lang::It);
        assert_eq!(Lang::It.code(), "IT");
        assert_eq!(Lang::En.code(), "EN");
        assert_eq!(Lang::It.toggle(), Lang::En);
        assert_eq!(Lang::En.toggle(), Lang::It);
        assert!(!Lang::It.is_en());
        assert!(Lang::En.is_en());
    }

    #[test]
    fn translations_non_empty_and_localized() {
        let it = Lang::It.tr();
        let en = Lang::En.tr();
        assert!(!it.menu_edit.is_empty());
        assert!(!en.menu_edit.is_empty());
        assert_ne!(it.menu_edit, en.menu_edit);
        assert_ne!(it.exam_badge, en.exam_badge);
        assert_ne!(it.grader_run_all, en.grader_run_all);
        assert_eq!(Lang::It.var_type(VarType::Integer), "Intero");
        assert_eq!(Lang::En.var_type(VarType::Integer), "Integer");
        assert_eq!(Lang::It.speed(ExecutionSpeed::Fast), "Veloce");
        assert_eq!(Lang::En.speed(ExecutionSpeed::Fast), "Fast");
    }

    #[test]
    fn formatters_produce_expected_languages() {
        assert!(Lang::It.fmt_stmt_count(3).contains("istruzioni"));
        assert_eq!(Lang::En.fmt_stmt_count(1), "1 statement");
        assert_eq!(Lang::En.fmt_stmt_count(4), "4 statements");
        assert_eq!(Lang::It.fmt_theme_count(5, 129, true), "5 / 129 schemi");
        assert_eq!(Lang::En.fmt_theme_count(5, 129, true), "5 / 129 schemes");
        assert_eq!(Lang::En.fmt_theme_count(129, 129, false), "129 schemes");
        assert_eq!(Lang::from_ui_lang(UiLang::En), Lang::En);
        assert_eq!(Lang::from_ui_lang(UiLang::It), Lang::It);
        assert_eq!(Lang::En.to_ui_lang(), UiLang::En);
        assert_eq!(Lang::It.to_ui_lang(), UiLang::It);
        assert_eq!(Lang::En.fmt_call_stack_header(1), "Call Stack (1 frame)");
        assert_eq!(Lang::En.fmt_call_stack_header(3), "Call Stack (3 frames)");
        assert!(Lang::It.fmt_call_stack_header(2).contains("2"));
        assert!(Lang::En
            .fmt_grader_weighted_outcome(2, 3, 4.5, 6.0, 75.0)
            .contains("4.50/6 pts (75.0%)"));
        assert_eq!(Lang::En.block_style_label(BlockStyleKind::End), "End");
        assert_eq!(Lang::It.block_style_label(BlockStyleKind::End), "Fine");
    }
}
