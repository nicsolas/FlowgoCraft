mod dialogs;
mod export;
mod grader_ui;
pub mod i18n;
mod mobile;
mod panels;
mod theme_ui;
mod toolbar;

use crate::analyzer::{analyze_program, DiagSeverity, Diagnostic};
use crate::canvas::{
    apply_block_move, compute_zoom_to_fit, draw_minimap, render_flowchart_with_overlays,
    CanvasAction, CanvasDragState, CanvasOverlayOptions,
};
use crate::codegen::CodeLang;
use crate::cpp_import::import_cpp;
use crate::eval::{Interpreter, StepResult};
use crate::grader::{SuiteReport, TestSuite};
#[cfg(target_arch = "wasm32")]
use crate::model::decode_text_lossy;
#[cfg(not(target_arch = "wasm32"))]
use crate::model::read_text_lossy;
use crate::model::{InsertLocation, Parameter, Program, Statement, StmtKind, VarType};
use crate::py_import::import_python;
use crate::settings::{AppSettings, CustomPaletteColors, UiLang};
use crate::share::build_share_url;
use crate::theme::{load_all_palettes, BlockStyleKind, Palette};
use crate::ui::i18n::Lang;
#[cfg(not(target_arch = "wasm32"))]
use crate::ui::mobile::MobileFileModal;
use crate::ui::mobile::{
    apply_mobile_touch_style, is_mobile_layout, MobileTab, MobileToolsSubtab, MobileVarsSubtab,
};
use crate::ui::theme_ui::ThemeBrightnessFilter;
#[cfg(all(
    not(target_arch = "wasm32"),
    not(target_os = "android"),
    not(target_os = "ios")
))]
use crate::updater::{self, ReleaseInfo};
use crate::CURRENT_VERSION;
use eframe::egui::{self, Pos2, Rect, Vec2};
use std::collections::{BTreeMap, HashMap, HashSet};
#[cfg(not(target_arch = "wasm32"))]
use std::fs;
#[cfg(not(target_arch = "wasm32"))]
use std::path::Path;
use std::path::PathBuf;
#[cfg(all(
    not(target_arch = "wasm32"),
    not(target_os = "android"),
    not(target_os = "ios")
))]
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

#[cfg(all(
    not(target_arch = "wasm32"),
    not(target_os = "android"),
    not(target_os = "ios")
))]
const APP_ICON_RGBA: &[u8] = include_bytes!("../../packaging/icon_64.rgba");

#[cfg(all(
    not(target_arch = "wasm32"),
    not(target_os = "android"),
    not(target_os = "ios")
))]
enum UpdateMsg {
    Checked(Result<Option<ReleaseInfo>, String>),
    Installed(Result<(), String>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ExecutionSpeed {
    Instant,
    Fast,
    #[default]
    Normal,
    Slow,
}

impl ExecutionSpeed {
    fn delay_ms(self) -> u64 {
        match self {
            Self::Instant => 0,
            Self::Fast => 140,
            Self::Normal => 420,
            Self::Slow => 850,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RightPanelTab {
    Variables,
    Trace,
    Code,
    Turtle,
    Problems,
}

#[derive(Clone, Debug)]
pub(crate) struct InsertPopup {
    pub(crate) loc: InsertLocation,
    pub(crate) pos: Pos2,
}

#[derive(Clone, Debug)]
pub(crate) struct ContextMenu {
    pub(crate) stmt_id: Option<usize>,
    pub(crate) pos: Pos2,
}

#[derive(Clone, Debug)]
pub(crate) struct StmtEditor {
    pub(crate) stmt_id: usize,
    pub(crate) kind: StmtKind,
    pub(crate) names_text: String,
    pub(crate) error: Option<String>,
}

#[derive(Clone, Debug)]
pub(crate) struct FunctionEditor {
    pub(crate) editing_idx: Option<usize>,
    pub(crate) name: String,
    pub(crate) params: Vec<Parameter>,
    pub(crate) has_return: bool,
    pub(crate) return_type: VarType,
    pub(crate) return_var: String,
    pub(crate) new_param_name: String,
    pub(crate) new_param_type: VarType,
    pub(crate) new_param_array: bool,
    pub(crate) new_param_matrix: bool,
    pub(crate) error: Option<String>,
}

fn window_title(lang: Lang, exam_mode: bool) -> String {
    if exam_mode {
        format!(
            "FlowgoCraft v{CURRENT_VERSION} — [{}]",
            lang.tr().exam_badge
        )
    } else {
        format!("FlowgoCraft v{CURRENT_VERSION}")
    }
}

#[cfg(all(
    not(target_arch = "wasm32"),
    not(target_os = "android"),
    not(target_os = "ios")
))]
#[allow(dead_code)]
pub fn run(initial_file: Option<PathBuf>, exam_mode: bool) -> eframe::Result<()> {
    run_with_lang(initial_file, exam_mode, None)
}

#[cfg(all(
    not(target_arch = "wasm32"),
    not(target_os = "android"),
    not(target_os = "ios")
))]
pub fn run_with_lang(
    initial_file: Option<PathBuf>,
    exam_mode: bool,
    lang_override: Option<UiLang>,
) -> eframe::Result<()> {
    let icon = egui::IconData {
        rgba: APP_ICON_RGBA.to_vec(),
        width: 64,
        height: 64,
    };
    let initial_lang = Lang::from_ui_lang(lang_override.unwrap_or_else(AppSettings::load_language));
    let title = window_title(initial_lang, exam_mode);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(title)
            .with_app_id("flowgocraft")
            .with_icon(std::sync::Arc::new(icon))
            .with_inner_size([1380.0, 860.0])
            .with_min_inner_size([920.0, 600.0]),
        ..Default::default()
    };
    eframe::run_native(
        "FlowgoCraft",
        options,
        Box::new(move |cc| {
            Ok(Box::new(FlowApp::new(
                cc,
                initial_file,
                exam_mode,
                lang_override,
            )))
        }),
    )
}

#[cfg(target_os = "android")]
pub fn run_android(app: android_activity::AndroidApp) -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        android_app: Some(app),
        ..Default::default()
    };
    eframe::run_native(
        "FlowgoCraft",
        options,
        Box::new(move |cc| Ok(Box::new(FlowApp::new(cc, None, false, None)))),
    )
}

#[cfg(target_os = "ios")]
pub fn run_ios() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Wgpu,
        ..Default::default()
    };
    eframe::run_native(
        "FlowgoCraft",
        options,
        Box::new(move |cc| Ok(Box::new(FlowApp::new(cc, None, false, None)))),
    )
}

pub struct FlowApp {
    pub(crate) program: Program,
    pub(crate) undo_stack: Vec<Program>,
    pub(crate) redo_stack: Vec<Program>,
    pub(crate) clipboard: Option<Statement>,
    pub(crate) current_func: usize,
    pub(crate) selected_stmt: Option<usize>,
    pub(crate) zoom: f32,
    pub(crate) drag_state: CanvasDragState,
    pub(crate) show_minimap: bool,
    pub(crate) canvas_pending_scroll: Option<Vec2>,
    pub(crate) last_canvas_viewport: Vec2,
    pub(crate) collapsed_blocks: HashSet<usize>,
    pub(crate) diagnostics: Vec<Diagnostic>,

    // File virtuali precaricati per File I/O (Open/Read)
    pub(crate) virtual_files_preload: BTreeMap<String, String>,
    pub(crate) vfile_new_name: String,
    pub(crate) vfile_new_content: String,

