//! Janela do programa: arrastar vídeos, fila e progresso.

use crate::config::{self, Config, MAX_LIMIT_MB, MIN_LIMIT_MB};
use crate::eta::{Eta, format_remaining};
use crate::job::{Outcome, Status, SystemTrash, catch_panic, process_video};
use crate::queue::{Item, ItemState, Queue};
use crate::size::{format_mb, limit_bytes};
use crate::theme::{self, BRICK, CLAY, CREAM, DUST, INK, LINE, OLIVE, SAND, SURFACE, SURFACE_HI};
use crate::tools::{Tools, ToolsState};
use crate::widgets::{self, Icon};
use eframe::egui::{
    self, Align, Align2, Color32, FontId, Id, Layout, Margin, RichText, Sense, Stroke, TextFormat,
    TextureHandle, pos2, text::LayoutJob, vec2,
};
use std::ffi::OsString;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// Limites prontos para escolher com um clique, em MB.
pub const LIMIT_PRESETS: [f64; 5] = [10.0, 25.0, 50.0, 100.0, 500.0];

/// Extensões oferecidas na janela "Abrir".
pub const VIDEO_EXTENSIONS: [&str; 16] = [
    "mp4", "mov", "mkv", "webm", "avi", "m4v", "wmv", "flv", "ts", "mts", "m2ts", "3gp", "mpg",
    "mpeg", "ogv", "gif",
];

enum WorkerMsg {
    Status(u64, Status),
    Outcome(u64, Outcome),
}

/// O que o usuário pediu num item da lista (aplicado depois de desenhar).
enum Action {
    Cancel,
    Remove(u64),
    Retry(u64),
    Reveal(PathBuf),
}

struct App {
    queue: Queue,
    limit_mb: f64,
    config_path: Option<PathBuf>,
    tools: ToolsState,
    tx: Sender<WorkerMsg>,
    rx: Receiver<WorkerMsg>,
    running: Option<JoinHandle<()>>,
    cancel: Arc<AtomicBool>,
    eta: Eta,
    logo: Option<TextureHandle>,
    title: String,
    /// Havia trabalho no quadro anterior (para avisar quando a fila esvazia).
    was_busy: bool,
}

impl App {
    fn new() -> App {
        let config_path = config::default_path();
        let limit_mb = config_path
            .as_deref()
            .map(config::load_from)
            .unwrap_or_default()
            .limit_mb;
        let (tx, rx) = channel();
        App {
            queue: Queue::default(),
            limit_mb,
            config_path,
            tools: ToolsState::start(Tools::locate),
            tx,
            rx,
            running: None,
            cancel: Arc::new(AtomicBool::new(false)),
            eta: Eta::default(),
            logo: None,
            title: String::new(),
            was_busy: false,
        }
    }

    fn receive(&mut self) {
        while let Ok(msg) = self.rx.try_recv() {
            match msg {
                WorkerMsg::Status(id, status) => {
                    if let Status::Encoding { attempt, progress } = status {
                        self.eta.update(id, attempt, progress, Instant::now());
                    }
                    self.queue.set_status(id, status);
                }
                WorkerMsg::Outcome(id, outcome) => {
                    self.queue.apply_outcome(id, outcome);
                    if let Some(handle) = self.running.take() {
                        let _ = handle.join();
                    }
                    // O trabalho acabou: um "cancelar" pendente não vale para o próximo.
                    self.cancel.store(false, Ordering::SeqCst);
                }
            }
        }
    }

    fn dispatch(&mut self, ctx: &egui::Context) {
        if self.running.is_some() {
            return;
        }
        let tools = match &self.tools {
            ToolsState::Ready(t) => Arc::clone(t),
            // Os vídeos esperam "na fila" até o FFmpeg ficar pronto.
            ToolsState::Loading(_) => return,
            ToolsState::Failed(msg) => {
                let msg = msg.clone();
                self.queue.fail_queued(&msg);
                return;
            }
        };
        let Some((id, path)) = self.queue.next_queued() else {
            return;
        };
        self.queue.set_status(id, Status::Analyzing);
        let limit = limit_bytes(self.limit_mb);
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        let cancel = Arc::clone(&self.cancel);
        self.running = Some(std::thread::spawn(move || {
            let send = |msg: WorkerMsg| {
                let _ = tx.send(msg);
                ctx.request_repaint();
            };
            let outcome = catch_panic(|| {
                process_video(&path, limit, &tools, &SystemTrash, &cancel, &mut |s| {
                    send(WorkerMsg::Status(id, s))
                })
            });
            send(WorkerMsg::Outcome(id, outcome));
        }));
    }

