# DESIGN.md - Axiom & Determinacy Compass

## Context

- Artifact type: self-administered questionnaire that ends in a plotted result (long-tail: survey + data plate)
- Positioning: academic, technical
- Audience: people curious about moral philosophy, mostly on phones | Primary action: finish a quiz and read the plot
- Adjectives: exact, unhurried, literate, impartial
- Visual translations:
  - exact -> graduated scales, pixel-aligned hairlines, monospace figures
  - unhurried -> one statement at a time at reading size, with space held around it
  - literate -> an editorial serif for everything meant to be read and weighed
  - impartial -> no quadrant is coloured as good or bad; the accent marks the reader, never a position
- Essence: survey, chart, sheet
- Mode: light only | Density: airy (quiz), balanced (results)
- Constraints: quiz wording, scoring and persistence are frozen; Leptos + plain CSS

## Aesthetic

Candidates considered:

1. Survey chart: graduated border, marginal notes, position fix. The product is literally a map with a reader on it.
2. Critical edition: numbered lines and an apparatus. Suits the reading, says nothing about the plot.
3. Examination paper: ruled answer rows. Implies right answers, which is wrong here.

- Direction: **survey chart**, after printed admiralty and ordnance sheets.
- Category default refused: centered card, pill buttons, hero with three boxes.
- Signature move: **the graduated neatline**. The alternating black and white scale border of a printed chart is the only ornament, and it always measures something: it frames the plot, tracks quiz progress, and draws each quiz length to scale.
- Accent rule: chart magenta (the overprint colour on nautical charts) means **"you"** and nothing else: your position, your progress, your selected answer, your coordinates, your closest match.

## Typography

| Role | Family | Use |
| --- | --- | --- |
| Display | Newsreader (variable, optical size) | headings, statements, framework names |
| Body / UI | Libre Franklin (variable) | controls, labels, prose |
| Mono | IBM Plex Mono 400/500 | coordinates, percentages, counter, axis labels |

All SIL OFL, self-hosted in `fonts/`. No third-party requests.

Scale: 1.25 (major third), base 16px.

| Token | Size | Line height | Use |
| --- | --- | --- | --- |
| `--t-6` | 48.8px | 1.05 | page title, desktop |
| `--t-5` | 39px | 1.18 | statement, desktop; page title, mobile |
| `--t-4` | 31.25px | 1.2 | coordinates |
| `--t-3` | 25px | 1.3 | statement, mobile |
| `--t-2` | 20px | 1.35 | section heads, framework names |
| `--t-1` | 16px | 1.55 | body |
| `--t-0` | 14px | 1.5 | controls, captions (floor for interactive text) |

Chart names are 11 to 15px and axis figures 9.5 to 12px, set by plate size.

## Color

One accent, one ink, and two map hues. Hue encodes axiom load (buff = high, blue = low); strength encodes determinacy (stronger = high, paler = low).

| Token | OKLCH | Role |
| --- | --- | --- |
| `--bg` | 0.985 0.003 220 | sheet (cool, deliberately not cream) |
| `--surface` | 0.955 0.006 220 | hover, resume notice |
| `--fg` | 0.24 0.02 230 | ink, primary buttons, neatline, focus ring |
| `--muted` | 0.46 0.015 230 | secondary text |
| `--border` | 0.84 0.008 220 | hairlines |
| `--control` | 0.62 0.012 225 | key-cap outlines (3:1 or better) |
| `--accent` | 0.50 0.19 355 | "you" |
| `--accent-wash` | 0.95 0.025 355 | selected answer row |
| `--tint-high-high` | 0.915 0.045 85 | high axioms, high determinacy |
| `--tint-high-low` | 0.960 0.022 85 | high axioms, low determinacy |
| `--tint-low-high` | 0.905 0.038 225 | low axioms, high determinacy |
| `--tint-low-low` | 0.955 0.018 225 | low axioms, low determinacy |

The UI has no success, warning or error states, so no such colours are defined.

## Dark mode

Follows the system setting (`prefers-color-scheme`). Same hues, same chroma family, lightness inverted; the map tints are dark, low-chroma versions of the light ones. The chart redraws when the setting changes.

| Token | Dark OKLCH |
| --- | --- |
| bg | 0.20 0.010 220 |
| surface | 0.255 0.012 220 |
| fg | 0.95 0.008 230 |
| muted | 0.76 0.014 230 |
| border | 0.38 0.010 220 |
| accent | 0.74 0.160 355 |
| accent-wash | 0.32 0.070 355 |
| tints | 0.33 / 0.28 (axiom high), 0.32 / 0.27 (axiom low), by determinacy |

