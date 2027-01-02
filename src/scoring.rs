//! Port of the scoring half of `legacy/app.js`, including the JavaScript
//! number semantics it relies on.

use std::collections::BTreeMap;

use crate::data::{Axis, Framework, QuizData};

pub type Answers = BTreeMap<u32, i32>;

#[derive(Debug, Clone, PartialEq)]
pub struct RankedFramework {
    pub framework: Framework,
    pub dist: f64,
    pub pct: i32,
}

/// Everything the results screen displays.
#[derive(Debug, Clone, PartialEq)]
pub struct Results {
    pub x: f64,
    pub y: f64,
    pub ranked: Vec<RankedFramework>,
}

impl Results {
    pub fn compute(data: &QuizData, question_ids: &[u32], answers: &Answers) -> Self {
        let (x, y) = compute_scores(data, question_ids, answers);
        Self {
            x,
            y,
            ranked: rank_frameworks(data, x, y),
        }
    }

    pub fn closest(&self) -> &RankedFramework {
        &self.ranked[0]
    }

    pub fn closest_line(&self) -> String {
        let c = self.closest();
        format!(
            "Closest match: {} ({}% similarity)",
            c.framework.name, c.pct
        )
    }

    pub fn quadrant(&self) -> String {
        let ax = if self.x >= 0.0 {
            "Low Axioms"
        } else {
            "High Axioms"
        };
        let dt = if self.y >= 0.0 {
            "High Determinacy"
        } else {
            "Low Determinacy"
        };
        format!("{ax}, {dt}")
    }

    pub fn x_label(&self) -> &'static str {
        if self.x >= 0.0 {
            "Leans Low Axioms"
        } else {
            "Leans High Axioms"
        }
    }

    pub fn y_label(&self) -> &'static str {
        if self.y >= 0.0 {
            "Leans High Determinacy"
        } else {
            "Leans Low Determinacy"
        }
    }
}

pub fn compute_scores(data: &QuizData, question_ids: &[u32], answers: &Answers) -> (f64, f64) {
    let (mut ax_sum, mut ax_max, mut dt_sum, mut dt_max) = (0, 0, 0, 0);
    for q in question_ids.iter().filter_map(|&id| data.question(id)) {
        let points = answers.get(&q.id).copied().unwrap_or(0) * q.dir;
        match q.axis {
            Axis::Axiom => {
                ax_sum += points;
                ax_max += 2;
            }
            Axis::Determinacy => {
                dt_sum += points;
                dt_max += 2;
            }
        }
    }
    (coordinate(ax_sum, ax_max), coordinate(dt_sum, dt_max))
}

/// `+((sum / max) * 10).toFixed(2)`, or 0 for an axis with no questions.
pub fn coordinate(sum: i32, max: i32) -> f64 {
    if max == 0 {
        return 0.0;
    }
    to_fixed(f64::from(sum) / f64::from(max) * 10.0, 2)
        .parse()
        .expect("to_fixed yields a number")
}

pub fn rank_frameworks(data: &QuizData, x: f64, y: f64) -> Vec<RankedFramework> {
    let max_dist = js_hypot(20.0, 20.0);
    let mut ranked: Vec<_> = data
        .frameworks
        .iter()
        .map(|fw| {
            let dist = js_hypot(fw.x - x, fw.y - y);
            // Math.round rounds halves up, unlike f64::round.
            let pct = ((1.0 - dist / max_dist) * 100.0 + 0.5).floor().max(0.0) as i32;
            RankedFramework {
                framework: fw.clone(),
                dist,
                pct,
            }
        })
        .collect();
    // Stable, like Array.prototype.sort: ties keep data order.
    ranked.sort_by(|a, b| a.dist.total_cmp(&b.dist));
    ranked
}

/// A score as shown in the pills: one decimal, explicit plus sign.
pub fn signed_score(v: f64) -> String {
    let sign = if v > 0.0 { "+" } else { "" };
    format!("{sign}{}", to_fixed(v, 1))
}

/// `Number.prototype.toFixed`. Exact ties round away from zero
/// (`0.25.toFixed(1) === "0.3"`), whereas `format!` rounds them to even.
pub fn to_fixed(v: f64, digits: usize) -> String {
    let mut out = format!("{v:.digits$}");
    // `v` is halfway between two candidates exactly when its full decimal
    // expansion (at most 1074 places for an f64) is a lone 5 past `digits`.
    let exact = format!("{v:.1074}");
    let point = exact.find('.').expect("has decimals");
    let rest = exact[point + 1 + digits..].trim_end_matches('0');
    if rest == "5" {
        // Nudging away from zero breaks the tie in the right direction.
        let away = if v < 0.0 { v.next_down() } else { v.next_up() };
        out = format!("{away:.digits$}");
    }
    // JS never prints a sign for negative zero itself.
    if v == 0.0 {
        out.trim_start_matches('-').to_owned()
    } else {
        out
    }
}

/// `Math.hypot` as V8 computes it (scaled, Kahan-compensated), so distances
/// and therefore ranking ties are bit-identical to the original.
fn js_hypot(a: f64, b: f64) -> f64 {
    let max = a.abs().max(b.abs());
    if max == 0.0 {
        return 0.0;
    }
    let (mut sum, mut compensation) = (0.0, 0.0);
    for v in [a, b] {
        let n = v.abs() / max;
        let summand = n * n - compensation;
        let preliminary = sum + summand;
        compensation = (preliminary - sum) - summand;
        sum = preliminary;
    }
    f64::sqrt(sum) * max
}
