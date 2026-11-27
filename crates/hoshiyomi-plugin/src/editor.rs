use std::sync::Arc;

use egui::{
    Align, Align2, Color32, CornerRadius, FontFamily, FontId, Frame, Key, Margin, Painter,
    PointerButton, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Vec2,
};
use truce::prelude::*;
use truce_egui::EditorUi;

use crate::{HoshiyomiParams, HoshiyomiParamsParamId, UiNoteState};

const WHITE_NOTES: [usize; 8] = [0, 2, 4, 5, 7, 9, 11, 12];
const BLACK_NOTES: [(usize, usize); 5] = [(1, 0), (3, 1), (6, 3), (8, 4), (10, 5)];
const COMPUTER_KEYS: [(Key, usize); 13] = [
    (Key::A, 0),
    (Key::W, 1),
    (Key::S, 2),
    (Key::E, 3),
    (Key::D, 4),
    (Key::F, 5),
    (Key::T, 6),
    (Key::G, 7),
    (Key::Y, 8),
    (Key::H, 9),
    (Key::U, 10),
    (Key::J, 11),
    (Key::K, 12),
];

const BACKGROUND: Color32 = Color32::from_rgb(5, 11, 25);
const PANEL: Color32 = Color32::from_rgb(11, 22, 42);
const PANEL_HIGHLIGHT: Color32 = Color32::from_rgb(16, 34, 59);
const PANEL_INSET: Color32 = Color32::from_rgb(7, 16, 32);
const EDGE: Color32 = Color32::from_rgb(34, 62, 94);
const ICE: Color32 = Color32::from_rgb(151, 218, 255);
const SKY: Color32 = Color32::from_rgb(78, 174, 239);
const SKY_BRIGHT: Color32 = Color32::from_rgb(112, 205, 255);
const TEXT: Color32 = Color32::from_rgb(228, 240, 253);
const MUTED: Color32 = Color32::from_rgb(133, 160, 190);
const BLACK_KEY: Color32 = Color32::from_rgb(6, 14, 27);

const STAR_FIELD: [(f32, f32, f32, u8); 28] = [
    (0.03, 0.09, 1.2, 112),
    (0.08, 0.37, 0.8, 78),
    (0.13, 0.17, 1.0, 88),
    (0.19, 0.77, 1.2, 100),
    (0.24, 0.48, 0.7, 70),
    (0.29, 0.12, 1.3, 118),
    (0.34, 0.86, 0.8, 74),
    (0.39, 0.31, 0.9, 84),
    (0.44, 0.67, 1.1, 96),
    (0.49, 0.08, 0.7, 74),
    (0.54, 0.43, 1.3, 108),
    (0.59, 0.91, 0.8, 72),
    (0.64, 0.19, 0.9, 83),
    (0.69, 0.58, 1.2, 103),
    (0.74, 0.33, 0.8, 78),
    (0.79, 0.82, 1.1, 94),
    (0.84, 0.11, 1.3, 113),
    (0.89, 0.48, 0.8, 74),
    (0.94, 0.72, 1.1, 96),
    (0.97, 0.22, 0.7, 70),
    (0.05, 0.66, 0.7, 68),
    (0.17, 0.94, 0.9, 83),
    (0.31, 0.59, 0.8, 76),
    (0.46, 0.24, 0.7, 70),
    (0.62, 0.75, 0.9, 82),
    (0.76, 0.05, 0.7, 68),
    (0.88, 0.92, 0.9, 82),
    (0.98, 0.55, 0.7, 68),
];

#[derive(Default)]
pub struct HoshiyomiEditor {
    mouse_note: Option<usize>,
    note_state: Option<Arc<UiNoteState>>,
}

