//! Draws the result compass; a line-for-line port of `drawCompass`.

use std::f64::consts::PI;

use wasm_bindgen::{JsCast, JsValue};
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

use crate::{
    data::QuizData,
    scoring::{Results, to_fixed},
};

pub fn draw(canvas: &HtmlCanvasElement, data: &QuizData, results: &Results) -> Result<(), JsValue> {
    let Some(ctx) = canvas.get_context("2d")? else {
        return Ok(());
    };
    let ctx: CanvasRenderingContext2d = ctx.dyn_into()?;
    let w = f64::from(canvas.width());
    let h = f64::from(canvas.height());
    let pad = 74.0;
    let plot_w = w - pad * 2.0;
    let plot_h = h - pad * 2.0;

    let to_px_x = |val: f64| pad + ((val + 10.0) / 20.0) * plot_w;
    let to_px_y = |val: f64| pad + ((10.0 - val) / 20.0) * plot_h;

    // Background
    ctx.set_fill_style_str("#0b1120");
    ctx.fill_rect(0.0, 0.0, w, h);

    // Quadrant tints
    let mid_x = to_px_x(0.0);
    let mid_y = to_px_y(0.0);
    for (color, x, y) in [
        ("rgba(244, 63, 94, 0.08)", pad, pad),     // Top-Left
        ("rgba(56, 189, 248, 0.08)", mid_x, pad),  // Top-Right
        ("rgba(168, 85, 247, 0.08)", pad, mid_y),  // Bottom-Left
        ("rgba(34, 197, 94, 0.08)", mid_x, mid_y), // Bottom-Right
    ] {
        ctx.set_fill_style_str(color);
        ctx.fill_rect(x, y, plot_w / 2.0, plot_h / 2.0);
    }

    // Grid lines
    ctx.set_stroke_style_str("rgba(148, 163, 184, 0.14)");
    ctx.set_line_width(1.0);
    for v in (-10..=10).step_by(2).map(f64::from) {
        ctx.begin_path();
        ctx.move_to(to_px_x(v), pad);
        ctx.line_to(to_px_x(v), pad + plot_h);
        ctx.stroke();

        ctx.begin_path();
        ctx.move_to(pad, to_px_y(v));
        ctx.line_to(pad + plot_w, to_px_y(v));
        ctx.stroke();
    }

    // Center axes
    ctx.set_stroke_style_str("rgba(241, 245, 249, 0.45)");
    ctx.set_line_width(2.0);
    ctx.begin_path();
    ctx.move_to(mid_x, pad);
    ctx.line_to(mid_x, pad + plot_h);
    ctx.move_to(pad, mid_y);
    ctx.line_to(pad + plot_w, mid_y);
    ctx.stroke();

    // Outer border
    ctx.set_stroke_style_str("rgba(148, 163, 184, 0.35)");
    ctx.stroke_rect(pad, pad, plot_w, plot_h);

    // Axis titles
    ctx.set_fill_style_str("#e2e8f0");
    ctx.set_font("bold 18px -apple-system, BlinkMacSystemFont, sans-serif");
    ctx.set_text_align("center");
    ctx.fill_text("HIGH DETERMINACY (Crisp Answers)", w / 2.0, 38.0)?;
    ctx.fill_text("LOW DETERMINACY (High Ambiguity)", w / 2.0, h - 24.0)?;

    ctx.save();
    ctx.translate(32.0, h / 2.0)?;
    ctx.rotate(-PI / 2.0)?;
    ctx.fill_text("HIGH AXIOMS (Heavy Presuppositions)", 0.0, 0.0)?;
    ctx.restore();

    ctx.save();
    ctx.translate(w - 26.0, h / 2.0)?;
    ctx.rotate(PI / 2.0)?;
    ctx.fill_text("LOW AXIOMS (Lean Foundation)", 0.0, 0.0)?;
    ctx.restore();

    // Plot frameworks
    ctx.set_font("12px -apple-system, BlinkMacSystemFont, sans-serif");
    for fw in &data.frameworks {
        let px = to_px_x(fw.x);
        let py = to_px_y(fw.y);

        ctx.set_fill_style_str("#94a3b8");
        ctx.begin_path();
        ctx.arc(px, py, 5.0, 0.0, PI * 2.0)?;
        ctx.fill();

        ctx.set_fill_style_str("rgba(226, 232, 240, 0.82)");
        let (align, offset_x) = if fw.x > 6.5 {
            ("right", -8.0)
        } else if fw.x < -6.5 {
            ("left", 8.0)
        } else {
            ("center", 0.0)
        };
        ctx.set_text_align(align);
        ctx.fill_text(&fw.name, px + offset_x, py - 9.0)?;
    }

    // Plot user marker
    let ux = to_px_x(results.x);
    let uy = to_px_y(results.y);

    ctx.set_fill_style_str("rgba(56, 189, 248, 0.25)");
    ctx.begin_path();
    ctx.arc(ux, uy, 22.0, 0.0, PI * 2.0)?;
    ctx.fill();

    ctx.set_fill_style_str("#38bdf8");
    ctx.set_stroke_style_str("#ffffff");
    ctx.set_line_width(3.0);
    ctx.begin_path();
    ctx.arc(ux, uy, 9.0, 0.0, PI * 2.0)?;
    ctx.fill();
    ctx.stroke();

    ctx.set_fill_style_str("#ffffff");
    ctx.set_font("bold 14px -apple-system, BlinkMacSystemFont, sans-serif");
    ctx.set_text_align("center");
    ctx.fill_text("YOU", ux, uy + 26.0)?;

    // Subtle footer watermark for exported PNG
    ctx.set_fill_style_str("rgba(148, 163, 184, 0.65)");
    ctx.set_font("12px -apple-system, BlinkMacSystemFont, sans-serif");
    ctx.set_text_align("right");
    let watermark = format!(
        "Closest: {} ({}, {})",
        results.closest().framework.name,
        to_fixed(results.x, 1),
        to_fixed(results.y, 1)
    );
    ctx.fill_text(&watermark, w - pad, h - 52.0)
}
