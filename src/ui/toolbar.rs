use crate::analyzer::DiagSeverity;
use crate::model::Program;
use crate::ui::i18n::Lang;
use crate::ui::{ExecutionSpeed, FlowApp, RightPanelTab};
use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Sense, Shape, Stroke, Vec2};

impl FlowApp {
    // =========================================================================
    // Rendering barra dei menu e toolbar vettoriale
    // =========================================================================

    pub(super) fn render_top_chrome(&mut self, ctx: &egui::Context) {
        let lang = self.lang;
        let t = lang.tr();
        let mut switch_lang: Option<Lang> = None;

        egui::TopBottomPanel::top("fg_menubar")
            .frame(
                egui::Frame::new()
                    .fill(self.palette.window)
                    .inner_margin(egui::Margin::symmetric(8, 3)),
            )
            .show(ctx, |ui| {
                // Riga 1: Barra del menù classica Flowgorithm
                ui.horizontal(|ui| {
                    ui.menu_button(t.menu_file, |ui| {
                        if ui.button(t.menu_new).clicked() {
                            self.new_diagram();
                            ui.close();
                        }
                        if ui.button(t.menu_open).clicked() {
                            self.open_file(ctx);
                            ui.close();
                        }
                        if !self.exam_mode {
                            if ui.button(t.menu_import_cpp).clicked() {
                                self.import_cpp_file(ctx);
                                ui.close();
                            }
                            if ui.button(t.menu_import_py).clicked() {
                                self.import_py_file(ctx);
                                ui.close();
                            }
                            ui.menu_button(t.menu_examples, |ui| {
                                if ui.button(t.ex_even_odd_menu).clicked() {
                                    self.load_example(
                                        Program::example_even_odd(),
                                        t.ex_even_odd_lbl,
                                        false,
                                    );
                                    ui.close();
                                }
                                if ui.button(t.ex_sum_menu).clicked() {
                                    self.load_example(
                                        Program::example_sum_loop(),
                                        t.ex_sum_lbl,
                                        false,
                                    );
                                    ui.close();
                                }
                                if ui.button(t.ex_max_menu).clicked() {
                                    self.load_example(
                                        Program::example_max_of_n(),
                                        t.ex_max_lbl,
                                        false,
                                    );
                                    ui.close();
                                }
                                if ui.button(t.ex_array_avg_menu).clicked() {
                                    self.load_example(
                                        Program::example_array_average(),
                                        t.ex_array_avg_lbl,
                                        false,
                                    );
                                    ui.close();
                                }
                                if ui.button(t.ex_matrix_menu).clicked() {
                                    self.load_example(
                                        Program::example_matrix_2d(),
                                        t.ex_matrix_lbl,
                                        false,
                                    );
                                    ui.close();
                                }
                                if ui.button(t.ex_turtle_menu).clicked() {
                                    self.load_example(
                                        Program::example_turtle_star(),
                                        t.ex_turtle_lbl,
                                        true,
                                    );
                                    ui.close();
                                }
                            });
                        }
                        ui.separator();
                        if ui.button(t.menu_save).clicked() {
                            self.save_file(false);
                            ui.close();
                        }
                        if ui.button(t.menu_save_as).clicked() {
                            self.save_file(true);
                            ui.close();
                        }
                        ui.separator();
                        if ui.button(t.menu_export_svg).clicked() {
                            self.export_svg();
                            ui.close();
                        }
                        if ui.button(t.menu_export_html).clicked() {
                            self.export_html_report();
                            ui.close();
                        }
                        if !self.exam_mode && ui.button(t.menu_copy_share_link).clicked() {
                            self.copy_shareable_link(ctx);
                            ui.close();
                        }
                        #[cfg(all(
                            not(target_arch = "wasm32"),
                            not(target_os = "android"),
                            not(target_os = "ios")
                        ))]
                        {
                            ui.separator();
                            if ui.button(t.menu_exit).clicked() {
                                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                            }
                        }
                    });

                    ui.menu_button(t.menu_edit, |ui| {
                        if ui
                            .add_enabled(
                                !self.undo_stack.is_empty(),
                                egui::Button::new(t.menu_undo),
                            )
                            .clicked()
                        {
                            self.undo();
                            ui.close();
                        }
                        if ui
                            .add_enabled(
                                !self.redo_stack.is_empty(),
                                egui::Button::new(t.menu_redo),
                            )
                            .clicked()
                        {
                            self.redo();
                            ui.close();
                        }
                        ui.separator();
                        let has_sel = self.selected_stmt.is_some();
                        if ui
                            .add_enabled(has_sel, egui::Button::new(t.menu_cut))
                            .clicked()
                        {
                            self.cut_selected();
                            ui.close();
                        }
                        if ui
                            .add_enabled(has_sel, egui::Button::new(t.menu_copy))
                            .clicked()
                        {
                            self.copy_selected();
                            ui.close();
                        }
                        if ui
                            .add_enabled(has_sel, egui::Button::new(t.menu_delete))
                            .clicked()
                        {
                            self.delete_selected();
                            ui.close();
                        }
                        ui.separator();
                        if ui.button(t.menu_find_block).clicked() {
                            self.show_find_dialog = true;
                            ui.close();
                        }
                        if ui.button(t.menu_rename_var).clicked() {
                            self.open_rename_dialog();
                            ui.close();
                        }
                    });

                    ui.menu_button(t.menu_program, |ui| {
                        if ui.button(t.menu_run).clicked() {
                            self.start_or_resume_run();
                            ui.close();
                        }
                        if ui.button(t.menu_step).clicked() {
                            self.step_once();
                            ui.close();
                        }
                        let can_back = self
                            .interp
                            .as_ref()
                            .is_some_and(crate::eval::Interpreter::can_step_back);
                        if ui
                            .add_enabled(can_back, egui::Button::new(t.menu_step_back))
                            .clicked()
                        {
                            self.step_back();
                            ui.close();
                        }
                        if ui.button(t.menu_pause).clicked() {
                            self.pause_execution();
                            ui.close();
                        }
                        if ui.button(t.menu_stop).clicked() {
                            self.stop_execution();
                            ui.close();
                        }
                        ui.separator();
                        ui.menu_button(t.menu_speed, |ui| {
                            for sp in [
                                ExecutionSpeed::Instant,
                                ExecutionSpeed::Fast,
                                ExecutionSpeed::Normal,
                                ExecutionSpeed::Slow,
                            ] {
                                if ui
                                    .selectable_label(self.speed == sp, lang.speed(sp))
                                    .clicked()
                                {
                                    self.speed = sp;
                                    ui.close();
                                }
                            }
                        });
                        if ui.button(t.menu_clear_breakpoints).clicked() {
                            let n = self.program.remove_all_breakpoints();
                            self.status = lang.fmt_breakpoints_removed(n);
                            ui.close();
                        }
                        ui.separator();
                        if ui.button(t.menu_new_func).clicked() {
                            self.open_new_function_editor();
                            ui.close();
                        }
                        if ui.button(t.menu_manage_funcs).clicked() {
                            self.show_func_manager = true;
                            ui.close();
                        }
                        ui.separator();
                        if ui.button(t.menu_program_info).clicked() {
                            self.show_program_info = true;
                            ui.close();
                        }
                        if ui.button(t.menu_grader).clicked() {
                            self.show_grader = true;
                            ui.close();
                        }
                    });

                    ui.menu_button(t.menu_appearance, |ui| {
                        if ui.button(t.menu_zoom_in).clicked() {
                            self.zoom = (self.zoom + 0.15).min(2.0);
                            ui.close();
                        }
                        if ui.button(t.menu_zoom_out).clicked() {
                            self.zoom = (self.zoom - 0.15).max(0.5);
                            ui.close();
                        }
                        if ui.button(t.menu_zoom_reset).clicked() {
                            self.zoom = 1.0;
                            ui.close();
                        }
                        if ui.button(t.menu_zoom_fit).clicked() {
                            self.zoom_to_fit();
                            ui.close();
                        }
                        if ui
                            .checkbox(&mut self.show_minimap, t.menu_show_minimap)
                            .clicked()
                        {
                            ui.close();
                        }
                        ui.separator();
                        if ui.button(t.menu_choose_theme).clicked() {
                            self.show_theme_picker = true;
                            ui.close();
                        }
                        if ui.button(t.menu_edit_theme).clicked() {
                            self.show_theme_editor = true;
                            ui.close();
                        }
                        if ui.button(t.menu_import_schemes).clicked() {
                            self.import_schemes_dialog(ctx);
                            ui.close();
                        }
                        ui.separator();
                        ui.menu_button(t.menu_language, |ui| {
                            if ui
                                .selectable_label(self.lang == Lang::It, "Italiano (IT)")
                                .clicked()
                            {
                                switch_lang = Some(Lang::It);
                                ui.close();
                            }
                            if ui
                                .selectable_label(self.lang == Lang::En, "English (EN)")
                                .clicked()
                            {
                                switch_lang = Some(Lang::En);
                                ui.close();
                            }
                        });
                    });

                    ui.menu_button(t.menu_tools, |ui| {
                        ui.menu_button(t.menu_layout, |ui| {
                            if ui.button(t.layout_diagram_only).clicked() {
                                self.show_right_panel = false;
                                ui.close();
                            }
                            if ui.button(t.layout_vars_console).clicked() {
                                self.show_right_panel = true;
                                self.show_variables = true;
                                self.show_console = true;
                                self.right_layout = RightPanelTab::Variables;
                                ui.close();
                            }
                            if !self.exam_mode && ui.button(t.layout_code_console).clicked() {
                                self.show_right_panel = true;
                                self.show_code = true;
                                self.show_console = true;
                                self.right_layout = RightPanelTab::Code;
                                ui.close();
                            }
                            if ui.button(t.layout_turtle_console).clicked() {
                                self.show_right_panel = true;
                                self.show_turtle = true;
                                self.show_console = true;
                                self.right_layout = RightPanelTab::Turtle;
                                ui.close();
                            }
                        });
                        ui.separator();
                        if ui
                            .checkbox(&mut self.show_variables, t.win_variables)
                            .clicked()
                            && self.show_variables
                        {
                            self.show_right_panel = true;
                            self.right_layout = RightPanelTab::Variables;
                        }
                        if ui.checkbox(&mut self.show_console, t.win_console).clicked()
                            && self.show_console
                        {
                            self.show_right_panel = true;
                        }
                        if !self.exam_mode
                            && ui.checkbox(&mut self.show_code, t.win_code).clicked()
                            && self.show_code
                        {
                            self.show_right_panel = true;
                            self.right_layout = RightPanelTab::Code;
                        }
                        if ui.checkbox(&mut self.show_turtle, t.win_turtle).clicked()
                            && self.show_turtle
                        {
                            self.show_right_panel = true;
                            self.right_layout = RightPanelTab::Turtle;
                        }
                        ui.separator();
                        let mut exam_checked = self.exam_mode;
                        let exam_resp = ui.add_enabled(
                            !self.exam_locked,
                            egui::Checkbox::new(&mut exam_checked, t.exam_mode_checkbox),
                        );
                        if self.exam_locked {
                            exam_resp.on_disabled_hover_text(t.exam_mode_locked_hover);
                        } else if exam_resp.clicked() {
                            self.set_exam_mode(ctx, exam_checked);
                            ui.close();
                        }
                        ui.separator();
                        if ui.button(t.menu_tools_export_svg).clicked() {
                            self.export_svg();
                            ui.close();
                        }
                    });

                    ui.menu_button(t.menu_help, |ui| {
                        if ui.button(t.menu_quick_guide).clicked() {
                            self.show_help = true;
                            ui.close();
                        }
                        #[cfg(all(
                            not(target_arch = "wasm32"),
                            not(target_os = "android"),
                            not(target_os = "ios")
                        ))]
                        if !self.exam_mode && ui.button(t.menu_check_updates).clicked() {
                            self.start_update_check(true);
                            ui.close();
                        }
                        if ui.button(t.menu_about).clicked() {
                            self.show_about = true;
                            ui.close();
                        }
                        #[cfg(all(
                            not(target_arch = "wasm32"),
                            not(target_os = "android"),
                            not(target_os = "ios")
                        ))]
                        if !self.exam_mode {
                            ui.separator();
                            if ui.button(t.menu_mcp_ai).clicked() {
                                self.show_mcp_info = true;
                                ui.close();
                            }
                        }
                    });

                    // Sezione dedicata Aggiornamenti collegata a GitHub (nascosta in Modalità Verifica)
                    #[cfg(all(
                        not(target_arch = "wasm32"),
                        not(target_os = "android"),
                        not(target_os = "ios")
                    ))]
                    if !self.exam_mode {
                        let update_btn_text = if let Some(info) = &self.available_update {
                            egui::RichText::new(lang.fmt_update_menu_badge(&info.version))
                                .strong()
                                .color(Color32::from_rgb(28, 138, 72))
                        } else {
                            egui::RichText::new(t.menu_updates_btn)
                        };
                        if ui.button(update_btn_text).clicked() {
                            self.show_update_modal = true;
                        }
                    }

                    // Selettore rapido lingua IT / EN sul lato destro della menu bar
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let en_btn = ui
                            .selectable_label(self.lang.is_en(), "EN")
                            .on_hover_text(t.lang_badge_tooltip);
                        if en_btn.clicked() && !self.lang.is_en() {
                            switch_lang = Some(Lang::En);
                        }
                        ui.label(egui::RichText::new("/").small().weak());
                        let it_btn = ui
                            .selectable_label(!self.lang.is_en(), "IT")
                            .on_hover_text(t.lang_badge_tooltip);
                        if it_btn.clicked() && self.lang.is_en() {
                            switch_lang = Some(Lang::It);
                        }
                    });
                });

                ui.separator();

                // Riga 2: Barra degli strumenti standard con icone vettoriali fedeli
                ui.horizontal(|ui| {
                    if icon_button(ui, t.tb_open, false, draw_icon_open).clicked() {
                        self.open_file(ctx);
                    }
                    if icon_button(ui, t.tb_save, false, draw_icon_save).clicked() {
                        self.save_file(false);
                    }
                    if !self.exam_mode
                        && icon_button(ui, t.tb_share_link, false, draw_icon_share).clicked()
                    {
                        self.copy_shareable_link(ctx);
                    }
                    ui.separator();

                    let is_running = self.running_auto;
                    let has_interp =
                        self.interp.is_some() && !self.interp.as_ref().is_some_and(|i| i.finished);
                    let can_back = self
                        .interp
                        .as_ref()
                        .is_some_and(crate::eval::Interpreter::can_step_back);
                    let history_len = self
                        .interp
                        .as_ref()
                        .map_or(0, crate::eval::Interpreter::history_len);
                    if icon_button(ui, t.tb_run, is_running, draw_icon_run).clicked() {
                        self.start_or_resume_run();
                    }
                    if icon_button(ui, t.tb_step, false, draw_icon_step).clicked() {
                        self.step_once();
                    }
                    let back_tip = if can_back {
                        lang.fmt_step_back_tooltip(history_len)
                    } else {
                        t.tb_step_back_disabled.to_string()
                    };
                    if icon_button(ui, &back_tip, false, |p, r| {
                        draw_icon_step_back(p, r, can_back)
                    })
                    .clicked()
                        && can_back
                    {
                        self.step_back();
                    }
                    if icon_button(ui, t.tb_pause, self.paused, |p, r| {
                        draw_icon_pause(p, r, has_interp)
                    })
                    .clicked()
                    {
                        self.pause_execution();
                    }
                    if icon_button(ui, t.tb_stop, false, |p, r| {
                        draw_icon_stop(p, r, has_interp)
                    })
                    .clicked()
                    {
                        self.stop_execution();
                    }
                    ui.separator();

                    // Selettore velocità
                    egui::ComboBox::from_id_salt("tb_speed")
                        .selected_text(lang.speed(self.speed))
                        .width(86.0)
                        .show_ui(ui, |ui| {
                            for sp in [
                                ExecutionSpeed::Instant,
                                ExecutionSpeed::Fast,
                                ExecutionSpeed::Normal,
                                ExecutionSpeed::Slow,
                            ] {
                                ui.selectable_value(&mut self.speed, sp, lang.speed(sp));
                            }
                        });
                    ui.separator();

                    // Selettore funzione (Main / Funzioni utente)
                    let cur_name = self
                        .program
                        .functions
                        .get(self.current_func)
                        .map(|f| {
                            if f.name.eq_ignore_ascii_case("Main") {
                                t.main_short.to_string()
                            } else {
                                f.name.clone()
                            }
                        })
                        .unwrap_or_else(|| t.main_short.into());
                    let prev_func = self.current_func;
                    egui::ComboBox::from_id_salt("tb_func")
                        .selected_text(cur_name)
                        .width(105.0)
                        .show_ui(ui, |ui| {
                            for (idx, f) in self.program.functions.iter().enumerate() {
                                let lbl = if f.name.eq_ignore_ascii_case("Main") {
                                    t.main_short.to_string()
                                } else {
                                    f.name.clone()
                                };
                                ui.selectable_value(&mut self.current_func, idx, lbl);
                            }
                        });
                    if self.current_func != prev_func {
                        self.drag_state.clear();
                        self.selected_stmt = None;
                    }
                    if icon_button(ui, t.tb_funcs, self.show_func_manager, draw_icon_funcs)
                        .clicked()
                    {
                        self.show_func_manager = !self.show_func_manager;
                    }
                    ui.separator();

                    // Zoom + Minimappa
                    if icon_button(ui, t.tb_zoom_in, false, draw_icon_zoom_in).clicked() {
                        self.zoom = (self.zoom + 0.15).min(2.0);
                    }
                    if icon_button(ui, t.tb_zoom_out, false, draw_icon_zoom_out).clicked() {
                        self.zoom = (self.zoom - 0.15).max(0.5);
                    }
                    if icon_button(ui, t.tb_zoom_fit, false, draw_icon_zoom_fit).clicked() {
                        self.zoom_to_fit();
                    }
                    if icon_button(ui, t.tb_minimap, self.show_minimap, draw_icon_minimap).clicked()
                    {
                        self.show_minimap = !self.show_minimap;
                    }
                    ui.separator();

                    // Toggle pannelli (Variabili, Console, Codifica, Tartaruga)
                    if icon_button(
                        ui,
                        t.tb_vars_console,
                        self.show_right_panel && self.right_layout == RightPanelTab::Variables,
                        draw_icon_vars,
                    )
                    .clicked()
                    {
                        if self.show_right_panel && self.right_layout == RightPanelTab::Variables {
                            self.show_right_panel = false;
                        } else {
                            self.show_right_panel = true;
                            self.show_variables = true;
                            self.show_console = true;
                            self.right_layout = RightPanelTab::Variables;
                        }
                    }
                    if !self.exam_mode
                        && icon_button(
                            ui,
                            t.tb_code,
                            self.show_right_panel && self.right_layout == RightPanelTab::Code,
                            draw_icon_code,
                        )
                        .clicked()
                    {
                        if self.show_right_panel && self.right_layout == RightPanelTab::Code {
                            self.show_right_panel = false;
                        } else {
                            self.show_right_panel = true;
                            self.show_code = true;
                            self.show_console = true;
                            self.right_layout = RightPanelTab::Code;
                        }
                    }
                    if icon_button(
                        ui,
                        t.tb_turtle,
                        self.show_right_panel && self.right_layout == RightPanelTab::Turtle,
                        draw_icon_turtle,
                    )
                    .clicked()
                    {
                        if self.show_right_panel && self.right_layout == RightPanelTab::Turtle {
                            self.show_right_panel = false;
                        } else {
                            self.show_right_panel = true;
                            self.show_turtle = true;
                            self.show_console = true;
                            self.right_layout = RightPanelTab::Turtle;
                        }
                    }
                    ui.separator();

                    // Ruota colori (Schemi colori)
                    if icon_button(ui, t.tb_palette, self.show_theme_picker, draw_icon_palette)
                        .clicked()
                    {
                        self.show_theme_picker = !self.show_theme_picker;
                    }

                    // Titolo file e badge Modalità Verifica a destra
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if self.exam_mode {
                            egui::Frame::new()
                                .fill(Color32::from_rgb(190, 45, 45))
                                .corner_radius(4.0)
                                .inner_margin(egui::Margin::symmetric(8, 2))
                                .show(ui, |ui| {
                                    ui.label(
                                        egui::RichText::new(t.exam_badge)
                                            .small()
                                            .strong()
                                            .color(Color32::WHITE),
                                    );
                                });
                            ui.add_space(6.0);
                        }
                        if self.dirty {
                            ui.label(
                                egui::RichText::new("●").color(Color32::from_rgb(230, 140, 35)),
                            );
                        }
                        let doc_name = self
                            .file_path
                            .as_ref()
                            .and_then(|p| p.file_name())
                            .map(|n| n.to_string_lossy().into_owned())
                            .unwrap_or_else(|| t.untitled_file.into());
                        ui.label(egui::RichText::new(doc_name).small().weak());
                    });
                });
            });

        if let Some(new_lang) = switch_lang {
            self.set_lang(ctx, new_lang);
        }
    }

    pub(super) fn render_status_bar(&mut self, ctx: &egui::Context) {
        let lang = self.lang;
        let t = lang.tr();
        let mut toggle_lang = false;

        egui::TopBottomPanel::bottom("fg_statusbar")
            .frame(
                egui::Frame::new()
                    .fill(self.palette.window)
                    .inner_margin(egui::Margin::symmetric(10, 4)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(&self.status).small());
                    #[cfg(all(
                        not(target_arch = "wasm32"),
                        not(target_os = "android"),
                        not(target_os = "ios")
                    ))]
                    if !self.exam_mode {
                        if let Some(info) = self.available_update.clone() {
                            if ui
                                .add(
                                    egui::Button::new(
                                        egui::RichText::new(
                                            lang.fmt_update_status_btn(&info.version),
                                        )
                                        .small()
                                        .strong()
                                        .color(Color32::WHITE),
                                    )
                                    .fill(Color32::from_rgb(35, 145, 85)),
                                )
                                .clicked()
                            {
                                self.show_update_modal = true;
                            }
                        }
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        // Badge lingua cliccabile "IT" / "EN"
                        let lang_btn = ui
                            .add(
                                egui::Button::new(
                                    egui::RichText::new(lang.code())
                                        .small()
                                        .strong()
                                        .color(Color32::WHITE),
                                )
                                .fill(Color32::from_rgb(45, 110, 195))
                                .corner_radius(3.0)
                                .min_size(Vec2::new(26.0, 16.0)),
                            )
                            .on_hover_text(t.lang_badge_tooltip);
                        if lang_btn.clicked() {
                            toggle_lang = true;
                        }
                        ui.separator();
                        ui.label(
                            egui::RichText::new(format!("Zoom: {:.0}%", self.zoom * 100.0)).small(),
                        );
                        ui.separator();
                        ui.label(
                            egui::RichText::new(
                                lang.fmt_stmt_count(
                                    self.program.count_statements(self.current_func),
                                ),
                            )
                            .small(),
                        );
                        ui.separator();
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
                        let badge_bg = if err_cnt > 0 {
                            Color32::from_rgb(195, 50, 50)
                        } else if warn_cnt > 0 {
                            Color32::from_rgb(200, 130, 25)
                        } else {
                            Color32::from_rgb(46, 135, 78)
                        };
                        if ui
                            .add(
                                egui::Button::new(
                                    egui::RichText::new(lang.fmt_problems_badge(err_cnt, warn_cnt))
                                        .small()
                                        .strong()
                                        .color(Color32::WHITE),
                                )
                                .fill(badge_bg)
                                .corner_radius(3.0)
                                .min_size(Vec2::new(68.0, 16.0)),
                            )
                            .clicked()
                        {
                            self.show_right_panel = true;
                            self.right_layout = RightPanelTab::Problems;
                        }
                    });
                });
            });

        if toggle_lang {
            self.set_lang(ctx, self.lang.toggle());
        }
    }
}

