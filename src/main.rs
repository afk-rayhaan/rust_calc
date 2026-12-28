#![windows_subsystem = "windows"]

use std::sync::Arc;
use eframe::egui::{
    self, Color32, CornerRadius, FontFamily, FontId, IconData, Mesh, Pos2, Rect, RichText, Sense,
    Shape, Stroke, Vec2, epaint::Vertex,
};

#[derive(Clone, Copy, PartialEq)]
enum Theme {
    Espresso,
    Cyberpunk,
    Nordic,
    Emerald,
}

impl Theme {
    fn next(self) -> Self {
        match self {
            Theme::Espresso => Theme::Cyberpunk,
            Theme::Cyberpunk => Theme::Nordic,
            Theme::Nordic => Theme::Emerald,
            Theme::Emerald => Theme::Espresso,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Theme::Espresso => "Espresso",
            Theme::Cyberpunk => "Cyber",
            Theme::Nordic => "Nord",
            Theme::Emerald => "Matrix",
        }
    }

    fn colors(self) -> Palette {
        match self {
            Theme::Espresso => Palette {
                bg_dark: Color32::from_rgb(28, 22, 18),
                frame_border: Color32::from_rgb(82, 65, 55),
                display_bg: Color32::from_rgb(38, 30, 25),
                display_border: Color32::from_rgb(72, 57, 48),
                btn_num: Color32::from_rgb(245, 233, 210),
                btn_num_hover: Color32::from_rgb(253, 246, 232),
                text_dark: Color32::from_rgb(32, 24, 19),
                btn_op: Color32::from_rgb(138, 118, 101),
                btn_op_hover: Color32::from_rgb(158, 136, 118),
                btn_accent: Color32::from_rgb(243, 94, 22),
                btn_accent_hover: Color32::from_rgb(255, 114, 44),
                btn_back: Color32::from_rgb(184, 121, 86),
                btn_back_hover: Color32::from_rgb(204, 138, 102),
                text_light: Color32::from_rgb(248, 242, 235),
                text_muted: Color32::from_rgb(185, 170, 156),
            },
            Theme::Cyberpunk => Palette {
                bg_dark: Color32::from_rgb(15, 17, 26),
                frame_border: Color32::from_rgb(255, 46, 126),
                display_bg: Color32::from_rgb(24, 28, 42),
                display_border: Color32::from_rgb(64, 76, 114),
                btn_num: Color32::from_rgb(36, 42, 62),
                btn_num_hover: Color32::from_rgb(48, 56, 82),
                text_dark: Color32::from_rgb(235, 242, 255),
                btn_op: Color32::from_rgb(64, 52, 98),
                btn_op_hover: Color32::from_rgb(80, 66, 120),
                btn_accent: Color32::from_rgb(255, 46, 126),
                btn_accent_hover: Color32::from_rgb(255, 76, 146),
                btn_back: Color32::from_rgb(0, 178, 202),
                btn_back_hover: Color32::from_rgb(20, 202, 226),
                text_light: Color32::from_rgb(240, 248, 255),
                text_muted: Color32::from_rgb(142, 160, 196),
            },
            Theme::Nordic => Palette {
                bg_dark: Color32::from_rgb(46, 52, 64),
                frame_border: Color32::from_rgb(136, 192, 208),
                display_bg: Color32::from_rgb(59, 66, 82),
                display_border: Color32::from_rgb(84, 96, 118),
                btn_num: Color32::from_rgb(229, 233, 240),
                btn_num_hover: Color32::from_rgb(242, 245, 250),
                text_dark: Color32::from_rgb(46, 52, 64),
                btn_op: Color32::from_rgb(94, 129, 172),
                btn_op_hover: Color32::from_rgb(112, 148, 192),
                btn_accent: Color32::from_rgb(136, 192, 208),
                btn_accent_hover: Color32::from_rgb(154, 208, 224),
                btn_back: Color32::from_rgb(191, 97, 106),
                btn_back_hover: Color32::from_rgb(210, 112, 122),
                text_light: Color32::from_rgb(236, 239, 244),
                text_muted: Color32::from_rgb(180, 190, 208),
            },
            Theme::Emerald => Palette {
                bg_dark: Color32::from_rgb(12, 20, 16),
                frame_border: Color32::from_rgb(16, 185, 105),
                display_bg: Color32::from_rgb(18, 30, 24),
                display_border: Color32::from_rgb(42, 74, 58),
                btn_num: Color32::from_rgb(26, 44, 35),
                btn_num_hover: Color32::from_rgb(36, 60, 48),
                text_dark: Color32::from_rgb(168, 255, 204),
                btn_op: Color32::from_rgb(34, 78, 56),
                btn_op_hover: Color32::from_rgb(44, 98, 72),
                btn_accent: Color32::from_rgb(16, 185, 105),
                btn_accent_hover: Color32::from_rgb(28, 208, 122),
                btn_back: Color32::from_rgb(180, 88, 64),
                btn_back_hover: Color32::from_rgb(202, 102, 76),
                text_light: Color32::from_rgb(214, 255, 232),
                text_muted: Color32::from_rgb(118, 176, 146),
            },
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum FontStyle {
    DotMatrix,
    IbmTerminal,
    Ntype,
    Kounter,
}

impl FontStyle {
    fn next(self) -> Self {
        match self {
            FontStyle::DotMatrix => FontStyle::IbmTerminal,
            FontStyle::IbmTerminal => FontStyle::Ntype,
            FontStyle::Ntype => FontStyle::Kounter,
            FontStyle::Kounter => FontStyle::DotMatrix,
        }
    }

    fn name(self) -> &'static str {
        match self {
            FontStyle::DotMatrix => "DotMatrix",
            FontStyle::IbmTerminal => "IBM Term",
            FontStyle::Ntype => "Ntype",
            FontStyle::Kounter => "Kounter",
        }
    }
}

struct Palette {
    bg_dark: Color32,
    frame_border: Color32,
    display_bg: Color32,
    display_border: Color32,
    btn_num: Color32,
    btn_num_hover: Color32,
    text_dark: Color32,
    btn_op: Color32,
    btn_op_hover: Color32,
    btn_accent: Color32,
    btn_accent_hover: Color32,
    btn_back: Color32,
    btn_back_hover: Color32,
    text_light: Color32,
    text_muted: Color32,
}

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Simple,
    Scientific,
}

struct CalcApp {
    tab: Tab,
    theme: Theme,
    font_style: FontStyle,
    expr: String,
    prev_expr: String,
    copied_timer: f32,
    // Apple-style fluid critically-damped glide & crossfade (0.0 -> 1.0)
    anim_t: f32,
    preview_t: f32,
    last_preview: String,
    is_equals_transition: bool,
    // Session history (last 10 calculations)
    history: Vec<(String, String)>,
    show_history: bool,
    history_t: f32,
}

impl Default for CalcApp {
    fn default() -> Self {
        Self {
            tab: Tab::Simple,
            theme: Theme::Espresso,
            font_style: FontStyle::DotMatrix,
            expr: "30×4.5".to_string(),
            prev_expr: String::new(),
            copied_timer: 0.0,
            anim_t: 1.0,
            preview_t: 1.0,
            last_preview: "135".to_string(),
            is_equals_transition: false,
            history: Vec::new(),
            show_history: false,
            history_t: 0.0,
        }
    }
}

impl CalcApp {
    fn trigger_fluid(&mut self, old_expr: String, equals: bool) {
        self.prev_expr = old_expr;
        self.anim_t = 0.0;
        self.is_equals_transition = equals;
    }