    // Trova blocco (Ctrl+F) e Rinomina variabile (F2)
    pub(crate) show_find_dialog: bool,
    pub(crate) find_query: String,
    pub(crate) show_rename_dialog: bool,
    pub(crate) rename_old: String,
    pub(crate) rename_new: String,
    pub(crate) rename_error: Option<String>,

    // Lingua interfaccia utente (IT / EN)
    pub lang: Lang,

    // Modalità Verifica (blocca Codifica, importazione C++ e AI/MCP)
    pub(crate) exam_mode: bool,
    pub(crate) exam_locked: bool,

    // Esecuzione
    pub(crate) interp: Option<Interpreter>,
    pub(crate) running_auto: bool,
    pub(crate) paused: bool,
    pub(crate) speed: ExecutionSpeed,
    pub(crate) console_input: String,
    pub(crate) console_input_error: Option<String>,
    pub(crate) console_focus_needed: bool,
    pub(crate) chat_mode: bool,

    // Pannelli
    pub(crate) show_right_panel: bool,
    pub(crate) show_variables: bool,
    pub(crate) show_console: bool,
    pub(crate) show_code: bool,
    pub(crate) show_turtle: bool,
    pub(crate) right_layout: RightPanelTab,

    // Codifica
    pub(crate) code_lang: CodeLang,
    pub(crate) code_line_numbers: bool,
    pub(crate) code_colored: bool,
    pub(crate) code_spaced: bool,

    // Temi
    pub(crate) palettes: Vec<Palette>,
    pub(crate) palette: Palette,
    pub(crate) palette_customized: bool,
    pub(crate) show_theme_picker: bool,
    pub(crate) theme_search: String,
    pub(crate) theme_brightness: ThemeBrightnessFilter,
    pub(crate) show_theme_editor: bool,
    pub(crate) theme_editor_block_kind: BlockStyleKind,

    // Popup e modali
    pub(crate) insert_popup: Option<InsertPopup>,
    pub(crate) context_menu: Option<ContextMenu>,
    pub(crate) stmt_editor: Option<StmtEditor>,
    pub(crate) show_func_manager: bool,
    pub(crate) func_editor: Option<FunctionEditor>,
    pub(crate) show_program_info: bool,
    pub(crate) show_about: bool,
    pub(crate) show_help: bool,
    #[cfg(all(
        not(target_arch = "wasm32"),
        not(target_os = "android"),
        not(target_os = "ios")
    ))]
    pub(crate) show_mcp_info: bool,
    #[cfg(all(
        not(target_arch = "wasm32"),
        not(target_os = "android"),
        not(target_os = "ios")
    ))]
    pub(crate) show_update_modal: bool,
    pub(crate) show_grader: bool,

    // Stato interfaccia mobile / Android
    pub(crate) mobile_tab: MobileTab,
    pub(crate) mobile_vars_subtab: MobileVarsSubtab,
    pub(crate) mobile_tools_subtab: MobileToolsSubtab,
    pub(crate) show_mobile_menu: bool,
    pub(crate) mobile_was_waiting_input: bool,
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) mobile_file_modal: Option<MobileFileModal>,
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) mobile_save_name: String,

    // Auto-Grader / Test automatici
    pub(crate) grader_suite: TestSuite,
    pub(crate) grader_report: Option<SuiteReport>,
    pub(crate) grader_new_name: String,
    pub(crate) grader_new_inputs: String,
    pub(crate) grader_new_expected: String,
    pub(crate) grader_new_weight: String,
    pub(crate) grader_new_tolerance: String,
    pub(crate) grader_new_exact: String,
    pub(crate) grader_new_pattern: String,
    pub(crate) grader_editing_opts: Option<usize>,
    pub(crate) grader_edit_tol: String,
    pub(crate) grader_edit_pattern: String,
    pub(crate) grader_edit_exact: String,

    // Auto-updater GitHub
    pub(crate) auto_check_updates: bool,
    #[cfg(all(
        not(target_arch = "wasm32"),
        not(target_os = "android"),
        not(target_os = "ios")
    ))]
    update_rx: Option<Receiver<UpdateMsg>>,
    #[cfg(all(
        not(target_arch = "wasm32"),
        not(target_os = "android"),
        not(target_os = "ios")
    ))]
    pub(crate) available_update: Option<ReleaseInfo>,
    #[cfg(all(
        not(target_arch = "wasm32"),
        not(target_os = "android"),
        not(target_os = "ios")
    ))]
    pub(crate) update_status: String,
    #[cfg(all(
        not(target_arch = "wasm32"),
        not(target_os = "android"),
        not(target_os = "ios")
    ))]
    pub(crate) update_busy: bool,

    // Documento e stato
    pub(crate) file_path: Option<PathBuf>,
    pub(crate) dirty: bool,
    pub(crate) status: String,
}

impl FlowApp {
    #[cfg(target_arch = "wasm32")]
    pub fn new_web(
        cc: &eframe::CreationContext<'_>,
        exam_mode: bool,
        lang_override: Option<UiLang>,
        shared_program: Option<Result<Program, String>>,
    ) -> Self {
        let mut app = Self::new(cc, None, exam_mode, lang_override);
        if let Some(res) = shared_program {
            match res {
                Ok(prog) => {
                    let name = prog.metadata.name.clone();
                    app.program = prog;
                    app.undo_stack.clear();
                    app.redo_stack.clear();
                    app.current_func = 0;
                    app.selected_stmt = None;
                    app.collapsed_blocks.clear();
                    app.drag_state.clear();
                    app.file_path = None;
                    app.dirty = false;
                    app.refresh_diagnostics();
                    app.status = app.lang.fmt_share_loaded(&name);
                }
                Err(e) => {
                    app.status = app.lang.fmt_share_decode_error(&e);
                }
            }
        }
        crate::web_io::set_document_title(&window_title(app.lang, app.exam_mode));
        app
    }