// =============================================================================
// Icone vettoriali della toolbar (fedeli alla barra standard Flowgorithm)
// =============================================================================

fn icon_button(
    ui: &mut egui::Ui,
    tooltip: &str,
    active: bool,
    draw: impl FnOnce(&egui::Painter, Rect),
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(26.0, 24.0), Sense::click());
    let painter = ui.painter();
    if active {
        painter.rect_filled(rect, 3.0, Color32::from_rgba_unmultiplied(51, 153, 255, 65));
        painter.rect_stroke(
            rect,
            3.0,
            Stroke::new(1.0_f32, Color32::from_rgb(51, 130, 220)),
            egui::StrokeKind::Inside,
        );
    } else if resp.hovered() {
        painter.rect_filled(
            rect,
            3.0,
            Color32::from_rgba_unmultiplied(128, 128, 128, 45),
        );
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    draw(painter, rect.shrink(4.0));
    resp.on_hover_text(tooltip)
}

fn draw_icon_open(p: &egui::Painter, r: Rect) {
    let tab = Rect::from_min_max(
        r.left_top(),
        Pos2::new(r.left() + r.width() * 0.45, r.top() + 5.0),
    );
    let body = Rect::from_min_max(Pos2::new(r.left(), r.top() + 4.0), r.right_bottom());
    p.rect_filled(tab, 1.0, Color32::from_rgb(235, 195, 75));
    p.rect_filled(body, 1.5, Color32::from_rgb(245, 210, 95));
    p.rect_stroke(
        body,
        1.5,
        Stroke::new(1.0_f32, Color32::from_rgb(145, 110, 30)),
        egui::StrokeKind::Inside,
    );
}