    fn press(&mut self, token: &str) {
        match token {
            "AC" => {
                if !self.expr.is_empty() {
                    let old = self.expr.clone();
                    self.expr.clear();
                    self.trigger_fluid(old, false);
                }
            }
            "DEL" => {
                if !self.expr.is_empty() {
                    let old = self.expr.clone();
                    self.expr.pop();
                    self.trigger_fluid(old, false);
                }
            }
            "()" => {
                let old = self.expr.clone();
                let open = self.expr.chars().filter(|&c| c == '(').count();
                let close = self.expr.chars().filter(|&c| c == ')').count();
                let last = self.expr.chars().last();
                if open > close && matches!(last, Some('0'..='9' | ')' | '%')) {
                    self.expr.push(')');
                } else {
                    if matches!(last, Some('0'..='9' | ')' | '%')) {
                        self.expr.push('×');
                    }
                    self.expr.push('(');
                }
                self.trigger_fluid(old, false);
            }
            "=" => {
                if let Some(val) = evaluate(&self.expr) {
                    let formatted = format_num(val);
                    if formatted != self.expr {
                        let old = self.expr.clone();
                        self.history.insert(0, (old.clone(), formatted.clone()));
                        if self.history.len() > 10 {
                            self.history.pop();
                        }
                        self.expr = formatted;
                        self.trigger_fluid(old, true);
                    }
                }
            }
            _ => {
                let old = self.expr.clone();
                let is_op = matches!(token, "+" | "-" | "×" | "÷");
                if is_op {
                    if self.expr.is_empty() && token != "-" {
                        return;
                    }
                    if let Some(last) = self.expr.chars().last() {
                        if matches!(last, '+' | '-' | '×' | '÷') {
                            self.expr.pop();
                        }
                    }
                }
                self.expr.push_str(token);
                self.trigger_fluid(old, false);
            }
        }
    }

    fn handle_keyboard(&mut self, ctx: &egui::Context) {
        ctx.input(|i| {
            for event in &i.events {
                if let egui::Event::Text(t) = event {
                    for ch in t.chars() {
                        match ch {
                            '0'..='9' | '.' | '%' | '(' | ')' => self.press(&ch.to_string()),
                            '+' => self.press("+"),
                            '-' => self.press("-"),
                            '*' | 'x' | 'X' => self.press("×"),
                            '/' => self.press("÷"),
                            '=' => self.press("="),
                            _ => {}
                        }
                    }
                }
            }
            if i.key_pressed(egui::Key::Enter) {
                self.press("=");
            }
            if i.key_pressed(egui::Key::Backspace) {
                self.press("DEL");
            }
            if i.key_pressed(egui::Key::Escape) {
                self.press("AC");
            }
        });
    }
}

// Apple iOS / macOS signature critically-damped ease-out curve (zero bounce, silk deceleration)
fn apple_ease_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(4)
}

fn with_alpha(c: Color32, alpha_mul: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(
        c.r(),
        c.g(),
        c.b(),
        (c.a() as f32 * alpha_mul.clamp(0.0, 1.0)) as u8,
    )
}