    fn save_limit(&self) {
        if let Some(path) = &self.config_path {
            let _ = config::save_to(
                path,
                &Config {
                    limit_mb: self.limit_mb,
                },
            );
        }
    }

    /// Janela "Abrir" para escolher vídeos.
    fn pick_videos(&mut self, frame: &eframe::Frame) {
        let picked = rfd::FileDialog::new()
            .set_title("Escolher vídeos")
            .add_filter("Vídeos", &VIDEO_EXTENSIONS)
            .add_filter("Todos os arquivos", &["*"])
            .set_parent(frame)
            .pick_files();
        for path in picked.unwrap_or_default() {
            self.queue.add(path);
        }
    }

    /// O título da janela (e da barra de tarefas) mostra o progresso.
    fn update_title(&mut self, ctx: &egui::Context) {
        let title = match self.queue.running().map(|i| &i.state) {
            Some(ItemState::Encoding { progress, .. }) => {
                format!("{:.0}% · Procrustes", progress * 100.0)
            }
            Some(_) => "Analisando… · Procrustes".to_string(),
            None => format!("Procrustes v{}", env!("CARGO_PKG_VERSION")),
        };
        if title != self.title {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));
            self.title = title;
        }
    }

    /// Pisca o ícone na barra de tarefas quando a fila termina com a janela
    /// em segundo plano.
    fn notify_when_done(&mut self, ctx: &egui::Context) {
        let summary = self.queue.summary();
        let busy = summary.running + summary.waiting > 0;
        if self.was_busy && !busy && !ctx.input(|i| i.focused) {
            ctx.send_viewport_cmd(egui::ViewportCommand::RequestUserAttention(
                egui::UserAttentionType::Informational,
            ));
        }
        self.was_busy = busy;
    }

    fn header(&self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(44.0, 44.0), Sense::hover());
            if let Some(logo) = &self.logo {
                ui.painter().image(
                    logo.id(),
                    rect,
                    egui::Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                    Color32::WHITE,
                );
            }
            ui.add_space(4.0);
            ui.vertical(|ui| {
                ui.add_space(2.0);
                let mut job = LayoutJob::default();
                job.append(
                    "PROCRUSTES",
                    0.0,
                    TextFormat {
                        font_id: theme::bold(19.0),
                        color: CREAM,
                        extra_letter_spacing: 2.5,
                        ..Default::default()
                    },
                );
                ui.label(job);
                ui.add_space(-6.0);
                ui.label(
                    RichText::new("Encolhe vídeos até caberem no Discord")
                        .size(12.5)
                        .color(SAND),
                );
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                widgets::pill(
                    ui,
                    format!("v{}", env!("CARGO_PKG_VERSION")),
                    FontId::proportional(11.5),
                    DUST,
                    SURFACE,
                    Stroke::new(1.0, LINE),
                );
            });
        });
        ui.add_space(12.0);
        widgets::meander(ui, 20.0, CLAY.gamma_multiply(0.42));
    }

    fn tools_failed_banner(&self, ui: &mut egui::Ui) {
        let ToolsState::Failed(msg) = &self.tools else {
            return;
        };
        egui::Frame::new()
            .fill(BRICK.gamma_multiply(0.12))
            .stroke(Stroke::new(1.0, BRICK.gamma_multiply(0.6)))
            .corner_radius(10.0)
            .inner_margin(Margin::symmetric(14, 10))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal(|ui| {
                    widgets::badge(ui, Icon::Close, BRICK);
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new("O FFmpeg não está disponível")
                                .font(theme::semibold(14.0))
                                .color(CREAM),
                        );
                        ui.label(RichText::new(msg).size(12.5).color(SAND));
                    });
                });
            });
        ui.add_space(10.0);
    }

    fn drop_zone(&mut self, ui: &mut egui::Ui, frame: &eframe::Frame) {
        let ctx = ui.ctx().clone();
        let empty = self.queue.items().is_empty();
        let height = ctx.animate_value_with_time(
            Id::unique("altura_area"),
            if empty { 210.0 } else { 84.0 },
            0.25,
        );
        let width = ui.available_width();
        let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
        let response = response
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text("Clique para escolher vídeos (Ctrl+O)");
        let dragging = ctx.input(|i| !i.raw.hovered_files.is_empty());
        let hot = ctx.animate_bool_with_time(
            Id::unique("area_quente"),
            dragging || response.hovered(),
            0.18,
        );
        let painter = ui.painter_at(rect.expand(2.0));
        let fill = lerp_color(SURFACE, SURFACE_HI, hot);
        painter.rect_filled(rect, 14.0, fill);
        let border = lerp_color(Color32::from_rgb(0x55, 0x44, 0x39), CLAY, hot);
        let time = ctx.input(|i| i.time) as f32;
        let offset = if dragging { time * 24.0 } else { 0.0 };
        widgets::dashed_rect(
            &painter,
            rect.shrink(1.0),
            14.0,
            Stroke::new(1.5, border),
            offset,
        );
        if dragging {
            ctx.request_repaint();
        }
        let accent = lerp_color(SAND, CLAY, hot);

        // Entre o modo grande (fila vazia) e o compacto, conforme a altura anima.
        let big = ((height - 84.0) / (210.0 - 84.0)).clamp(0.0, 1.0);
        if big > 0.5 {
            let alpha = (big - 0.5) * 2.0;
            let art_center = pos2(rect.center().x, rect.top() + height * 0.36);
            widgets::drop_art(&painter, art_center, 1.0, hot, accent.gamma_multiply(alpha));
            painter.text(
                pos2(rect.center().x, rect.top() + height * 0.62),
                Align2::CENTER_CENTER,
                "Arraste vídeos para cá",
                theme::semibold(20.0),
                CREAM.gamma_multiply(alpha),
            );
            painter.text(
                pos2(rect.center().x, rect.top() + height * 0.62 + 26.0),
                Align2::CENTER_CENTER,
                "ou clique para escolher",
                FontId::proportional(13.5),
                SAND.gamma_multiply(alpha),
            );
            painter.text(
                pos2(rect.center().x, rect.bottom() - 20.0),
                Align2::CENTER_CENTER,
                "O original vai para a Lixeira e o vídeo comprimido fica no lugar, com o mesmo nome.",
                FontId::proportional(12.0),
                DUST.gamma_multiply(alpha),
            );
        } else {
            let alpha = (0.5 - big) * 2.0;
            let art_center = pos2(rect.left() + 82.0, rect.center().y);
            widgets::drop_art(
                &painter,
                art_center,
                0.62,
                hot,
                accent.gamma_multiply(alpha),
            );
            let x = rect.left() + 160.0;
            painter.text(
                pos2(x, rect.center().y - 9.0),
                Align2::LEFT_CENTER,
                "Arraste mais vídeos ou clique para escolher",
                theme::semibold(15.0),
                CREAM.gamma_multiply(alpha),
            );
            painter.text(
                pos2(x, rect.center().y + 11.0),
                Align2::LEFT_CENTER,
                "O original vai para a Lixeira; o comprimido fica no lugar.",
                FontId::proportional(12.0),
                DUST.gamma_multiply(alpha),
            );
        }

        if response.clicked() {
            self.pick_videos(frame);
        }
    }

    fn limit_row(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("Limite por vídeo").color(SAND));
            ui.add_space(2.0);
            let response = ui
                .scope(|ui| {
                    // Com cara de campo de texto, para não parecer mais um atalho.
                    let w = &mut ui.visuals_mut().widgets;
                    for (state, stroke) in [
                        (&mut w.inactive, CLAY.gamma_multiply(0.55)),
                        (&mut w.hovered, CLAY),
                        (&mut w.active, CLAY),
                    ] {
                        state.weak_bg_fill = theme::FIELD;
                        state.bg_fill = theme::FIELD;
                        state.bg_stroke = Stroke::new(1.0, stroke);
                        state.expansion = 0.0;
                    }
                    ui.spacing_mut().interact_size.x = 76.0;
                    ui.add(
                        egui::DragValue::new(&mut self.limit_mb)
                            .range(MIN_LIMIT_MB..=MAX_LIMIT_MB)
                            .speed(0.5)
                            .max_decimals(1)
                            .suffix(" MB")
                            .custom_formatter(|v, _| {
                                format!("{v:.1}").replace(".0", "").replace('.', ",")
                            })
                            .custom_parser(|s| {
                                s.trim()
                                    .trim_end_matches("MB")
                                    .trim()
                                    .replace(',', ".")
                                    .parse()
                                    .ok()
                            }),
                    )
                })
                .inner
                .on_hover_text("Arraste para os lados ou clique duas vezes para digitar");
            let mut changed = response.changed();
            ui.add_space(6.0);
            for preset in LIMIT_PRESETS {
                let selected = (self.limit_mb - preset).abs() < 0.05;
                if widgets::chip(ui, &format!("{preset:.0} MB"), selected).clicked() && !selected {
                    self.limit_mb = preset;
                    changed = true;
                }
            }
            if changed {
                self.save_limit();
            }
        });
    }

    fn queue_header(&mut self, ui: &mut egui::Ui) {
        let summary = self.queue.summary();
        ui.horizontal(|ui| {
            let mut job = LayoutJob::default();
            job.append(
                "FILA",
                0.0,
                TextFormat {
                    font_id: theme::semibold(11.5),
                    color: DUST,
                    extra_letter_spacing: 1.6,
                    ..Default::default()
                },
            );
            ui.label(job);
            let count = self.queue.items().len();
            if count > 0 {
                widgets::pill(
                    ui,
                    count.to_string(),
                    theme::semibold(11.0),
                    SAND,
                    SURFACE_HI,
                    Stroke::NONE,
                );
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if summary.finished() > 0 {
                    let button = egui::Button::new(
                        RichText::new("Limpar concluídos").size(12.5).color(SAND),
                    )
                    .frame_when_inactive(false)
                    .corner_radius(8.0);
                    if ui.add(button).clicked() {
                        self.queue.clear_finished();
                    }
                }
            });
        });
    }

    fn list(&mut self, ui: &mut egui::Ui) {
        if self.queue.items().is_empty() {
            ui.add_space(18.0);
            ui.vertical_centered(|ui| {
                ui.label(RichText::new("Nenhum vídeo na fila.").color(DUST));
            });
            return;
        }
        let now = Instant::now();
        let waiting_tools = matches!(self.tools, ToolsState::Loading(_));
        let mut actions = Vec::new();
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for item in self.queue.items() {
                    item_card(ui, item, &self.eta, now, waiting_tools, &mut actions);
                    ui.add_space(6.0);
                }
            });
        for action in actions {
            match action {
                Action::Cancel => self.cancel.store(true, Ordering::SeqCst),
                Action::Remove(id) => {
                    self.queue.remove(id);
                }
                Action::Retry(id) => {
                    self.queue.retry(id);
                }
                Action::Reveal(path) => {
                    let _ = crate::reveal::reveal(&path);
                }
            }
        }
    }

    fn status_bar(&self, ui: &mut egui::Ui) {
        let summary = self.queue.summary();
        ui.horizontal(|ui| {
            match &self.tools {
                ToolsState::Loading(_) => {
                    ui.add(egui::Spinner::new().size(13.0).color(CLAY));
                    status_text(ui, "Preparando o FFmpeg… (só demora na primeira vez)", SAND);
                }
                ToolsState::Failed(_) => {
                    dot(ui, BRICK);
                    status_text(ui, "FFmpeg indisponível", BRICK);
                }
                ToolsState::Ready(_) => {
                    let mut parts = Vec::new();
                    if summary.running > 0 {
                        parts.push("comprimindo".to_string());
                    }
                    if summary.waiting > 0 {
                        parts.push(format!("{} na fila", summary.waiting));
                    }
                    if summary.done > 0 {
                        parts.push(plural(summary.done, "pronto", "prontos"));
                    }
                    if summary.already_fit > 0 {
                        parts.push(format!(
                            "{} já cabia{}",
                            summary.already_fit,
                            if summary.already_fit == 1 { "" } else { "m" }
                        ));
                    }
                    if summary.failed > 0 {
                        parts.push(format!("{} com erro", summary.failed));
                    }
                    if summary.cancelled > 0 {
                        parts.push(plural(summary.cancelled, "cancelado", "cancelados"));
                    }
                    let busy = summary.running + summary.waiting > 0;
                    dot(ui, if busy { CLAY } else { OLIVE });
                    if parts.is_empty() {
                        status_text(ui, "Pronto para comprimir", SAND);
                    } else {
                        status_text(ui, &parts.join(" · "), SAND);
                    }
                }
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if summary.saved_bytes > 0 {
                    ui.label(
                        RichText::new(format_mb(summary.saved_bytes))
                            .font(theme::semibold(12.5))
                            .color(OLIVE),
                    );
                    status_text(ui, "economizados:", DUST);
                }
            });
        });
    }

    /// Ao arrastar arquivos sobre a janela, cobre tudo com um convite para soltar.
    fn drop_overlay(&self, ctx: &egui::Context) {
        let dragging = ctx.input(|i| !i.raw.hovered_files.is_empty());
        let t = ctx.animate_bool_with_time(Id::unique("cobertura"), dragging, 0.15);
        if t <= 0.0 {
            return;
        }
        let screen = ctx.content_rect();
        let painter = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            Id::unique("cobertura_soltar"),
        ));
        painter.rect_filled(screen, 0.0, INK.gamma_multiply(0.86 * t));
        let time = ctx.input(|i| i.time) as f32;
        widgets::dashed_rect(
            &painter,
            screen.shrink(12.0),
            18.0,
            Stroke::new(2.0, CLAY.gamma_multiply(t)),
            time * 24.0,
        );
        let c = screen.center();
        widgets::drop_art(
            &painter,
            c - vec2(0.0, 30.0),
            1.3,
            1.0,
            CLAY.gamma_multiply(t),
        );
        painter.text(
            c + vec2(0.0, 40.0),
            Align2::CENTER_CENTER,
            "Solte para comprimir",
            theme::bold(24.0),
            CREAM.gamma_multiply(t),
        );
        let count = ctx.input(|i| i.raw.hovered_files.len());
        if count > 1 {
            painter.text(
                c + vec2(0.0, 70.0),
                Align2::CENTER_CENTER,
                format!("{count} arquivos"),
                FontId::proportional(14.0),
                SAND.gamma_multiply(t),
            );
        }
        if dragging {
            ctx.request_repaint();
        }
    }
}