## Spacing, radius, shadow

- Base 4px: 4, 8, 12, 16, 24, 40, 64, 96. Tight inside a group, 40 or more between groups.
- Radius: 0. Circles are reserved for plotted points.
- Shadow: none. Separation comes from hairlines only.

## Layout

- Sheet: 1160px of content maximum, 16px gutters on phones, 40px on desktop.
- Home: title and lengths on the left; on the right, the empty plate with each axis description set along the axis it describes.
- Quiz: progress scale across the top, a margin column for the counter and controls, statement and answers in the reading column.
- Results: the plate takes the main column; coordinates and matches are marginalia.
- Single column below 960px (results: below 1100px, so the plate never gets cramped). Statement height is reserved so the answer rows do not jump between questions.

## Components and states

- Answer row: full width, 56px or taller. Hover: surface. Active: wash. Selected: wash with a magenta inset edge. Keys 1 to 5 answer top to bottom; no key labels are shown, and a hint appears on question 1 only. Focus: ink ring.
- Buttons: primary is filled ink, secondary is outlined, and in-quiz controls are underlined text. All are 44px tall or more.
- Focus ring: 2px paper gap plus 2px ink, by `box-shadow`, with a transparent outline for forced-colors mode.
- Hover styles apply only where the device hovers, so a tapped row does not look selected on the next question.

## Chart

- Drawn at the displayed size and device pixel ratio, and redrawn on resize, so lettering is never scaled down.
- Labels are placed by a solver (`src/labels.rs`) that avoids other labels, all points, the reader's marker and the frame, with leader lines where a label has to move away.
- Phones get a 3:4 plate (5:9 below 360px) for extra label room, so vertical units are longer than horizontal ones there. The exported PNG is square.

## Motion

None beyond a 120ms colour change on hover. Answering is high-frequency and often by keyboard, so it is never animated. Disabled under reduced motion.

## Iconography and imagery

No icons. The only image is the chart itself, which is the product.

## Accessibility

- WCAG AA contrast, checked in the audit below.
- Selection is shown by the edge as well as colour, and by `aria-pressed`.
- Targets are 44px or more. Everything works by keyboard.

## Tokens

`:root` in `style.css` mirrors the tables above. If they drift, this file wins. The chart reads the same custom properties. Adapter: plain CSS.

## Slop audit

Date: 2027-01-02, using the `frontend-design-deslop` checklist (samber/cc-skills 1.2.2). Result: **pass after fixes**.

Measured contrast: body 15.8, muted 6.8, accent on sheet 6.4, accent on the strongest tints 5.1, primary button 15.8, key-cap outline 3.5.

| Area | Result |
| --- | --- |
| Color | Pass. One accent outside the indigo band, no gradients as decoration, cool sheet rather than cream. |
| Typography | Pass. Three roles, stated 1.25 scale, interactive text 14px or more. |
| Layout | Pass. No cards, no centered column; with styling stripped, each screen still has its own skeleton. |
| Detail | Pass. No radius, no shadow, no side-tab accents. The neatline is a repeating pattern, allowed because it always measures. |
| Motion | Pass. Hover colour only, reduced motion respected. |
| States | Pass. Hover, active, focus, disabled and selected on every control that has them. |
| Accessibility | Pass. Keyboard order and focus ring checked in Chromium; targets 44px or more. No screen reader was run. |
| Rendered defects | Pass. No horizontal overflow at 320, 390, 768, 1000, 1280 or 1600px. |
| Signature | Pass. Graduated neatline on the chart, the progress scale and the quiz lengths. |

Caught and fixed during the audit:

- A connecting line crossed another label on phones; lines now avoid labels and points.
- "Strict Logical Positivism" sat beside Kantian Deontology's point and read as its name; labels now keep away from other points.
- Labels straddled the center axis without needing to.
- "Start Over" was centered in a left-aligned column.

Accepted trade-offs:

- On phones some labels wrap to two or three lines, cross the center axis, or use a connecting line.
- Chart axis figures go down to 9.5px on phones. The same coordinates appear as 31px text above the chart.
- The running heads ("Moral Philosophy Compass", "Your Placement") resemble a reflex kicker, but the wording is fixed content, so they are set as sheet titles.

Label placement is enforced by `tests/labels.rs` for every whole-number position at ten plate sizes, from 320px phones to the exported PNG.

## Changelog

- 2027-01-02: First system. Replaced the dark card UI with the survey chart direction.
- 2027-01-02: Answer keys run 1 to 5 top to bottom and key labels are hidden; Save & Exit removed; quiz hint shown on question 1 only; automatic dark mode added.
