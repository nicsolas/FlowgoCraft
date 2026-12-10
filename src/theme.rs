use eframe::egui::Color32;
use std::collections::HashMap;
use std::io::{Cursor, Read};
use zip::ZipArchive;

/// Archivio ufficiale con i 127 schemi colori .fclr di Flowgorithm.
const BUNDLED_SCHEMES_ZIP: &[u8] = include_bytes!("../all-color-schemes.zip");

/// Stile esteso per una categoria di blocco (sfumatura, angolo, opacità).
#[derive(Clone, Debug, PartialEq)]
pub struct BlockStyle {
    pub gradient_enabled: bool,
    pub extra_colors: Vec<Color32>,
    pub angle_deg: f32,
    pub opacity: f32,
}

impl Default for BlockStyle {
    fn default() -> Self {
        Self {
            gradient_enabled: false,
            extra_colors: Vec::new(),
            angle_deg: 90.0,
            opacity: 1.0,
        }
    }
}

/// Schema colori completo di Flowgorithm (mappa tutte le sezioni .fclr).
#[derive(Clone, Debug, PartialEq)]
pub struct Palette {
    pub name: String,
    pub category: String,
    pub author: String,
    pub about: String,
    pub page: Color32,
    pub page_border: Color32,
    pub page_text: Color32,
    pub window: Color32,
    pub window_text: Color32,
    pub line: Color32,
    pub hover_line: Color32,
    pub terminator: Color32,
    pub terminator_border: Color32,
    pub terminator_text: Color32,
    pub declare: Color32,
    pub declare_border: Color32,
    pub declare_text: Color32,
    pub assign: Color32,
    pub assign_border: Color32,
    pub assign_text: Color32,
    pub input: Color32,
    pub input_border: Color32,
    pub input_text: Color32,
    pub output: Color32,
    pub output_border: Color32,
    pub output_text: Color32,
    pub decision: Color32,
    pub decision_border: Color32,
    pub decision_text: Color32,
    pub loop_fill: Color32,
    pub loop_border: Color32,
    pub loop_text: Color32,
    pub call_fill: Color32,
    pub call_border: Color32,
    pub call_text: Color32,
    pub comment_fill: Color32,
    pub comment_border: Color32,
    pub comment_text: Color32,
    pub breakpoint_fill: Color32,
    pub breakpoint_border: Color32,
    pub breakpoint_text: Color32,
    pub incomplete_fill: Color32,
    pub incomplete_border: Color32,
    pub incomplete_text: Color32,
    pub selected: Color32,
    pub executing: Color32,
    pub executing_border: Color32,
    pub error_fill: Color32,
    pub error_text: Color32,
    pub integer: Color32,
    pub real: Color32,
    pub string: Color32,
    pub boolean: Color32,
    pub line_numbers_bg: Color32,
    pub line_numbers_text: Color32,
    pub bg_image_path: Option<String>,
    pub bg_opacity: f32,
    pub end_fill: Color32,
    pub end_border: Color32,
    pub end_text: Color32,
    pub style_start: BlockStyle,
    pub style_end: BlockStyle,
    pub style_declare: BlockStyle,
    pub style_assign: BlockStyle,
    pub style_input: BlockStyle,
    pub style_output: BlockStyle,
    pub style_decision: BlockStyle,
    pub style_loop: BlockStyle,
    pub style_call: BlockStyle,
    pub style_comment: BlockStyle,
}

