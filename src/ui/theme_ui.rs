use crate::theme::{mix_color, parse_schemes_from_zip_bytes, BlockStyle, BlockStyleKind, Palette};
use crate::ui::FlowApp;
use eframe::egui::{self, Color32, Sense, Stroke, Vec2};
use std::collections::BTreeMap;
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

fn block_base_fill(palette: &Palette, kind: BlockStyleKind) -> Color32 {
    match kind {
        BlockStyleKind::Start => palette.terminator,
        BlockStyleKind::End => palette.end_fill,
        BlockStyleKind::Declare => palette.declare,
        BlockStyleKind::Assign => palette.assign,
        BlockStyleKind::Input => palette.input,
        BlockStyleKind::Output => palette.output,
        BlockStyleKind::Decision => palette.decision,
        BlockStyleKind::Loop => palette.loop_fill,
        BlockStyleKind::Call => palette.call_fill,
        BlockStyleKind::Comment => palette.comment_fill,
    }
}

/// Filtro rapido chiari/scuri nel selettore schemi colori.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(crate) enum ThemeBrightnessFilter {
    #[default]
    All,
    Light,
    Dark,
}

/// Filtra gli schemi colori live per nome, categoria, autore, descrizione e luminosità.
pub(crate) fn filter_palettes<'a>(
    palettes: &'a [Palette],
    query: &str,
    brightness: ThemeBrightnessFilter,
) -> Vec<&'a Palette> {
    let q = query.trim().to_ascii_lowercase();
    palettes
        .iter()
        .filter(|p| match brightness {
            ThemeBrightnessFilter::All => true,
            ThemeBrightnessFilter::Light => !p.is_dark(),
            ThemeBrightnessFilter::Dark => p.is_dark(),
        })
        .filter(|p| {
            if q.is_empty() {
                return true;
            }
            p.name.to_ascii_lowercase().contains(&q)
                || p.category.to_ascii_lowercase().contains(&q)
                || p.author.to_ascii_lowercase().contains(&q)
                || p.about.to_ascii_lowercase().contains(&q)
        })
        .collect()
}

