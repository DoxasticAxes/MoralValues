//! Draws the result compass as a survey chart. Colours come from the custom
//! properties in `style.css`; label positions from [`crate::labels`].

use std::f64::consts::PI;

use wasm_bindgen::{JsCast, JsValue};
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

use crate::{
    data::QuizData,
    labels::{self, Item, Rect},
    scoring::{Results, to_fixed},
};

const SERIF: &str = "Newsreader, Georgia, serif";
const MONO: &str = "'IBM Plex Mono', ui-monospace, monospace";

/// Every face the chart letters with; canvas text does not trigger loading.
pub const FONTS: [&str; 4] = [
    "400 13px Newsreader",
    "600 13px Newsreader",
    "400 11px 'IBM Plex Mono'",
    "500 11px 'IBM Plex Mono'",
];

/// Chart measurements, in CSS pixels, for a plate of a given size.
#[derive(Debug, Clone, Copy)]
pub struct Plate {
    pub w: f64,
    pub h: f64,
    /// The plotting area, inside the neatline.
    pub plot: Rect,
    pub label_size: f64,
    pub mono_size: f64,
    /// Thickness of the graduated border.
    pub neatline: f64,
}

impl Plate {
    pub fn new(w: f64, h: f64) -> Self {
        let (label_size, mono_size, left, right, top, bottom) = if w < 560.0 {
            (
                (w / 30.0).clamp(11.0, 12.0),
                (w / 34.0).clamp(9.5, 10.5),
                42.0,
                24.0,
                28.0,
                58.0,
            )
        } else {
            (w.clamp(680.0, 760.0) / 50.0, 12.0, 58.0, 42.0, 42.0, 76.0)
        };
        Self {
            w,
            h,
            plot: Rect {
                x: left,
                y: top,
                w: w - left - right,
                h: h - top - bottom,
            },
            label_size,
            mono_size,
            neatline: if w < 560.0 { 5.0 } else { 7.0 },
        }
    }

    pub fn px(&self, x: f64, y: f64) -> (f64, f64) {
        (
            self.plot.x + (x + 10.0) / 20.0 * self.plot.w,
            self.plot.y + (10.0 - y) / 20.0 * self.plot.h,
        )
    }

    pub fn line_height(&self) -> f64 {
        self.label_size * 1.12
    }

    /// The reader's marker and its "YOU" caption, which labels must avoid.
    /// The caption sits above the marker when there is no room below.
    pub fn you(&self, x: f64, y: f64) -> [Rect; 2] {
        let (ux, uy) = self.px(x, y);
        let (w, h) = (self.mono_size * 2.2, self.mono_size * 1.1);
        let floor = self.plot.y + self.plot.h;
        let below = uy + 13.0 + h <= floor - 2.0;
        let cy = if below { uy + 13.0 } else { uy - 13.0 - h };
        let cx = (ux - w / 2.0).clamp(self.plot.x + 2.0, self.plot.x + self.plot.w - w - 2.0);
        [
            Rect::centered(ux, uy, 24.0, 24.0),
            Rect { x: cx, y: cy, w, h },
        ]
    }

    /// Label layout for every framework. `measure` gives the width of a line.
    pub fn place_labels(
        &self,
        data: &QuizData,
        user: (f64, f64),
        measure: impl Fn(&str) -> f64,
    ) -> Vec<(Vec<String>, labels::Placement)> {
        let wrappings: Vec<_> = data
            .frameworks
            .iter()
            .map(|fw| labels::wrappings(&fw.name))
            .collect();
        let items: Vec<Item> = data
            .frameworks
            .iter()
            .zip(&wrappings)
            .map(|(fw, wraps)| Item {
                at: self.px(fw.x, fw.y),
                sizes: wraps
                    .iter()
                    .map(|lines| {
                        let w = lines.iter().map(|l| measure(l)).fold(0.0, f64::max);
                        (w, lines.len() as f64 * self.line_height())
                    })
                    .collect(),
            })
            .collect();
        labels::place(
            &items,
            &self.you(user.0, user.1),
            self.plot,
            self.px(0.0, 0.0),
        )
        .into_iter()
        .zip(wrappings)
        .map(|(p, mut wraps)| (wraps.swap_remove(p.wrap), p))
        .collect()
    }
}

