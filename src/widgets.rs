//! Peças desenhadas à mão: ícones, faixa de meandro, barra de progresso e a
//! ilustração da área de soltar. Desenhar evita depender de fontes de ícones.

use crate::theme::{CLAY, CREAM, DUST, LINE, SAND, SURFACE_HI};
use eframe::egui::{
    self, Color32, CornerRadius, FontId, Painter, Pos2, Rect, Response, Sense, Shape, Stroke,
    StrokeKind, Ui, Vec2, pos2, vec2,
};
use std::f32::consts::TAU;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Close,
    Check,
    Retry,
    Folder,
    Dash,
}

/// Desenha `icon` centralizado em `rect`.
pub fn paint_icon(painter: &Painter, rect: Rect, icon: Icon, color: Color32) {
    let s = rect.width().min(rect.height());
    let c = rect.center();
    let p = |x: f32, y: f32| pos2(c.x + (x - 0.5) * s, c.y + (y - 0.5) * s);
    let stroke = Stroke::new((s * 0.11).clamp(1.4, 2.2), color);
    match icon {
        Icon::Close => {
            painter.line_segment([p(0.3, 0.3), p(0.7, 0.7)], stroke);
            painter.line_segment([p(0.7, 0.3), p(0.3, 0.7)], stroke);
        }
        Icon::Check => {
            painter.add(Shape::line(
                vec![p(0.27, 0.53), p(0.43, 0.68), p(0.74, 0.35)],
                stroke,
            ));
        }
        Icon::Dash => {
            painter.line_segment([p(0.3, 0.5), p(0.7, 0.5)], stroke);
        }
        Icon::Retry => {
            let r = s * 0.24;
            let (start, end) = (-0.20 * TAU, 0.62 * TAU);
            let points: Vec<Pos2> = (0..=20)
                .map(|i| {
                    let a = start + (end - start) * i as f32 / 20.0;
                    c + vec2(a.cos(), a.sin()) * r
                })
                .collect();
            let tip = *points.last().unwrap();
            let tangent = vec2(-end.sin(), end.cos());
            let normal = vec2(end.cos(), end.sin());
            let h = s * 0.16;
            painter.add(Shape::line(points, stroke));
            painter.add(Shape::convex_polygon(
                vec![
                    tip + tangent * h,
                    tip - normal * h * 0.9,
                    tip + normal * h * 0.9,
                ],
                color,
                Stroke::NONE,
            ));
        }
        Icon::Folder => {
            let pts = vec![
                p(0.22, 0.30),
                p(0.42, 0.30),
                p(0.48, 0.37),
                p(0.78, 0.37),
                p(0.78, 0.72),
                p(0.22, 0.72),
            ];
            painter.add(Shape::closed_line(pts, stroke));
        }
    }
}

/// Botão só com ícone, com destaque ao passar o mouse.
pub fn icon_button(ui: &mut Ui, icon: Icon, tooltip: &str, hover_color: Color32) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::click());
    let response = response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(tooltip);
    if ui.is_rect_visible(rect) {
        let hovered = response.hovered();
        if hovered {
            ui.painter().rect_filled(rect, 7.0, SURFACE_HI);
        }
        let color = if hovered { hover_color } else { SAND };
        paint_icon(ui.painter(), rect.shrink(4.0), icon, color);
    }
    response
}

/// Etiqueta arredondada com texto (versão, contagem, redução).
pub fn pill(
    ui: &mut Ui,
    text: impl Into<String>,
    font: FontId,
    color: Color32,
    fill: Color32,
    stroke: Stroke,
) -> Response {
    let galley = ui.painter().layout_no_wrap(text.into(), font, color);
    let pad = vec2(7.0, 1.5);
    let size = galley.size() + pad * 2.0;
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    if ui.is_rect_visible(rect) {
        ui.painter()
            .rect(rect, size.y / 2.0, fill, stroke, StrokeKind::Inside);
        ui.painter().galley(rect.min + pad, galley, color);
    }
    response
}