pub(crate) fn hoshiyomi_visuals() -> egui::Visuals {
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = BACKGROUND;
    visuals.window_fill = BACKGROUND;
    visuals.window_stroke = Stroke::new(1.0_f32, EDGE);
    visuals.window_corner_radius = CornerRadius::same(18);
    visuals.override_text_color = Some(TEXT);
    visuals.weak_text_color = Some(MUTED);
    visuals.faint_bg_color = PANEL;
    visuals.extreme_bg_color = PANEL_INSET;
    visuals.code_bg_color = PANEL_INSET;
    visuals.hyperlink_color = ICE;
    visuals.widgets.noninteractive.bg_fill = PANEL;
    visuals.widgets.noninteractive.weak_bg_fill = PANEL;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, EDGE);
    visuals.widgets.inactive.bg_fill = PANEL_HIGHLIGHT;
    visuals.widgets.inactive.weak_bg_fill = PANEL_HIGHLIGHT;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, ICE);
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, EDGE);
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(26, 57, 88);
    visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(26, 57, 88);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.2_f32, SKY_BRIGHT);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, SKY);
    visuals.widgets.active.bg_fill = Color32::from_rgb(31, 107, 158);
    visuals.widgets.active.weak_bg_fill = Color32::from_rgb(31, 107, 158);
    visuals.widgets.active.fg_stroke = Stroke::new(1.4_f32, TEXT);
    visuals.widgets.active.bg_stroke = Stroke::new(1.2_f32, SKY_BRIGHT);
    visuals.widgets.open = visuals.widgets.hovered;
    visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(78, 174, 239, 86);
    visuals.selection.stroke = Stroke::new(1.0_f32, ICE);
    visuals.button_frame = true;
    visuals
}

impl EditorUi<HoshiyomiParams> for HoshiyomiEditor {
    fn opened(&mut self, state: &PluginContext<HoshiyomiParams>) {
        self.note_state = Some(Arc::clone(&state.note_state));
    }

    fn ui(&mut self, ui: &mut egui::Ui, state: &PluginContext<HoshiyomiParams>) {
        draw_starry_backdrop(ui);
        let keyboard_mask = current_keyboard_mask(ui);
        let active_mask = state.note_state.active() | keyboard_mask;

        Frame::NONE
            .inner_margin(Margin::symmetric(18, 14))
            .show(ui, |ui| {
                draw_header(ui);
                ui.add_space(14.0);

                let panel_gap = 12.0;
                let panel_width = (ui.available_width() - panel_gap * 2.0) / 3.0;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    ui.allocate_ui_with_layout(
                        Vec2::new(panel_width, 188.0),
                        egui::Layout::top_down(Align::Min),
                        |panel| waveform_panel(panel, state),
                    );
                    ui.add_space(panel_gap);
                    ui.allocate_ui_with_layout(
                        Vec2::new(panel_width, 188.0),
                        egui::Layout::top_down(Align::Min),
                        |panel| volume_panel(panel, state),
                    );
                    ui.add_space(panel_gap);
                    ui.allocate_ui_with_layout(
                        Vec2::new(panel_width, 188.0),
                        egui::Layout::top_down(Align::Min),
                        |panel| filter_panel(panel, state),
                    );
                });

                ui.add_space(12.0);
                envelope_panel(ui, state);
                ui.add_space(12.0);
                let piano_mask = piano_panel(ui, &mut self.mouse_note, active_mask);
                state.note_state.set_pressed(piano_mask | keyboard_mask);
                ui.add_space(8.0);
                draw_footer(ui);
            });
    }
}

impl Drop for HoshiyomiEditor {
    fn drop(&mut self) {
        if let Some(note_state) = &self.note_state {
            note_state.set_pressed(0);
        }
    }
}

fn draw_starry_backdrop(ui: &egui::Ui) {
    let rect = ui.max_rect();
    let painter = ui.painter();
    paint_background_gradient(painter, rect);
    painter.circle_filled(
        Pos2::new(rect.right() - 28.0, rect.top() + 32.0),
        rect.width() * 0.25,
        Color32::from_rgba_unmultiplied(40, 119, 190, 28),
    );
    painter.circle_filled(
        Pos2::new(rect.left() + 12.0, rect.bottom() - 20.0),
        rect.width() * 0.18,
        Color32::from_rgba_unmultiplied(36, 106, 172, 22),
    );
    for (x, y, radius, alpha) in STAR_FIELD {
        let position = Pos2::new(
            rect.left() + rect.width() * x,
            rect.top() + rect.height() * y,
        );
        let color = Color32::from_rgba_unmultiplied(183, 222, 255, alpha);
        painter.circle_filled(position, radius, color);
        if radius > 1.1 {
            draw_sparkle(painter, position, radius * 2.4, color.gamma_multiply(0.8));
        }
    }
    for (x, y, size) in [
        (0.18, 0.29, 8.0),
        (0.43, 0.16, 6.0),
        (0.82, 0.38, 10.0),
        (0.91, 0.76, 7.0),
        (0.28, 0.83, 6.0),
    ] {
        let position = Pos2::new(
            rect.left() + rect.width() * x,
            rect.top() + rect.height() * y,
        );
        draw_sparkle(
            painter,
            position,
            size,
            Color32::from_rgba_unmultiplied(191, 226, 255, 170),
        );
    }
}