    fn new(
        cc: &eframe::CreationContext<'_>,
        initial_file: Option<PathBuf>,
        exam_mode: bool,
        lang_override: Option<UiLang>,
    ) -> Self {
        let lang = Lang::from_ui_lang(lang_override.unwrap_or_else(AppSettings::load_language));
        let t = lang.tr();
        let saved = AppSettings::load();
        let palettes = load_all_palettes();
        let mut palette = palettes
            .iter()
            .find(|p| p.name.eq_ignore_ascii_case(&saved.theme_name))
            .cloned()
            .unwrap_or_else(|| palettes.first().cloned().unwrap_or_else(Palette::classic));
        let palette_customized = if let Some(custom) = &saved.custom_colors {
            custom.apply_to(&mut palette);
            true
        } else {
            false
        };
        let speed = match saved.speed_idx {
            0 => ExecutionSpeed::Instant,
            1 => ExecutionSpeed::Fast,
            3 => ExecutionSpeed::Slow,
            _ => ExecutionSpeed::Normal,
        };
        let right_layout = if exam_mode && saved.right_tab_idx == 1 {
            RightPanelTab::Variables
        } else {
            match saved.right_tab_idx {
                1 => RightPanelTab::Code,
                2 => RightPanelTab::Turtle,
                3 => RightPanelTab::Trace,
                4 => RightPanelTab::Problems,
                _ => RightPanelTab::Variables,
            }
        };

        let mut app = Self {
            program: Program::new(),
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            clipboard: None,
            current_func: 0,
            selected_stmt: None,
            zoom: saved.zoom,
            drag_state: CanvasDragState::default(),
            show_minimap: false,
            canvas_pending_scroll: None,
            last_canvas_viewport: Vec2::new(760.0, 620.0),
            collapsed_blocks: HashSet::new(),
            diagnostics: Vec::new(),
            virtual_files_preload: BTreeMap::new(),
            vfile_new_name: String::new(),
            vfile_new_content: String::new(),
            show_find_dialog: false,
            find_query: String::new(),
            show_rename_dialog: false,
            rename_old: String::new(),
            rename_new: String::new(),
            rename_error: None,
            lang,
            exam_mode,
            exam_locked: exam_mode,
            interp: None,
            running_auto: false,
            paused: false,
            speed,
            console_input: String::new(),
            console_input_error: None,
            console_focus_needed: false,
            chat_mode: saved.chat_mode,
            show_right_panel: saved.show_right_panel,
            show_variables: true,
            show_console: saved.show_console,
            show_code: right_layout == RightPanelTab::Code,
            show_turtle: right_layout == RightPanelTab::Turtle,
            right_layout,
            code_lang: saved.code_lang,
            code_line_numbers: saved.code_line_numbers,
            code_colored: saved.code_colored,
            code_spaced: saved.code_spaced,
            palettes,
            palette,
            palette_customized,
            show_theme_picker: false,
            theme_search: String::new(),
            theme_brightness: ThemeBrightnessFilter::All,
            show_theme_editor: false,
            theme_editor_block_kind: BlockStyleKind::Start,
            insert_popup: None,
            context_menu: None,
            stmt_editor: None,
            show_func_manager: false,
            func_editor: None,
            show_program_info: false,
            show_about: false,
            show_help: false,
            #[cfg(all(
                not(target_arch = "wasm32"),
                not(target_os = "android"),
                not(target_os = "ios")
            ))]
            show_mcp_info: false,
            #[cfg(all(
                not(target_arch = "wasm32"),
                not(target_os = "android"),
                not(target_os = "ios")
            ))]
            show_update_modal: false,
            show_grader: false,
            mobile_tab: MobileTab::Flow,
            mobile_vars_subtab: MobileVarsSubtab::Variables,
            mobile_tools_subtab: MobileToolsSubtab::Turtle,
            show_mobile_menu: false,
            mobile_was_waiting_input: false,
            #[cfg(not(target_arch = "wasm32"))]
            mobile_file_modal: None,
            #[cfg(not(target_arch = "wasm32"))]
            mobile_save_name: String::new(),
            grader_suite: TestSuite::empty(),
            grader_report: None,
            grader_new_name: String::new(),
            grader_new_inputs: String::new(),
            grader_new_expected: String::new(),
            grader_new_weight: "1".into(),
            grader_new_tolerance: String::new(),
            grader_new_exact: String::new(),
            grader_new_pattern: String::new(),
            grader_editing_opts: None,
            grader_edit_tol: String::new(),
            grader_edit_pattern: String::new(),
            grader_edit_exact: String::new(),
            auto_check_updates: saved.auto_check_updates,
            #[cfg(all(
                not(target_arch = "wasm32"),
                not(target_os = "android"),
                not(target_os = "ios")
            ))]
            update_rx: None,
            #[cfg(all(
                not(target_arch = "wasm32"),
                not(target_os = "android"),
                not(target_os = "ios")
            ))]
            available_update: None,
            #[cfg(all(
                not(target_arch = "wasm32"),
                not(target_os = "android"),
                not(target_os = "ios")
            ))]
            update_status: lang.fmt_current_version(CURRENT_VERSION),
            #[cfg(all(
                not(target_arch = "wasm32"),
                not(target_os = "android"),
                not(target_os = "ios")
            ))]
            update_busy: false,
            file_path: None,
            dirty: false,
            status: if exam_mode {
                t.status_exam_active.into()
            } else {
                t.status_ready.into()
            },
        };
        app.apply_egui_visuals(&cc.egui_ctx);
        #[cfg(not(target_arch = "wasm32"))]
        {
            if let Some(path) = initial_file {
                if let Err(e) = app.open_path(&path) {
                    app.status = app.lang.fmt_cannot_open_file(&e);
                }
            } else if !exam_mode {
                if let Some(restored) = AppSettings::load_autosave() {
                    let has_stmts =
                        restored.functions.len() > 1 || restored.count_statements(0) > 0;
                    if has_stmts {
                        app.program = restored;
                        if let Some(last) = saved.last_file.map(PathBuf::from) {
                            if last.exists() {
                                app.file_path = Some(last);
                            }
                        }
                        app.status = app.lang.tr().status_session_restored.into();
                    }
                } else if let Some(last) = saved.last_file.map(PathBuf::from) {
                    if last.exists() {
                        let _ = app.open_path(&last);
                    }
                }
            }
            // Controllo silenzioso aggiornamenti in background all'avvio (disattivato in Modalità Verifica e su Mobile)
            #[cfg(not(any(target_os = "android", target_os = "ios")))]
            if !exam_mode && app.auto_check_updates {
                app.start_update_check(false);
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _ = initial_file;
            if !exam_mode {
                if let Some(restored) = AppSettings::load_autosave() {
                    let has_stmts =
                        restored.functions.len() > 1 || restored.count_statements(0) > 0;
                    if has_stmts {
                        app.program = restored;
                        app.status = app.lang.tr().status_session_restored.into();
                    }
                }
            }
        }
        app.refresh_diagnostics();
        app
    }

    pub(crate) fn refresh_diagnostics(&mut self) {
        self.diagnostics = analyze_program(&self.program);
    }

    pub(crate) fn copy_shareable_link(&mut self, ctx: &egui::Context) {
        let t = self.lang.tr();
        if self.exam_mode {
            self.status = t.status_share_exam_disabled.into();
            return;
        }
        match build_share_url(&self.program, false, Some(self.lang.to_ui_lang().code())) {
            Ok(url) => {
                ctx.copy_text(url);
                self.status = t.status_share_copied.into();
            }
            Err(e) => {
                self.status = self.lang.fmt_share_error(&e);
            }
        }
    }

    pub(crate) fn zoom_to_fit(&mut self) {
        if let Some(func) = self.program.functions.get(self.current_func) {
            self.zoom =
                compute_zoom_to_fit(func, self.last_canvas_viewport, &self.collapsed_blocks);
            self.canvas_pending_scroll = Some(Vec2::ZERO);
            self.save_settings();
        }
    }

    pub(crate) fn jump_to_block(&mut self, func_name: &str, stmt_id: Option<usize>) {
        if let Some(idx) = self
            .program
            .functions
            .iter()
            .position(|f| f.name.eq_ignore_ascii_case(func_name))
        {
            if idx != self.current_func {
                self.current_func = idx;
                self.drag_state.clear();
            }
            self.collapsed_blocks.clear();
            self.selected_stmt = stmt_id;
            self.mobile_tab = MobileTab::Flow;
        }
    }

    pub(crate) fn open_rename_dialog(&mut self) {
        self.rename_error = None;
        if let Some(sel_id) = self.selected_stmt {
            if let Some(stmt) = self.program.find_stmt(self.current_func, sel_id) {
                let candidate = match &stmt.kind {
                    StmtKind::Declare { names, .. } => names.first().cloned(),
                    StmtKind::Assign { variable, .. }
                    | StmtKind::Input { variable }
                    | StmtKind::Read { variable }
                    | StmtKind::For { variable, .. } => {
                        let base = variable.split('[').next().unwrap_or("").trim();
                        if base.is_empty() {
                            None
                        } else {
                            Some(base.to_string())
                        }
                    }
                    _ => None,
                };
                if let Some(name) = candidate {
                    self.rename_old = name;
                }
            }
        }
        self.rename_new.clear();
        self.show_rename_dialog = true;
    }

    pub(crate) fn set_lang(&mut self, ctx: &egui::Context, new_lang: Lang) {
        if self.lang == new_lang {
            return;
        }
        self.lang = new_lang;
        self.status = new_lang.tr().status_lang_switched.into();
        #[cfg(all(
            not(target_arch = "wasm32"),
            not(target_os = "android"),
            not(target_os = "ios")
        ))]
        if !self.update_busy {
            if let Some(info) = &self.available_update {
                self.update_status =
                    new_lang.fmt_update_available_modal(&info.version, CURRENT_VERSION);
            } else {
                self.update_status = new_lang.fmt_current_version(CURRENT_VERSION);
            }
        }
        let title = window_title(new_lang, self.exam_mode);
        #[cfg(not(target_arch = "wasm32"))]
        ctx.send_viewport_cmd(egui::ViewportCommand::Title(title));
        #[cfg(target_arch = "wasm32")]
        {
            let _ = ctx;
            crate::web_io::set_document_title(&title);
        }
        self.save_settings();
    }

    pub(crate) fn save_settings(&self) {
        let speed_idx = match self.speed {
            ExecutionSpeed::Instant => 0,
            ExecutionSpeed::Fast => 1,
            ExecutionSpeed::Normal => 2,
            ExecutionSpeed::Slow => 3,
        };
        let right_tab_idx = match self.right_layout {
            RightPanelTab::Variables => 0,
            RightPanelTab::Code => 1,
            RightPanelTab::Turtle => 2,
            RightPanelTab::Trace => 3,
            RightPanelTab::Problems => 4,
        };
        let custom_colors = self.palette_customized.then(|| {
            let mut custom = CustomPaletteColors::from_palette(&self.palette);
            if self.palette.bg_image_path.is_none() {
                custom.clear_bg_image();
            }
            custom
        });
        let settings = AppSettings {
            theme_name: self.palette.name.clone(),
            custom_colors,
            zoom: self.zoom,
            speed_idx,
            chat_mode: self.chat_mode,
            show_right_panel: self.show_right_panel,
            show_console: self.show_console,
            right_tab_idx,
            code_lang: self.code_lang,
            code_line_numbers: self.code_line_numbers,
            code_colored: self.code_colored,
            code_spaced: self.code_spaced,
            auto_check_updates: self.auto_check_updates,
            last_file: self.file_path.as_ref().map(|p| p.display().to_string()),
        };
        settings.save_with_language(self.lang.to_ui_lang());
    }

    pub(crate) fn set_exam_mode(&mut self, ctx: &egui::Context, enabled: bool) {
        let t = self.lang.tr();
        if self.exam_locked && !enabled {
            self.status = t.status_exam_locked.into();
            return;
        }
        self.exam_mode = enabled;
        if enabled {
            self.show_code = false;
            #[cfg(all(
                not(target_arch = "wasm32"),
                not(target_os = "android"),
                not(target_os = "ios")
            ))]
            {
                self.show_mcp_info = false;
            }
            if self.right_layout == RightPanelTab::Code {
                self.right_layout = RightPanelTab::Variables;
            }
            if self.mobile_tab == MobileTab::Code {
                self.mobile_tab = MobileTab::Flow;
            }
            self.status = t.status_exam_enabled.into();
        } else {
            self.status = t.status_exam_disabled.into();
        }
        let title = window_title(self.lang, self.exam_mode);
        #[cfg(not(target_arch = "wasm32"))]
        ctx.send_viewport_cmd(egui::ViewportCommand::Title(title));
        #[cfg(target_arch = "wasm32")]
        {
            let _ = ctx;
            crate::web_io::set_document_title(&title);
        }
    }

    pub(crate) fn load_example(&mut self, program: Program, label: &str, open_turtle: bool) {
        self.program = program;
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.current_func = 0;
        self.selected_stmt = None;
        self.drag_state.clear();
        self.stop_execution();
        if open_turtle {
            self.show_right_panel = true;
            self.show_turtle = true;
            self.right_layout = RightPanelTab::Turtle;
        }
        self.file_path = None;
        self.dirty = false;
        self.collapsed_blocks.clear();
        self.refresh_diagnostics();
        self.status = self.lang.fmt_example_loaded(label);
    }

    #[cfg(all(
        not(target_arch = "wasm32"),
        not(target_os = "android"),
        not(target_os = "ios")
    ))]
    pub(crate) fn start_update_check(&mut self, open_modal: bool) {
        if open_modal {
            self.show_update_modal = true;
        }
        if self.update_busy {
            return;
        }
        self.update_busy = true;
        self.update_status = self.lang.tr().update_checking.into();
        let (tx, rx) = mpsc::channel();
        self.update_rx = Some(rx);
        std::thread::spawn(move || {
            let _ = tx.send(UpdateMsg::Checked(updater::check_for_update()));
        });
    }

    #[cfg(all(
        not(target_arch = "wasm32"),
        not(target_os = "android"),
        not(target_os = "ios")
    ))]
    pub(crate) fn start_update_install(&mut self) {
        let Some(info) = self.available_update.clone() else {
            return;
        };
        if self.update_busy {
            return;
        }
        self.update_busy = true;
        self.update_status = self.lang.fmt_update_downloading(&info.version);
        let (tx, rx) = mpsc::channel();
        self.update_rx = Some(rx);
        std::thread::spawn(move || {
            let _ = tx.send(UpdateMsg::Installed(updater::download_and_install(&info)));
        });
    }

    #[cfg(all(
        not(target_arch = "wasm32"),
        not(target_os = "android"),
        not(target_os = "ios")
    ))]
    fn poll_updater(&mut self, ctx: &egui::Context) {
        let Some(rx) = &self.update_rx else {
            return;
        };
        let lang = self.lang;
        match rx.try_recv() {
            Ok(UpdateMsg::Checked(res)) => {
                self.update_busy = false;
                self.update_rx = None;
                match res {
                    Ok(Some(info)) => {
                        self.update_status =
                            lang.fmt_update_available_modal(&info.version, CURRENT_VERSION);
                        self.status = lang.fmt_update_available_status(&info.version);
                        self.available_update = Some(info);
                    }
                    Ok(None) => {
                        self.available_update = None;
                        self.update_status = lang.fmt_update_up_to_date(CURRENT_VERSION);
                    }
                    Err(e) => {
                        self.update_status = lang.fmt_update_check_failed(&e);
                    }
                }
            }
            Ok(UpdateMsg::Installed(res)) => {
                self.update_busy = false;
                self.update_rx = None;
                match res {
                    Ok(()) => {
                        self.update_status = lang.tr().update_installed_restarting.into();
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                    Err(e) => {
                        self.update_status = lang.fmt_update_install_error(&e);
                    }
                }
            }
            Err(mpsc::TryRecvError::Empty) => {
                ctx.request_repaint_after(Duration::from_millis(200));
            }
            Err(mpsc::TryRecvError::Disconnected) => {
                self.update_busy = false;
                self.update_rx = None;
            }
        }
    }

    pub(crate) fn apply_egui_visuals(&self, ctx: &egui::Context) {
        let mut style = (*ctx.style()).clone();
        style.visuals = if self.palette.is_dark() {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        if cfg!(any(target_os = "android", target_os = "ios")) {
            apply_mobile_touch_style(&mut style);
        }
        style.visuals.panel_fill = self.palette.window;
        style.visuals.window_fill = self.palette.window;
        style.visuals.override_text_color = Some(self.palette.window_text);
        style.visuals.selection.bg_fill = self.palette.selected;
        style.spacing.item_spacing = Vec2::new(6.0, 5.0);
        ctx.set_style(style);
    }

    pub(crate) fn set_palette(&mut self, ctx: &egui::Context, p: Palette) {
        self.status = self.lang.fmt_palette_selected(&p.name);
        self.palette = p;
        self.palette_customized = false;
        self.apply_egui_visuals(ctx);
        self.save_settings();
    }

    pub(crate) fn push_undo(&mut self) {
        self.undo_stack.push(self.program.clone());
        if self.undo_stack.len() > 60 {
            self.undo_stack.remove(0);
        }
        self.redo_stack.clear();
        self.dirty = true;
    }

    pub(crate) fn undo(&mut self) {
        if let Some(prev) = self.undo_stack.pop() {
            self.redo_stack.push(self.program.clone());
            self.program = prev;
            self.current_func = self
                .current_func
                .min(self.program.functions.len().saturating_sub(1));
            self.selected_stmt = None;
            self.drag_state.clear();
            self.stop_execution();
            self.refresh_diagnostics();
            self.status = self.lang.tr().status_undone.into();
        }
    }

    pub(crate) fn redo(&mut self) {
        if let Some(next) = self.redo_stack.pop() {
            self.undo_stack.push(self.program.clone());
            self.program = next;
            self.current_func = self
                .current_func
                .min(self.program.functions.len().saturating_sub(1));
            self.selected_stmt = None;
            self.drag_state.clear();
            self.stop_execution();
            self.refresh_diagnostics();
            self.status = self.lang.tr().status_redone.into();
        }
    }

    pub(crate) fn new_diagram(&mut self) {
        self.program = Program::new();
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.current_func = 0;
        self.selected_stmt = None;
        self.collapsed_blocks.clear();
        self.drag_state.clear();
        self.file_path = None;
        self.dirty = false;
        self.stop_execution();
        self.refresh_diagnostics();
        AppSettings::clear_autosave();
        self.save_settings();
        self.status = self.lang.tr().status_new_diagram.into();
    }

    pub(crate) fn open_file(&mut self, ctx: &egui::Context) {
        #[cfg(all(
            not(target_arch = "wasm32"),
            not(target_os = "android"),
            not(target_os = "ios")
        ))]
        {
            let _ = ctx;
            let t = self.lang.tr();
            let dialog = if self.exam_mode {
                rfd::FileDialog::new()
                    .add_filter(t.filter_diagrams_exam, &["fprg", "flow"])
                    .add_filter(t.filter_all_files, &["*"])
            } else {
                rfd::FileDialog::new()
                    .add_filter(t.filter_diagrams_all, &["fprg", "cpp", "py", "flow"])
                    .add_filter(t.filter_fprg, &["fprg"])
                    .add_filter(t.filter_cpp, &["cpp"])
                    .add_filter(t.filter_py_source, &["py"])
                    .add_filter(t.filter_all_files, &["*"])
            };
            if let Some(path) = dialog.pick_file() {
                if let Err(e) = self.open_path(&path) {
                    self.status = self.lang.fmt_open_error(&e);
                }
            }
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let _ = ctx;
            self.mobile_file_modal = Some(MobileFileModal::Open);
        }
        #[cfg(target_arch = "wasm32")]
        {
            let accept = if self.exam_mode {
                ".fprg,.flow"
            } else {
                ".fprg,.cpp,.cc,.cxx,.py,.flow"
            };
            crate::web_io::trigger_file_upload(
                crate::web_io::UploadKind::Program,
                accept,
                false,
                ctx.clone(),
            );
        }
    }

    pub(crate) fn import_cpp_file(&mut self, ctx: &egui::Context) {
        let t = self.lang.tr();
        if self.exam_mode {
            self.status = t.status_cpp_exam_disabled.into();
            return;
        }
        #[cfg(all(
            not(target_arch = "wasm32"),
            not(target_os = "android"),
            not(target_os = "ios")
        ))]
        {
            let _ = ctx;
            let dialog = rfd::FileDialog::new()
                .add_filter(t.filter_cpp_source, &["cpp", "cc", "cxx"])
                .add_filter(t.filter_all_files, &["*"]);
            if let Some(path) = dialog.pick_file() {
                if let Err(e) = self.open_path(&path) {
                    self.status = self.lang.fmt_cpp_import_error(&e);
                }
            }
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let _ = ctx;
            self.mobile_file_modal = Some(MobileFileModal::Open);
        }
        #[cfg(target_arch = "wasm32")]
        {
            crate::web_io::trigger_file_upload(
                crate::web_io::UploadKind::Cpp,
                ".cpp,.cc,.cxx",
                false,
                ctx.clone(),
            );
        }
    }

    pub(crate) fn import_py_file(&mut self, ctx: &egui::Context) {
        let t = self.lang.tr();
        if self.exam_mode {
            self.status = t.status_py_exam_disabled.into();
            return;
        }
        #[cfg(all(
            not(target_arch = "wasm32"),
            not(target_os = "android"),
            not(target_os = "ios")
        ))]
        {
            let _ = ctx;
            let dialog = rfd::FileDialog::new()
                .add_filter(t.filter_py_source, &["py"])
                .add_filter(t.filter_all_files, &["*"]);
            if let Some(path) = dialog.pick_file() {
                if let Err(e) = self.open_path(&path) {
                    self.status = self.lang.fmt_py_import_error(&e);
                }
            }
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let _ = ctx;
            self.mobile_file_modal = Some(MobileFileModal::Open);
        }
        #[cfg(target_arch = "wasm32")]
        {
            crate::web_io::trigger_file_upload(
                crate::web_io::UploadKind::Python,
                ".py",
                false,
                ctx.clone(),
            );
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn open_path(&mut self, path: &Path) -> Result<(), String> {
        let text = read_text_lossy(path)?;
        let fname = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        self.open_from_text(&fname, &text, Some(path.to_path_buf()))
    }

    pub(crate) fn open_from_text(
        &mut self,
        fname: &str,
        text: &str,
        path: Option<PathBuf>,
    ) -> Result<(), String> {
        let ext = fname
            .rsplit_once('.')
            .map(|(_, e)| e.to_ascii_lowercase())
            .unwrap_or_default();
        let is_cpp = ext == "cpp" || ext == "cc" || ext == "cxx";
        let is_py = ext == "py";
        if is_cpp && self.exam_mode {
            return Err(self.lang.tr().status_cpp_exam_disabled.into());
        }
        if is_py && self.exam_mode {
            return Err(self.lang.tr().status_py_exam_disabled.into());
        }
        let prog = if is_cpp {
            import_cpp(text)?
        } else if is_py {
            import_python(text)?
        } else if text.trim_start().starts_with("<?xml")
            || text.contains("<flowgorithm")
            || text.trim_start().starts_with("%PDF-")
        {
            Program::from_fprg_xml(text)?
        } else {
            Program::from_legacy_flow(text)?
        };
        self.program = prog;
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.current_func = 0;
        self.selected_stmt = None;
        self.collapsed_blocks.clear();
        self.drag_state.clear();
        self.stop_execution();
        self.refresh_diagnostics();
        if is_cpp {
            self.file_path = None;
            self.dirty = true;
            self.status = self.lang.fmt_imported_cpp(fname);
        } else if is_py {
            self.file_path = None;
            self.dirty = true;
            self.status = self.lang.fmt_imported_py(fname);
        } else {
            self.file_path = path;
            self.dirty = false;
            self.status = self.lang.fmt_opened(fname);
        }
        if !self.exam_mode {
            AppSettings::save_autosave(&self.program);
        }
        self.save_settings();
        Ok(())
    }

    pub(crate) fn save_file(&mut self, save_as: bool) {
        let t = self.lang.tr();
        let default_name = self
            .file_path
            .as_ref()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| t.default_diagram_name.into());

        #[cfg(all(
            not(target_arch = "wasm32"),
            not(target_os = "android"),
            not(target_os = "ios")
        ))]
        {
            let target = if !save_as {
                self.file_path.clone()
            } else {
                None
            };
            let path = target.or_else(|| {
                rfd::FileDialog::new()
                    .add_filter(t.filter_fprg, &["fprg"])
                    .set_file_name(&default_name)
                    .save_file()
            });
            if let Some(mut p) = path {
                if p.extension().is_none() {
                    p.set_extension("fprg");
                }
                let xml = self.program.to_fprg_xml();
                match fs::write(&p, xml) {
                    Ok(()) => {
                        self.file_path = Some(p.clone());
                        self.dirty = false;
                        if !self.exam_mode {
                            AppSettings::save_autosave(&self.program);
                        }
                        self.save_settings();
                        let fname = p.file_name().unwrap_or_default().to_string_lossy();
                        self.status = self.lang.fmt_saved(&fname);
                    }
                    Err(e) => self.status = self.lang.fmt_save_error(&e.to_string()),
                }
            }
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            if !save_as {
                if let Some(p) = self.file_path.clone() {
                    let xml = self.program.to_fprg_xml();
                    match fs::write(&p, xml) {
                        Ok(()) => {
                            self.dirty = false;
                            if !self.exam_mode {
                                AppSettings::save_autosave(&self.program);
                            }
                            self.save_settings();
                            let fname = p.file_name().unwrap_or_default().to_string_lossy();
                            self.status = self.lang.fmt_saved(&fname);
                        }
                        Err(e) => self.status = self.lang.fmt_save_error(&e.to_string()),
                    }
                    return;
                }
            }
            self.mobile_save_name = default_name;
            self.mobile_file_modal = Some(MobileFileModal::SaveAs);
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _ = save_as;
            let fname = if default_name.ends_with(".fprg") {
                default_name
            } else {
                format!("{default_name}.fprg")
            };
            let xml = self.program.to_fprg_xml();
            match crate::web_io::download_text_file(&fname, "application/xml;charset=utf-8", &xml) {
                Ok(()) => {
                    self.file_path = Some(PathBuf::from(&fname));
                    self.dirty = false;
                    if !self.exam_mode {
                        AppSettings::save_autosave(&self.program);
                    }
                    self.save_settings();
                    self.status = self.lang.fmt_saved(&fname);
                }
                Err(e) => self.status = self.lang.fmt_save_error(&e),
            }
        }
    }

    #[cfg(target_arch = "wasm32")]
    fn poll_web_uploads(&mut self, ctx: &egui::Context) {
        use crate::web_io::UploadKind;

        let batches = crate::web_io::take_pending_uploads();
        for batch in batches {
            match batch.kind {
                UploadKind::Program => {
                    if let Some(file) = batch.files.into_iter().next() {
                        let text = decode_text_lossy(&file.bytes);
                        if let Err(e) =
                            self.open_from_text(&file.name, &text, Some(PathBuf::from(&file.name)))
                        {
                            self.status = self.lang.fmt_open_error(&e);
                        }
                    }
                }
                UploadKind::Cpp => {
                    if let Some(file) = batch.files.into_iter().next() {
                        let text = decode_text_lossy(&file.bytes);
                        if let Err(e) = self.open_from_text(&file.name, &text, None) {
                            self.status = self.lang.fmt_cpp_import_error(&e);
                        }
                    }
                }
                UploadKind::Python => {
                    if let Some(file) = batch.files.into_iter().next() {
                        let text = decode_text_lossy(&file.bytes);
                        if let Err(e) = self.open_from_text(&file.name, &text, None) {
                            self.status = self.lang.fmt_py_import_error(&e);
                        }
                    }
                }
                UploadKind::TestSuite => {
                    if let Some(file) = batch.files.into_iter().next() {
                        let text = decode_text_lossy(&file.bytes);
                        self.apply_loaded_grader_suite(&text);
                    }
                }
                UploadKind::ClassGradeFiles => {
                    self.grade_uploaded_class_files(batch.files);
                }
                UploadKind::ColorSchemes => {
                    if let Some(file) = batch.files.into_iter().next() {
                        self.import_schemes_from_bytes(ctx, &file.name, &file.bytes);
                    }
                }
            }
        }
    }

    // =========================================================================
    // Controllo esecuzione
    // =========================================================================

    fn create_fresh_interpreter(&self) -> Interpreter {
        let mut interp = Interpreter::start(&self.program);
        for (name, content) in &self.virtual_files_preload {
            interp.set_virtual_file(name.clone(), content.clone());
        }
        interp
    }

    pub(crate) fn start_or_resume_run(&mut self) {
        self.show_right_panel = true;
        self.show_console = true;
        if self.interp.is_none() || self.interp.as_ref().is_some_and(|i| i.finished) {
            self.interp = Some(self.create_fresh_interpreter());
            self.console_input.clear();
            self.console_input_error = None;
        }
        self.paused = false;
        self.running_auto = true;
        self.status = self.lang.tr().status_running.into();
        self.advance_single_step();
    }

    pub(crate) fn step_once(&mut self) {
        self.show_right_panel = true;
        self.show_console = true;
        self.running_auto = false;
        self.paused = false;
        if self.interp.is_none() || self.interp.as_ref().is_some_and(|i| i.finished) {
            self.interp = Some(self.create_fresh_interpreter());
            self.console_input.clear();
            self.console_input_error = None;
        }
        self.advance_single_step();
    }

    pub(crate) fn step_back(&mut self) {
        if let Some(interp) = self.interp.as_mut() {
            if interp.step_back() {
                self.running_auto = false;
                self.paused = true;
                self.console_input_error = None;
                self.current_func = interp
                    .current_func_idx
                    .min(self.program.functions.len().saturating_sub(1));
                self.status = self.lang.fmt_step_back_status(interp.steps);
            }
        }
    }

    pub(crate) fn pause_execution(&mut self) {
        if self.interp.is_some() {
            self.running_auto = false;
            self.paused = true;
            self.status = self.lang.tr().status_paused.into();
        }
    }

    pub(crate) fn stop_execution(&mut self) {
        self.interp = None;
        self.running_auto = false;
        self.paused = false;
        self.console_input.clear();
        self.console_input_error = None;
        self.status = self.lang.tr().status_stopped.into();
    }

    fn advance_single_step(&mut self) {
        let Some(interp) = self.interp.as_mut() else {
            return;
        };
        let res = interp.step(&self.program);
        self.current_func = interp
            .current_func_idx
            .min(self.program.functions.len().saturating_sub(1));
        if interp.turtle.used && !self.show_turtle {
            self.show_turtle = true;
            self.right_layout = RightPanelTab::Turtle;
        }
        match res {
            StepResult::Continue => {
                self.status = self.lang.fmt_step_running(interp.steps);
            }
            StepResult::WaitingInput => {
                self.console_focus_needed = true;
                if let Some(req) = &interp.pending_input {
                    self.status = self.lang.fmt_waiting_input(&req.var_name, req.var_type);
                }
            }
            StepResult::BreakpointHit(_) => {
                self.running_auto = false;
                self.paused = true;
                self.status = self.lang.tr().status_breakpoint_hit.into();
            }
            StepResult::Finished => {
                self.running_auto = false;
                self.paused = false;
                self.status = self.lang.fmt_finished_steps(interp.steps);
            }
            StepResult::Error(msg) => {
                self.running_auto = false;
                self.paused = false;
                self.status = self.lang.fmt_runtime_error(&msg);
            }
        }
    }

    pub(crate) fn submit_console_input(&mut self) {
        let raw = self.console_input.clone();
        let res = self
            .interp
            .as_mut()
            .map(|i| i.submit_input(&raw))
            .unwrap_or(Ok(()));
        match res {
            Ok(()) => {
                self.console_input.clear();
                self.console_input_error = None;
                if self.running_auto {
                    self.advance_single_step();
                } else {
                    self.status = self.lang.tr().status_input_recorded.into();
                }
            }
            Err(e) => {
                self.console_input_error = Some(e);
            }
        }
    }

    // =========================================================================
    // Modifica istruzioni
    // =========================================================================

    pub(crate) fn insert_new_stmt(
        &mut self,
        loc: &InsertLocation,
        kind: StmtKind,
        open_editor: bool,
    ) {
        self.push_undo();
        let id = self.program.alloc_id();
        let stmt = Statement::new(id, kind);
        self.program.insert_at(self.current_func, loc, stmt);
        self.selected_stmt = Some(id);
        self.stop_execution();
        self.refresh_diagnostics();
        if !self.exam_mode {
            AppSettings::save_autosave(&self.program);
        }
        self.status = self.lang.tr().status_stmt_inserted.into();
        if open_editor {
            self.open_stmt_editor(id);
        }
    }

    pub(crate) fn open_stmt_editor(&mut self, id: usize) {
        if let Some(stmt) = self.program.find_stmt(self.current_func, id).cloned() {
            if matches!(stmt.kind, StmtKind::TurtleHome | StmtKind::Close) {
                return;
            }
            let names_text = match &stmt.kind {
                StmtKind::Declare { names, .. } => names.join(", "),
                _ => String::new(),
            };
            self.stmt_editor = Some(StmtEditor {
                stmt_id: id,
                kind: stmt.kind,
                names_text,
                error: None,
            });
        }
    }

    pub(crate) fn cut_selected(&mut self) {
        if let Some(id) = self.selected_stmt {
            self.push_undo();
            if let Some(removed) = self.program.remove_stmt(self.current_func, id) {
                self.clipboard = Some(removed);
                self.selected_stmt = None;
                self.stop_execution();
                self.refresh_diagnostics();
                self.status = self.lang.tr().status_stmt_cut.into();
            }
        }
    }

    pub(crate) fn copy_selected(&mut self) {
        if let Some(id) = self.selected_stmt {
            if let Some(stmt) = self.program.find_stmt(self.current_func, id).cloned() {
                self.clipboard = Some(stmt);
                self.status = self.lang.tr().status_stmt_copied.into();
            }
        }
    }

    pub(crate) fn delete_selected(&mut self) {
        if let Some(id) = self.selected_stmt {
            self.push_undo();
            if self.program.remove_stmt(self.current_func, id).is_some() {
                self.selected_stmt = None;
                self.stop_execution();
                self.refresh_diagnostics();
                self.status = self.lang.tr().status_stmt_deleted.into();
            }
        }
    }

    pub(crate) fn paste_at(&mut self, loc: &InsertLocation) {
        if let Some(mut stmt) = self.clipboard.clone() {
            self.push_undo();
            self.program.reassign_ids(&mut stmt);
            let id = stmt.id;
            self.program.insert_at(self.current_func, loc, stmt);
            self.selected_stmt = Some(id);
            self.stop_execution();
            self.refresh_diagnostics();
            self.status = self.lang.tr().status_stmt_pasted.into();
        }
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        if ctx.wants_keyboard_input() {
            return;
        }
        let (
            ctrl_n,
            ctrl_o,
            ctrl_s,
            ctrl_z,
            ctrl_y,
            ctrl_x,
            ctrl_c,
            ctrl_f,
            del,
            f2,
            f5,
            f10,
            step_back_key,
            f4,
            zoom_in,
            zoom_out,
            zoom_fit,
        ) = ctx.input(|i| {
            let c = i.modifiers.ctrl || i.modifiers.command;
            let shift_f10 = i.modifiers.shift && i.key_pressed(egui::Key::F10);
            let alt_left = i.modifiers.alt && i.key_pressed(egui::Key::ArrowLeft);
            (
                c && i.key_pressed(egui::Key::N),
                c && i.key_pressed(egui::Key::O),
                c && i.key_pressed(egui::Key::S),
                c && i.key_pressed(egui::Key::Z),
                c && i.key_pressed(egui::Key::Y),
                c && i.key_pressed(egui::Key::X),
                c && i.key_pressed(egui::Key::C),
                c && i.key_pressed(egui::Key::F),
                i.key_pressed(egui::Key::Delete),
                i.key_pressed(egui::Key::F2),
                i.key_pressed(egui::Key::F5),
                !i.modifiers.shift && i.key_pressed(egui::Key::F10),
                shift_f10 || alt_left,
                i.key_pressed(egui::Key::F4),
                c && (i.key_pressed(egui::Key::Plus) || i.key_pressed(egui::Key::Equals)),
                c && i.key_pressed(egui::Key::Minus),
                c && i.key_pressed(egui::Key::Num0),
            )
        });

        if ctrl_n {
            self.new_diagram();
        }
        if ctrl_o {
            self.open_file(ctx);
        }
        if ctrl_s {
            self.save_file(false);
        }
        if ctrl_z {
            self.undo();
        }
        if ctrl_y {
            self.redo();
        }
        if ctrl_x {
            self.cut_selected();
        }
        if ctrl_c {
            self.copy_selected();
        }
        if ctrl_f {
            self.show_find_dialog = true;
        }
        if del {
            self.delete_selected();
        }
        if f2 {
            self.open_rename_dialog();
        }
        if f5 {
            self.start_or_resume_run();
        }
        if f10 {
            self.step_once();
        }
        if step_back_key {
            self.step_back();
        }
        if f4 {
            self.show_program_info = true;
        }
        #[cfg(all(
            not(target_arch = "wasm32"),
            not(target_os = "android"),
            not(target_os = "ios")
        ))]
        if !self.exam_mode
            && ctx.input(|i| {
                (i.modifiers.ctrl || i.modifiers.command)
                    && i.modifiers.shift
                    && i.key_pressed(egui::Key::M)
            })
        {
            self.show_mcp_info = !self.show_mcp_info;
        }
        if zoom_in {
            self.zoom = (self.zoom + 0.15).min(2.0);
        }
        if zoom_out {
            self.zoom = (self.zoom - 0.15).max(0.5);
        }
        if zoom_fit {
            self.zoom_to_fit();
        }
    }
}

