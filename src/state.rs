//! Application state, its transitions, and its persisted form.

use serde::{Deserialize, Serialize};

use crate::{data::QuizData, scoring::Answers};

/// Bump when the persisted shape changes; other versions are not restored.
pub const SCHEMA_VERSION: u32 = 2;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Screen {
    #[default]
    Home,
    Quiz,
    Results,
}

/// The whole app. `question_ids` is empty when there is no active run.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppState {
    pub screen: Screen,
    pub tier: u32,
    /// The run's questions in their shuffled order.
    pub question_ids: Vec<u32>,
    pub index: usize,
    pub answers: Answers,
}

#[derive(Serialize)]
struct SavedRef<'a> {
    schema_version: u32,
    #[serde(flatten)]
    state: &'a AppState,
}

#[derive(Deserialize)]
struct Version {
    schema_version: u32,
}

/// What the original JavaScript app stored (always an unfinished quiz).
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LegacyState {
    tier: u32,
    question_ids: Vec<u32>,
    index: usize,
    answers: Answers,
}

impl AppState {
    pub fn has_run(&self) -> bool {
        !self.question_ids.is_empty()
    }

    pub fn current_question(&self) -> Option<u32> {
        self.question_ids.get(self.index).copied()
    }

    /// `random` must behave like `Math.random`.
    pub fn start(&mut self, data: &QuizData, tier: u32, random: impl FnMut() -> f64) {
        let mut question_ids = data.tier_ids(tier);
        shuffle(&mut question_ids, random);
        *self = Self {
            screen: Screen::Quiz,
            tier,
            question_ids,
            index: 0,
            answers: Answers::new(),
        };
    }

    /// Records an answer and advances, finishing the quiz after the last one.
    pub fn answer(&mut self, value: i32) {
        let Some(id) = self.current_question() else {
            return;
        };
        self.answers.insert(id, value);
        if self.index + 1 < self.question_ids.len() {
            self.index += 1;
        } else {
            self.screen = Screen::Results;
        }
    }

    pub fn back(&mut self) {
        self.index = self.index.saturating_sub(1);
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string(&SavedRef {
            schema_version: SCHEMA_VERSION,
            state: self,
        })
        .expect("state serializes")
    }

    /// Parses saved state, rejecting anything the app could not display.
    pub fn from_json(data: &QuizData, json: &str) -> Option<Self> {
        let version: Version = serde_json::from_str(json).ok()?;
        if version.schema_version != SCHEMA_VERSION {
            return None;
        }
        let state: Self = serde_json::from_str(json).ok()?;
        state.is_valid(data).then_some(state)
    }

    pub fn from_legacy_json(data: &QuizData, json: &str) -> Option<Self> {
        let old: LegacyState = serde_json::from_str(json).ok()?;
        let state = Self {
            screen: Screen::Quiz,
            tier: old.tier,
            question_ids: old.question_ids,
            index: old.index,
            answers: old.answers,
        };
        state.is_valid(data).then_some(state)
    }

    fn is_valid(&self, data: &QuizData) -> bool {
        if !self.has_run() {
            return *self == Self::default();
        }
        let sorted = |mut ids: Vec<u32>| {
            ids.sort_unstable();
            ids
        };
        sorted(self.question_ids.clone()) == sorted(data.tier_ids(self.tier))
            && self.index < self.question_ids.len()
            && self
                .answers
                .iter()
                .all(|(id, v)| self.question_ids.contains(id) && (-2..=2).contains(v))
            && (self.screen != Screen::Results || self.answers.len() == self.question_ids.len())
    }
}

/// Fisher-Yates, drawing in the same order as the original.
pub fn shuffle(ids: &mut [u32], mut random: impl FnMut() -> f64) {
    for i in (1..ids.len()).rev() {
        let j = (random() * (i + 1) as f64).floor() as usize;
        ids.swap(i, j);
    }
}
