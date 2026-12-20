use crate::analyzer::DiagSeverity;
use crate::canvas::{
    apply_block_move, render_flowchart_with_overlays, CanvasAction, CanvasOverlayOptions,
};
use crate::model::InsertLocation;
#[cfg(not(target_arch = "wasm32"))]
use crate::model::Program;
#[cfg(not(target_arch = "wasm32"))]
use crate::settings::{mobile_projects_dir, AppSettings};
use crate::ui::i18n::Lang;
use crate::ui::{ContextMenu, FlowApp, InsertPopup};
use eframe::egui::{
    self, Color32, CornerRadius, FontId, Id, Pos2, RichText, Stroke, TextStyle, Vec2,
};
use std::collections::HashMap;
#[cfg(not(target_arch = "wasm32"))]
use std::fs;
#[cfg(not(target_arch = "wasm32"))]
use std::path::PathBuf;

/// Schede principali della barra di navigazione inferiore su Android / schermi stretti.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(crate) enum MobileTab {
    #[default]
    Flow,
    Console,
    Vars,
    Code,
    Tools,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(crate) enum MobileVarsSubtab {
    #[default]
    Variables,
    Trace,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(crate) enum MobileToolsSubtab {
    #[default]
    Turtle,
    Problems,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub(crate) enum MobileFileModal {
    Open,
    SaveAs,
}

/// Restituisce `true` quando l'app deve usare l'interfaccia touch mobile (sempre su Android/iOS,
/// oppure su finestre molto strette).
pub(crate) fn is_mobile_layout(screen_width: f32) -> bool {
    cfg!(any(target_os = "android", target_os = "ios")) || screen_width < 720.0
}

/// Applica dimensioni e spaziature touch-friendly allo stile egui per Android.
pub(crate) fn apply_mobile_touch_style(style: &mut egui::Style) {
    style.spacing.item_spacing = Vec2::new(8.0, 8.0);
    style.spacing.button_padding = Vec2::new(12.0, 8.0);
    style.spacing.interact_size = Vec2::new(44.0, 38.0);
    style.spacing.scroll = egui::style::ScrollStyle::floating();
    style
        .text_styles
        .insert(TextStyle::Body, FontId::proportional(15.5));
    style
        .text_styles
        .insert(TextStyle::Button, FontId::proportional(15.0));
    style
        .text_styles
        .insert(TextStyle::Heading, FontId::proportional(20.0));
    style
        .text_styles
        .insert(TextStyle::Small, FontId::proportional(12.5));
    style
        .text_styles
        .insert(TextStyle::Monospace, FontId::monospace(14.0));
}

#[cfg(not(target_arch = "wasm32"))]
fn list_mobile_project_files() -> Vec<PathBuf> {
    let dir = mobile_projects_dir();
    let _ = fs::create_dir_all(&dir);
    let mut files: Vec<PathBuf> = fs::read_dir(&dir)
        .ok()
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok().map(|entry| entry.path()))
        .filter(|p| {
            p.is_file()
                && p.extension()
                    .and_then(|e| e.to_str())
                    .map(|ext| {
                        matches!(
                            ext.to_ascii_lowercase().as_str(),
                            "fprg" | "flow" | "cpp" | "cc" | "cxx" | "py"
                        )
                    })
                    .unwrap_or(false)
        })
        .collect();
    files.sort();
    files
}

impl FlowApp {
    /// Renderizza l'intera interfaccia touch ottimizzata per Android / mobile.
    pub(super) fn render_mobile_ui(&mut self, ctx: &egui::Context) {
        // Porta l'utente sulla Console SOLO una volta quando scatta una nuova richiesta di Input,
        // lasciandolo sempre libero di tornare al Diagramma o alle altre schede.
        let waiting_input = self
            .interp
            .as_ref()
            .is_some_and(|i| i.pending_input.is_some());
        if waiting_input && !self.mobile_was_waiting_input && self.mobile_tab != MobileTab::Console
        {
            self.mobile_tab = MobileTab::Console;
            self.console_focus_needed = true;
        }
        self.mobile_was_waiting_input = waiting_input;

        if self.exam_mode && self.mobile_tab == MobileTab::Code {
            self.mobile_tab = MobileTab::Flow;
        }

        self.render_mobile_top_bar(ctx);
        self.render_mobile_execution_banner(ctx, waiting_input);
        self.render_mobile_bottom_nav(ctx, waiting_input);
        self.render_mobile_body(ctx);
        self.render_mobile_menu_sheet(ctx);
        #[cfg(not(target_arch = "wasm32"))]
        self.render_mobile_file_modal(ctx);
    }

    /// Barra contestuale di stato esecuzione con passaggio immediato tra Esecuzione e Diagramma.
    fn render_mobile_execution_banner(&mut self, ctx: &egui::Context, waiting_input: bool) {
        let Some(interp) = &self.interp else {
            return;
        };
        let is_en = self.lang.is_en();
        let (bg, fg, status_lbl) = if interp.error.is_some() {
            (
                Color32::from_rgb(138, 36, 36),
                Color32::WHITE,
                if is_en {
                    "✖ Runtime Error"
                } else {
                    "✖ Errore esecuzione"
                },
            )
        } else if waiting_input {
            (
                Color32::from_rgb(186, 118, 18),
                Color32::WHITE,
                if is_en {
                    "⌨ Waiting for input"
                } else {
                    "⌨ In attesa di input"
                },
            )
        } else if interp.finished {
            (
                Color32::from_rgb(32, 116, 74),
                Color32::WHITE,
                if is_en {
                    "✓ Execution finished"
                } else {
                    "✓ Esecuzione terminata"
                },
            )
        } else if self.running_auto && !self.paused {
            (
                Color32::from_rgb(30, 96, 178),
                Color32::WHITE,
                if is_en {
                    "▶ Running…"
                } else {
                    "▶ In esecuzione…"
                },
            )
        } else {
            (
                Color32::from_rgb(68, 82, 108),
                Color32::WHITE,
                if is_en { "⏸ Paused" } else { "⏸ In pausa" },
            )
        };

        egui::TopBottomPanel::top("fg_mobile_exec_banner")
            .frame(
                egui::Frame::new()
                    .fill(bg)
                    .inner_margin(egui::Margin::symmetric(10, 6)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(status_lbl).color(fg).strong().size(13.5));

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let stop_lbl = if is_en { "✕ Exit" } else { "✕ Chiudi" };
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new(stop_lbl).color(Color32::WHITE).size(12.5),
                                )
                                .fill(Color32::from_rgba_unmultiplied(0, 0, 0, 75))
                                .min_size(Vec2::new(0.0, 30.0))
                                .corner_radius(CornerRadius::same(8)),
                            )
                            .clicked()
                        {
                            self.stop_execution();
                            self.mobile_tab = MobileTab::Flow;
                        }

                        if self.mobile_tab != MobileTab::Flow {
                            let back_lbl = if is_en {
                                "← Flowchart"
                            } else {
                                "← Diagramma"
                            };
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new(back_lbl)
                                            .color(Color32::from_rgb(20, 24, 32))
                                            .strong()
                                            .size(13.0),
                                    )
                                    .fill(Color32::from_rgb(245, 248, 255))
                                    .min_size(Vec2::new(0.0, 30.0))
                                    .corner_radius(CornerRadius::same(8)),
                                )
                                .clicked()
                            {
                                self.mobile_tab = MobileTab::Flow;
                            }
                        } else {
                            let console_lbl = if waiting_input {
                                if is_en {
                                    "⌨ Answer →"
                                } else {
                                    "⌨ Rispondi →"
                                }
                            } else {
                                "▶ Console"
                            };
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new(console_lbl)
                                            .color(Color32::from_rgb(20, 24, 32))
                                            .strong()
                                            .size(13.0),
                                    )
                                    .fill(Color32::from_rgb(245, 248, 255))
                                    .min_size(Vec2::new(0.0, 30.0))
                                    .corner_radius(CornerRadius::same(8)),
                                )
                                .clicked()
                            {
                                self.mobile_tab = MobileTab::Console;
                                self.console_focus_needed = true;
                            }
                        }
                    });
                });
            });
    }

    fn render_mobile_top_bar(&mut self, ctx: &egui::Context) {
        let is_en = self.lang.is_en();
        let top_inset: i8 = if cfg!(target_os = "ios") {
            44
        } else if cfg!(target_os = "android") {
            28
        } else {
            6
        };
        let header_bg = if self.palette.is_dark() {
            Color32::from_rgb(24, 28, 36)
        } else {
            Color32::from_rgb(242, 245, 250)
        };
        let border_col = if self.palette.is_dark() {
            Color32::from_rgb(48, 56, 70)
        } else {
            Color32::from_rgb(210, 218, 230)
        };

        egui::TopBottomPanel::top("fg_mobile_top_bar")
            .frame(
                egui::Frame::new()
                    .fill(header_bg)
                    .inner_margin(egui::Margin {
                        left: 10,
                        right: 10,
                        top: top_inset,
                        bottom: 8,
                    })
                    .stroke(Stroke::new(1.0_f32, border_col)),
            )
            .show(ctx, |ui| {
                // Riga 1: Menu + Titolo/Funzione + Controlli esecuzione
                ui.horizontal(|ui| {
                    let menu_btn = egui::Button::new(RichText::new("☰").size(20.0))
                        .min_size(Vec2::new(42.0, 38.0))
                        .corner_radius(CornerRadius::same(10));
                    if ui.add(menu_btn).clicked() {
                        self.show_mobile_menu = !self.show_mobile_menu;
                    }

                    let doc_name = self
                        .file_path
                        .as_ref()
                        .and_then(|p| p.file_name())
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_else(|| "FlowgoCraft".to_string());
                    let short_doc: String = doc_name.chars().take(14).collect();
                    let title = if self.dirty {
                        format!("{short_doc} •")
                    } else {
                        short_doc
                    };
                    let func_name = self
                        .program
                        .functions
                        .get(self.current_func)
                        .map(|f| f.name.as_str())
                        .unwrap_or("Main");
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        ui.label(RichText::new(title).strong().size(15.0));
                        let sub = if self.exam_mode {
                            format!("{func_name} · EXAM")
                        } else {
                            format!("fn {func_name}()")
                        };
                        if ui
                            .add(
                                egui::Button::new(RichText::new(sub).size(12.0).color(
                                    if self.exam_mode {
                                        Color32::from_rgb(235, 85, 85)
                                    } else {
                                        ui.visuals().weak_text_color()
                                    },
                                ))
                                .frame(false),
                            )
                            .clicked()
                        {
                            self.show_func_manager = true;
                        }
                    });

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let is_running = self.running_auto && !self.paused;
                        let has_interp = self.interp.is_some();

                        if has_interp {
                            let stop_btn = egui::Button::new(
                                RichText::new("⏹").size(18.0).color(Color32::WHITE),
                            )
                            .fill(Color32::from_rgb(198, 56, 56))
                            .min_size(Vec2::new(40.0, 38.0))
                            .corner_radius(CornerRadius::same(10));
                            if ui.add(stop_btn).clicked() {
                                self.stop_execution();
                            }
                        }

                        let step_btn = egui::Button::new(RichText::new("⏭").size(18.0))
                            .min_size(Vec2::new(40.0, 38.0))
                            .corner_radius(CornerRadius::same(10));
                        if ui.add(step_btn).clicked() {
                            self.step_once();
                        }

                        let run_label = if is_running { "⏸" } else { "▶" };
                        let run_fill = if is_running {
                            Color32::from_rgb(212, 146, 36)
                        } else {
                            Color32::from_rgb(38, 152, 82)
                        };
                        let run_btn = egui::Button::new(
                            RichText::new(run_label).size(18.0).color(Color32::WHITE),
                        )
                        .fill(run_fill)
                        .min_size(Vec2::new(46.0, 38.0))
                        .corner_radius(CornerRadius::same(10));
                        if ui.add(run_btn).clicked() {
                            if is_running {
                                self.pause_execution();
                            } else {
                                self.start_or_resume_run();
                            }
                        }
                    });
                });

                // Riga 2 (solo scheda Flow): barra contestuale blocco selezionato oppure controlli rapidi canvas
                if self.mobile_tab == MobileTab::Flow {
                    ui.add_space(6.0);
                    egui::ScrollArea::horizontal()
                        .id_salt("fg_mobile_action_strip")
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                if let Some(sel_id) = self.selected_stmt {
                                    let edit_txt = if is_en { "✎ Edit" } else { "✎ Modifica" };
                                    if ui
                                        .add(
                                            egui::Button::new(RichText::new(edit_txt).strong())
                                                .fill(Color32::from_rgb(44, 114, 214))
                                                .min_size(Vec2::new(0.0, 34.0))
                                                .corner_radius(CornerRadius::same(8)),
                                        )
                                        .clicked()
                                    {
                                        self.open_stmt_editor(sel_id);
                                    }

                                    let copy_txt = if is_en { "Copy" } else { "Copia" };
                                    if ui
                                        .add(
                                            egui::Button::new(copy_txt)
                                                .min_size(Vec2::new(0.0, 34.0))
                                                .corner_radius(CornerRadius::same(8)),
                                        )
                                        .clicked()
                                    {
                                        self.copy_selected();
                                    }

                                    let del_txt =
                                        if is_en { "🗑 Delete" } else { "🗑 Elimina" };
                                    if ui
                                        .add(
                                            egui::Button::new(
                                                RichText::new(del_txt)
                                                    .color(Color32::from_rgb(235, 90, 90)),
                                            )
                                            .min_size(Vec2::new(0.0, 34.0))
                                            .corner_radius(CornerRadius::same(8)),
                                        )
                                        .clicked()
                                    {
                                        self.delete_selected();
                                    }

                                    if ui
                                        .add(
                                            egui::Button::new("✕")
                                                .min_size(Vec2::new(34.0, 34.0))
                                                .corner_radius(CornerRadius::same(8)),
                                        )
                                        .clicked()
                                    {
                                        self.selected_stmt = None;
                                    }
                                } else {
                                    if ui
                                        .add_enabled(
                                            !self.undo_stack.is_empty(),
                                            egui::Button::new("↶")
                                                .min_size(Vec2::new(38.0, 34.0))
                                                .corner_radius(CornerRadius::same(8)),
                                        )
                                        .clicked()
                                    {
                                        self.undo();
                                    }
                                    if ui
                                        .add_enabled(
                                            !self.redo_stack.is_empty(),
                                            egui::Button::new("↷")
                                                .min_size(Vec2::new(38.0, 34.0))
                                                .corner_radius(CornerRadius::same(8)),
                                        )
                                        .clicked()
                                    {
                                        self.redo();
                                    }
                                    if self.interp.as_ref().is_some_and(|i| i.can_step_back()) {
                                        let back_txt =
                                            if is_en { "◀ Back" } else { "◀ Indietro" };
                                        if ui
                                            .add(
                                                egui::Button::new(back_txt)
                                                    .min_size(Vec2::new(0.0, 34.0))
                                                    .corner_radius(CornerRadius::same(8)),
                                            )
                                            .clicked()
                                        {
                                            self.step_back();
                                        }
                                    }
                                    ui.separator();
                                    if ui
                                        .add(
                                            egui::Button::new("−")
                                                .min_size(Vec2::new(36.0, 34.0))
                                                .corner_radius(CornerRadius::same(8)),
                                        )
                                        .clicked()
                                    {
                                        self.zoom = (self.zoom - 0.15).max(0.5);
                                    }
                                    ui.label(
                                        RichText::new(format!("{:.0}%", self.zoom * 100.0))
                                            .size(13.0)
                                            .strong(),
                                    );
                                    if ui
                                        .add(
                                            egui::Button::new("+")
                                                .min_size(Vec2::new(36.0, 34.0))
                                                .corner_radius(CornerRadius::same(8)),
                                        )
                                        .clicked()
                                    {
                                        self.zoom = (self.zoom + 0.15).min(2.0);
                                    }
                                    if ui
                                        .add(
                                            egui::Button::new("⊡ Fit")
                                                .min_size(Vec2::new(0.0, 34.0))
                                                .corner_radius(CornerRadius::same(8)),
                                        )
                                        .clicked()
                                    {
                                        self.zoom_to_fit();
                                    }
                                }
                            });
                        });
                }
            });
    }

    fn render_mobile_bottom_nav(&mut self, ctx: &egui::Context, waiting_input: bool) {
        let is_en = self.lang.is_en();
        let bottom_inset: i8 = if cfg!(target_os = "ios") {
            22
        } else if cfg!(target_os = "android") {
            16
        } else {
            6
        };
        let bar_bg = if self.palette.is_dark() {
            Color32::from_rgb(22, 26, 34)
        } else {
            Color32::from_rgb(242, 245, 250)
        };
        let border_col = if self.palette.is_dark() {
            Color32::from_rgb(48, 56, 70)
        } else {
            Color32::from_rgb(210, 218, 230)
        };
        let active_fill = if self.palette.is_dark() {
            Color32::from_rgba_unmultiplied(64, 138, 240, 56)
        } else {
            Color32::from_rgba_unmultiplied(44, 114, 214, 34)
        };
        let active_stroke = Color32::from_rgb(76, 152, 255);
        let diag_count = self.diagnostics.len();

        let mut tabs: Vec<(MobileTab, &str, &str, Option<Color32>)> = vec![
            (
                MobileTab::Flow,
                "📐",
                if is_en { "Flow" } else { "Diagramma" },
                None,
            ),
            (
                MobileTab::Console,
                "▶",
                "Console",
                waiting_input.then_some(Color32::from_rgb(245, 175, 40)),
            ),
            (
                MobileTab::Vars,
                "📊",
                if is_en { "Vars" } else { "Variabili" },
                None,
            ),
        ];
        if !self.exam_mode {
            tabs.push((
                MobileTab::Code,
                "💻",
                if is_en { "Code" } else { "Codice" },
                None,
            ));
        }
        tabs.push((
            MobileTab::Tools,
            "🛠",
            if is_en { "Tools" } else { "Extra" },
            (diag_count > 0).then_some(Color32::from_rgb(235, 85, 85)),
        ));

        egui::TopBottomPanel::bottom("fg_mobile_bottom_nav")
            .frame(
                egui::Frame::new()
                    .fill(bar_bg)
                    .inner_margin(egui::Margin {
                        left: 6,
                        right: 6,
                        top: 5,
                        bottom: bottom_inset,
                    })
                    .stroke(Stroke::new(1.0_f32, border_col)),
            )
            .show(ctx, |ui| {
                if !self.status.trim().is_empty() {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(&self.status)
                                .size(11.5)
                                .color(ui.visuals().weak_text_color()),
                        );
                    });
                    ui.add_space(3.0);
                }
                let count = tabs.len() as f32;
                let item_w = ((ui.available_width() - 6.0 * (count - 1.0)) / count).max(52.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    for (tab, icon, label, badge) in tabs {
                        let active = self.mobile_tab == tab;
                        let text = if badge.is_some() {
                            format!("{icon}•\n{label}")
                        } else {
                            format!("{icon}\n{label}")
                        };
                        let rich = if active {
                            RichText::new(text).color(active_stroke).strong().size(12.0)
                        } else if let Some(bcol) = badge {
                            RichText::new(text).color(bcol).strong().size(12.0)
                        } else {
                            RichText::new(text).size(12.0)
                        };
                        let btn = egui::Button::new(rich)
                            .fill(if active {
                                active_fill
                            } else {
                                Color32::TRANSPARENT
                            })
                            .stroke(if active {
                                Stroke::new(1.2_f32, active_stroke)
                            } else {
                                Stroke::NONE
                            })
                            .min_size(Vec2::new(item_w, 48.0))
                            .corner_radius(CornerRadius::same(12));
                        if ui.add(btn).clicked() {
                            self.mobile_tab = tab;
                            if tab == MobileTab::Console {
                                self.console_focus_needed = true;
                            }
                        }
                    }
                });
            });
    }

    fn render_mobile_body(&mut self, ctx: &egui::Context) {
        let is_en = self.lang.is_en();
        match self.mobile_tab {
            MobileTab::Flow => {
                // Supporto pinch-to-zoom a due dita sul diagramma
                let zoom_delta = ctx.input(|i| i.zoom_delta());
                if (zoom_delta - 1.0).abs() > 0.005 {
                    self.zoom = (self.zoom * zoom_delta).clamp(0.45, 2.2);
                }

                let mut actions = Vec::new();
                let mut move_request = None;
                let mut toggle_collapse: Option<usize> = None;
                let mut fab_add_block = false;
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
                            let msg = if is_en { &d.message_en } else { &d.message_it };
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
                            .id_salt("fg_mobile_canvas_scroll")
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
                        let res = render_res_ex.base;
                        actions = res.actions;
                        move_request = res.move_request;

                        // Pulsante fluttuante "+ Blocco" in basso a destra per inserimento rapido touch
                        let vp = scroll_out.inner_rect;
                        let fab_size = Vec2::new(118.0, 44.0);
                        let fab_pos = Pos2::new(
                            vp.right() - fab_size.x - 14.0,
                            vp.bottom() - fab_size.y - 14.0,
                        );
                        let fab_rect = egui::Rect::from_min_size(fab_pos, fab_size);
                        let fab_lbl = if is_en { "＋ Block" } else { "＋ Blocco" };
                        ui.scope_builder(egui::UiBuilder::new().max_rect(fab_rect), |ui| {
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new(fab_lbl)
                                            .color(Color32::WHITE)
                                            .strong()
                                            .size(15.0),
                                    )
                                    .fill(Color32::from_rgb(44, 114, 214))
                                    .min_size(fab_size)
                                    .corner_radius(CornerRadius::same(22)),
                                )
                                .clicked()
                            {
                                fab_add_block = true;
                            }
                        });
                    });

                if fab_add_block {
                    let end_idx = self.program.functions[self.current_func].body.len();
                    self.context_menu = None;
                    self.insert_popup = Some(InsertPopup {
                        loc: InsertLocation {
                            parent: None,
                            index: end_idx,
                        },
                        pos: ctx.screen_rect().center(),
                    });
                }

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
                    }
                }
                for act in actions {
                    match act {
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
            MobileTab::Console => {
                egui::CentralPanel::default().show(ctx, |ui| {
                    self.render_console_panel(ui);
                });
            }
            MobileTab::Vars => {
                egui::CentralPanel::default().show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        let vars_lbl = if is_en { "Variables" } else { "Variabili" };
                        let trace_lbl = if is_en { "Trace Table" } else { "Traccia" };
                        if ui
                            .selectable_label(
                                self.mobile_vars_subtab == MobileVarsSubtab::Variables,
                                RichText::new(vars_lbl).strong(),
                            )
                            .clicked()
                        {
                            self.mobile_vars_subtab = MobileVarsSubtab::Variables;
                        }
                        if ui
                            .selectable_label(
                                self.mobile_vars_subtab == MobileVarsSubtab::Trace,
                                RichText::new(trace_lbl).strong(),
                            )
                            .clicked()
                        {
                            self.mobile_vars_subtab = MobileVarsSubtab::Trace;
                        }
                    });
                    ui.separator();
                    match self.mobile_vars_subtab {
                        MobileVarsSubtab::Variables => self.render_variable_watch(ui),
                        MobileVarsSubtab::Trace => self.render_trace_table(ui),
                    }
                });
            }
            MobileTab::Code => {
                egui::CentralPanel::default().show(ctx, |ui| {
                    self.render_source_code_viewer(ui);
                });
            }
            MobileTab::Tools => {
                egui::CentralPanel::default().show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        let turtle_lbl = if is_en {
                            "🐢 Turtle"
                        } else {
                            "🐢 Tartaruga"
                        };
                        let prob_lbl = if is_en {
                            format!("⚠ Problems ({})", self.diagnostics.len())
                        } else {
                            format!("⚠ Problemi ({})", self.diagnostics.len())
                        };
                        if ui
                            .selectable_label(
                                self.mobile_tools_subtab == MobileToolsSubtab::Turtle,
                                RichText::new(turtle_lbl).strong(),
                            )
                            .clicked()
                        {
                            self.mobile_tools_subtab = MobileToolsSubtab::Turtle;
                        }
                        if ui
                            .selectable_label(
                                self.mobile_tools_subtab == MobileToolsSubtab::Problems,
                                RichText::new(prob_lbl).strong(),
                            )
                            .clicked()
                        {
                            self.mobile_tools_subtab = MobileToolsSubtab::Problems;
                        }
                    });
                    ui.separator();
                    match self.mobile_tools_subtab {
                        MobileToolsSubtab::Turtle => self.render_turtle_viewer(ui),
                        MobileToolsSubtab::Problems => self.render_problems_panel(ui),
                    }
                });
            }
        }
    }

    fn render_mobile_menu_sheet(&mut self, ctx: &egui::Context) {
        if !self.show_mobile_menu {
            return;
        }
        let is_en = self.lang.is_en();
        let max_w = (ctx.screen_rect().width() - 28.0).clamp(260.0, 420.0);
        let mut open = true;
        let title = if is_en {
            "☰ FlowgoCraft Menu"
        } else {
            "☰ Menu FlowgoCraft"
        };

        egui::Window::new(title)
            .id(Id::new("fg_mobile_menu_sheet"))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_TOP, Vec2::new(0.0, 72.0))
            .default_width(max_w)
            .max_width(max_w)
            .open(&mut open)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .max_height((ctx.screen_rect().height() - 180.0).max(240.0))
                    .show(ui, |ui| {
                        let full_btn = |ui: &mut egui::Ui, label: &str| {
                            ui.add(
                                egui::Button::new(RichText::new(label).size(15.0))
                                    .min_size(Vec2::new(ui.available_width(), 40.0))
                                    .corner_radius(CornerRadius::same(8)),
                            )
                            .clicked()
                        };

                        ui.label(
                            RichText::new(if is_en {
                                "File & Projects"
                            } else {
                                "File e Progetti"
                            })
                            .strong(),
                        );
                        if full_btn(
                            ui,
                            if is_en {
                                "📄 New Flowchart"
                            } else {
                                "📄 Nuovo Diagramma"
                            },
                        ) {
                            self.new_diagram();
                            self.show_mobile_menu = false;
                            self.mobile_tab = MobileTab::Flow;
                        }
                        if full_btn(
                            ui,
                            if is_en {
                                "📂 Open / Examples…"
                            } else {
                                "📂 Apri / Esempi…"
                            },
                        ) {
                            self.show_mobile_menu = false;
                            self.open_file(ctx);
                        }
                        if full_btn(ui, if is_en { "💾 Save" } else { "💾 Salva" }) {
                            self.show_mobile_menu = false;
                            self.save_file(false);
                        }
                        if full_btn(
                            ui,
                            if is_en {
                                "💾 Save As…"
                            } else {
                                "💾 Salva con nome…"
                            },
                        ) {
                            self.show_mobile_menu = false;
                            self.save_file(true);
                        }

                        ui.separator();
                        ui.label(RichText::new(if is_en { "Export" } else { "Esporta" }).strong());
                        if full_btn(
                            ui,
                            if is_en {
                                "🖼 Export SVG"
                            } else {
                                "🖼 Esporta SVG"
                            },
                        ) {
                            self.export_svg();
                            self.show_mobile_menu = false;
                        }
                        if full_btn(
                            ui,
                            if is_en {
                                "📑 Export HTML Sheet"
                            } else {
                                "📑 Esporta Scheda HTML"
                            },
                        ) {
                            self.export_html_report();
                            self.show_mobile_menu = false;
                        }

                        ui.separator();
                        ui.label(
                            RichText::new(if is_en {
                                "Tools & Appearance"
                            } else {
                                "Strumenti e Aspetto"
                            })
                            .strong(),
                        );
                        if full_btn(
                            ui,
                            if is_en {
                                "ƒ Functions Manager"
                            } else {
                                "ƒ Gestione Funzioni"
                            },
                        ) {
                            self.show_func_manager = true;
                            self.show_mobile_menu = false;
                        }
                        if full_btn(
                            ui,
                            if is_en {
                                "🔍 Find Block"
                            } else {
                                "🔍 Trova Blocco"
                            },
                        ) {
                            self.show_find_dialog = true;
                            self.show_mobile_menu = false;
                        }
                        if full_btn(
                            ui,
                            if is_en {
                                "✏ Rename Variable"
                            } else {
                                "✏ Rinomina Variabile"
                            },
                        ) {
                            self.open_rename_dialog();
                            self.show_mobile_menu = false;
                        }
                        if full_btn(
                            ui,
                            if is_en {
                                "🧪 Auto-Grader"
                            } else {
                                "🧪 Test Automatici"
                            },
                        ) {
                            self.show_grader = true;
                            self.show_mobile_menu = false;
                        }
                        if full_btn(
                            ui,
                            if is_en {
                                "🎨 Color Themes"
                            } else {
                                "🎨 Temi Colore"
                            },
                        ) {
                            self.show_theme_picker = true;
                            self.show_mobile_menu = false;
                        }

                        ui.separator();
                        let lang_btn = if is_en {
                            "🌐 Language: English → Italiano"
                        } else {
                            "🌐 Lingua: Italiano → English"
                        };
                        if full_btn(ui, lang_btn) {
                            let next = if is_en { Lang::It } else { Lang::En };
                            self.set_lang(ctx, next);
                            self.show_mobile_menu = false;
                        }
                        if !self.exam_locked {
                            let exam_lbl = if self.exam_mode {
                                if is_en {
                                    "🔓 Disable Exam Mode"
                                } else {
                                    "🔓 Disattiva Modalità Verifica"
                                }
                            } else if is_en {
                                "🔒 Enable Exam Mode"
                            } else {
                                "🔒 Attiva Modalità Verifica"
                            };
                            if full_btn(ui, exam_lbl) {
                                self.set_exam_mode(ctx, !self.exam_mode);
                                self.show_mobile_menu = false;
                            }
                        }
                        if full_btn(
                            ui,
                            if is_en {
                                "ℹ About FlowgoCraft"
                            } else {
                                "ℹ Informazioni"
                            },
                        ) {
                            self.show_about = true;
                            self.show_mobile_menu = false;
                        }
                    });
            });

        if !open {
            self.show_mobile_menu = false;
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn render_mobile_file_modal(&mut self, ctx: &egui::Context) {
        let Some(mode) = self.mobile_file_modal else {
            return;
        };
        let is_en = self.lang.is_en();
        let max_w = (ctx.screen_rect().width() - 28.0).clamp(270.0, 440.0);
        let mut open = true;

        match mode {
            MobileFileModal::Open => {
                let title = if is_en {
                    "📂 Open Flowchart / Examples"
                } else {
                    "📂 Apri Diagramma / Esempi"
                };
                let mut open_path: Option<PathBuf> = None;
                let mut delete_path: Option<PathBuf> = None;
                let mut load_example: Option<(Program, String)> = None;

                egui::Window::new(title)
                    .id(Id::new("fg_mobile_open_modal"))
                    .collapsible(false)
                    .resizable(false)
                    .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                    .default_width(max_w)
            .max_width(max_w)
                    .open(&mut open)
                    .show(ctx, |ui| {
                        egui::ScrollArea::vertical()
                            .max_height((ctx.screen_rect().height() - 180.0).max(240.0))
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new(if is_en {
                                        "Saved Projects"
                                    } else {
                                        "Progetti Salvati"
                                    })
                                    .strong(),
                                );
                                let files = list_mobile_project_files();
                                if files.is_empty() {
                                    ui.label(
                                        RichText::new(if is_en {
                                            "No saved files yet. Use Save to store .fprg files here."
                                        } else {
                                            "Nessun file salvato. Usa Salva per salvare i tuoi .fprg qui."
                                        })
                                        .weak(),
                                    );
                                } else {
                                    for p in files {
                                        let name = p
                                            .file_name()
                                            .unwrap_or_default()
                                            .to_string_lossy()
                                            .into_owned();
                                        ui.horizontal(|ui| {
                                            if ui
                                                .add(
                                                    egui::Button::new(format!("📄 {name}"))
                                                        .min_size(Vec2::new(
                                                            (ui.available_width() - 48.0).max(120.0),
                                                            38.0,
                                                        ))
                                                        .corner_radius(CornerRadius::same(8)),
                                                )
                                                .clicked()
                                            {
                                                open_path = Some(p.clone());
                                            }
                                            if ui
                                                .add(
                                                    egui::Button::new("🗑")
                                                        .min_size(Vec2::new(38.0, 38.0))
                                                        .corner_radius(CornerRadius::same(8)),
                                                )
                                                .clicked()
                                            {
                                                delete_path = Some(p);
                                            }
                                        });
                                    }
                                }

                                if !self.exam_mode {
                                    ui.add_space(10.0);
                                    ui.separator();
                                    ui.label(
                                        RichText::new(if is_en {
                                            "Built-in Examples"
                                        } else {
                                            "Esempi Didattici Pronti"
                                        })
                                        .strong(),
                                    );
                                    let examples: Vec<(&str, Program)> = vec![
                                        (
                                            if is_en {
                                                "Even or Odd"
                                            } else {
                                                "Pari o Dispari"
                                            },
                                            Program::example_even_odd(),
                                        ),
                                        (
                                            if is_en {
                                                "Sum of First N"
                                            } else {
                                                "Somma dei Primi N"
                                            },
                                            Program::example_sum_loop(),
                                        ),
                                        (
                                            if is_en {
                                                "Maximum of N"
                                            } else {
                                                "Massimo di N Numeri"
                                            },
                                            Program::example_max_of_n(),
                                        ),
                                        (
                                            if is_en {
                                                "Grade Average (Array)"
                                            } else {
                                                "Media Voti (Array)"
                                            },
                                            Program::example_array_average(),
                                        ),
                                        (
                                            if is_en {
                                                "2D Matrix Diagonal"
                                            } else {
                                                "Matrice 2D (Diagonale)"
                                            },
                                            Program::example_matrix_2d(),
                                        ),
                                        (
                                            if is_en {
                                                "Turtle Star"
                                            } else {
                                                "Stella Tartaruga"
                                            },
                                            Program::example_turtle_star(),
                                        ),
                                    ];
                                    for (lbl, prog) in examples {
                                        if ui
                                            .add(
                                                egui::Button::new(format!("✨ {lbl}"))
                                                    .min_size(Vec2::new(ui.available_width(), 38.0))
                                                    .corner_radius(CornerRadius::same(8)),
                                            )
                                            .clicked()
                                        {
                                            load_example = Some((prog, lbl.to_string()));
                                        }
                                    }
                                }
                            });
                    });

                if let Some(p) = delete_path {
                    let _ = fs::remove_file(&p);
                }
                if let Some(p) = open_path {
                    if let Err(e) = self.open_path(&p) {
                        self.status = self.lang.fmt_open_error(&e);
                    } else {
                        self.mobile_tab = MobileTab::Flow;
                    }
                    self.mobile_file_modal = None;
                } else if let Some((prog, lbl)) = load_example {
                    let is_turtle = lbl.to_ascii_lowercase().contains("turtle")
                        || lbl.to_ascii_lowercase().contains("tartaruga");
                    self.load_example(prog, &lbl, is_turtle);
                    self.mobile_tab = MobileTab::Flow;
                    self.mobile_file_modal = None;
                } else if !open {
                    self.mobile_file_modal = None;
                }
            }
            MobileFileModal::SaveAs => {
                let title = if is_en {
                    "💾 Save Flowchart (.fprg)"
                } else {
                    "💾 Salva Diagramma (.fprg)"
                };
                let mut do_save = false;
                let mut do_cancel = false;

                egui::Window::new(title)
                    .id(Id::new("fg_mobile_save_modal"))
                    .collapsible(false)
                    .resizable(false)
                    .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                    .default_width(max_w)
                    .max_width(max_w)
                    .open(&mut open)
                    .show(ctx, |ui| {
                        ui.label(if is_en {
                            "File name:"
                        } else {
                            "Nome del file:"
                        });
                        let resp = ui.add(
                            egui::TextEdit::singleline(&mut self.mobile_save_name)
                                .desired_width(f32::INFINITY)
                                .hint_text("diagramma.fprg"),
                        );
                        if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                            do_save = true;
                        }
                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new(if is_en { "Save" } else { "Salva" })
                                            .color(Color32::WHITE)
                                            .strong(),
                                    )
                                    .fill(Color32::from_rgb(38, 152, 82))
                                    .min_size(Vec2::new(110.0, 40.0))
                                    .corner_radius(CornerRadius::same(8)),
                                )
                                .clicked()
                            {
                                do_save = true;
                            }
                            if ui
                                .add(
                                    egui::Button::new(if is_en { "Cancel" } else { "Annulla" })
                                        .min_size(Vec2::new(100.0, 40.0))
                                        .corner_radius(CornerRadius::same(8)),
                                )
                                .clicked()
                            {
                                do_cancel = true;
                            }
                        });
                    });
                if do_cancel {
                    open = false;
                }

                if do_save {
                    let raw = self.mobile_save_name.trim();
                    let base = if raw.is_empty() {
                        "diagramma.fprg".to_string()
                    } else if raw.to_ascii_lowercase().ends_with(".fprg") {
                        raw.to_string()
                    } else {
                        format!("{raw}.fprg")
                    };
                    let safe_name: String = base
                        .chars()
                        .map(|c| match c {
                            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
                            other => other,
                        })
                        .collect();
                    let dir = mobile_projects_dir();
                    let _ = fs::create_dir_all(&dir);
                    let path = dir.join(&safe_name);
                    let xml = self.program.to_fprg_xml();
                    match fs::write(&path, xml) {
                        Ok(()) => {
                            self.file_path = Some(path);
                            self.dirty = false;
                            if !self.exam_mode {
                                AppSettings::save_autosave(&self.program);
                            }
                            self.save_settings();
                            self.status = self.lang.fmt_saved(&safe_name);
                            self.mobile_file_modal = None;
                        }
                        Err(e) => {
                            self.status = self.lang.fmt_save_error(&e.to_string());
                        }
                    }
                } else if !open {
                    self.mobile_file_modal = None;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_mobile_layout_threshold() {
        assert!(is_mobile_layout(390.0));
        assert!(is_mobile_layout(719.0));
        if !cfg!(target_os = "android") {
            assert!(!is_mobile_layout(1280.0));
        }
    }
}
