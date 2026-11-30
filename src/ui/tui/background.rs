use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use ratatui::Frame;

#[cfg(test)]
mod tests;

const FIELD_SCALE: f32 = 8.0;
const GRID: i32 = FIELD_SCALE as i32 + 2;
const WAVE_SPEED: f32 = 0.7;
const PULSE_SPEED: f32 = 0.6;
const JITTER: f32 = 0.42;
const TAU: f32 = std::f32::consts::PI * 2.0;

/// 深海シアン。背景なのでピークでもキャンバスより暗い。
const BASE: (u8, u8, u8) = (8, 11, 13);
const STOPS: [(u8, u8, u8); 4] = [(13, 21, 24), (19, 34, 38), (27, 51, 56), (39, 75, 80)];

fn hash(x: i32, y: i32) -> f32 {
    let value = ((x as f32 * 127.1 + y as f32 * 311.7).sin() * 43758.5453) as f64;
    (value - value.floor()) as f32
}

/// 1フレーム分の特徴点オフセット。三角関数はここでだけ計算する。
struct Features {
    offsets: Vec<(f32, f32)>,
}

impl Features {
    fn new(phase: f32) -> Self {
        let mut offsets = Vec::with_capacity((GRID * GRID) as usize);
        for cy in -1..=FIELD_SCALE as i32 {
            for cx in -1..=FIELD_SCALE as i32 {
                let h1 = hash(cx, cy);
                let h2 = hash(cx + 31, cy + 17);
                let x = 0.5 + JITTER * (phase * WAVE_SPEED + h1 * TAU).sin();
                let y = 0.5 + JITTER * (phase * PULSE_SPEED + h2 * TAU).cos();
                offsets.push((x, y));
            }
        }
        Self { offsets }
    }

    fn get(&self, cx: i32, cy: i32) -> (f32, f32) {
        let index = ((cy + 1) * GRID + (cx + 1)) as usize;
        self.offsets[index]
    }
}

/// 正規化座標から、水底の集光強度を求める。
fn intensity_at(features: &Features, u: f32, v: f32) -> f32 {
    let x = u * FIELD_SCALE;
    let y = v * FIELD_SCALE;
    let ix = x.floor() as i32;
    let iy = y.floor() as i32;
    let fx = x - ix as f32;
    let fy = y - iy as f32;
    let mut nearest = 8.0f32;

    for dy in -1..=1 {
        for dx in -1..=1 {
            let cell_x = ix + dx;
            let cell_y = iy + dy;
            let (offset_x, offset_y) = features.get(cell_x, cell_y);
            let px = dx as f32 + offset_x - fx;
            let py = dy as f32 + offset_y - fy;
            nearest = nearest.min(px.hypot(py));
        }
    }
    (nearest * 1.15).min(1.0).powf(3.2)
}

/// 単一サンプル用のラッパー。テストと比較に使用する。
#[cfg(test)]
pub fn caustic_intensity(u: f32, v: f32, phase: f32) -> f32 {
    let features = Features::new(phase);
    intensity_at(&features, u, v)
}

fn palette(intensity: f32) -> Color {
    let scaled = intensity.clamp(0.0, 1.0) * STOPS.len() as f32;
    let index = (scaled as usize).min(STOPS.len() - 1);
    let fraction = scaled - index as f32;
    let from = if index == 0 { BASE } else { STOPS[index - 1] };
    let to = STOPS[index];
    let lerp = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * fraction) as u8;
    Color::Rgb(lerp(from.0, to.0), lerp(from.1, to.1), lerp(from.2, to.2))
}

/// 画面中央を暗く、外周へ明るくするビネット。
fn vignette(u: f32, v: f32) -> f32 {
    let dx = (u - 0.5) * 2.0;
    let dy = (v - 0.5) * 2.0;
    let distance = dx.hypot(dy);
    ((distance - 0.15) * 1.15).clamp(0.25, 1.0)
}

fn sample_color(features: &Features, u: f32, v: f32) -> Color {
    palette((intensity_at(features, u, v) * vignette(u, v)).clamp(0.0, 1.0))
}

/// 端末全域へコースティクスを描画する。
pub fn render_background(frame: &mut Frame, area: Rect, tick: usize) {
    if area.width == 0 || area.height == 0 {
        return;
    }
    // 50ms tick ごとに位相を0.05進める。約180tick（9秒）で一周期。
    let phase = tick as f32 * 0.05;
    let features = Features::new(phase);
    let width = area.width as f32;
    let height = area.height as f32 * 2.0;
    for cell_y in 0..area.height {
        let spans: Vec<Span<'static>> = (0..area.width)
            .map(|cell_x| {
                let u = (cell_x as f32 + 0.5) / width;
                let top_v = ((cell_y * 2) as f32 + 0.5) / height;
                let bottom_v = ((cell_y * 2 + 1) as f32 + 0.5) / height;
                let style = Style::default()
                    .fg(sample_color(&features, u, top_v))
                    .bg(sample_color(&features, u, bottom_v));
                Span::styled("▀", style)
            })
            .collect();
        frame.render_widget(
            Paragraph::new(Line::from(spans)),
            Rect::new(area.x, area.y + cell_y, area.width, 1),
        );
    }
}