fn draw_icon_save(p: &egui::Painter, r: Rect) {
    p.rect_filled(r, 1.5, Color32::from_rgb(55, 110, 195));
    p.rect_stroke(
        r,
        1.5,
        Stroke::new(1.0_f32, Color32::from_rgb(30, 65, 125)),
        egui::StrokeKind::Inside,
    );
    let top = Rect::from_min_max(
        Pos2::new(r.left() + 3.0, r.top() + 1.0),
        Pos2::new(r.right() - 4.0, r.top() + 7.0),
    );
    p.rect_filled(top, 0.5, Color32::from_rgb(235, 240, 248));
    let bot = Rect::from_min_max(
        Pos2::new(r.left() + 4.0, r.bottom() - 6.0),
        Pos2::new(r.right() - 4.0, r.bottom() - 1.0),
    );
    p.rect_filled(bot, 0.5, Color32::WHITE);
}

fn draw_icon_run(p: &egui::Painter, r: Rect) {
    let pts = vec![
        Pos2::new(r.left() + 2.0, r.top() + 1.0),
        Pos2::new(r.right() - 1.0, r.center().y),
        Pos2::new(r.left() + 2.0, r.bottom() - 1.0),
    ];
    p.add(Shape::convex_polygon(
        pts,
        Color32::from_rgb(72, 196, 108),
        Stroke::new(1.1_f32, Color32::from_rgb(28, 108, 48)),
    ));
}

