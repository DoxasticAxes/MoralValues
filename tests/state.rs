//! State transitions and save/restore.

use moral_values::{
    data::QUIZ,
    state::{AppState, Screen},
};

fn started(tier: u32) -> AppState {
    let mut s = AppState::default();
    s.start(&QUIZ, tier, || 0.3);
    s
}

fn round_trip(s: &AppState) -> Option<AppState> {
    AppState::from_json(&QUIZ, &s.to_json())
}

#[test]
fn every_step_of_every_quiz_length_restores_exactly() {
    for tier in [30, 50, 75, 100] {
        let mut s = started(tier);
        assert_ne!(s.question_ids, QUIZ.tier_ids(tier), "order is shuffled");
        for i in 0..tier as usize {
            assert_eq!((s.screen, s.index), (Screen::Quiz, i));
            assert_eq!(round_trip(&s).as_ref(), Some(&s));
            s.answer(i as i32 % 5 - 2);
        }
        assert_eq!(s.screen, Screen::Results);
        assert_eq!(s.answers.len(), tier as usize);
        assert_eq!(round_trip(&s).as_ref(), Some(&s));
    }
}

#[test]
fn back_keeps_answers_and_stops_at_first_question() {
    let mut s = started(30);
    s.answer(2);
    s.back();
    s.back();
    assert_eq!(s.index, 0);
    assert_eq!(s.answers[&s.question_ids[0]], 2);
    assert_eq!(round_trip(&s), Some(s));
}

#[test]
fn home_screen_with_a_paused_quiz_restores() {
    let mut s = started(50);
    s.answer(1);
    s.screen = Screen::Home;
    assert_eq!(round_trip(&s), Some(s));
}

#[test]
fn unusable_saves_are_rejected() {
    let good = started(30);
    let breakages: [fn(&mut AppState); 6] = [
        |s| s.index = 30,
        |s| s.tier = 50,
        |s| s.question_ids[0] = 999,
        |s| s.question_ids[0] = s.question_ids[1],
        |s| s.answers = [(1, 3)].into(),
        |s| s.screen = Screen::Results, // unanswered questions
    ];
    for (i, b) in breakages.iter().enumerate() {
        let mut bad = good.clone();
        b(&mut bad);
        assert_eq!(round_trip(&bad), None, "breakage {i}");
    }
    let json = good.to_json();
    let other_version = json.replace("\"schema_version\":2", "\"schema_version\":99");
    assert_ne!(json, other_version);
    assert_eq!(AppState::from_json(&QUIZ, &other_version), None);
    assert_eq!(AppState::from_json(&QUIZ, "not json"), None);
}

#[test]
fn progress_from_the_original_app_carries_over() {
    let mut s = started(30);
    s.answer(-1);
    let json = serde_json::json!({
        "tier": s.tier, "questionIds": s.question_ids, "index": s.index, "answers": s.answers,
    });
    assert_eq!(
        AppState::from_legacy_json(&QUIZ, &json.to_string()),
        Some(s)
    );
}
