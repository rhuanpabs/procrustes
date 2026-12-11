//! Cores, fontes e estilo da janela.
//!
//! A paleta vem do ícone (vaso grego de figuras negras): fundo cor de tinta,
//! detalhes em terracota e texto cor de creme.

use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin, Shadow,
    Stroke, TextStyle, Theme,
};
use std::sync::Arc;

/// Fundo da janela.
pub const INK: Color32 = Color32::from_rgb(0x17, 0x12, 0x0F);
/// Fundo dos cartões.
pub const SURFACE: Color32 = Color32::from_rgb(0x21, 0x1A, 0x16);
/// Cartão em destaque (passando o mouse, botões).
pub const SURFACE_HI: Color32 = Color32::from_rgb(0x2C, 0x23, 0x1E);
/// Fundo de campos de texto.
pub const FIELD: Color32 = Color32::from_rgb(0x10, 0x0C, 0x0A);
/// Bordas e separadores.
pub const LINE: Color32 = Color32::from_rgb(0x3B, 0x2F, 0x28);
/// Texto principal.
pub const CREAM: Color32 = Color32::from_rgb(0xF4, 0xE6, 0xCB);
/// Texto secundário.
pub const SAND: Color32 = Color32::from_rgb(0xB9, 0xA6, 0x8D);
/// Texto apagado.
pub const DUST: Color32 = Color32::from_rgb(0x7E, 0x6E, 0x60);
/// Cor de destaque (terracota).
pub const CLAY: Color32 = Color32::from_rgb(0xE6, 0x8D, 0x52);
/// Terracota escura (fim do degradê do ícone).
pub const CLAY_DEEP: Color32 = Color32::from_rgb(0xAE, 0x4C, 0x1A);
/// Sucesso (verde-oliva).
pub const OLIVE: Color32 = Color32::from_rgb(0x9B, 0xC2, 0x6E);
/// Erro.
pub const BRICK: Color32 = Color32::from_rgb(0xE5, 0x5B, 0x4D);

pub const SEMIBOLD: &str = "semibold";
pub const BOLD: &str = "bold";

pub fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(SEMIBOLD.into()))
}

pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(BOLD.into()))
}

/// Inter (reduzida aos caracteres do português; veja `assets/fonts`), com as
/// fontes padrão do egui como reserva para qualquer outro caractere.
fn fonts() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    let faces: [(&str, &'static [u8]); 3] = [
        (
            "Inter-Regular",
            include_bytes!("../assets/fonts/Inter-Regular.ttf"),
        ),
        (
            "Inter-SemiBold",
            include_bytes!("../assets/fonts/Inter-SemiBold.ttf"),
        ),
        (
            "Inter-Bold",
            include_bytes!("../assets/fonts/Inter-Bold.ttf"),
        ),
    ];
    for (name, bytes) in faces {
        fonts
            .font_data
            .insert(name.to_owned(), Arc::new(FontData::from_static(bytes)));
    }
    let fallback = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    let family = |primary: &str| -> Vec<String> {
        std::iter::once(primary.to_owned())
            .chain(fallback.iter().cloned())
            .collect()
    };
    fonts
        .families
        .insert(FontFamily::Proportional, family("Inter-Regular"));
    fonts
        .families
        .insert(FontFamily::Name(SEMIBOLD.into()), family("Inter-SemiBold"));
    fonts
        .families
        .insert(FontFamily::Name(BOLD.into()), family("Inter-Bold"));
    fonts
}

fn widget(fill: Color32, stroke: Color32, text: Color32, radius: u8) -> egui::style::WidgetVisuals {
    egui::style::WidgetVisuals {
        bg_fill: fill,
        weak_bg_fill: fill,
        bg_stroke: Stroke::new(1.0, stroke),
        corner_radius: CornerRadius::same(radius),
        fg_stroke: Stroke::new(1.5, text),
        expansion: 0.0,
    }
}

fn style(style: &mut egui::Style) {
    use TextStyle::*;
    style.text_styles = [
        (Heading, FontId::new(22.0, FontFamily::Name(BOLD.into()))),
        (Body, FontId::new(14.0, FontFamily::Proportional)),
        (Button, FontId::new(13.5, FontFamily::Proportional)),
        (Small, FontId::new(12.0, FontFamily::Proportional)),
        (Monospace, FontId::new(13.0, FontFamily::Monospace)),
    ]
    .into();

    let s = &mut style.spacing;
    s.item_spacing = egui::vec2(8.0, 8.0);
    s.button_padding = egui::vec2(10.0, 5.0);
    s.interact_size = egui::vec2(32.0, 26.0);
    s.window_margin = Margin::same(14);
    // Barra de rolagem que ocupa espaço próprio, sem cobrir a borda dos cartões.
    s.scroll = egui::style::ScrollStyle {
        bar_inner_margin: 6.0,
        ..egui::style::ScrollStyle::solid()
    };

    let v = &mut style.visuals;
    *v = egui::Visuals::dark();
    v.panel_fill = INK;
    v.window_fill = SURFACE;
    v.window_stroke = Stroke::new(1.0, LINE);
    v.window_corner_radius = CornerRadius::same(12);
    v.window_shadow = Shadow {
        offset: [0, 8],
        blur: 24,
        spread: 0,
        color: Color32::from_black_alpha(140),
    };
    v.popup_shadow = Shadow {
        offset: [0, 4],
        blur: 12,
        spread: 0,
        color: Color32::from_black_alpha(120),
    };
    v.menu_corner_radius = CornerRadius::same(10);
    v.faint_bg_color = SURFACE;
    v.extreme_bg_color = FIELD;
    v.override_text_color = None;
    v.weak_text_color = Some(SAND);
    v.hyperlink_color = CLAY;
    v.warn_fg_color = CLAY;
    v.error_fg_color = BRICK;
    v.selection.bg_fill = CLAY_DEEP;
    v.selection.stroke = Stroke::new(1.0, CREAM);
    v.text_cursor.stroke = Stroke::new(2.0, CLAY);

    v.widgets.noninteractive = widget(SURFACE, LINE, CREAM, 8);
    v.widgets.inactive = widget(SURFACE_HI, LINE, CREAM, 8);
    v.widgets.hovered = widget(
        Color32::from_rgb(0x38, 0x2C, 0x25),
        Color32::from_rgb(0x5A, 0x45, 0x38),
        CREAM,
        8,
    );
    v.widgets.active = widget(CLAY_DEEP, CLAY, CREAM, 8);
    v.widgets.open = widget(SURFACE_HI, CLAY, CREAM, 8);
}

/// Aplica fontes e estilo. A janela usa sempre o tema escuro, mesmo com o
/// Windows no modo claro: as cores foram pensadas para ele.
pub fn install(ctx: &egui::Context) {
    ctx.set_fonts(fonts());
    ctx.set_theme(Theme::Dark);
    ctx.all_styles_mut(style);
}