fn plural(n: usize, singular: &str, plural: &str) -> String {
    format!("{n} {}", if n == 1 { singular } else { plural })
}

fn status_text(ui: &mut egui::Ui, text: &str, color: Color32) {
    ui.label(RichText::new(text).size(12.5).color(color));
}

fn dot(ui: &mut egui::Ui, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(vec2(10.0, 14.0), Sense::hover());
    ui.painter().circle_filled(rect.center(), 3.5, color);
}

fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let mix = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_unmultiplied(
        mix(a.r(), b.r()),
        mix(a.g(), b.g()),
        mix(a.b(), b.b()),
        mix(a.a(), b.a()),
    )
}

/// Percentual de redução, como "−62%".
pub fn reduction_label(before: u64, after: u64) -> String {
    if before == 0 {
        return String::new();
    }
    let pct = (1.0 - after as f64 / before as f64) * 100.0;
    format!("−{:.0}%", pct.max(0.0))
}

/// Texto de detalhe de um item sendo comprimido.
pub fn encoding_detail(progress: f32, attempt: u32, remaining: Option<Duration>) -> String {
    let mut text = format!("comprimindo {:.0}%", progress * 100.0);
    if progress < 0.5 {
        text.push_str(" · 1ª passada");
    } else if let Some(left) = remaining {
        text.push_str(&format!(" · faltam {}", format_remaining(left)));
    }
    if attempt > 1 {
        text.push_str(&format!(" · tentativa {attempt}"));
    }
    text
}

