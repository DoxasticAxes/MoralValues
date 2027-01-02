//! Quiz content, embedded verbatim from `legacy/data.js`.

use std::sync::LazyLock;

use serde::Deserialize;

pub const QUIZ_DATA_JSON: &str = include_str!("../data/quiz_data.json");

/// To customize axes, frameworks, or questions, edit `legacy/data.js` and run
/// `node tools/generate-fixtures.mjs`, which regenerates the JSON and fixtures.
pub static QUIZ: LazyLock<QuizData> = LazyLock::new(|| {
    serde_json::from_str(QUIZ_DATA_JSON).expect("data/quiz_data.json is valid (covered by tests)")
});

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QuizData {
    pub meta: Meta,
    pub frameworks: Vec<Framework>,
    pub questions: Vec<Question>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Meta {
    pub title: String,
    pub subtitle: String,
    pub version: String,
    pub x_axis: XAxis,
    pub y_axis: YAxis,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct XAxis {
    pub name: String,
    pub left: String,
    pub right: String,
    pub left_desc: String,
    pub right_desc: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct YAxis {
    pub name: String,
    pub bottom: String,
    pub top: String,
    pub bottom_desc: String,
    pub top_desc: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Framework {
    pub name: String,
    pub x: f64,
    pub y: f64,
    pub quadrant: String,
    pub desc: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Axis {
    Axiom,
    Determinacy,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Question {
    pub id: u32,
    /// Shortest quiz length that includes this question.
    pub tier: u32,
    pub axis: Axis,
    /// +1 or -1: which way agreement moves the score.
    pub dir: i32,
    pub text: String,
}

impl QuizData {
    pub fn question(&self, id: u32) -> Option<&Question> {
        self.questions.iter().find(|q| q.id == id)
    }

    /// IDs of every question in a quiz of the given length, in data order.
    pub fn tier_ids(&self, tier: u32) -> Vec<u32> {
        self.questions
            .iter()
            .filter(|q| q.tier <= tier)
            .map(|q| q.id)
            .collect()
    }
}