impl FlowApp {
    pub(super) fn import_schemes_dialog(&mut self, ctx: &egui::Context) {
        let _ = ctx;
        #[cfg(all(
            not(target_arch = "wasm32"),
            not(target_os = "android"),
            not(target_os = "ios")
        ))]
        {
            let lang = self.lang;
            let t = lang.tr();
            if let Some(path) = rfd::FileDialog::new()
                .add_filter(t.filter_color_schemes, &["zip", "fclr"])
                .pick_file()
            {
                let fname = path
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned();
                match fs::read(&path) {
                    Ok(bytes) => self.import_schemes_from_bytes(ctx, &fname, &bytes),
                    Err(e) => {
                        let is_fclr = fname.to_ascii_lowercase().ends_with(".fclr");
                        self.status = if is_fclr {
                            lang.fmt_fclr_error(&e.to_string())
                        } else {
                            lang.fmt_zip_error(&e.to_string())
                        };
                    }
                }
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            crate::web_io::trigger_file_upload(
                crate::web_io::UploadKind::ColorSchemes,
                ".zip,.fclr",
                false,
                ctx.clone(),
            );
        }
    }

    pub(super) fn import_schemes_from_bytes(
        &mut self,
        ctx: &egui::Context,
        fname: &str,
        bytes: &[u8],
    ) {
        let lang = self.lang;
        let ext = fname
            .rsplit_once('.')
            .map(|(_, e)| e.to_ascii_lowercase())
            .unwrap_or_default();
        if ext == "fclr" {
            let txt = String::from_utf8_lossy(bytes);
            let stem = fname
                .rsplit_once('.')
                .map(|(s, _)| s)
                .unwrap_or(fname)
                .to_string();
            match Palette::from_fclr(&txt, &stem, "Importati") {
                Ok(pal) => {
                    self.palettes.push(pal.clone());
                    self.set_palette(ctx, pal);
                }
                Err(e) => self.status = lang.fmt_fclr_error(&e),
            }
        } else {
            match parse_schemes_from_zip_bytes(bytes) {
                Ok(mut schemes) => {
                    let n = schemes.len();
                    self.palettes.append(&mut schemes);
                    self.status = lang.fmt_schemes_imported(n);
                }
                Err(e) => self.status = lang.fmt_zip_error(&e),
            }
        }
    }

    /// Modale scelta combinazione di colori (.fclr) con ricerca live, filtro chiari/scuri e anteprima swatches.
    pub(super) fn render_theme_picker(&mut self, ctx: &egui::Context) {
        if !self.show_theme_picker {
            return;
        }
        let lang = self.lang;
        let t = lang.tr();
        let mut open = true;
        let mut picked: Option<Palette> = None;

        egui::Window::new(t.theme_picker_title)
            .id(egui::Id::new("fg_theme_picker"))
            .collapsible(false)
            .default_size([490.0, 520.0])
            .open(&mut open)
            .show(ctx, |ui| {
                // Barra di ricerca live con pulsante pulisci
                ui.horizontal(|ui| {
                    ui.label(t.theme_search_label);
                    ui.add(
                        egui::TextEdit::singleline(&mut self.theme_search)
                            .desired_width((ui.available_width() - 120.0).max(160.0))
                            .hint_text(t.theme_search_hint),
                    );
                    if !self.theme_search.is_empty() && ui.small_button("✕").clicked() {
                        self.theme_search.clear();
                    }
                });

                // Filtri rapidi luminosità + contatore risultati
                let filtered_list =
                    filter_palettes(&self.palettes, &self.theme_search, self.theme_brightness);
                let is_filtered = !self.theme_search.trim().is_empty()
                    || self.theme_brightness != ThemeBrightnessFilter::All;

                ui.horizontal(|ui| {
                    ui.selectable_value(
                        &mut self.theme_brightness,
                        ThemeBrightnessFilter::All,
                        t.theme_filter_all,
                    );
                    ui.selectable_value(
                        &mut self.theme_brightness,
                        ThemeBrightnessFilter::Light,
                        t.theme_filter_light,
                    );
                    ui.selectable_value(
                        &mut self.theme_brightness,
                        ThemeBrightnessFilter::Dark,
                        t.theme_filter_dark,
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(lang.fmt_theme_count(
                                filtered_list.len(),
                                self.palettes.len(),
                                is_filtered,
                            ))
                            .small()
                            .weak(),
                        );
                    });
                });
                ui.separator();

                if filtered_list.is_empty() {
                    ui.add_space(16.0);
                    ui.vertical_centered(|ui| {
                        ui.label(
                            egui::RichText::new(lang.fmt_theme_no_match(self.theme_search.trim()))
                                .weak(),
                        );
                        ui.add_space(6.0);
                        if ui.button(t.theme_clear_filter).clicked() {
                            self.theme_search.clear();
                            self.theme_brightness = ThemeBrightnessFilter::All;
                        }
                    });
                    return;
                }

                let mut by_cat: BTreeMap<String, Vec<&Palette>> = BTreeMap::new();
                for p in filtered_list {
                    by_cat.entry(p.category.clone()).or_default().push(p);
                }

                egui::ScrollArea::vertical()
                    .id_salt("fg_theme_picker_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        for (cat, list) in by_cat {
                            let cat_lbl = lang.category_label(&cat);
                            egui::CollapsingHeader::new(format!("{cat_lbl} ({})", list.len()))
                                .id_salt(format!("theme_cat_{cat}"))
                                .default_open(cat == "Predefiniti")
                                .open(is_filtered.then_some(true))
                                .show(ui, |ui| {
                                    for p in list {
                                        ui.horizontal(|ui| {
                                            // Anteprima cromatica rapida (pagina, terminatore, dich., input, output, if, loop)
                                            for col in [
                                                p.page,
                                                p.terminator,
                                                p.declare,
                                                p.input,
                                                p.output,
                                                p.decision,
                                                p.loop_fill,
                                            ] {
                                                let (r, _) = ui.allocate_exact_size(
                                                    Vec2::new(13.0, 13.0),
                                                    Sense::hover(),
                                                );
                                                ui.painter().rect_filled(r, 2.0, col);
                                                ui.painter().rect_stroke(
                                                    r,
                                                    2.0,
                                                    Stroke::new(0.6_f32, Color32::GRAY),
                                                    egui::StrokeKind::Inside,
                                                );
                                            }
                                            let is_cur = self.palette.name == p.name;
                                            let resp = ui.selectable_label(is_cur, &p.name);
                                            let clicked = resp.clicked();
                                            if !p.about.trim().is_empty()
                                                || !p.author.trim().is_empty()
                                            {
                                                let tip = if p.author.trim().is_empty() {
                                                    p.about.clone()
                                                } else if p.about.trim().is_empty() {
                                                    p.author.clone()
                                                } else {
                                                    format!("{} — {}", p.author, p.about)
                                                };
                                                resp.on_hover_text(tip);
                                            }
                                            if clicked {
                                                picked = Some(p.clone());
                                            }
                                        });
                                    }
                                });
                        }
                    });
            });

        if let Some(p) = picked {
            self.set_palette(ctx, p);
        }
        if !open {
            self.show_theme_picker = false;
        }
    }

    /// Modale editor personalizzato dei colori e stili estesi (.fclr) dello schema attivo.
    pub(super) fn render_theme_editor(&mut self, ctx: &egui::Context) {
        if !self.show_theme_editor {
            return;
        }
        let lang = self.lang;
        let t = lang.tr();
        let mut open = true;
        let mut changed = false;
        let mut reset_to_classic = false;
        #[cfg(all(
            not(target_arch = "wasm32"),
            not(target_os = "android"),
            not(target_os = "ios")
        ))]
        let mut pick_bg_image = false;

        egui::Window::new(t.theme_editor_title)
            .id(egui::Id::new("fg_theme_editor"))
            .collapsible(false)
            .default_width(430.0)
            .open(&mut open)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("fg_theme_editor_scroll")
                    .max_height(560.0)
                    .show(ui, |ui| {
                        ui.set_min_width(390.0);
                        egui::Grid::new("palette_edit_grid")
                            .num_columns(2)
                            .spacing([12.0, 5.0])
                            .show(ui, |ui| {
                                let rows: [(&str, &mut Color32); 12] = [
                                    (t.theme_col_page, &mut self.palette.page),
                                    (t.theme_col_line, &mut self.palette.line),
                                    (t.theme_col_term, &mut self.palette.terminator),
                                    (t.theme_col_end_fill, &mut self.palette.end_fill),
                                    (t.theme_col_declare, &mut self.palette.declare),
                                    (t.theme_col_assign, &mut self.palette.assign),
                                    (t.theme_col_input, &mut self.palette.input),
                                    (t.theme_col_output, &mut self.palette.output),
                                    (t.theme_col_decision, &mut self.palette.decision),
                                    (t.theme_col_loop, &mut self.palette.loop_fill),
                                    (t.theme_col_call, &mut self.palette.call_fill),
                                    (t.theme_col_exec, &mut self.palette.executing),
                                ];
                                for (lbl, col) in rows {
                                    ui.label(lbl);
                                    if ui.color_edit_button_srgba(col).changed() {
                                        changed = true;
                                    }
                                    ui.end_row();
                                }
                                ui.label(t.theme_col_end_border);
                                ui.horizontal(|ui| {
                                    if ui
                                        .color_edit_button_srgba(&mut self.palette.end_border)
                                        .changed()
                                    {
                                        changed = true;
                                    }
                                    ui.add_space(10.0);
                                    ui.label(t.theme_col_end_text);
                                    if ui
                                        .color_edit_button_srgba(&mut self.palette.end_text)
                                        .changed()
                                    {
                                        changed = true;
                                    }
                                });
                                ui.end_row();
                            });

                        #[cfg(all(
                            not(target_arch = "wasm32"),
                            not(target_os = "android"),
                            not(target_os = "ios")
                        ))]
                        {
                            ui.separator();
                            ui.label(egui::RichText::new(t.theme_bg_image_hdr).strong());
                            ui.horizontal(|ui| {
                                let bg_label = self
                                    .palette
                                    .bg_image_path
                                    .as_deref()
                                    .and_then(|p| {
                                        Path::new(p)
                                            .file_name()
                                            .map(|n| n.to_string_lossy().into_owned())
                                            .or_else(|| Some(p.to_string()))
                                    })
                                    .unwrap_or_else(|| t.theme_bg_image_none.to_string());
                                let lbl_resp =
                                    ui.label(egui::RichText::new(bg_label).small().weak());
                                if let Some(full) = &self.palette.bg_image_path {
                                    lbl_resp.on_hover_text(full);
                                }
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui
                                            .add_enabled(
                                                self.palette.bg_image_path.is_some(),
                                                egui::Button::new(t.clear).small(),
                                            )
                                            .clicked()
                                        {
                                            self.palette.bg_image_path = None;
                                            changed = true;
                                        }
                                        if ui.small_button(t.theme_bg_image_choose).clicked() {
                                            pick_bg_image = true;
                                        }
                                    },
                                );
                            });
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new(t.theme_bg_image_opacity).small());
                                let mut pct =
                                    (self.palette.bg_opacity.clamp(0.0, 1.0) * 100.0).round();
                                if ui
                                    .add(
                                        egui::Slider::new(&mut pct, 0.0..=100.0)
                                            .suffix("%")
                                            .fixed_decimals(0),
                                    )
                                    .changed()
                                {
                                    self.palette.bg_opacity = (pct / 100.0).clamp(0.0, 1.0);
                                    changed = true;
                                }
                            });
                        }

                        ui.separator();
                        ui.label(egui::RichText::new(t.theme_block_style_hdr).strong());
                        ui.horizontal(|ui| {
                            ui.label(t.theme_block_kind_lbl);
                            let selected_kind = self.theme_editor_block_kind;
                            egui::ComboBox::from_id_salt("fg_theme_block_kind")
                                .selected_text(lang.block_style_label(selected_kind))
                                .width(175.0)
                                .show_ui(ui, |ui| {
                                    for kind in BlockStyleKind::ALL {
                                        ui.selectable_value(
                                            &mut self.theme_editor_block_kind,
                                            kind,
                                            lang.block_style_label(kind),
                                        );
                                    }
                                });
                            if ui.small_button(t.theme_reset_block_style).clicked() {
                                *self.palette.block_style_mut(self.theme_editor_block_kind) =
                                    BlockStyle::default();
                                changed = true;
                            }
                        });

                        let active_kind = self.theme_editor_block_kind;
                        let base_fill = block_base_fill(&self.palette, active_kind);
                        let style = self.palette.block_style_mut(active_kind);
                        if ui
                            .checkbox(&mut style.gradient_enabled, t.theme_gradient_enable)
                            .changed()
                        {
                            if style.gradient_enabled && style.extra_colors.is_empty() {
                                style
                                    .extra_colors
                                    .push(mix_color(base_fill, Color32::WHITE, 0.35));
                            }
                            changed = true;
                        }
                        ui.add_enabled_ui(style.gradient_enabled, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new(t.theme_gradient_angle).small());
                                if ui
                                    .add(
                                        egui::Slider::new(&mut style.angle_deg, 0.0..=360.0)
                                            .suffix("°")
                                            .fixed_decimals(0),
                                    )
                                    .changed()
                                {
                                    changed = true;
                                }
                            });
                            ui.horizontal_wrapped(|ui| {
                                ui.label(egui::RichText::new(t.theme_gradient_stops).small());
                                let mut remove_stop: Option<usize> = None;
                                for (idx, stop_col) in style.extra_colors.iter_mut().enumerate() {
                                    if ui.color_edit_button_srgba(stop_col).changed() {
                                        changed = true;
                                    }
                                    if ui.small_button("✕").clicked() {
                                        remove_stop = Some(idx);
                                    }
                                }
                                if let Some(idx) = remove_stop {
                                    style.extra_colors.remove(idx);
                                    changed = true;
                                }
                                if style.extra_colors.len() < 4
                                    && ui.small_button(t.theme_gradient_add_stop).clicked()
                                {
                                    let seed =
                                        style.extra_colors.last().copied().unwrap_or(base_fill);
                                    style
                                        .extra_colors
                                        .push(mix_color(seed, Color32::BLACK, 0.2));
                                    changed = true;
                                }
                            });
                        });
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new(t.theme_block_opacity).small());
                            let mut op_pct = (style.opacity.clamp(0.05, 1.0) * 100.0).round();
                            if ui
                                .add(
                                    egui::Slider::new(&mut op_pct, 5.0..=100.0)
                                        .suffix("%")
                                        .fixed_decimals(0),
                                )
                                .changed()
                            {
                                style.opacity = (op_pct / 100.0).clamp(0.05, 1.0);
                                changed = true;
                            }
                        });

                        ui.separator();
                        if ui.button(t.theme_reset_classic).clicked() {
                            self.palette = Palette::classic();
                            self.palette_customized = false;
                            reset_to_classic = true;
                            changed = true;
                        }
                    });
            });

        #[cfg(all(
            not(target_arch = "wasm32"),
            not(target_os = "android"),
            not(target_os = "ios")
        ))]
        if pick_bg_image {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter(t.filter_images, &["png", "jpg", "jpeg", "webp"])
                .add_filter(t.filter_all_files, &["*"])
                .pick_file()
            {
                self.palette.bg_image_path = Some(path.display().to_string());
                changed = true;
            }
        }
        if changed {
            if !reset_to_classic {
                self.palette_customized = true;
            }
            self.apply_egui_visuals(ctx);
            self.save_settings();
        }
        if !open {
            self.show_theme_editor = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::load_all_palettes;

    #[test]
    fn theme_search_filters_bundled_schemes_by_name_and_brightness() {
        let palettes = load_all_palettes();
        assert!(palettes.len() >= 127);

        let all = filter_palettes(&palettes, "", ThemeBrightnessFilter::All);
        assert_eq!(all.len(), palettes.len());

        let dark_only = filter_palettes(&palettes, "", ThemeBrightnessFilter::Dark);
        let light_only = filter_palettes(&palettes, "", ThemeBrightnessFilter::Light);
        assert!(!dark_only.is_empty());
        assert!(!light_only.is_empty());
        assert_eq!(dark_only.len() + light_only.len(), palettes.len());

        let pastel = filter_palettes(&palettes, "pastel", ThemeBrightnessFilter::All);
        assert!(!pastel.is_empty());
        assert!(pastel
            .iter()
            .any(|p| p.name.to_ascii_lowercase().contains("pastel")));

        let none = filter_palettes(
            &palettes,
            "___nonexistent_scheme_xyz___",
            ThemeBrightnessFilter::All,
        );
        assert!(none.is_empty());
    }
}