impl Palette {
    /// Stile classico "Pastel" di Flowgorithm (fedele agli screenshot di riferimento).
    pub fn classic() -> Self {
        Self {
            name: "Pastel (Classico)".into(),
            category: "Predefiniti".into(),
            author: "Flowgorithm".into(),
            about: "Combinazione di colori classica pastello di Flowgorithm.".into(),
            page: Color32::WHITE,
            page_border: Color32::from_rgb(160, 160, 160),
            page_text: Color32::from_rgb(20, 20, 20),
            window: Color32::from_rgb(240, 240, 240),
            window_text: Color32::from_rgb(20, 20, 20),
            line: Color32::from_rgb(50, 50, 50),
            hover_line: Color32::from_rgb(242, 130, 30),
            terminator: Color32::from_rgb(240, 208, 255),
            terminator_border: Color32::from_rgb(128, 96, 160),
            terminator_text: Color32::BLACK,
            declare: Color32::from_rgb(255, 255, 208),
            declare_border: Color32::from_rgb(160, 160, 96),
            declare_text: Color32::BLACK,
            assign: Color32::from_rgb(255, 255, 208),
            assign_border: Color32::from_rgb(160, 160, 96),
            assign_text: Color32::BLACK,
            input: Color32::from_rgb(208, 232, 255),
            input_border: Color32::from_rgb(96, 128, 160),
            input_text: Color32::BLACK,
            output: Color32::from_rgb(208, 255, 208),
            output_border: Color32::from_rgb(96, 160, 96),
            output_text: Color32::BLACK,
            decision: Color32::from_rgb(255, 208, 208),
            decision_border: Color32::from_rgb(160, 96, 96),
            decision_text: Color32::BLACK,
            loop_fill: Color32::from_rgb(255, 224, 168),
            loop_border: Color32::from_rgb(160, 120, 64),
            loop_text: Color32::BLACK,
            call_fill: Color32::from_rgb(240, 208, 255),
            call_border: Color32::from_rgb(128, 96, 160),
            call_text: Color32::BLACK,
            comment_fill: Color32::from_rgb(244, 244, 244),
            comment_border: Color32::from_rgb(140, 140, 140),
            comment_text: Color32::from_rgb(70, 70, 70),
            breakpoint_fill: Color32::from_rgb(235, 96, 96),
            breakpoint_border: Color32::from_rgb(140, 30, 30),
            breakpoint_text: Color32::WHITE,
            incomplete_fill: Color32::from_rgb(218, 218, 218),
            incomplete_border: Color32::from_rgb(120, 120, 120),
            incomplete_text: Color32::from_rgb(60, 60, 60),
            selected: Color32::from_rgb(51, 153, 255),
            executing: Color32::from_rgb(120, 220, 120),
            executing_border: Color32::from_rgb(20, 130, 40),
            error_fill: Color32::from_rgb(220, 50, 50),
            error_text: Color32::WHITE,
            integer: Color32::from_rgb(63, 96, 181),
            real: Color32::from_rgb(123, 63, 140),
            string: Color32::from_rgb(160, 64, 56),
            boolean: Color32::from_rgb(60, 122, 122),
            line_numbers_bg: Color32::from_rgb(184, 224, 250),
            line_numbers_text: Color32::from_rgb(35, 55, 80),
            bg_image_path: None,
            bg_opacity: 0.85,
            end_fill: Color32::from_rgb(240, 208, 255),
            end_border: Color32::from_rgb(128, 96, 160),
            end_text: Color32::BLACK,
            style_start: BlockStyle::default(),
            style_end: BlockStyle::default(),
            style_declare: BlockStyle::default(),
            style_assign: BlockStyle::default(),
            style_input: BlockStyle::default(),
            style_output: BlockStyle::default(),
            style_decision: BlockStyle::default(),
            style_loop: BlockStyle::default(),
            style_call: BlockStyle::default(),
            style_comment: BlockStyle::default(),
        }
    }