fn draw_icon_step(p: &egui::Painter, r: Rect) {
    let bar = Rect::from_min_max(
        Pos2::new(r.left() + 1.0, r.top() + 1.0),
        Pos2::new(r.left() + 4.5, r.bottom() - 1.0),
    );
    p.rect_filled(bar, 0.5, Color32::from_rgb(72, 196, 108));
    p.rect_stroke(
        bar,
        0.5,
        Stroke::new(1.0_f32, Color32::from_rgb(28, 108, 48)),
        egui::StrokeKind::Inside,
    );
    let pts = vec![
        Pos2::new(r.left() + 7.0, r.top() + 1.0),
        Pos2::new(r.right() - 1.0, r.center().y),
        Pos2::new(r.left() + 7.0, r.bottom() - 1.0),
    ];
    p.add(Shape::convex_polygon(
        pts,
        Color32::from_rgb(72, 196, 108),
        Stroke::new(1.1_f32, Color32::from_rgb(28, 108, 48)),
    ));
}

fn draw_icon_pause(p: &egui::Painter, r: Rect, enabled: bool) {
    let col = if enabled {
        Color32::from_rgb(220, 150, 35)
    } else {
        Color32::from_rgb(160, 160, 160)
    };
    let b1 = Rect::from_min_max(
        Pos2::new(r.left() + 3.0, r.top() + 2.0),
        Pos2::new(r.left() + 7.0, r.bottom() - 2.0),
    );
    let b2 = Rect::from_min_max(
        Pos2::new(r.right() - 7.0, r.top() + 2.0),
        Pos2::new(r.right() - 3.0, r.bottom() - 2.0),
    );
    p.rect_filled(b1, 0.5, col);
    p.rect_filled(b2, 0.5, col);
}

