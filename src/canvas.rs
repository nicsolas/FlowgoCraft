use crate::model::{FileMode, Function, InsertLocation, Statement, StmtKind};
use crate::theme::{color_to_hex, mix_color, BlockStyle, Palette};
use eframe::egui::{self, Align2, Color32, FontId, Mesh, Pos2, Rect, Shape, Stroke, Vec2};
use std::collections::{HashMap, HashSet};
#[cfg(not(target_arch = "wasm32"))]
use std::sync::Mutex;
use std::sync::OnceLock;

#[cfg(not(target_arch = "wasm32"))]
fn cached_bg_texture(ctx: &egui::Context, path: &str) -> Option<egui::TextureHandle> {
    static CACHE: OnceLock<Mutex<Option<(String, egui::TextureHandle)>>> = OnceLock::new();
    let lock = CACHE.get_or_init(|| Mutex::new(None));
    let mut guard = lock.lock().ok()?;
    if let Some((cached_path, tex)) = guard.as_ref() {
        if cached_path == path {
            return Some(tex.clone());
        }
    }
    let img = image::open(path).ok()?.to_rgba8();
    let size = [img.width() as usize, img.height() as usize];
    let color_image = egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw());
    let tex = ctx.load_texture(
        "flowgocraft_bg_photo",
        color_image,
        egui::TextureOptions::LINEAR,
    );
    *guard = Some((path.to_string(), tex.clone()));
    Some(tex)
}

#[cfg(target_arch = "wasm32")]
fn cached_bg_texture(_ctx: &egui::Context, _path: &str) -> Option<egui::TextureHandle> {
    None
}

/// Azione interattiva rilevata dal canvas del diagramma.
#[derive(Clone, Debug)]
pub enum CanvasAction {
    SelectStmt(Option<usize>),
    EditStmt(usize),
    ContextStmt(usize, Pos2),
    InsertAt(InsertLocation, Pos2),
    ContextCanvas(Pos2),
}

/// Richiesta di spostamento di un blocco via drag-and-drop su un nuovo slot di inserimento.
#[allow(dead_code)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlockMoveRequest {
    pub from_id: usize,
    pub target: InsertLocation,
}

/// Stato persistente (tra frame) per il drag-and-drop dei blocchi sul canvas.
#[allow(dead_code)]
#[derive(Clone, Debug, Default)]
pub struct CanvasDragState {
    pub dragging_stmt_id: Option<usize>,
    pub drag_origin: Option<Pos2>,
    pub active: bool,
    pub hovered_target: Option<InsertLocation>,
}

#[allow(dead_code)]
impl CanvasDragState {
    pub fn clear(&mut self) {
        self.dragging_stmt_id = None;
        self.drag_origin = None;
        self.active = false;
        self.hovered_target = None;
    }
}

/// Risultato esteso del rendering interattivo del canvas (azioni standard + drag-and-drop + dimensioni).
#[allow(dead_code)]
#[derive(Clone, Debug, Default)]
pub struct FlowchartRenderResult {
    pub actions: Vec<CanvasAction>,
    pub move_request: Option<BlockMoveRequest>,
    pub content_size: Vec2,
}

/// Opzioni overlay per il rendering del canvas (sottoalberi comprimibili e badge diagnostici).
#[allow(dead_code)]
#[derive(Clone, Debug, Default)]
pub struct CanvasOverlayOptions<'a> {
    pub collapsed_blocks: Option<&'a HashSet<usize>>,
    /// Map of `stmt_id -> (is_error, tooltip_message)` for static analyzer badges on blocks.
    pub diagnostics: Option<&'a HashMap<usize, (bool, String)>>,
}

/// Risultato completo del rendering con overlay (base + eventuale toggle di compressione).
#[allow(dead_code)]
#[derive(Clone, Debug, Default)]
pub struct FlowchartRenderResultEx {
    pub base: FlowchartRenderResult,
    pub toggle_collapse: Option<usize>,
}

#[derive(Clone, Copy, Debug)]
struct Metrics {
    left: f32,
    right: f32,
    height: f32,
}

#[derive(Clone, Debug)]
struct ArrowSlot {
    loc: InsertLocation,
    p1: Pos2,
    p2: Pos2,
    mid: Pos2,
}

#[derive(Clone, Debug)]
struct DrawnNode {
    id: usize,
    rect: Rect,
}

#[derive(Clone, Debug)]
struct CollapseToggle {
    stmt_id: usize,
    rect: Rect,
    collapsed: bool,
    hidden_count: usize,
}

struct LayoutConfig {
    zoom: f32,
    v_gap: f32,
    branch_gap: f32,
    node_h: f32,
    term_w: f32,
    term_h: f32,
    junction_r: f32,
}

impl LayoutConfig {
    fn new(zoom: f32) -> Self {
        Self {
            zoom,
            v_gap: 32.0 * zoom,
            branch_gap: 28.0 * zoom,
            node_h: 44.0 * zoom,
            term_w: 112.0 * zoom,
            term_h: 38.0 * zoom,
            junction_r: 7.0 * zoom,
        }
    }

    fn font(&self) -> FontId {
        FontId::proportional((13.0 * self.zoom).clamp(9.0, 26.0))
    }

    fn small_font(&self) -> FontId {
        FontId::proportional((11.5 * self.zoom).clamp(8.5, 22.0))
    }

    fn text_width(&self, text: &str) -> f32 {
        let char_w = 7.4 * self.zoom;
        let max_line = text.lines().map(|l| l.chars().count()).max().unwrap_or(4) as f32;
        (max_line * char_w + 34.0 * self.zoom).clamp(112.0 * self.zoom, 360.0 * self.zoom)
    }
}

const COLLAPSED_STUB_GAP: f32 = 10.0;
const COLLAPSED_STUB_H: f32 = 22.0;

fn count_subtree_stmts(stmts: &[Statement]) -> usize {
    let mut total = 0;
    for stmt in stmts {
        total += 1;
        total += count_children(stmt);
    }
    total
}

fn count_children(stmt: &Statement) -> usize {
    match &stmt.kind {
        StmtKind::If {
            true_branch,
            false_branch,
            ..
        } => count_subtree_stmts(true_branch) + count_subtree_stmts(false_branch),
        StmtKind::While { body, .. } | StmtKind::Do { body, .. } | StmtKind::For { body, .. } => {
            count_subtree_stmts(body)
        }
        _ => 0,
    }
}

fn is_stmt_collapsed(stmt: &Statement, collapsed: Option<&HashSet<usize>>) -> bool {
    count_children(stmt) > 0 && collapsed.is_some_and(|set| set.contains(&stmt.id))
}

fn collapsed_stub_label(hidden_count: usize) -> String {
    if hidden_count == 1 {
        "... +1 blocco".to_string()
    } else {
        format!("... +{hidden_count} blocchi")
    }
}

fn collapsed_stub_width(hidden_count: usize, cfg: &LayoutConfig) -> f32 {
    let label = collapsed_stub_label(hidden_count);
    let char_w = 6.6 * cfg.zoom;
    (label.chars().count() as f32 * char_w + 22.0 * cfg.zoom)
        .clamp(96.0 * cfg.zoom, 200.0 * cfg.zoom)
}

/// Misura una lista di istruzioni (compresi gli spazi per le frecce tra un blocco e l'altro).
fn measure_list(stmts: &[Statement], cfg: &LayoutConfig) -> Metrics {
    measure_list_with_collapsed(stmts, cfg, None)
}

fn measure_list_with_collapsed(
    stmts: &[Statement],
    cfg: &LayoutConfig,
    collapsed: Option<&HashSet<usize>>,
) -> Metrics {
    if stmts.is_empty() {
        return Metrics {
            left: 24.0 * cfg.zoom,
            right: 24.0 * cfg.zoom,
            height: cfg.v_gap,
        };
    }
    let mut left: f32 = 0.0;
    let mut right: f32 = 0.0;
    let mut height: f32 = cfg.v_gap; // freccia in ingresso prima del primo blocco
    for stmt in stmts {
        let m = measure_stmt_with_collapsed(stmt, cfg, collapsed);
        left = left.max(m.left);
        right = right.max(m.right);
        height += m.height + cfg.v_gap;
    }
    Metrics {
        left,
        right,
        height,
    }
}

fn measure_stmt_with_collapsed(
    stmt: &Statement,
    cfg: &LayoutConfig,
    collapsed: Option<&HashSet<usize>>,
) -> Metrics {
    let label = clean_single_line(&stmt.display_text());
    let w = cfg.text_width(&label);
    match &stmt.kind {
        StmtKind::If {
            true_branch,
            false_branch,
            ..
        } => {
            let dw = (w * 0.65).max(74.0 * cfg.zoom);
            let dh = (cfg.node_h * 1.48).max(58.0 * cfg.zoom);
            if is_stmt_collapsed(stmt, collapsed) {
                let hidden = count_children(stmt);
                let half = dw.max(collapsed_stub_width(hidden, cfg) * 0.5);
                return Metrics {
                    left: half,
                    right: half,
                    height: dh + (COLLAPSED_STUB_GAP + COLLAPSED_STUB_H) * cfg.zoom,
                };
            }
            let fm = measure_list_with_collapsed(false_branch, cfg, collapsed);
            let tm = measure_list_with_collapsed(true_branch, cfg, collapsed);
            let min_off = dw + cfg.branch_gap + 28.0 * cfg.zoom;
            let fx = (dw + cfg.branch_gap + fm.right).max(min_off);
            let tx = (dw + cfg.branch_gap + tm.left).max(min_off);
            let branch_h = fm.height.max(tm.height);
            let total_h = dh + 16.0 * cfg.zoom + branch_h + 18.0 * cfg.zoom + cfg.junction_r * 2.0;
            Metrics {
                left: (fx + fm.left).max(dw),
                right: (tx + tm.right).max(dw),
                height: total_h,
            }
        }
        StmtKind::While { body, .. } | StmtKind::For { body, .. } => {
            let hw = (w * 0.56).max(72.0 * cfg.zoom);
            let hh = cfg.node_h;
            if is_stmt_collapsed(stmt, collapsed) {
                let hidden = count_children(stmt);
                let half = hw.max(collapsed_stub_width(hidden, cfg) * 0.5);
                return Metrics {
                    left: half,
                    right: half,
                    height: hh + (COLLAPSED_STUB_GAP + COLLAPSED_STUB_H) * cfg.zoom,
                };
            }
            let bm = measure_list_with_collapsed(body, cfg, collapsed);
            let body_x = (hw + cfg.branch_gap + bm.left).max(hw + 52.0 * cfg.zoom);
            let total_h = hh + 12.0 * cfg.zoom + bm.height + 22.0 * cfg.zoom;
            Metrics {
                left: hw,
                right: (body_x + bm.right).max(hw),
                height: total_h,
            }
        }
        StmtKind::Do { body, .. } => {
            let hw = (w * 0.56).max(72.0 * cfg.zoom);
            let hh = cfg.node_h;
            if is_stmt_collapsed(stmt, collapsed) {
                let hidden = count_children(stmt);
                let half = hw.max(collapsed_stub_width(hidden, cfg) * 0.5);
                return Metrics {
                    left: half,
                    right: half,
                    height: hh + (COLLAPSED_STUB_GAP + COLLAPSED_STUB_H) * cfg.zoom,
                };
            }
            let bm = measure_list_with_collapsed(body, cfg, collapsed);
            let body_x = (hw + cfg.branch_gap + bm.left).max(hw + 52.0 * cfg.zoom);
            let total_h = cfg.junction_r * 2.0 + 12.0 * cfg.zoom + bm.height + 16.0 * cfg.zoom + hh;
            Metrics {
                left: hw,
                right: (body_x + bm.right).max(hw),
                height: total_h,
            }
        }
        StmtKind::Input { .. }
        | StmtKind::Output { .. }
        | StmtKind::Read { .. }
        | StmtKind::Write { .. } => {
            let half = w * 0.5 + 14.0 * cfg.zoom;
            Metrics {
                left: half,
                right: half,
                height: cfg.node_h,
            }
        }
        StmtKind::Open { .. } | StmtKind::Close => {
            let half = w * 0.5 + 8.0 * cfg.zoom;
            Metrics {
                left: half,
                right: half,
                height: cfg.node_h,
            }
        }
        StmtKind::Breakpoint { .. } => {
            let half = (w * 0.5).max(42.0 * cfg.zoom);
            Metrics {
                left: half,
                right: half,
                height: cfg.node_h * 0.88,
            }
        }
        _ => {
            let half = w * 0.5;
            Metrics {
                left: half,
                right: half,
                height: cfg.node_h,
            }
        }
    }
}

/// Restituisce la dimensione logica (in pixel) del diagramma a un dato livello di zoom.
#[allow(dead_code)]
pub fn flowchart_content_size(func: &Function, zoom: f32) -> Vec2 {
    let cfg = LayoutConfig::new(zoom);
    let body_metrics = measure_list(&func.body, &cfg);
    let margin = 56.0 * zoom;
    let total_left = body_metrics.left.max(cfg.term_w * 0.5) + margin;
    let total_right = body_metrics.right.max(cfg.term_w * 0.5) + margin;
    Vec2::new(
        total_left + total_right,
        cfg.term_h * 2.0 + body_metrics.height + margin * 2.0,
    )
}

/// Restituisce la dimensione logica (in pixel) del diagramma tenendo conto dei sottoalberi compressi.
#[allow(dead_code)]
pub fn flowchart_content_size_with_collapsed(
    func: &Function,
    zoom: f32,
    collapsed: &HashSet<usize>,
) -> Vec2 {
    let cfg = LayoutConfig::new(zoom);
    let body_metrics = measure_list_with_collapsed(&func.body, &cfg, Some(collapsed));
    let margin = 56.0 * zoom;
    let term_half = cfg
        .term_w
        .max(cfg.text_width(&func.display_header()))
        .max(cfg.text_width(&func.display_footer()))
        * 0.5;
    let total_left = body_metrics.left.max(term_half) + margin;
    let total_right = body_metrics.right.max(term_half) + margin;
    Vec2::new(
        total_left + total_right,
        cfg.term_h * 2.0 + body_metrics.height + margin * 2.0,
    )
}

/// Calcola il fattore di zoom in `[0.5, 2.0]` per adattare l'intera funzione in `available_size`
/// con un margine confortevole.
#[allow(dead_code)]
pub fn compute_zoom_to_fit(
    func: &Function,
    available_size: egui::Vec2,
    collapsed: &HashSet<usize>,
) -> f32 {
    if !available_size.x.is_finite()
        || !available_size.y.is_finite()
        || available_size.x <= 0.0
        || available_size.y <= 0.0
    {
        return 1.0;
    }
    let base = flowchart_content_size_with_collapsed(func, 1.0, collapsed);
    if base.x <= 0.0 || base.y <= 0.0 {
        return 1.0;
    }
    const FIT_PADDING_FACTOR: f32 = 0.94;
    let fit_x = (available_size.x * FIT_PADDING_FACTOR) / base.x;
    let fit_y = (available_size.y * FIT_PADDING_FACTOR) / base.y;
    fit_x.min(fit_y).clamp(0.5, 2.0)
}

/// Disegna l'intero diagramma strutturato di una funzione e restituisce eventuali azioni utente.
#[allow(clippy::too_many_arguments, dead_code)]
pub fn render_flowchart(
    ui: &mut egui::Ui,
    func: &Function,
    palette: &Palette,
    zoom: f32,
    selected_id: Option<usize>,
    executing_id: Option<usize>,
    error_id: Option<usize>,
) -> Vec<CanvasAction> {
    let default_overlays = CanvasOverlayOptions::default();
    render_flowchart_impl(
        ui,
        func,
        palette,
        zoom,
        selected_id,
        executing_id,
        error_id,
        None,
        &default_overlays,
    )
    .base
    .actions
}

/// Disegna il diagramma abilitando anche il riordino dei blocchi tramite drag-and-drop.
#[allow(clippy::too_many_arguments, dead_code)]
pub fn render_flowchart_interactive(
    ui: &mut egui::Ui,
    func: &Function,
    palette: &Palette,
    zoom: f32,
    selected_id: Option<usize>,
    executing_id: Option<usize>,
    error_id: Option<usize>,
    drag_state: &mut CanvasDragState,
) -> FlowchartRenderResult {
    let default_overlays = CanvasOverlayOptions::default();
    render_flowchart_impl(
        ui,
        func,
        palette,
        zoom,
        selected_id,
        executing_id,
        error_id,
        Some(drag_state),
        &default_overlays,
    )
    .base
}

/// Disegna il diagramma interattivo con supporto a sottoalberi comprimibili e badge diagnostici live.
#[allow(clippy::too_many_arguments, dead_code)]
pub fn render_flowchart_with_overlays(
    ui: &mut egui::Ui,
    func: &Function,
    palette: &Palette,
    zoom: f32,
    selected_id: Option<usize>,
    executing_id: Option<usize>,
    error_id: Option<usize>,
    drag_state: &mut CanvasDragState,
    overlays: &CanvasOverlayOptions<'_>,
) -> FlowchartRenderResultEx {
    render_flowchart_impl(
        ui,
        func,
        palette,
        zoom,
        selected_id,
        executing_id,
        error_id,
        Some(drag_state),
        overlays,
    )
}