/// Botão em forma de pílula, aceso quando `selected`.
pub fn chip(ui: &mut Ui, text: &str, selected: bool) -> Response {
    let color = if selected { CREAM } else { SAND };
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), FontId::proportional(12.5), color);
    let pad = vec2(10.0, 4.5);
    let size = galley.size() + pad * 2.0;
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    if ui.is_rect_visible(rect) {
        let (fill, stroke) = if selected {
            (CLAY.gamma_multiply(0.2), Stroke::new(1.0, CLAY))
        } else if response.hovered() {
            (SURFACE_HI, Stroke::new(1.0, SAND.gamma_multiply(0.5)))
        } else {
            (Color32::TRANSPARENT, Stroke::new(1.0, LINE))
        };
        ui.painter()
            .rect(rect, size.y / 2.0, fill, stroke, StrokeKind::Inside);
        ui.painter().galley(rect.min + pad, galley, color);
    }
    response
}

/// Selo redondo com um ícone (estado de um item da fila).
pub fn badge(ui: &mut Ui, icon: Icon, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::hover());
    let painter = ui.painter();
    painter.circle_filled(rect.center(), 13.0, color.gamma_multiply(0.16));
    paint_icon(painter, rect.shrink(4.0), icon, color);
}

/// Selo de item esperando: anel apagado.
pub fn badge_waiting(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::hover());
    ui.painter()
        .circle_stroke(rect.center(), 9.0, Stroke::new(1.5, DUST));
}

/// Selo de item rodando: um girador.
pub fn badge_spinner(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::hover());
    egui::Spinner::new()
        .size(18.0)
        .color(CLAY)
        .paint_at(ui, Rect::from_center_size(rect.center(), vec2(18.0, 18.0)));
}

/// Barra de progresso fina, com um brilho que corre sobre a parte cheia.
/// Ocupa a largura toda, menos `left` e `right`.
pub fn progress_bar(ui: &mut Ui, progress: f32, left: f32, right: f32) {
    let width = ui.available_width();
    let (row, _) = ui.allocate_exact_size(vec2(width, 6.0), Sense::hover());
    let rect = Rect::from_x_y_ranges(row.left() + left..=row.right() - right, row.y_range());
    if !ui.is_rect_visible(rect) {
        return;
    }
    let painter = ui.painter();
    let radius = CornerRadius::same(3);
    painter.rect_filled(rect, radius, Color32::from_rgb(0x33, 0x29, 0x23));
    let progress = progress.clamp(0.0, 1.0);
    if progress <= 0.0 {
        return;
    }
    let fill = Rect::from_min_size(
        rect.min,
        vec2((rect.width() * progress).max(rect.height()), rect.height()),
    );
    painter.rect_filled(fill, radius, CLAY);

    // O brilho dá a sensação de movimento entre uma atualização e outra.
    let time = ui.input(|i| i.time) as f32;
    let travel = fill.width() + 120.0;
    let x = fill.left() - 60.0 + (time * 140.0) % travel;
    for (w, alpha) in [(90.0, 18), (56.0, 22), (26.0, 30)] {
        let band = Rect::from_center_size(pos2(x, fill.center().y), vec2(w, fill.height()))
            .intersect(fill);
        if band.width() > 0.0 {
            painter.rect_filled(band, radius, Color32::from_white_alpha(alpha));
        }
    }
}

/// Faixa de meandro (grega), como a do ícone.
pub fn meander(ui: &mut Ui, height: f32, color: Color32) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    if !ui.is_rect_visible(rect) {
        return;
    }
    let painter = ui.painter();
    let stroke = Stroke::new(1.5, color);
    painter.hline(rect.x_range(), rect.top(), stroke);
    painter.hline(rect.x_range(), rect.bottom(), stroke);

    // Cada módulo é um gancho em espiral preso na linha de baixo.
    let inner = rect.shrink2(vec2(0.0, 4.0));
    let h = inner.height();
    let cell = h * 1.6;
    let count = ((rect.width() - h * 0.5) / cell).floor().max(1.0) as usize;
    let used = count as f32 * cell - (cell - h);
    let mut x = rect.center().x - used / 2.0;
    let y = |f: f32| inner.top() + f * h;
    for _ in 0..count {
        let px = |f: f32| x + f * h;
        painter.add(Shape::line(
            vec![
                pos2(px(0.0), rect.bottom()),
                pos2(px(0.0), y(0.0)),
                pos2(px(1.0), y(0.0)),
                pos2(px(1.0), y(1.0)),
                pos2(px(0.35), y(1.0)),
                pos2(px(0.35), y(0.45)),
                pos2(px(0.65), y(0.45)),
            ],
            stroke,
        ));
        x += cell;
    }
}