fn dot_glyph(ch: char) -> Option<[u8; 7]> {
    Some(match ch {
        '0' => [0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110],
        '1' => [0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110],
        '2' => [0b01110, 0b10001, 0b00001, 0b00110, 0b01000, 0b10000, 0b11111],
        '3' => [0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110],
        '4' => [0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010],
        '5' => [0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110],
        '6' => [0b00110, 0b01000, 0b10000, 0b11110, 0b10001, 0b10001, 0b01110],
        '7' => [0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000],
        '8' => [0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110],
        '9' => [0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00010, 0b01100],
        '.' => [0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b01100, 0b01100],
        '+' => [0b00000, 0b00100, 0b00100, 0b11111, 0b00100, 0b00100, 0b00000],
        '-' | '−' => [0b00000, 0b00000, 0b00000, 0b11111, 0b00000, 0b00000, 0b00000],
        '×' | '*' => [0b00000, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b00000],
        '÷' | '/' => [0b00000, 0b00100, 0b00000, 0b11111, 0b00000, 0b00100, 0b00000],
        '%' => [0b11001, 0b11010, 0b00100, 0b00100, 0b01011, 0b10011, 0b00000],
        '=' => [0b00000, 0b00000, 0b11111, 0b00000, 0b11111, 0b00000, 0b00000],
        '(' => [0b00010, 0b00100, 0b01000, 0b01000, 0b01000, 0b00100, 0b00010],
        ')' => [0b01000, 0b00100, 0b00010, 0b00010, 0b00010, 0b00100, 0b01000],
        '^' => [0b00100, 0b01010, 0b10001, 0b00000, 0b00000, 0b00000, 0b00000],
        ' ' => [0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000],
        'A' => [0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001],
        'C' => [0b01110, 0b10001, 0b10000, 0b10000, 0b10000, 0b10001, 0b01110],
        'D' => [0b11110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b11110],
        'E' => [0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111],
        'L' => [0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111],
        's' => [0b00000, 0b00000, 0b01111, 0b10000, 0b01110, 0b00001, 0b11110],
        'i' => [0b00100, 0b00000, 0b01100, 0b00100, 0b00100, 0b00100, 0b01110],
        'n' => [0b00000, 0b00000, 0b10110, 0b11001, 0b10001, 0b10001, 0b10001],
        'c' => [0b00000, 0b00000, 0b01110, 0b10000, 0b10000, 0b10001, 0b01110],
        'o' => [0b00000, 0b00000, 0b01110, 0b10001, 0b10001, 0b10001, 0b01110],
        't' => [0b01000, 0b01000, 0b11100, 0b01000, 0b01000, 0b01001, 0b00110],
        'a' => [0b00000, 0b00000, 0b01110, 0b00001, 0b01111, 0b10001, 0b01111],
        'q' => [0b00000, 0b00000, 0b01101, 0b10011, 0b01111, 0b00001, 0b00001],
        'r' => [0b00000, 0b00000, 0b10110, 0b11001, 0b10000, 0b10000, 0b10000],
        'e' => [0b00000, 0b00000, 0b01110, 0b10001, 0b11111, 0b10000, 0b01110],
        _ => return None,
    })
}

fn draw_styled_text(
    painter: &egui::Painter,
    pos: Pos2,
    align: egui::Align2,
    text: &str,
    font_size: f32,
    color: Color32,
    style: FontStyle,
) {
    match style {
        FontStyle::DotMatrix | FontStyle::Kounter => {
            let glyphs: Vec<Option<[u8; 7]>> = text.chars().map(dot_glyph).collect();
            if glyphs.iter().all(|g| g.is_some()) && !glyphs.is_empty() {
                let cell = font_size / 7.2;
                let char_w = cell * 5.0;
                let char_gap = if style == FontStyle::Kounter { cell * 1.15 } else { cell * 1.45 };
                let total_w = glyphs.len() as f32 * char_w + (glyphs.len() - 1) as f32 * char_gap;
                let total_h = cell * 7.0;

                let origin_x = match align.x() {
                    egui::Align::Min => pos.x,
                    egui::Align::Center => pos.x - total_w * 0.5,
                    egui::Align::Max => pos.x - total_w,
                };
                let origin_y = match align.y() {
                    egui::Align::Min => pos.y,
                    egui::Align::Center => pos.y - total_h * 0.5,
                    egui::Align::Max => pos.y - total_h,
                };

                for (idx, glyph) in glyphs.into_iter().enumerate() {
                    let rows = glyph.unwrap();
                    let gx = origin_x + idx as f32 * (char_w + char_gap);
                    for (r, bits) in rows.into_iter().enumerate() {
                        for c in 0..5 {
                            if (bits >> (4 - c)) & 1 == 1 {
                                let cx = gx + (c as f32 + 0.5) * cell;
                                let cy = origin_y + (r as f32 + 0.5) * cell;
                                if style == FontStyle::DotMatrix {
                                    painter.circle_filled(Pos2::new(cx, cy), cell * 0.37, color);
                                } else {
                                    let r_box = Rect::from_center_size(
                                        Pos2::new(cx, cy),
                                        Vec2::splat(cell * 0.78),
                                    );
                                    painter.rect_filled(r_box, CornerRadius::same(1), color);
                                }
                            }
                        }
                    }
                }
                return;
            }
        }
        _ => {}
    }

    let (family, weight_offset) = match style {
        FontStyle::IbmTerminal => (FontFamily::Monospace, 0.9),
        FontStyle::Ntype => (FontFamily::Proportional, 1.15),
        _ => (FontFamily::Monospace, 0.8),
    };

    let font = FontId::new(font_size, family);
    painter.text(pos, align, text, font.clone(), color);
    painter.text(pos + Vec2::new(weight_offset, 0.0), align, text, font, color);
}

