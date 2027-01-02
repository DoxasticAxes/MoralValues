//! localStorage persistence. Failures (private mode, quota) are ignored, as in
//! the original: the quiz still works, it just isn't saved.

use crate::{data::QUIZ, state::AppState};

const KEY: &str = "axiom_determinacy_quiz_state";
/// Key used by the original JavaScript app.
const LEGACY_KEY: &str = "axiom_determinacy_quiz_v1";

fn local_storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

pub fn save(state: &AppState) {
    let Some(storage) = local_storage() else {
        return;
    };
    let _ = if state.has_run() {
        storage.set_item(KEY, &state.to_json())
    } else {
        storage.remove_item(KEY)
    };
}

/// The state to open the app in.
pub fn load() -> AppState {
    let Some(storage) = local_storage() else {
        return AppState::default();
    };
    let get = |key| storage.get_item(key).ok().flatten();

    if let Some(state) = get(KEY).and_then(|json| AppState::from_json(&QUIZ, &json)) {
        return state;
    }
    // One-time carry-over of a quiz left unfinished in the original app.
    let migrated = get(LEGACY_KEY).and_then(|json| AppState::from_legacy_json(&QUIZ, &json));
    let _ = storage.remove_item(LEGACY_KEY);
    let state = migrated.unwrap_or_default();
    save(&state);
    state
}