fn paint_background_gradient(painter: &Painter, rect: Rect) {
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(rect.left_top(), Color32::from_rgb(4, 10, 25));
    mesh.colored_vertex(rect.right_top(), Color32::from_rgb(14, 34, 64));
    mesh.colored_vertex(rect.left_bottom(), Color32::from_rgb(8, 19, 40));
    mesh.colored_vertex(rect.right_bottom(), Color32::from_rgb(3, 9, 23));
    mesh.colored_vertex(rect.center(), Color32::from_rgb(8, 22, 46));
    mesh.add_triangle(0, 1, 4);
    mesh.add_triangle(1, 3, 4);
    mesh.add_triangle(3, 2, 4);
    mesh.add_triangle(2, 0, 4);
    painter.add(Shape::mesh(mesh));
}

fn draw_header(ui: &mut egui::Ui) {
    Frame::new()
        .fill(Color32::from_rgb(9, 20, 39))
        .stroke(Stroke::new(1.0_f32, EDGE))
        .corner_radius(CornerRadius::same(18))
        .inner_margin(Margin::symmetric(16, 12))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let (logo_rect, _) =
                    ui.allocate_exact_size(Vec2::splat(48.0), Sense::hover());
                draw_brand_mark(ui.painter(), logo_rect);
                ui.add_space(10.0);
                ui.vertical(|ui| {
                    ui.label(
                        egui::RichText::new("HOSHIYOMI")
                            .font(FontId::new(25.0, FontFamily::Proportional))
                            .strong()
                            .color(TEXT),
                    );
                    ui.label(
                        egui::RichText::new("STARGAZER  /  ATMOSPHERIC SYNTH")
                            .size(10.0)
                            .strong()
                            .color(MUTED),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                    badge(ui, "8 VOICES", "POLYPHONIC");
                    ui.add_space(10.0);
                    draw_sparkle(
                        ui.painter(),
                        Pos2::new(ui.min_rect().right() - 4.0, ui.min_rect().center().y),
                        8.0,
                        ICE,
                    );
                });
            });
        });
}

fn draw_brand_mark(painter: &Painter, rect: Rect) {
    let center = rect.center();
    painter.circle_filled(center, 23.0, Color32::from_rgb(17, 43, 70));
    painter.circle_stroke(
        center,
        22.0,
        Stroke::new(1.0_f32, Color32::from_rgb(55, 113, 159)),
    );
    draw_sparkle(painter, center, 15.0, SKY_BRIGHT);
    painter.circle_filled(center + Vec2::new(11.0, -10.0), 2.0, TEXT);
}

fn badge(ui: &mut egui::Ui, top: &str, bottom: &str) {
    Frame::new()
        .fill(Color32::from_rgb(16, 37, 60))
        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(40, 83, 121)))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::symmetric(13, 7))
        .show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.label(egui::RichText::new(top).size(11.0).strong().color(ICE));
                ui.label(egui::RichText::new(bottom).size(9.0).color(MUTED));
            });
        });
}

fn waveform_panel(ui: &mut egui::Ui, state: &PluginContext<HoshiyomiParams>) {
    section_card(ui, "OSCILLATOR", "Choose a starting tone", |ui| {
        let tile_gap = 8.0;
        let tile_width = ((ui.available_width() - tile_gap) / 2.0).min(116.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = tile_gap;
            waveform_button(ui, state, false, tile_width);
            waveform_button(ui, state, true, tile_width);
        });
    });
}

