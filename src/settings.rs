use crate::codegen::CodeLang;
use crate::model::Program;
use crate::theme::{color_to_hex, parse_color, BlockStyle, BlockStyleKind, Palette};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
#[cfg(not(target_arch = "wasm32"))]
use std::fs;
#[cfg(not(target_arch = "wasm32"))]
use std::path::PathBuf;

#[cfg(target_arch = "wasm32")]
const WEB_SETTINGS_KEY: &str = "flowgocraft_settings_v1";
#[cfg(target_arch = "wasm32")]
const WEB_AUTOSAVE_KEY: &str = "flowgocraft_autosave_v1";

/// Lingua dell'interfaccia utente (Italiano / English).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum UiLang {
    #[default]
    It,
    En,
}

#[allow(dead_code)]
impl UiLang {
    pub fn code(self) -> &'static str {
        match self {
            Self::It => "it",
            Self::En => "en",
        }
    }

    pub fn from_code(code: &str) -> Self {
        let lower = code.trim().to_ascii_lowercase();
        if lower == "en"
            || lower.starts_with("en-")
            || lower.starts_with("en_")
            || lower == "english"
        {
            Self::En
        } else {
            Self::It
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::It => "Italiano",
            Self::En => "English",
        }
    }
}

#[cfg(target_os = "android")]
static ANDROID_INTERNAL_DIR: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
#[cfg(target_os = "android")]
static ANDROID_EXTERNAL_DIR: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

#[cfg(target_os = "android")]
pub fn init_android_paths(internal: Option<PathBuf>, external: Option<PathBuf>) {
    if let Some(p) = internal {
        let _ = ANDROID_INTERNAL_DIR.set(p);
    }
    if let Some(p) = external {
        let _ = ANDROID_EXTERNAL_DIR.set(p);
    }
}

/// Cartella progetti/esportazioni per l'interfaccia mobile (Android / iOS).
#[cfg(not(target_arch = "wasm32"))]
#[allow(dead_code)]
pub fn mobile_projects_dir() -> PathBuf {
    #[cfg(target_os = "android")]
    {
        if let Some(ext) = ANDROID_EXTERNAL_DIR.get() {
            return ext.join("projects");
        }
        if let Some(int) = ANDROID_INTERNAL_DIR.get() {
            return int.join("projects");
        }
    }
    #[cfg(target_os = "ios")]
    {
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home).join("Documents");
        }
    }
    config_dir().join("projects")
}

/// Cartella di configurazione utente (`~/.config/flowgocraft` su Linux, `%APPDATA%\FlowgoCraft` su Windows, storage app su Android/iOS).
#[cfg(not(target_arch = "wasm32"))]
pub fn config_dir() -> PathBuf {
    #[cfg(target_os = "android")]
    {
        if let Some(int) = ANDROID_INTERNAL_DIR.get() {
            return int.join("config");
        }
    }
    #[cfg(target_os = "ios")]
    {
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home)
                .join("Library")
                .join("Application Support")
                .join("FlowgoCraft");
        }
    }
    #[cfg(target_os = "windows")]
    {
        if let Ok(appdata) = std::env::var("APPDATA") {
            return PathBuf::from(appdata).join("FlowgoCraft");
        }
    }
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
        if !xdg.trim().is_empty() {
            return PathBuf::from(xdg).join("flowgocraft");
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        return PathBuf::from(home).join(".config").join("flowgocraft");
    }
    std::env::temp_dir().join("flowgocraft")
}

#[derive(Clone, Debug)]
pub struct AppSettings {
    pub theme_name: String,
    pub custom_colors: Option<CustomPaletteColors>,
    pub zoom: f32,
    pub speed_idx: u8,
    pub chat_mode: bool,
    pub show_right_panel: bool,
    pub show_console: bool,
    pub right_tab_idx: u8,
    pub code_lang: CodeLang,
    pub code_line_numbers: bool,
    pub code_colored: bool,
    pub code_spaced: bool,
    pub auto_check_updates: bool,
    pub last_file: Option<String>,
}

/// Stile esteso persistito per singola categoria di blocco (`BlockStyle`).
#[derive(Clone, Debug, PartialEq)]
pub struct CustomBlockStyle {
    pub gradient_enabled: bool,
    pub gradient_angle: f32,
    pub extra_colors: Vec<String>,
    pub opacity: f32,
}

