use crate::cpp_import::import_cpp;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
use crate::grader::{export_weighted_class_html_report, WeightedStudentGradeRow};
use crate::grader::{run_test_suite, TestCase, TestCaseOptions, TestSuite};
#[cfg(target_arch = "wasm32")]
use crate::model::decode_text_lossy;
#[cfg(all(
    not(target_arch = "wasm32"),
    not(target_os = "android"),
    not(target_os = "ios")
))]
use crate::model::read_text_lossy;
use crate::model::Program;
use crate::ui::FlowApp;
use eframe::egui::{self, Color32};
#[cfg(all(
    not(target_arch = "wasm32"),
    not(target_os = "android"),
    not(target_os = "ios")
))]
use std::fs;
#[cfg(all(
    not(target_arch = "wasm32"),
    not(target_os = "android"),
    not(target_os = "ios")
))]
use std::path::Path;

fn parse_student_program(fname: &str, text: &str) -> Result<Program, String> {
    let ext = fname
        .rsplit_once('.')
        .map(|(_, e)| e.to_ascii_lowercase())
        .unwrap_or_default();
    if ext == "cpp" || ext == "cc" || ext == "cxx" {
        import_cpp(text)
    } else if text.trim_start().starts_with("<?xml")
        || text.contains("<flowgorithm")
        || text.trim_start().starts_with("%PDF-")
    {
        Program::from_fprg_xml(text)
    } else {
        Program::from_legacy_flow(text)
    }
}

#[cfg(all(
    not(target_arch = "wasm32"),
    not(target_os = "android"),
    not(target_os = "ios")
))]
fn load_student_program(path: &Path) -> Result<Program, String> {
    let text = read_text_lossy(path)?;
    let fname = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default();
    parse_student_program(fname, &text)
}

fn parse_optional_text(raw: &str, unescape_nl: bool) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        None
    } else if unescape_nl {
        Some(trimmed.replace("\\n", "\n"))
    } else {
        Some(trimmed.to_string())
    }
}

impl FlowApp {
    pub(super) fn render_grader_modal(&mut self, ctx: &egui::Context) {
        if !self.show_grader {
            return;
        }
        let lang = self.lang;
        let t = lang.tr();
        let mut open = true;
        let mut run_now = false;
        let mut load_suite = false;
        let mut save_suite = false;
        let mut export_class_html = false;
        let mut remove_idx: Option<usize> = None;
        let mut opts_changed = false;

        egui::Window::new(t.grader_title)
            .id(egui::Id::new("fg_grader_modal"))
            .collapsible(false)
            .open(&mut open)
            .default_width(680.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(t.grader_suite_title);
                    ui.add(
                        egui::TextEdit::singleline(&mut self.grader_suite.title)
                            .desired_width(240.0),
                    );
                    if ui.button(t.grader_load_btn).clicked() {
                        load_suite = true;
                    }
                    if ui.button(t.grader_save_btn).clicked() {
                        save_suite = true;
                    }
                });
                ui.separator();

