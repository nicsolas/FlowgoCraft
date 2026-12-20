use crate::analyzer::{rename_variable_in_function, search_blocks};
use crate::canvas::draw_mini_shape;
use crate::model::{FileMode, ForDirection, Function, Parameter, StmtKind, TurnDirection, VarType};
use crate::settings::AppSettings;
use crate::theme::mix_color;
use crate::ui::{FlowApp, FunctionEditor};
use crate::CURRENT_VERSION;
use eframe::egui::{self, Color32, Id, Stroke, Vec2};

impl FlowApp {
    // =========================================================================
    // Popup di inserimento istruzioni sulla freccia
    // =========================================================================

    pub(super) fn render_insert_popup(&mut self, ctx: &egui::Context) {
        let Some(popup) = self.insert_popup.clone() else {
            return;
        };
        let t = self.lang.tr();
        let mut chosen: Option<(StmtKind, bool)> = None;
        let mut paste_clicked = false;
        let mut close = ctx.input(|i| i.key_pressed(egui::Key::Escape));

        egui::Window::new(t.insert_title)
            .id(Id::new("fg_insert_popup"))
            .fixed_pos(popup.pos)
            .collapsible(false)
            .resizable(false)
            .title_bar(true)
            .show(ctx, |ui| {
                ui.set_min_width(250.0);
                let sz = Vec2::new(112.0, 32.0);

                ui.label(egui::RichText::new(t.insert_sec_io).small().strong());
                ui.horizontal(|ui| {
                    if draw_mini_shape(ui, "input", t.shape_input, sz, &self.palette).clicked() {
                        chosen = Some((
                            StmtKind::Input {
                                variable: String::new(),
                            },
                            true,
                        ));
                    }
                    if draw_mini_shape(ui, "output", t.shape_output, sz, &self.palette).clicked() {
                        chosen = Some((
                            StmtKind::Output {
                                expression: String::new(),
                                newline: true,
                            },
                            true,
                        ));
                    }
                });

                ui.add_space(4.0);
                ui.label(egui::RichText::new(t.insert_sec_vars).small().strong());
                ui.horizontal(|ui| {
                    if draw_mini_shape(ui, "declare", t.shape_declare, sz, &self.palette).clicked()
                    {
                        chosen = Some((
                            StmtKind::Declare {
                                names: Vec::new(),
                                var_type: VarType::Integer,
                                is_array: false,
                                array_size: String::new(),
                                array_cols: String::new(),
                            },
                            true,
                        ));
                    }
                    if draw_mini_shape(ui, "assign", t.shape_assign, sz, &self.palette).clicked() {
                        chosen = Some((
                            StmtKind::Assign {
                                variable: String::new(),
                                expression: String::new(),
                            },
                            true,
                        ));
                    }
                });

                ui.add_space(4.0);
                ui.label(egui::RichText::new(t.insert_sec_ctrl).small().strong());
                ui.horizontal(|ui| {
                    if draw_mini_shape(ui, "if", t.shape_if_popup, sz, &self.palette).clicked() {
                        chosen = Some((
                            StmtKind::If {
                                condition: String::new(),
                                true_branch: Vec::new(),
                                false_branch: Vec::new(),
                            },
                            true,
                        ));
                    }
                    if draw_mini_shape(ui, "while", t.shape_while_popup, sz, &self.palette)
                        .clicked()
                    {
                        chosen = Some((
                            StmtKind::While {
                                condition: String::new(),
                                body: Vec::new(),
                            },
                            true,
                        ));
                    }
                });
                ui.horizontal(|ui| {
                    if draw_mini_shape(ui, "for", t.shape_for_popup, sz, &self.palette).clicked() {
                        chosen = Some((
                            StmtKind::For {
                                variable: String::new(),
                                start: "1".into(),
                                end: "10".into(),
                                direction: ForDirection::Increasing,
                                step: "1".into(),
                                body: Vec::new(),
                            },
                            true,
                        ));
                    }
                    if draw_mini_shape(ui, "do", t.shape_do_popup, sz, &self.palette).clicked() {
                        chosen = Some((
                            StmtKind::Do {
                                condition: String::new(),
                                body: Vec::new(),
                            },
                            true,
                        ));
                    }
                });

                ui.add_space(4.0);
                ui.label(egui::RichText::new(t.insert_sec_more).small().strong());
                ui.horizontal(|ui| {
                    if draw_mini_shape(ui, "call", t.shape_call, sz, &self.palette).clicked() {
                        chosen = Some((
                            StmtKind::Call {
                                expression: String::new(),
                            },
                            true,
                        ));
                    }
                    if draw_mini_shape(ui, "comment", t.shape_comment, sz, &self.palette).clicked()
                    {
                        chosen = Some((
                            StmtKind::Comment {
                                text: String::new(),
                            },
                            true,
                        ));
                    }
                });
                ui.horizontal(|ui| {
                    if draw_mini_shape(ui, "breakpoint", t.shape_breakpoint, sz, &self.palette)
                        .clicked()
                    {
                        chosen = Some((
                            StmtKind::Breakpoint {
                                condition: String::new(),
                            },
                            false,
                        ));
                    }
                    if draw_mini_shape(ui, "turtle_fwd", t.shape_turtle_fwd, sz, &self.palette)
                        .clicked()
                    {
                        chosen = Some((
                            StmtKind::TurtleForward {
                                distance: "50".into(),
                                pen_down: true,
                            },
                            true,
                        ));
                    }
                });
                ui.horizontal(|ui| {
                    if draw_mini_shape(ui, "turtle_turn", t.shape_turtle_turn, sz, &self.palette)
                        .clicked()
                    {
                        chosen = Some((
                            StmtKind::TurtleTurn {
                                angle: "90".into(),
                                direction: TurnDirection::Right,
                            },
                            true,
                        ));
                    }
                    if draw_mini_shape(ui, "turtle_home", t.shape_turtle_home, sz, &self.palette)
                        .clicked()
                    {
                        chosen = Some((StmtKind::TurtleHome, false));
                    }
                });

                ui.add_space(4.0);
                ui.label(egui::RichText::new(t.insert_sec_file_io).small().strong());
                ui.horizontal(|ui| {
                    if draw_mini_shape(ui, "file_open", t.shape_file_open, sz, &self.palette)
                        .clicked()
                    {
                        chosen = Some((
                            StmtKind::Open {
                                expression: "\"dati.txt\"".into(),
                                mode: FileMode::Read,
                            },
                            true,
                        ));
                    }
                    if draw_mini_shape(ui, "file_close", t.shape_file_close, sz, &self.palette)
                        .clicked()
                    {
                        chosen = Some((StmtKind::Close, false));
                    }
                });
                ui.horizontal(|ui| {
                    if draw_mini_shape(ui, "file_read", t.shape_file_read, sz, &self.palette)
                        .clicked()
                    {
                        chosen = Some((
                            StmtKind::Read {
                                variable: String::new(),
                            },
                            true,
                        ));
                    }
                    if draw_mini_shape(ui, "file_write", t.shape_file_write, sz, &self.palette)
                        .clicked()
                    {
                        chosen = Some((
                            StmtKind::Write {
                                expression: String::new(),
                            },
                            true,
                        ));
                    }
                });

                ui.separator();
                ui.horizontal(|ui| {
                    if ui
                        .add_enabled(self.clipboard.is_some(), egui::Button::new(t.paste))
                        .clicked()
                    {
                        paste_clicked = true;
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button(t.cancel).clicked() {
                            close = true;
                        }
                    });
                });
            });