impl Default for CustomBlockStyle {
    fn default() -> Self {
        Self {
            gradient_enabled: false,
            gradient_angle: 90.0,
            extra_colors: Vec::new(),
            opacity: 1.0,
        }
    }
}

impl CustomBlockStyle {
    pub fn from_block_style(style: &BlockStyle) -> Self {
        Self {
            gradient_enabled: style.gradient_enabled,
            gradient_angle: style.angle_deg,
            extra_colors: style
                .extra_colors
                .iter()
                .copied()
                .map(color_to_hex)
                .collect(),
            opacity: style.opacity.clamp(0.0, 1.0),
        }
    }

    pub fn to_block_style(&self) -> BlockStyle {
        BlockStyle {
            gradient_enabled: self.gradient_enabled,
            extra_colors: self
                .extra_colors
                .iter()
                .filter_map(|hex| parse_color(hex))
                .collect(),
            angle_deg: self.gradient_angle,
            opacity: self.opacity.clamp(0.0, 1.0),
        }
    }

    pub fn to_json_value(&self) -> Value {
        json!({
            "gradient_enabled": self.gradient_enabled,
            "gradient_angle": self.gradient_angle,
            "extra_colors": self.extra_colors,
            "opacity": self.opacity.clamp(0.0, 1.0),
        })
    }

