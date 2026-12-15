use crate::theme::{parse_schemes_from_zip_bytes, Palette};
use crate::ui::FlowApp;
use eframe::egui::{self, Color32, Sense, Stroke, Vec2};
use std::collections::BTreeMap;
use std::fs;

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
        let lang = self.lang;
        let t = lang.tr();
        if let Some(path) = rfd::FileDialog::new()
            .add_filter(t.filter_color_schemes, &["zip", "fclr"])
            .pick_file()
        {
            let ext = path
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if ext == "fclr" {
                match fs::read_to_string(&path).and_then(|txt| {
                    let name = path
                        .file_stem()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .into_owned();
                    Palette::from_fclr(&txt, &name, "Importati")
                        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
                }) {
                    Ok(pal) => {
                        self.palettes.push(pal.clone());
                        self.set_palette(ctx, pal);
                    }
                    Err(e) => self.status = lang.fmt_fclr_error(&e.to_string()),
                }
            } else {
                match fs::read(&path).and_then(|bytes| {
                    parse_schemes_from_zip_bytes(&bytes)
                        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
                }) {
                    Ok(mut schemes) => {
                        let n = schemes.len();
                        self.palettes.append(&mut schemes);
                        self.status = lang.fmt_schemes_imported(n);
                    }
                    Err(e) => self.status = lang.fmt_zip_error(&e.to_string()),
                }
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

    /// Modale editor personalizzato dei colori dello schema attivo.
    pub(super) fn render_theme_editor(&mut self, ctx: &egui::Context) {
        if !self.show_theme_editor {
            return;
        }
        let t = self.lang.tr();
        let mut open = true;
        let mut changed = false;

        egui::Window::new(t.theme_editor_title)
            .id(egui::Id::new("fg_theme_editor"))
            .collapsible(false)
            .open(&mut open)
            .show(ctx, |ui| {
                ui.set_min_width(340.0);
                egui::Grid::new("palette_edit_grid")
                    .num_columns(2)
                    .show(ui, |ui| {
                        let rows: [(&str, &mut Color32); 11] = [
                            (t.theme_col_page, &mut self.palette.page),
                            (t.theme_col_line, &mut self.palette.line),
                            (t.theme_col_term, &mut self.palette.terminator),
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
                    });
                ui.separator();
                if ui.button(t.theme_reset_classic).clicked() {
                    self.palette = Palette::classic();
                    self.palette_customized = false;
                    changed = true;
                }
            });

        if changed {
            if self.palette != Palette::classic() {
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