/// Draws to a canvas on the page at its displayed size. Does nothing while the
/// canvas is hidden. Without results, draws the empty chart.
pub fn draw(
    canvas: &HtmlCanvasElement,
    data: &QuizData,
    results: Option<&Results>,
) -> Result<(), JsValue> {
    let (w, h) = (canvas.client_width(), canvas.client_height());
    if w == 0 || h == 0 {
        return Ok(());
    }
    let ratio = leptos::prelude::window().device_pixel_ratio().max(1.0);
    render(canvas, f64::from(w), f64::from(h), ratio, data, results)
}

/// The chart as a PNG data URL, independent of screen size.
pub fn export(data: &QuizData, results: &Results) -> Result<String, JsValue> {
    let canvas: HtmlCanvasElement = leptos::prelude::document()
        .create_element("canvas")?
        .dyn_into()?;
    render(&canvas, 900.0, 900.0, 2.0, data, Some(results))?;
    canvas.to_data_url_with_type("image/png")
}

struct Palette {
    bg: String,
    fg: String,
    muted: String,
    accent: String,
    /// Top-left, top-right, bottom-left, bottom-right.
    tints: [String; 4],
}

impl Palette {
    fn from_css() -> Result<Self, JsValue> {
        let root = leptos::prelude::document()
            .document_element()
            .ok_or("no document element")?;
        let style = leptos::prelude::window()
            .get_computed_style(&root)?
            .ok_or("no computed style")?;
        let get = |name| -> Result<String, JsValue> {
            Ok(style.get_property_value(name)?.trim().to_owned())
        };
        Ok(Self {
            bg: get("--bg")?,
            fg: get("--fg")?,
            muted: get("--muted")?,
            accent: get("--accent")?,
            tints: [
                get("--tint-high-high")?,
                get("--tint-low-high")?,
                get("--tint-high-low")?,
                get("--tint-low-low")?,
            ],
        })
    }
}

fn render(
    canvas: &HtmlCanvasElement,
    w: f64,
    h: f64,
    ratio: f64,
    data: &QuizData,
    results: Option<&Results>,
) -> Result<(), JsValue> {
    canvas.set_width((w * ratio).round() as u32);
    canvas.set_height((h * ratio).round() as u32);
    let Some(ctx) = canvas.get_context("2d")? else {
        return Ok(());
    };
    let ctx: CanvasRenderingContext2d = ctx.dyn_into()?;
    ctx.scale(ratio, ratio)?;

    let plate = Plate::new(w, h);
    let colors = Palette::from_css()?;
    ctx.set_fill_style_str(&colors.bg);
    ctx.fill_rect(0.0, 0.0, w, h);

    draw_grid(&ctx, &plate, &colors);
    draw_neatline(&ctx, &plate, &colors);
    draw_axis_text(&ctx, &plate, &colors)?;
    match results {
        Some(results) => draw_results(&ctx, &plate, &colors, data, results),
        None => data.frameworks.iter().try_for_each(|fw| {
            let (x, y) = plate.px(fw.x, fw.y);
            ctx.set_fill_style_str(&colors.fg);
            dot(&ctx, x, y, 2.5)
        }),
    }
}

/// Snaps to the middle of a pixel so 1px lines stay crisp.
fn crisp(v: f64) -> f64 {
    v.floor() + 0.5
}

fn line(ctx: &CanvasRenderingContext2d, from: (f64, f64), to: (f64, f64)) {
    ctx.begin_path();
    ctx.move_to(from.0, from.1);
    ctx.line_to(to.0, to.1);
    ctx.stroke();
}

fn dot(ctx: &CanvasRenderingContext2d, x: f64, y: f64, r: f64) -> Result<(), JsValue> {
    ctx.begin_path();
    ctx.arc(x, y, r, 0.0, PI * 2.0)?;
    ctx.fill();
    Ok(())
}