    pub fn dark_classic() -> Self {
        let mut p = Self::classic();
        p.name = "Scuro (Dark)".into();
        p.about = "Tema scuro ad alto contrasto ispirato a Flowgorithm Dark Mode.".into();
        p.page = Color32::from_rgb(16, 18, 22);
        p.page_border = Color32::from_rgb(70, 74, 82);
        p.page_text = Color32::from_rgb(230, 232, 236);
        p.window = Color32::from_rgb(36, 38, 42);
        p.window_text = Color32::from_rgb(230, 232, 236);
        p.line = Color32::from_rgb(200, 204, 210);
        p.terminator = Color32::from_rgb(128, 64, 148);
        p.terminator_border = Color32::from_rgb(200, 150, 220);
        p.terminator_text = Color32::WHITE;
        p.end_fill = p.terminator;
        p.end_border = p.terminator_border;
        p.end_text = p.terminator_text;
        p.declare = Color32::from_rgb(128, 120, 32);
        p.declare_border = Color32::from_rgb(210, 200, 90);
        p.declare_text = Color32::WHITE;
        p.assign = Color32::from_rgb(128, 120, 32);
        p.assign_border = Color32::from_rgb(210, 200, 90);
        p.assign_text = Color32::WHITE;
        p.input = Color32::from_rgb(32, 92, 168);
        p.input_border = Color32::from_rgb(110, 175, 240);
        p.input_text = Color32::WHITE;
        p.output = Color32::from_rgb(32, 128, 48);
        p.output_border = Color32::from_rgb(110, 210, 125);
        p.output_text = Color32::WHITE;
        p.decision = Color32::from_rgb(148, 56, 56);
        p.decision_border = Color32::from_rgb(225, 130, 130);
        p.decision_text = Color32::WHITE;
        p.loop_fill = Color32::from_rgb(156, 86, 28);
        p.loop_border = Color32::from_rgb(235, 165, 95);
        p.loop_text = Color32::WHITE;
        p.call_fill = Color32::from_rgb(128, 64, 148);
        p.call_border = Color32::from_rgb(200, 150, 220);
        p.call_text = Color32::WHITE;
        p.comment_fill = Color32::from_rgb(44, 48, 54);
        p.comment_border = Color32::from_rgb(120, 128, 140);
        p.comment_text = Color32::from_rgb(200, 204, 210);
        p.incomplete_fill = Color32::from_rgb(76, 80, 88);
        p.incomplete_border = Color32::from_rgb(150, 154, 162);
        p.incomplete_text = Color32::from_rgb(215, 218, 224);
        p.line_numbers_bg = Color32::from_rgb(38, 54, 72);
        p.line_numbers_text = Color32::from_rgb(180, 210, 240);
        p
    }

    pub fn is_dark(&self) -> bool {
        luminance(self.window) < 0.45
    }