fn waveform_button(
    ui: &mut egui::Ui,
    state: &PluginContext<HoshiyomiParams>,
    triangle: bool,
    width: f32,
) {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(width, 92.0), Sense::click());
    let waveform_value = state.waveform.index();
    let selected = if triangle {
        waveform_value != 0
    } else {
        waveform_value == 0
    };
    let painter = ui.painter_at(rect);
    let background = if selected {
        Color32::from_rgb(18, 56, 88)
    } else {
        PANEL_INSET
    };
    let border = if selected { SKY } else { EDGE };
    painter.rect_filled(rect, CornerRadius::same(12), background);
    painter.rect_stroke(
        rect,
        CornerRadius::same(12),
        Stroke::new(if selected { 1.4_f32 } else { 1.0_f32 }, border),
        StrokeKind::Inside,
    );
    let icon_rect = Rect::from_min_max(
        Pos2::new(rect.left() + 12.0, rect.top() + 10.0),
        Pos2::new(rect.right() - 12.0, rect.bottom() - 32.0),
    );
    draw_waveform_icon(&painter, icon_rect, triangle, if selected { SKY_BRIGHT } else { MUTED });
    painter.text(
        Pos2::new(rect.center().x, rect.bottom() - 20.0),
        Align2::CENTER_CENTER,
        if triangle { "TRIANGLE" } else { "SINE" },
        FontId::new(10.0, FontFamily::Proportional),
        if selected { TEXT } else { MUTED },
    );
    if response.clicked() {
        state.automate(
            HoshiyomiParamsParamId::Waveform,
            if triangle { 1.0 } else { 0.0 },
        );
    }
}

fn draw_waveform_icon(painter: &Painter, rect: Rect, triangle: bool, color: Color32) {
    let mid_y = rect.center().y;
    let amplitude = rect.height() * 0.34;
    let points = (0..33)
        .map(|index| {
            let phase = index as f32 / 32.0;
            let value = if triangle {
                1.0 - 4.0 * (phase - 0.5).abs()
            } else {
                (phase * std::f32::consts::TAU).sin()
            };
            Pos2::new(
                rect.left() + rect.width() * phase,
                mid_y - amplitude * value,
            )
        })
        .collect();
    painter.add(Shape::line(points, Stroke::new(2.0_f32, color)));
    painter.line_segment(
        [Pos2::new(rect.left(), mid_y), Pos2::new(rect.right(), mid_y)],
        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(117, 152, 187, 48)),
    );
}

fn volume_panel(ui: &mut egui::Ui, state: &PluginContext<HoshiyomiParams>) {
    section_card(ui, "OUTPUT", "Master level", |ui| {
        ui.vertical_centered(|ui| {
            vertical_volume_slider(ui, state);
            ui.add_space(3.0);
            ui.label(
                egui::RichText::new(state.format_param(HoshiyomiParamsParamId::Volume))
                    .size(11.0)
                    .strong()
                    .color(ICE),
            );
            ui.label(
                egui::RichText::new("MASTER")
                    .size(9.0)
                    .strong()
                    .color(MUTED),
            );
        });
    });
}