fn item_card(
    ui: &mut egui::Ui,
    item: &Item,
    eta: &Eta,
    now: Instant,
    waiting_tools: bool,
    actions: &mut Vec<Action>,
) {
    let running = item.state.is_running();
    let stroke = if running {
        Stroke::new(1.0, CLAY.gamma_multiply(0.55))
    } else {
        Stroke::new(1.0, LINE)
    };
    egui::Frame::new()
        .fill(SURFACE)
        .stroke(stroke)
        .corner_radius(12.0)
        .inner_margin(Margin {
            left: 10,
            right: 8,
            top: 9,
            bottom: 9,
        })
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            egui::Sides::new()
                .shrink_left()
                .truncate()
                .height(40.0)
                .show(
                    ui,
                    |ui| {
                        ui.spacing_mut().item_spacing.x = 10.0;
                        match &item.state {
                            ItemState::Queued => widgets::badge_waiting(ui),
                            ItemState::Analyzing | ItemState::Encoding { .. } => {
                                widgets::badge_spinner(ui)
                            }
                            ItemState::Done { .. } => widgets::badge(ui, Icon::Check, OLIVE),
                            ItemState::AlreadyFits { .. } => widgets::badge(ui, Icon::Check, SAND),
                            ItemState::Failed(_) => widgets::badge(ui, Icon::Close, BRICK),
                            ItemState::Cancelled => widgets::badge(ui, Icon::Dash, SAND),
                        }
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 3.0;
                            ui.add(
                                egui::Label::new(
                                    RichText::new(&item.name)
                                        .font(theme::semibold(14.0))
                                        .color(CREAM),
                                )
                                .truncate(),
                            )
                            .on_hover_text(item.path.display().to_string());
                            item_detail(ui, item, eta, now, waiting_tools);
                        });
                    },
                    |ui| {
                        ui.spacing_mut().item_spacing.x = 2.0;
                        item_buttons(ui, item, actions);
                    },
                );
            if let ItemState::Encoding { progress, .. } = item.state {
                ui.add_space(6.0);
                // Alinhada com o nome do arquivo (depois do selo).
                widgets::progress_bar(ui, progress, 36.0, 10.0);
                ui.add_space(2.0);
                ui.ctx().request_repaint_after(Duration::from_millis(33));
            }
        });
}

