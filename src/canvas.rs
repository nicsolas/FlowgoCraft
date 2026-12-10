use crate::model::{Function, InsertLocation, Statement, StmtKind};
use crate::theme::{color_to_hex, mix_color, BlockStyle, Palette};
use eframe::egui::{self, Align2, Color32, FontId, Mesh, Pos2, Rect, Shape, Stroke, Vec2};
use std::sync::{Mutex, OnceLock};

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
    let tex = ctx.load_texture("flowgocraft_bg_photo", color_image, egui::TextureOptions::LINEAR);
    *guard = Some((path.to_string(), tex.clone()));
    Some(tex)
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
        let max_line = text
            .lines()
            .map(|l| l.chars().count())
            .max()
            .unwrap_or(4) as f32;
        (max_line * char_w + 34.0 * self.zoom).clamp(112.0 * self.zoom, 360.0 * self.zoom)
    }
}

/// Misura una lista di istruzioni (compresi gli spazi per le frecce tra un blocco e l'altro).
fn measure_list(stmts: &[Statement], cfg: &LayoutConfig) -> Metrics {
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
        let m = measure_stmt(stmt, cfg);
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

fn measure_stmt(stmt: &Statement, cfg: &LayoutConfig) -> Metrics {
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
            let fm = measure_list(false_branch, cfg);
            let tm = measure_list(true_branch, cfg);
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
            let bm = measure_list(body, cfg);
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
            let bm = measure_list(body, cfg);
            let body_x = (hw + cfg.branch_gap + bm.left).max(hw + 52.0 * cfg.zoom);
            let total_h = cfg.junction_r * 2.0 + 12.0 * cfg.zoom + bm.height + 16.0 * cfg.zoom + hh;
            Metrics {
                left: hw,
                right: (body_x + bm.right).max(hw),
                height: total_h,
            }
        }
        StmtKind::Input { .. } | StmtKind::Output { .. } => {
            let half = w * 0.5 + 14.0 * cfg.zoom;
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

/// Disegna l'intero diagramma strutturato di una funzione e restituisce eventuali azioni utente.
#[allow(clippy::too_many_arguments)]
pub fn render_flowchart(
    ui: &mut egui::Ui,
    func: &Function,
    palette: &Palette,
    zoom: f32,
    selected_id: Option<usize>,
    executing_id: Option<usize>,
    error_id: Option<usize>,
) -> Vec<CanvasAction> {
    let cfg = LayoutConfig::new(zoom);
    let body_metrics = measure_list(&func.body, &cfg);
    let margin = 56.0 * zoom;
    let total_left = body_metrics.left.max(cfg.term_w * 0.5) + margin;
    let total_right = body_metrics.right.max(cfg.term_w * 0.5) + margin;
    let content_w = (total_left + total_right).max(ui.available_width());
    let content_h = (cfg.term_h * 2.0 + body_metrics.height + margin * 2.0).max(ui.available_height());

    let (canvas_rect, bg_resp) =
        ui.allocate_exact_size(Vec2::new(content_w, content_h), egui::Sense::click());
    let painter = ui.painter_at(canvas_rect);

    // Sfondo pulito + eventuale foto di sfondo dal tema
    painter.rect_filled(canvas_rect, 0.0, palette.page);
    if let Some(bg_path) = &palette.bg_image_path {
        if let Some(tex) = cached_bg_texture(ui.ctx(), bg_path) {
            let tint = Color32::from_white_alpha((palette.bg_opacity.clamp(0.0, 1.0) * 255.0) as u8);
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

    // Terminatore iniziale (Inizio / NomeFunzione)
    let start_rect = Rect::from_center_size(
        Pos2::new(spine_x, start_y + cfg.term_h * 0.5),
        Vec2::new(cfg.term_w.max(cfg.text_width(&func.display_header())), cfg.term_h),
    );
    draw_terminator(&painter, start_rect, &func.display_header(), palette, &cfg, false);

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
        &mut slots,
        &mut nodes,
    );

    // Terminatore finale (Fine / Ritorna ...)
    let end_label = func.display_footer();
    let end_rect = Rect::from_center_size(
        Pos2::new(spine_x, body_end_y + cfg.term_h * 0.5),
        Vec2::new(cfg.term_w.max(cfg.text_width(&end_label)), cfg.term_h),
    );
    draw_terminator(&painter, end_rect, &end_label, palette, &cfg, true);

    let mut actions = Vec::new();
    let pointer = ui.input(|i| i.pointer.hover_pos());

    // Hover e click sulle frecce (arancione al passaggio del mouse come in picture-3.jpg!)
    let mut hovered_slot: Option<usize> = None;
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

    if let Some(idx) = hovered_slot {
        let slot = &slots[idx];
        painter.line_segment([slot.p1, slot.p2], Stroke::new(3.2 * zoom, palette.hover_line));
        draw_arrowhead(&painter, slot.p2, Vec2::new(0.0, 1.0), palette.hover_line, zoom);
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

    // Interazione sui nodi
    let mut hit_node = false;
    for dn in &nodes {
        let resp = ui.interact(
            dn.rect,
            egui::Id::new(("fg_stmt", dn.id)),
            egui::Sense::click(),
        );
        if resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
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

    // Click sulla freccia evidenziata (tasto sinistro o destro)
    if !hit_node {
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

    actions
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
    slots: &mut Vec<ArrowSlot>,
    nodes: &mut Vec<DrawnNode>,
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
            slots,
            nodes,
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
    slots: &mut Vec<ArrowSlot>,
    nodes: &mut Vec<DrawnNode>,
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
                [Pos2::new(bar_x, rect.top()), Pos2::new(bar_x, rect.bottom())],
                Stroke::new(1.1 * cfg.zoom, border_col),
            );
            painter.line_segment(
                [Pos2::new(rect.left(), bar_y), Pos2::new(rect.right(), bar_y)],
                Stroke::new(1.1 * cfg.zoom, border_col),
            );
            painter.text(
                Pos2::new(rect.center().x + 3.0 * cfg.zoom, rect.center().y + 2.0 * cfg.zoom),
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
            painter.text(rect.center(), Align2::CENTER_CENTER, &label, cfg.font(), text_col);
            nodes.push(DrawnNode { id: stmt.id, rect });
            rect.bottom()
        }
        StmtKind::Input { .. } | StmtKind::Output { .. } => {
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
            painter.text(rect.center(), Align2::CENTER_CENTER, &label, cfg.font(), text_col);
            nodes.push(DrawnNode { id: stmt.id, rect });
            rect.bottom()
        }
        StmtKind::Call { .. } | StmtKind::TurtleForward { .. } | StmtKind::TurtleTurn { .. } | StmtKind::TurtleHome => {
            let rect = Rect::from_center_size(
                Pos2::new(spine_x, top_y + cfg.node_h * 0.5),
                Vec2::new(w + 16.0 * cfg.zoom, cfg.node_h),
            );
            draw_styled_rect(painter, rect, 0.0, fill, stroke, style);
            let inset = 8.0 * cfg.zoom;
            painter.line_segment(
                [Pos2::new(rect.left() + inset, rect.top()), Pos2::new(rect.left() + inset, rect.bottom())],
                Stroke::new(1.2 * cfg.zoom, border_col),
            );
            painter.line_segment(
                [Pos2::new(rect.right() - inset, rect.top()), Pos2::new(rect.right() - inset, rect.bottom())],
                Stroke::new(1.2 * cfg.zoom, border_col),
            );
            painter.text(rect.center(), Align2::CENTER_CENTER, &label, cfg.font(), text_col);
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
            let rect = Rect::from_center_size(Pos2::new(spine_x, top_y + bh * 0.5), Vec2::new(bw, bh));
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
            painter.text(rect.center(), Align2::CENTER_CENTER, &label, cfg.font(), text_col);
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

            let fm = measure_list(false_branch, cfg);
            let tm = measure_list(true_branch, cfg);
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
                slots,
                nodes,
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
                slots,
                nodes,
            );

            let join_y = f_end.max(t_end) + 18.0 * cfg.zoom;
            // Linee di chiusura verso il nodo circolare
            painter.line_segment([Pos2::new(fx, f_end), Pos2::new(fx, join_y)], line_stroke);
            painter.line_segment(
                [Pos2::new(fx, join_y), Pos2::new(spine_x - cfg.junction_r, join_y)],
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
                [Pos2::new(tx, join_y), Pos2::new(spine_x + cfg.junction_r, join_y)],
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

            let bm = measure_list(body, cfg);
            let body_x = spine_x + (hw + cfg.branch_gap + bm.left).max(hw + 52.0 * cfg.zoom);
            let body_start_y = top_y + hh + 12.0 * cfg.zoom;
            let line_stroke = Stroke::new(1.6 * cfg.zoom, palette.line);

            // Ramo Ripeti/Vero a destra
            painter.line_segment(
                [Pos2::new(center.x + hw, center.y), Pos2::new(body_x, center.y)],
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
                slots,
                nodes,
            );

            // Freccia di ritorno in su verso la base destra dell'esagono
            let return_y = body_end + 10.0 * cfg.zoom;
            let return_x = spine_x + 16.0 * cfg.zoom;
            painter.line_segment([Pos2::new(body_x, body_end), Pos2::new(body_x, return_y)], line_stroke);
            painter.line_segment(
                [Pos2::new(body_x, return_y), Pos2::new(return_x, return_y)],
                line_stroke,
            );
            let hex_bottom_y = center.y + hh * 0.5;
            painter.line_segment(
                [Pos2::new(return_x, return_y), Pos2::new(return_x, hex_bottom_y)],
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
            let line_stroke = Stroke::new(1.6 * cfg.zoom, palette.line);

            // Giunzione circolare superiore
            let j_center = Pos2::new(spine_x, top_y + cfg.junction_r);
            painter.circle_filled(j_center, cfg.junction_r, palette.loop_fill);
            painter.circle_stroke(
                j_center,
                cfg.junction_r,
                Stroke::new(1.4 * cfg.zoom, palette.loop_border),
            );

            let bm = measure_list(body, cfg);
            let body_x = spine_x + (hw + cfg.branch_gap + bm.left).max(hw + 52.0 * cfg.zoom);
            let body_start_y = j_center.y + cfg.junction_r + 12.0 * cfg.zoom;

            // Da giunzione -> corpo a destra -> esagono in basso
            painter.line_segment(
                [Pos2::new(j_center.x + cfg.junction_r, j_center.y), Pos2::new(body_x, j_center.y)],
                line_stroke,
            );
            painter.line_segment(
                [Pos2::new(body_x, j_center.y), Pos2::new(body_x, body_start_y)],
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
                slots,
                nodes,
            );

            let hex_center = Pos2::new(spine_x, body_end + 16.0 * cfg.zoom + hh * 0.5);
            painter.line_segment(
                [Pos2::new(body_x, body_end), Pos2::new(body_x, hex_center.y)],
                line_stroke,
            );
            painter.line_segment(
                [Pos2::new(body_x, hex_center.y), Pos2::new(hex_center.x + hw, hex_center.y)],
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
            painter.text(hex_center, Align2::CENTER_CENTER, &label, cfg.font(), text_col);
            let h_rect = Rect::from_center_size(hex_center, Vec2::new(hw * 2.0, hh));
            nodes.push(DrawnNode {
                id: stmt.id,
                rect: h_rect,
            });

            // Freccia Vero che torna su dalla sinistra dell'esagono alla giunzione
            let back_x = spine_x - hw - 18.0 * cfg.zoom;
            painter.line_segment(
                [Pos2::new(hex_center.x - hw, hex_center.y), Pos2::new(back_x, hex_center.y)],
                line_stroke,
            );
            painter.line_segment(
                [Pos2::new(back_x, hex_center.y), Pos2::new(back_x, j_center.y)],
                line_stroke,
            );
            painter.line_segment(
                [Pos2::new(back_x, j_center.y), Pos2::new(j_center.x - cfg.junction_r, j_center.y)],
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
                Pos2::new(hex_center.x - hw - 6.0 * cfg.zoom, hex_center.y - 10.0 * cfg.zoom),
                Align2::RIGHT_CENTER,
                "Vero",
                cfg.small_font(),
                palette.page_text,
            );
            painter.text(
                Pos2::new(spine_x + 8.0 * cfg.zoom, hex_center.y + hh * 0.5 + 10.0 * cfg.zoom),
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
        StmtKind::Input { .. } => (p.input, p.input_border, p.input_text),
        StmtKind::Output { .. } => (p.output, p.output_border, p.output_text),
        StmtKind::If { .. } => (p.decision, p.decision_border, p.decision_text),
        StmtKind::While { .. } | StmtKind::Do { .. } | StmtKind::For { .. } => {
            (p.loop_fill, p.loop_border, p.loop_text)
        }
        StmtKind::Call { .. }
        | StmtKind::TurtleForward { .. }
        | StmtKind::TurtleTurn { .. }
        | StmtKind::TurtleHome => (p.call_fill, p.call_border, p.call_text),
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
    let r = rounding.min(rect.width() * 0.5).min(rect.height() * 0.5).max(0.0);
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
        (Pos2::new(rect.right() - r, rect.top() + r), -std::f32::consts::FRAC_PI_2, 0.0_f32),
        (Pos2::new(rect.right() - r, rect.bottom() - r), 0.0_f32, std::f32::consts::FRAC_PI_2),
        (Pos2::new(rect.left() + r, rect.bottom() - r), std::f32::consts::FRAC_PI_2, std::f32::consts::PI),
        (Pos2::new(rect.left() + r, rect.top() + r), std::f32::consts::PI, std::f32::consts::TAU - std::f32::consts::FRAC_PI_2),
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
        StmtKind::Input { .. } => &palette.style_input,
        StmtKind::Output { .. } => &palette.style_output,
        StmtKind::If { .. } => &palette.style_decision,
        StmtKind::While { .. } | StmtKind::For { .. } | StmtKind::Do { .. } => &palette.style_loop,
        StmtKind::Call { .. }
        | StmtKind::TurtleForward { .. }
        | StmtKind::TurtleTurn { .. }
        | StmtKind::TurtleHome => &palette.style_call,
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
        "declare" => (palette.declare, palette.declare_border, palette.declare_text),
        "assign" => (palette.assign, palette.assign_border, palette.assign_text),
        "input" => (palette.input, palette.input_border, palette.input_text),
        "output" => (palette.output, palette.output_border, palette.output_text),
        "if" => (palette.decision, palette.decision_border, palette.decision_text),
        "while" | "for" | "do" => (palette.loop_fill, palette.loop_border, palette.loop_text),
        "call" | "turtle_fwd" | "turtle_turn" | "turtle_home" => {
            (palette.call_fill, palette.call_border, palette.call_text)
        }
        "comment" => (palette.comment_fill, palette.comment_border, palette.comment_text),
        "breakpoint" => (
            palette.breakpoint_fill,
            palette.breakpoint_border,
            palette.breakpoint_text,
        ),
        _ => (palette.terminator, palette.terminator_border, palette.terminator_text),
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
        "input" | "output" => {
            let s = 10.0;
            let pts = vec![
                Pos2::new(r.left() + s, r.top()),
                Pos2::new(r.right(), r.top()),
                Pos2::new(r.right() - s, r.bottom()),
                Pos2::new(r.left(), r.bottom()),
            ];
            painter.add(Shape::convex_polygon(pts, fill, stroke));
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
            draw_hexagon(painter, r.center(), r.width() * 0.5, r.height(), fill, stroke, &palette.style_loop);
        }
        "declare" => {
            painter.rect_filled(r, 0.0, fill);
            painter.rect_stroke(r, 0.0, stroke, egui::StrokeKind::Inside);
            painter.line_segment(
                [Pos2::new(r.left() + 6.0, r.top()), Pos2::new(r.left() + 6.0, r.bottom())],
                Stroke::new(1.0_f32, border),
            );
            painter.line_segment(
                [Pos2::new(r.left(), r.top() + 5.0), Pos2::new(r.right(), r.top() + 5.0)],
                Stroke::new(1.0_f32, border),
            );
        }
        "call" | "turtle_fwd" | "turtle_turn" | "turtle_home" => {
            painter.rect_filled(r, 0.0, fill);
            painter.rect_stroke(r, 0.0, stroke, egui::StrokeKind::Inside);
            painter.line_segment(
                [Pos2::new(r.left() + 6.0, r.top()), Pos2::new(r.left() + 6.0, r.bottom())],
                Stroke::new(1.0_f32, border),
            );
            painter.line_segment(
                [Pos2::new(r.right() - 6.0, r.top()), Pos2::new(r.right() - 6.0, r.bottom())],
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
// Esportazione vettoriale SVG (Manuale p. 22)
// =============================================================================

pub fn export_function_svg(func: &Function, palette: &Palette, transparent_bg: bool) -> String {
    let cfg = LayoutConfig::new(1.0);
    let bm = measure_list(&func.body, &cfg);
    let margin = 40.0;
    let total_left = bm.left.max(cfg.term_w * 0.5) + margin;
    let total_right = bm.right.max(cfg.term_w * 0.5) + margin;
    let width = total_left + total_right;
    let height = cfg.term_h * 2.0 + bm.height + margin * 2.0;

    let mut svg = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width:.0}\" height=\"{height:.0}\" viewBox=\"0 0 {width:.0} {height:.0}\">\n"
    );
    svg.push_str("<style>text { font-family: Arial, Helvetica, sans-serif; font-size: 13px; text-anchor: middle; dominant-baseline: central; }</style>\n");
    if !transparent_bg {
        svg.push_str(&format!(
            "<rect width=\"100%\" height=\"100%\" fill=\"{}\"/>\n",
            color_to_hex(palette.page)
        ));
    }

    let spine_x = total_left;
    let start_y = margin;
    let start_w = cfg.term_w.max(cfg.text_width(&func.display_header()));
    svg_terminator(&mut svg, spine_x, start_y, start_w, cfg.term_h, &func.display_header(), palette);
    let end_y = svg_list(&mut svg, &func.body, spine_x, start_y + cfg.term_h, &cfg, palette);
    let end_label = func.display_footer();
    let end_w = cfg.term_w.max(cfg.text_width(&end_label));
    svg_terminator(&mut svg, spine_x, end_y, end_w, cfg.term_h, &end_label, palette);
    svg.push_str("</svg>\n");
    svg
}

fn svg_esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn svg_terminator(svg: &mut String, cx: f32, top: f32, w: f32, h: f32, label: &str, p: &Palette) {
    let x = cx - w * 0.5;
    let r = h * 0.5;
    svg.push_str(&format!(
        "<rect x=\"{x:.1}\" y=\"{top:.1}\" width=\"{w:.1}\" height=\"{h:.1}\" rx=\"{r:.1}\" ry=\"{r:.1}\" fill=\"{}\" stroke=\"{}\" stroke-width=\"1.5\"/>\n",
        color_to_hex(p.terminator),
        color_to_hex(p.terminator_border)
    ));
    svg.push_str(&format!(
        "<text x=\"{cx:.1}\" y=\"{:.1}\" fill=\"{}\">{}</text>\n",
        top + h * 0.5,
        color_to_hex(p.terminator_text),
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
        y = svg_stmt(svg, stmt, spine_x, y, cfg, p);
    }
    svg_line(svg, spine_x, y, spine_x, y + cfg.v_gap, p.line);
    y + cfg.v_gap
}

fn svg_stmt(
    svg: &mut String,
    stmt: &Statement,
    spine_x: f32,
    top_y: f32,
    cfg: &LayoutConfig,
    p: &Palette,
) -> f32 {
    let label = stmt.display_text();
    let w = cfg.text_width(&label);
    let (fill, border, text_col) = stmt_colors(stmt, p);
    let fh = color_to_hex(fill);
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
                "<polygon points=\"{spine_x:.1},{top_y:.1} {:.1},{cy:.1} {spine_x:.1},{:.1} {:.1},{cy:.1}\" fill=\"{fh}\" stroke=\"{bh}\" stroke-width=\"1.5\"/>\n",
                spine_x + dw,
                top_y + dh,
                spine_x - dw
            ));
            svg.push_str(&format!(
                "<text x=\"{spine_x:.1}\" y=\"{cy:.1}\" fill=\"{th}\">{}</text>\n",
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
            let fe = svg_list(svg, false_branch, fx, by, cfg, p);
            let te = svg_list(svg, true_branch, tx, by, cfg, p);
            let jy = fe.max(te) + 18.0;
            svg_line(svg, fx, fe, fx, jy, p.line);
            svg_line(svg, fx, jy, spine_x - cfg.junction_r, jy, p.line);
            svg_line(svg, tx, te, tx, jy, p.line);
            svg_line(svg, tx, jy, spine_x + cfg.junction_r, jy, p.line);
            svg.push_str(&format!(
                "<circle cx=\"{spine_x:.1}\" cy=\"{jy:.1}\" r=\"{:.1}\" fill=\"{fh}\" stroke=\"{bh}\" stroke-width=\"1.5\"/>\n",
                cfg.junction_r
            ));
            jy + cfg.junction_r
        }
        StmtKind::While { body, .. } | StmtKind::For { body, .. } => {
            let hw = (w * 0.56).max(72.0);
            let hh = cfg.node_h;
            let cy = top_y + hh * 0.5;
            let tip = (hh * 0.45).min(hw * 0.35);
            svg.push_str(&format!(
                "<polygon points=\"{:.1},{top_y:.1} {:.1},{top_y:.1} {:.1},{cy:.1} {:.1},{:.1} {:.1},{:.1} {:.1},{cy:.1}\" fill=\"{fh}\" stroke=\"{bh}\" stroke-width=\"1.5\"/>\n",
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
                "<text x=\"{spine_x:.1}\" y=\"{cy:.1}\" fill=\"{th}\">{}</text>\n",
                svg_esc(&label)
            ));
            let bm = measure_list(body, cfg);
            let bx = spine_x + (hw + cfg.branch_gap + bm.left).max(hw + 52.0);
            let by = top_y + hh + 12.0;
            svg_line(svg, spine_x + hw, cy, bx, cy, p.line);
            svg_line(svg, bx, cy, bx, by, p.line);
            let be = svg_list(svg, body, bx, by, cfg, p);
            let ry = be + 10.0;
            let rx = spine_x + 16.0;
            svg_line(svg, bx, be, bx, ry, p.line);
            svg_line(svg, bx, ry, rx, ry, p.line);
            svg_line(svg, rx, ry, rx, top_y + hh, p.line);
            let ey = ry + 12.0;
            svg_line(svg, spine_x, top_y + hh, spine_x, ey, p.line);
            ey
        }
        StmtKind::Input { .. } | StmtKind::Output { .. } => {
            let s = 14.0;
            let tw = w + s * 2.0;
            let x = spine_x - tw * 0.5;
            svg.push_str(&format!(
                "<polygon points=\"{:.1},{top_y:.1} {:.1},{top_y:.1} {:.1},{:.1} {x:.1},{:.1}\" fill=\"{fh}\" stroke=\"{bh}\" stroke-width=\"1.5\"/>\n",
                x + s,
                x + tw,
                x + tw - s,
                top_y + cfg.node_h,
                top_y + cfg.node_h
            ));
            svg.push_str(&format!(
                "<text x=\"{spine_x:.1}\" y=\"{:.1}\" fill=\"{th}\">{}</text>\n",
                top_y + cfg.node_h * 0.5,
                svg_esc(&label)
            ));
            top_y + cfg.node_h
        }
        _ => {
            let x = spine_x - w * 0.5;
            svg.push_str(&format!(
                "<rect x=\"{x:.1}\" y=\"{top_y:.1}\" width=\"{w:.1}\" height=\"{:.1}\" fill=\"{fh}\" stroke=\"{bh}\" stroke-width=\"1.5\"/>\n",
                cfg.node_h
            ));
            svg.push_str(&format!(
                "<text x=\"{spine_x:.1}\" y=\"{:.1}\" fill=\"{th}\">{}</text>\n",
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
    }
}