fn draw_grid(ctx: &CanvasRenderingContext2d, plate: &Plate, colors: &Palette) {
    let Rect { x, y, w, h } = plate.plot;
    let (mid_x, mid_y) = plate.px(0.0, 0.0);
    for (tint, tx, ty) in [
        (&colors.tints[0], x, y),
        (&colors.tints[1], mid_x, y),
        (&colors.tints[2], x, mid_y),
        (&colors.tints[3], mid_x, mid_y),
    ] {
        ctx.set_fill_style_str(tint);
        ctx.fill_rect(tx, ty, w / 2.0, h / 2.0);
    }

    ctx.set_stroke_style_str(&colors.fg);
    ctx.set_line_width(1.0);
    for v in (-8..=8).step_by(2) {
        ctx.set_global_alpha(if v == 0 { 0.75 } else { 0.11 });
        let (gx, gy) = plate.px(f64::from(v), f64::from(v));
        line(ctx, (crisp(gx), y), (crisp(gx), y + h));
        line(ctx, (x, crisp(gy)), (x + w, crisp(gy)));
    }
    ctx.set_global_alpha(1.0);
}

/// The graduated border: alternating bars, each two units long.
fn draw_neatline(ctx: &CanvasRenderingContext2d, plate: &Plate, colors: &Palette) {
    let Rect { x, y, w, h } = plate.plot;
    let t = plate.neatline;
    ctx.set_fill_style_str(&colors.fg);
    for i in (0..10).step_by(2).map(f64::from) {
        let (bw, bh) = (w / 10.0, h / 10.0);
        ctx.fill_rect(x + i * bw, y - t, bw, t);
        ctx.fill_rect(x + (i + 1.0) * bw, y + h, bw, t);
        ctx.fill_rect(x - t, y + i * bh, t, bh);
        ctx.fill_rect(x + w, y + (i + 1.0) * bh, t, bh);
    }
    ctx.set_stroke_style_str(&colors.fg);
    ctx.set_line_width(1.0);
    for o in [0.0, t] {
        let (x0, y0) = (crisp(x - o), crisp(y - o));
        let (x1, y1) = (crisp(x + w + o), crisp(y + h + o));
        ctx.stroke_rect(x0, y0, x1 - x0, y1 - y0);
    }
}

fn draw_axis_text(
    ctx: &CanvasRenderingContext2d,
    plate: &Plate,
    colors: &Palette,
) -> Result<(), JsValue> {
    let Rect { x, y, w, h } = plate.plot;
    let size = plate.mono_size;
    let edge = plate.neatline + 5.0;
    let (cx, cy) = (x + w / 2.0, y + h / 2.0);

    ctx.set_fill_style_str(&colors.muted);
    ctx.set_font(&format!("400 {size}px {MONO}"));
    ctx.set_text_baseline("middle");
    for v in [-10, -5, 0, 5, 10] {
        let (tx, ty) = plate.px(f64::from(v), f64::from(v));
        ctx.set_text_align("center");
        ctx.fill_text(&v.to_string(), tx, y + h + edge + size / 2.0)?;
        ctx.set_text_align("right");
        ctx.fill_text(&v.to_string(), x - edge, ty)?;
    }

    ctx.set_fill_style_str(&colors.fg);
    ctx.set_font(&format!("500 {size}px {MONO}"));
    ctx.set_text_align("center");
    let below = y + h + edge + size * 2.3;
    ctx.fill_text(
        "HIGH DETERMINACY (Crisp Answers)",
        cx,
        y - edge - size * 0.5,
    )?;
    ctx.fill_text("LOW DETERMINACY (High Ambiguity)", cx, below)?;
    for (text, tx, angle) in [
        ("HIGH AXIOMS (Heavy Presuppositions)", size * 0.7, -PI / 2.0),
        (
            "LOW AXIOMS (Lean Foundation)",
            x + w + edge + size * 0.5,
            PI / 2.0,
        ),
    ] {
        ctx.save();
        ctx.translate(tx, cy)?;
        ctx.rotate(angle)?;
        ctx.fill_text(text, 0.0, 0.0)?;
        ctx.restore();
    }
    Ok(())
}