fn vertical_volume_slider(ui: &mut egui::Ui, state: &PluginContext<HoshiyomiParams>) {
    let id = HoshiyomiParamsParamId::Volume;
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(54.0, 96.0), Sense::click_and_drag());
    let track = Rect::from_min_max(
        Pos2::new(rect.center().x - 6.0, rect.top() + 8.0),
        Pos2::new(rect.center().x + 6.0, rect.bottom() - 8.0),
    );
    let current = state.volume.value().clamp(0.0, 1.0);
    let drag_id = ui.make_persistent_id("hoshiyomi-volume-slider-start");

    if response.drag_started() {
        state.begin_edit(id);
        ui.memory_mut(|memory| memory.data.insert_temp(drag_id, current));
    }
    if response.dragged() {
        let start = ui
            .memory(|memory| memory.data.get_temp::<f32>(drag_id))
            .unwrap_or(current);
        let total_delta_y = response.total_drag_delta().map_or(0.0, |delta| delta.y);
        let position = volume_after_drag(start, total_delta_y, track.height());
        state.set_param(id, f64::from(position));
    }
    if response.drag_stopped() {
        state.end_edit(id);
        ui.memory_mut(|memory| memory.data.remove_temp::<f32>(drag_id));
    }
    if response.clicked()
        && let Some(position) = response.interact_pointer_pos()
    {
        let normalized = (1.0 - (position.y - track.top()) / track.height()).clamp(0.0, 1.0);
        state.automate(id, f64::from(normalized));
    }

    let value = state.volume.value().clamp(0.0, 1.0);
    let fill_top = track.bottom() - track.height() * value;
    let painter = ui.painter_at(rect);
    painter.rect_filled(track, CornerRadius::same(7), PANEL_INSET);
    painter.rect_stroke(
        track,
        CornerRadius::same(7),
        Stroke::new(1.0_f32, EDGE),
        StrokeKind::Inside,
    );
    let fill_rect = Rect::from_min_max(
        Pos2::new(track.left(), fill_top),
        Pos2::new(track.right(), track.bottom()),
    );
    if value > 0.0 {
        painter.rect_filled(fill_rect, CornerRadius::same(7), SKY);
    }
    for tick in 1..5 {
        let y = track.bottom() - track.height() * tick as f32 / 5.0;
        painter.line_segment(
            [Pos2::new(track.left() - 4.0, y), Pos2::new(track.left() - 1.0, y)],
            Stroke::new(1.0_f32, MUTED),
        );
    }
    let handle_y = fill_top.clamp(track.top(), track.bottom());
    painter.circle_filled(Pos2::new(track.center().x, handle_y), 11.0, ICE);
    painter.circle_stroke(
        Pos2::new(track.center().x, handle_y),
        11.0,
        Stroke::new(2.0_f32, Color32::from_rgb(28, 86, 125)),
    );
    painter.circle_filled(Pos2::new(track.center().x, handle_y), 3.0, TEXT);
    painter.circle_filled(Pos2::new(rect.right() - 3.0, rect.top() + 7.0), 2.0, SKY_BRIGHT);
}

fn volume_after_drag(start: f32, total_delta_y: f32, track_height: f32) -> f32 {
    (start - total_delta_y / track_height).clamp(0.0, 1.0)
}

fn filter_panel(ui: &mut egui::Ui, state: &PluginContext<HoshiyomiParams>) {
    section_card(ui, "FILTER", "Low-pass tone", |ui| {
        ui.horizontal(|ui| {
            ui.add_space((ui.available_width() - 76.0).max(0.0) * 0.5);
            truce_egui::widgets::param_knob(
                ui,
                state,
                HoshiyomiParamsParamId::FilterCutoff,
                "CUTOFF",
            );
        });
    });
}

fn envelope_panel(ui: &mut egui::Ui, state: &PluginContext<HoshiyomiParams>) {
    section_card(ui, "AMPLITUDE ENVELOPE", "Shape the life of each note", |ui| {
        ui.horizontal(|ui| {
            let knob_row_width = 4.0 * 60.0 + 3.0 * 16.0;
            ui.add_space((ui.available_width() - knob_row_width).max(0.0) * 0.5);
            truce_egui::widgets::param_knob(
                ui,
                state,
                HoshiyomiParamsParamId::Attack,
                "ATTACK",
            );
            ui.add_space(16.0);
            truce_egui::widgets::param_knob(
                ui,
                state,
                HoshiyomiParamsParamId::Decay,
                "DECAY",
            );
            ui.add_space(16.0);
            truce_egui::widgets::param_knob(
                ui,
                state,
                HoshiyomiParamsParamId::Sustain,
                "SUSTAIN",
            );
            ui.add_space(16.0);
            truce_egui::widgets::param_knob(
                ui,
                state,
                HoshiyomiParamsParamId::Release,
                "RELEASE",
            );
        });
    });
}

fn piano_panel(ui: &mut egui::Ui, mouse_note: &mut Option<usize>, active: u16) -> u16 {
    section_card(ui, "PLAY", "C4—C5  ·  Click a key or use the laptop keyboard", |ui| {
        piano(ui, mouse_note, active)
    })
    .inner
}

