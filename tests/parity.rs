//! Checks the Rust port against the original JavaScript: content against
//! `legacy/data.js`, behaviour against outputs recorded from `legacy/app.js`
//! by `tools/generate-fixtures.mjs`.

use std::collections::HashSet;

use moral_values::{
    data::{QUIZ, QUIZ_DATA_JSON},
    scoring::{Answers, Results, coordinate, signed_score, to_fixed},
    state::shuffle,
};
use serde::Deserialize;

const DATA_JS: &str = include_str!("../legacy/data.js");

#[derive(Deserialize)]
struct Fixtures {
    cases: Vec<Case>,
    /// (sum, max, coordinate, coordinate.toFixed(1))
    coordinates: Vec<(i32, i32, f64, String)>,
    shuffle: Shuffle,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Case {
    tier: u32,
    question_ids: Vec<u32>,
    answers: Answers,
    x: f64,
    y: f64,
    quadrant: String,
    closest_line: String,
    score_x: String,
    score_y: String,
    score_x_label: String,
    score_y_label: String,
    ranked: Vec<Ranked>,
}

#[derive(Debug, PartialEq, Deserialize)]
struct Ranked {
    name: String,
    dist: f64,
    pct: i32,
}

#[derive(Deserialize)]
struct Shuffle {
    draws: Vec<f64>,
    result: Vec<u32>,
}

fn fixtures() -> Fixtures {
    serde_json::from_str(include_str!("fixtures/js_parity.json")).unwrap()
}

#[test]
fn content_is_byte_identical_to_data_js() {
    let start = DATA_JS.find('{').unwrap();
    let end = DATA_JS.rfind('}').unwrap();
    assert_eq!(QUIZ_DATA_JSON.trim_end(), &DATA_JS[start..=end]);
}

#[test]
fn content_has_every_question_and_framework() {
    assert_eq!(QUIZ.frameworks.len(), 17);
    for tier in [30, 50, 75, 100] {
        assert_eq!(QUIZ.tier_ids(tier).len(), tier as usize);
    }
    let ids: HashSet<_> = QUIZ.questions.iter().map(|q| q.id).collect();
    assert_eq!(ids.len(), QUIZ.questions.len());
}

#[test]
fn results_match_javascript() {
    let fixtures = fixtures();
    assert!(fixtures.cases.len() >= 100);
    for (i, c) in fixtures.cases.iter().enumerate() {
        let r = Results::compute(&QUIZ, &c.question_ids, &c.answers);
        let ctx = format!("case {i}, tier {}", c.tier);
        assert_eq!((r.x, r.y), (c.x, c.y), "{ctx}");
        assert_eq!(r.quadrant(), c.quadrant, "{ctx}");
        assert_eq!(r.closest_line(), c.closest_line, "{ctx}");
        assert_eq!(signed_score(r.x), c.score_x, "{ctx}");
        assert_eq!(signed_score(r.y), c.score_y, "{ctx}");
        assert_eq!(r.x_label(), c.score_x_label, "{ctx}");
        assert_eq!(r.y_label(), c.score_y_label, "{ctx}");
        // Full ranking, with bit-exact distances.
        let ranked: Vec<_> = r
            .ranked
            .into_iter()
            .map(|m| Ranked {
                name: m.framework.name,
                dist: m.dist,
                pct: m.pct,
            })
            .collect();
        assert_eq!(ranked, c.ranked, "{ctx}");
    }
}

#[test]
fn every_reachable_coordinate_matches_javascript() {
    for (sum, max, value, shown) in fixtures().coordinates {
        assert_eq!(coordinate(sum, max), value, "{sum}/{max}");
        assert_eq!(to_fixed(value, 1), shown, "{sum}/{max}");
    }
}

#[test]
fn to_fixed_rounds_like_javascript() {
    for (v, digits, expected) in [
        (0.25, 1, "0.3"),
        (-0.25, 1, "-0.3"),
        (0.125, 2, "0.13"),
        (1.005, 2, "1.00"),
        (-0.04, 1, "-0.0"),
        (-0.0, 1, "0.0"),
        (2.5, 0, "3"),
    ] {
        assert_eq!(to_fixed(v, digits), expected, "{v}");
    }
}

#[test]
fn shuffle_matches_javascript() {
    let Shuffle { draws, result } = fixtures().shuffle;
    let mut ids: Vec<u32> = QUIZ.questions.iter().map(|q| q.id).collect();
    let mut draws = draws.into_iter();
    shuffle(&mut ids, || draws.next().unwrap());
    assert_eq!(ids, result);
    assert!(draws.next().is_none());
}
