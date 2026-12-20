use crate::analyzer::DiagSeverity;
use crate::codegen::{generate_code, CodeLang, CodeTone};
use crate::eval::{ConsoleKind, TargetIndex, Value};
use crate::model::VarType;
use crate::theme::mix_color;
use crate::ui::i18n::Lang;
use crate::ui::{FlowApp, RightPanelTab};
use eframe::egui::{self, Align2, Color32, FontId, Pos2, Sense, Shape, Stroke, Vec2};

impl FlowApp {
    // =========================================================================
    // Pannello Destro (Variabili / Traccia / Codifica / Tartaruga + Console)
    // =========================================================================

    pub(super) fn render_right_panel(&mut self, ctx: &egui::Context) {
        if !self.show_right_panel {
            return;
        }
        let t = self.lang.tr();
        egui::SidePanel::right("fg_right_panel")
            .resizable(true)
            .default_width(430.0)
            .width_range(310.0..=700.0)
            .frame(
                egui::Frame::new()
                    .fill(self.palette.window)
                    .inner_margin(egui::Margin::same(6)),
            )
            .show(ctx, |ui| {
                // Selettore rapido del pannello superiore
                ui.horizontal(|ui| {
                    ui.selectable_value(
                        &mut self.right_layout,
                        RightPanelTab::Variables,
                        t.tab_variables,
                    );
                    ui.selectable_value(&mut self.right_layout, RightPanelTab::Trace, t.tab_trace);
                    if !self.exam_mode {
                        ui.selectable_value(
                            &mut self.right_layout,
                            RightPanelTab::Code,
                            t.tab_code,
                        );
                    }
                    ui.selectable_value(
                        &mut self.right_layout,
                        RightPanelTab::Turtle,
                        t.tab_turtle,
                    );
                    let diag_count = self.diagnostics.len();
                    let probs_label = if diag_count > 0 {
                        format!("{} ({diag_count})", t.tab_problems)
                    } else {
                        t.tab_problems.to_string()
                    };
                    ui.selectable_value(
                        &mut self.right_layout,
                        RightPanelTab::Problems,
                        probs_label,
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .small_button("✕")
                            .on_hover_text(t.close_panel_tooltip)
                            .clicked()
                        {
                            self.show_right_panel = false;
                        }
                    });
                });
                ui.separator();

                let total_h = ui.available_height();
                let top_h = if self.show_console {
                    (total_h * 0.50).max(180.0)
                } else {
                    total_h
                };

                egui::Frame::new()
                    .fill(self.palette.page)
                    .stroke(Stroke::new(1.0_f32, self.palette.page_border))
                    .inner_margin(egui::Margin::same(6))
                    .show(ui, |ui| {
                        ui.set_min_height(top_h);
                        ui.set_max_height(top_h);
                        match self.right_layout {
                            RightPanelTab::Variables => self.render_variable_watch(ui),
                            RightPanelTab::Trace => self.render_trace_table(ui),
                            RightPanelTab::Code if !self.exam_mode => {
                                self.render_source_code_viewer(ui)
                            }
                            RightPanelTab::Code => self.render_variable_watch(ui),
                            RightPanelTab::Turtle => self.render_turtle_viewer(ui),
                            RightPanelTab::Problems => self.render_problems_panel(ui),
                        }
                    });

                if self.show_console {
                    ui.add_space(6.0);
                    egui::Frame::new()
                        .fill(self.palette.page)
                        .stroke(Stroke::new(1.0_f32, self.palette.page_border))
                        .inner_margin(egui::Margin::same(6))
                        .show(ui, |ui| {
                            self.render_console_panel(ui);
                        });
                }
            });
    }

    /// Finestra Variabili autentica a schede colorate + File Virtuali (v3).
    pub(super) fn render_variable_watch(&mut self, ui: &mut egui::Ui) {
        let lang = self.lang;
        let t = lang.tr();
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(t.tab_variables)
                    .strong()
                    .color(self.palette.page_text),
            );
            if let Some(interp) = &self.interp {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new(lang.fmt_steps_badge(interp.steps))
                            .small()
                            .color(self.palette.page_text),
                    );
                });
            }
        });
        ui.separator();

        egui::ScrollArea::vertical()
            .id_salt("var_watch_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                // Sezione collassabile File Virtuali (per Open/Read/Write/Close)
                let live_vfiles: Vec<(String, String)> = if let Some(interp) = &self.interp {
                    interp.virtual_files_snapshot()
                } else {
                    self.virtual_files_preload
                        .iter()
                        .map(|(k, v)| (k.clone(), v.clone()))
                        .collect()
                };
                let vf_hdr = if live_vfiles.is_empty() {
                    t.vfiles_header.to_string()
                } else {
                    format!("{} ({})", t.vfiles_header, live_vfiles.len())
                };
                egui::CollapsingHeader::new(
                    egui::RichText::new(vf_hdr)
                        .strong()
                        .color(self.palette.page_text),
                )
                .id_salt("fg_vfiles_section")
                .default_open(!live_vfiles.is_empty())
                .show(ui, |ui| {
                    if live_vfiles.is_empty() {
                        ui.label(
                            egui::RichText::new(t.vfiles_empty)
                                .small()
                                .color(Color32::GRAY),
                        );
                    } else {
                        for (fname, content) in &live_vfiles {
                            egui::Frame::new()
                                .fill(Color32::from_rgb(244, 248, 252))
                                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(165, 185, 210)))
                                .corner_radius(3.0)
                                .inner_margin(egui::Margin::symmetric(6, 4))
                                .show(ui, |ui| {
                                    ui.set_min_width(ui.available_width());
                                    ui.label(
                                        egui::RichText::new(fname)
                                            .small()
                                            .strong()
                                            .monospace()
                                            .color(Color32::from_rgb(25, 65, 125)),
                                    );
                                    let preview = if content.is_empty() {
                                        "(vuoto)"
                                    } else {
                                        content.as_str()
                                    };
                                    ui.label(
                                        egui::RichText::new(preview)
                                            .small()
                                            .monospace()
                                            .color(Color32::BLACK),
                                    );
                                });
                            ui.add_space(3.0);
                        }
                    }
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new(t.vfiles_add_hdr)
                            .small()
                            .color(self.palette.page_text),
                    );
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.vfile_new_name)
                                .desired_width(130.0)
                                .hint_text(t.vfiles_name_hint),
                        );
                        if ui.small_button(t.vfiles_save_btn).clicked() {
                            let name = self.vfile_new_name.trim().to_string();
                            if !name.is_empty() {
                                let content = self.vfile_new_content.clone();
                                self.virtual_files_preload
                                    .insert(name.clone(), content.clone());
                                if let Some(interp) = self.interp.as_mut() {
                                    interp.set_virtual_file(name, content);
                                }
                                self.status = t.status_vfile_saved.into();
                            }
                        }
                    });
                    ui.add(
                        egui::TextEdit::multiline(&mut self.vfile_new_content)
                            .desired_width(f32::INFINITY)
                            .desired_rows(2)
                            .hint_text(t.vfiles_content_hint),
                    );
                });
                ui.separator();

                let Some(interp) = &self.interp else {
                    ui.add_space(12.0);
                    ui.label(
                        egui::RichText::new(t.vars_empty_hint)
                            .small()
                            .color(Color32::GRAY),
                    );
                    return;
                };

                // Sezione collassabile Call Stack (dal Main fino al frame ricorsivo/attivo)
                let stack_snapshot = interp.call_stack_snapshot();
                if !stack_snapshot.is_empty() {
                    let top_depth = stack_snapshot.len().saturating_sub(1);
                    egui::CollapsingHeader::new(
                        egui::RichText::new(lang.fmt_call_stack_header(stack_snapshot.len()))
                            .strong()
                            .color(self.palette.page_text),
                    )
                    .id_salt("fg_call_stack_section")
                    .default_open(true)
                    .show(ui, |ui| {
                        for snap in &stack_snapshot {
                            let is_active = snap.depth == top_depth;
                            let indent = (snap.depth.min(6) as f32) * 10.0;
                            let bg = if is_active {
                                Color32::from_rgb(220, 236, 255)
                            } else {
                                Color32::from_rgb(242, 245, 250)
                            };
                            let border = if is_active {
                                Color32::from_rgb(55, 115, 195)
                            } else {
                                Color32::from_rgb(175, 185, 200)
                            };
                            let fname = if snap.function_name.eq_ignore_ascii_case("Main") {
                                t.main_full.to_string()
                            } else {
                                snap.function_name.clone()
                            };
                            ui.horizontal(|ui| {
                                if indent > 0.0 {
                                    ui.add_space(indent);
                                }
                                egui::Frame::new()
                                    .fill(bg)
                                    .stroke(Stroke::new(
                                        if is_active { 1.3_f32 } else { 0.9_f32 },
                                        border,
                                    ))
                                    .corner_radius(4.0)
                                    .inner_margin(egui::Margin::symmetric(7, 4))
                                    .show(ui, |ui| {
                                        ui.set_min_width(ui.available_width());
                                        ui.horizontal(|ui| {
                                            let prefix = if snap.depth == 0 { "" } else { "↳ " };
                                            ui.label(
                                                egui::RichText::new(format!(
                                                    "{prefix}#{} {fname}",
                                                    snap.depth
                                                ))
                                                .small()
                                                .strong()
                                                .color(Color32::BLACK),
                                            );
                                            if is_active {
                                                ui.with_layout(
                                                    egui::Layout::right_to_left(
                                                        egui::Align::Center,
                                                    ),
                                                    |ui| {
                                                        egui::Frame::new()
                                                            .fill(Color32::from_rgb(45, 115, 200))
                                                            .corner_radius(3.0)
                                                            .inner_margin(egui::Margin::symmetric(
                                                                5, 1,
                                                            ))
                                                            .show(ui, |ui| {
                                                                ui.label(
                                                                    egui::RichText::new(
                                                                        t.call_stack_active_badge,
                                                                    )
                                                                    .size(10.0)
                                                                    .strong()
                                                                    .color(Color32::WHITE),
                                                                );
                                                            });
                                                    },
                                                );
                                            }
                                        });
                                        if snap.locals.is_empty() {
                                            ui.label(
                                                egui::RichText::new(t.call_stack_no_locals)
                                                    .small()
                                                    .color(Color32::DARK_GRAY),
                                            );
                                        } else {
                                            for (name, ty_lbl, val) in &snap.locals {
                                                ui.label(
                                                    egui::RichText::new(format!(
                                                        "{name} ({ty_lbl}) = {val}"
                                                    ))
                                                    .small()
                                                    .monospace()
                                                    .color(Color32::from_rgb(25, 35, 50)),
                                                );
                                            }
                                        }
                                    });
                            });
                            ui.add_space(3.0);
                        }
                    });
                    ui.separator();
                    ui.add_space(4.0);
                }

                for frame in interp.call_stack.iter().rev() {
                    let fname = if frame.func_name.eq_ignore_ascii_case("Main") {
                        t.main_full.to_string()
                    } else {
                        frame.func_name.clone()
                    };
                    egui::Frame::new()
                        .fill(Color32::from_rgb(179, 217, 255))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(80, 120, 175)))
                        .inner_margin(egui::Margin::symmetric(8, 5))
                        .show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            ui.vertical_centered(|ui| {
                                ui.label(
                                    egui::RichText::new(fname)
                                        .strong()
                                        .color(Color32::BLACK),
                                );
                            });
                        });
                    ui.add_space(8.0);

                    if frame.var_order.is_empty() {
                        ui.label(
                            egui::RichText::new(t.vars_none_declared)
                                .small()
                                .color(Color32::GRAY),
                        );
                    } else {
                        for key in &frame.var_order {
                            if let Some(entry) = frame.vars.get(key) {
                                let header_col = match entry.var_type {
                                    VarType::Integer => self.palette.integer,
                                    VarType::Real => self.palette.real,
                                    VarType::String => self.palette.string,
                                    VarType::Boolean => self.palette.boolean,
                                };
                                let border_col = mix_color(header_col, Color32::BLACK, 0.35);
                                egui::Frame::new()
                                    .fill(Color32::WHITE)
                                    .stroke(Stroke::new(1.2_f32, border_col))
                                    .show(ui, |ui| {
                                        ui.set_min_width(ui.available_width());
                                        egui::Frame::new()
                                            .fill(header_col)
                                            .inner_margin(egui::Margin::symmetric(8, 4))
                                            .show(ui, |ui| {
                                                ui.set_min_width(ui.available_width());
                                                ui.vertical_centered(|ui| {
                                                    ui.label(
                                                        egui::RichText::new(&entry.display_name)
                                                            .strong()
                                                            .color(Color32::WHITE),
                                                    );
                                                });
                                            });
                                        egui::Frame::new()
                                            .fill(Color32::WHITE)
                                            .inner_margin(egui::Margin::symmetric(8, 5))
                                            .show(ui, |ui| {
                                                ui.set_min_width(ui.available_width());
                                                let var_key =
                                                    entry.display_name.to_ascii_lowercase();
                                                let last_wr = interp.last_written.as_ref();
                                                let hl_bg = Color32::from_rgb(255, 232, 138);
                                                match &entry.value {
                                                    Value::Array(_, items) => {
                                                        for (idx, item) in items.iter().enumerate() {
                                                            let is_hl = matches!(
                                                                last_wr,
                                                                Some((k, TargetIndex::Array1D(i)))
                                                                    if k == &var_key && *i == idx
                                                            );
                                                            ui.horizontal(|ui| {
                                                                ui.label(
                                                                    egui::RichText::new(format!(
                                                                        "[{idx}]"
                                                                    ))
                                                                    .monospace()
                                                                    .color(Color32::GRAY),
                                                                );
                                                                let mut rt = egui::RichText::new(
                                                                    item.display_string(),
                                                                )
                                                                .color(Color32::BLACK);
                                                                if is_hl {
                                                                    rt = rt
                                                                        .strong()
                                                                        .background_color(hl_bg);
                                                                }
                                                                ui.label(rt);
                                                            });
                                                        }
                                                    }
                                                    Value::Matrix(_, grid) => {
                                                        let rows = grid.len();
                                                        let cols =
                                                            grid.first().map_or(0, Vec::len);
                                                        ui.label(
                                                            egui::RichText::new(
                                                                lang.fmt_matrix_dims(rows, cols),
                                                            )
                                                            .small()
                                                            .weak(),
                                                        );
                                                        egui::ScrollArea::horizontal()
                                                            .id_salt(format!(
                                                                "mat_scroll_{}",
                                                                entry.display_name
                                                            ))
                                                            .show(ui, |ui| {
                                                                egui::Grid::new(format!(
                                                                    "mat_grid_{}",
                                                                    entry.display_name
                                                                ))
                                                                .striped(true)
                                                                .spacing([6.0, 3.0])
                                                                .show(ui, |ui| {
                                                                    ui.label(
                                                                        egui::RichText::new("r\\c")
                                                                            .monospace()
                                                                            .small()
                                                                            .color(Color32::GRAY),
                                                                    );
                                                                    for c in 0..cols {
                                                                        ui.label(
                                                                            egui::RichText::new(
                                                                                format!("[{c}]"),
                                                                            )
                                                                            .monospace()
                                                                            .small()
                                                                            .strong()
                                                                            .color(
                                                                                Color32::DARK_GRAY,
                                                                            ),
                                                                        );
                                                                    }
                                                                    ui.end_row();
                                                                    for (r, row) in
                                                                        grid.iter().enumerate()
                                                                    {
                                                                        ui.label(
                                                                            egui::RichText::new(
                                                                                format!("[{r}]"),
                                                                            )
                                                                            .monospace()
                                                                            .small()
                                                                            .strong()
                                                                            .color(
                                                                                Color32::DARK_GRAY,
                                                                            ),
                                                                        );
                                                                        for (c, cell) in
                                                                            row.iter().enumerate()
                                                                        {
                                                                            let is_hl = matches!(
                                                                                last_wr,
                                                                                Some((k, TargetIndex::Matrix2D(rr, cc)))
                                                                                    if k == &var_key && *rr == r && *cc == c
                                                                            );
                                                                            let txt = match cell {
                                                                                Value::Unassigned(_) => {
                                                                                    "·".to_string()
                                                                                }
                                                                                other => other
                                                                                    .display_string(),
                                                                            };
                                                                            let col = if matches!(
                                                                                cell,
                                                                                Value::Unassigned(_)
                                                                            ) {
                                                                                Color32::GRAY
                                                                            } else {
                                                                                Color32::BLACK
                                                                            };
                                                                            let mut rt =
                                                                                egui::RichText::new(
                                                                                    txt,
                                                                                )
                                                                                .monospace()
                                                                                .color(col);
                                                                            if is_hl {
                                                                                rt = rt
                                                                                    .strong()
                                                                                    .background_color(
                                                                                        hl_bg,
                                                                                    );
                                                                            }
                                                                            ui.label(rt);
                                                                        }
                                                                        ui.end_row();
                                                                    }
                                                                });
                                                            });
                                                    }
                                                    other => {
                                                        let is_hl = matches!(
                                                            last_wr,
                                                            Some((k, TargetIndex::Scalar))
                                                                if k == &var_key
                                                        );
                                                        let mut rt = egui::RichText::new(
                                                            other.display_string(),
                                                        )
                                                        .color(Color32::BLACK);
                                                        if is_hl {
                                                            rt = rt
                                                                .strong()
                                                                .background_color(hl_bg);
                                                        }
                                                        ui.label(rt);
                                                    }
                                                }
                                            });
                                    });
                                ui.add_space(6.0);
                            }
                        }
                    }
                    ui.add_space(6.0);
                }
            });
    }

    /// Tabella di Traccia automatica passo-passo (Trace Table) con esportazione CSV.
    pub(super) fn render_trace_table(&mut self, ui: &mut egui::Ui) {
        let lang = self.lang;
        let t = lang.tr();
        let mut do_export_csv = false;
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(t.trace_title).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let has_rows = self
                    .interp
                    .as_ref()
                    .is_some_and(|i| !i.trace_log.is_empty());
                if ui
                    .add_enabled(has_rows, egui::Button::new(t.trace_export_csv).small())
                    .clicked()
                {
                    do_export_csv = true;
                }
                if let Some(interp) = &self.interp {
                    ui.label(
                        egui::RichText::new(lang.fmt_trace_rows(interp.trace_log.len()))
                            .small()
                            .weak(),
                    );
                }
            });
        });
        ui.separator();
        if do_export_csv {
            self.export_trace_csv();
        }
        let Some(interp) = &self.interp else {
            ui.label(egui::RichText::new(t.trace_empty_run_hint).small().weak());
            return;
        };
        if interp.trace_log.is_empty() {
            ui.label(egui::RichText::new(t.trace_no_steps_yet).small().weak());
            return;
        }
        let mut var_cols: Vec<String> = Vec::new();
        for row in &interp.trace_log {
            for (n, _) in &row.vars {
                if !var_cols.iter().any(|c| c.eq_ignore_ascii_case(n)) {
                    var_cols.push(n.clone());
                }
            }
        }
        egui::ScrollArea::both()
            .id_salt("trace_table_scroll")
            .auto_shrink([false, false])
            .stick_to_bottom(true)
            .show(ui, |ui| {
                egui::Grid::new("trace_table_grid")
                    .striped(true)
                    .spacing([10.0, 4.0])
                    .show(ui, |ui| {
                        ui.label(egui::RichText::new("#").strong().small());
                        ui.label(egui::RichText::new(t.trace_col_stmt).strong().small());
                        for col in &var_cols {
                            ui.label(egui::RichText::new(col).strong().small().monospace());
                        }
                        ui.label(egui::RichText::new(t.trace_col_output).strong().small());
                        ui.end_row();

                        for row in &interp.trace_log {
                            ui.label(egui::RichText::new(row.step.to_string()).small().weak());
                            ui.label(egui::RichText::new(&row.stmt_text).small().monospace());
                            for col in &var_cols {
                                let v = row
                                    .vars
                                    .iter()
                                    .find(|(n, _)| n.eq_ignore_ascii_case(col))
                                    .map(|(_, v)| v.as_str())
                                    .unwrap_or("");
                                ui.label(egui::RichText::new(v).small().monospace());
                            }
                            ui.label(
                                egui::RichText::new(&row.output)
                                    .small()
                                    .color(Color32::from_rgb(25, 115, 60)),
                            );
                            ui.end_row();
                        }
                    });
            });
    }

    /// Finestra Codifica Sorgente autentica.
    pub(super) fn render_source_code_viewer(&mut self, ui: &mut egui::Ui) {
        let lang = self.lang;
        let t = lang.tr();
        let lines = generate_code(&self.program, self.code_lang);
        let is_en = self.lang == Lang::En;
        ui.horizontal(|ui| {
            egui::ComboBox::from_id_salt("code_lang_cb")
                .selected_text(self.code_lang.label_localized(is_en))
                .width(115.0)
                .show_ui(ui, |ui| {
                    for cl in CodeLang::ALL {
                        ui.selectable_value(&mut self.code_lang, cl, cl.label_localized(is_en));
                    }
                });
            ui.toggle_value(&mut self.code_line_numbers, "#")
                .on_hover_text(t.code_line_nums_tip);
            ui.toggle_value(&mut self.code_colored, t.code_colors)
                .on_hover_text(t.code_colors_tip);
            ui.toggle_value(&mut self.code_spaced, t.code_spaced)
                .on_hover_text(t.code_spaced_tip);
            if ui.small_button(t.copy).clicked() {
                let full: String = lines
                    .iter()
                    .map(|l| l.text.as_str())
                    .collect::<Vec<_>>()
                    .join("\n");
                ui.ctx().copy_text(full);
                self.status = lang.fmt_code_copied(self.code_lang.label_localized(is_en));
            }
        });
        ui.separator();

        let exec_id = self.interp.as_ref().and_then(|i| i.current_stmt_id);
        let sel_id = self.selected_stmt;

        egui::ScrollArea::both()
            .id_salt("code_viewer_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for (idx, line) in lines.iter().enumerate() {
                    let is_exec = exec_id.is_some() && line.stmt_id == exec_id;
                    let is_sel = sel_id.is_some() && line.stmt_id == sel_id;

                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        if self.code_line_numbers {
                            egui::Frame::new()
                                .fill(self.palette.line_numbers_bg)
                                .inner_margin(egui::Margin::symmetric(5, 1))
                                .show(ui, |ui| {
                                    ui.label(
                                        egui::RichText::new(format!("{:>3}", idx + 1))
                                            .monospace()
                                            .small()
                                            .color(self.palette.line_numbers_text),
                                    );
                                });
                        }
                        let bg = if is_exec {
                            Some((self.palette.executing, self.palette.executing_border))
                        } else if self.code_colored {
                            match line.tone {
                                CodeTone::Plain => None,
                                CodeTone::Terminator => {
                                    Some((self.palette.terminator, self.palette.terminator_border))
                                }
                                CodeTone::Declare => {
                                    Some((self.palette.declare, self.palette.declare_border))
                                }
                                CodeTone::Assign => {
                                    Some((self.palette.assign, self.palette.assign_border))
                                }
                                CodeTone::Input => {
                                    Some((self.palette.input, self.palette.input_border))
                                }
                                CodeTone::Output => {
                                    Some((self.palette.output, self.palette.output_border))
                                }
                                CodeTone::Decision => {
                                    Some((self.palette.decision, self.palette.decision_border))
                                }
                                CodeTone::Loop => {
                                    Some((self.palette.loop_fill, self.palette.loop_border))
                                }
                                CodeTone::Call => {
                                    Some((self.palette.call_fill, self.palette.call_border))
                                }
                                CodeTone::Comment => {
                                    Some((self.palette.comment_fill, self.palette.comment_border))
                                }
                            }
                        } else {
                            None
                        };

                        if let Some((fill, border)) = bg {
                            let stroke = if is_sel {
                                Stroke::new(1.8_f32, self.palette.selected)
                            } else {
                                Stroke::new(0.8_f32, border)
                            };
                            let resp = egui::Frame::new()
                                .fill(fill)
                                .stroke(stroke)
                                .inner_margin(egui::Margin::symmetric(5, 1))
                                .show(ui, |ui| {
                                    ui.label(
                                        egui::RichText::new(&line.text)
                                            .monospace()
                                            .color(Color32::BLACK),
                                    );
                                })
                                .response;
                            if resp.clicked() {
                                if let Some(sid) = line.stmt_id {
                                    self.selected_stmt = Some(sid);
                                }
                            }
                        } else {
                            ui.label(
                                egui::RichText::new(&line.text)
                                    .monospace()
                                    .color(self.palette.page_text),
                            );
                        }
                    });
                    if self.code_spaced {
                        ui.add_space(2.0);
                    }
                }
            });
    }

    /// Finestra Grafica Tartaruga vettoriale.
    pub(super) fn render_turtle_viewer(&self, ui: &mut egui::Ui) {
        let t = self.lang.tr();
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(t.turtle_title)
                    .strong()
                    .color(self.palette.page_text),
            );
            if let Some(interp) = &self.interp {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new(format!(
                            "({:.0}, {:.0}) · {:.0}°",
                            interp.turtle.x, interp.turtle.y, interp.turtle.angle_deg
                        ))
                        .small()
                        .color(Color32::GRAY),
                    );
                });
            }
        });
        ui.separator();

        let avail = ui.available_size();
        let (rect, _) = ui.allocate_exact_size(avail.max(Vec2::new(120.0, 120.0)), Sense::hover());
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 0.0, Color32::WHITE);

        let c = rect.center();
        let axis_col = Color32::from_rgb(232, 236, 242);
        painter.line_segment(
            [Pos2::new(rect.left(), c.y), Pos2::new(rect.right(), c.y)],
            Stroke::new(1.0_f32, axis_col),
        );
        painter.line_segment(
            [Pos2::new(c.x, rect.top()), Pos2::new(c.x, rect.bottom())],
            Stroke::new(1.0_f32, axis_col),
        );

        let Some(interp) = &self.interp else {
            painter.text(
                c,
                Align2::CENTER_CENTER,
                t.turtle_empty_hint,
                FontId::proportional(12.0),
                Color32::GRAY,
            );
            return;
        };

        let mut max_ext = 140.0_f64;
        for seg in &interp.turtle.segments {
            max_ext = max_ext
                .max(seg.x1.abs())
                .max(seg.y1.abs())
                .max(seg.x2.abs())
                .max(seg.y2.abs());
        }
        max_ext = max_ext
            .max(interp.turtle.x.abs())
            .max(interp.turtle.y.abs());
        let scale = ((rect.width().min(rect.height()) * 0.44) as f64 / max_ext).min(1.5);
        let to_screen = |x: f64, y: f64| -> Pos2 {
            Pos2::new(c.x + (x * scale) as f32, c.y - (y * scale) as f32)
        };

        for seg in &interp.turtle.segments {
            painter.line_segment(
                [to_screen(seg.x1, seg.y1), to_screen(seg.x2, seg.y2)],
                Stroke::new(1.8_f32, Color32::from_rgb(35, 110, 65)),
            );
        }

        let tp = to_screen(interp.turtle.x, interp.turtle.y);
        let rad = interp.turtle.angle_deg.to_radians() as f32;
        let dir = Vec2::new(rad.cos(), -rad.sin());
        let side = Vec2::new(-dir.y, dir.x);
        painter.add(Shape::convex_polygon(
            vec![
                tp + dir * 10.0,
                tp - dir * 6.0 + side * 6.0,
                tp - dir * 6.0 - side * 6.0,
            ],
            Color32::from_rgb(46, 160, 72),
            Stroke::new(1.2_f32, Color32::from_rgb(20, 80, 35)),
        ));
    }

    /// Console di esecuzione con fumetti + input inline in basso.
    pub(super) fn render_console_panel(&mut self, ui: &mut egui::Ui) {
        let lang = self.lang;
        let t = lang.tr();
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(t.console_title)
                    .strong()
                    .color(self.palette.page_text),
            );
            ui.separator();
            ui.selectable_value(&mut self.chat_mode, true, t.console_bubbles);
            ui.selectable_value(&mut self.chat_mode, false, t.console_text);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button(t.clear).clicked() {
                    if let Some(i) = self.interp.as_mut() {
                        i.console.clear();
                    }
                }
                if ui.small_button(t.copy).clicked() {
                    if let Some(i) = &self.interp {
                        let txt: String = i
                            .console
                            .iter()
                            .map(|e| e.text.as_str())
                            .collect::<Vec<_>>()
                            .join("\n");
                        ui.ctx().copy_text(txt);
                        self.status = t.status_console_copied.into();
                    }
                }
            });
        });
        ui.separator();

        let waiting = self.interp.as_ref().and_then(|i| i.pending_input.clone());
        let mobile = crate::ui::mobile::is_mobile_layout(ui.ctx().screen_rect().width());

        // Su mobile/Android mostra la barra di input in alto (sopra la tastiera virtuale)
        if mobile && waiting.is_some() {
            if let Some(err) = &self.console_input_error {
                ui.label(
                    egui::RichText::new(err)
                        .small()
                        .color(Color32::from_rgb(220, 65, 65)),
                );
            }
            let mut submit_now = false;
            ui.horizontal(|ui| {
                let hint = if let Some(req) = &waiting {
                    lang.fmt_console_input_hint(&req.var_name, req.var_type)
                } else {
                    t.console_idle_hint.into()
                };
                let edit = ui.add(
                    egui::TextEdit::singleline(&mut self.console_input)
                        .desired_width((ui.available_width() - 92.0).max(120.0))
                        .hint_text(hint),
                );
                if self.console_focus_needed {
                    edit.request_focus();
                    self.console_focus_needed = false;
                }
                if edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    submit_now = true;
                }
                let send_lbl = if lang.is_en() {
                    "Send ⬆"
                } else {
                    "Invia ⬆"
                };
                if ui
                    .add(
                        egui::Button::new(
                            egui::RichText::new(send_lbl).color(Color32::WHITE).strong(),
                        )
                        .fill(Color32::from_rgb(38, 152, 82))
                        .min_size(Vec2::new(82.0, 38.0)),
                    )
                    .clicked()
                {
                    submit_now = true;
                }
            });
            if submit_now {
                self.submit_console_input();
            }
            ui.separator();
        }

        let input_area_h = if mobile {
            8.0
        } else if self.console_input_error.is_some() {
            60.0
        } else {
            38.0
        };
        let scroll_h = (ui.available_height() - input_area_h).max(60.0);

        egui::ScrollArea::vertical()
            .id_salt("fg_console_scroll")
            .max_height(scroll_h)
            .stick_to_bottom(true)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let Some(interp) = &self.interp else {
                    ui.label(
                        egui::RichText::new(t.console_start_hint)
                            .small()
                            .color(Color32::GRAY),
                    );
                    return;
                };
                if interp.console.is_empty() && waiting.is_none() {
                    ui.label(
                        egui::RichText::new(t.console_no_output)
                            .small()
                            .color(Color32::GRAY),
                    );
                }
                for entry in &interp.console {
                    if self.chat_mode {
                        let (fill, border, text_col, right_aligned) = match entry.kind {
                            ConsoleKind::Output => (
                                self.palette.output,
                                self.palette.output_border,
                                self.palette.output_text,
                                false,
                            ),
                            ConsoleKind::Input => (
                                self.palette.input,
                                self.palette.input_border,
                                self.palette.input_text,
                                true,
                            ),
                            ConsoleKind::Error => (
                                self.palette.error_fill,
                                Color32::from_rgb(120, 20, 20),
                                self.palette.error_text,
                                false,
                            ),
                        };
                        let layout = if right_aligned {
                            egui::Layout::right_to_left(egui::Align::Min)
                        } else {
                            egui::Layout::left_to_right(egui::Align::Min)
                        };
                        ui.with_layout(layout, |ui| {
                            let resp = egui::Frame::new()
                                .fill(fill)
                                .stroke(Stroke::new(1.0_f32, border))
                                .inner_margin(egui::Margin::symmetric(10, 6))
                                .show(ui, |ui| {
                                    ui.set_max_width((ui.available_width() - 28.0).max(120.0));
                                    ui.label(egui::RichText::new(&entry.text).color(text_col));
                                })
                                .response;
                            let r = resp.rect;
                            let painter = ui.painter();
                            let tail = if right_aligned {
                                vec![
                                    Pos2::new(r.right(), r.top() + 6.0),
                                    Pos2::new(r.right() + 7.0, r.top() + 10.0),
                                    Pos2::new(r.right(), r.top() + 14.0),
                                ]
                            } else {
                                vec![
                                    Pos2::new(r.left(), r.top() + 6.0),
                                    Pos2::new(r.left() - 7.0, r.top() + 10.0),
                                    Pos2::new(r.left(), r.top() + 14.0),
                                ]
                            };
                            painter.add(Shape::convex_polygon(
                                tail,
                                fill,
                                Stroke::new(1.0_f32, border),
                            ));
                        });
                        ui.add_space(4.0);
                    } else {
                        let (prefix, col) = match entry.kind {
                            ConsoleKind::Input => ("> ", self.palette.integer),
                            ConsoleKind::Output => ("", self.palette.page_text),
                            ConsoleKind::Error => (t.console_err_prefix, self.palette.error_fill),
                        };
                        ui.label(
                            egui::RichText::new(format!("{prefix}{}", entry.text))
                                .monospace()
                                .color(col),
                        );
                    }
                }
            });

        if !mobile {
            ui.separator();
            if let Some(err) = &self.console_input_error {
                ui.label(
                    egui::RichText::new(err)
                        .small()
                        .color(Color32::from_rgb(190, 40, 40)),
                );
            }
            let mut submit_now = false;
            ui.horizontal(|ui| {
                let hint = if let Some(req) = &waiting {
                    lang.fmt_console_input_hint(&req.var_name, req.var_type)
                } else {
                    t.console_idle_hint.into()
                };
                let edit = ui.add_enabled(
                    waiting.is_some(),
                    egui::TextEdit::singleline(&mut self.console_input)
                        .desired_width((ui.available_width() - 48.0).max(80.0))
                        .hint_text(hint),
                );
                if self.console_focus_needed && waiting.is_some() {
                    edit.request_focus();
                    self.console_focus_needed = false;
                }
                if waiting.is_some()
                    && edit.lost_focus()
                    && ui.input(|i| i.key_pressed(egui::Key::Enter))
                {
                    submit_now = true;
                }
                if ui
                    .add_enabled(
                        waiting.is_some(),
                        egui::Button::new("⬆").min_size(Vec2::new(34.0, 24.0)),
                    )
                    .on_hover_text(t.console_send_tip)
                    .clicked()
                {
                    submit_now = true;
                }
            });
            if submit_now {
                self.submit_console_input();
            }
        }
    }

    /// Scheda Problemi (analisi statica live con salto diretto al blocco).
    pub(super) fn render_problems_panel(&mut self, ui: &mut egui::Ui) {
        let lang = self.lang;
        let t = lang.tr();
        let err_cnt = self
            .diagnostics
            .iter()
            .filter(|d| d.severity == DiagSeverity::Error)
            .count();
        let warn_cnt = self
            .diagnostics
            .iter()
            .filter(|d| d.severity == DiagSeverity::Warning)
            .count();

        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(t.problems_title)
                    .strong()
                    .color(self.palette.page_text),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    egui::RichText::new(lang.fmt_problems_badge(err_cnt, warn_cnt))
                        .small()
                        .color(Color32::GRAY),
                );
            });
        });
        ui.separator();

        if self.diagnostics.is_empty() {
            ui.add_space(12.0);
            ui.label(
                egui::RichText::new(t.problems_none)
                    .small()
                    .color(Color32::from_rgb(35, 130, 70)),
            );
            return;
        }

        ui.label(
            egui::RichText::new(t.problems_click_hint)
                .small()
                .color(Color32::GRAY),
        );
        ui.add_space(4.0);

        let mut jump_target: Option<(String, Option<usize>)> = None;
        egui::ScrollArea::vertical()
            .id_salt("problems_list_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for diag in &self.diagnostics {
                    let is_err = diag.severity == DiagSeverity::Error;
                    let (badge, bg, border) = if is_err {
                        (
                            "ERR",
                            Color32::from_rgb(255, 236, 236),
                            Color32::from_rgb(210, 65, 65),
                        )
                    } else {
                        (
                            "WARN",
                            Color32::from_rgb(255, 247, 224),
                            Color32::from_rgb(215, 145, 30),
                        )
                    };
                    let msg = if lang.is_en() {
                        &diag.message_en
                    } else {
                        &diag.message_it
                    };
                    let resp = egui::Frame::new()
                        .fill(bg)
                        .stroke(Stroke::new(1.0_f32, border))
                        .corner_radius(4.0)
                        .inner_margin(egui::Margin::symmetric(7, 5))
                        .show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(badge).size(10.0).strong().color(border),
                                );
                                ui.label(
                                    egui::RichText::new(format!(
                                        "[{} · {}]",
                                        diag.func_name, diag.code
                                    ))
                                    .small()
                                    .monospace()
                                    .color(Color32::DARK_GRAY),
                                );
                            });
                            ui.label(egui::RichText::new(msg).small().color(Color32::BLACK));
                        })
                        .response
                        .interact(Sense::click());
                    if resp.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    if resp.clicked() {
                        jump_target = Some((diag.func_name.clone(), diag.stmt_id));
                    }
                    ui.add_space(4.0);
                }
            });

        if let Some((func_name, stmt_id)) = jump_target {
            self.jump_to_block(&func_name, stmt_id);
        }
    }
}