    pub fn from_fclr(text: &str, fallback_name: &str, category: &str) -> Result<Self, String> {
        let cleaned = text.trim_start_matches('\u{feff}');
        let mut section = String::new();
        let mut values = HashMap::<(String, String), String>::new();
        for raw in cleaned.lines() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
                continue;
            }
            if line.starts_with('[') && line.ends_with(']') {
                section = line[1..line.len() - 1].trim().to_ascii_lowercase();
            } else if let Some((key, value)) = line.split_once('=') {
                values.insert(
                    (section.clone(), key.trim().to_ascii_lowercase()),
                    value.trim().to_string(),
                );
            }
        }

        if !values.contains_key(&("page".into(), "fill".into())) {
            return Err("Schema .fclr non riconosciuto: manca [Page] Fill.".into());
        }

        let get = |sec: &str, key: &str, fallback: Color32| -> Color32 {
            values
                .get(&(sec.to_ascii_lowercase(), key.to_ascii_lowercase()))
                .and_then(|hex| parse_color(hex))
                .unwrap_or(fallback)
        };
        let get_any = |secs: &[&str], key: &str, fallback: Color32| -> Color32 {
            for sec in secs {
                if let Some(c) = values
                    .get(&(sec.to_ascii_lowercase(), key.to_ascii_lowercase()))
                    .and_then(|hex| parse_color(hex))
                {
                    return c;
                }
            }
            fallback
        };

        let fb = Self::classic();
        let name = values
            .get(&("main".into(), "name".into()))
            .or_else(|| values.get(&("name".into(), "name".into())))
            .cloned()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| fallback_name.to_string());
        let author = values
            .get(&("main".into(), "author".into()))
            .cloned()
            .unwrap_or_default();
        let about = values
            .get(&("main".into(), "about".into()))
            .cloned()
            .unwrap_or_default();

        let page = get("Page", "Fill", fb.page);
        let page_text = get("Page", "Text", contrasting_text(page));
        let page_border = get("Page", "Border", fb.page_border);
        let window_default = if luminance(page) < 0.35 {
            mix_color(page, Color32::from_rgb(48, 50, 56), 0.45)
        } else {
            Color32::from_rgb(240, 240, 240)
        };
        let window = get("Window", "Fill", window_default);
        let window_text = get("Window", "Text", contrasting_text(window));

        let assign = get("Assign", "Fill", fb.assign);
        let assign_border = get("Assign", "Border", fb.assign_border);
        let assign_text = get("Assign", "Text", contrasting_text(assign));

        let loop_fill = get_any(&["Loop", "While", "For", "Do"], "Fill", fb.loop_fill);
        let loop_border = get_any(&["Loop", "While", "For", "Do"], "Border", fb.loop_border);
        let loop_text = get_any(
            &["Loop", "While", "For", "Do"],
            "Text",
            contrasting_text(loop_fill),
        );

        let get_style = |secs: &[&str]| -> BlockStyle {
            let mut st = BlockStyle::default();
            for sec in secs {
                let s = sec.to_ascii_lowercase();
                if let Some(v) = values.get(&(s.clone(), "gradient".into())) {
                    st.gradient_enabled = matches!(v.trim().to_ascii_lowercase().as_str(), "true" | "1" | "yes");
                }
                if let Some(v) = values.get(&(s.clone(), "gradientangle".into())) {
                    if let Ok(a) = v.trim().parse::<f32>() {
                        st.angle_deg = a;
                    }
                }
                if let Some(v) = values.get(&(s.clone(), "opacity".into())) {
                    if let Ok(o) = v.trim().parse::<f32>() {
                        st.opacity = o.clamp(0.0, 1.0);
                    }
                }
                if let Some(v) = values.get(&(s.clone(), "gradientcolors".into())) {
                    let cols: Vec<Color32> = v.split(',').filter_map(parse_color).collect();
                    if !cols.is_empty() {
                        st.extra_colors = cols;
                    }
                }
                if st.gradient_enabled || !st.extra_colors.is_empty() || (st.opacity - 1.0).abs() > 1e-4 {
                    break;
                }
            }
            st
        };

        let bg_image_path = values
            .get(&("page".into(), "image".into()))
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        let bg_opacity = values
            .get(&("page".into(), "imageopacity".into()))
            .and_then(|s| s.trim().parse::<f32>().ok())
            .unwrap_or(0.85)
            .clamp(0.0, 1.0);

        let term_fill = get("Terminator", "Fill", fb.terminator);
        let term_border = get("Terminator", "Border", fb.terminator_border);
        let term_text = get("Terminator", "Text", fb.terminator_text);

        Ok(Self {
            name,
            category: category.to_string(),
            author,
            about,
            page,
            page_border,
            page_text,
            window,
            window_text,
            line: get("Line", "Fill", fb.line),
            hover_line: get("Hover", "Fill", fb.hover_line),
            terminator: term_fill,
            terminator_border: term_border,
            terminator_text: term_text,
            declare: get("Declare", "Fill", assign),
            declare_border: get("Declare", "Border", assign_border),
            declare_text: get("Declare", "Text", assign_text),
            assign,
            assign_border,
            assign_text,
            input: get("Input", "Fill", fb.input),
            input_border: get("Input", "Border", fb.input_border),
            input_text: get("Input", "Text", fb.input_text),
            output: get("Output", "Fill", fb.output),
            output_border: get("Output", "Border", fb.output_border),
            output_text: get("Output", "Text", fb.output_text),
            decision: get("If", "Fill", fb.decision),
            decision_border: get("If", "Border", fb.decision_border),
            decision_text: get("If", "Text", fb.decision_text),
            loop_fill,
            loop_border,
            loop_text,
            call_fill: get("Call", "Fill", fb.call_fill),
            call_border: get("Call", "Border", fb.call_border),
            call_text: get("Call", "Text", fb.call_text),
            comment_fill: get("Comment", "Fill", fb.comment_fill),
            comment_border: get("Comment", "Border", fb.comment_border),
            comment_text: get("Comment", "Text", fb.comment_text),
            breakpoint_fill: get("Breakpoint", "Fill", fb.breakpoint_fill),
            breakpoint_border: get("Breakpoint", "Border", fb.breakpoint_border),
            breakpoint_text: get("Breakpoint", "Text", fb.breakpoint_text),
            incomplete_fill: get("Incomplete", "Fill", fb.incomplete_fill),
            incomplete_border: get("Incomplete", "Border", fb.incomplete_border),
            incomplete_text: get("Incomplete", "Text", fb.incomplete_text),
            selected: get("Selected", "Fill", fb.selected),
            executing: get("Executing", "Fill", fb.executing),
            executing_border: get("Executing", "Border", fb.executing_border),
            error_fill: get("Error", "Fill", fb.error_fill),
            error_text: get("Error", "Text", fb.error_text),
            integer: get("Integer", "Fill", fb.integer),
            real: get("Real", "Fill", fb.real),
            string: get("String", "Fill", fb.string),
            boolean: get("Boolean", "Fill", fb.boolean),
            line_numbers_bg: get("Line Numbers", "Fill", fb.line_numbers_bg),
            line_numbers_text: get("Line Numbers", "Text", fb.line_numbers_text),
            bg_image_path,
            bg_opacity,
            end_fill: get("End", "Fill", term_fill),
            end_border: get("End", "Border", term_border),
            end_text: get("End", "Text", term_text),
            style_start: get_style(&["Start", "Terminator"]),
            style_end: get_style(&["End", "Terminator"]),
            style_declare: get_style(&["Declare"]),
            style_assign: get_style(&["Assign"]),
            style_input: get_style(&["Input"]),
            style_output: get_style(&["Output"]),
            style_decision: get_style(&["If"]),
            style_loop: get_style(&["Loop", "While", "For", "Do"]),
            style_call: get_style(&["Call"]),
            style_comment: get_style(&["Comment"]),
        })
    }
}