impl Drop for FlowApp {
    fn drop(&mut self) {
        self.save_settings();
        if !self.exam_mode
            && (self.program.functions.len() > 1 || self.program.count_statements(0) > 0)
        {
            AppSettings::save_autosave(&self.program);
        }
    }
}

impl eframe::App for FlowApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        #[cfg(all(
            not(target_arch = "wasm32"),
            not(target_os = "android"),
            not(target_os = "ios")
        ))]
        self.poll_updater(ctx);
        #[cfg(target_arch = "wasm32")]
        self.poll_web_uploads(ctx);
        self.handle_shortcuts(ctx);

        // Apertura tramite drag & drop di file .fprg / .cpp / .flow sulla finestra
        #[cfg(not(target_arch = "wasm32"))]
        {
            let dropped: Option<PathBuf> =
                ctx.input(|i| i.raw.dropped_files.iter().find_map(|f| f.path.clone()));
            if let Some(path) = dropped {
                if let Err(e) = self.open_path(&path) {
                    self.status = self.lang.fmt_dropped_open_error(&e);
                }
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            let dropped: Option<(String, Vec<u8>)> = ctx.input(|i| {
                i.raw
                    .dropped_files
                    .iter()
                    .find_map(|f| f.bytes.as_ref().map(|b| (f.name.clone(), b.to_vec())))
            });
            if let Some((name, bytes)) = dropped {
                let text = decode_text_lossy(&bytes);
                if let Err(e) = self.open_from_text(&name, &text, Some(PathBuf::from(&name))) {
                    self.status = self.lang.fmt_dropped_open_error(&e);
                }
            }
        }

        // Avanzamento automatico in base alla velocità selezionata
        if self.running_auto && !self.paused {
            let can_step = self
                .interp
                .as_ref()
                .is_some_and(|i| !i.finished && i.pending_input.is_none());
            if can_step {
                let batch = if self.speed == ExecutionSpeed::Instant {
                    25
                } else {
                    1
                };
                for _ in 0..batch {
                    if !self.running_auto
                        || self.paused
                        || self
                            .interp
                            .as_ref()
                            .is_none_or(|i| i.finished || i.pending_input.is_some())
                    {
                        break;
                    }
                    self.advance_single_step();
                }
                if self.running_auto
                    && !self.paused
                    && self
                        .interp
                        .as_ref()
                        .is_some_and(|i| !i.finished && i.pending_input.is_none())
                {
                    ctx.request_repaint_after(Duration::from_millis(self.speed.delay_ms()));
                }
            }
        }

        if is_mobile_layout(ctx.screen_rect().width()) {
            self.render_mobile_ui(ctx);
        } else {
            self.render_top_chrome(ctx);
            self.render_status_bar(ctx);
            self.render_right_panel(ctx);

            // Pannello centrale: diagramma di flusso strutturato (interattivo + minimappa + overlay diagnostica/collasso)
            let mut actions = Vec::new();
            let mut move_request = None;
            let mut toggle_collapse: Option<usize> = None;
            let exec_id = self
                .interp
                .as_ref()
                .filter(|i| !i.finished && i.current_func_idx == self.current_func)
                .and_then(|i| i.current_stmt_id);
            let err_id = self
                .interp
                .as_ref()
                .filter(|i| i.error.is_some() && i.current_func_idx == self.current_func)
                .and_then(|i| i.current_stmt_id);

            let cur_func_name = self
                .program
                .functions
                .get(self.current_func)
                .map(|f| f.name.as_str())
                .unwrap_or("Main");
            let mut diag_map: HashMap<usize, (bool, String)> = HashMap::new();
            for d in &self.diagnostics {
                if d.func_name.eq_ignore_ascii_case(cur_func_name) {
                    if let Some(sid) = d.stmt_id {
                        let is_err = d.severity == DiagSeverity::Error;
                        let msg = if self.lang.is_en() {
                            &d.message_en
                        } else {
                            &d.message_it
                        };
                        diag_map
                            .entry(sid)
                            .and_modify(|(existing_err, existing_msg)| {
                                *existing_err |= is_err;
                                existing_msg.push('\n');
                                existing_msg.push_str(msg);
                            })
                            .or_insert_with(|| (is_err, msg.clone()));
                    }
                }
            }

            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(self.palette.page))
                .show(ctx, |ui| {
                    let mut scroll = egui::ScrollArea::both()
                        .id_salt("fg_canvas_scroll")
                        .auto_shrink([false, false]);
                    if let Some(pending) = self.canvas_pending_scroll.take() {
                        scroll = scroll.scroll_offset(pending);
                    }
                    let scroll_out = scroll.show(ui, |ui| {
                        let func = &self.program.functions[self.current_func];
                        let overlays = CanvasOverlayOptions {
                            collapsed_blocks: Some(&self.collapsed_blocks),
                            diagnostics: Some(&diag_map),
                        };
                        render_flowchart_with_overlays(
                            ui,
                            func,
                            &self.palette,
                            self.zoom,
                            self.selected_stmt,
                            exec_id,
                            err_id,
                            &mut self.drag_state,
                            &overlays,
                        )
                    });
                    self.last_canvas_viewport = scroll_out.inner_rect.size();
                    let render_res_ex = scroll_out.inner;
                    toggle_collapse = render_res_ex.toggle_collapse;
                    let render_res = render_res_ex.base;
                    actions = render_res.actions;
                    move_request = render_res.move_request;

                    if self.show_minimap {
                        let vp = scroll_out.inner_rect;
                        let pad = 16.0;
                        let map_w = 176.0_f32.min((vp.width() - pad * 2.0).max(96.0));
                        let map_h = 132.0_f32.min((vp.height() - pad * 2.0).max(76.0));
                        if vp.width() >= map_w + pad && vp.height() >= map_h + pad {
                            let map_rect = Rect::from_min_size(
                                Pos2::new(vp.right() - map_w - pad, vp.bottom() - map_h - pad),
                                Vec2::new(map_w, map_h),
                            );
                            let func = &self.program.functions[self.current_func];
                            let canvas_size = Vec2::new(
                                render_res.content_size.x.max(scroll_out.content_size.x),
                                render_res.content_size.y.max(scroll_out.content_size.y),
                            );
                            let new_scroll = ui
                                .scope_builder(egui::UiBuilder::new().max_rect(map_rect), |ui| {
                                    draw_minimap(
                                        ui,
                                        func,
                                        &self.palette,
                                        vp,
                                        canvas_size,
                                        scroll_out.state.offset,
                                        self.zoom,
                                    )
                                })
                                .inner;
                            if let Some(target_offset) = new_scroll {
                                self.canvas_pending_scroll = Some(target_offset);
                                ctx.request_repaint();
                            }
                        }
                    }
                });

            if let Some(cid) = toggle_collapse {
                if !self.collapsed_blocks.remove(&cid) {
                    self.collapsed_blocks.insert(cid);
                }
            }

            if let Some(req) = move_request {
                let prev_program = self.program.clone();
                if apply_block_move(&mut self.program.functions[self.current_func], &req) {
                    self.undo_stack.push(prev_program);
                    if self.undo_stack.len() > 60 {
                        self.undo_stack.remove(0);
                    }
                    self.redo_stack.clear();
                    self.dirty = true;
                    self.selected_stmt = Some(req.from_id);
                    self.insert_popup = None;
                    self.context_menu = None;
                    self.stop_execution();
                    self.refresh_diagnostics();
                    if !self.exam_mode {
                        AppSettings::save_autosave(&self.program);
                    }
                    self.status = self.lang.tr().status_stmt_moved.into();
                }
            }

            for action in actions {
                match action {
                    CanvasAction::SelectStmt(id) => {
                        self.selected_stmt = id;
                        self.insert_popup = None;
                        self.context_menu = None;
                    }
                    CanvasAction::EditStmt(id) => {
                        self.selected_stmt = Some(id);
                        self.insert_popup = None;
                        self.context_menu = None;
                        self.open_stmt_editor(id);
                    }
                    CanvasAction::InsertAt(loc, pos) => {
                        self.context_menu = None;
                        self.insert_popup = Some(InsertPopup { loc, pos });
                    }
                    CanvasAction::ContextStmt(id, pos) => {
                        self.selected_stmt = Some(id);
                        self.insert_popup = None;
                        self.context_menu = Some(ContextMenu {
                            stmt_id: Some(id),
                            pos,
                        });
                    }
                    CanvasAction::ContextCanvas(pos) => {
                        self.insert_popup = None;
                        self.context_menu = Some(ContextMenu { stmt_id: None, pos });
                    }
                }
            }
        }

        self.render_insert_popup(ctx);
        self.render_context_menu(ctx);
        self.render_stmt_editor(ctx);
        self.render_function_modals(ctx);
        self.render_find_and_rename_modals(ctx);
        self.render_theme_picker(ctx);
        self.render_theme_editor(ctx);
        self.render_info_modals(ctx);
        self.render_grader_modal(ctx);
    }
}