    pub fn from_json_value(v: &Value) -> Self {
        let def = Self::default();
        let extra_colors = v
            .get("extra_colors")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(|item| item.as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_default();
        Self {
            gradient_enabled: v
                .get("gradient_enabled")
                .and_then(Value::as_bool)
                .unwrap_or(def.gradient_enabled),
            gradient_angle: v
                .get("gradient_angle")
                .and_then(Value::as_f64)
                .map(|a| a as f32)
                .unwrap_or(def.gradient_angle),
            extra_colors,
            opacity: v
                .get("opacity")
                .and_then(Value::as_f64)
                .map(|o| (o as f32).clamp(0.0, 1.0))
                .unwrap_or(def.opacity),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CustomPaletteColors {
    pub page: String,
    pub line: String,
    pub terminator: String,
    pub declare: String,
    pub assign: String,
    pub input: String,
    pub output: String,
    pub decision: String,
    pub loop_fill: String,
    pub call_fill: String,
    pub executing: String,
    pub end_fill: Option<String>,
    pub end_border: Option<String>,
    pub end_text: Option<String>,
    pub bg_image_path: Option<String>,
    pub bg_image_opacity: Option<f32>,
    pub block_styles: BTreeMap<String, CustomBlockStyle>,
}

impl CustomPaletteColors {
    pub fn from_palette(p: &Palette) -> Self {
        let mut block_styles = BTreeMap::new();
        for kind in BlockStyleKind::ALL {
            block_styles.insert(
                kind.key().to_string(),
                CustomBlockStyle::from_block_style(p.block_style(kind)),
            );
        }
        Self {
            page: color_to_hex(p.page),
            line: color_to_hex(p.line),
            terminator: color_to_hex(p.terminator),
            declare: color_to_hex(p.declare),
            assign: color_to_hex(p.assign),
            input: color_to_hex(p.input),
            output: color_to_hex(p.output),
            decision: color_to_hex(p.decision),
            loop_fill: color_to_hex(p.loop_fill),
            call_fill: color_to_hex(p.call_fill),
            executing: color_to_hex(p.executing),
            end_fill: Some(color_to_hex(p.end_fill)),
            end_border: Some(color_to_hex(p.end_border)),
            end_text: Some(color_to_hex(p.end_text)),
            bg_image_path: p.bg_image_path.clone(),
            bg_image_opacity: Some(p.bg_opacity.clamp(0.0, 1.0)),
            block_styles,
        }
    }

    pub fn apply_to(&self, p: &mut Palette) {
        if let Some(c) = parse_color(&self.page) {
            p.page = c;
        }
        if let Some(c) = parse_color(&self.line) {
            p.line = c;
        }
        if let Some(c) = parse_color(&self.terminator) {
            p.terminator = c;
        }
        if let Some(c) = parse_color(&self.declare) {
            p.declare = c;
        }
        if let Some(c) = parse_color(&self.assign) {
            p.assign = c;
        }
        if let Some(c) = parse_color(&self.input) {
            p.input = c;
        }
        if let Some(c) = parse_color(&self.output) {
            p.output = c;
        }
        if let Some(c) = parse_color(&self.decision) {
            p.decision = c;
        }
        if let Some(c) = parse_color(&self.loop_fill) {
            p.loop_fill = c;
        }
        if let Some(c) = parse_color(&self.call_fill) {
            p.call_fill = c;
        }
        if let Some(c) = parse_color(&self.executing) {
            p.executing = c;
        }
        if let Some(ref hex) = self.end_fill {
            if let Some(c) = parse_color(hex) {
                p.end_fill = c;
            }
        }
        if let Some(ref hex) = self.end_border {
            if let Some(c) = parse_color(hex) {
                p.end_border = c;
            }
        }
        if let Some(ref hex) = self.end_text {
            if let Some(c) = parse_color(hex) {
                p.end_text = c;
            }
        }
        if let Some(ref path) = self.bg_image_path {
            let trimmed = path.trim();
            p.bg_image_path = if trimmed.is_empty() {
                None
            } else {
                Some(trimmed.to_string())
            };
        }
        if let Some(op) = self.bg_image_opacity {
            p.bg_opacity = op.clamp(0.0, 1.0);
        }
        for (key, style) in &self.block_styles {
            if let Some(kind) = BlockStyleKind::from_key(key) {
                *p.block_style_mut(kind) = style.to_block_style();
            }
        }
    }

    #[allow(dead_code)]
    pub fn block_style(&self, kind: BlockStyleKind) -> Option<&CustomBlockStyle> {
        self.block_styles.get(kind.key())
    }

    #[allow(dead_code)]
    pub fn set_block_style(&mut self, kind: BlockStyleKind, style: &BlockStyle) {
        self.block_styles.insert(
            kind.key().to_string(),
            CustomBlockStyle::from_block_style(style),
        );
    }

    #[allow(dead_code)]
    pub fn clear_bg_image(&mut self) {
        self.bg_image_path = Some(String::new());
    }

    pub fn to_json_value(&self) -> Value {
        let mut obj = Map::new();
        obj.insert("page".into(), json!(self.page));
        obj.insert("line".into(), json!(self.line));
        obj.insert("terminator".into(), json!(self.terminator));
        obj.insert("declare".into(), json!(self.declare));
        obj.insert("assign".into(), json!(self.assign));
        obj.insert("input".into(), json!(self.input));
        obj.insert("output".into(), json!(self.output));
        obj.insert("decision".into(), json!(self.decision));
        obj.insert("loop_fill".into(), json!(self.loop_fill));
        obj.insert("call_fill".into(), json!(self.call_fill));
        obj.insert("executing".into(), json!(self.executing));
        if let Some(ref end_fill) = self.end_fill {
            obj.insert("end_fill".into(), json!(end_fill));
        }
        if let Some(ref end_border) = self.end_border {
            obj.insert("end_border".into(), json!(end_border));
        }
        if let Some(ref end_text) = self.end_text {
            obj.insert("end_text".into(), json!(end_text));
        }
        if let Some(ref bg_image_path) = self.bg_image_path {
            obj.insert("bg_image_path".into(), json!(bg_image_path));
        }
        if let Some(bg_image_opacity) = self.bg_image_opacity {
            obj.insert(
                "bg_image_opacity".into(),
                json!(bg_image_opacity.clamp(0.0, 1.0)),
            );
        }
        if !self.block_styles.is_empty() {
            let mut styles_map = Map::new();
            for (k, st) in &self.block_styles {
                styles_map.insert(k.clone(), st.to_json_value());
            }
            obj.insert("block_styles".into(), Value::Object(styles_map));
        }
        Value::Object(obj)
    }

    pub fn from_json_value(c: &Value) -> Option<Self> {
        if c.is_null() {
            return None;
        }
        let mut block_styles = BTreeMap::new();
        if let Some(styles_obj) = c.get("block_styles").and_then(Value::as_object) {
            for (k, st_val) in styles_obj {
                block_styles.insert(k.clone(), CustomBlockStyle::from_json_value(st_val));
            }
        }
        Some(Self {
            page: c.get("page")?.as_str()?.to_string(),
            line: c.get("line")?.as_str()?.to_string(),
            terminator: c.get("terminator")?.as_str()?.to_string(),
            declare: c.get("declare")?.as_str()?.to_string(),
            assign: c.get("assign")?.as_str()?.to_string(),
            input: c.get("input")?.as_str()?.to_string(),
            output: c.get("output")?.as_str()?.to_string(),
            decision: c.get("decision")?.as_str()?.to_string(),
            loop_fill: c.get("loop_fill")?.as_str()?.to_string(),
            call_fill: c.get("call_fill")?.as_str()?.to_string(),
            executing: c.get("executing")?.as_str()?.to_string(),
            end_fill: c.get("end_fill").and_then(Value::as_str).map(String::from),
            end_border: c
                .get("end_border")
                .and_then(Value::as_str)
                .map(String::from),
            end_text: c.get("end_text").and_then(Value::as_str).map(String::from),
            bg_image_path: c
                .get("bg_image_path")
                .and_then(Value::as_str)
                .map(String::from),
            bg_image_opacity: c
                .get("bg_image_opacity")
                .and_then(Value::as_f64)
                .map(|o| (o as f32).clamp(0.0, 1.0)),
            block_styles,
        })
    }
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme_name: "Pastel (Classico)".into(),
            custom_colors: None,
            zoom: 1.0,
            speed_idx: 2,
            chat_mode: true,
            show_right_panel: true,
            show_console: true,
            right_tab_idx: 0,
            code_lang: CodeLang::Python,
            code_line_numbers: true,
            code_colored: true,
            code_spaced: true,
            auto_check_updates: true,
            last_file: None,
        }
    }
}

impl AppSettings {
    #[cfg(not(target_arch = "wasm32"))]
    fn settings_path() -> PathBuf {
        config_dir().join("settings.json")
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn autosave_path() -> PathBuf {
        config_dir().join("autosave.fprg")
    }

    fn read_settings_raw() -> Option<String> {
        #[cfg(target_arch = "wasm32")]
        {
            crate::web_io::storage_get(WEB_SETTINGS_KEY)
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            fs::read_to_string(Self::settings_path()).ok()
        }
    }

    fn write_settings_raw(content: &str) {
        #[cfg(target_arch = "wasm32")]
        {
            crate::web_io::storage_set(WEB_SETTINGS_KEY, content);
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let dir = config_dir();
            if fs::create_dir_all(&dir).is_ok() {
                let _ = fs::write(Self::settings_path(), content);
            }
        }
    }

    pub fn language_from_json(v: &Value) -> UiLang {
        v.get("language")
            .and_then(Value::as_str)
            .map(UiLang::from_code)
            .unwrap_or_default()
    }

    pub fn load_language() -> UiLang {
        let Some(text) = Self::read_settings_raw() else {
            return UiLang::default();
        };
        let Ok(v) = serde_json::from_str::<Value>(&text) else {
            return UiLang::default();
        };
        Self::language_from_json(&v)
    }

    #[allow(dead_code)]
    pub fn save_language(lang: UiLang) {
        let mut doc = Self::read_settings_raw()
            .and_then(|text| serde_json::from_str::<Value>(&text).ok())
            .filter(Value::is_object)
            .unwrap_or_else(|| Self::default().to_json_value_with_language(lang));
        if let Some(obj) = doc.as_object_mut() {
            obj.insert("language".into(), json!(lang.code()));
        }
        if let Ok(pretty) = serde_json::to_string_pretty(&doc) {
            Self::write_settings_raw(&pretty);
        }
    }

    pub fn from_json_value(v: &Value) -> Self {
        let def = Self::default();
        let custom_colors = v
            .get("custom_colors")
            .and_then(CustomPaletteColors::from_json_value);
        let code_lang = match v
            .get("code_lang")
            .and_then(Value::as_str)
            .unwrap_or("Python")
        {
            "C" => CodeLang::C,
            "C++" => CodeLang::Cpp,
            "Java" => CodeLang::Java,
            "JavaScript" => CodeLang::JavaScript,
            "C#" => CodeLang::CSharp,
            "Rust" => CodeLang::Rust,
            "Go" => CodeLang::Go,
            "Pseudocodice" | "Pseudocode" => CodeLang::Pseudocode,
            _ => CodeLang::Python,
        };
        Self {
            theme_name: v
                .get("theme_name")
                .and_then(Value::as_str)
                .unwrap_or(&def.theme_name)
                .to_string(),
            custom_colors,
            zoom: v
                .get("zoom")
                .and_then(Value::as_f64)
                .map(|z| (z as f32).clamp(0.5, 2.0))
                .unwrap_or(def.zoom),
            speed_idx: v
                .get("speed_idx")
                .and_then(Value::as_u64)
                .map(|n| n as u8)
                .unwrap_or(def.speed_idx),
            chat_mode: v
                .get("chat_mode")
                .and_then(Value::as_bool)
                .unwrap_or(def.chat_mode),
            show_right_panel: v
                .get("show_right_panel")
                .and_then(Value::as_bool)
                .unwrap_or(def.show_right_panel),
            show_console: v
                .get("show_console")
                .and_then(Value::as_bool)
                .unwrap_or(def.show_console),
            right_tab_idx: v
                .get("right_tab_idx")
                .and_then(Value::as_u64)
                .map(|n| n as u8)
                .unwrap_or(def.right_tab_idx),
            code_lang,
            code_line_numbers: v
                .get("code_line_numbers")
                .and_then(Value::as_bool)
                .unwrap_or(def.code_line_numbers),
            code_colored: v
                .get("code_colored")
                .and_then(Value::as_bool)
                .unwrap_or(def.code_colored),
            code_spaced: v
                .get("code_spaced")
                .and_then(Value::as_bool)
                .unwrap_or(def.code_spaced),
            auto_check_updates: v
                .get("auto_check_updates")
                .and_then(Value::as_bool)
                .unwrap_or(def.auto_check_updates),
            last_file: v.get("last_file").and_then(Value::as_str).map(String::from),
        }
    }

    pub fn to_json_value_with_language(&self, lang: UiLang) -> Value {
        let custom_json = self
            .custom_colors
            .as_ref()
            .map(CustomPaletteColors::to_json_value);
        json!({
            "language": lang.code(),
            "theme_name": self.theme_name,
            "custom_colors": custom_json,
            "zoom": self.zoom,
            "speed_idx": self.speed_idx,
            "chat_mode": self.chat_mode,
            "show_right_panel": self.show_right_panel,
            "show_console": self.show_console,
            "right_tab_idx": self.right_tab_idx,
            "code_lang": self.code_lang.label(),
            "code_line_numbers": self.code_line_numbers,
            "code_colored": self.code_colored,
            "code_spaced": self.code_spaced,
            "auto_check_updates": self.auto_check_updates,
            "last_file": self.last_file,
        })
    }

    pub fn load() -> Self {
        let Some(text) = Self::read_settings_raw() else {
            return Self::default();
        };
        let Ok(v) = serde_json::from_str::<Value>(&text) else {
            return Self::default();
        };
        Self::from_json_value(&v)
    }

    pub fn save_with_language(&self, lang: UiLang) {
        let doc = self.to_json_value_with_language(lang);
        if let Ok(pretty) = serde_json::to_string_pretty(&doc) {
            Self::write_settings_raw(&pretty);
        }
    }

    #[allow(dead_code)]
    pub fn save(&self) {
        let lang = Self::load_language();
        self.save_with_language(lang);
    }

    pub fn save_autosave(program: &Program) {
        let xml = program.to_fprg_xml();
        #[cfg(target_arch = "wasm32")]
        {
            crate::web_io::storage_set(WEB_AUTOSAVE_KEY, &xml);
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let dir = config_dir();
            if fs::create_dir_all(&dir).is_ok() {
                let _ = fs::write(Self::autosave_path(), xml);
            }
        }
    }

    pub fn load_autosave() -> Option<Program> {
        #[cfg(target_arch = "wasm32")]
        let text = crate::web_io::storage_get(WEB_AUTOSAVE_KEY)?;
        #[cfg(not(target_arch = "wasm32"))]
        let text = fs::read_to_string(Self::autosave_path()).ok()?;
        Program::from_fprg_xml(&text).ok()
    }

    pub fn clear_autosave() {
        #[cfg(target_arch = "wasm32")]
        {
            crate::web_io::storage_remove(WEB_AUTOSAVE_KEY);
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = fs::remove_file(Self::autosave_path());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::Color32;

    #[test]
    fn ui_lang_code_roundtrip() {
        assert_eq!(UiLang::default(), UiLang::It);
        assert_eq!(UiLang::It.code(), "it");
        assert_eq!(UiLang::En.code(), "en");
        assert_eq!(UiLang::from_code("it"), UiLang::It);
        assert_eq!(UiLang::from_code("EN"), UiLang::En);
        assert_eq!(UiLang::from_code("en-US"), UiLang::En);
        assert_eq!(UiLang::from_code("english"), UiLang::En);
        assert_eq!(UiLang::from_code("unknown"), UiLang::It);
    }

    #[test]
    fn loads_legacy_settings_json_without_extended_fields() {
        let legacy = json!({
            "theme_name": "Pastel (Classico)",
            "custom_colors": {
                "page": "#FFFFFF",
                "line": "#323232",
                "terminator": "#F0D0FF",
                "declare": "#FFFFD0",
                "assign": "#FFFFD0",
                "input": "#D0E8FF",
                "output": "#D0FFD0",
                "decision": "#FFD0D0",
                "loop_fill": "#FFE0A8",
                "call_fill": "#F0D0FF",
                "executing": "#78DC78"
            },
            "zoom": 1.25,
            "code_lang": "C++"
        });
        assert_eq!(AppSettings::language_from_json(&legacy), UiLang::It);
        let parsed = AppSettings::from_json_value(&legacy);
        assert!((parsed.zoom - 1.25).abs() < 1e-4);
        assert_eq!(parsed.code_lang, CodeLang::Cpp);
        let custom = parsed
            .custom_colors
            .expect("legacy custom_colors should parse");
        assert!(custom.end_fill.is_none());
        assert!(custom.bg_image_path.is_none());
        assert!(custom.bg_image_opacity.is_none());
        assert!(custom.block_styles.is_empty());

        let mut p = Palette::classic();
        p.end_fill = Color32::from_rgb(0x11, 0x22, 0x33);
        custom.apply_to(&mut p);
        assert_eq!(p.end_fill, Color32::from_rgb(0x11, 0x22, 0x33));
    }

    #[test]
    fn roundtrips_extended_custom_palette_and_language() {
        let mut p = Palette::dark_classic();
        p.end_fill = Color32::from_rgb(0x22, 0x66, 0xAA);
        p.end_border = Color32::from_rgb(0x88, 0xCC, 0xFF);
        p.end_text = Color32::from_rgb(0xFF, 0xEE, 0xDD);
        p.bg_image_path = Some("/tmp/theme_bg.png".into());
        p.bg_opacity = 0.60;
        p.style_assign = BlockStyle {
            gradient_enabled: true,
            extra_colors: vec![
                Color32::from_rgb(0xFF, 0x55, 0x00),
                Color32::from_rgb(0xFF, 0xCC, 0x00),
            ],
            angle_deg: 45.0,
            opacity: 0.85,
        };
        p.style_end = BlockStyle {
            gradient_enabled: true,
            extra_colors: vec![Color32::from_rgb(0x00, 0xAA, 0xFF)],
            angle_deg: 180.0,
            opacity: 0.90,
        };

        let settings = AppSettings {
            custom_colors: Some(CustomPaletteColors::from_palette(&p)),
            ..AppSettings::default()
        };
        let json_val = settings.to_json_value_with_language(UiLang::En);
        assert_eq!(AppSettings::language_from_json(&json_val), UiLang::En);

        let reloaded = AppSettings::from_json_value(&json_val);
        let custom = reloaded
            .custom_colors
            .expect("extended custom_colors should roundtrip");
        assert_eq!(custom.end_fill.as_deref(), Some("#2266AA"));
        assert_eq!(custom.bg_image_path.as_deref(), Some("/tmp/theme_bg.png"));
        assert!((custom.bg_image_opacity.unwrap() - 0.60).abs() < 0.01);
        assert!(
            custom
                .block_style(BlockStyleKind::Assign)
                .unwrap()
                .gradient_enabled
        );

        let mut target = Palette::classic();
        custom.apply_to(&mut target);
        assert_eq!(target.end_fill, p.end_fill);
        assert_eq!(target.end_border, p.end_border);
        assert_eq!(target.end_text, p.end_text);
        assert_eq!(target.bg_image_path, p.bg_image_path);
        assert!((target.bg_opacity - 0.60).abs() < 0.01);
        assert_eq!(target.style_assign, p.style_assign);
        assert_eq!(target.style_end, p.style_end);
    }

    #[test]
    fn roundtrips_c_rust_go_code_langs() {
        for lang in [
            CodeLang::C,
            CodeLang::Rust,
            CodeLang::Go,
            CodeLang::Pseudocode,
        ] {
            let s = AppSettings {
                code_lang: lang,
                ..AppSettings::default()
            };
            let v = s.to_json_value_with_language(UiLang::En);
            let parsed = AppSettings::from_json_value(&v);
            assert_eq!(parsed.code_lang, lang);
        }
    }
}
