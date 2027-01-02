//! The user interface. Markup mirrors the original `index.html` so `style.css`
//! applies unchanged.

use leptos::{ev, html, prelude::*};
use wasm_bindgen::{JsCast, JsValue};

use crate::{
    compass,
    data::QUIZ,
    scoring::{Results, signed_score},
    state::{AppState, Screen},
    storage,
};

const TIERS: [(u32, &str); 4] = [
    (30, "Quick (~3 min)"),
    (50, "Standard (~5 min)"),
    (75, "Detailed (~8 min)"),
    (100, "Full (~11 min)"),
];

/// Answer value, keyboard key, label.
const CHOICES: [(i32, &str, &str); 5] = [
    (2, "5", "Strongly Agree"),
    (1, "4", "Agree"),
    (0, "3", "Neutral / Unsure"),
    (-1, "2", "Disagree"),
    (-2, "1", "Strongly Disagree"),
];

/// Handle to the app state. All changes go through [`Store::commit`], so
/// nothing can change without being saved.
#[derive(Clone, Copy)]
struct Store(RwSignal<AppState>);

impl Store {
    fn commit(self, change: impl FnOnce(&mut AppState)) {
        self.0.update(change);
        self.0.with_untracked(storage::save);
    }

    fn clear(self) {
        self.commit(|s| *s = AppState::default());
    }

    fn with<T>(self, read: impl FnOnce(&AppState) -> T) -> T {
        self.0.with(read)
    }

    fn hidden_unless(self, screen: Screen) -> impl Fn() -> bool + Copy + Send + Sync + 'static {
        move || self.with(|s| s.screen != screen)
    }
}

#[component]
pub fn App() -> impl IntoView {
    let store = Store(RwSignal::new(storage::load()));

    let keydown = window_event_listener(ev::keydown, move |e| {
        if store.0.with_untracked(|s| s.screen != Screen::Quiz) {
            return;
        }
        let key = e.key();
        if let Some(&(value, ..)) = CHOICES.iter().find(|(_, k, _)| *k == key) {
            store.commit(|s| s.answer(value));
        } else if key == "Backspace" || key == "ArrowLeft" {
            store.commit(AppState::back);
        }
    });
    on_cleanup(move || keydown.remove());

    view! {
        <main class="container">
            <StartScreen store />
            <QuizScreen store />
            <ResultsScreen store />
        </main>
    }
}

#[component]
fn StartScreen(store: Store) -> impl IntoView {
    let resume_info = move || {
        store.with(|s| {
            format!(
                "{}-question quiz • {} of {} answered",
                s.tier,
                s.answers.len(),
                s.question_ids.len()
            )
        })
    };
    let tiers = TIERS.map(|(tier, label)| {
        view! {
            <button
                class="tier-btn"
                data-tier=tier
                on:click=move |_| store.commit(|s| s.start(&QUIZ, tier, js_sys::Math::random))
            >
                <span class="tier-num">{tier}</span>
                <span class="tier-label">{label}</span>
            </button>
        }
    });

    view! {
        <section id="start-screen" class="card" class:hidden=store.hidden_unless(Screen::Home)>
            <header class="hero">
                <span class="badge">"Moral Philosophy Compass"</span>
                <h1 id="quiz-title">{QUIZ.meta.title.as_str()}</h1>
                <p id="quiz-subtitle" class="subtitle">{QUIZ.meta.subtitle.as_str()}</p>
            </header>

            <div class="axes-grid">
                <div class="axis-box">
                    <h3>"Horizontal: Axiom Load"</h3>
                    <p>
                        <strong>"High Axioms (Left)"</strong>
                        " vs. "
                        <strong>"Low Axioms (Right)"</strong>
                        " — How many unproven or metaphysical starting premises are you willing to accept?"
                    </p>
                </div>
                <div class="axis-box">
                    <h3>"Vertical: Determinacy"</h3>
                    <p>
                        <strong>"High Determinacy (Top)"</strong>
                        " vs. "
                        <strong>"Low Determinacy (Bottom)"</strong>
                        " — How badly do you need crisp, definitive answers to messy edge cases?"
                    </p>
                </div>
            </div>

            <div
                id="resume-banner"
                class="resume-banner"
                class:hidden=move || store.with(|s| !s.has_run())
            >
                <div>
                    <strong>"Saved progress found"</strong>
                    <p id="resume-info">{resume_info}</p>
                </div>
                <div class="resume-actions">
                    <button
                        id="btn-resume"
                        class="btn btn-primary"
                        on:click=move |_| store.commit(|s| s.screen = Screen::Quiz)
                    >
                        "Resume"
                    </button>
                    <button id="btn-discard" class="btn btn-ghost" on:click=move |_| store.clear()>
                        "Discard"
                    </button>
                </div>
            </div>

            <div class="length-selector">
                <h2>"Choose Quiz Length"</h2>
                <div class="tier-grid">{tiers}</div>
            </div>
        </section>
    }
}