pub fn parse_color(hex: &str) -> Option<Color32> {
    let hex = hex.trim().trim_start_matches('#');
    let (a, rgb) = if hex.len() == 8 {
        (u8::from_str_radix(&hex[..2], 16).ok()?, &hex[2..])
    } else if hex.len() == 6 {
        (255, hex)
    } else {
        return None;
    };
    Some(Color32::from_rgba_unmultiplied(
        u8::from_str_radix(&rgb[0..2], 16).ok()?,
        u8::from_str_radix(&rgb[2..4], 16).ok()?,
        u8::from_str_radix(&rgb[4..6], 16).ok()?,
        a,
    ))
}

pub fn mix_color(a: Color32, b: Color32, amount: f32) -> Color32 {
    let amount = amount.clamp(0.0, 1.0);
    let ch = |x: u8, y: u8| (x as f32 * (1.0 - amount) + y as f32 * amount).round() as u8;
    Color32::from_rgb(ch(a.r(), b.r()), ch(a.g(), b.g()), ch(a.b(), b.b()))
}

pub fn luminance(c: Color32) -> f32 {
    (0.299 * c.r() as f32 + 0.587 * c.g() as f32 + 0.114 * c.b() as f32) / 255.0
}

pub fn contrasting_text(bg: Color32) -> Color32 {
    if luminance(bg) < 0.45 {
        Color32::WHITE
    } else {
        Color32::BLACK
    }
}

pub fn color_to_hex(c: Color32) -> String {
    format!("#{:02X}{:02X}{:02X}", c.r(), c.g(), c.b())
}