fn draw_icon_stop(p: &egui::Painter, r: Rect, enabled: bool) {
    let col = if enabled {
        Color32::from_rgb(210, 62, 62)
    } else {
        Color32::from_rgb(160, 160, 160)
    };
    p.rect_filled(r.shrink(2.0), 1.0, col);
}

fn draw_icon_funcs(p: &egui::Painter, r: Rect) {
    let top = Rect::from_min_max(
        Pos2::new(r.left() + 1.0, r.top() + 1.0),
        Pos2::new(r.right() - 1.0, r.center().y - 1.0),
    );
    let bot = Rect::from_min_max(
        Pos2::new(r.left() + 1.0, r.center().y + 1.0),
        Pos2::new(r.right() - 1.0, r.bottom() - 1.0),
    );
    let fill = Color32::from_rgb(236, 196, 250);
    let edge = Color32::from_rgb(120, 80, 145);
    p.rect_filled(top, 4.0, fill);
    p.rect_stroke(
        top,
        4.0,
        Stroke::new(1.0_f32, edge),
        egui::StrokeKind::Inside,
    );
    p.rect_filled(bot, 4.0, fill);
    p.rect_stroke(
        bot,
        4.0,
        Stroke::new(1.0_f32, edge),
        egui::StrokeKind::Inside,
    );
}