/// Pontos ao longo do contorno de um retângulo arredondado (fechado).
fn rounded_outline(rect: Rect, r: f32) -> Vec<Pos2> {
    let r = r.min(rect.width() / 2.0).min(rect.height() / 2.0);
    let corners = [
        (pos2(rect.right() - r, rect.top() + r), -0.25),
        (pos2(rect.right() - r, rect.bottom() - r), 0.0),
        (pos2(rect.left() + r, rect.bottom() - r), 0.25),
        (pos2(rect.left() + r, rect.top() + r), 0.5),
    ];
    let mut pts = Vec::new();
    for (center, start) in corners {
        for i in 0..=8 {
            let a = (start + 0.25 * i as f32 / 8.0) * TAU;
            pts.push(center + vec2(a.cos(), a.sin()) * r);
        }
    }
    pts.push(pts[0]);
    pts
}

/// Contorno tracejado de um retângulo arredondado; `offset` faz os traços andarem.
pub fn dashed_rect(painter: &Painter, rect: Rect, radius: f32, stroke: Stroke, offset: f32) {
    let pts = rounded_outline(rect, radius);
    painter.extend(Shape::dashed_line_with_offset(
        &pts,
        stroke,
        &[7.0],
        &[5.0],
        offset,
    ));
}

/// Seta cheia apontando para `dir` (±1 na horizontal), com a ponta em `tip`.
fn arrow(painter: &Painter, tip: Pos2, dir: f32, size: f32, color: Color32) {
    let head = size * 0.55;
    let shaft = size * 0.5;
    let half = size * 0.42;
    let base = tip.x - dir * head;
    painter.add(Shape::convex_polygon(
        vec![tip, pos2(base, tip.y - half), pos2(base, tip.y + half)],
        color,
        Stroke::NONE,
    ));
    let thick = size * 0.17;
    let x0 = base - dir * shaft;
    painter.rect_filled(
        Rect::from_x_y_ranges(
            x0.min(base + dir)..=x0.max(base + dir),
            (tip.y - thick)..=(tip.y + thick),
        ),
        1.0,
        color,
    );
}

/// O "vídeo apertado": um quadro com o símbolo de play entre duas setas que
/// se aproximam conforme `squeeze` vai de 0 a 1. `scale` 1 mede ~200 × 56.
pub fn drop_art(painter: &Painter, center: Pos2, scale: f32, squeeze: f32, accent: Color32) {
    let frame_w = (64.0 - 12.0 * squeeze) * scale;
    let frame_h = 44.0 * scale;
    let frame = Rect::from_center_size(center, vec2(frame_w, frame_h));
    painter.rect_filled(frame, 6.0 * scale, Color32::from_rgb(0x2A, 0x21, 0x1C));
    painter.rect_stroke(
        frame,
        6.0 * scale,
        Stroke::new(1.5 * scale, accent),
        egui::StrokeKind::Inside,
    );
    // Furinhos de filme em cima e embaixo.
    let holes = 5;
    let step = (frame_w - 16.0 * scale) / (holes - 1) as f32;
    for row in [frame.top() + 6.0 * scale, frame.bottom() - 6.0 * scale] {
        for i in 0..holes {
            let x = frame.left() + 8.0 * scale + step * i as f32;
            painter.rect_filled(
                Rect::from_center_size(pos2(x, row), Vec2::splat(3.5 * scale)),
                1.0,
                LINE,
            );
        }
    }
    let t = 9.0 * scale;
    painter.add(Shape::convex_polygon(
        vec![
            center + vec2(-t * 0.6, -t),
            center + vec2(t, 0.0),
            center + vec2(-t * 0.6, t),
        ],
        CREAM,
        Stroke::NONE,
    ));
    let gap = (22.0 - 14.0 * squeeze) * scale;
    let size = 30.0 * scale;
    arrow(
        painter,
        pos2(frame.left() - gap, center.y),
        1.0,
        size,
        accent,
    );
    arrow(
        painter,
        pos2(frame.right() + gap, center.y),
        -1.0,
        size,
        accent,
    );
}