/// Botões à direita de um item, conforme o estado dele.
fn item_buttons(ui: &mut egui::Ui, item: &Item, actions: &mut Vec<Action>) {
    match &item.state {
        ItemState::Queued => {
            if widgets::icon_button(ui, Icon::Close, "Tirar da fila", BRICK).clicked() {
                actions.push(Action::Remove(item.id));
            }
        }
        ItemState::Analyzing | ItemState::Encoding { .. } => {
            let tip = "Cancelar (o original não é alterado)";
            if widgets::icon_button(ui, Icon::Close, tip, BRICK).clicked() {
                actions.push(Action::Cancel);
            }
        }
        ItemState::Done { .. } | ItemState::AlreadyFits { .. } => {
            if widgets::icon_button(ui, Icon::Close, "Tirar da lista", CREAM).clicked() {
                actions.push(Action::Remove(item.id));
            }
            if widgets::icon_button(ui, Icon::Folder, "Mostrar na pasta", CREAM).clicked() {
                actions.push(Action::Reveal(item.path.clone()));
            }
        }
        ItemState::Failed(_) | ItemState::Cancelled => {
            if widgets::icon_button(ui, Icon::Close, "Tirar da lista", CREAM).clicked() {
                actions.push(Action::Remove(item.id));
            }
            if widgets::icon_button(ui, Icon::Retry, "Tentar de novo", CLAY).clicked() {
                actions.push(Action::Retry(item.id));
            }
        }
    }
}