fn draw_icon_zoom_in(p: &egui::Painter, r: Rect) {
    let c = Pos2::new(r.left() + 7.0, r.top() + 7.0);
    p.circle_stroke(c, 5.5, Stroke::new(1.4_f32, Color32::from_rgb(70, 70, 70)));
    p.line_segment(
        [Pos2::new(c.x + 4.0, c.y + 4.0), r.right_bottom()],
        Stroke::new(1.8_f32, Color32::from_rgb(70, 70, 70)),
    );
    p.line_segment(
        [Pos2::new(c.x - 3.0, c.y), Pos2::new(c.x + 3.0, c.y)],
        Stroke::new(1.4_f32, Color32::from_rgb(35, 145, 65)),
    );
    p.line_segment(
        [Pos2::new(c.x, c.y - 3.0), Pos2::new(c.x, c.y + 3.0)],
        Stroke::new(1.4_f32, Color32::from_rgb(35, 145, 65)),
    );
}

fn draw_icon_zoom_out(p: &egui::Painter, r: Rect) {
    let c = Pos2::new(r.left() + 7.0, r.top() + 7.0);
    p.circle_stroke(c, 5.5, Stroke::new(1.4_f32, Color32::from_rgb(70, 70, 70)));
    p.line_segment(
        [Pos2::new(c.x + 4.0, c.y + 4.0), r.right_bottom()],
        Stroke::new(1.8_f32, Color32::from_rgb(70, 70, 70)),
    );
    p.line_segment(
        [Pos2::new(c.x - 3.0, c.y), Pos2::new(c.x + 3.0, c.y)],
        Stroke::new(1.4_f32, Color32::from_rgb(195, 50, 50)),
    );
}