// --- Apple iOS / macOS Fluid Typography Motion ---
// Critically damped, zero-overshoot glide & crossfade:
// - Typing a digit: existing digits glide left smoothly while the new digit rises 6px & fades in.
// - Pressing `=`: the old expression drifts upward & fades out while the result glides up into focus.
fn draw_apple_fluid_expression(
    painter: &egui::Painter,
    right_bottom: Pos2,
    text: &str,
    prev_text: &str,
    base_size: f32,
    base_color: Color32,
    muted_color: Color32,
    style: FontStyle,
    anim_t: f32,
    is_equals: bool,
) {
    if anim_t >= 0.999 || text.is_empty() {
        draw_styled_text(
            painter,
            right_bottom,
            egui::Align2::RIGHT_BOTTOM,
            text,
            base_size,
            base_color,
            style,
        );
        return;
    }

    let ease = apple_ease_out(anim_t);

    if is_equals {
        // 1. Outgoing expression glides upward (-22px), scales down subtly, and fades out
        if !prev_text.is_empty() {
            let out_y = right_bottom.y - ease * 24.0;
            let out_scale = 1.0 - 0.14 * ease;
            let out_alpha = (1.0 - ease).powi(2);
            if out_alpha > 0.02 {
                draw_styled_text(
                    painter,
                    Pos2::new(right_bottom.x, out_y),
                    egui::Align2::RIGHT_BOTTOM,
                    prev_text,
                    base_size * out_scale,
                    with_alpha(muted_color, out_alpha * 0.85),
                    style,
                );
            }
        }

        // 2. Evaluated result rises smoothly from the preview slot (+18px -> 0px) with crisp opacity ramp
        let in_y = right_bottom.y + (1.0 - ease) * 18.0;
        let in_scale = 0.92 + 0.08 * ease;
        draw_styled_text(
            painter,
            Pos2::new(right_bottom.x, in_y),
            egui::Align2::RIGHT_BOTTOM,
            text,
            base_size * in_scale,
            with_alpha(base_color, 0.15 + 0.85 * ease),
            style,
        );
        return;
    }

    // Typing / editing: silky horizontal glide + gentle 6px vertical settle (no bounce)
    let mut chars = text.chars();
    let last_ch = chars.next_back().unwrap();
    let prefix: String = chars.collect();
    let last_str = last_ch.to_string();

    let char_advance = match style {
        FontStyle::DotMatrix => (base_size / 7.2) * 6.45,
        FontStyle::Kounter => (base_size / 7.2) * 6.15,
        FontStyle::IbmTerminal => base_size * 0.60,
        FontStyle::Ntype => base_size * 0.56,
    };

    if !prefix.is_empty() {
        draw_styled_text(
            painter,
            Pos2::new(right_bottom.x - char_advance * ease, right_bottom.y),
            egui::Align2::RIGHT_BOTTOM,
            &prefix,
            base_size,
            base_color,
            style,
        );
    }

    let y_settle = (1.0 - ease) * 6.5;
    let gentle_scale = 0.94 + 0.06 * ease;
    draw_styled_text(
        painter,
        Pos2::new(right_bottom.x, right_bottom.y + y_settle),
        egui::Align2::RIGHT_BOTTOM,
        &last_str,
        base_size * gentle_scale,
        with_alpha(base_color, ease),
        style,
    );
}

fn shade_color(c: Color32, factor: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(
        ((c.r() as f32 * factor).clamp(0.0, 255.0)) as u8,
        ((c.g() as f32 * factor).clamp(0.0, 255.0)) as u8,
        ((c.b() as f32 * factor).clamp(0.0, 255.0)) as u8,
        c.a(),
    )
}

fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    Color32::from_rgba_unmultiplied(
        (a.r() as f32 + (b.r() as f32 - a.r() as f32) * t) as u8,
        (a.g() as f32 + (b.g() as f32 - a.g() as f32) * t) as u8,
        (a.b() as f32 + (b.b() as f32 - a.b() as f32) * t) as u8,
        (a.a() as f32 + (b.a() as f32 - a.a() as f32) * t) as u8,
    )
}

fn paint_rounded_gradient(
    painter: &egui::Painter,
    rect: Rect,
    radius: f32,
    top_col: Color32,
    bot_col: Color32,
) {
    let r = radius.min(rect.width() * 0.5).min(rect.height() * 0.5);
    let segs = 14;
    let mut ring: Vec<Pos2> = Vec::with_capacity((segs + 1) * 4);

    let corners = [
        (Pos2::new(rect.right() - r, rect.bottom() - r), 0.0, std::f32::consts::FRAC_PI_2),
        (Pos2::new(rect.left() + r, rect.bottom() - r), std::f32::consts::FRAC_PI_2, std::f32::consts::PI),
        (Pos2::new(rect.left() + r, rect.top() + r), std::f32::consts::PI, 3.0 * std::f32::consts::FRAC_PI_2),
        (Pos2::new(rect.right() - r, rect.top() + r), 3.0 * std::f32::consts::FRAC_PI_2, std::f32::consts::TAU),
    ];

    for (center, a0, a1) in corners {
        for i in 0..=segs {
            let a = a0 + (a1 - a0) * (i as f32 / segs as f32);
            ring.push(Pos2::new(center.x + r * a.cos(), center.y + r * a.sin()));
        }
    }

    let h = rect.height().max(1.0);
    let mut mesh = Mesh::default();
    let center = rect.center();
    let mid_col = lerp_color(top_col, bot_col, 0.5);

    mesh.vertices.push(Vertex {
        pos: center,
        uv: Pos2::ZERO,
        color: mid_col,
    });

    for &pt in &ring {
        let t = (pt.y - rect.top()) / h;
        mesh.vertices.push(Vertex {
            pos: pt,
            uv: Pos2::ZERO,
            color: lerp_color(top_col, bot_col, t),
        });
    }

    let count = ring.len() as u32;
    for i in 0..count {
        let next = (i + 1) % count;
        mesh.add_triangle(0, 1 + i, 1 + next);
    }

    painter.add(Shape::mesh(mesh));
}

fn draw_skeuo_key(
    ui: &mut egui::Ui,
    id_salt: &str,
    label: &str,
    size: Vec2,
    bg: Color32,
    hover_bg: Color32,
    fg: Color32,
    font_size: f32,
    font_style: FontStyle,
) -> bool {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());

    // Smooth, unhurried Apple-like hover & tactile press transitions
    let hover_t = ui.ctx().animate_bool_with_time(
        ui.scope_id().with((id_salt, "hov")),
        resp.hovered(),
        0.16,
    );
    let press_t = ui.ctx().animate_bool_with_time(
        ui.scope_id().with((id_salt, "prs")),
        resp.is_pointer_button_down_on(),
        0.10,
    );

    let r_val = 22.0_f32.min(size.x * 0.35).min(size.y * 0.35);
    let radius = CornerRadius::same(r_val.round() as u8);
    let press_offset = press_t * 2.0;
    let key_rect = rect.translate(Vec2::new(0.0, press_offset));

    // 1. Soft Ambient Drop Shadow + Physical 3D Keycap Skirt
    let shadow_alpha = ((1.0 - press_t * 0.5) * 90.0) as u8;
    ui.painter().rect_filled(
        rect.translate(Vec2::new(0.0, 4.5 - press_t * 2.0)).expand(0.5),
        CornerRadius::same((r_val.round() as u8).saturating_add(2)),
        Color32::from_rgba_unmultiplied(6, 5, 4, shadow_alpha),
    );
    ui.painter().rect_filled(
        rect.translate(Vec2::new(0.0, 2.5 - press_t * 1.5)),
        radius,
        shade_color(bg, 0.56),
    );

    // 2. Clean Anti-Aliased Keycap Body + Inset Vertical Gradient
    let base = lerp_color(bg, hover_bg, hover_t);
    ui.painter().rect_filled(key_rect, radius, base);

    let top_grad = shade_color(base, 1.06 - press_t * 0.04);
    let bot_grad = shade_color(base, 0.90);
    let inset_rect = key_rect.shrink(1.5);
    let inset_r = (r_val - 1.5).max(2.0);
    paint_rounded_gradient(ui.painter(), inset_rect, inset_r, top_grad, bot_grad);

    // 3. Keycap Label (subtle 2% compression on press)
    let key_scale = 1.0 - press_t * 0.025;
    draw_styled_text(
        ui.painter(),
        key_rect.center() + Vec2::new(0.0, 1.0),
        egui::Align2::CENTER_CENTER,
        label,
        font_size * key_scale,
        Color32::from_rgba_unmultiplied(0, 0, 0, 28),
        font_style,
    );
    draw_styled_text(
        ui.painter(),
        key_rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        font_size * key_scale,
        fg,
        font_style,
    );

    resp.clicked()
}