fn item_detail(ui: &mut egui::Ui, item: &Item, eta: &Eta, now: Instant, waiting_tools: bool) {
    let small = |text: String, color: Color32| RichText::new(text).size(12.5).color(color);
    let size = format_mb(item.size);
    match &item.state {
        ItemState::Queued => {
            let note = if waiting_tools {
                "esperando o FFmpeg"
            } else {
                "na fila"
            };
            ui.label(small(format!("{size} · {note}"), DUST));
        }
        ItemState::Analyzing => {
            ui.label(small(format!("{size} · analisando…"), SAND));
        }
        ItemState::Encoding { attempt, progress } => {
            let left = eta.remaining(item.id, *attempt, now);
            let detail = encoding_detail(*progress, *attempt, left);
            ui.label(small(format!("{size} · {detail}"), SAND));
        }
        ItemState::Done { before, after } => {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                ui.label(small(
                    format!("{} → {}", format_mb(*before), format_mb(*after)),
                    SAND,
                ));
                widgets::pill(
                    ui,
                    reduction_label(*before, *after),
                    theme::semibold(11.0),
                    OLIVE,
                    OLIVE.gamma_multiply(0.16),
                    Stroke::NONE,
                );
            });
        }
        ItemState::AlreadyFits { size } => {
            ui.label(small(
                format!("{} · já cabe no limite, não mexi", format_mb(*size)),
                DUST,
            ));
        }
        ItemState::Failed(msg) => {
            ui.add(egui::Label::new(small(msg.clone(), BRICK)).wrap());
        }
        ItemState::Cancelled => {
            ui.label(small(
                "cancelado · o original não foi alterado".to_string(),
                DUST,
            ));
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.receive();
        self.tools.poll();
        let dropped: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .map(|f| f.path().to_path_buf())
                .collect()
        });
        for path in dropped {
            self.queue.add(path);
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::O)) {
            self.pick_videos(frame);
        }
        self.dispatch(&ctx);
        self.update_title(&ctx);
        self.notify_when_done(&ctx);
        if matches!(self.tools, ToolsState::Loading(_)) {
            // A thread não tem como acordar a janela: confere de novo logo.
            ctx.request_repaint_after(Duration::from_millis(100));
        }

        egui::Panel::top("cabecalho")
            .frame(egui::Frame::new().fill(INK).inner_margin(Margin {
                left: 20,
                right: 20,
                top: 16,
                bottom: 4,
            }))
            .show_separator_line(false)
            .show(ui, |ui| self.header(ui));
        egui::Panel::bottom("status")
            .frame(
                egui::Frame::new()
                    .fill(SURFACE)
                    .inner_margin(Margin::symmetric(20, 7)),
            )
            .show_separator_line(true)
            .show(ui, |ui| self.status_bar(ui));
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(INK).inner_margin(Margin {
                left: 20,
                right: 20,
                top: 14,
                bottom: 10,
            }))
            .show(ui, |ui| {
                self.tools_failed_banner(ui);
                self.drop_zone(ui, frame);
                ui.add_space(12.0);
                self.limit_row(ui);
                ui.add_space(14.0);
                self.queue_header(ui);
                ui.add_space(4.0);
                self.list(ui);
            });
        self.drop_overlay(&ctx);
    }
}

