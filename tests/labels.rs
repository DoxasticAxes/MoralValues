//! Chart labels must never overlap, wherever the reader lands.

use std::collections::HashMap;

use moral_values::{
    compass::Plate,
    data::QUIZ,
    labels::{DOT_CLEARANCE, Rect, wrappings},
};

/// Worst overlaps for every whole-number position on a plate of this size.
fn problems(w: f64, h: f64) -> Vec<String> {
    let plate = Plate::new(w, h);
    // Advance widths of Newsreader Semibold at 12px, in ems.
    let widths: HashMap<char, f64> =
        serde_json::from_str(include_str!("fixtures/newsreader_600_widths.json")).unwrap();
    let measure = |s: &str| s.chars().map(|c| widths[&c]).sum::<f64>() * plate.label_size;
    let mut out = Vec::new();
    for ux in -10..=10 {
        for uy in -10..=10 {
            let user = (f64::from(ux), f64::from(uy));
            let placed = plate.place_labels(&QUIZ, user, measure);
            assert_eq!(placed.len(), QUIZ.frameworks.len());
            let dots: Vec<Rect> = QUIZ
                .frameworks
                .iter()
                .map(|f| {
                    let (x, y) = plate.px(f.x, f.y);
                    Rect::centered(x, y, DOT_CLEARANCE * 2.0, DOT_CLEARANCE * 2.0)
                })
                .collect();
            for (i, (lines, p)) in placed.iter().enumerate() {
                let name = lines.join(" ");
                assert_eq!(name, QUIZ.frameworks[i].name);
                let mut report = |what: &str| out.push(format!("{w}x{h} {user:?} {name}: {what}"));
                if !plate.plot.contains(&p.rect) {
                    report("outside the frame");
                }
                if plate
                    .you(user.0, user.1)
                    .iter()
                    .any(|r| r.overlap(&p.rect) > 0.0)
                {
                    report("under the reader's marker");
                }
                if dots
                    .iter()
                    .enumerate()
                    .any(|(j, d)| j != i && d.overlap(&p.rect) > 0.0)
                {
                    report("over another point");
                }
                let at = plate.px(QUIZ.frameworks[i].x, QUIZ.frameworks[i].y);
                let end = p.rect.nearest(at);
                if p.leader
                    && placed
                        .iter()
                        .enumerate()
                        .any(|(j, (_, q))| j != i && q.rect.touches_segment(at, end))
                {
                    report("line runs through another label");
                }
                if p.leader
                    && dots
                        .iter()
                        .enumerate()
                        .any(|(j, d)| j != i && d.touches_segment(at, end))
                {
                    report("line runs through another point");
                }
                for (other, q) in &placed[i + 1..] {
                    if p.rect.overlap(&q.rect) > 0.0 {
                        report(&format!("overlaps {}", other.join(" ")));
                    }
                }
            }
        }
    }
    out
}

fn assert_clear(w: f64, h: f64) {
    let found = problems(w, h);
    assert!(found.is_empty(), "{} problems: {found:#?}", found.len());
}

#[test]
fn no_overlaps_on_a_320px_phone() {
    assert_clear(288.0, 518.0);
}

#[test]
fn no_overlaps_on_a_390px_phone() {
    assert_clear(358.0, 477.0);
}

#[test]
fn no_overlaps_at_sizes_in_between() {
    assert_clear(328.0, 437.0);
    assert_clear(398.0, 531.0);
    assert_clear(559.0, 745.0);
    assert_clear(560.0, 560.0);
    assert_clear(620.0, 620.0);
    assert_clear(1019.0, 1019.0);
}

#[test]
fn no_overlaps_on_desktop() {
    assert_clear(736.0, 736.0);
}

#[test]
fn no_overlaps_in_the_exported_png() {
    assert_clear(900.0, 900.0);
}

#[test]
fn wrapping_keeps_every_word() {
    for fw in &QUIZ.frameworks {
        for lines in wrappings(&fw.name) {
            assert_eq!(lines.join(" "), fw.name);
        }
    }
}