#[allow(clippy::too_many_arguments)]
fn render_flowchart_impl(
    ui: &mut egui::Ui,
    func: &Function,
    palette: &Palette,
    zoom: f32,
    selected_id: Option<usize>,
    executing_id: Option<usize>,
    error_id: Option<usize>,
    mut drag_state: Option<&mut CanvasDragState>,
    overlays: &CanvasOverlayOptions<'_>,
) -> FlowchartRenderResultEx {
    let cfg = LayoutConfig::new(zoom);
    let body_metrics = measure_list_with_collapsed(&func.body, &cfg, overlays.collapsed_blocks);
    let margin = 56.0 * zoom;
    let term_half = cfg
        .term_w
        .max(cfg.text_width(&func.display_header()))
        .max(cfg.text_width(&func.display_footer()))
        * 0.5;
    let total_left = body_metrics.left.max(term_half) + margin;
    let total_right = body_metrics.right.max(term_half) + margin;
    let content_w = (total_left + total_right).max(ui.available_width());
    let content_h =
        (cfg.term_h * 2.0 + body_metrics.height + margin * 2.0).max(ui.available_height());

    let (canvas_rect, bg_resp) =
        ui.allocate_exact_size(Vec2::new(content_w, content_h), egui::Sense::click());
    let painter = ui.painter_at(canvas_rect);

    // Sfondo pulito + eventuale foto di sfondo dal tema
    painter.rect_filled(canvas_rect, 0.0, palette.page);
    if let Some(bg_path) = &palette.bg_image_path {
        if let Some(tex) = cached_bg_texture(ui.ctx(), bg_path) {
            let tint =
                Color32::from_white_alpha((palette.bg_opacity.clamp(0.0, 1.0) * 255.0) as u8);
            painter.image(
                tex.id(),
                canvas_rect,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                tint,
            );
        }
    }

    let extra_x = ((content_w - (total_left + total_right)) * 0.5).max(0.0);
    let spine_x = canvas_rect.left() + total_left + extra_x;
    let start_y = canvas_rect.top() + margin;

    let mut slots = Vec::new();
    let mut nodes = Vec::new();
    let mut collapse_toggles = Vec::new();

    // Terminatore iniziale (Inizio / NomeFunzione)
    let start_rect = Rect::from_center_size(
        Pos2::new(spine_x, start_y + cfg.term_h * 0.5),
        Vec2::new(
            cfg.term_w.max(cfg.text_width(&func.display_header())),
            cfg.term_h,
        ),
    );
    draw_terminator(
        &painter,
        start_rect,
        &func.display_header(),
        palette,
        &cfg,
        false,
    );

    let body_top = start_y + cfg.term_h;
    let body_end_y = draw_list(
        &painter,
        &func.body,
        None,
        spine_x,
        body_top,
        &cfg,
        palette,
        selected_id,
        executing_id,
        error_id,
        overlays.collapsed_blocks,
        &mut slots,
        &mut nodes,
        &mut collapse_toggles,
    );

    // Terminatore finale (Fine / Ritorna ...)
    let end_label = func.display_footer();
    let end_rect = Rect::from_center_size(
        Pos2::new(spine_x, body_end_y + cfg.term_h * 0.5),
        Vec2::new(cfg.term_w.max(cfg.text_width(&end_label)), cfg.term_h),
    );
    draw_terminator(&painter, end_rect, &end_label, palette, &cfg, true);

    let mut actions = Vec::new();
    let mut move_request = None;
    let mut toggle_collapse = None;
    let pointer = ui.input(|i| i.pointer.hover_pos().or(i.pointer.interact_pos()));
    let primary_down = ui.input(|i| i.pointer.primary_down());
    let esc_pressed = ui.input(|i| i.key_pressed(egui::Key::Escape));

    if esc_pressed {
        if let Some(ds) = drag_state.as_deref_mut() {
            ds.clear();
        }
    }

    let drag_enabled = drag_state.is_some();
    let pos_hits_toggle = |pos: Option<Pos2>| {
        pos.is_some_and(|p| collapse_toggles.iter().any(|t| t.rect.contains(p)))
    };

    // Interazione sui nodi (click, doppio click, menu contestuale e drag-and-drop opzionale)
    let mut hit_node = false;
    let node_sense = if drag_enabled {
        egui::Sense::click_and_drag()
    } else {
        egui::Sense::click()
    };
    for dn in &nodes {
        let resp = ui.interact(dn.rect, egui::Id::new(("fg_stmt", dn.id)), node_sense);
        let on_toggle = pos_hits_toggle(resp.interact_pointer_pos().or(pointer));
        if resp.hovered() && !on_toggle {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if !on_toggle {
            if let Some(ds) = drag_state.as_deref_mut() {
                if resp.drag_started_by(egui::PointerButton::Primary) {
                    ds.dragging_stmt_id = Some(dn.id);
                    ds.drag_origin = resp.interact_pointer_pos().or(pointer);
                    ds.active = false;
                    ds.hovered_target = None;
                }
            }
            if resp.double_clicked() {
                actions.push(CanvasAction::EditStmt(dn.id));
                hit_node = true;
            } else if resp.clicked() {
                actions.push(CanvasAction::SelectStmt(Some(dn.id)));
                hit_node = true;
            } else if resp.secondary_clicked() {
                let p = resp.interact_pointer_pos().unwrap_or(dn.rect.center());
                actions.push(CanvasAction::ContextStmt(dn.id, p));
                hit_node = true;
            }
        }
    }

    // Interazione sui pulsanti pill di compressione/espansione dei contenitori
    let mut hovered_toggle = false;
    for (idx, toggle) in collapse_toggles.iter().enumerate() {
        let resp = ui.interact(
            toggle.rect,
            egui::Id::new(("fg_collapse_toggle", toggle.stmt_id, idx)),
            egui::Sense::click(),
        );
        if resp.clicked() {
            toggle_collapse = Some(toggle.stmt_id);
            hit_node = true;
        }
        if resp.hovered() {
            hovered_toggle = true;
            painter.rect_stroke(
                toggle.rect.expand(1.0 * zoom),
                toggle.rect.height() * 0.45,
                Stroke::new(1.5 * zoom, palette.selected),
                egui::StrokeKind::Inside,
            );
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        let tip = if toggle.collapsed {
            if toggle.hidden_count == 1 {
                "Espandi blocco (1 blocco nascosto)".to_string()
            } else {
                format!("Espandi blocco ({} blocchi nascosti)", toggle.hidden_count)
            }
        } else {
            "Comprimi blocco".to_string()
        };
        resp.on_hover_text(tip);
    }

    // Disegno e tooltip hover dei badge diagnostici (errore rosso / avviso ambra)
    if let Some(diag_map) = overlays.diagnostics {
        let badge_r = (8.5 * zoom).clamp(6.0, 14.0);
        let badge_font = FontId::proportional((11.5 * zoom).clamp(8.5, 19.0));
        for dn in &nodes {
            if let Some((is_error, msg)) = diag_map.get(&dn.id) {
                let badge_center =
                    Pos2::new(dn.rect.right() - 2.0 * zoom, dn.rect.top() + 2.0 * zoom);
                let badge_fill = if *is_error {
                    Color32::from_rgb(220, 38, 38)
                } else {
                    Color32::from_rgb(217, 119, 6)
                };
                painter.circle_filled(badge_center, badge_r, badge_fill);
                painter.circle_stroke(
                    badge_center,
                    badge_r,
                    Stroke::new(1.4 * zoom, Color32::WHITE),
                );
                painter.text(
                    badge_center,
                    Align2::CENTER_CENTER,
                    "!",
                    badge_font.clone(),
                    Color32::WHITE,
                );
                let hit_rect = Rect::from_center_size(badge_center, Vec2::splat(badge_r * 2.2));
                let badge_resp = ui.interact(
                    hit_rect,
                    egui::Id::new(("fg_diag_badge", dn.id)),
                    egui::Sense::hover(),
                );
                if badge_resp.hovered() {
                    painter.circle_stroke(
                        badge_center,
                        badge_r + 1.6 * zoom,
                        Stroke::new(1.5 * zoom, badge_fill),
                    );
                    ui.ctx().set_cursor_icon(egui::CursorIcon::Help);
                }
                badge_resp.on_hover_text(msg);
            }
        }
    }

    // Gestione stato drag-and-drop attivo
    let mut is_actively_dragging = false;
    if let Some(ds) = drag_state {
        if let Some(from_id) = ds.dragging_stmt_id {
            if primary_down {
                if let Some(pos) = pointer {
                    if !ds.active {
                        if let Some(origin) = ds.drag_origin {
                            if pos.distance(origin) >= 6.0 {
                                ds.active = true;
                            }
                        }
                    }
                    if ds.active {
                        is_actively_dragging = true;
                        ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);

                        // Evidenzia il blocco sorgente in trascinamento
                        if let Some(src) = nodes.iter().find(|n| n.id == from_id) {
                            painter.rect_filled(
                                src.rect,
                                3.0 * zoom,
                                with_opacity(palette.selected, 0.18),
                            );
                            painter.rect_stroke(
                                src.rect,
                                3.0 * zoom,
                                Stroke::new(2.0 * zoom, palette.selected),
                                egui::StrokeKind::Inside,
                            );
                        }

                        // Trova lo slot valido piu vicino al cursore
                        let mut best_slot: Option<usize> = None;
                        let mut best_dist = 44.0 * zoom.max(0.8);
                        for (idx, slot) in slots.iter().enumerate() {
                            if !is_valid_move_target(func, from_id, &slot.loc) {
                                continue;
                            }
                            let d = dist_to_segment(pos, slot.p1, slot.p2);
                            if d < best_dist {
                                best_dist = d;
                                best_slot = Some(idx);
                            }
                        }
                        ds.hovered_target = best_slot.map(|i| slots[i].loc.clone());

                        if let Some(idx) = best_slot {
                            let slot = &slots[idx];
                            painter.line_segment(
                                [slot.p1, slot.p2],
                                Stroke::new(4.0 * zoom, palette.selected),
                            );
                            let bar_half = 36.0 * zoom;
                            painter.line_segment(
                                [
                                    Pos2::new(slot.mid.x - bar_half, slot.mid.y),
                                    Pos2::new(slot.mid.x + bar_half, slot.mid.y),
                                ],
                                Stroke::new(4.0 * zoom, palette.selected),
                            );
                            painter.circle_filled(slot.mid, 6.0 * zoom, palette.selected);
                        }

                        // Ghost visivo del blocco trascinato
                        let ghost_label =
                            find_stmt_label(&func.body, from_id).unwrap_or_else(|| "Blocco".into());
                        let ghost_w = cfg.text_width(&ghost_label).min(220.0 * zoom);
                        let ghost_rect = Rect::from_center_size(
                            pos + Vec2::new(14.0, -14.0),
                            Vec2::new(ghost_w, 30.0 * zoom),
                        );
                        painter.rect_filled(
                            ghost_rect,
                            4.0 * zoom,
                            with_opacity(palette.selected, 0.85),
                        );
                        painter.text(
                            ghost_rect.center(),
                            Align2::CENTER_CENTER,
                            ghost_label,
                            cfg.small_font(),
                            Color32::WHITE,
                        );
                    }
                }
            } else {
                if ds.active {
                    if let Some(target) = ds.hovered_target.clone() {
                        if is_valid_move_target(func, from_id, &target) {
                            move_request = Some(BlockMoveRequest { from_id, target });
                        }
                    }
                }
                ds.clear();
            }
        }
    }

    // Hover e click sulle frecce (arancione al passaggio del mouse) quando non si sta trascinando
    let mut hovered_slot: Option<usize> = None;
    if !is_actively_dragging && !hovered_toggle {
        if let Some(pos) = pointer {
            if canvas_rect.contains(pos) {
                let mut best_dist = 14.0 * zoom.max(0.8);
                for (idx, slot) in slots.iter().enumerate() {
                    let d = dist_to_segment(pos, slot.p1, slot.p2);
                    if d < best_dist {
                        best_dist = d;
                        hovered_slot = Some(idx);
                    }
                }
            }
        }
    }

    if let Some(idx) = hovered_slot {
        let slot = &slots[idx];
        painter.line_segment(
            [slot.p1, slot.p2],
            Stroke::new(3.2 * zoom, palette.hover_line),
        );
        draw_arrowhead(
            &painter,
            slot.p2,
            Vec2::new(0.0, 1.0),
            palette.hover_line,
            zoom,
        );
        // Piccolo cerchio "+" arancione al centro della freccia
        let r = 8.5 * zoom;
        painter.circle_filled(slot.mid, r, palette.hover_line);
        painter.text(
            slot.mid,
            Align2::CENTER_CENTER,
            "+",
            FontId::proportional(13.0 * zoom),
            Color32::WHITE,
        );
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    // Click sulla freccia evidenziata (tasto sinistro o destro)
    if !hit_node && !is_actively_dragging {
        if let Some(idx) = hovered_slot {
            if bg_resp.clicked() || bg_resp.secondary_clicked() {
                let pos = bg_resp.interact_pointer_pos().unwrap_or(slots[idx].mid);
                actions.push(CanvasAction::InsertAt(slots[idx].loc.clone(), pos));
            }
        } else if bg_resp.clicked() {
            actions.push(CanvasAction::SelectStmt(None));
        } else if bg_resp.secondary_clicked() {
            let pos = bg_resp
                .interact_pointer_pos()
                .unwrap_or(canvas_rect.center());
            actions.push(CanvasAction::ContextCanvas(pos));
        }
    }

    FlowchartRenderResultEx {
        base: FlowchartRenderResult {
            actions,
            move_request,
            content_size: Vec2::new(content_w, content_h),
        },
        toggle_collapse,
    }
}

fn find_stmt_label(stmts: &[Statement], id: usize) -> Option<String> {
    for stmt in stmts {
        if stmt.id == id {
            return Some(clean_single_line(&stmt.display_text()));
        }
        match &stmt.kind {
            StmtKind::If {
                true_branch,
                false_branch,
                ..
            } => {
                if let Some(l) =
                    find_stmt_label(true_branch, id).or_else(|| find_stmt_label(false_branch, id))
                {
                    return Some(l);
                }
            }
            StmtKind::While { body, .. }
            | StmtKind::Do { body, .. }
            | StmtKind::For { body, .. } => {
                if let Some(l) = find_stmt_label(body, id) {
                    return Some(l);
                }
            }
            _ => {}
        }
    }
    None
}

fn find_stmt_location(
    stmts: &[Statement],
    parent: Option<(usize, u8)>,
    id: usize,
) -> Option<InsertLocation> {
    for (idx, stmt) in stmts.iter().enumerate() {
        if stmt.id == id {
            return Some(InsertLocation { parent, index: idx });
        }
        match &stmt.kind {
            StmtKind::If {
                true_branch,
                false_branch,
                ..
            } => {
                if let Some(loc) = find_stmt_location(true_branch, Some((stmt.id, 0)), id) {
                    return Some(loc);
                }
                if let Some(loc) = find_stmt_location(false_branch, Some((stmt.id, 1)), id) {
                    return Some(loc);
                }
            }
            StmtKind::While { body, .. }
            | StmtKind::Do { body, .. }
            | StmtKind::For { body, .. } => {
                if let Some(loc) = find_stmt_location(body, Some((stmt.id, 0)), id) {
                    return Some(loc);
                }
            }
            _ => {}
        }
    }
    None
}

fn subtree_contains_id(stmt: &Statement, target_id: usize) -> bool {
    if stmt.id == target_id {
        return true;
    }
    match &stmt.kind {
        StmtKind::If {
            true_branch,
            false_branch,
            ..
        } => {
            true_branch
                .iter()
                .any(|s| subtree_contains_id(s, target_id))
                || false_branch
                    .iter()
                    .any(|s| subtree_contains_id(s, target_id))
        }
        StmtKind::While { body, .. } | StmtKind::Do { body, .. } | StmtKind::For { body, .. } => {
            body.iter().any(|s| subtree_contains_id(s, target_id))
        }
        _ => false,
    }
}

fn find_stmt_ref(stmts: &[Statement], id: usize) -> Option<&Statement> {
    for stmt in stmts {
        if stmt.id == id {
            return Some(stmt);
        }
        match &stmt.kind {
            StmtKind::If {
                true_branch,
                false_branch,
                ..
            } => {
                if let Some(found) =
                    find_stmt_ref(true_branch, id).or_else(|| find_stmt_ref(false_branch, id))
                {
                    return Some(found);
                }
            }
            StmtKind::While { body, .. }
            | StmtKind::Do { body, .. }
            | StmtKind::For { body, .. } => {
                if let Some(found) = find_stmt_ref(body, id) {
                    return Some(found);
                }
            }
            _ => {}
        }
    }
    None
}

/// Verifica se il blocco `from_id` può essere spostato in `target` (esclude no-op e spostamento in un proprio discendente).
pub fn is_valid_move_target(func: &Function, from_id: usize, target: &InsertLocation) -> bool {
    let Some(src_loc) = find_stmt_location(&func.body, None, from_id) else {
        return false;
    };
    if src_loc.parent == target.parent
        && (target.index == src_loc.index || target.index == src_loc.index + 1)
    {
        return false;
    }
    if let Some((parent_id, _)) = target.parent {
        if let Some(src_stmt) = find_stmt_ref(&func.body, from_id) {
            if subtree_contains_id(src_stmt, parent_id) {
                return false;
            }
        }
    }
    true
}

#[allow(dead_code)]
fn remove_stmt_by_id(stmts: &mut Vec<Statement>, id: usize) -> Option<Statement> {
    if let Some(pos) = stmts.iter().position(|s| s.id == id) {
        return Some(stmts.remove(pos));
    }
    for stmt in stmts.iter_mut() {
        match &mut stmt.kind {
            StmtKind::If {
                true_branch,
                false_branch,
                ..
            } => {
                if let Some(s) = remove_stmt_by_id(true_branch, id) {
                    return Some(s);
                }
                if let Some(s) = remove_stmt_by_id(false_branch, id) {
                    return Some(s);
                }
            }
            StmtKind::While { body, .. }
            | StmtKind::Do { body, .. }
            | StmtKind::For { body, .. } => {
                if let Some(s) = remove_stmt_by_id(body, id) {
                    return Some(s);
                }
            }
            _ => {}
        }
    }
    None
}

#[allow(dead_code)]
fn resolve_target_branch_mut(
    stmts: &mut Vec<Statement>,
    parent: Option<(usize, u8)>,
) -> Option<&mut Vec<Statement>> {
    let Some((parent_id, branch)) = parent else {
        return Some(stmts);
    };
    for stmt in stmts.iter_mut() {
        if stmt.id == parent_id {
            return match &mut stmt.kind {
                StmtKind::If {
                    true_branch,
                    false_branch,
                    ..
                } => Some(if branch == 0 {
                    true_branch
                } else {
                    false_branch
                }),
                StmtKind::While { body, .. }
                | StmtKind::Do { body, .. }
                | StmtKind::For { body, .. } => Some(body),
                _ => None,
            };
        }
        match &mut stmt.kind {
            StmtKind::If {
                true_branch,
                false_branch,
                ..
            } => {
                if let Some(v) = resolve_target_branch_mut(true_branch, parent) {
                    return Some(v);
                }
                if let Some(v) = resolve_target_branch_mut(false_branch, parent) {
                    return Some(v);
                }
            }
            StmtKind::While { body, .. }
            | StmtKind::Do { body, .. }
            | StmtKind::For { body, .. } => {
                if let Some(v) = resolve_target_branch_mut(body, parent) {
                    return Some(v);
                }
            }
            _ => {}
        }
    }
    None
}

/// Applica in sicurezza uno spostamento drag-and-drop su `func`, regolando automaticamente l'indice nello stesso ramo.
#[allow(dead_code)]
pub fn apply_block_move(func: &mut Function, req: &BlockMoveRequest) -> bool {
    if !is_valid_move_target(func, req.from_id, &req.target) {
        return false;
    }
    let Some(src_loc) = find_stmt_location(&func.body, None, req.from_id) else {
        return false;
    };
    let mut adjusted_index = req.target.index;
    if src_loc.parent == req.target.parent && src_loc.index < req.target.index {
        adjusted_index = adjusted_index.saturating_sub(1);
    }
    let Some(stmt) = remove_stmt_by_id(&mut func.body, req.from_id) else {
        return false;
    };
    if let Some(dest) = resolve_target_branch_mut(&mut func.body, req.target.parent) {
        let idx = adjusted_index.min(dest.len());
        dest.insert(idx, stmt);
        true
    } else {
        // Fallback di sicurezza: non perdere il blocco in caso di ramo non trovato
        if let Some(orig) = resolve_target_branch_mut(&mut func.body, src_loc.parent) {
            let idx = src_loc.index.min(orig.len());
            orig.insert(idx, stmt);
        }
        false
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_collapse_toggle_pill(
    painter: &egui::Painter,
    stmt_id: usize,
    block_rect: Rect,
    collapsed: bool,
    hidden_count: usize,
    fill: Color32,
    border_col: Color32,
    cfg: &LayoutConfig,
    palette: &Palette,
    toggles: &mut Vec<CollapseToggle>,
) {
    let pill_label = if collapsed {
        format!("+ {hidden_count}")
    } else {
        "-".to_string()
    };
    let pill_font = FontId::proportional((10.5 * cfg.zoom).clamp(8.0, 20.0));
    let pill_h = (16.0 * cfg.zoom).clamp(12.0, 28.0);
    let pill_w = if collapsed {
        ((pill_label.chars().count() as f32) * 6.5 * cfg.zoom + 10.0 * cfg.zoom)
            .max(28.0 * cfg.zoom)
    } else {
        (18.0 * cfg.zoom).max(14.0)
    };
    let center = Pos2::new(
        block_rect.left() + pill_w * 0.5 + 2.0 * cfg.zoom,
        block_rect.top() + pill_h * 0.5 - 2.0 * cfg.zoom,
    );
    let pill_rect = Rect::from_center_size(center, Vec2::new(pill_w, pill_h));
    let rounding = pill_h * 0.45;
    let pill_fill = if collapsed {
        mix_color(fill, palette.selected, 0.28)
    } else {
        mix_color(palette.page, fill, 0.30)
    };
    let pill_border = if collapsed {
        palette.selected
    } else {
        border_col
    };
    painter.rect_filled(pill_rect, rounding, pill_fill);
    painter.rect_stroke(
        pill_rect,
        rounding,
        Stroke::new(1.1 * cfg.zoom, pill_border),
        egui::StrokeKind::Inside,
    );
    painter.text(
        pill_rect.center(),
        Align2::CENTER_CENTER,
        &pill_label,
        pill_font,
        palette.page_text,
    );
    toggles.push(CollapseToggle {
        stmt_id,
        rect: pill_rect,
        collapsed,
        hidden_count,
    });
}

#[allow(clippy::too_many_arguments)]
fn draw_collapsed_stub(
    painter: &egui::Painter,
    stmt_id: usize,
    spine_x: f32,
    block_bottom_y: f32,
    hidden_count: usize,
    fill: Color32,
    border_col: Color32,
    cfg: &LayoutConfig,
    palette: &Palette,
    toggles: &mut Vec<CollapseToggle>,
) -> f32 {
    let gap = COLLAPSED_STUB_GAP * cfg.zoom;
    let stub_h = COLLAPSED_STUB_H * cfg.zoom;
    let stub_w = collapsed_stub_width(hidden_count, cfg);
    let stub_top = block_bottom_y + gap;
    painter.line_segment(
        [
            Pos2::new(spine_x, block_bottom_y),
            Pos2::new(spine_x, stub_top),
        ],
        Stroke::new(1.6 * cfg.zoom, palette.line),
    );
    let stub_rect = Rect::from_center_size(
        Pos2::new(spine_x, stub_top + stub_h * 0.5),
        Vec2::new(stub_w, stub_h),
    );
    let rounding = stub_h * 0.45;
    painter.rect_filled(stub_rect, rounding, mix_color(palette.page, fill, 0.22));
    painter.rect_stroke(
        stub_rect,
        rounding,
        Stroke::new(1.2 * cfg.zoom, with_opacity(border_col, 0.85)),
        egui::StrokeKind::Inside,
    );
    painter.text(
        stub_rect.center(),
        Align2::CENTER_CENTER,
        collapsed_stub_label(hidden_count),
        cfg.small_font(),
        palette.page_text,
    );
    toggles.push(CollapseToggle {
        stmt_id,
        rect: stub_rect,
        collapsed: true,
        hidden_count,
    });
    stub_rect.bottom()
}

#[allow(clippy::too_many_arguments)]
fn draw_list(
    painter: &egui::Painter,
    stmts: &[Statement],
    parent: Option<(usize, u8)>,
    spine_x: f32,
    top_y: f32,
    cfg: &LayoutConfig,
    palette: &Palette,
    selected_id: Option<usize>,
    executing_id: Option<usize>,
    error_id: Option<usize>,
    collapsed_blocks: Option<&HashSet<usize>>,
    slots: &mut Vec<ArrowSlot>,
    nodes: &mut Vec<DrawnNode>,
    collapse_toggles: &mut Vec<CollapseToggle>,
) -> f32 {
    if stmts.is_empty() {
        let p1 = Pos2::new(spine_x, top_y);
        let p2 = Pos2::new(spine_x, top_y + cfg.v_gap);
        draw_arrow_line(painter, p1, p2, palette.line, cfg.zoom, true);
        slots.push(ArrowSlot {
            loc: InsertLocation { parent, index: 0 },
            p1,
            p2,
            mid: Pos2::new(spine_x, (p1.y + p2.y) * 0.5),
        });
        return p2.y;
    }

    let mut y = top_y;
    for (i, stmt) in stmts.iter().enumerate() {
        // Freccia prima del blocco i
        let p1 = Pos2::new(spine_x, y);
        let p2 = Pos2::new(spine_x, y + cfg.v_gap);
        draw_arrow_line(painter, p1, p2, palette.line, cfg.zoom, true);
        slots.push(ArrowSlot {
            loc: InsertLocation { parent, index: i },
            p1,
            p2,
            mid: Pos2::new(spine_x, (p1.y + p2.y) * 0.5),
        });
        y = p2.y;

        y = draw_stmt(
            painter,
            stmt,
            spine_x,
            y,
            cfg,
            palette,
            selected_id,
            executing_id,
            error_id,
            collapsed_blocks,
            slots,
            nodes,
            collapse_toggles,
        );
    }

    // Freccia finale dopo l'ultimo blocco
    let p1 = Pos2::new(spine_x, y);
    let p2 = Pos2::new(spine_x, y + cfg.v_gap);
    draw_arrow_line(painter, p1, p2, palette.line, cfg.zoom, true);
    slots.push(ArrowSlot {
        loc: InsertLocation {
            parent,
            index: stmts.len(),
        },
        p1,
        p2,
        mid: Pos2::new(spine_x, (p1.y + p2.y) * 0.5),
    });
    p2.y
}

fn clean_single_line(s: &str) -> String {
    let collapsed = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if collapsed.chars().count() > 46 {
        let mut cut: String = collapsed.chars().take(43).collect();
        cut.push_str("...");
        cut
    } else {
        collapsed
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_stmt(
    painter: &egui::Painter,
    stmt: &Statement,
    spine_x: f32,
    top_y: f32,
    cfg: &LayoutConfig,
    palette: &Palette,
    selected_id: Option<usize>,
    executing_id: Option<usize>,
    error_id: Option<usize>,
    collapsed_blocks: Option<&HashSet<usize>>,
    slots: &mut Vec<ArrowSlot>,
    nodes: &mut Vec<DrawnNode>,
    collapse_toggles: &mut Vec<CollapseToggle>,
) -> f32 {
    let label = clean_single_line(&stmt.display_text());
    let w = cfg.text_width(&label);
    let is_sel = selected_id == Some(stmt.id);
    let is_exec = executing_id == Some(stmt.id);
    let is_err = error_id == Some(stmt.id);
    let (mut fill, mut border_col, mut text_col) = stmt_colors(stmt, palette);
    if is_err {
        fill = palette.error_fill;
        text_col = palette.error_text;
    } else if is_exec {
        fill = palette.executing;
        border_col = palette.executing_border;
        text_col = Color32::BLACK;
    }
    let stroke = if is_exec {
        Stroke::new(3.0 * cfg.zoom, palette.executing_border)
    } else if is_sel {
        Stroke::new(2.8 * cfg.zoom, palette.selected)
    } else {
        Stroke::new(1.4 * cfg.zoom, border_col)
    };

    let style = stmt_style(stmt, palette);
    let text_col = with_opacity(text_col, style.opacity);
    let stroke = Stroke::new(stroke.width, with_opacity(stroke.color, style.opacity));

    match &stmt.kind {
        StmtKind::Declare { .. } => {
            let rect = Rect::from_center_size(
                Pos2::new(spine_x, top_y + cfg.node_h * 0.5),
                Vec2::new(w, cfg.node_h),
            );
            draw_styled_rect(painter, rect, 0.0, fill, stroke, style);
            // Barre interne tipiche del blocco Dichiarazione di Flowgorithm
            let bar_x = rect.left() + 8.0 * cfg.zoom;
            let bar_y = rect.top() + 7.0 * cfg.zoom;
            painter.line_segment(
                [
                    Pos2::new(bar_x, rect.top()),
                    Pos2::new(bar_x, rect.bottom()),
                ],
                Stroke::new(1.1 * cfg.zoom, border_col),
            );
            painter.line_segment(
                [
                    Pos2::new(rect.left(), bar_y),
                    Pos2::new(rect.right(), bar_y),
                ],
                Stroke::new(1.1 * cfg.zoom, border_col),
            );
            painter.text(
                Pos2::new(
                    rect.center().x + 3.0 * cfg.zoom,
                    rect.center().y + 2.0 * cfg.zoom,
                ),
                Align2::CENTER_CENTER,
                &label,
                cfg.font(),
                text_col,
            );
            nodes.push(DrawnNode { id: stmt.id, rect });
            rect.bottom()
        }
        StmtKind::Assign { .. } => {
            let rect = Rect::from_center_size(
                Pos2::new(spine_x, top_y + cfg.node_h * 0.5),
                Vec2::new(w, cfg.node_h),
            );
            draw_styled_rect(painter, rect, 0.0, fill, stroke, style);
            painter.text(
                rect.center(),
                Align2::CENTER_CENTER,
                &label,
                cfg.font(),
                text_col,
            );
            nodes.push(DrawnNode { id: stmt.id, rect });
            rect.bottom()
        }
        StmtKind::Input { .. }
        | StmtKind::Output { .. }
        | StmtKind::Read { .. }
        | StmtKind::Write { .. } => {
            let is_file_io = matches!(stmt.kind, StmtKind::Read { .. } | StmtKind::Write { .. });
            let skew = 14.0 * cfg.zoom;
            let rect = Rect::from_center_size(
                Pos2::new(spine_x, top_y + cfg.node_h * 0.5),
                Vec2::new(w + skew * 2.0, cfg.node_h),
            );
            let pts = vec![
                Pos2::new(rect.left() + skew, rect.top()),
                Pos2::new(rect.right(), rect.top()),
                Pos2::new(rect.right() - skew, rect.bottom()),
                Pos2::new(rect.left(), rect.bottom()),
            ];
            draw_styled_polygon(painter, &pts, rect.center(), fill, stroke, style);
            if is_file_io {
                let off = 7.0 * cfg.zoom;
                painter.line_segment(
                    [
                        Pos2::new(rect.left() + skew + off, rect.top()),
                        Pos2::new(rect.left() + off, rect.bottom()),
                    ],
                    Stroke::new(1.1 * cfg.zoom, border_col),
                );
            }
            painter.text(
                rect.center(),
                Align2::CENTER_CENTER,
                &label,
                cfg.font(),
                text_col,
            );
            nodes.push(DrawnNode { id: stmt.id, rect });
            rect.bottom()
        }
        StmtKind::Open { .. } | StmtKind::Close => {
            let dog = 9.0 * cfg.zoom;
            let rect = Rect::from_center_size(
                Pos2::new(spine_x, top_y + cfg.node_h * 0.5),
                Vec2::new(w + 16.0 * cfg.zoom, cfg.node_h),
            );
            let pts = vec![
                rect.left_top(),
                Pos2::new(rect.right() - dog, rect.top()),
                Pos2::new(rect.right(), rect.top() + dog),
                rect.right_bottom(),
                rect.left_bottom(),
            ];
            draw_styled_polygon(painter, &pts, rect.center(), fill, stroke, style);
            painter.line_segment(
                [
                    Pos2::new(rect.right() - dog, rect.top()),
                    Pos2::new(rect.right() - dog, rect.top() + dog),
                ],
                Stroke::new(1.1 * cfg.zoom, border_col),
            );
            painter.line_segment(
                [
                    Pos2::new(rect.right() - dog, rect.top() + dog),
                    Pos2::new(rect.right(), rect.top() + dog),
                ],
                Stroke::new(1.1 * cfg.zoom, border_col),
            );
            painter.text(
                rect.center(),
                Align2::CENTER_CENTER,
                &label,
                cfg.font(),
                text_col,
            );
            nodes.push(DrawnNode { id: stmt.id, rect });
            rect.bottom()
        }
        StmtKind::Call { .. }
        | StmtKind::TurtleForward { .. }
        | StmtKind::TurtleTurn { .. }
        | StmtKind::TurtleHome => {
            let rect = Rect::from_center_size(
                Pos2::new(spine_x, top_y + cfg.node_h * 0.5),
                Vec2::new(w + 16.0 * cfg.zoom, cfg.node_h),
            );
            draw_styled_rect(painter, rect, 0.0, fill, stroke, style);
            let inset = 8.0 * cfg.zoom;
            painter.line_segment(
                [
                    Pos2::new(rect.left() + inset, rect.top()),
                    Pos2::new(rect.left() + inset, rect.bottom()),
                ],
                Stroke::new(1.2 * cfg.zoom, border_col),
            );
            painter.line_segment(
                [
                    Pos2::new(rect.right() - inset, rect.top()),
                    Pos2::new(rect.right() - inset, rect.bottom()),
                ],
                Stroke::new(1.2 * cfg.zoom, border_col),
            );
            painter.text(
                rect.center(),
                Align2::CENTER_CENTER,
                &label,
                cfg.font(),
                text_col,
            );
            nodes.push(DrawnNode { id: stmt.id, rect });
            rect.bottom()
        }
        StmtKind::Comment { .. } => {
            let rect = Rect::from_center_size(
                Pos2::new(spine_x, top_y + cfg.node_h * 0.5),
                Vec2::new(w, cfg.node_h),
            );
            draw_styled_rect(painter, rect, 4.0 * cfg.zoom, fill, stroke, style);
            painter.text(
                rect.center(),
                Align2::CENTER_CENTER,
                format!("// {label}"),
                cfg.font(),
                text_col,
            );
            nodes.push(DrawnNode { id: stmt.id, rect });
            rect.bottom()
        }
        StmtKind::Breakpoint { .. } => {
            let bw = w.max(84.0 * cfg.zoom);
            let bh = cfg.node_h * 0.88;
            let rect =
                Rect::from_center_size(Pos2::new(spine_x, top_y + bh * 0.5), Vec2::new(bw, bh));
            let c = 10.0 * cfg.zoom;
            let pts = vec![
                Pos2::new(rect.left() + c, rect.top()),
                Pos2::new(rect.right() - c, rect.top()),
                Pos2::new(rect.right(), rect.top() + c),
                Pos2::new(rect.right(), rect.bottom() - c),
                Pos2::new(rect.right() - c, rect.bottom()),
                Pos2::new(rect.left() + c, rect.bottom()),
                Pos2::new(rect.left(), rect.bottom() - c),
                Pos2::new(rect.left(), rect.top() + c),
            ];
            draw_styled_polygon(painter, &pts, rect.center(), fill, stroke, style);
            painter.text(
                rect.center(),
                Align2::CENTER_CENTER,
                &label,
                cfg.font(),
                text_col,
            );
            nodes.push(DrawnNode { id: stmt.id, rect });
            rect.bottom()
        }
        StmtKind::If {
            true_branch,
            false_branch,
            ..
        } => {
            let dw = (w * 0.65).max(74.0 * cfg.zoom);
            let dh = (cfg.node_h * 1.48).max(58.0 * cfg.zoom);
            let center = Pos2::new(spine_x, top_y + dh * 0.5);
            let pts = vec![
                Pos2::new(center.x, center.y - dh * 0.5),
                Pos2::new(center.x + dw, center.y),
                Pos2::new(center.x, center.y + dh * 0.5),
                Pos2::new(center.x - dw, center.y),
            ];
            draw_styled_polygon(painter, &pts, center, fill, stroke, style);
            painter.text(center, Align2::CENTER_CENTER, &label, cfg.font(), text_col);
            let d_rect = Rect::from_center_size(center, Vec2::new(dw * 2.0, dh));
            nodes.push(DrawnNode {
                id: stmt.id,
                rect: d_rect,
            });

            let hidden_count = count_children(stmt);
            let is_collapsed = is_stmt_collapsed(stmt, collapsed_blocks);
            if collapsed_blocks.is_some() && hidden_count > 0 {
                draw_collapse_toggle_pill(
                    painter,
                    stmt.id,
                    d_rect,
                    is_collapsed,
                    hidden_count,
                    fill,
                    border_col,
                    cfg,
                    palette,
                    collapse_toggles,
                );
            }
            if is_collapsed {
                return draw_collapsed_stub(
                    painter,
                    stmt.id,
                    spine_x,
                    top_y + dh,
                    hidden_count,
                    fill,
                    border_col,
                    cfg,
                    palette,
                    collapse_toggles,
                );
            }

            let fm = measure_list_with_collapsed(false_branch, cfg, collapsed_blocks);
            let tm = measure_list_with_collapsed(true_branch, cfg, collapsed_blocks);
            let min_off = dw + cfg.branch_gap + 28.0 * cfg.zoom;
            let fx = spine_x - (dw + cfg.branch_gap + fm.right).max(min_off);
            let tx = spine_x + (dw + cfg.branch_gap + tm.left).max(min_off);
            let branch_start_y = top_y + dh + 16.0 * cfg.zoom;

            // Connettori dal rombo ai due rami (Falso a sinistra, Vero a destra)
            let line_stroke = Stroke::new(1.6 * cfg.zoom, palette.line);
            painter.line_segment(
                [Pos2::new(center.x - dw, center.y), Pos2::new(fx, center.y)],
                line_stroke,
            );
            painter.line_segment(
                [Pos2::new(fx, center.y), Pos2::new(fx, branch_start_y)],
                line_stroke,
            );
            painter.text(
                Pos2::new(center.x - dw - 8.0 * cfg.zoom, center.y - 10.0 * cfg.zoom),
                Align2::RIGHT_CENTER,
                "Falso",
                cfg.small_font(),
                palette.page_text,
            );

            painter.line_segment(
                [Pos2::new(center.x + dw, center.y), Pos2::new(tx, center.y)],
                line_stroke,
            );
            painter.line_segment(
                [Pos2::new(tx, center.y), Pos2::new(tx, branch_start_y)],
                line_stroke,
            );
            painter.text(
                Pos2::new(center.x + dw + 8.0 * cfg.zoom, center.y - 10.0 * cfg.zoom),
                Align2::LEFT_CENTER,
                "Vero",
                cfg.small_font(),
                palette.page_text,
            );

            let f_end = draw_list(
                painter,
                false_branch,
                Some((stmt.id, 1)),
                fx,
                branch_start_y,
                cfg,
                palette,
                selected_id,
                executing_id,
                error_id,
                collapsed_blocks,
                slots,
                nodes,
                collapse_toggles,
            );
            let t_end = draw_list(
                painter,
                true_branch,
                Some((stmt.id, 0)),
                tx,
                branch_start_y,
                cfg,
                palette,
                selected_id,
                executing_id,
                error_id,
                collapsed_blocks,
                slots,
                nodes,
                collapse_toggles,
            );

            let join_y = f_end.max(t_end) + 18.0 * cfg.zoom;
            // Linee di chiusura verso il nodo circolare
            painter.line_segment([Pos2::new(fx, f_end), Pos2::new(fx, join_y)], line_stroke);
            painter.line_segment(
                [
                    Pos2::new(fx, join_y),
                    Pos2::new(spine_x - cfg.junction_r, join_y),
                ],
                line_stroke,
            );
            draw_arrowhead(
                painter,
                Pos2::new(spine_x - cfg.junction_r, join_y),
                Vec2::new(1.0, 0.0),
                palette.line,
                cfg.zoom,
            );

            painter.line_segment([Pos2::new(tx, t_end), Pos2::new(tx, join_y)], line_stroke);
            painter.line_segment(
                [
                    Pos2::new(tx, join_y),
                    Pos2::new(spine_x + cfg.junction_r, join_y),
                ],
                line_stroke,
            );
            draw_arrowhead(
                painter,
                Pos2::new(spine_x + cfg.junction_r, join_y),
                Vec2::new(-1.0, 0.0),
                palette.line,
                cfg.zoom,
            );

            // Cerchio di giunzione (colore If come in Flowgorithm)
            painter.circle_filled(Pos2::new(spine_x, join_y), cfg.junction_r, palette.decision);
            painter.circle_stroke(
                Pos2::new(spine_x, join_y),
                cfg.junction_r,
                Stroke::new(1.4 * cfg.zoom, palette.decision_border),
            );
            join_y + cfg.junction_r
        }
        StmtKind::While { body, .. } | StmtKind::For { body, .. } => {
            let is_for = matches!(stmt.kind, StmtKind::For { .. });
            let hw = (w * 0.56).max(72.0 * cfg.zoom);
            let hh = cfg.node_h;
            let center = Pos2::new(spine_x, top_y + hh * 0.5);
            draw_hexagon(painter, center, hw, hh, fill, stroke, style);
            painter.text(center, Align2::CENTER_CENTER, &label, cfg.font(), text_col);
            let h_rect = Rect::from_center_size(center, Vec2::new(hw * 2.0, hh));
            nodes.push(DrawnNode {
                id: stmt.id,
                rect: h_rect,
            });

            let hidden_count = count_children(stmt);
            let is_collapsed = is_stmt_collapsed(stmt, collapsed_blocks);
            if collapsed_blocks.is_some() && hidden_count > 0 {
                draw_collapse_toggle_pill(
                    painter,
                    stmt.id,
                    h_rect,
                    is_collapsed,
                    hidden_count,
                    fill,
                    border_col,
                    cfg,
                    palette,
                    collapse_toggles,
                );
            }
            if is_collapsed {
                return draw_collapsed_stub(
                    painter,
                    stmt.id,
                    spine_x,
                    top_y + hh,
                    hidden_count,
                    fill,
                    border_col,
                    cfg,
                    palette,
                    collapse_toggles,
                );
            }

            let bm = measure_list_with_collapsed(body, cfg, collapsed_blocks);
            let body_x = spine_x + (hw + cfg.branch_gap + bm.left).max(hw + 52.0 * cfg.zoom);
            let body_start_y = top_y + hh + 12.0 * cfg.zoom;
            let line_stroke = Stroke::new(1.6 * cfg.zoom, palette.line);

            // Ramo Ripeti/Vero a destra
            painter.line_segment(
                [
                    Pos2::new(center.x + hw, center.y),
                    Pos2::new(body_x, center.y),
                ],
                line_stroke,
            );
            painter.line_segment(
                [Pos2::new(body_x, center.y), Pos2::new(body_x, body_start_y)],
                line_stroke,
            );
            painter.text(
                Pos2::new(center.x + hw + 8.0 * cfg.zoom, center.y - 10.0 * cfg.zoom),
                Align2::LEFT_CENTER,
                if is_for { "Ripeti" } else { "Vero" },
                cfg.small_font(),
                palette.page_text,
            );

            let body_end = draw_list(
                painter,
                body,
                Some((stmt.id, 0)),
                body_x,
                body_start_y,
                cfg,
                palette,
                selected_id,
                executing_id,
                error_id,
                collapsed_blocks,
                slots,
                nodes,
                collapse_toggles,
            );

            // Freccia di ritorno in su verso la base destra dell'esagono
            let return_y = body_end + 10.0 * cfg.zoom;
            let return_x = spine_x + 16.0 * cfg.zoom;
            painter.line_segment(
                [Pos2::new(body_x, body_end), Pos2::new(body_x, return_y)],
                line_stroke,
            );
            painter.line_segment(
                [Pos2::new(body_x, return_y), Pos2::new(return_x, return_y)],
                line_stroke,
            );
            let hex_bottom_y = center.y + hh * 0.5;
            painter.line_segment(
                [
                    Pos2::new(return_x, return_y),
                    Pos2::new(return_x, hex_bottom_y),
                ],
                line_stroke,
            );
            draw_arrowhead(
                painter,
                Pos2::new(return_x, hex_bottom_y),
                Vec2::new(0.0, -1.0),
                palette.line,
                cfg.zoom,
            );

            // Ramo di uscita dritto in basso (Termina / Falso)
            let exit_y = return_y + 12.0 * cfg.zoom;
            painter.line_segment(
                [Pos2::new(spine_x, hex_bottom_y), Pos2::new(spine_x, exit_y)],
                line_stroke,
            );
            painter.text(
                Pos2::new(spine_x - 8.0 * cfg.zoom, hex_bottom_y + 12.0 * cfg.zoom),
                Align2::RIGHT_CENTER,
                if is_for { "Termina" } else { "Falso" },
                cfg.small_font(),
                palette.page_text,
            );
            exit_y
        }
        StmtKind::Do { body, .. } => {
            let hw = (w * 0.56).max(72.0 * cfg.zoom);
            let hh = cfg.node_h;
            let hidden_count = count_children(stmt);
            let is_collapsed = is_stmt_collapsed(stmt, collapsed_blocks);
            if is_collapsed {
                let center = Pos2::new(spine_x, top_y + hh * 0.5);
                draw_hexagon(painter, center, hw, hh, fill, stroke, style);
                painter.text(center, Align2::CENTER_CENTER, &label, cfg.font(), text_col);
                let h_rect = Rect::from_center_size(center, Vec2::new(hw * 2.0, hh));
                nodes.push(DrawnNode {
                    id: stmt.id,
                    rect: h_rect,
                });
                if collapsed_blocks.is_some() && hidden_count > 0 {
                    draw_collapse_toggle_pill(
                        painter,
                        stmt.id,
                        h_rect,
                        true,
                        hidden_count,
                        fill,
                        border_col,
                        cfg,
                        palette,
                        collapse_toggles,
                    );
                }
                return draw_collapsed_stub(
                    painter,
                    stmt.id,
                    spine_x,
                    top_y + hh,
                    hidden_count,
                    fill,
                    border_col,
                    cfg,
                    palette,
                    collapse_toggles,
                );
            }

            let line_stroke = Stroke::new(1.6 * cfg.zoom, palette.line);

            // Giunzione circolare superiore
            let j_center = Pos2::new(spine_x, top_y + cfg.junction_r);
            painter.circle_filled(j_center, cfg.junction_r, palette.loop_fill);
            painter.circle_stroke(
                j_center,
                cfg.junction_r,
                Stroke::new(1.4 * cfg.zoom, palette.loop_border),
            );

            let bm = measure_list_with_collapsed(body, cfg, collapsed_blocks);
            let body_x = spine_x + (hw + cfg.branch_gap + bm.left).max(hw + 52.0 * cfg.zoom);
            let body_start_y = j_center.y + cfg.junction_r + 12.0 * cfg.zoom;

            // Da giunzione -> corpo a destra -> esagono in basso
            painter.line_segment(
                [
                    Pos2::new(j_center.x + cfg.junction_r, j_center.y),
                    Pos2::new(body_x, j_center.y),
                ],
                line_stroke,
            );
            painter.line_segment(
                [
                    Pos2::new(body_x, j_center.y),
                    Pos2::new(body_x, body_start_y),
                ],
                line_stroke,
            );

            let body_end = draw_list(
                painter,
                body,
                Some((stmt.id, 0)),
                body_x,
                body_start_y,
                cfg,
                palette,
                selected_id,
                executing_id,
                error_id,
                collapsed_blocks,
                slots,
                nodes,
                collapse_toggles,
            );

            let hex_center = Pos2::new(spine_x, body_end + 16.0 * cfg.zoom + hh * 0.5);
            painter.line_segment(
                [Pos2::new(body_x, body_end), Pos2::new(body_x, hex_center.y)],
                line_stroke,
            );
            painter.line_segment(
                [
                    Pos2::new(body_x, hex_center.y),
                    Pos2::new(hex_center.x + hw, hex_center.y),
                ],
                line_stroke,
            );
            draw_arrowhead(
                painter,
                Pos2::new(hex_center.x + hw, hex_center.y),
                Vec2::new(-1.0, 0.0),
                palette.line,
                cfg.zoom,
            );

            draw_hexagon(painter, hex_center, hw, hh, fill, stroke, style);
            painter.text(
                hex_center,
                Align2::CENTER_CENTER,
                &label,
                cfg.font(),
                text_col,
            );
            let h_rect = Rect::from_center_size(hex_center, Vec2::new(hw * 2.0, hh));
            nodes.push(DrawnNode {
                id: stmt.id,
                rect: h_rect,
            });
            if collapsed_blocks.is_some() && hidden_count > 0 {
                draw_collapse_toggle_pill(
                    painter,
                    stmt.id,
                    h_rect,
                    false,
                    hidden_count,
                    fill,
                    border_col,
                    cfg,
                    palette,
                    collapse_toggles,
                );
            }

            // Freccia Vero che torna su dalla sinistra dell'esagono alla giunzione
            let back_x = spine_x - hw - 18.0 * cfg.zoom;
            painter.line_segment(
                [
                    Pos2::new(hex_center.x - hw, hex_center.y),
                    Pos2::new(back_x, hex_center.y),
                ],
                line_stroke,
            );
            painter.line_segment(
                [
                    Pos2::new(back_x, hex_center.y),
                    Pos2::new(back_x, j_center.y),
                ],
                line_stroke,
            );
            painter.line_segment(
                [
                    Pos2::new(back_x, j_center.y),
                    Pos2::new(j_center.x - cfg.junction_r, j_center.y),
                ],
                line_stroke,
            );
            draw_arrowhead(
                painter,
                Pos2::new(j_center.x - cfg.junction_r, j_center.y),
                Vec2::new(1.0, 0.0),
                palette.line,
                cfg.zoom,
            );
            painter.text(
                Pos2::new(
                    hex_center.x - hw - 6.0 * cfg.zoom,
                    hex_center.y - 10.0 * cfg.zoom,
                ),
                Align2::RIGHT_CENTER,
                "Vero",
                cfg.small_font(),
                palette.page_text,
            );
            painter.text(
                Pos2::new(
                    spine_x + 8.0 * cfg.zoom,
                    hex_center.y + hh * 0.5 + 10.0 * cfg.zoom,
                ),
                Align2::LEFT_CENTER,
                "Falso",
                cfg.small_font(),
                palette.page_text,
            );
            hex_center.y + hh * 0.5
        }
    }
}

pub fn stmt_colors(stmt: &Statement, p: &Palette) -> (Color32, Color32, Color32) {
    if stmt.is_incomplete() {
        return (p.incomplete_fill, p.incomplete_border, p.incomplete_text);
    }
    match &stmt.kind {
        StmtKind::Declare { .. } => (p.declare, p.declare_border, p.declare_text),
        StmtKind::Assign { .. } => (p.assign, p.assign_border, p.assign_text),
        StmtKind::Input { .. }
        | StmtKind::Read { .. }
        | StmtKind::Open {
            mode: FileMode::Read,
            ..
        } => (p.input, p.input_border, p.input_text),
        StmtKind::Output { .. }
        | StmtKind::Write { .. }
        | StmtKind::Open {
            mode: FileMode::Write,
            ..
        } => (p.output, p.output_border, p.output_text),
        StmtKind::If { .. } => (p.decision, p.decision_border, p.decision_text),
        StmtKind::While { .. } | StmtKind::Do { .. } | StmtKind::For { .. } => {
            (p.loop_fill, p.loop_border, p.loop_text)
        }
        StmtKind::Call { .. }
        | StmtKind::TurtleForward { .. }
        | StmtKind::TurtleTurn { .. }
        | StmtKind::TurtleHome
        | StmtKind::Close => (p.call_fill, p.call_border, p.call_text),
        StmtKind::Comment { .. } => (p.comment_fill, p.comment_border, p.comment_text),
        StmtKind::Breakpoint { .. } => (p.breakpoint_fill, p.breakpoint_border, p.breakpoint_text),
    }
}

fn with_opacity(c: Color32, opacity: f32) -> Color32 {
    let a = ((c.a() as f32) * opacity.clamp(0.0, 1.0)).round() as u8;
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}

fn sample_gradient(stops: &[Color32], t: f32) -> Color32 {
    if stops.is_empty() {
        return Color32::TRANSPARENT;
    }
    if stops.len() == 1 {
        return stops[0];
    }
    let t = t.clamp(0.0, 1.0);
    let segments = (stops.len() - 1) as f32;
    let scaled = t * segments;
    let idx = (scaled.floor() as usize).min(stops.len() - 2);
    let local_t = scaled - idx as f32;
    mix_color(stops[idx], stops[idx + 1], local_t)
}

fn rounded_rect_polygon(rect: Rect, rounding: f32) -> Vec<Pos2> {
    let r = rounding
        .min(rect.width() * 0.5)
        .min(rect.height() * 0.5)
        .max(0.0);
    if r <= 0.5 {
        return vec![
            rect.left_top(),
            rect.right_top(),
            rect.right_bottom(),
            rect.left_bottom(),
        ];
    }
    let steps = 8usize;
    let corners = [
        (
            Pos2::new(rect.right() - r, rect.top() + r),
            -std::f32::consts::FRAC_PI_2,
            0.0_f32,
        ),
        (
            Pos2::new(rect.right() - r, rect.bottom() - r),
            0.0_f32,
            std::f32::consts::FRAC_PI_2,
        ),
        (
            Pos2::new(rect.left() + r, rect.bottom() - r),
            std::f32::consts::FRAC_PI_2,
            std::f32::consts::PI,
        ),
        (
            Pos2::new(rect.left() + r, rect.top() + r),
            std::f32::consts::PI,
            std::f32::consts::TAU - std::f32::consts::FRAC_PI_2,
        ),
    ];
    let mut pts = Vec::with_capacity(corners.len() * (steps + 1));
    for (center, start_a, end_a) in corners {
        for i in 0..=steps {
            let a = start_a + (end_a - start_a) * (i as f32 / steps as f32);
            pts.push(Pos2::new(center.x + r * a.cos(), center.y + r * a.sin()));
        }
    }
    pts
}

fn draw_styled_polygon(
    painter: &egui::Painter,
    pts: &[Pos2],
    center: Pos2,
    base_fill: Color32,
    stroke: Stroke,
    style: &BlockStyle,
) {
    let opacity = style.opacity.clamp(0.0, 1.0);
    if style.gradient_enabled && !style.extra_colors.is_empty() {
        let mut stops = Vec::with_capacity(1 + style.extra_colors.len());
        stops.push(base_fill);
        stops.extend_from_slice(&style.extra_colors);

        let rad = style.angle_deg.to_radians();
        let dir = Vec2::new(rad.cos(), rad.sin());
        let mut min_proj = f32::INFINITY;
        let mut max_proj = f32::NEG_INFINITY;
        for &pt in pts {
            let proj = (pt - center).dot(dir);
            min_proj = min_proj.min(proj);
            max_proj = max_proj.max(proj);
        }
        let span = (max_proj - min_proj).max(1e-4);
        let color_at = |pt: Pos2| -> Color32 {
            let t = ((pt - center).dot(dir) - min_proj) / span;
            with_opacity(sample_gradient(&stops, t), opacity)
        };

        let mut mesh = Mesh::default();
        mesh.colored_vertex(center, color_at(center));
        for &pt in pts {
            mesh.colored_vertex(pt, color_at(pt));
        }
        let n = pts.len() as u32;
        for i in 0..n {
            let next = (i + 1) % n;
            mesh.add_triangle(0, 1 + i, 1 + next);
        }
        painter.add(Shape::mesh(mesh));
        painter.add(Shape::closed_line(pts.to_vec(), stroke));
    } else {
        painter.add(Shape::convex_polygon(
            pts.to_vec(),
            with_opacity(base_fill, opacity),
            stroke,
        ));
    }
}

fn draw_styled_rect(
    painter: &egui::Painter,
    rect: Rect,
    rounding: f32,
    base_fill: Color32,
    stroke: Stroke,
    style: &BlockStyle,
) {
    let opacity = style.opacity.clamp(0.0, 1.0);
    if style.gradient_enabled && !style.extra_colors.is_empty() {
        let pts = rounded_rect_polygon(rect, rounding);
        draw_styled_polygon(painter, &pts, rect.center(), base_fill, stroke, style);
    } else {
        painter.rect_filled(rect, rounding, with_opacity(base_fill, opacity));
        painter.rect_stroke(rect, rounding, stroke, egui::StrokeKind::Inside);
    }
}

fn stmt_style<'a>(stmt: &Statement, palette: &'a Palette) -> &'a BlockStyle {
    static DEFAULT_STYLE: OnceLock<BlockStyle> = OnceLock::new();
    match &stmt.kind {
        StmtKind::Declare { .. } => &palette.style_declare,
        StmtKind::Assign { .. } => &palette.style_assign,
        StmtKind::Input { .. }
        | StmtKind::Read { .. }
        | StmtKind::Open {
            mode: FileMode::Read,
            ..
        } => &palette.style_input,
        StmtKind::Output { .. }
        | StmtKind::Write { .. }
        | StmtKind::Open {
            mode: FileMode::Write,
            ..
        } => &palette.style_output,
        StmtKind::If { .. } => &palette.style_decision,
        StmtKind::While { .. } | StmtKind::For { .. } | StmtKind::Do { .. } => &palette.style_loop,
        StmtKind::Call { .. }
        | StmtKind::TurtleForward { .. }
        | StmtKind::TurtleTurn { .. }
        | StmtKind::TurtleHome
        | StmtKind::Close => &palette.style_call,
        StmtKind::Comment { .. } => &palette.style_comment,
        StmtKind::Breakpoint { .. } => DEFAULT_STYLE.get_or_init(BlockStyle::default),
    }
}

fn draw_terminator(
    painter: &egui::Painter,
    rect: Rect,
    text: &str,
    palette: &Palette,
    cfg: &LayoutConfig,
    is_end: bool,
) {
    let (fill, border, text_col, style) = if is_end {
        (
            palette.end_fill,
            palette.end_border,
            palette.end_text,
            &palette.style_end,
        )
    } else {
        (
            palette.terminator,
            palette.terminator_border,
            palette.terminator_text,
            &palette.style_start,
        )
    };
    let rounding = (rect.height() * 0.5).min(24.0 * cfg.zoom);
    let stroke = Stroke::new(1.5 * cfg.zoom, with_opacity(border, style.opacity));
    draw_styled_rect(painter, rect, rounding, fill, stroke, style);
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        text,
        cfg.font(),
        with_opacity(text_col, style.opacity),
    );
}

fn draw_hexagon(
    painter: &egui::Painter,
    center: Pos2,
    hw: f32,
    hh: f32,
    fill: Color32,
    stroke: Stroke,
    style: &BlockStyle,
) {
    let tip = (hh * 0.45).min(hw * 0.35);
    let pts = vec![
        Pos2::new(center.x - hw + tip, center.y - hh * 0.5),
        Pos2::new(center.x + hw - tip, center.y - hh * 0.5),
        Pos2::new(center.x + hw, center.y),
        Pos2::new(center.x + hw - tip, center.y + hh * 0.5),
        Pos2::new(center.x - hw + tip, center.y + hh * 0.5),
        Pos2::new(center.x - hw, center.y),
    ];
    draw_styled_polygon(painter, &pts, center, fill, stroke, style);
}

fn draw_arrow_line(
    painter: &egui::Painter,
    p1: Pos2,
    p2: Pos2,
    color: Color32,
    zoom: f32,
    with_head: bool,
) {
    painter.line_segment([p1, p2], Stroke::new(1.6 * zoom, color));
    if with_head {
        let dir = (p2 - p1).normalized();
        if dir.length_sq() > 0.0 {
            draw_arrowhead(painter, p2, dir, color, zoom);
        }
    }
}

fn draw_arrowhead(painter: &egui::Painter, tip: Pos2, dir: Vec2, color: Color32, zoom: f32) {
    let side = Vec2::new(-dir.y, dir.x);
    let len = 8.0 * zoom;
    let half_w = 4.2 * zoom;
    painter.add(Shape::convex_polygon(
        vec![
            tip,
            tip - dir * len + side * half_w,
            tip - dir * len - side * half_w,
        ],
        color,
        Stroke::NONE,
    ));
}

fn dist_to_segment(p: Pos2, a: Pos2, b: Pos2) -> f32 {
    let ab = b - a;
    let len_sq = ab.length_sq();
    if len_sq < 1e-6 {
        return p.distance(a);
    }
    let t = ((p - a).dot(ab) / len_sq).clamp(0.0, 1.0);
    p.distance(a + ab * t)
}

/// Disegna un'anteprima in miniatura di una sagoma Flowgorithm (per popup di inserimento e modali proprietà).
pub fn draw_mini_shape(
    ui: &mut egui::Ui,
    kind_tag: &str,
    label: &str,
    size: Vec2,
    palette: &Palette,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
    let painter = ui.painter();
    let hovered = resp.hovered();
    let (fill, border, text_col) = match kind_tag {
        "declare" => (
            palette.declare,
            palette.declare_border,
            palette.declare_text,
        ),
        "assign" => (palette.assign, palette.assign_border, palette.assign_text),
        "input" | "file_read" | "file_open" => {
            (palette.input, palette.input_border, palette.input_text)
        }
        "output" | "file_write" => (palette.output, palette.output_border, palette.output_text),
        "if" => (
            palette.decision,
            palette.decision_border,
            palette.decision_text,
        ),
        "while" | "for" | "do" => (palette.loop_fill, palette.loop_border, palette.loop_text),
        "call" | "turtle_fwd" | "turtle_turn" | "turtle_home" | "file_close" => {
            (palette.call_fill, palette.call_border, palette.call_text)
        }
        "comment" => (
            palette.comment_fill,
            palette.comment_border,
            palette.comment_text,
        ),
        "breakpoint" => (
            palette.breakpoint_fill,
            palette.breakpoint_border,
            palette.breakpoint_text,
        ),
        _ => (
            palette.terminator,
            palette.terminator_border,
            palette.terminator_text,
        ),
    };

    if hovered {
        painter.rect_filled(
            rect.expand(3.0),
            4.0,
            Color32::from_rgba_unmultiplied(51, 153, 255, 45),
        );
        painter.rect_stroke(
            rect.expand(3.0),
            4.0,
            Stroke::new(1.5_f32, palette.selected),
            egui::StrokeKind::Inside,
        );
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    let stroke = Stroke::new(1.3_f32, border);
    let r = rect.shrink(2.0);
    match kind_tag {
        "input" | "output" | "file_read" | "file_write" => {
            let s = 10.0;
            let pts = vec![
                Pos2::new(r.left() + s, r.top()),
                Pos2::new(r.right(), r.top()),
                Pos2::new(r.right() - s, r.bottom()),
                Pos2::new(r.left(), r.bottom()),
            ];
            painter.add(Shape::convex_polygon(pts, fill, stroke));
            if kind_tag == "file_read" || kind_tag == "file_write" {
                painter.line_segment(
                    [
                        Pos2::new(r.left() + s + 5.0, r.top()),
                        Pos2::new(r.left() + 5.0, r.bottom()),
                    ],
                    Stroke::new(1.0_f32, border),
                );
            }
        }
        "file_open" | "file_close" => {
            let dog = 7.0;
            let pts = vec![
                r.left_top(),
                Pos2::new(r.right() - dog, r.top()),
                Pos2::new(r.right(), r.top() + dog),
                r.right_bottom(),
                r.left_bottom(),
            ];
            painter.add(Shape::convex_polygon(pts, fill, stroke));
            painter.line_segment(
                [
                    Pos2::new(r.right() - dog, r.top()),
                    Pos2::new(r.right() - dog, r.top() + dog),
                ],
                Stroke::new(1.0_f32, border),
            );
            painter.line_segment(
                [
                    Pos2::new(r.right() - dog, r.top() + dog),
                    Pos2::new(r.right(), r.top() + dog),
                ],
                Stroke::new(1.0_f32, border),
            );
        }
        "if" => {
            let c = r.center();
            let pts = vec![
                Pos2::new(c.x, r.top()),
                Pos2::new(r.right(), c.y),
                Pos2::new(c.x, r.bottom()),
                Pos2::new(r.left(), c.y),
            ];
            painter.add(Shape::convex_polygon(pts, fill, stroke));
        }
        "while" | "for" | "do" => {
            draw_hexagon(
                painter,
                r.center(),
                r.width() * 0.5,
                r.height(),
                fill,
                stroke,
                &palette.style_loop,
            );
        }
        "declare" => {
            painter.rect_filled(r, 0.0, fill);
            painter.rect_stroke(r, 0.0, stroke, egui::StrokeKind::Inside);
            painter.line_segment(
                [
                    Pos2::new(r.left() + 6.0, r.top()),
                    Pos2::new(r.left() + 6.0, r.bottom()),
                ],
                Stroke::new(1.0_f32, border),
            );
            painter.line_segment(
                [
                    Pos2::new(r.left(), r.top() + 5.0),
                    Pos2::new(r.right(), r.top() + 5.0),
                ],
                Stroke::new(1.0_f32, border),
            );
        }
        "call" | "turtle_fwd" | "turtle_turn" | "turtle_home" => {
            painter.rect_filled(r, 0.0, fill);
            painter.rect_stroke(r, 0.0, stroke, egui::StrokeKind::Inside);
            painter.line_segment(
                [
                    Pos2::new(r.left() + 6.0, r.top()),
                    Pos2::new(r.left() + 6.0, r.bottom()),
                ],
                Stroke::new(1.0_f32, border),
            );
            painter.line_segment(
                [
                    Pos2::new(r.right() - 6.0, r.top()),
                    Pos2::new(r.right() - 6.0, r.bottom()),
                ],
                Stroke::new(1.0_f32, border),
            );
        }
        "breakpoint" => {
            let c = 7.0;
            let pts = vec![
                Pos2::new(r.left() + c, r.top()),
                Pos2::new(r.right() - c, r.top()),
                Pos2::new(r.right(), r.top() + c),
                Pos2::new(r.right(), r.bottom() - c),
                Pos2::new(r.right() - c, r.bottom()),
                Pos2::new(r.left() + c, r.bottom()),
                Pos2::new(r.left(), r.bottom() - c),
                Pos2::new(r.left(), r.top() + c),
            ];
            painter.add(Shape::convex_polygon(pts, fill, stroke));
        }
        _ => {
            painter.rect_filled(r, 2.0, fill);
            painter.rect_stroke(r, 2.0, stroke, egui::StrokeKind::Inside);
        }
    }

    painter.text(
        r.center(),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(11.5),
        text_col,
    );
    resp
}

// =============================================================================
// Minimappa interattiva per diagrammi estesi
// =============================================================================

#[allow(dead_code)]
#[derive(Clone, Debug)]
struct MiniRect {
    rect: Rect,
    color: Color32,
}

#[allow(dead_code)]
fn collect_minimap_list(
    stmts: &[Statement],
    spine_x: f32,
    top_y: f32,
    cfg: &LayoutConfig,
    palette: &Palette,
    rects: &mut Vec<MiniRect>,
    lines: &mut Vec<(Pos2, Pos2)>,
) -> f32 {
    if stmts.is_empty() {
        let p2 = top_y + cfg.v_gap;
        lines.push((Pos2::new(spine_x, top_y), Pos2::new(spine_x, p2)));
        return p2;
    }
    let mut y = top_y;
    for stmt in stmts {
        let next_y = y + cfg.v_gap;
        lines.push((Pos2::new(spine_x, y), Pos2::new(spine_x, next_y)));
        y = collect_minimap_stmt(stmt, spine_x, next_y, cfg, palette, rects, lines);
    }
    let end_y = y + cfg.v_gap;
    lines.push((Pos2::new(spine_x, y), Pos2::new(spine_x, end_y)));
    end_y
}

#[allow(dead_code)]
fn collect_minimap_stmt(
    stmt: &Statement,
    spine_x: f32,
    top_y: f32,
    cfg: &LayoutConfig,
    palette: &Palette,
    rects: &mut Vec<MiniRect>,
    lines: &mut Vec<(Pos2, Pos2)>,
) -> f32 {
    let label = clean_single_line(&stmt.display_text());
    let w = cfg.text_width(&label);
    let (fill, _, _) = stmt_colors(stmt, palette);
    match &stmt.kind {
        StmtKind::If {
            true_branch,
            false_branch,
            ..
        } => {
            let dw = (w * 0.65).max(74.0 * cfg.zoom);
            let dh = (cfg.node_h * 1.48).max(58.0 * cfg.zoom);
            let center = Pos2::new(spine_x, top_y + dh * 0.5);
            rects.push(MiniRect {
                rect: Rect::from_center_size(center, Vec2::new(dw * 2.0, dh)),
                color: fill,
            });
            let fm = measure_list(false_branch, cfg);
            let tm = measure_list(true_branch, cfg);
            let min_off = dw + cfg.branch_gap + 28.0 * cfg.zoom;
            let fx = spine_x - (dw + cfg.branch_gap + fm.right).max(min_off);
            let tx = spine_x + (dw + cfg.branch_gap + tm.left).max(min_off);
            let by = top_y + dh + 16.0 * cfg.zoom;
            lines.push((Pos2::new(center.x - dw, center.y), Pos2::new(fx, center.y)));
            lines.push((Pos2::new(fx, center.y), Pos2::new(fx, by)));
            lines.push((Pos2::new(center.x + dw, center.y), Pos2::new(tx, center.y)));
            lines.push((Pos2::new(tx, center.y), Pos2::new(tx, by)));
            let fe = collect_minimap_list(false_branch, fx, by, cfg, palette, rects, lines);
            let te = collect_minimap_list(true_branch, tx, by, cfg, palette, rects, lines);
            let jy = fe.max(te) + 18.0 * cfg.zoom;
            lines.push((Pos2::new(fx, fe), Pos2::new(fx, jy)));
            lines.push((Pos2::new(fx, jy), Pos2::new(spine_x, jy)));
            lines.push((Pos2::new(tx, te), Pos2::new(tx, jy)));
            lines.push((Pos2::new(tx, jy), Pos2::new(spine_x, jy)));
            jy + cfg.junction_r
        }
        StmtKind::While { body, .. } | StmtKind::For { body, .. } => {
            let hw = (w * 0.56).max(72.0 * cfg.zoom);
            let hh = cfg.node_h;
            let center = Pos2::new(spine_x, top_y + hh * 0.5);
            rects.push(MiniRect {
                rect: Rect::from_center_size(center, Vec2::new(hw * 2.0, hh)),
                color: fill,
            });
            let bm = measure_list(body, cfg);
            let bx = spine_x + (hw + cfg.branch_gap + bm.left).max(hw + 52.0 * cfg.zoom);
            let by = top_y + hh + 12.0 * cfg.zoom;
            lines.push((Pos2::new(center.x + hw, center.y), Pos2::new(bx, center.y)));
            lines.push((Pos2::new(bx, center.y), Pos2::new(bx, by)));
            let be = collect_minimap_list(body, bx, by, cfg, palette, rects, lines);
            let ry = be + 10.0 * cfg.zoom;
            let rx = spine_x + 16.0 * cfg.zoom;
            lines.push((Pos2::new(bx, be), Pos2::new(bx, ry)));
            lines.push((Pos2::new(bx, ry), Pos2::new(rx, ry)));
            lines.push((Pos2::new(rx, ry), Pos2::new(rx, top_y + hh)));
            let ey = ry + 12.0 * cfg.zoom;
            lines.push((Pos2::new(spine_x, top_y + hh), Pos2::new(spine_x, ey)));
            ey
        }
        StmtKind::Do { body, .. } => {
            let hw = (w * 0.56).max(72.0 * cfg.zoom);
            let hh = cfg.node_h;
            let jy = top_y + cfg.junction_r;
            let bm = measure_list(body, cfg);
            let bx = spine_x + (hw + cfg.branch_gap + bm.left).max(hw + 52.0 * cfg.zoom);
            let by = jy + cfg.junction_r + 12.0 * cfg.zoom;
            lines.push((Pos2::new(spine_x, jy), Pos2::new(bx, jy)));
            lines.push((Pos2::new(bx, jy), Pos2::new(bx, by)));
            let be = collect_minimap_list(body, bx, by, cfg, palette, rects, lines);
            let hex_center = Pos2::new(spine_x, be + 16.0 * cfg.zoom + hh * 0.5);
            lines.push((Pos2::new(bx, be), Pos2::new(bx, hex_center.y)));
            lines.push((
                Pos2::new(bx, hex_center.y),
                Pos2::new(hex_center.x + hw, hex_center.y),
            ));
            rects.push(MiniRect {
                rect: Rect::from_center_size(hex_center, Vec2::new(hw * 2.0, hh)),
                color: fill,
            });
            hex_center.y + hh * 0.5
        }
        StmtKind::Input { .. } | StmtKind::Output { .. } => {
            let rect = Rect::from_center_size(
                Pos2::new(spine_x, top_y + cfg.node_h * 0.5),
                Vec2::new(w + 28.0 * cfg.zoom, cfg.node_h),
            );
            rects.push(MiniRect { rect, color: fill });
            rect.bottom()
        }
        StmtKind::Breakpoint { .. } => {
            let bw = w.max(84.0 * cfg.zoom);
            let bh = cfg.node_h * 0.88;
            let rect =
                Rect::from_center_size(Pos2::new(spine_x, top_y + bh * 0.5), Vec2::new(bw, bh));
            rects.push(MiniRect { rect, color: fill });
            rect.bottom()
        }
        _ => {
            let rect = Rect::from_center_size(
                Pos2::new(spine_x, top_y + cfg.node_h * 0.5),
                Vec2::new(w, cfg.node_h),
            );
            rects.push(MiniRect { rect, color: fill });
            rect.bottom()
        }
    }
}

/// Converte un click/drag sulla minimappa nel corrispondente offset di scroll (clamped ai limiti del canvas).
#[allow(dead_code)]
pub fn minimap_scroll_for_point(
    click_pos: Pos2,
    map_origin: Pos2,
    scale: f32,
    viewport_size: Vec2,
    diagram_size: Vec2,
) -> Vec2 {
    let s = scale.max(1e-5);
    let target_center = (click_pos - map_origin) / s;
    let max_x = (diagram_size.x - viewport_size.x).max(0.0);
    let max_y = (diagram_size.y - viewport_size.y).max(0.0);
    Vec2::new(
        (target_center.x - viewport_size.x * 0.5).clamp(0.0, max_x),
        (target_center.y - viewport_size.y * 0.5).clamp(0.0, max_y),
    )
}

/// Disegna una minimappa interattiva in sovrimpressione per navigare diagrammi grandi.
/// Restituisce `Some(new_scroll_offset)` quando l'utente clicca o trascina sulla minimappa.
#[allow(clippy::too_many_arguments, dead_code)]
pub fn draw_minimap(
    ui: &mut egui::Ui,
    func: &Function,
    palette: &Palette,
    viewport_rect: egui::Rect,
    canvas_size: egui::Vec2,
    scroll_offset: egui::Vec2,
    zoom: f32,
) -> Option<egui::Vec2> {
    let avail = ui.available_size();
    let map_size = Vec2::new(avail.x.clamp(96.0, 180.0), avail.y.clamp(76.0, 140.0));
    let (map_rect, resp) = ui.allocate_exact_size(map_size, egui::Sense::click_and_drag());
    let painter = ui.painter_at(map_rect);

    painter.rect_filled(map_rect, 6.0, with_opacity(palette.page, 0.94));
    painter.rect_stroke(
        map_rect,
        6.0,
        Stroke::new(1.2_f32, palette.page_border),
        egui::StrokeKind::Inside,
    );

    let cfg = LayoutConfig::new(zoom);
    let body_metrics = measure_list(&func.body, &cfg);
    let margin = 56.0 * zoom;
    let total_left = body_metrics.left.max(cfg.term_w * 0.5) + margin;
    let total_right = body_metrics.right.max(cfg.term_w * 0.5) + margin;
    let natural_size = Vec2::new(
        total_left + total_right,
        cfg.term_h * 2.0 + body_metrics.height + margin * 2.0,
    );
    let diagram_size = Vec2::new(
        canvas_size.x.max(natural_size.x).max(1.0),
        canvas_size.y.max(natural_size.y).max(1.0),
    );

    let pad = 6.0;
    let inner_w = (map_rect.width() - pad * 2.0).max(1.0);
    let inner_h = (map_rect.height() - pad * 2.0).max(1.0);
    let scale = (inner_w / diagram_size.x).min(inner_h / diagram_size.y);
    let scaled_size = diagram_size * scale;
    let map_origin = Pos2::new(
        map_rect.left() + (map_rect.width() - scaled_size.x) * 0.5,
        map_rect.top() + (map_rect.height() - scaled_size.y) * 0.5,
    );

    let extra_x = ((diagram_size.x - (total_left + total_right)) * 0.5).max(0.0);
    let spine_x = total_left + extra_x;
    let start_y = margin;

    let mut rects = Vec::new();
    let mut lines = Vec::new();

    let start_rect = Rect::from_center_size(
        Pos2::new(spine_x, start_y + cfg.term_h * 0.5),
        Vec2::new(
            cfg.term_w.max(cfg.text_width(&func.display_header())),
            cfg.term_h,
        ),
    );
    rects.push(MiniRect {
        rect: start_rect,
        color: palette.terminator,
    });
    let end_y = collect_minimap_list(
        &func.body,
        spine_x,
        start_y + cfg.term_h,
        &cfg,
        palette,
        &mut rects,
        &mut lines,
    );
    let end_label = func.display_footer();
    let end_rect = Rect::from_center_size(
        Pos2::new(spine_x, end_y + cfg.term_h * 0.5),
        Vec2::new(cfg.term_w.max(cfg.text_width(&end_label)), cfg.term_h),
    );
    rects.push(MiniRect {
        rect: end_rect,
        color: palette.end_fill,
    });

    let line_stroke = Stroke::new(0.8_f32, with_opacity(palette.line, 0.7));
    for (p1, p2) in lines {
        painter.line_segment(
            [
                map_origin + p1.to_vec2() * scale,
                map_origin + p2.to_vec2() * scale,
            ],
            line_stroke,
        );
    }
    for mr in rects {
        let r = Rect::from_min_max(
            map_origin + mr.rect.min.to_vec2() * scale,
            map_origin + mr.rect.max.to_vec2() * scale,
        );
        painter.rect_filled(r, 1.0, mr.color);
    }

    // Rettangolo che mostra la viewport visibile corrente
    let vp_size = viewport_rect.size();
    let vp_min = map_origin + scroll_offset * scale;
    let vp_max = map_origin + (scroll_offset + vp_size) * scale;
    let vp_draw = Rect::from_min_max(
        Pos2::new(
            vp_min.x.clamp(map_rect.left(), map_rect.right()),
            vp_min.y.clamp(map_rect.top(), map_rect.bottom()),
        ),
        Pos2::new(
            vp_max.x.clamp(map_rect.left(), map_rect.right()),
            vp_max.y.clamp(map_rect.top(), map_rect.bottom()),
        ),
    );
    painter.rect_filled(vp_draw, 2.0, with_opacity(palette.selected, 0.18));
    painter.rect_stroke(
        vp_draw,
        2.0,
        Stroke::new(1.5_f32, palette.selected),
        egui::StrokeKind::Inside,
    );

    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if resp.clicked() || resp.dragged() {
        if let Some(pos) = resp.interact_pointer_pos() {
            return Some(minimap_scroll_for_point(
                pos,
                map_origin,
                scale,
                vp_size,
                diagram_size,
            ));
        }
    }
    None
}

// =============================================================================
// Esportazione vettoriale SVG (Manuale p. 22 + estensioni .fclr)
// =============================================================================

struct SvgDefs {
    entries: Vec<(String, String)>, // (key, <linearGradient .../>)
}

impl SvgDefs {
    fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    fn resolve_fill(&mut self, base_fill: Color32, style: &BlockStyle) -> String {
        if !style.gradient_enabled || style.extra_colors.is_empty() {
            return color_to_hex(base_fill);
        }
        let mut stops = Vec::with_capacity(1 + style.extra_colors.len());
        stops.push(base_fill);
        stops.extend_from_slice(&style.extra_colors);

        let key = format!(
            "{:.1}|{}",
            style.angle_deg,
            stops
                .iter()
                .copied()
                .map(color_to_hex)
                .collect::<Vec<_>>()
                .join(",")
        );
        if let Some(pos) = self.entries.iter().position(|(k, _)| k == &key) {
            return format!("url(#fg_grad_{pos})");
        }

        let idx = self.entries.len();
        let id = format!("fg_grad_{idx}");
        let rad = style.angle_deg.to_radians();
        let dx = rad.cos();
        let dy = rad.sin();
        let x1 = (0.5 - 0.5 * dx) * 100.0;
        let y1 = (0.5 - 0.5 * dy) * 100.0;
        let x2 = (0.5 + 0.5 * dx) * 100.0;
        let y2 = (0.5 + 0.5 * dy) * 100.0;

        let mut grad = format!(
            "<linearGradient id=\"{id}\" x1=\"{x1:.1}%\" y1=\"{y1:.1}%\" x2=\"{x2:.1}%\" y2=\"{y2:.1}%\">"
        );
        let denom = (stops.len() - 1).max(1) as f32;
        for (i, col) in stops.iter().copied().enumerate() {
            let offset = (i as f32) * 100.0 / denom;
            grad.push_str(&format!(
                "<stop offset=\"{offset:.1}%\" stop-color=\"{}\"/>",
                color_to_hex(col)
            ));
        }
        grad.push_str("</linearGradient>");
        self.entries.push((key, grad));
        format!("url(#{id})")
    }

    fn render(&self) -> String {
        if self.entries.is_empty() {
            return String::new();
        }
        let mut out = String::from("<defs>\n");
        for (_, def) in &self.entries {
            out.push_str("  ");
            out.push_str(def);
            out.push('\n');
        }
        out.push_str("</defs>\n");
        out
    }
}

fn svg_opacity_attrs(style: &BlockStyle) -> String {
    let op = style.opacity.clamp(0.0, 1.0);
    if (op - 1.0).abs() > 1e-4 {
        format!(" fill-opacity=\"{op:.2}\" stroke-opacity=\"{op:.2}\"")
    } else {
        String::new()
    }
}

fn svg_text_opacity_attr(style: &BlockStyle) -> String {
    let op = style.opacity.clamp(0.0, 1.0);
    if (op - 1.0).abs() > 1e-4 {
        format!(" opacity=\"{op:.2}\"")
    } else {
        String::new()
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn detect_image_mime(path: &str, bytes: &[u8]) -> &'static str {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return "image/png";
    }
    if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return "image/jpeg";
    }
    if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return "image/webp";
    }
    if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        return "image/gif";
    }
    let lower = path.to_ascii_lowercase();
    if lower.ends_with(".jpg") || lower.ends_with(".jpeg") {
        "image/jpeg"
    } else if lower.ends_with(".webp") {
        "image/webp"
    } else if lower.ends_with(".gif") {
        "image/gif"
    } else if lower.ends_with(".svg") {
        "image/svg+xml"
    } else {
        "image/png"
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn base64_encode(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0];
        let b1 = if chunk.len() > 1 { chunk[1] } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] } else { 0 };
        let n = ((b0 as u32) << 16) | ((b1 as u32) << 8) | (b2 as u32);
        out.push(TABLE[((n >> 18) & 0x3F) as usize] as char);
        out.push(TABLE[((n >> 12) & 0x3F) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[((n >> 6) & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[(n & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

pub fn export_function_svg(func: &Function, palette: &Palette, transparent_bg: bool) -> String {
    let cfg = LayoutConfig::new(1.0);
    let bm = measure_list(&func.body, &cfg);
    let margin = 40.0;
    let total_left = bm.left.max(cfg.term_w * 0.5) + margin;
    let total_right = bm.right.max(cfg.term_w * 0.5) + margin;
    let width = total_left + total_right;
    let height = cfg.term_h * 2.0 + bm.height + margin * 2.0;

    let mut defs = SvgDefs::new();
    let mut body_svg = String::new();

    let spine_x = total_left;
    let start_y = margin;
    let start_w = cfg.term_w.max(cfg.text_width(&func.display_header()));
    svg_terminator(
        &mut body_svg,
        &mut defs,
        spine_x,
        start_y,
        start_w,
        cfg.term_h,
        &func.display_header(),
        palette,
        false,
    );
    let end_y = svg_list(
        &mut body_svg,
        &mut defs,
        &func.body,
        spine_x,
        start_y + cfg.term_h,
        &cfg,
        palette,
    );
    let end_label = func.display_footer();
    let end_w = cfg.term_w.max(cfg.text_width(&end_label));
    svg_terminator(
        &mut body_svg,
        &mut defs,
        spine_x,
        end_y,
        end_w,
        cfg.term_h,
        &end_label,
        palette,
        true,
    );

    let mut svg = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width:.0}\" height=\"{height:.0}\" viewBox=\"0 0 {width:.0} {height:.0}\">\n"
    );
    svg.push_str("<style>text { font-family: Arial, Helvetica, sans-serif; font-size: 13px; text-anchor: middle; dominant-baseline: central; }</style>\n");
    svg.push_str(&defs.render());
    if !transparent_bg {
        svg.push_str(&format!(
            "<rect width=\"100%\" height=\"100%\" fill=\"{}\"/>\n",
            color_to_hex(palette.page)
        ));
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(ref bg_path) = palette.bg_image_path {
            if let Ok(bytes) = std::fs::read(bg_path) {
                if !bytes.is_empty() {
                    let mime = detect_image_mime(bg_path, &bytes);
                    let encoded = base64_encode(&bytes);
                    let op = palette.bg_opacity.clamp(0.0, 1.0);
                    svg.push_str(&format!(
                        "<image href=\"data:{mime};base64,{encoded}\" x=\"0\" y=\"0\" width=\"{width:.0}\" height=\"{height:.0}\" preserveAspectRatio=\"xMidYMid slice\" opacity=\"{op:.2}\"/>\n"
                    ));
                }
            }
        }
    }
    svg.push_str(&body_svg);
    svg.push_str("</svg>\n");
    svg
}

fn svg_esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

#[allow(clippy::too_many_arguments)]
fn svg_terminator(
    svg: &mut String,
    defs: &mut SvgDefs,
    cx: f32,
    top: f32,
    w: f32,
    h: f32,
    label: &str,
    p: &Palette,
    is_end: bool,
) {
    let (fill, border, text_col, style) = if is_end {
        (p.end_fill, p.end_border, p.end_text, &p.style_end)
    } else {
        (
            p.terminator,
            p.terminator_border,
            p.terminator_text,
            &p.style_start,
        )
    };
    let fill_attr = defs.resolve_fill(fill, style);
    let op_attr = svg_opacity_attrs(style);
    let text_op_attr = svg_text_opacity_attr(style);
    let x = cx - w * 0.5;
    let r = h * 0.5;
    svg.push_str(&format!(
        "<rect x=\"{x:.1}\" y=\"{top:.1}\" width=\"{w:.1}\" height=\"{h:.1}\" rx=\"{r:.1}\" ry=\"{r:.1}\" fill=\"{fill_attr}\" stroke=\"{}\" stroke-width=\"1.5\"{op_attr}/>\n",
        color_to_hex(border)
    ));
    svg.push_str(&format!(
        "<text x=\"{cx:.1}\" y=\"{:.1}\" fill=\"{}\"{text_op_attr}>{}</text>\n",
        top + h * 0.5,
        color_to_hex(text_col),
        svg_esc(label)
    ));
}

fn svg_line(svg: &mut String, x1: f32, y1: f32, x2: f32, y2: f32, color: Color32) {
    svg.push_str(&format!(
        "<line x1=\"{x1:.1}\" y1=\"{y1:.1}\" x2=\"{x2:.1}\" y2=\"{y2:.1}\" stroke=\"{}\" stroke-width=\"1.6\"/>\n",
        color_to_hex(color)
    ));
}

fn svg_list(
    svg: &mut String,
    defs: &mut SvgDefs,
    stmts: &[Statement],
    spine_x: f32,
    top_y: f32,
    cfg: &LayoutConfig,
    p: &Palette,
) -> f32 {
    if stmts.is_empty() {
        svg_line(svg, spine_x, top_y, spine_x, top_y + cfg.v_gap, p.line);
        return top_y + cfg.v_gap;
    }
    let mut y = top_y;
    for stmt in stmts {
        svg_line(svg, spine_x, y, spine_x, y + cfg.v_gap, p.line);
        y += cfg.v_gap;
        y = svg_stmt(svg, defs, stmt, spine_x, y, cfg, p);
    }
    svg_line(svg, spine_x, y, spine_x, y + cfg.v_gap, p.line);
    y + cfg.v_gap
}

fn svg_stmt(
    svg: &mut String,
    defs: &mut SvgDefs,
    stmt: &Statement,
    spine_x: f32,
    top_y: f32,
    cfg: &LayoutConfig,
    p: &Palette,
) -> f32 {
    let label = stmt.display_text();
    let w = cfg.text_width(&label);
    let (fill, border, text_col) = stmt_colors(stmt, p);
    let style = stmt_style(stmt, p);
    let fh = defs.resolve_fill(fill, style);
    let op_attr = svg_opacity_attrs(style);
    let text_op_attr = svg_text_opacity_attr(style);
    let bh = color_to_hex(border);
    let th = color_to_hex(text_col);
    match &stmt.kind {
        StmtKind::If {
            true_branch,
            false_branch,
            ..
        } => {
            let dw = (w * 0.65).max(74.0);
            let dh = (cfg.node_h * 1.48).max(58.0);
            let cy = top_y + dh * 0.5;
            svg.push_str(&format!(
                "<polygon points=\"{spine_x:.1},{top_y:.1} {:.1},{cy:.1} {spine_x:.1},{:.1} {:.1},{cy:.1}\" fill=\"{fh}\" stroke=\"{bh}\" stroke-width=\"1.5\"{op_attr}/>\n",
                spine_x + dw,
                top_y + dh,
                spine_x - dw
            ));
            svg.push_str(&format!(
                "<text x=\"{spine_x:.1}\" y=\"{cy:.1}\" fill=\"{th}\"{text_op_attr}>{}</text>\n",
                svg_esc(&label)
            ));
            let fm = measure_list(false_branch, cfg);
            let tm = measure_list(true_branch, cfg);
            let min_off = dw + cfg.branch_gap + 28.0;
            let fx = spine_x - (dw + cfg.branch_gap + fm.right).max(min_off);
            let tx = spine_x + (dw + cfg.branch_gap + tm.left).max(min_off);
            let by = top_y + dh + 16.0;
            svg_line(svg, spine_x - dw, cy, fx, cy, p.line);
            svg_line(svg, fx, cy, fx, by, p.line);
            svg_line(svg, spine_x + dw, cy, tx, cy, p.line);
            svg_line(svg, tx, cy, tx, by, p.line);
            let fe = svg_list(svg, defs, false_branch, fx, by, cfg, p);
            let te = svg_list(svg, defs, true_branch, tx, by, cfg, p);
            let jy = fe.max(te) + 18.0;
            svg_line(svg, fx, fe, fx, jy, p.line);
            svg_line(svg, fx, jy, spine_x - cfg.junction_r, jy, p.line);
            svg_line(svg, tx, te, tx, jy, p.line);
            svg_line(svg, tx, jy, spine_x + cfg.junction_r, jy, p.line);
            svg.push_str(&format!(
                "<circle cx=\"{spine_x:.1}\" cy=\"{jy:.1}\" r=\"{:.1}\" fill=\"{}\" stroke=\"{bh}\" stroke-width=\"1.5\"{op_attr}/>\n",
                cfg.junction_r,
                color_to_hex(fill)
            ));
            jy + cfg.junction_r
        }
        StmtKind::While { body, .. } | StmtKind::For { body, .. } => {
            let hw = (w * 0.56).max(72.0);
            let hh = cfg.node_h;
            let cy = top_y + hh * 0.5;
            let tip = (hh * 0.45).min(hw * 0.35);
            svg.push_str(&format!(
                "<polygon points=\"{:.1},{top_y:.1} {:.1},{top_y:.1} {:.1},{cy:.1} {:.1},{:.1} {:.1},{:.1} {:.1},{cy:.1}\" fill=\"{fh}\" stroke=\"{bh}\" stroke-width=\"1.5\"{op_attr}/>\n",
                spine_x - hw + tip,
                spine_x + hw - tip,
                spine_x + hw,
                spine_x + hw - tip,
                top_y + hh,
                spine_x - hw + tip,
                top_y + hh,
                spine_x - hw
            ));
            svg.push_str(&format!(
                "<text x=\"{spine_x:.1}\" y=\"{cy:.1}\" fill=\"{th}\"{text_op_attr}>{}</text>\n",
                svg_esc(&label)
            ));
            let bm = measure_list(body, cfg);
            let bx = spine_x + (hw + cfg.branch_gap + bm.left).max(hw + 52.0);
            let by = top_y + hh + 12.0;
            svg_line(svg, spine_x + hw, cy, bx, cy, p.line);
            svg_line(svg, bx, cy, bx, by, p.line);
            let be = svg_list(svg, defs, body, bx, by, cfg, p);
            let ry = be + 10.0;
            let rx = spine_x + 16.0;
            svg_line(svg, bx, be, bx, ry, p.line);
            svg_line(svg, bx, ry, rx, ry, p.line);
            svg_line(svg, rx, ry, rx, top_y + hh, p.line);
            let ey = ry + 12.0;
            svg_line(svg, spine_x, top_y + hh, spine_x, ey, p.line);
            ey
        }
        StmtKind::Do { body, .. } => {
            let hw = (w * 0.56).max(72.0);
            let hh = cfg.node_h;
            let jy = top_y + cfg.junction_r;
            svg.push_str(&format!(
                "<circle cx=\"{spine_x:.1}\" cy=\"{jy:.1}\" r=\"{:.1}\" fill=\"{}\" stroke=\"{bh}\" stroke-width=\"1.5\"{op_attr}/>\n",
                cfg.junction_r,
                color_to_hex(fill)
            ));
            let bm = measure_list(body, cfg);
            let bx = spine_x + (hw + cfg.branch_gap + bm.left).max(hw + 52.0);
            let by = jy + cfg.junction_r + 12.0;
            svg_line(svg, spine_x + cfg.junction_r, jy, bx, jy, p.line);
            svg_line(svg, bx, jy, bx, by, p.line);
            let be = svg_list(svg, defs, body, bx, by, cfg, p);
            let hex_top = be + 16.0;
            let cy = hex_top + hh * 0.5;
            svg_line(svg, bx, be, bx, cy, p.line);
            svg_line(svg, bx, cy, spine_x + hw, cy, p.line);
            let tip = (hh * 0.45).min(hw * 0.35);
            svg.push_str(&format!(
                "<polygon points=\"{:.1},{hex_top:.1} {:.1},{hex_top:.1} {:.1},{cy:.1} {:.1},{:.1} {:.1},{:.1} {:.1},{cy:.1}\" fill=\"{fh}\" stroke=\"{bh}\" stroke-width=\"1.5\"{op_attr}/>\n",
                spine_x - hw + tip,
                spine_x + hw - tip,
                spine_x + hw,
                spine_x + hw - tip,
                hex_top + hh,
                spine_x - hw + tip,
                hex_top + hh,
                spine_x - hw
            ));
            svg.push_str(&format!(
                "<text x=\"{spine_x:.1}\" y=\"{cy:.1}\" fill=\"{th}\"{text_op_attr}>{}</text>\n",
                svg_esc(&label)
            ));
            let back_x = spine_x - hw - 18.0;
            svg_line(svg, spine_x - hw, cy, back_x, cy, p.line);
            svg_line(svg, back_x, cy, back_x, jy, p.line);
            svg_line(svg, back_x, jy, spine_x - cfg.junction_r, jy, p.line);
            hex_top + hh
        }
        StmtKind::Input { .. }
        | StmtKind::Output { .. }
        | StmtKind::Read { .. }
        | StmtKind::Write { .. } => {
            let is_file_io = matches!(stmt.kind, StmtKind::Read { .. } | StmtKind::Write { .. });
            let s = 14.0;
            let tw = w + s * 2.0;
            let x = spine_x - tw * 0.5;
            svg.push_str(&format!(
                "<polygon points=\"{:.1},{top_y:.1} {:.1},{top_y:.1} {:.1},{:.1} {x:.1},{:.1}\" fill=\"{fh}\" stroke=\"{bh}\" stroke-width=\"1.5\"{op_attr}/>\n",
                x + s,
                x + tw,
                x + tw - s,
                top_y + cfg.node_h,
                top_y + cfg.node_h
            ));
            if is_file_io {
                svg.push_str(&format!(
                    "<line x1=\"{:.1}\" y1=\"{top_y:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{bh}\" stroke-width=\"1.1\"{text_op_attr}/>\n",
                    x + s + 7.0,
                    x + 7.0,
                    top_y + cfg.node_h
                ));
            }
            svg.push_str(&format!(
                "<text x=\"{spine_x:.1}\" y=\"{:.1}\" fill=\"{th}\"{text_op_attr}>{}</text>\n",
                top_y + cfg.node_h * 0.5,
                svg_esc(&label)
            ));
            top_y + cfg.node_h
        }
        StmtKind::Open { .. } | StmtKind::Close => {
            let dog = 9.0;
            let tw = w + 16.0;
            let x = spine_x - tw * 0.5;
            let r = x + tw;
            let b = top_y + cfg.node_h;
            svg.push_str(&format!(
                "<polygon points=\"{x:.1},{top_y:.1} {:.1},{top_y:.1} {r:.1},{:.1} {r:.1},{b:.1} {x:.1},{b:.1}\" fill=\"{fh}\" stroke=\"{bh}\" stroke-width=\"1.5\"{op_attr}/>\n",
                r - dog,
                top_y + dog
            ));
            svg.push_str(&format!(
                "<line x1=\"{:.1}\" y1=\"{top_y:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{bh}\" stroke-width=\"1.1\"{text_op_attr}/>\n",
                r - dog,
                r - dog,
                top_y + dog
            ));
            svg.push_str(&format!(
                "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{r:.1}\" y2=\"{:.1}\" stroke=\"{bh}\" stroke-width=\"1.1\"{text_op_attr}/>\n",
                r - dog,
                top_y + dog,
                top_y + dog
            ));
            svg.push_str(&format!(
                "<text x=\"{spine_x:.1}\" y=\"{:.1}\" fill=\"{th}\"{text_op_attr}>{}</text>\n",
                top_y + cfg.node_h * 0.5,
                svg_esc(&label)
            ));
            b
        }
        StmtKind::Declare { .. } => {
            let x = spine_x - w * 0.5;
            svg.push_str(&format!(
                "<rect x=\"{x:.1}\" y=\"{top_y:.1}\" width=\"{w:.1}\" height=\"{:.1}\" fill=\"{fh}\" stroke=\"{bh}\" stroke-width=\"1.5\"{op_attr}/>\n",
                cfg.node_h
            ));
            svg.push_str(&format!(
                "<line x1=\"{:.1}\" y1=\"{top_y:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{bh}\" stroke-width=\"1.1\"{text_op_attr}/>\n",
                x + 8.0,
                x + 8.0,
                top_y + cfg.node_h
            ));
            svg.push_str(&format!(
                "<line x1=\"{x:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{bh}\" stroke-width=\"1.1\"{text_op_attr}/>\n",
                top_y + 7.0,
                x + w,
                top_y + 7.0
            ));
            svg.push_str(&format!(
                "<text x=\"{:.1}\" y=\"{:.1}\" fill=\"{th}\"{text_op_attr}>{}</text>\n",
                spine_x + 3.0,
                top_y + cfg.node_h * 0.5 + 2.0,
                svg_esc(&label)
            ));
            top_y + cfg.node_h
        }
        StmtKind::Call { .. }
        | StmtKind::TurtleForward { .. }
        | StmtKind::TurtleTurn { .. }
        | StmtKind::TurtleHome => {
            let tw = w + 16.0;
            let x = spine_x - tw * 0.5;
            svg.push_str(&format!(
                "<rect x=\"{x:.1}\" y=\"{top_y:.1}\" width=\"{tw:.1}\" height=\"{:.1}\" fill=\"{fh}\" stroke=\"{bh}\" stroke-width=\"1.5\"{op_attr}/>\n",
                cfg.node_h
            ));
            svg.push_str(&format!(
                "<line x1=\"{:.1}\" y1=\"{top_y:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{bh}\" stroke-width=\"1.2\"{text_op_attr}/>\n",
                x + 8.0,
                x + 8.0,
                top_y + cfg.node_h
            ));
            svg.push_str(&format!(
                "<line x1=\"{:.1}\" y1=\"{top_y:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{bh}\" stroke-width=\"1.2\"{text_op_attr}/>\n",
                x + tw - 8.0,
                x + tw - 8.0,
                top_y + cfg.node_h
            ));
            svg.push_str(&format!(
                "<text x=\"{spine_x:.1}\" y=\"{:.1}\" fill=\"{th}\"{text_op_attr}>{}</text>\n",
                top_y + cfg.node_h * 0.5,
                svg_esc(&label)
            ));
            top_y + cfg.node_h
        }
        StmtKind::Comment { .. } => {
            let x = spine_x - w * 0.5;
            svg.push_str(&format!(
                "<rect x=\"{x:.1}\" y=\"{top_y:.1}\" width=\"{w:.1}\" height=\"{:.1}\" rx=\"4.0\" ry=\"4.0\" fill=\"{fh}\" stroke=\"{bh}\" stroke-width=\"1.5\"{op_attr}/>\n",
                cfg.node_h
            ));
            svg.push_str(&format!(
                "<text x=\"{spine_x:.1}\" y=\"{:.1}\" fill=\"{th}\"{text_op_attr}>// {}</text>\n",
                top_y + cfg.node_h * 0.5,
                svg_esc(&label)
            ));
            top_y + cfg.node_h
        }
        StmtKind::Breakpoint { .. } => {
            let bw = w.max(84.0);
            let bh_node = cfg.node_h * 0.88;
            let x = spine_x - bw * 0.5;
            let c = 10.0;
            svg.push_str(&format!(
                "<polygon points=\"{:.1},{top_y:.1} {:.1},{top_y:.1} {:.1},{:.1} {:.1},{:.1} {:.1},{:.1} {:.1},{:.1} {x:.1},{:.1} {x:.1},{:.1}\" fill=\"{fh}\" stroke=\"{bh}\" stroke-width=\"1.5\"{op_attr}/>\n",
                x + c,
                x + bw - c,
                x + bw,
                top_y + c,
                x + bw,
                top_y + bh_node - c,
                x + bw - c,
                top_y + bh_node,
                x + c,
                top_y + bh_node,
                top_y + bh_node - c,
                top_y + c
            ));
            svg.push_str(&format!(
                "<text x=\"{spine_x:.1}\" y=\"{:.1}\" fill=\"{th}\"{text_op_attr}>{}</text>\n",
                top_y + bh_node * 0.5,
                svg_esc(&label)
            ));
            top_y + bh_node
        }
        _ => {
            let x = spine_x - w * 0.5;
            svg.push_str(&format!(
                "<rect x=\"{x:.1}\" y=\"{top_y:.1}\" width=\"{w:.1}\" height=\"{:.1}\" fill=\"{fh}\" stroke=\"{bh}\" stroke-width=\"1.5\"{op_attr}/>\n",
                cfg.node_h
            ));
            svg.push_str(&format!(
                "<text x=\"{spine_x:.1}\" y=\"{:.1}\" fill=\"{th}\"{text_op_attr}>{}</text>\n",
                top_y + cfg.node_h * 0.5,
                svg_esc(&label)
            ));
            top_y + cfg.node_h
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Program;

    #[test]
    fn exports_valid_svg_document() {
        let prog = Program::example_sum_loop();
        let svg = export_function_svg(&prog.functions[0], &Palette::classic(), false);
        assert!(svg.starts_with("<?xml"));
        assert!(svg.contains("<svg"));
        assert!(svg.contains("Inizio"));
        assert!(svg.contains("Fine"));
        assert!(svg.ends_with("</svg>\n"));
        // Standard theme stays clean (no gradients, no fill-opacity clutter, no embedded image)
        assert!(!svg.contains("<defs>"));
        assert!(!svg.contains("<linearGradient"));
        assert!(!svg.contains("fill-opacity="));
        assert!(!svg.contains("<image "));
    }

    #[test]
    fn exports_extended_fclr_svg_with_gradients_opacity_end_fill_and_bg_image() {
        let prog = Program::example_sum_loop();
        let mut p = Palette::classic();
        p.terminator = Color32::from_rgb(0xAA, 0x22, 0xBB);
        p.end_fill = Color32::from_rgb(0x11, 0x55, 0x99);
        p.style_assign = BlockStyle {
            gradient_enabled: true,
            extra_colors: vec![
                Color32::from_rgb(0xFF, 0x66, 0x00),
                Color32::from_rgb(0xFF, 0xEE, 0x22),
            ],
            angle_deg: 45.0,
            opacity: 0.75,
        };
        p.style_end = BlockStyle {
            gradient_enabled: false,
            extra_colors: Vec::new(),
            angle_deg: 90.0,
            opacity: 0.80,
        };

        // Create a temporary fake PNG header file to verify base64 data URI embedding
        let tmp_path =
            std::env::temp_dir().join(format!("flowgocraft_test_bg_{}.png", std::process::id()));
        let png_bytes: &[u8] = b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR";
        std::fs::write(&tmp_path, png_bytes).expect("write temp png");
        p.bg_image_path = Some(tmp_path.to_string_lossy().into_owned());
        p.bg_opacity = 0.65;

        let svg = export_function_svg(&prog.functions[0], &p, false);
        let _ = std::fs::remove_file(&tmp_path);

        assert!(svg.contains("<defs>"));
        assert!(svg.contains("<linearGradient id=\"fg_grad_0\""));
        assert!(svg.contains("fill=\"url(#fg_grad_0)\""));
        assert!(svg.contains("stop-color=\"#FF6600\""));
        assert!(svg.contains("stop-color=\"#FFEE22\""));
        assert!(svg.contains("fill-opacity=\"0.75\""));
        assert!(svg.contains("fill-opacity=\"0.80\""));
        assert!(svg.contains("fill=\"#AA22BB\""));
        assert!(svg.contains("fill=\"#115599\""));
        assert!(svg.contains("<image href=\"data:image/png;base64,"));
        assert!(svg.contains("opacity=\"0.65\""));

        // Graceful fallback when bg_image_path does not exist
        p.bg_image_path = Some("/nonexistent/path/flowgocraft_missing_bg.png".into());
        let svg_missing = export_function_svg(&prog.functions[0], &p, false);
        assert!(!svg_missing.contains("<image "));
        assert!(svg_missing.contains("<linearGradient"));
    }

    #[test]
    fn base64_matches_rfc4648_vectors() {
        assert_eq!(base64_encode(b""), "");
        assert_eq!(base64_encode(b"f"), "Zg==");
        assert_eq!(base64_encode(b"fo"), "Zm8=");
        assert_eq!(base64_encode(b"foo"), "Zm9v");
        assert_eq!(base64_encode(b"foob"), "Zm9vYg==");
        assert_eq!(base64_encode(b"fooba"), "Zm9vYmE=");
        assert_eq!(base64_encode(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn minimap_scroll_mapping_and_content_size() {
        let prog = Program::example_sum_loop();
        let sz = flowchart_content_size(&prog.functions[0], 1.0);
        assert!(sz.x > 100.0 && sz.y > 100.0);

        let scroll = minimap_scroll_for_point(
            Pos2::new(60.0, 110.0),
            Pos2::new(10.0, 10.0),
            0.1,
            Vec2::new(400.0, 300.0),
            Vec2::new(1000.0, 2000.0),
        );
        // Click at (50, 100) / 0.1 = diagram center (500, 1000), minus half viewport (200, 150) = (300, 850)
        assert!((scroll.x - 300.0).abs() < 1e-3);
        assert!((scroll.y - 850.0).abs() < 1e-3);

        // Clamps to [0, max_scroll]
        let clamped_min = minimap_scroll_for_point(
            Pos2::new(0.0, 0.0),
            Pos2::new(10.0, 10.0),
            0.1,
            Vec2::new(400.0, 300.0),
            Vec2::new(1000.0, 2000.0),
        );
        assert_eq!(clamped_min, Vec2::ZERO);
    }

    #[test]
    fn drag_and_drop_block_move_reorders_and_blocks_self_descendant() {
        let mut func = Function::main_empty();
        let s1 = Statement::new(
            1,
            StmtKind::Assign {
                variable: "a".into(),
                expression: "1".into(),
            },
        );
        let inner = Statement::new(
            3,
            StmtKind::Output {
                expression: "a".into(),
                newline: true,
            },
        );
        let s2 = Statement::new(
            2,
            StmtKind::If {
                condition: "a > 0".into(),
                true_branch: vec![inner],
                false_branch: Vec::new(),
            },
        );
        let s4 = Statement::new(
            4,
            StmtKind::Assign {
                variable: "b".into(),
                expression: "2".into(),
            },
        );
        func.body = vec![s1, s2, s4];

        // No-op adjacent slots are rejected
        assert!(!is_valid_move_target(
            &func,
            1,
            &InsertLocation {
                parent: None,
                index: 0
            }
        ));
        assert!(!is_valid_move_target(
            &func,
            1,
            &InsertLocation {
                parent: None,
                index: 1
            }
        ));

        // Dropping container If(2) into its own true_branch is rejected
        assert!(!is_valid_move_target(
            &func,
            2,
            &InsertLocation {
                parent: Some((2, 0)),
                index: 0
            }
        ));

        // Move s1(id=1) from index 0 to end (slot index 3) -> [2, 4, 1]
        assert!(apply_block_move(
            &mut func,
            &BlockMoveRequest {
                from_id: 1,
                target: InsertLocation {
                    parent: None,
                    index: 3
                }
            }
        ));
        let ids: Vec<usize> = func.body.iter().map(|s| s.id).collect();
        assert_eq!(ids, vec![2, 4, 1]);

        // Move s4(id=4) into If(2)'s false_branch
        assert!(apply_block_move(
            &mut func,
            &BlockMoveRequest {
                from_id: 4,
                target: InsertLocation {
                    parent: Some((2, 1)),
                    index: 0
                }
            }
        ));
        let ids_after: Vec<usize> = func.body.iter().map(|s| s.id).collect();
        assert_eq!(ids_after, vec![2, 1]);
        if let StmtKind::If { false_branch, .. } = &func.body[0].kind {
            assert_eq!(false_branch.len(), 1);
            assert_eq!(false_branch[0].id, 4);
        } else {
            panic!("expected If statement at index 0");
        }
    }

    fn make_assign(id: usize, var: &str, expr: &str) -> Statement {
        Statement::new(
            id,
            StmtKind::Assign {
                variable: var.into(),
                expression: expr.into(),
            },
        )
    }

    #[test]
    fn compute_zoom_to_fit_clamps_small_and_large_and_increases_when_collapsed() {
        let empty_collapsed = HashSet::new();

        // Small flowchart in large viewport clamps at 2.0
        let tiny_func = Function::main_empty();
        let zoom_tiny = compute_zoom_to_fit(&tiny_func, Vec2::new(1400.0, 900.0), &empty_collapsed);
        assert!(
            (zoom_tiny - 2.0).abs() < 1e-4,
            "expected small flowchart zoom clamped to 2.0, got {zoom_tiny}"
        );

        // Huge flowchart in modest viewport clamps at 0.5
        let mut huge_func = Function::main_empty();
        huge_func.body = (1..=35).map(|i| make_assign(i, "x", "x + 1")).collect();
        let zoom_huge = compute_zoom_to_fit(&huge_func, Vec2::new(800.0, 500.0), &empty_collapsed);
        assert!(
            (zoom_huge - 0.5).abs() < 1e-4,
            "expected huge flowchart zoom clamped to 0.5, got {zoom_huge}"
        );

        // Degenerate viewport safely returns a valid zoom in [0.5, 2.0]
        let zoom_zero = compute_zoom_to_fit(&tiny_func, Vec2::ZERO, &empty_collapsed);
        assert!((0.5..=2.0).contains(&zoom_zero));
        let zoom_neg = compute_zoom_to_fit(&tiny_func, Vec2::new(-50.0, 400.0), &empty_collapsed);
        assert!((0.5..=2.0).contains(&zoom_neg));

        // Large nested subtree: collapsing increases zoom-to-fit
        let mut func = Function::main_empty();
        let if_stmt = Statement::new(
            10,
            StmtKind::If {
                condition: "x > 0".into(),
                true_branch: (11..=16).map(|i| make_assign(i, "a", "a + 1")).collect(),
                false_branch: (21..=26).map(|i| make_assign(i, "b", "b + 1")).collect(),
            },
        );
        let while_stmt = Statement::new(
            30,
            StmtKind::While {
                condition: "i < 10".into(),
                body: (31..=35).map(|i| make_assign(i, "i", "i + 1")).collect(),
            },
        );
        func.body = vec![if_stmt, while_stmt];

        let viewport = Vec2::new(900.0, 800.0);
        let zoom_expanded = compute_zoom_to_fit(&func, viewport, &empty_collapsed);
        assert!((0.5..=2.0).contains(&zoom_expanded));

        // At zoom_expanded (if above lower clamp), laid-out size fits cleanly inside viewport
        if zoom_expanded > 0.5 {
            let fitted =
                flowchart_content_size_with_collapsed(&func, zoom_expanded, &empty_collapsed);
            assert!(fitted.x <= viewport.x + 1e-3);
            assert!(fitted.y <= viewport.y + 1e-3);
        }

        let mut collapsed = HashSet::new();
        collapsed.insert(10);
        collapsed.insert(30);
        let zoom_collapsed = compute_zoom_to_fit(&func, viewport, &collapsed);
        assert!((0.5..=2.0).contains(&zoom_collapsed));
        assert!(
            zoom_collapsed > zoom_expanded,
            "collapsing large subtrees must increase zoom ({zoom_collapsed} <= {zoom_expanded})"
        );
    }

    #[test]
    fn collapsed_layout_height_is_strictly_smaller_for_if_while_for_and_do() {
        use crate::model::ForDirection;

        let empty = HashSet::new();

        // 1. If container
        let mut func_if = Function::main_empty();
        func_if.body = vec![Statement::new(
            1,
            StmtKind::If {
                condition: "n > 0".into(),
                true_branch: vec![make_assign(2, "x", "1"), make_assign(3, "y", "2")],
                false_branch: vec![make_assign(4, "x", "0")],
            },
        )];
        let if_expanded = flowchart_content_size_with_collapsed(&func_if, 1.0, &empty);
        let if_collapsed =
            flowchart_content_size_with_collapsed(&func_if, 1.0, &HashSet::from([1]));
        assert!(
            if_collapsed.y < if_expanded.y,
            "If collapsed height {} must be < expanded {}",
            if_collapsed.y,
            if_expanded.y
        );
        assert!(if_collapsed.x <= if_expanded.x);

        // 2. While container
        let mut func_while = Function::main_empty();
        func_while.body = vec![Statement::new(
            10,
            StmtKind::While {
                condition: "i < n".into(),
                body: vec![make_assign(11, "s", "s + i"), make_assign(12, "i", "i + 1")],
            },
        )];
        let while_expanded = flowchart_content_size_with_collapsed(&func_while, 1.0, &empty);
        let while_collapsed =
            flowchart_content_size_with_collapsed(&func_while, 1.0, &HashSet::from([10]));
        assert!(
            while_collapsed.y < while_expanded.y,
            "While collapsed height {} must be < expanded {}",
            while_collapsed.y,
            while_expanded.y
        );

        // 3. For container
        let mut func_for = Function::main_empty();
        func_for.body = vec![Statement::new(
            20,
            StmtKind::For {
                variable: "i".into(),
                start: "0".into(),
                end: "10".into(),
                direction: ForDirection::Increasing,
                step: "1".into(),
                body: vec![make_assign(21, "sum", "sum + i")],
            },
        )];
        let for_expanded = flowchart_content_size_with_collapsed(&func_for, 1.0, &empty);
        let for_collapsed =
            flowchart_content_size_with_collapsed(&func_for, 1.0, &HashSet::from([20]));
        assert!(
            for_collapsed.y < for_expanded.y,
            "For collapsed height {} must be < expanded {}",
            for_collapsed.y,
            for_expanded.y
        );

        // 4. Do container
        let mut func_do = Function::main_empty();
        func_do.body = vec![Statement::new(
            30,
            StmtKind::Do {
                condition: "k > 0".into(),
                body: vec![make_assign(31, "k", "k - 1")],
            },
        )];
        let do_expanded = flowchart_content_size_with_collapsed(&func_do, 1.0, &empty);
        let do_collapsed =
            flowchart_content_size_with_collapsed(&func_do, 1.0, &HashSet::from([30]));
        assert!(
            do_collapsed.y < do_expanded.y,
            "Do collapsed height {} must be < expanded {}",
            do_collapsed.y,
            do_expanded.y
        );

        // 5. Recursive hidden child count & empty container guard
        let nested = Statement::new(
            40,
            StmtKind::If {
                condition: "a".into(),
                true_branch: vec![Statement::new(
                    41,
                    StmtKind::While {
                        condition: "b".into(),
                        body: vec![make_assign(42, "x", "1"), make_assign(43, "y", "2")],
                    },
                )],
                false_branch: vec![make_assign(44, "z", "3")],
            },
        );
        assert_eq!(count_children(&nested), 4);

        let empty_if = Statement::new(
            50,
            StmtKind::If {
                condition: "empty".into(),
                true_branch: Vec::new(),
                false_branch: Vec::new(),
            },
        );
        assert_eq!(count_children(&empty_if), 0);
        assert!(!is_stmt_collapsed(&empty_if, Some(&HashSet::from([50]))));
    }

    #[test]
    fn render_flowchart_with_overlays_handles_collapsed_and_diagnostics() {
        let mut func = Function::main_empty();
        func.body = vec![
            Statement::new(
                1,
                StmtKind::If {
                    condition: "x > 0".into(),
                    true_branch: vec![make_assign(2, "a", "1"), make_assign(3, "b", "2")],
                    false_branch: vec![make_assign(4, "c", "3")],
                },
            ),
            make_assign(5, "done", "1"),
        ];

        let palette = Palette::classic();
        let mut diag = HashMap::new();
        diag.insert(1, (false, "Condizione sempre vera".to_string()));
        diag.insert(5, (true, "Variabile non dichiarata".to_string()));

        let ctx = egui::Context::default();
        let mut expanded_h = 0.0_f32;
        let mut collapsed_h = 0.0_f32;

        let raw_input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(100.0, 100.0))),
            ..Default::default()
        };

        let _ = ctx.run(raw_input.clone(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let mut ds = CanvasDragState::default();
                let empty = HashSet::new();
                let overlays = CanvasOverlayOptions {
                    collapsed_blocks: Some(&empty),
                    diagnostics: Some(&diag),
                };
                let res = render_flowchart_with_overlays(
                    ui,
                    &func,
                    &palette,
                    1.0,
                    Some(1),
                    None,
                    None,
                    &mut ds,
                    &overlays,
                );
                expanded_h = res.base.content_size.y;
                assert!(res.toggle_collapse.is_none());
            });
        });

        let _ = ctx.run(raw_input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let mut ds = CanvasDragState::default();
                let collapsed = HashSet::from([1]);
                let overlays = CanvasOverlayOptions {
                    collapsed_blocks: Some(&collapsed),
                    diagnostics: Some(&diag),
                };
                let res = render_flowchart_with_overlays(
                    ui,
                    &func,
                    &palette,
                    1.0,
                    Some(1),
                    None,
                    None,
                    &mut ds,
                    &overlays,
                );
                collapsed_h = res.base.content_size.y;
                assert!(res.toggle_collapse.is_none());
            });
        });

        assert!(
            collapsed_h < expanded_h,
            "rendered collapsed content height {collapsed_h} must be < expanded {expanded_h}"
        );
    }

    #[test]
    fn exports_svg_with_file_io_blocks() {
        let mut p = Program::new();
        p.functions[0].body = vec![
            Statement::new(
                p.alloc_id(),
                StmtKind::Open {
                    expression: "\"dati.txt\"".into(),
                    mode: FileMode::Write,
                },
            ),
            Statement::new(
                p.alloc_id(),
                StmtKind::Write {
                    expression: "\"hello\"".into(),
                },
            ),
            Statement::new(
                p.alloc_id(),
                StmtKind::Read {
                    variable: "riga".into(),
                },
            ),
            Statement::new(p.alloc_id(), StmtKind::Close),
        ];
        let svg = export_function_svg(&p.functions[0], &Palette::classic(), false);
        assert!(svg.contains("Apri \"dati.txt\""));
        assert!(svg.contains("Scrivi file \"hello\""));
        assert!(svg.contains("Leggi file riga"));
        assert!(svg.contains("Chiudi file"));
    }
}