impl Drop for App {
    /// Ao fechar a janela: cancela a compressão em andamento e espera o
    /// FFmpeg ser encerrado e o arquivo temporário ser apagado. Se o FFmpeg
    /// embutido ainda estiver sendo extraído, espera terminar (uma extração
    /// pela metade deixaria uma pasta temporária para trás).
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::SeqCst);
        if let Some(handle) = self.running.take() {
            let _ = handle.join();
        }
        self.tools.wait();
    }
}

/// Arquivos passados na linha de comando (por exemplo, vídeos arrastados
/// para cima do ícone do `.exe`). Ignora o nome do programa e as opções.
/// Recebe `OsString` porque um nome de arquivo pode não ser Unicode válido.
pub fn startup_paths(args: impl Iterator<Item = OsString>) -> Vec<PathBuf> {
    args.skip(1)
        .filter(|a| !a.as_encoded_bytes().starts_with(b"--"))
        .map(PathBuf::from)
        .collect()
}

/// Texto mostrado quando a janela não abre (driver de vídeo sem OpenGL,
/// área de trabalho remota...).
pub fn window_error_message(err: &dyn std::fmt::Display) -> String {
    format!("Não consegui abrir a janela.\n\n{err}\n\nTente atualizar o driver da placa de vídeo.")
}