fn draw_icon_vars(p: &egui::Painter, r: Rect) {
    p.rect_filled(r, 1.5, Color32::WHITE);
    p.rect_stroke(
        r,
        1.5,
        Stroke::new(1.0_f32, Color32::from_rgb(63, 96, 181)),
        egui::StrokeKind::Inside,
    );
    let hdr = Rect::from_min_max(r.left_top(), Pos2::new(r.right(), r.top() + 5.0));
    p.rect_filled(hdr, 0.5, Color32::from_rgb(63, 96, 181));
    p.text(
        Pos2::new(r.center().x, r.center().y + 2.5),
        Align2::CENTER_CENTER,
        "x=",
        FontId::proportional(9.5),
        Color32::from_rgb(30, 50, 110),
    );
}

fn draw_icon_code(p: &egui::Painter, r: Rect) {
    p.rect_filled(r, 1.5, Color32::WHITE);
    p.rect_stroke(
        r,
        1.5,
        Stroke::new(1.0_f32, Color32::from_rgb(80, 90, 105)),
        egui::StrokeKind::Inside,
    );
    p.line_segment(
        [
            Pos2::new(r.left() + 3.0, r.top() + 4.0),
            Pos2::new(r.right() - 4.0, r.top() + 4.0),
        ],
        Stroke::new(2.0_f32, Color32::from_rgb(160, 110, 210)),
    );
    p.line_segment(
        [
            Pos2::new(r.left() + 5.0, r.center().y),
            Pos2::new(r.right() - 3.0, r.center().y),
        ],
        Stroke::new(2.0_f32, Color32::from_rgb(70, 175, 95)),
    );
    p.line_segment(
        [
            Pos2::new(r.left() + 5.0, r.bottom() - 4.0),
            Pos2::new(r.right() - 5.0, r.bottom() - 4.0),
        ],
        Stroke::new(2.0_f32, Color32::from_rgb(75, 140, 210)),
    );
}

fn draw_icon_turtle(p: &egui::Painter, r: Rect) {
    p.rect_filled(r, 1.5, Color32::WHITE);
    p.rect_stroke(
        r,
        1.5,
        Stroke::new(1.0_f32, Color32::from_rgb(60, 130, 80)),
        egui::StrokeKind::Inside,
    );
    let pts = vec![
        Pos2::new(r.center().x, r.top() + 3.0),
        Pos2::new(r.right() - 3.0, r.bottom() - 3.0),
        Pos2::new(r.left() + 3.0, r.bottom() - 3.0),
    ];
    p.add(Shape::convex_polygon(
        pts,
        Color32::from_rgb(72, 185, 96),
        Stroke::new(1.0_f32, Color32::from_rgb(30, 95, 45)),
    ));
}