                let case_count = self.grader_suite.cases.len();
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(t.grader_cases_hdr).strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(
                                lang.fmt_grader_case_weight(self.grader_suite.max_points()),
                            )
                            .small()
                            .weak(),
                        );
                    });
                });

                egui::ScrollArea::vertical()
                    .id_salt("grader_cases_scroll")
                    .max_height(250.0)
                    .show(ui, |ui| {
                        for idx in 0..case_count {
                            let c = self.grader_suite.cases[idx].clone();
                            let opts = self.grader_suite.case_options(idx);
                            let res = self.grader_report.as_ref().and_then(|r| r.results.get(idx));
                            let is_editing = self.grader_editing_opts == Some(idx);

                            ui.horizontal(|ui| {
                                if let Some(r) = res {
                                    let (icon, col) = if r.passed {
                                        ("✔", Color32::from_rgb(30, 145, 75))
                                    } else {
                                        ("✘", Color32::from_rgb(195, 45, 45))
                                    };
                                    ui.label(egui::RichText::new(icon).strong().color(col));
                                } else {
                                    ui.label(egui::RichText::new("•").weak());
                                }
                                ui.label(egui::RichText::new(&c.name).strong());

                                // Badge punteggio / peso del caso
                                let pts_text = if let Some(r) = res {
                                    lang.fmt_grader_case_points(r.earned_points, r.weight)
                                } else {
                                    lang.fmt_grader_case_weight(opts.effective_weight())
                                };
                                let pts_col = match res {
                                    Some(r) if r.passed => Color32::from_rgb(30, 145, 75),
                                    Some(_) => Color32::from_rgb(195, 45, 45),
                                    None => Color32::from_rgb(70, 110, 175),
                                };
                                ui.label(egui::RichText::new(pts_text).small().color(pts_col));

                                if let Some(tol) = opts.numeric_tolerance {
                                    ui.label(
                                        egui::RichText::new(format!("±{tol}"))
                                            .small()
                                            .monospace()
                                            .color(Color32::from_rgb(140, 95, 25)),
                                    );
                                }
                                if opts.expected_exact.is_some() {
                                    ui.label(
                                        egui::RichText::new("[exact]")
                                            .small()
                                            .monospace()
                                            .color(Color32::from_rgb(95, 70, 165)),
                                    );
                                }
                                if opts.expected_pattern.is_some() {
                                    ui.label(
                                        egui::RichText::new("[pattern]")
                                            .small()
                                            .monospace()
                                            .color(Color32::from_rgb(35, 120, 145)),
                                    );
                                }

                                ui.label(
                                    egui::RichText::new(
                                        lang.fmt_grader_case_summary(
                                            &c.inputs,
                                            &c.expected_contains,
                                        ),
                                    )
                                    .small()
                                    .monospace()
                                    .weak(),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui.small_button("✕").clicked() {
                                            remove_idx = Some(idx);
                                        }
                                        if ui
                                            .selectable_label(is_editing, t.grader_options_btn)
                                            .clicked()
                                        {
                                            if is_editing {
                                                self.grader_editing_opts = None;
                                                self.grader_edit_tol.clear();
                                                self.grader_edit_pattern.clear();
                                                self.grader_edit_exact.clear();
                                            } else {
                                                let cur = self.grader_suite.case_options(idx);
                                                self.grader_edit_tol = cur
                                                    .numeric_tolerance
                                                    .map(|v| v.to_string())
                                                    .unwrap_or_default();
                                                self.grader_edit_pattern =
                                                    cur.expected_pattern.unwrap_or_default();
                                                self.grader_edit_exact = cur
                                                    .expected_exact
                                                    .map(|s| s.replace('\n', "\\n"))
                                                    .unwrap_or_default();
                                                self.grader_editing_opts = Some(idx);
                                            }
                                        }
                                    },
                                );
                            });

                            // Editor inline per le opzioni Auto-Grader v2 del caso selezionato
                            if self.grader_editing_opts == Some(idx) {
                                let case_opts = self.grader_suite.case_options_mut(idx);
                                egui::Frame::new()
                                    .fill(self.palette.window)
                                    .corner_radius(4.0)
                                    .inner_margin(egui::Margin::symmetric(8, 5))
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            ui.label(
                                                egui::RichText::new(t.grader_weight_lbl).small(),
                                            );
                                            let mut w = case_opts.effective_weight();
                                            if ui
                                                .add(
                                                    egui::DragValue::new(&mut w)
                                                        .speed(0.25)
                                                        .range(0.1..=100.0)
                                                        .max_decimals(2),
                                                )
                                                .changed()
                                            {
                                                case_opts.weight = w;
                                                opts_changed = true;
                                            }
                                            ui.add_space(8.0);
                                            ui.label(egui::RichText::new(t.grader_tol_lbl).small());
                                            if ui
                                                .add(
                                                    egui::TextEdit::singleline(
                                                        &mut self.grader_edit_tol,
                                                    )
                                                    .desired_width(68.0)
                                                    .hint_text(t.grader_tol_hint),
                                                )
                                                .changed()
                                            {
                                                let trimmed = self.grader_edit_tol.trim();
                                                if trimmed.is_empty() {
                                                    case_opts.numeric_tolerance = None;
                                                    opts_changed = true;
                                                } else if let Ok(v) = trimmed.parse::<f64>() {
                                                    if v.is_finite() && v >= 0.0 {
                                                        case_opts.numeric_tolerance = Some(v);
                                                        opts_changed = true;
                                                    }
                                                }
                                            }
                                            ui.add_space(8.0);
                                            ui.label(
                                                egui::RichText::new(t.grader_pattern_lbl).small(),
                                            );
                                            if ui
                                                .add(
                                                    egui::TextEdit::singleline(
                                                        &mut self.grader_edit_pattern,
                                                    )
                                                    .desired_width(150.0)
                                                    .hint_text(t.grader_pattern_hint),
                                                )
                                                .changed()
                                            {
                                                case_opts.expected_pattern = parse_optional_text(
                                                    &self.grader_edit_pattern,
                                                    false,
                                                );
                                                opts_changed = true;
                                            }
                                        });
                                        ui.horizontal(|ui| {
                                            ui.label(
                                                egui::RichText::new(t.grader_exact_lbl).small(),
                                            );
                                            if ui
                                                .add(
                                                    egui::TextEdit::singleline(
                                                        &mut self.grader_edit_exact,
                                                    )
                                                    .desired_width(420.0)
                                                    .hint_text(t.grader_exact_hint),
                                                )
                                                .changed()
                                            {
                                                case_opts.expected_exact = parse_optional_text(
                                                    &self.grader_edit_exact,
                                                    true,
                                                );
                                                opts_changed = true;
                                            }
                                        });
                                    });
                            }

                            if let Some(r) = res {
                                if !r.passed {
                                    ui.label(
                                        egui::RichText::new(
                                            lang.fmt_grader_fail_detail(
                                                &r.reason,
                                                &r.actual_output,
                                            ),
                                        )
                                        .small()
                                        .color(Color32::from_rgb(195, 45, 45)),
                                    );
                                }
                            }
                        }
                    });

                ui.separator();
                ui.label(egui::RichText::new(t.grader_add_hdr).small().strong());
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.grader_new_name)
                            .desired_width(115.0)
                            .hint_text(t.grader_name_hint),
                    );
                    ui.add(
                        egui::TextEdit::singleline(&mut self.grader_new_inputs)
                            .desired_width(165.0)
                            .hint_text(t.grader_inputs_hint),
                    );
                    ui.add(
                        egui::TextEdit::singleline(&mut self.grader_new_expected)
                            .desired_width(185.0)
                            .hint_text(t.grader_expected_hint),
                    );
                    let can_add = !self.grader_new_expected.trim().is_empty()
                        || !self.grader_new_exact.trim().is_empty()
                        || !self.grader_new_pattern.trim().is_empty();
                    if ui.add_enabled(can_add, egui::Button::new(t.add)).clicked() {
                        let name = if self.grader_new_name.trim().is_empty() {
                            format!("Test {}", self.grader_suite.cases.len() + 1)
                        } else {
                            self.grader_new_name.trim().to_string()
                        };
                        let inputs: Vec<String> = self
                            .grader_new_inputs
                            .split(',')
                            .map(|s| s.trim().to_string())
                            .filter(|s| !s.is_empty())
                            .collect();
                        let expected_contains: Vec<String> = self
                            .grader_new_expected
                            .split(',')
                            .map(|s| s.trim().to_string())
                            .filter(|s| !s.is_empty())
                            .collect();
                        let weight = self
                            .grader_new_weight
                            .trim()
                            .parse::<f64>()
                            .ok()
                            .filter(|w| w.is_finite() && *w > 0.0)
                            .unwrap_or(1.0);
                        let numeric_tolerance = self
                            .grader_new_tolerance
                            .trim()
                            .parse::<f64>()
                            .ok()
                            .filter(|tol| tol.is_finite() && *tol >= 0.0);
                        let expected_exact = parse_optional_text(&self.grader_new_exact, true);
                        let expected_pattern = parse_optional_text(&self.grader_new_pattern, false);
                        self.grader_suite.add_case_with_options(
                            TestCase {
                                name,
                                inputs,
                                expected_contains,
                                expected_last_line: None,
                            },
                            TestCaseOptions {
                                weight,
                                numeric_tolerance,
                                expected_exact,
                                expected_pattern,
                            },
                        );
                        self.grader_new_name.clear();
                        self.grader_new_inputs.clear();
                        self.grader_new_expected.clear();
                        self.grader_new_weight = "1".into();
                        self.grader_new_tolerance.clear();
                        self.grader_new_exact.clear();
                        self.grader_new_pattern.clear();
                        self.grader_report = None;
                    }
                });
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(t.grader_weight_lbl).small());
                    ui.add(
                        egui::TextEdit::singleline(&mut self.grader_new_weight)
                            .desired_width(48.0)
                            .hint_text("1"),
                    );
                    ui.label(egui::RichText::new(t.grader_tol_lbl).small());
                    ui.add(
                        egui::TextEdit::singleline(&mut self.grader_new_tolerance)
                            .desired_width(60.0)
                            .hint_text(t.grader_tol_hint),
                    );
                    ui.label(egui::RichText::new(t.grader_exact_lbl).small());
                    ui.add(
                        egui::TextEdit::singleline(&mut self.grader_new_exact)
                            .desired_width(145.0)
                            .hint_text(t.grader_exact_hint),
                    );
                    ui.label(egui::RichText::new(t.grader_pattern_lbl).small());
                    ui.add(
                        egui::TextEdit::singleline(&mut self.grader_new_pattern)
                            .desired_width(145.0)
                            .hint_text(t.grader_pattern_hint),
                    );
                });

                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui
                        .add(
                            egui::Button::new(
                                egui::RichText::new(t.grader_run_all)
                                    .strong()
                                    .color(Color32::WHITE),
                            )
                            .fill(Color32::from_rgb(35, 140, 80)),
                        )
                        .clicked()
                    {
                        run_now = true;
                    }
                    if ui
                        .add_enabled(
                            !self.grader_suite.cases.is_empty(),
                            egui::Button::new(t.grader_export_class_html),
                        )
                        .on_hover_text(t.grader_export_class_html_tip)
                        .clicked()
                    {
                        export_class_html = true;
                    }
                    if let Some(rep) = &self.grader_report {
                        let col = if rep.passed == rep.total && rep.total > 0 {
                            Color32::from_rgb(30, 145, 75)
                        } else {
                            Color32::from_rgb(195, 70, 35)
                        };
                        ui.label(
                            egui::RichText::new(lang.fmt_grader_weighted_outcome(
                                rep.passed,
                                rep.total,
                                rep.earned_points,
                                rep.max_points,
                                rep.score_percent(),
                            ))
                            .strong()
                            .color(col),
                        );
                    }
                });
                ui.add_space(4.0);
                ui.label(egui::RichText::new(t.grader_cli_tip).small().weak());
            });

        if opts_changed {
            self.grader_report = None;
        }
        if let Some(idx) = remove_idx {
            self.grader_suite.remove_case(idx);
            if self.grader_editing_opts == Some(idx) {
                self.grader_editing_opts = None;
                self.grader_edit_tol.clear();
                self.grader_edit_pattern.clear();
                self.grader_edit_exact.clear();
            } else if let Some(ed) = self.grader_editing_opts {
                if ed > idx {
                    self.grader_editing_opts = Some(ed - 1);
                }
            }
            self.grader_report = None;
        }
        if load_suite {
            #[cfg(all(
                not(target_arch = "wasm32"),
                not(target_os = "android"),
                not(target_os = "ios")
            ))]
            {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter(t.filter_test_suite, &["json"])
                    .pick_file()
                {
                    match read_text_lossy(&path) {
                        Ok(txt) => self.apply_loaded_grader_suite(&txt),
                        Err(e) => self.status = lang.fmt_grader_load_error(&e),
                    }
                }
            }
            #[cfg(target_arch = "wasm32")]
            {
                crate::web_io::trigger_file_upload(
                    crate::web_io::UploadKind::TestSuite,
                    ".json",
                    false,
                    ctx.clone(),
                );
            }
        }
        if save_suite {
            #[cfg(all(
                not(target_arch = "wasm32"),
                not(target_os = "android"),
                not(target_os = "ios")
            ))]
            {
                if let Some(mut path) = rfd::FileDialog::new()
                    .add_filter(t.filter_test_suite, &["json"])
                    .set_file_name(t.default_suite_name)
                    .save_file()
                {
                    if path.extension().is_none() {
                        path.set_extension("json");
                    }
                    match fs::write(&path, self.grader_suite.to_json_pretty()) {
                        Ok(()) => self.status = t.status_suite_saved.into(),
                        Err(e) => self.status = lang.fmt_grader_save_error(&e.to_string()),
                    }
                }
            }
            #[cfg(target_arch = "wasm32")]
            {
                let json = self.grader_suite.to_json_pretty();
                match crate::web_io::download_text_file(
                    t.default_suite_name,
                    "application/json;charset=utf-8",
                    &json,
                ) {
                    Ok(()) => self.status = t.status_suite_saved.into(),
                    Err(e) => self.status = lang.fmt_grader_save_error(&e),
                }
            }
        }
        if export_class_html {
            #[cfg(all(
                not(target_arch = "wasm32"),
                not(target_os = "android"),
                not(target_os = "ios")
            ))]
            {
                let dialog = if self.exam_mode {
                    rfd::FileDialog::new()
                        .add_filter(t.filter_diagrams_exam, &["fprg", "flow"])
                        .add_filter(t.filter_all_files, &["*"])
                } else {
                    rfd::FileDialog::new()
                        .add_filter(t.filter_diagrams_all, &["fprg", "cpp", "flow"])
                        .add_filter(t.filter_fprg, &["fprg"])
                        .add_filter(t.filter_all_files, &["*"])
                };
                if let Some(files) = dialog.pick_files() {
                    if !files.is_empty() {
                        let mut rows = Vec::with_capacity(files.len());
                        for f in &files {
                            let display = f
                                .file_name()
                                .map(|n| n.to_string_lossy().into_owned())
                                .unwrap_or_else(|| f.display().to_string());
                            match load_student_program(f) {
                                Ok(prog) => {
                                    let rep = run_test_suite(&prog, &self.grader_suite);
                                    rows.push(WeightedStudentGradeRow::from_report(display, &rep));
                                }
                                Err(err) => {
                                    rows.push(WeightedStudentGradeRow::from_error(
                                        display,
                                        &self.grader_suite,
                                        err,
                                    ));
                                }
                            }
                        }
                        if let Some(mut out_path) = rfd::FileDialog::new()
                            .add_filter(t.filter_html_report, &["html"])
                            .set_file_name(t.default_class_report_name)
                            .save_file()
                        {
                            if out_path.extension().is_none() {
                                out_path.set_extension("html");
                            }
                            let html = export_weighted_class_html_report(&self.grader_suite, &rows);
                            match fs::write(&out_path, html) {
                                Ok(()) => {
                                    let fname =
                                        out_path.file_name().unwrap_or_default().to_string_lossy();
                                    self.status =
                                        lang.fmt_grader_class_html_saved(rows.len(), &fname);
                                }
                                Err(e) => {
                                    self.status = lang.fmt_grader_class_html_error(&e.to_string());
                                }
                            }
                        }
                    }
                }
            }
            #[cfg(target_arch = "wasm32")]
            {
                let accept = if self.exam_mode {
                    ".fprg,.flow"
                } else {
                    ".fprg,.cpp,.cc,.cxx,.flow"
                };
                crate::web_io::trigger_file_upload(
                    crate::web_io::UploadKind::ClassGradeFiles,
                    accept,
                    true,
                    ctx.clone(),
                );
            }
        }
        if run_now {
            let rep = run_test_suite(&self.program, &self.grader_suite);
            self.status = lang.fmt_grader_weighted_status(
                rep.passed,
                rep.total,
                rep.earned_points,
                rep.max_points,
                rep.score_percent(),
            );
            self.grader_report = Some(rep);
        }
        if !open {
            self.show_grader = false;
        }
    }

    pub(super) fn apply_loaded_grader_suite(&mut self, txt: &str) {
        let lang = self.lang;
        let t = lang.tr();
        match TestSuite::from_json(txt) {
            Ok(suite) => {
                self.grader_suite = suite;
                self.grader_report = None;
                self.grader_editing_opts = None;
                self.grader_edit_tol.clear();
                self.grader_edit_pattern.clear();
                self.grader_edit_exact.clear();
                self.status = t.status_suite_loaded.into();
            }
            Err(e) => self.status = lang.fmt_grader_load_error(&e),
        }
    }

    #[cfg(target_arch = "wasm32")]
    pub(super) fn grade_uploaded_class_files(&mut self, files: Vec<crate::web_io::UploadedFile>) {
        if files.is_empty() {
            return;
        }
        let lang = self.lang;
        let t = lang.tr();
        let mut rows = Vec::with_capacity(files.len());
        for f in files {
            let text = decode_text_lossy(&f.bytes);
            match parse_student_program(&f.name, &text) {
                Ok(prog) => {
                    let rep = run_test_suite(&prog, &self.grader_suite);
                    rows.push(WeightedStudentGradeRow::from_report(f.name, &rep));
                }
                Err(err) => {
                    rows.push(WeightedStudentGradeRow::from_error(
                        f.name,
                        &self.grader_suite,
                        err,
                    ));
                }
            }
        }
        let html = export_weighted_class_html_report(&self.grader_suite, &rows);
        match crate::web_io::download_text_file(
            t.default_class_report_name,
            "text/html;charset=utf-8",
            &html,
        ) {
            Ok(()) => {
                self.status =
                    lang.fmt_grader_class_html_saved(rows.len(), t.default_class_report_name);
            }
            Err(e) => {
                self.status = lang.fmt_grader_class_html_error(&e);
            }
        }
    }
}