impl eframe::App for CalcApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.handle_keyboard(&ctx);

        let dt = ctx.input(|i| i.unstable_dt).min(0.05);

        // Relaxed, unhurried Apple-grade 280ms–320ms critically-damped duration
        if self.anim_t < 1.0 {
            self.anim_t = (self.anim_t + dt * 3.3).min(1.0);
            ctx.request_repaint();
        }
        if self.preview_t < 1.0 {
            self.preview_t = (self.preview_t + dt * 3.5).min(1.0);
            ctx.request_repaint();
        }
        if self.copied_timer > 0.0 {
            self.copied_timer -= dt;
            ctx.request_repaint();
        }

        // Smooth fade transition for the session history overlay
        let target_hist = if self.show_history { 1.0 } else { 0.0 };
        if (self.history_t - target_hist).abs() > 0.001 {
            let step = dt * 4.5;
            self.history_t = if self.history_t < target_hist {
                (self.history_t + step).min(1.0)
            } else {
                (self.history_t - step).max(0.0)
            };
            ctx.request_repaint();
        }

        let pal = self.theme.colors();
        let live_result = evaluate(&self.expr).map(format_num);

        let current_preview = live_result.clone().unwrap_or_default();
        if current_preview != self.last_preview {
            self.last_preview = current_preview;
            self.preview_t = 0.0;
            ctx.request_repaint();
        }

        // Equal 22px padding on ALL sides + theme-colored outer frame border
        egui::CentralPanel::default()
            .frame(
                egui::Frame::NONE
                    .fill(pal.bg_dark)
                    .stroke(Stroke::new(2.0, pal.frame_border))
                    .inner_margin(22.0),
            )
            .show(ui, |ui| {
                // 1. Top Header Bar: Mode Pill + Font Switcher + Theme Switcher
                let bar_h = 34.0;
                let avail_w = ui.available_width();
                let top_rect = Rect::from_min_size(ui.cursor().min, Vec2::new(avail_w, bar_h));
                ui.allocate_exact_size(Vec2::new(avail_w, bar_h), Sense::hover());

                let mode_w = 148.0;
                let mode_rect = Rect::from_min_size(top_rect.min, Vec2::new(mode_w, bar_h));
                ui.painter().rect_filled(mode_rect, CornerRadius::same(17), pal.display_border);
                ui.painter()
                    .rect_filled(mode_rect.shrink(1.0), CornerRadius::same(16), pal.display_bg);

                ui.scope_builder(egui::UiBuilder::new().max_rect(mode_rect.shrink(3.0)), |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        let pill_w = (mode_rect.width() - 10.0) * 0.5;
                        for (label, tab_val) in [("Simple", Tab::Simple), ("Sci", Tab::Scientific)] {
                            let active = self.tab == tab_val;
                            let btn = egui::Button::new(
                                RichText::new(label)
                                    .font(FontId::new(12.0, FontFamily::Monospace))
                                    .strong()
                                    .color(if active { Color32::WHITE } else { pal.text_muted }),
                            )
                            .fill(if active { pal.btn_accent } else { Color32::TRANSPARENT })
                            .stroke(Stroke::NONE)
                            .corner_radius(CornerRadius::same(14))
                            .min_size(Vec2::new(pill_w, 28.0));

                            if ui.add(btn).clicked() {
                                self.tab = tab_val;
                            }
                        }
                    });
                });

                // Theme Switcher Pill (far right)
                let theme_w = 88.0;
                let theme_rect = Rect::from_min_size(
                    Pos2::new(top_rect.right() - theme_w, top_rect.top()),
                    Vec2::new(theme_w, bar_h),
                );
                let theme_resp =
                    ui.interact(theme_rect, ui.scope_id().with("theme_btn"), Sense::click());
                ui.painter().rect_filled(
                    theme_rect,
                    CornerRadius::same(17),
                    if theme_resp.hovered() {
                        pal.btn_accent
                    } else {
                        pal.display_border
                    },
                );
                ui.painter()
                    .rect_filled(theme_rect.shrink(1.0), CornerRadius::same(16), pal.display_bg);
                ui.painter().circle_filled(
                    Pos2::new(theme_rect.left() + 14.0, theme_rect.center().y),
                    5.0,
                    pal.btn_accent,
                );
                ui.painter().text(
                    Pos2::new(theme_rect.left() + 24.0, theme_rect.center().y),
                    egui::Align2::LEFT_CENTER,
                    self.theme.name(),
                    FontId::new(11.5, FontFamily::Monospace),
                    pal.text_light,
                );
                if theme_resp.clicked() {
                    self.theme = self.theme.next();
                }

                // Font Style Switcher Pill (middle-right)
                let font_w = 86.0;
                let font_rect = Rect::from_min_size(
                    Pos2::new(theme_rect.left() - font_w - 6.0, top_rect.top()),
                    Vec2::new(font_w, bar_h),
                );
                let font_resp =
                    ui.interact(font_rect, ui.scope_id().with("font_btn"), Sense::click());
                ui.painter().rect_filled(
                    font_rect,
                    CornerRadius::same(17),
                    if font_resp.hovered() {
                        pal.btn_accent
                    } else {
                        pal.display_border
                    },
                );
                ui.painter()
                    .rect_filled(font_rect.shrink(1.0), CornerRadius::same(16), pal.display_bg);
                ui.painter().text(
                    font_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    self.font_style.name(),
                    FontId::new(11.5, FontFamily::Monospace),
                    pal.text_light,
                );
                if font_resp.clicked() {
                    self.font_style = self.font_style.next();
                    self.trigger_fluid(String::new(), false);
                }

                ui.add_space(16.0);

                // 2. Recessed Skeuomorphic Display Well
                let disp_height = 152.0;
                let (disp_rect, _) = ui.allocate_exact_size(
                    Vec2::new(ui.available_width(), disp_height),
                    Sense::hover(),
                );

                let painter = ui.painter_at(disp_rect);
                let disp_r = 22.0;

                painter.rect_filled(disp_rect, CornerRadius::same(22), pal.display_border);
                painter.rect_filled(
                    disp_rect.shrink(1.5),
                    CornerRadius::same(20),
                    Color32::from_rgb(16, 12, 10),
                );
                paint_rounded_gradient(
                    &painter,
                    disp_rect.shrink(3.0),
                    disp_r - 3.0,
                    shade_color(pal.display_bg, 0.86),
                    shade_color(pal.display_bg, 1.06),
                );

                // Copy Pill Button (top-right inside display)
                let copy_w = if self.copied_timer > 0.0 { 68.0 } else { 54.0 };
                let copy_rect = Rect::from_min_size(
                    Pos2::new(disp_rect.right() - copy_w - 14.0, disp_rect.top() + 14.0),
                    Vec2::new(copy_w, 26.0),
                );
                let copy_resp =
                    ui.interact(copy_rect, ui.scope_id().with("copy_btn"), Sense::click());
                painter.rect_filled(copy_rect, CornerRadius::same(13), pal.display_border);
                painter.rect_filled(
                    copy_rect.shrink(1.0),
                    CornerRadius::same(12),
                    if self.copied_timer > 0.0 {
                        pal.btn_accent
                    } else if copy_resp.hovered() {
                        pal.display_border
                    } else {
                        pal.bg_dark
                    },
                );
                let copy_label = if self.copied_timer > 0.0 { "Copied" } else { "Copy" };
                painter.text(
                    copy_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    copy_label,
                    FontId::new(11.5, FontFamily::Monospace),
                    if self.copied_timer > 0.0 {
                        Color32::WHITE
                    } else {
                        pal.text_muted
                    },
                );
                if copy_resp.clicked() {
                    let to_copy = live_result.clone().unwrap_or_else(|| self.expr.clone());
                    if !to_copy.is_empty() {
                        ctx.copy_text(to_copy);
                        self.copied_timer = 1.2;
                    }
                }

                // History Pill Button (to the left of Copy inside display)
                let hist_w = 50.0;
                let hist_rect = Rect::from_min_size(
                    Pos2::new(copy_rect.left() - hist_w - 6.0, disp_rect.top() + 14.0),
                    Vec2::new(hist_w, 26.0),
                );
                let hist_resp =
                    ui.interact(hist_rect, ui.scope_id().with("hist_btn"), Sense::click());
                painter.rect_filled(hist_rect, CornerRadius::same(13), pal.display_border);
                painter.rect_filled(
                    hist_rect.shrink(1.0),
                    CornerRadius::same(12),
                    if self.show_history {
                        pal.btn_accent
                    } else if hist_resp.hovered() {
                        pal.display_border
                    } else {
                        pal.bg_dark
                    },
                );
                painter.text(
                    hist_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    "Hist",
                    FontId::new(11.5, FontFamily::Monospace),
                    if self.show_history {
                        Color32::WHITE
                    } else {
                        pal.text_muted
                    },
                );
                if hist_resp.clicked() {
                    self.show_history = !self.show_history;
                }

                // Smooth crossfade between Expression/Preview and Session History
                let hist_ease = apple_ease_out(self.history_t);
                let expr_alpha = 1.0 - hist_ease;

                if expr_alpha > 0.01 {
                    let expr_text = if self.expr.is_empty() { "0" } else { &self.expr };
                    let expr_size = if expr_text.len() > 15 {
                        24.0
                    } else if expr_text.len() > 10 {
                        31.0
                    } else {
                        38.0
                    };

                    draw_apple_fluid_expression(
                        &painter,
                        Pos2::new(disp_rect.right() - 20.0, disp_rect.bottom() - 52.0),
                        expr_text,
                        &self.prev_expr,
                        expr_size,
                        with_alpha(pal.text_light, expr_alpha),
                        with_alpha(pal.text_muted, expr_alpha),
                        self.font_style,
                        self.anim_t,
                        self.is_equals_transition,
                    );

                    if let Some(ref res) = live_result {
                        if res != expr_text {
                            let res_ease = apple_ease_out(self.preview_t);
                            let res_y_offset = (1.0 - res_ease) * 6.0;
                            draw_styled_text(
                                &painter,
                                Pos2::new(
                                    disp_rect.right() - 20.0,
                                    disp_rect.bottom() - 16.0 + res_y_offset,
                                ),
                                egui::Align2::RIGHT_BOTTOM,
                                &format!("= {}", res),
                                20.0,
                                with_alpha(pal.text_muted, (0.25 + 0.75 * res_ease) * expr_alpha),
                                self.font_style,
                            );
                        }
                    }
                }

                if hist_ease > 0.01 {
                    let list_rect = Rect::from_min_max(
                        Pos2::new(disp_rect.left() + 14.0, disp_rect.top() + 46.0),
                        Pos2::new(disp_rect.right() - 14.0, disp_rect.bottom() - 10.0),
                    );
                    ui.scope_builder(egui::UiBuilder::new().max_rect(list_rect), |ui| {
                        egui::ScrollArea::vertical()
                            .id_salt("hist_scroll")
                            .show(ui, |ui| {
                                if self.history.is_empty() {
                                    ui.centered_and_justified(|ui| {
                                        ui.label(
                                            RichText::new("No calculations yet")
                                                .font(FontId::new(13.0, FontFamily::Monospace))
                                                .color(with_alpha(pal.text_muted, hist_ease)),
                                        );
                                    });
                                } else {
                                    for (h_expr, h_res) in self.history.clone() {
                                        let row_resp = ui.add(
                                            egui::Button::new(
                                                RichText::new(format!("{} = {}", h_expr, h_res))
                                                    .font(FontId::new(13.0, FontFamily::Monospace))
                                                    .color(with_alpha(pal.text_light, hist_ease)),
                                            )
                                            .fill(Color32::TRANSPARENT)
                                            .stroke(Stroke::NONE)
                                            .min_size(Vec2::new(ui.available_width(), 22.0)),
                                        );
                                        if row_resp.hovered() {
                                            ui.painter().rect_filled(
                                                row_resp.rect,
                                                CornerRadius::same(6),
                                                with_alpha(pal.display_border, 0.35 * hist_ease),
                                            );
                                        }
                                        if row_resp.clicked() {
                                            let old = self.expr.clone();
                                            self.expr = h_res;
                                            self.show_history = false;
                                            self.trigger_fluid(old, true);
                                        }
                                    }
                                }
                            });
                    });
                }

                ui.add_space(16.0);

                // Optional Scientific Row
                if self.tab == Tab::Scientific {
                    let sci_keys = ["sin(", "cos(", "tan(", "sqrt(", "^"];
                    let gap = 12.0;
                    let w = (ui.available_width() - gap * 4.0) / 5.0;
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = gap;
                        for k in sci_keys {
                            if draw_skeuo_key(
                                ui,
                                k,
                                k,
                                Vec2::new(w, 40.0),
                                pal.btn_op,
                                pal.btn_op_hover,
                                pal.text_light,
                                13.0,
                                self.font_style,
                            ) {
                                self.press(k);
                            }
                        }
                    });
                    ui.add_space(12.0);
                }

                // 3. 5x4 Skeuomorphic Keypad Grid (Equally Spaced & Inset From All Borders)
                let rows: [[(&str, Color32, Color32, Color32, f32); 4]; 5] = [
                    [
                        ("AC", pal.btn_accent, pal.btn_accent_hover, Color32::WHITE, 20.0),
                        ("%", pal.btn_op, pal.btn_op_hover, pal.text_light, 22.0),
                        ("()", pal.btn_op, pal.btn_op_hover, pal.text_light, 21.0),
                        ("÷", pal.btn_op, pal.btn_op_hover, pal.text_light, 25.0),
                    ],
                    [
                        ("7", pal.btn_num, pal.btn_num_hover, pal.text_dark, 24.0),
                        ("8", pal.btn_num, pal.btn_num_hover, pal.text_dark, 24.0),
                        ("9", pal.btn_num, pal.btn_num_hover, pal.text_dark, 24.0),
                        ("×", pal.btn_op, pal.btn_op_hover, pal.text_light, 24.0),
                    ],
                    [
                        ("4", pal.btn_num, pal.btn_num_hover, pal.text_dark, 24.0),
                        ("5", pal.btn_num, pal.btn_num_hover, pal.text_dark, 24.0),
                        ("6", pal.btn_num, pal.btn_num_hover, pal.text_dark, 24.0),
                        ("-", pal.btn_op, pal.btn_op_hover, pal.text_light, 26.0),
                    ],
                    [
                        ("1", pal.btn_num, pal.btn_num_hover, pal.text_dark, 24.0),
                        ("2", pal.btn_num, pal.btn_num_hover, pal.text_dark, 24.0),
                        ("3", pal.btn_num, pal.btn_num_hover, pal.text_dark, 24.0),
                        ("+", pal.btn_op, pal.btn_op_hover, pal.text_light, 25.0),
                    ],
                    [
                        ("0", pal.btn_num, pal.btn_num_hover, pal.text_dark, 24.0),
                        (".", pal.btn_num, pal.btn_num_hover, pal.text_dark, 24.0),
                        ("DEL", pal.btn_back, pal.btn_back_hover, Color32::WHITE, 18.0),
                        ("=", pal.btn_accent, pal.btn_accent_hover, Color32::WHITE, 25.0),
                    ],
                ];

                let gap = 12.0;
                let avail = ui.available_size() - Vec2::new(0.0, 4.0);
                let btn_w = (avail.x - gap * 3.0) / 4.0;
                let btn_h = (avail.y - gap * 4.0) / 5.0;

                for (r_idx, row) in rows.into_iter().enumerate() {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = gap;
                        for (label, bg, hover_bg, fg, fsize) in row {
                            if draw_skeuo_key(
                                ui,
                                label,
                                label,
                                Vec2::new(btn_w, btn_h),
                                bg,
                                hover_bg,
                                fg,
                                fsize,
                                self.font_style,
                            ) {
                                self.press(label);
                            }
                        }
                    });
                    if r_idx < 4 {
                        ui.add_space(gap);
                    }
                }
            });
    }
}

