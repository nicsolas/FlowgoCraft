use crate::grader::{run_test_suite, TestCase, TestSuite};
use crate::model::read_text_lossy;
use crate::ui::FlowApp;
use eframe::egui::{self, Color32};
use std::fs;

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
        let mut remove_idx: Option<usize> = None;

        egui::Window::new(t.grader_title)
            .id(egui::Id::new("fg_grader_modal"))
            .collapsible(false)
            .open(&mut open)
            .default_width(580.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(t.grader_suite_title);
                    ui.add(
                        egui::TextEdit::singleline(&mut self.grader_suite.title)
                            .desired_width(220.0),
                    );
                    if ui.button(t.grader_load_btn).clicked() {
                        load_suite = true;
                    }
                    if ui.button(t.grader_save_btn).clicked() {
                        save_suite = true;
                    }
                });
                ui.separator();

                ui.label(egui::RichText::new(t.grader_cases_hdr).strong());
                egui::ScrollArea::vertical()
                    .id_salt("grader_cases_scroll")
                    .max_height(210.0)
                    .show(ui, |ui| {
                        for (idx, c) in self.grader_suite.cases.iter().enumerate() {
                            let res = self.grader_report.as_ref().and_then(|r| r.results.get(idx));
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
                                    },
                                );
                            });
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
                            .desired_width(110.0)
                            .hint_text(t.grader_name_hint),
                    );
                    ui.add(
                        egui::TextEdit::singleline(&mut self.grader_new_inputs)
                            .desired_width(150.0)
                            .hint_text(t.grader_inputs_hint),
                    );
                    ui.add(
                        egui::TextEdit::singleline(&mut self.grader_new_expected)
                            .desired_width(150.0)
                            .hint_text(t.grader_expected_hint),
                    );
                    if ui.button(t.add).clicked() && !self.grader_new_expected.trim().is_empty() {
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
                        self.grader_suite.cases.push(TestCase {
                            name,
                            inputs,
                            expected_contains,
                            expected_last_line: None,
                        });
                        self.grader_new_name.clear();
                        self.grader_new_inputs.clear();
                        self.grader_new_expected.clear();
                        self.grader_report = None;
                    }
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
                    if let Some(rep) = &self.grader_report {
                        let col = if rep.passed == rep.total && rep.total > 0 {
                            Color32::from_rgb(30, 145, 75)
                        } else {
                            Color32::from_rgb(195, 70, 35)
                        };
                        ui.label(
                            egui::RichText::new(lang.fmt_grader_outcome(rep.passed, rep.total))
                                .strong()
                                .color(col),
                        );
                    }
                });
                ui.add_space(4.0);
                ui.label(egui::RichText::new(t.grader_cli_tip).small().weak());
            });

        if let Some(idx) = remove_idx {
            self.grader_suite.cases.remove(idx);
            self.grader_report = None;
        }
        if load_suite {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter(t.filter_test_suite, &["json"])
                .pick_file()
            {
                match read_text_lossy(&path).and_then(|txt| TestSuite::from_json(&txt)) {
                    Ok(suite) => {
                        self.grader_suite = suite;
                        self.grader_report = None;
                        self.status = t.status_suite_loaded.into();
                    }
                    Err(e) => self.status = lang.fmt_grader_load_error(&e),
                }
            }
        }
        if save_suite {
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
        if run_now {
            let rep = run_test_suite(&self.program, &self.grader_suite);
            self.status = lang.fmt_grader_status(rep.passed, rep.total);
            self.grader_report = Some(rep);
        }
        if !open {
            self.show_grader = false;
        }
    }
}