        if let Some((kind, open_ed)) = chosen {
            self.insert_popup = None;
            self.insert_new_stmt(&popup.loc, kind, open_ed);
        } else if paste_clicked {
            self.insert_popup = None;
            self.paste_at(&popup.loc);
        } else if close {
            self.insert_popup = None;
        }
    }

    pub(super) fn render_context_menu(&mut self, ctx: &egui::Context) {
        let Some(menu) = self.context_menu.clone() else {
            return;
        };
        let t = self.lang.tr();
        let mut close = ctx.input(|i| i.key_pressed(egui::Key::Escape));
        egui::Window::new(t.ctx_title)
            .id(Id::new("fg_ctx_menu"))
            .fixed_pos(menu.pos)
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.set_min_width(160.0);
                if let Some(id) = menu.stmt_id {
                    if ui.button(t.ctx_edit_props).clicked() {
                        self.selected_stmt = Some(id);
                        self.open_stmt_editor(id);
                        close = true;
                    }
                    ui.separator();
                    if ui.button(t.menu_cut).clicked() {
                        self.selected_stmt = Some(id);
                        self.cut_selected();
                        close = true;
                    }
                    if ui.button(t.menu_copy).clicked() {
                        self.selected_stmt = Some(id);
                        self.copy_selected();
                        close = true;
                    }
                    if ui.button(t.menu_delete).clicked() {
                        self.selected_stmt = Some(id);
                        self.delete_selected();
                        close = true;
                    }
                } else {
                    if ui.button(t.ctx_zoom_in).clicked() {
                        self.zoom = (self.zoom + 0.15).min(2.0);
                        close = true;
                    }
                    if ui.button(t.ctx_zoom_out).clicked() {
                        self.zoom = (self.zoom - 0.15).max(0.5);
                        close = true;
                    }
                    ui.separator();
                    if ui.button(t.ctx_color_schemes).clicked() {
                        self.show_theme_picker = true;
                        close = true;
                    }
                    if ui.button(t.ctx_export_svg).clicked() {
                        self.export_svg();
                        close = true;
                    }
                }
                ui.separator();
                if ui.button(t.close).clicked() {
                    close = true;
                }
            });
        if close {
            self.context_menu = None;
        }
    }

    // =========================================================================
    // Modale Proprietà Istruzione
    // =========================================================================

    pub(super) fn render_stmt_editor(&mut self, ctx: &egui::Context) {
        let Some(mut ed) = self.stmt_editor.clone() else {
            return;
        };
        let lang = self.lang;
        let t = lang.tr();
        let mut open = true;
        let mut confirm = false;
        let mut cancel = ctx.input(|i| i.key_pressed(egui::Key::Escape));

        let (title, shape_tag, shape_lbl, help_text) = match &ed.kind {
            StmtKind::Declare { .. } => (
                t.ed_declare_title,
                "declare",
                t.shape_declare,
                t.ed_declare_help,
            ),
            StmtKind::Assign { .. } => (
                t.ed_assign_title,
                "assign",
                t.shape_assign,
                t.ed_assign_help,
            ),
            StmtKind::Input { .. } => (t.ed_input_title, "input", t.shape_input, t.ed_input_help),
            StmtKind::Output { .. } => (
                t.ed_output_title,
                "output",
                t.shape_output,
                t.ed_output_help,
            ),
            StmtKind::If { .. } => (t.ed_if_title, "if", t.ed_if_lbl, t.ed_if_help),
            StmtKind::While { .. } => (t.ed_while_title, "while", t.ed_while_lbl, t.ed_while_help),
            StmtKind::Do { .. } => (t.ed_do_title, "do", t.ed_do_lbl, t.ed_do_help),
            StmtKind::For { .. } => (t.ed_for_title, "for", t.ed_for_lbl, t.ed_for_help),
            StmtKind::Call { .. } => (t.ed_call_title, "call", t.shape_call, t.ed_call_help),
            StmtKind::Comment { .. } => (
                t.ed_comment_title,
                "comment",
                t.shape_comment,
                t.ed_comment_help,
            ),
            StmtKind::Breakpoint { .. } => (
                t.ed_break_title,
                "breakpoint",
                t.ed_break_lbl,
                t.ed_break_help,
            ),
            StmtKind::TurtleForward { .. } => {
                (t.ed_tfwd_title, "turtle_fwd", t.ed_tfwd_lbl, t.ed_tfwd_help)
            }
            StmtKind::TurtleTurn { .. } => (
                t.ed_tturn_title,
                "turtle_turn",
                t.ed_tturn_lbl,
                t.ed_tturn_help,
            ),
            StmtKind::TurtleHome => (t.ed_thome_title, "turtle_home", "Home", ""),
            StmtKind::Open { .. } => (
                t.ed_open_title,
                "file_open",
                t.shape_file_open,
                t.ed_open_help,
            ),
            StmtKind::Read { .. } => (
                t.ed_read_title,
                "file_read",
                t.shape_file_read,
                t.ed_read_help,
            ),
            StmtKind::Write { .. } => (
                t.ed_write_title,
                "file_write",
                t.shape_file_write,
                t.ed_write_help,
            ),
            StmtKind::Close => (t.ed_close_title, "file_close", t.shape_file_close, ""),
        };

        egui::Window::new(title)
            .id(Id::new("fg_stmt_editor"))
            .collapsible(false)
            .resizable(false)
            .open(&mut open)
            .show(ctx, |ui| {
                ui.set_min_width(470.0);

                egui::Frame::new()
                    .fill(mix_color(self.palette.window, self.palette.page, 0.35))
                    .stroke(Stroke::new(1.0_f32, self.palette.page_border))
                    .inner_margin(egui::Margin::same(10))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let _ = draw_mini_shape(
                                ui,
                                shape_tag,
                                shape_lbl,
                                Vec2::new(108.0, 42.0),
                                &self.palette,
                            );
                            ui.add_space(8.0);
                            ui.label(help_text);
                        });
                    });
                ui.add_space(10.0);

                match &mut ed.kind {
                    StmtKind::Declare {
                        var_type,
                        is_array,
                        array_size,
                        array_cols,
                        ..
                    } => {
                        ui.label(t.ed_declare_names);
                        ui.add(
                            egui::TextEdit::singleline(&mut ed.names_text)
                                .desired_width(f32::INFINITY)
                                .hint_text(t.ed_declare_names_hint),
                        );
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(t.ed_type);
                                for vt in [
                                    VarType::Integer,
                                    VarType::Real,
                                    VarType::String,
                                    VarType::Boolean,
                                ] {
                                    ui.radio_value(var_type, vt, lang.var_type(vt));
                                }
                            });
                            ui.add_space(32.0);
                            ui.vertical(|ui| {
                                ui.label(t.ed_structure);
                                let mut mode: u8 = if !*is_array {
                                    0
                                } else if array_cols.trim().is_empty() {
                                    1
                                } else {
                                    2
                                };
                                let prev_mode = mode;
                                ui.radio_value(&mut mode, 0, t.ed_scalar);
                                ui.radio_value(&mut mode, 1, t.ed_array_1d);
                                ui.radio_value(&mut mode, 2, t.ed_matrix_2d);
                                if mode != prev_mode {
                                    match mode {
                                        0 => {
                                            *is_array = false;
                                            array_size.clear();
                                            array_cols.clear();
                                        }
                                        1 => {
                                            *is_array = true;
                                            if array_size.trim().is_empty() {
                                                *array_size = "10".into();
                                            }
                                            array_cols.clear();
                                        }
                                        _ => {
                                            *is_array = true;
                                            if array_size.trim().is_empty() {
                                                *array_size = "3".into();
                                            }
                                            if array_cols.trim().is_empty() {
                                                *array_cols = "3".into();
                                            }
                                        }
                                    }
                                }
                                if mode == 1 {
                                    ui.add_space(4.0);
                                    ui.label(t.ed_array_size);
                                    ui.text_edit_singleline(array_size);
                                } else if mode == 2 {
                                    ui.add_space(4.0);
                                    ui.horizontal(|ui| {
                                        ui.label(t.ed_rows);
                                        ui.add(
                                            egui::TextEdit::singleline(array_size)
                                                .desired_width(70.0),
                                        );
                                        ui.label(t.ed_cols);
                                        ui.add(
                                            egui::TextEdit::singleline(array_cols)
                                                .desired_width(70.0),
                                        );
                                    });
                                }
                            });
                        });
                    }
                    StmtKind::Assign {
                        variable,
                        expression,
                    } => {
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(t.ed_variable);
                                ui.add(egui::TextEdit::singleline(variable).desired_width(170.0));
                            });
                            ui.label(egui::RichText::new("=").size(18.0).strong());
                            ui.vertical(|ui| {
                                ui.label(t.ed_expression);
                                ui.add(
                                    egui::TextEdit::singleline(expression)
                                        .desired_width(250.0)
                                        .hint_text(t.ed_assign_hint),
                                );
                            });
                        });
                    }
                    StmtKind::Input { variable } => {
                        ui.label(t.ed_input_var);
                        ui.add(
                            egui::TextEdit::singleline(variable)
                                .desired_width(f32::INFINITY)
                                .hint_text(t.ed_input_hint),
                        );
                    }
                    StmtKind::Output {
                        expression,
                        newline,
                    } => {
                        ui.label(t.ed_output_expr);
                        ui.add(
                            egui::TextEdit::multiline(expression)
                                .desired_width(f32::INFINITY)
                                .desired_rows(3)
                                .hint_text(t.ed_output_hint),
                        );
                        ui.add_space(4.0);
                        ui.checkbox(newline, t.ed_output_newline);
                    }
                    StmtKind::If { condition, .. }
                    | StmtKind::While { condition, .. }
                    | StmtKind::Do { condition, .. } => {
                        ui.label(t.ed_condition);
                        ui.add(
                            egui::TextEdit::singleline(condition)
                                .desired_width(f32::INFINITY)
                                .hint_text(t.ed_condition_hint),
                        );
                    }
                    StmtKind::For {
                        variable,
                        start,
                        end,
                        direction,
                        step,
                        ..
                    } => {
                        ui.label(t.ed_for_var);
                        ui.text_edit_singleline(variable);
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(t.ed_for_start);
                                ui.add(egui::TextEdit::singleline(start).desired_width(140.0));
                            });
                            ui.vertical(|ui| {
                                ui.label(t.ed_for_end);
                                ui.add(egui::TextEdit::singleline(end).desired_width(140.0));
                            });
                            ui.vertical(|ui| {
                                ui.label(t.ed_for_step);
                                ui.add(egui::TextEdit::singleline(step).desired_width(90.0));
                            });
                        });
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.label(t.ed_direction);
                            ui.radio_value(direction, ForDirection::Increasing, t.ed_increasing);
                            ui.radio_value(direction, ForDirection::Decreasing, t.ed_decreasing);
                        });
                    }
                    StmtKind::Call { expression } => {
                        ui.label(t.ed_call_expr);
                        ui.add(egui::TextEdit::singleline(expression).desired_width(f32::INFINITY));
                    }
                    StmtKind::Comment { text } => {
                        ui.label(t.ed_comment_text);
                        ui.add(
                            egui::TextEdit::multiline(text)
                                .desired_width(f32::INFINITY)
                                .desired_rows(3),
                        );
                    }
                    StmtKind::Breakpoint { condition } => {
                        ui.label(t.ed_break_cond);
                        ui.add(
                            egui::TextEdit::singleline(condition)
                                .desired_width(f32::INFINITY)
                                .hint_text(t.ed_break_hint),
                        );
                    }
                    StmtKind::TurtleForward { distance, pen_down } => {
                        ui.label(t.ed_turtle_dist);
                        ui.text_edit_singleline(distance);
                        ui.checkbox(pen_down, t.ed_turtle_pen_down);
                    }
                    StmtKind::TurtleTurn { angle, direction } => {
                        ui.label(t.ed_turtle_angle);
                        ui.text_edit_singleline(angle);
                        ui.horizontal(|ui| {
                            ui.label(t.ed_direction);
                            ui.radio_value(direction, TurnDirection::Right, t.ed_turn_right);
                            ui.radio_value(direction, TurnDirection::Left, t.ed_turn_left);
                        });
                    }
                    StmtKind::TurtleHome | StmtKind::Close => {}
                    StmtKind::Open { expression, mode } => {
                        ui.label(t.ed_open_expr);
                        ui.add(
                            egui::TextEdit::singleline(expression)
                                .desired_width(f32::INFINITY)
                                .hint_text("\"dati.txt\""),
                        );
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.label(t.ed_open_mode);
                            ui.radio_value(mode, FileMode::Read, t.ed_open_mode_read);
                            ui.radio_value(mode, FileMode::Write, t.ed_open_mode_write);
                        });
                    }
                    StmtKind::Read { variable } => {
                        ui.label(t.ed_input_var);
                        ui.add(
                            egui::TextEdit::singleline(variable)
                                .desired_width(f32::INFINITY)
                                .hint_text(t.ed_input_hint),
                        );
                    }
                    StmtKind::Write { expression } => {
                        ui.label(t.ed_output_expr);
                        ui.add(
                            egui::TextEdit::singleline(expression)
                                .desired_width(f32::INFINITY)
                                .hint_text(t.ed_output_hint),
                        );
                    }
                }

                if let Some(err) = &ed.error {
                    ui.add_space(6.0);
                    ui.colored_label(Color32::from_rgb(190, 45, 45), err);
                }

                ui.add_space(12.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(t.cancel).clicked() {
                        cancel = true;
                    }
                    if ui.button(egui::RichText::new(t.ok).strong()).clicked() {
                        confirm = true;
                    }
                });
            });

        if confirm {
            if let StmtKind::Declare { names, .. } = &mut ed.kind {
                *names = ed
                    .names_text
                    .split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect();
            }
            self.push_undo();
            if let Some(stmt) = self.program.find_stmt_mut(self.current_func, ed.stmt_id) {
                stmt.kind = ed.kind;
            }
            self.stop_execution();
            self.refresh_diagnostics();
            if !self.exam_mode {
                AppSettings::save_autosave(&self.program);
            }
            self.stmt_editor = None;
            self.status = t.status_stmt_updated.into();
        } else if cancel || !open {
            self.stmt_editor = None;
        } else {
            self.stmt_editor = Some(ed);
        }
    }

    // =========================================================================
    // Modali Gestione Funzioni Utente
    // =========================================================================

    pub(super) fn open_new_function_editor(&mut self) {
        let t = self.lang.tr();
        self.func_editor = Some(FunctionEditor {
            editing_idx: None,
            name: String::new(),
            params: Vec::new(),
            has_return: false,
            return_type: VarType::Integer,
            return_var: t.func_ed_default_ret_var.into(),
            new_param_name: String::new(),
            new_param_type: VarType::Integer,
            new_param_array: false,
            new_param_matrix: false,
            error: None,
        });
    }

    pub(super) fn render_function_modals(&mut self, ctx: &egui::Context) {
        let lang = self.lang;
        let t = lang.tr();

        if self.show_func_manager {
            let mut open = true;
            let mut open_new = false;
            let mut edit_idx = None;
            let mut delete_idx = None;
            let mut select_idx = None;
            egui::Window::new(t.func_mgr_title)
                .id(Id::new("fg_func_manager"))
                .collapsible(false)
                .open(&mut open)
                .show(ctx, |ui| {
                    ui.set_min_width(360.0);
                    for (idx, func) in self.program.functions.iter().enumerate() {
                        ui.horizontal(|ui| {
                            let is_main = idx == 0;
                            let lbl = if is_main {
                                t.main_full.to_string()
                            } else {
                                func.display_header()
                            };
                            if ui
                                .selectable_label(self.current_func == idx, &lbl)
                                .clicked()
                            {
                                select_idx = Some(idx);
                            }
                            if !is_main {
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui.small_button(t.delete).clicked() {
                                            delete_idx = Some(idx);
                                        }
                                        if ui.small_button(t.edit).clicked() {
                                            edit_idx = Some(idx);
                                        }
                                    },
                                );
                            }
                        });
                    }
                    ui.separator();
                    if ui.button(t.func_mgr_new_btn).clicked() {
                        open_new = true;
                    }
                });
            if let Some(i) = select_idx {
                self.current_func = i;
            }
            if let Some(i) = delete_idx {
                if i > 0 && i < self.program.functions.len() {
                    self.push_undo();
                    self.program.functions.remove(i);
                    self.current_func = 0;
                    self.refresh_diagnostics();
                }
            }
            if let Some(i) = edit_idx {
                if let Some(f) = self.program.functions.get(i).cloned() {
                    self.func_editor = Some(FunctionEditor {
                        editing_idx: Some(i),
                        name: f.name,
                        params: f.params,
                        has_return: f.return_type.is_some(),
                        return_type: f.return_type.unwrap_or(VarType::Integer),
                        return_var: f.return_var,
                        new_param_name: String::new(),
                        new_param_type: VarType::Integer,
                        new_param_array: false,
                        new_param_matrix: false,
                        error: None,
                    });
                }
            }
            if open_new {
                self.open_new_function_editor();
            }
            if !open {
                self.show_func_manager = false;
            }
        }

        if let Some(mut fe) = self.func_editor.clone() {
            let mut open = true;
            let mut save = false;
            let mut cancel = false;
            egui::Window::new(if fe.editing_idx.is_some() {
                t.func_ed_props_title
            } else {
                t.func_ed_new_title
            })
            .id(Id::new("fg_func_editor"))
            .collapsible(false)
            .open(&mut open)
            .show(ctx, |ui| {
                ui.set_min_width(420.0);
                ui.label(t.func_ed_name);
                ui.text_edit_singleline(&mut fe.name);
                ui.separator();
                ui.label(t.func_ed_params);
                let mut remove_p = None;
                for (i, p) in fe.params.iter().enumerate() {
                    ui.horizontal(|ui| {
                        ui.label(format!(
                            "{} {}{}",
                            lang.var_type(p.var_type),
                            p.name,
                            if p.is_matrix {
                                "[][]"
                            } else if p.is_array {
                                "[]"
                            } else {
                                ""
                            }
                        ));
                        if ui.small_button("✕").clicked() {
                            remove_p = Some(i);
                        }
                    });
                }
                if let Some(i) = remove_p {
                    fe.params.remove(i);
                }
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut fe.new_param_name)
                            .desired_width(120.0)
                            .hint_text(t.func_ed_param_hint),
                    );
                    egui::ComboBox::from_id_salt("new_param_vt")
                        .selected_text(lang.var_type(fe.new_param_type))
                        .show_ui(ui, |ui| {
                            for vt in [
                                VarType::Integer,
                                VarType::Real,
                                VarType::String,
                                VarType::Boolean,
                            ] {
                                ui.selectable_value(&mut fe.new_param_type, vt, lang.var_type(vt));
                            }
                        });
                    if ui
                        .checkbox(&mut fe.new_param_array, t.func_ed_array)
                        .clicked()
                        && !fe.new_param_array
                    {
                        fe.new_param_matrix = false;
                    }
                    if ui
                        .checkbox(&mut fe.new_param_matrix, t.func_ed_matrix)
                        .clicked()
                        && fe.new_param_matrix
                    {
                        fe.new_param_array = true;
                    }
                    if ui.button(t.add).clicked() && !fe.new_param_name.trim().is_empty() {
                        fe.params.push(Parameter {
                            name: fe.new_param_name.trim().to_string(),
                            var_type: fe.new_param_type,
                            is_array: fe.new_param_array || fe.new_param_matrix,
                            is_matrix: fe.new_param_matrix,
                        });
                        fe.new_param_name.clear();
                    }
                });
                ui.separator();
                ui.checkbox(&mut fe.has_return, t.func_ed_returns);
                if fe.has_return {
                    ui.horizontal(|ui| {
                        egui::ComboBox::from_id_salt("ret_vt")
                            .selected_text(lang.var_type(fe.return_type))
                            .show_ui(ui, |ui| {
                                for vt in [
                                    VarType::Integer,
                                    VarType::Real,
                                    VarType::String,
                                    VarType::Boolean,
                                ] {
                                    ui.selectable_value(&mut fe.return_type, vt, lang.var_type(vt));
                                }
                            });
                        ui.label(t.func_ed_return_var);
                        ui.text_edit_singleline(&mut fe.return_var);
                    });
                }
                if let Some(err) = &fe.error {
                    ui.colored_label(Color32::from_rgb(190, 45, 45), err);
                }
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button(t.ok.trim()).clicked() {
                        save = true;
                    }
                    if ui.button(t.cancel).clicked() {
                        cancel = true;
                    }
                });
            });

            if save {
                let clean = fe.name.trim().to_string();
                if clean.is_empty() || clean.eq_ignore_ascii_case("Main") {
                    fe.error = Some(t.func_ed_invalid_name.into());
                    self.func_editor = Some(fe);
                } else {
                    self.push_undo();
                    if let Some(idx) = fe.editing_idx {
                        if let Some(f) = self.program.functions.get_mut(idx) {
                            f.name = clean;
                            f.params = fe.params;
                            f.return_type = fe.has_return.then_some(fe.return_type);
                            f.return_var = fe.return_var.trim().to_string();
                        }
                    } else {
                        self.program.functions.push(Function {
                            name: clean,
                            params: fe.params,
                            return_type: fe.has_return.then_some(fe.return_type),
                            return_var: fe.return_var.trim().to_string(),
                            body: Vec::new(),
                        });
                        self.current_func = self.program.functions.len() - 1;
                    }
                    self.func_editor = None;
                    self.refresh_diagnostics();
                }
            } else if cancel || !open {
                self.func_editor = None;
            } else {
                self.func_editor = Some(fe);
            }
        }
    }

    // =========================================================================
    // Modali Informazioni, Aiuto, MCP e Aggiornamenti
    // =========================================================================

    pub(super) fn render_info_modals(&mut self, ctx: &egui::Context) {
        let lang = self.lang;
        let t = lang.tr();

        // Informazioni Programma (F4)
        if self.show_program_info {
            let mut open = true;
            egui::Window::new(t.info_title)
                .id(Id::new("fg_program_info"))
                .collapsible(false)
                .open(&mut open)
                .show(ctx, |ui| {
                    ui.set_min_width(360.0);
                    ui.label(t.info_name);
                    ui.text_edit_singleline(&mut self.program.metadata.name);
                    ui.label(t.info_authors);
                    ui.text_edit_singleline(&mut self.program.metadata.authors);
                    ui.label(t.info_about);
                    ui.add(
                        egui::TextEdit::multiline(&mut self.program.metadata.about)
                            .desired_rows(3)
                            .desired_width(f32::INFINITY),
                    );
                });
            if !open {
                self.show_program_info = false;
            }
        }

        // Guida rapida e scorciatoie
        if self.show_help {
            let mut open = true;
            egui::Window::new(t.help_title)
                .id(Id::new("fg_quick_help"))
                .collapsible(false)
                .open(&mut open)
                .show(ctx, |ui| {
                    ui.set_min_width(420.0);
                    ui.label(t.help_tip1);
                    ui.label(t.help_tip2);
                    ui.label(t.help_tip3);
                    ui.label(t.help_tip4);
                    ui.separator();
                    ui.label(t.help_shortcuts_hdr);
                    ui.label(t.help_sc1);
                    ui.label(t.help_sc2);
                    ui.label(t.help_sc3);
                    ui.label(t.help_sc4);
                    ui.label(t.help_sc5);
                });
            if !open {
                self.show_help = false;
            }
        }

        // Informazioni su FlowgoCraft
        if self.show_about {
            let mut open = true;
            egui::Window::new(t.about_title)
                .id(Id::new("fg_about_modal"))
                .collapsible(false)
                .open(&mut open)
                .show(ctx, |ui| {
                    ui.heading(format!("FlowgoCraft v{CURRENT_VERSION}"));
                    ui.label(t.about_desc);
                    ui.add_space(6.0);
                    ui.label(t.about_f1);
                    ui.label(t.about_f2);
                    ui.label(t.about_f3);
                    ui.label(t.about_f4);
                    ui.label(lang.fmt_about_schemes(self.palettes.len()));
                    ui.add_space(8.0);
                    ui.separator();
                    ui.label(egui::RichText::new(t.about_credit).small().weak());
                });
            if !open {
                self.show_about = false;
            }
        }

        // Integrazione AI / Server MCP
        #[cfg(all(not(target_arch = "wasm32"), not(target_os = "android")))]
        if self.show_mcp_info && !self.exam_mode {
            let mut open = true;
            let cfg_json = crate::mcp::mcp_client_config_json();
            egui::Window::new(t.mcp_title)
                .id(Id::new("fg_mcp_info"))
                .collapsible(false)
                .open(&mut open)
                .show(ctx, |ui| {
                    ui.set_min_width(470.0);
                    ui.label(t.mcp_p1);
                    ui.label(t.mcp_p2);
                    ui.add_space(6.0);
                    ui.label(egui::RichText::new(t.mcp_tools_hdr).strong());
                    ui.label(t.mcp_t1);
                    ui.label(t.mcp_t2);
                    ui.label(t.mcp_t3);
                    ui.label(t.mcp_t4);
                    ui.label(t.mcp_t5);
                    ui.add_space(8.0);
                    ui.label(egui::RichText::new(t.mcp_cfg_hdr).strong());
                    let mut preview = cfg_json.clone();
                    ui.add(
                        egui::TextEdit::multiline(&mut preview)
                            .code_editor()
                            .desired_rows(8)
                            .desired_width(f32::INFINITY),
                    );
                    ui.add_space(6.0);
                    if ui.button(t.mcp_copy_btn).clicked() {
                        ui.ctx().copy_text(cfg_json);
                        self.status = t.status_mcp_copied.into();
                    }
                });
            if !open {
                self.show_mcp_info = false;
            }
        }

        // Sezione Aggiornamenti GitHub Releases
        #[cfg(all(not(target_arch = "wasm32"), not(target_os = "android")))]
        if self.show_update_modal {
            let mut open = true;
            let mut check_now = false;
            let mut install_now = false;
            let mut auto_toggled = false;
            egui::Window::new(t.upd_title)
                .id(Id::new("fg_update_modal"))
                .collapsible(false)
                .open(&mut open)
                .show(ctx, |ui| {
                    ui.set_min_width(450.0);
                    ui.horizontal(|ui| {
                        ui.label(lang.fmt_installed_version(CURRENT_VERSION));
                        ui.separator();
                        ui.hyperlink_to(
                            "github.com/nicsolas/FlowgoCraft",
                            "https://github.com/nicsolas/FlowgoCraft/releases",
                        );
                    });
                    ui.add_space(6.0);
                    ui.label(egui::RichText::new(&self.update_status).strong());
                    if let Some(info) = &self.available_update {
                        ui.add_space(6.0);
                        ui.label(lang.fmt_update_package(&info.asset_name));
                        if !info.notes.trim().is_empty() {
                            ui.add_space(4.0);
                            egui::ScrollArea::vertical()
                                .max_height(150.0)
                                .show(ui, |ui| {
                                    ui.label(&info.notes);
                                });
                        }
                        if !info.html_url.is_empty() {
                            ui.hyperlink_to(t.upd_open_github, &info.html_url);
                        }
                    }
                    ui.add_space(8.0);
                    if ui
                        .checkbox(&mut self.auto_check_updates, t.upd_auto_check)
                        .changed()
                    {
                        auto_toggled = true;
                    }
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        if ui
                            .add_enabled(!self.update_busy, egui::Button::new(t.upd_check_now))
                            .clicked()
                        {
                            check_now = true;
                        }
                        if self.available_update.is_some()
                            && ui
                                .add_enabled(
                                    !self.update_busy,
                                    egui::Button::new(
                                        egui::RichText::new(t.upd_download_install)
                                            .strong()
                                            .color(Color32::WHITE),
                                    )
                                    .fill(Color32::from_rgb(35, 145, 85)),
                                )
                                .clicked()
                        {
                            install_now = true;
                        }
                    });
                });
            if auto_toggled {
                self.save_settings();
            }
            if check_now {
                self.start_update_check(true);
            }
            if install_now {
                self.start_update_install();
            }
            if !open {
                self.show_update_modal = false;
            }
        }
    }

    // =========================================================================
    // Modali Trova Blocco (Ctrl+F) e Rinomina Variabile Sicura (F2)
    // =========================================================================

    pub(super) fn render_find_and_rename_modals(&mut self, ctx: &egui::Context) {
        let lang = self.lang;
        let t = lang.tr();

        if self.show_find_dialog {
            let mut open = true;
            let mut jump_target: Option<(String, usize)> = None;
            let matches = search_blocks(&self.program, &self.find_query);
            egui::Window::new(t.find_title)
                .id(Id::new("fg_find_block"))
                .collapsible(false)
                .open(&mut open)
                .show(ctx, |ui| {
                    ui.set_min_width(400.0);
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut self.find_query)
                                .desired_width(290.0)
                                .hint_text(t.find_query_hint),
                        );
                        if !self.find_query.trim().is_empty() {
                            ui.label(
                                egui::RichText::new(lang.fmt_find_matches(matches.len()))
                                    .small()
                                    .weak(),
                            );
                        }
                    });
                    ui.separator();
                    if self.find_query.trim().is_empty() {
                        ui.label(egui::RichText::new(t.find_query_hint).small().weak());
                    } else if matches.is_empty() {
                        ui.label(egui::RichText::new(t.find_no_matches).small().weak());
                    } else {
                        egui::ScrollArea::vertical()
                            .id_salt("fg_find_results")
                            .max_height(240.0)
                            .show(ui, |ui| {
                                for m in &matches {
                                    let label = format!("[{}] {}", m.func_name, m.snippet);
                                    if ui
                                        .selectable_label(
                                            self.selected_stmt == Some(m.stmt_id),
                                            label,
                                        )
                                        .clicked()
                                    {
                                        jump_target = Some((m.func_name.clone(), m.stmt_id));
                                    }
                                }
                            });
                    }
                });
            if let Some((func_name, stmt_id)) = jump_target {
                self.jump_to_block(&func_name, Some(stmt_id));
            }
            if !open || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                self.show_find_dialog = false;
            }
        }

        if self.show_rename_dialog {
            let mut open = true;
            let mut do_rename = false;
            let mut cancel = ctx.input(|i| i.key_pressed(egui::Key::Escape));
            egui::Window::new(t.rename_title)
                .id(Id::new("fg_rename_var"))
                .collapsible(false)
                .resizable(false)
                .open(&mut open)
                .show(ctx, |ui| {
                    ui.set_min_width(360.0);
                    ui.label(egui::RichText::new(t.rename_hint).small().weak());
                    ui.add_space(6.0);
                    ui.label(t.rename_old_lbl);
                    ui.add(
                        egui::TextEdit::singleline(&mut self.rename_old)
                            .desired_width(f32::INFINITY),
                    );
                    ui.add_space(4.0);
                    ui.label(t.rename_new_lbl);
                    let new_edit = ui.add(
                        egui::TextEdit::singleline(&mut self.rename_new)
                            .desired_width(f32::INFINITY),
                    );
                    if new_edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        do_rename = true;
                    }
                    if let Some(err) = &self.rename_error {
                        ui.add_space(4.0);
                        ui.colored_label(Color32::from_rgb(190, 45, 45), err);
                    }
                    ui.add_space(10.0);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button(t.cancel).clicked() {
                            cancel = true;
                        }
                        if ui
                            .button(egui::RichText::new(t.rename_btn).strong())
                            .clicked()
                        {
                            do_rename = true;
                        }
                    });
                });

            if do_rename {
                let old_name = self.rename_old.trim().to_string();
                let new_name = self.rename_new.trim().to_string();
                let mut candidate_func = self.program.functions[self.current_func].clone();
                match rename_variable_in_function(&mut candidate_func, &old_name, &new_name) {
                    Ok(count) => {
                        self.push_undo();
                        self.program.functions[self.current_func] = candidate_func;
                        self.stop_execution();
                        self.refresh_diagnostics();
                        if !self.exam_mode {
                            AppSettings::save_autosave(&self.program);
                        }
                        self.status = lang.fmt_renamed_var(&old_name, &new_name, count);
                        self.rename_error = None;
                        self.show_rename_dialog = false;
                    }
                    Err(e) => {
                        self.rename_error = Some(e);
                    }
                }
            } else if cancel || !open {
                self.rename_error = None;
                self.show_rename_dialog = false;
            }
        }
    }
}