fn format_num(v: f64) -> String {
    if !v.is_finite() {
        return "Error".to_string();
    }
    let rounded = (v * 1e10).round() / 1e10;
    if (rounded.fract()).abs() < 1e-10 {
        format!("{}", rounded as i64)
    } else {
        format!("{}", rounded)
    }
}

fn evaluate(input: &str) -> Option<f64> {
    let s = input
        .replace('×', "*")
        .replace('÷', "/")
        .replace(' ', "");
    if s.is_empty() {
        return None;
    }
    let mut p = Parser {
        src: s.as_bytes(),
        pos: 0,
    };
    let val = p.parse_expr()?;
    if p.pos == p.src.len() && val.is_finite() {
        Some(val)
    } else {
        None
    }
}

struct Parser<'a> {
    src: &'a [u8],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<u8> {
        self.src.get(self.pos).copied()
    }

    fn parse_expr(&mut self) -> Option<f64> {
        let mut left = self.parse_term()?;
        while let Some(op @ (b'+' | b'-')) = self.peek() {
            self.pos += 1;
            let right = self.parse_term()?;
            left = if op == b'+' { left + right } else { left - right };
        }
        Some(left)
    }

    fn parse_term(&mut self) -> Option<f64> {
        let mut left = self.parse_power()?;
        while let Some(op @ (b'*' | b'/')) = self.peek() {
            self.pos += 1;
            let right = self.parse_power()?;
            if op == b'*' {
                left *= right;
            } else {
                if right == 0.0 {
                    return None;
                }
                left /= right;
            }
        }
        Some(left)
    }

    fn parse_power(&mut self) -> Option<f64> {
        let base = self.parse_postfix()?;
        if self.peek() == Some(b'^') {
            self.pos += 1;
            let exp = self.parse_power()?;
            Some(base.powf(exp))
        } else {
            Some(base)
        }
    }

    fn parse_postfix(&mut self) -> Option<f64> {
        let mut val = self.parse_unary()?;
        while self.peek() == Some(b'%') {
            self.pos += 1;
            val /= 100.0;
        }
        Some(val)
    }

    fn parse_unary(&mut self) -> Option<f64> {
        if self.peek() == Some(b'-') {
            self.pos += 1;
            return Some(-self.parse_unary()?);
        }
        if self.peek() == Some(b'+') {
            self.pos += 1;
            return self.parse_unary();
        }
        self.parse_primary()
    }

    fn parse_primary(&mut self) -> Option<f64> {
        if self.peek() == Some(b'(') {
            self.pos += 1;
            let val = self.parse_expr()?;
            if self.peek() == Some(b')') {
                self.pos += 1;
                return Some(val);
            }
            return None;
        }

        let rest = std::str::from_utf8(&self.src[self.pos..]).ok()?;
        for (func, len) in [("sin(", 4), ("cos(", 4), ("tan(", 4), ("sqrt(", 5)] {
            if rest.starts_with(func) {
                self.pos += len;
                let inner = self.parse_expr()?;
                if self.peek() == Some(b')') {
                    self.pos += 1;
                }
                return Some(match func {
                    "sin(" => inner.to_radians().sin(),
                    "cos(" => inner.to_radians().cos(),
                    "tan(" => inner.to_radians().tan(),
                    _ => inner.sqrt(),
                });
            }
        }

        let start = self.pos;
        while let Some(b'0'..=b'9' | b'.') = self.peek() {
            self.pos += 1;
        }
        if start == self.pos {
            return None;
        }
        std::str::from_utf8(&self.src[start..self.pos])
            .ok()?
            .parse::<f64>()
            .ok()
    }
}