fn piano(ui: &mut egui::Ui, mouse_note: &mut Option<usize>, active: u16) -> u16 {
    let width = ui.available_width().max(560.0);
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(width, 142.0), Sense::click_and_drag());
    let pointer_down = ui.input(|input| input.pointer.button_down(PointerButton::Primary));
    let focused = ui.input(|input| input.focused);
    if !focused {
        *mouse_note = None;
    } else if pointer_down {
        if response.hovered() {
            if let Some(position) = ui.input(|input| input.pointer.hover_pos()) {
                *mouse_note = note_at(rect, position);
            }
        }
    } else {
        *mouse_note = None;
    }

    let painter = ui.painter_at(rect);
    let white_width = rect.width() / WHITE_NOTES.len() as f32;
    for (index, note) in WHITE_NOTES.iter().copied().enumerate() {
        let key_rect = Rect::from_min_max(
            Pos2::new(rect.left() + index as f32 * white_width, rect.top()),
            Pos2::new(rect.left() + (index + 1) as f32 * white_width, rect.bottom()),
        );
        let is_active = active & (1 << note) != 0;
        let color = if is_active {
            Color32::from_rgb(148, 218, 255)
        } else {
            Color32::from_rgb(218, 233, 247)
        };
        painter.rect_filled(key_rect.shrink(1.0), CornerRadius::same(7), color);
        painter.rect_stroke(
            key_rect.shrink(1.0),
            CornerRadius::same(7),
            Stroke::new(
                1.0_f32,
                if is_active { SKY_BRIGHT } else { Color32::from_rgb(100, 137, 170) },
            ),
            StrokeKind::Inside,
        );
        painter.line_segment(
            [
                key_rect.left_top() + Vec2::new(5.0, 6.0),
                key_rect.right_top() - Vec2::new(5.0, -6.0),
            ],
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 92)),
        );
        let (note_name, key_name) = white_labels(index);
        painter.text(
            key_rect.center_bottom() - Vec2::new(0.0, 9.0),
            Align2::CENTER_BOTTOM,
            format!("{note_name}  ·  {key_name}"),
            FontId::new(10.0, FontFamily::Proportional),
            Color32::from_rgb(30, 55, 78),
        );
    }

    let black_width = white_width * 0.58;
    let black_height = rect.height() * 0.62;
    for (note, boundary) in BLACK_NOTES {
        let center_x = rect.left() + (boundary + 1) as f32 * white_width;
        let key_rect = Rect::from_min_size(
            Pos2::new(center_x - black_width / 2.0, rect.top()),
            Vec2::new(black_width, black_height),
        );
        let is_active = active & (1 << note) != 0;
        let color = if is_active {
            Color32::from_rgb(43, 129, 180)
        } else {
            BLACK_KEY
        };
        painter.rect_filled(key_rect, CornerRadius::same(5), color);
        painter.rect_stroke(
            key_rect,
            CornerRadius::same(5),
            Stroke::new(1.0_f32, if is_active { SKY_BRIGHT } else { EDGE }),
            StrokeKind::Inside,
        );
        painter.line_segment(
            [
                key_rect.left_top() + Vec2::new(5.0, 5.0),
                key_rect.right_top() - Vec2::new(5.0, -5.0),
            ],
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(211, 237, 255, 45)),
        );
        painter.text(
            key_rect.center_bottom() - Vec2::new(0.0, 8.0),
            Align2::CENTER_BOTTOM,
            black_label(note),
            FontId::new(9.0, FontFamily::Proportional),
            if is_active { TEXT } else { MUTED },
        );
    }

    mouse_note.map_or(0, |note| 1_u16 << note)
}

fn section_card<R>(
    ui: &mut egui::Ui,
    title: &str,
    subtitle: &str,
    add_contents: impl FnOnce(&mut egui::Ui) -> R,
) -> egui::InnerResponse<R> {
    Frame::new()
        .fill(PANEL)
        .stroke(Stroke::new(1.0_f32, EDGE))
        .corner_radius(CornerRadius::same(15))
        .inner_margin(Margin::symmetric(13, 11))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(title)
                        .size(10.0)
                        .strong()
                        .color(ICE),
                );
                ui.add_space(5.0);
                ui.label(egui::RichText::new(subtitle).size(9.0).color(MUTED));
            });
            ui.add_space(8.0);
            add_contents(ui)
        })
}