/// Mostra um erro numa caixa de mensagem. O `.exe` não tem console: sem isso
/// o programa fecharia sem dizer nada.
pub fn show_error(text: &str) {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW};
        let wide = |s: &str| -> Vec<u16> { s.encode_utf16().chain(std::iter::once(0)).collect() };
        let (text, title) = (wide(text), wide("Procrustes"));
        // SAFETY: as duas strings terminam em zero e vivem até o fim da chamada.
        unsafe {
            MessageBoxW(
                std::ptr::null_mut(),
                text.as_ptr(),
                title.as_ptr(),
                MB_OK | MB_ICONERROR,
            )
        };
    }
    #[cfg(not(windows))]
    eprintln!("{text}");
}

const LOGO_PNG: &[u8] = include_bytes!("../assets/procrustes.png");

/// Carrega o ícone como textura, para o cabeçalho.
fn load_logo(ctx: &egui::Context) -> Option<TextureHandle> {
    let icon = eframe::icon_data::from_png_bytes(LOGO_PNG).ok()?;
    let image = egui::ColorImage::from_rgba_unmultiplied(
        [icon.width as usize, icon.height as usize],
        &icon.rgba,
    );
    let options = egui::TextureOptions {
        mipmap_mode: Some(egui::TextureFilter::Linear),
        ..egui::TextureOptions::LINEAR
    };
    Some(ctx.load_texture("logo", image, options))
}

/// Abre a janela.
pub fn run() -> eframe::Result<()> {
    let title = format!("Procrustes v{}", env!("CARGO_PKG_VERSION"));
    let mut viewport = egui::ViewportBuilder::default()
        .with_title(&title)
        .with_inner_size([720.0, 600.0])
        .with_min_inner_size([560.0, 440.0])
        .with_drag_and_drop(true);
    // Ícone da barra de título e da barra de tarefas (gerado por assets/icon.ps1).
    if let Ok(icon) = eframe::icon_data::from_png_bytes(LOGO_PNG) {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    let mut app = App::new();
    for path in startup_paths(std::env::args_os()) {
        app.queue.add(path);
    }
    eframe::run_native(
        &title,
        options,
        Box::new(|cc| {
            theme::install(&cc.egui_ctx);
            app.logo = load_logo(&cc.egui_ctx);
            app.title = title.clone();
            Ok(Box::new(app))
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reducao_em_porcentagem() {
        assert_eq!(reduction_label(100, 38), "−62%");
        assert_eq!(reduction_label(100, 100), "−0%");
        assert_eq!(reduction_label(0, 0), "");
    }

    #[test]
    fn detalhe_da_compressao() {
        assert_eq!(
            encoding_detail(0.2, 1, None),
            "comprimindo 20% · 1ª passada"
        );
        assert_eq!(
            encoding_detail(0.75, 2, Some(Duration::from_secs(95))),
            "comprimindo 75% · faltam ~2 min · tentativa 2"
        );
        assert_eq!(encoding_detail(0.6, 1, None), "comprimindo 60%");
    }

    #[test]
    fn argumentos_ignoram_programa_e_opcoes() {
        let args = ["procrustes.exe", "--flag", "a.mp4", "b c.mov"].map(OsString::from);
        assert_eq!(
            startup_paths(args.into_iter()),
            vec![PathBuf::from("a.mp4"), PathBuf::from("b c.mov")]
        );
    }
}