#[component]
fn QuizScreen(store: Store) -> impl IntoView {
    let counter =
        move || store.with(|s| format!("Question {} of {}", s.index + 1, s.question_ids.len()));
    let progress = move || {
        store.with(|s| {
            let total = s.question_ids.len().max(1);
            format!("{}%", s.index as f64 / total as f64 * 100.0)
        })
    };
    let statement = move || {
        store.with(|s| {
            s.current_question()
                .and_then(|id| QUIZ.question(id))
                .map(|q| q.text.as_str())
        })
    };
    let selected = move || store.with(|s| s.answers.get(&s.current_question()?).copied());
    let start_over = move |_| {
        let confirmed = window()
            .confirm_with_message("Start over? This clears your saved progress.")
            .unwrap_or(false);
        if confirmed {
            store.clear();
        }
    };
    let choices = CHOICES.map(|(value, key, label)| {
        view! {
            <button
                class="likert-btn"
                class:selected=move || selected() == Some(value)
                data-val=value
                on:click=move |_| store.commit(|s| s.answer(value))
            >
                <kbd>{key}</kbd>
                {format!(" {label}")}
            </button>
        }
    });

    view! {
        <section id="quiz-screen" class="card" class:hidden=store.hidden_unless(Screen::Quiz)>
            <div class="quiz-top">
                <span id="q-counter" class="q-counter">{counter}</span>
                <div class="resume-actions">
                    <button id="btn-restart" class="btn btn-ghost btn-sm" on:click=start_over>
                        "Start Over"
                    </button>
                    <button
                        id="btn-home"
                        class="btn btn-ghost btn-sm"
                        on:click=move |_| store.commit(|s| s.screen = Screen::Home)
                    >
                        "Save & Exit"
                    </button>
                </div>
            </div>
            <div class="progress-track">
                <div id="progress-fill" class="progress-fill" style:width=progress></div>
            </div>

            <div class="statement-wrap">
                <p id="q-text" class="statement">{statement}</p>
            </div>

            <div class="likert-stack" role="group" aria-label="Answer choices">{choices}</div>

            <div class="quiz-nav">
                <button
                    id="btn-back"
                    class="btn btn-ghost"
                    disabled=move || store.with(|s| s.index == 0)
                    on:click=move |_| store.commit(AppState::back)
                >
                    "← Previous"
                </button>
                <span class="hint">"Tip: Use keys 1–5 to answer"</span>
            </div>
        </section>
    }
}

#[component]
fn ResultsScreen(store: Store) -> impl IntoView {
    let canvas = NodeRef::<html::Canvas>::new();
    let results = Memo::new(move |_| {
        store.with(|s| {
            (s.screen == Screen::Results)
                .then(|| Results::compute(&QUIZ, &s.question_ids, &s.answers))
        })
    });
    let text = move |read: fn(&Results) -> String| move || results.with(|r| r.as_ref().map(read));

    Effect::new(move |_| {
        if let Some(canvas) = canvas.get() {
            results.with(|r| {
                if let Some(r) = r
                    && let Err(e) = compass::draw(&canvas, &QUIZ, r)
                {
                    leptos::logging::error!("could not draw compass: {e:?}");
                }
            });
        }
    });

    let matches = move || {
        results.with(|r| {
            r.iter()
                .flat_map(|r| r.ranked.iter().take(3).enumerate())
                .map(|(i, m)| {
                    view! {
                        <div class="match-card">
                            <div class="match-top">
                                <span class="match-name">
                                    {format!("{}. {}", i + 1, m.framework.name)}
                                </span>
                                <span class="match-pct">{format!("{}% match", m.pct)}</span>
                            </div>
                            <p class="match-desc">{m.framework.desc.clone()}</p>
                        </div>
                    }
                })
                .collect_view()
        })
    };
    let download = move |_| {
        if let Some(canvas) = canvas.get_untracked()
            && let Err(e) = download_png(&canvas)
        {
            leptos::logging::error!("could not export PNG: {e:?}");
        }
    };

    view! {
        <section id="results-screen" class="card" class:hidden=store.hidden_unless(Screen::Results)>
            <header class="results-header">
                <span class="badge">"Your Placement"</span>
                <h2 id="res-quadrant">{text(Results::quadrant)}</h2>
                <p id="res-closest-line" class="subtitle">{text(Results::closest_line)}</p>
            </header>

            <div class="scores-row">
                <div class="score-pill">
                    <span class="score-label">"Axiom Load (X)"</span>
                    <strong id="score-x">{text(|r| signed_score(r.x))}</strong>
                    <small id="score-x-label">{text(|r| r.x_label().into())}</small>
                </div>
                <div class="score-pill">
                    <span class="score-label">"Determinacy (Y)"</span>
                    <strong id="score-y">{text(|r| signed_score(r.y))}</strong>
                    <small id="score-y-label">{text(|r| r.y_label().into())}</small>
                </div>
            </div>

            <div class="canvas-wrap">
                <canvas id="compass-canvas" width="900" height="900" node_ref=canvas></canvas>
            </div>

            <div class="matches-section">
                <h3>"Closest Frameworks"</h3>
                <div id="matches-list" class="matches-list">{matches}</div>
            </div>

            <div class="results-actions">
                <button id="btn-download" class="btn btn-primary" on:click=download>
                    "Download Result Card (PNG)"
                </button>
                <button id="btn-retake" class="btn btn-ghost" on:click=move |_| store.clear()>
                    "Take Again"
                </button>
            </div>
        </section>
    }
}

fn download_png(canvas: &web_sys::HtmlCanvasElement) -> Result<(), JsValue> {
    let link: web_sys::HtmlAnchorElement = document().create_element("a")?.dyn_into()?;
    link.set_download("axiom-determinacy-result.png");
    link.set_href(&canvas.to_data_url_with_type("image/png")?);
    link.click();
    Ok(())
}