fn draw_results(
    ctx: &CanvasRenderingContext2d,
    plate: &Plate,
    colors: &Palette,
    data: &QuizData,
    results: &Results,
) -> Result<(), JsValue> {
    let Rect { x, y, w, h } = plate.plot;
    let closest = &results.closest().framework.name;
    let size = plate.label_size;
    let regular = format!("400 {size}px {SERIF}");
    let bold = format!("600 {size}px {SERIF}");

    // Measured in the heavier weight, so the closest match fits too.
    ctx.set_font(&bold);
    let measure = |text: &str| ctx.measure_text(text).map_or(0.0, |m| m.width());
    let placed = plate.place_labels(data, (results.x, results.y), measure);

    ctx.set_line_width(1.0);
    for (fw, (lines, p)) in data.frameworks.iter().zip(&placed) {
        let (px, py) = plate.px(fw.x, fw.y);
        let is_closest = fw.name == *closest;

        if p.leader {
            ctx.set_stroke_style_str(&colors.muted);
            line(ctx, (px, py), p.rect.nearest((px, py)));
        }
        ctx.set_fill_style_str(if is_closest {
            &colors.accent
        } else {
            &colors.fg
        });
        dot(ctx, px, py, if is_closest { 4.5 } else { 3.0 })?;

        // Lean the text toward its point.
        let (align, tx) = if p.rect.x >= px {
            ("left", p.rect.x)
        } else if p.rect.x + p.rect.w <= px {
            ("right", p.rect.x + p.rect.w)
        } else {
            ("center", p.rect.x + p.rect.w / 2.0)
        };
        ctx.set_text_align(align);
        ctx.set_font(if is_closest { &bold } else { &regular });
        ctx.set_fill_style_str(&colors.fg);
        for (i, text) in lines.iter().enumerate() {
            let ty = p.rect.y + (i as f64 + 0.5) * plate.line_height();
            ctx.fill_text(text, tx, ty)?;
        }
    }

    // The reader: a position fix, with pointers on the neatline.
    let (ux, uy) = plate.px(results.x, results.y);
    ctx.set_fill_style_str(&colors.accent);
    ctx.set_stroke_style_str(&colors.accent);
    ctx.set_line_width(2.0);
    ctx.begin_path();
    ctx.arc(ux, uy, 9.0, 0.0, PI * 2.0)?;
    ctx.stroke();
    dot(ctx, ux, uy, 3.0)?;
    let t = plate.neatline;
    for (a, b, c) in [
        (
            (ux, y + h),
            (ux - t, y + h + t * 1.6),
            (ux + t, y + h + t * 1.6),
        ),
        ((x, uy), (x - t * 1.6, uy - t), (x - t * 1.6, uy + t)),
    ] {
        ctx.begin_path();
        ctx.move_to(a.0, a.1);
        ctx.line_to(b.0, b.1);
        ctx.line_to(c.0, c.1);
        ctx.close_path();
        ctx.fill();
    }
    let caption = plate.you(results.x, results.y)[1];
    ctx.set_font(&format!("500 {}px {MONO}", plate.mono_size));
    ctx.set_text_align("center");
    ctx.fill_text(
        "YOU",
        caption.x + caption.w / 2.0,
        caption.y + caption.h / 2.0,
    )?;

    // Subtle footer watermark for exported PNG
    ctx.set_fill_style_str(&colors.muted);
    ctx.set_font(&format!("400 {}px {MONO}", plate.mono_size));
    ctx.set_text_align("right");
    let watermark = format!(
        "Closest: {closest} ({}, {})",
        to_fixed(results.x, 1),
        to_fixed(results.y, 1)
    );
    ctx.fill_text_with_max_width(&watermark, x + w, plate.h - plate.mono_size * 0.8, w)
}