/// Carica tutti gli schemi predefiniti + i 127 schemi autentici inclusi in `all-color-schemes.zip`.
pub fn load_all_palettes() -> Vec<Palette> {
    let mut palettes = vec![Palette::classic(), Palette::dark_classic()];
    if let Ok(mut imported) = parse_schemes_from_zip_bytes(BUNDLED_SCHEMES_ZIP) {
        imported.sort_by(|a, b| {
            a.category
                .to_lowercase()
                .cmp(&b.category.to_lowercase())
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
        });
        palettes.extend(imported);
    }
    palettes
}

pub fn parse_schemes_from_zip_bytes(bytes: &[u8]) -> Result<Vec<Palette>, String> {
    let cursor = Cursor::new(bytes);
    let mut archive =
        ZipArchive::new(cursor).map_err(|e| format!("Archivio ZIP non valido: {e}"))?;
    let mut schemes = Vec::new();
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| e.to_string())?;
        if entry.is_dir() || !entry.name().to_ascii_lowercase().ends_with(".fclr") {
            continue;
        }
        if entry.size() > 128 * 1024 {
            continue;
        }
        let raw_path = entry.name().to_string();
        let parts: Vec<&str> = raw_path.split('/').collect();
        let category = if parts.len() >= 2 {
            parts[parts.len() - 2].to_string()
        } else {
            "Importati".to_string()
        };
        let fallback_name = parts
            .last()
            .copied()
            .unwrap_or("Schema")
            .trim_end_matches(".fclr")
            .trim_end_matches(".FCLR")
            .to_string();
        let mut contents = String::new();
        if entry.read_to_string(&mut contents).is_ok() {
            if let Ok(p) = Palette::from_fclr(&contents, &fallback_name, &category) {
                schemes.push(p);
            }
        }
    }
    Ok(schemes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_bundled_fclr_schemes() {
        let palettes = load_all_palettes();
        // 2 predefiniti + 127 dall'archivio ufficiale
        assert!(
            palettes.len() >= 120,
            "attesi almeno 120 schemi, trovati {}",
            palettes.len()
        );
        assert!(palettes.iter().any(|p| p.name.contains("Windows 95")));
        assert!(palettes.iter().any(|p| p.name.contains("Altair")));
    }

    #[test]
    fn parses_extended_fclr_with_bg_image_gradients_and_end() {
        let fclr = r#"
[Main]
Name=Custom Extended
Author=Test
About=Test extended theme

[Page]
Fill=#101216
Border=#40444C
Text=#E6E8EC
Image=/tmp/bg_test.png
ImageOpacity=0.75

[Terminator]
Fill=#804094
Border=#C896DC
Text=#FFFFFF
Opacity=0.90
Gradient=true
GradientAngle=45.0
GradientColors=#FF00AA,#00CCFF

[End]
Fill=#225588
Border=#88CCFF
Text=#FFFFFF
Opacity=0.80
Gradient=false

[Assign]
Fill=#807820
Border=#D2C85A
Text=#FFFFFF
Opacity=0.85
Gradient=true
GradientAngle=180.0
GradientColors=#112233
"#;
        let p = Palette::from_fclr(fclr, "Fallback", "Importati").expect("should parse extended fclr");
        assert_eq!(p.bg_image_path.as_deref(), Some("/tmp/bg_test.png"));
        assert!((p.bg_opacity - 0.75).abs() < 0.01);
        assert_eq!(p.end_fill, Color32::from_rgb(0x22, 0x55, 0x88));
        assert!(p.style_start.gradient_enabled);
        assert!((p.style_start.angle_deg - 45.0).abs() < 0.01);
        assert_eq!(p.style_start.extra_colors.len(), 2);
        assert!(!p.style_end.gradient_enabled);
        assert!((p.style_end.opacity - 0.80).abs() < 0.01);
        assert!(p.style_assign.gradient_enabled);
        assert!((p.style_assign.angle_deg - 180.0).abs() < 0.01);
        assert!(!p.style_declare.gradient_enabled);
    }
}