fn generate_app_icon() -> IconData {
    let size = 64u32;
    let mut rgba = vec![0u8; (size * size * 4) as usize];

    let bg = [34u8, 26, 22, 255];
    let border = [74u8, 59, 50, 255];
    let screen = [50u8, 38, 32, 255];
    let cream = [245u8, 233, 210, 255];
    let taupe = [138u8, 118, 101, 255];
    let orange = [243u8, 94, 22, 255];

    let in_rounded_rect = |x: f32, y: f32, rx: f32, ry: f32, rw: f32, rh: f32, r: f32| -> bool {
        let cx = x.clamp(rx + r, rx + rw - r);
        let cy = y.clamp(ry + r, ry + rh - r);
        let dx = x - cx;
        let dy = y - cy;
        (dx * dx + dy * dy) <= r * r
    };

    for y in 0..size {
        for x in 0..size {
            let fx = x as f32 + 0.5;
            let fy = y as f32 + 0.5;
            let idx = ((y * size + x) * 4) as usize;

            if !in_rounded_rect(fx, fy, 2.0, 2.0, 60.0, 60.0, 14.0) {
                continue;
            }

            let mut col = if !in_rounded_rect(fx, fy, 4.0, 4.0, 56.0, 56.0, 12.0) {
                border
            } else {
                bg
            };

            if in_rounded_rect(fx, fy, 9.0, 9.0, 46.0, 14.0, 4.0) {
                col = screen;
                if fx >= 13.0 && fx <= 19.0 && fy >= 14.0 && fy <= 18.0 {
                    col = orange;
                }
                if fx >= 34.0 && fx <= 51.0 && fy >= 14.0 && fy <= 18.0 {
                    col = cream;
                }
            }

            if in_rounded_rect(fx, fy, 9.0, 27.0, 21.0, 13.0, 3.5) {
                col = cream;
            } else if in_rounded_rect(fx, fy, 34.0, 27.0, 21.0, 13.0, 3.5) {
                col = taupe;
            } else if in_rounded_rect(fx, fy, 9.0, 43.0, 21.0, 13.0, 3.5) {
                col = taupe;
            } else if in_rounded_rect(fx, fy, 34.0, 43.0, 21.0, 13.0, 3.5) {
                col = orange;
            }

            rgba[idx..idx + 4].copy_from_slice(&col);
        }
    }

    IconData {
        rgba,
        width: size,
        height: size,
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([400.0, 670.0])
            .with_min_inner_size([360.0, 600.0])
            .with_icon(Arc::new(generate_app_icon()))
            .with_title("Calculator"),
        ..Default::default()
    };

    eframe::run_native(
        "Calculator",
        options,
        Box::new(|_cc| Ok(Box::new(CalcApp::default()))),
    )
}