fn draw_footer(ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        draw_sparkle(ui.painter(), ui.min_rect().left_center(), 6.0, SKY);
        ui.add_space(12.0);
        ui.label(
            egui::RichText::new("LISTEN TO THE QUIET BETWEEN THE STARS")
                .size(9.0)
                .strong()
                .color(MUTED),
        );
        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
            ui.label(
                egui::RichText::new("MIDI READY  ·  8 VOICES")
                    .size(9.0)
                    .color(ICE),
            );
        });
    });
}

fn draw_sparkle(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let arm = size * 0.5;
    let short = size * 0.16;
    painter.add(Shape::convex_polygon(
        vec![
            Pos2::new(center.x, center.y - arm),
            Pos2::new(center.x + short, center.y - short),
            Pos2::new(center.x + arm, center.y),
            Pos2::new(center.x + short, center.y + short),
            Pos2::new(center.x, center.y + arm),
            Pos2::new(center.x - short, center.y + short),
            Pos2::new(center.x - arm, center.y),
            Pos2::new(center.x - short, center.y - short),
        ],
        color,
        Stroke::NONE,
    ));
}

fn white_labels(index: usize) -> (&'static str, &'static str) {
    match index {
        0 => ("C4", "A"),
        1 => ("D4", "S"),
        2 => ("E4", "D"),
        3 => ("F4", "F"),
        4 => ("G4", "G"),
        5 => ("A4", "H"),
        6 => ("B4", "J"),
        _ => ("C5", "K"),
    }
}

fn black_label(note: usize) -> &'static str {
    match note {
        1 => "C♯4  W",
        3 => "D♯4  E",
        6 => "F♯4  T",
        8 => "G♯4  Y",
        _ => "A♯4  U",
    }
}

fn current_keyboard_mask(ui: &egui::Ui) -> u16 {
    ui.input(|input| {
        if !input.focused {
            return 0;
        }
        COMPUTER_KEYS.iter().fold(0_u16, |mask, (key, note)| {
            if input.keys_down.contains(key) {
                mask | (1_u16 << note)
            } else {
                mask
            }
        })
    })
}

fn note_at(rect: Rect, position: Pos2) -> Option<usize> {
    if !rect.contains(position) {
        return None;
    }
    let white_width = rect.width() / WHITE_NOTES.len() as f32;
    let black_width = white_width * 0.58;
    let black_height = rect.height() * 0.62;
    for (note, boundary) in BLACK_NOTES {
        let center_x = rect.left() + (boundary + 1) as f32 * white_width;
        if (center_x - black_width / 2.0..=center_x + black_width / 2.0).contains(&position.x)
            && position.y <= rect.top() + black_height
        {
            return Some(note);
        }
    }
    let index = ((position.x - rect.left()) / white_width) as usize;
    WHITE_NOTES.get(index).copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keyboard_mapping_covers_a_chromatic_octave() {
        let notes: Vec<_> = COMPUTER_KEYS.iter().map(|(_, note)| note).copied().collect();
        assert_eq!(notes, (0..13).collect::<Vec<_>>());
    }

    #[test]
    fn piano_hit_test_prioritizes_black_keys() {
        let rect = Rect::from_min_size(Pos2::ZERO, Vec2::new(480.0, 150.0));
        assert_eq!(note_at(rect, Pos2::new(60.0, 20.0)), Some(1));
        assert_eq!(note_at(rect, Pos2::new(30.0, 100.0)), Some(0));
        assert_eq!(note_at(rect, Pos2::new(500.0, 100.0)), None);
    }

    #[test]
    fn volume_fader_uses_total_vertical_drag_distance() {
        assert!((volume_after_drag(0.8, -52.0, 104.0) - 1.0).abs() < f32::EPSILON);
        assert!((volume_after_drag(0.8, 52.0, 104.0) - 0.3).abs() < 1e-6);
        assert_eq!(volume_after_drag(0.8, 200.0, 104.0), 0.0);
    }
}