fn draw_icon_palette(p: &egui::Painter, r: Rect) {
    let c = r.center();
    let rad = r.width().min(r.height()) * 0.45;
    p.circle_filled(
        Pos2::new(c.x - 3.0, c.y - 2.0),
        rad * 0.55,
        Color32::from_rgb(230, 85, 85),
    );
    p.circle_filled(
        Pos2::new(c.x + 3.0, c.y - 2.0),
        rad * 0.55,
        Color32::from_rgb(80, 185, 95),
    );
    p.circle_filled(
        Pos2::new(c.x, c.y + 3.0),
        rad * 0.55,
        Color32::from_rgb(75, 135, 225),
    );
    p.circle_stroke(c, rad, Stroke::new(1.0_f32, Color32::from_rgb(80, 80, 80)));
}

fn draw_icon_minimap(p: &egui::Painter, r: Rect) {
    p.rect_filled(r, 1.5, Color32::WHITE);
    p.rect_stroke(
        r,
        1.5,
        Stroke::new(1.0_f32, Color32::from_rgb(70, 95, 130)),
        egui::StrokeKind::Inside,
    );
    // Mini flowchart blocks inside
    let cx = r.center().x;
    p.rect_filled(
        Rect::from_center_size(Pos2::new(cx, r.top() + 4.0), Vec2::new(6.0, 2.5)),
        1.0,
        Color32::from_rgb(165, 120, 200),
    );
    p.rect_filled(
        Rect::from_center_size(Pos2::new(cx, r.center().y), Vec2::new(7.0, 3.0)),
        0.5,
        Color32::from_rgb(80, 155, 220),
    );
    p.rect_filled(
        Rect::from_center_size(Pos2::new(cx, r.bottom() - 4.0), Vec2::new(6.0, 2.5)),
        1.0,
        Color32::from_rgb(80, 175, 105),
    );
    // Viewport indicator corner box
    let vp = Rect::from_min_max(
        Pos2::new(r.left() + 2.0, r.top() + 2.0),
        Pos2::new(r.right() - 2.0, r.center().y + 3.0),
    );
    p.rect_stroke(
        vp,
        1.0,
        Stroke::new(1.1_f32, Color32::from_rgb(225, 130, 30)),
        egui::StrokeKind::Inside,
    );
}

fn draw_icon_share(p: &egui::Painter, r: Rect) {
    let col = Color32::from_rgb(45, 125, 205);
    let left = Pos2::new(r.left() + 3.0, r.center().y);
    let top_r = Pos2::new(r.right() - 3.0, r.top() + 3.0);
    let bot_r = Pos2::new(r.right() - 3.0, r.bottom() - 3.0);
    p.line_segment([left, top_r], Stroke::new(1.5_f32, col));
    p.line_segment([left, bot_r], Stroke::new(1.5_f32, col));
    p.circle_filled(left, 2.5, col);
    p.circle_filled(top_r, 2.5, col);
    p.circle_filled(bot_r, 2.5, col);
}

fn draw_icon_step_back(p: &egui::Painter, r: Rect, enabled: bool) {
    let (fill, edge) = if enabled {
        (
            Color32::from_rgb(65, 145, 235),
            Color32::from_rgb(28, 78, 145),
        )
    } else {
        (
            Color32::from_rgb(175, 175, 175),
            Color32::from_rgb(130, 130, 130),
        )
    };
    let bar = Rect::from_min_max(
        Pos2::new(r.left() + 1.0, r.top() + 1.0),
        Pos2::new(r.left() + 4.5, r.bottom() - 1.0),
    );
    p.rect_filled(bar, 0.5, fill);
    p.rect_stroke(
        bar,
        0.5,
        Stroke::new(1.0_f32, edge),
        egui::StrokeKind::Inside,
    );
    let pts = vec![
        Pos2::new(r.right() - 1.0, r.top() + 1.0),
        Pos2::new(r.left() + 6.5, r.center().y),
        Pos2::new(r.right() - 1.0, r.bottom() - 1.0),
    ];
    p.add(Shape::convex_polygon(pts, fill, Stroke::new(1.1_f32, edge)));
}

fn draw_icon_zoom_fit(p: &egui::Painter, r: Rect) {
    let col = Color32::from_rgb(55, 95, 155);
    let st = Stroke::new(1.6_f32, col);
    let d = 4.5;
    // Top-left corner
    p.line_segment([r.left_top(), Pos2::new(r.left() + d, r.top())], st);
    p.line_segment([r.left_top(), Pos2::new(r.left(), r.top() + d)], st);
    // Top-right corner
    p.line_segment([r.right_top(), Pos2::new(r.right() - d, r.top())], st);
    p.line_segment([r.right_top(), Pos2::new(r.right(), r.top() + d)], st);
    // Bottom-left corner
    p.line_segment([r.left_bottom(), Pos2::new(r.left() + d, r.bottom())], st);
    p.line_segment([r.left_bottom(), Pos2::new(r.left(), r.bottom() - d)], st);
    // Bottom-right corner
    p.line_segment([r.right_bottom(), Pos2::new(r.right() - d, r.bottom())], st);
    p.line_segment([r.right_bottom(), Pos2::new(r.right(), r.bottom() - d)], st);
    // Inner dot
    p.circle_filled(r.center(), 2.0, Color32::from_rgb(45, 145, 85));
}
