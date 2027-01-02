//! Places map labels so they never collide.
//!
//! Each label has candidate positions around its point. Starting from every
//! label's preferred spot, labels take turns moving to whichever candidate
//! clashes least with the rest. Shaking up the worst-placed labels and settling
//! again then tidies the result and repairs any clash left over.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Rect {
    pub fn centered(x: f64, y: f64, w: f64, h: f64) -> Self {
        Self {
            x: x - w / 2.0,
            y: y - h / 2.0,
            w,
            h,
        }
    }

    pub fn inflate(self, by: f64) -> Self {
        Self {
            x: self.x - by,
            y: self.y - by,
            w: self.w + by * 2.0,
            h: self.h + by * 2.0,
        }
    }

    pub fn overlap(&self, o: &Self) -> f64 {
        let w = (self.x + self.w).min(o.x + o.w) - self.x.max(o.x);
        let h = (self.y + self.h).min(o.y + o.h) - self.y.max(o.y);
        w.max(0.0) * h.max(0.0)
    }

    pub fn contains(&self, o: &Self) -> bool {
        o.x >= self.x
            && o.y >= self.y
            && o.x + o.w <= self.x + self.w
            && o.y + o.h <= self.y + self.h
    }

    /// The point of this rectangle closest to `p`.
    pub fn nearest(&self, p: (f64, f64)) -> (f64, f64) {
        (
            p.0.clamp(self.x, self.x + self.w),
            p.1.clamp(self.y, self.y + self.h),
        )
    }

    pub fn distance(&self, p: (f64, f64)) -> f64 {
        let n = self.nearest(p);
        (n.0 - p.0).hypot(n.1 - p.1)
    }

    pub fn touches_segment(&self, a: (f64, f64), b: (f64, f64)) -> bool {
        // Clip the segment to each pair of edges in turn.
        let (mut from, mut to) = (0.0_f64, 1.0_f64);
        for (start, delta, low, high) in [
            (a.0, b.0 - a.0, self.x, self.x + self.w),
            (a.1, b.1 - a.1, self.y, self.y + self.h),
        ] {
            if delta == 0.0 {
                if start < low || start > high {
                    return false;
                }
            } else {
                let (t0, t1) = ((low - start) / delta, (high - start) / delta);
                from = from.max(t0.min(t1));
                to = to.min(t0.max(t1));
            }
        }
        from <= to
    }
}

/// A point to label, with the size of each way its text can be wrapped.
pub struct Item {
    pub at: (f64, f64),
    pub sizes: Vec<(f64, f64)>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placement {
    /// Index into [`Item::sizes`].
    pub wrap: usize,
    pub rect: Rect,
    /// Far enough from its point to need a connecting line.
    pub leader: bool,
}

const GAPS: [f64; 8] = [8.0, 13.0, 20.0, 30.0, 42.0, 56.0, 72.0, 90.0];
const LEADER_FROM: f64 = 20.0;
/// Cost of any real overlap; the sum of all mere preferences stays below it.
const CLASH: f64 = 5_000.0;
/// Cost of a connecting line running through another label or point.
const CROSSED_TEXT: f64 = 1_000.0;
const TIDYING_ATTEMPTS: usize = 120;
const MAX_ATTEMPTS: usize = 1_500;
/// How much less tidy one step may be, which lets it back out of dead ends.
const SLACK: f64 = 15.0;
/// Clear space kept around every label.
const PADDING: f64 = 2.0;
/// Half-width of the square kept clear around every point.
pub const DOT_CLEARANCE: f64 = 5.0;

/// `center` is where the plot's axes cross; labels prefer not to straddle them.
pub fn place(
    items: &[Item],
    obstacles: &[Rect],
    bounds: Rect,
    center: (f64, f64),
) -> Vec<Placement> {
    let candidates: Vec<Vec<(Placement, f64)>> = (0..items.len())
        .map(|i| candidates(items, i, obstacles, bounds, center))
        .collect();

    let cost_of = |chosen: &[Placement], i: usize| {
        let own = candidates[i].iter().find(|c| c.0 == chosen[i]);
        own.map_or(0.0, |c| c.1) + clashes(items, chosen, i, &chosen[i])
    };

    let total = |chosen: &[Placement]| (0..items.len()).map(|i| cost_of(chosen, i)).sum::<f64>();

    let mut current: Vec<Placement> = candidates.iter().map(|c| c[0].0).collect();
    settle(items, &candidates, &mut current);
    let mut current_cost = total(&current);
    let (mut best, mut best_cost) = (current.clone(), current_cost);

    // Move the worst-placed label and a few others somewhere arbitrary and
    // settle again: a set number of times for tidiness, longer if labels clash.
    for attempt in 0..MAX_ATTEMPTS {
        if items.is_empty() || (attempt >= TIDYING_ATTEMPTS && best_cost < CROSSED_TEXT) {
            break;
        }
        let worst = (0..items.len())
            .max_by(|&a, &b| cost_of(&current, a).total_cmp(&cost_of(&current, b)))
            .unwrap_or(0);
        let mut trial = current.clone();
        for n in 0..4 {
            let roll = scatter(attempt * 4 + n);
            let i = if n == 0 { worst } else { roll % items.len() };
            let options = &candidates[i];
            trial[i] = options[(roll >> 8) % options.len().min(250)].0;
        }
        settle(items, &candidates, &mut trial);
        let trial_cost = total(&trial);
        if trial_cost <= current_cost + SLACK {
            current = trial;
            current_cost = trial_cost;
        }
        if current_cost < best_cost {
            best.clone_from(&current);
            best_cost = current_cost;
        }
    }
    best
}

/// Lets labels take turns moving to their best spot until none wants to move.
fn settle(items: &[Item], candidates: &[Vec<(Placement, f64)>], chosen: &mut [Placement]) {
    for _ in 0..20 {
        let mut changed = false;
        for i in 0..items.len() {
            let pick = cheapest(items, chosen, i, &candidates[i]);
            changed |= pick != chosen[i];
            chosen[i] = pick;
        }
        if !changed {
            break;
        }
    }
}

/// A fixed pseudo-random sequence, so the same results always draw the same.
fn scatter(n: usize) -> usize {
    let mut v = (n as u32).wrapping_add(1).wrapping_mul(0x9E37_79B1);
    v = (v ^ (v >> 15)).wrapping_mul(0x85EB_CA77);
    (v ^ (v >> 13)) as usize
}

/// Label `i`'s best candidate given where the others are. Candidates are sorted
/// by their own cost and clashes only add to it, so the search can stop early.
fn cheapest(
    items: &[Item],
    chosen: &[Placement],
    i: usize,
    candidates: &[(Placement, f64)],
) -> Placement {
    let mut best = (f64::INFINITY, candidates[0].0);
    for (p, own) in candidates {
        if *own >= best.0 {
            break;
        }
        let cost = own + clashes(items, chosen, i, p);
        if cost < best.0 {
            best = (cost, *p);
        }
    }
    best.1
}

/// Positions for one label with the cost each has on its own, cheapest first.
fn candidates(
    items: &[Item],
    i: usize,
    obstacles: &[Rect],
    bounds: Rect,
    center: (f64, f64),
) -> Vec<(Placement, f64)> {
    let (ax, ay) = items[i].at;
    let mut out = Vec::new();
    for (wrap, &(w, h)) in items[i].sizes.iter().enumerate() {
        for gap in GAPS {
            // Beside the point, above and below it, each also slid along; then corners.
            let diagonal = gap * 0.7;
            let spots = [
                (ax + gap, ay - h / 2.0, 0.0),
                (ax - gap - w, ay - h / 2.0, 0.5),
                (ax - w / 2.0, ay - gap - h, 1.0),
                (ax - w / 2.0, ay + gap, 1.5),
                (ax - w * 0.25, ay - gap - h, 2.0),
                (ax - w * 0.75, ay - gap - h, 2.0),
                (ax - w * 0.25, ay + gap, 2.5),
                (ax - w * 0.75, ay + gap, 2.5),
                (ax - 4.0, ay - gap - h, 2.5),
                (ax + 4.0 - w, ay - gap - h, 2.5),
                (ax - 4.0, ay + gap, 2.5),
                (ax + 4.0 - w, ay + gap, 2.5),
                (ax + gap, ay - h * 0.1, 2.0),
                (ax + gap, ay - h * 0.9, 2.0),
                (ax - gap - w, ay - h * 0.1, 2.5),
                (ax - gap - w, ay - h * 0.9, 2.5),
                (ax + diagonal, ay - diagonal - h, 3.0),
                (ax - diagonal - w, ay - diagonal - h, 3.0),
                (ax + diagonal, ay + diagonal, 3.0),
                (ax - diagonal - w, ay + diagonal, 3.0),
            ];
            for (x, y, preference) in spots {
                let rect = Rect { x, y, w, h };
                let padded = rect.inflate(PADDING);
                let mut cost = preference + gap + wrap as f64 * 3.0;
                if !bounds.contains(&padded) {
                    cost += 20_000.0;
                }
                if rect.x < center.0 && rect.x + w > center.0 {
                    cost += 9.0;
                }
                if rect.y < center.1 && rect.y + h > center.1 {
                    cost += 9.0;
                }
                for o in obstacles {
                    let area = padded.overlap(o);
                    if area > 0.0 {
                        cost += CLASH + area;
                    }
                }
                let own_distance = rect.distance((ax, ay));
                for (j, other) in items.iter().enumerate() {
                    if j == i {
                        continue;
                    }
                    let dot = Rect::centered(
                        other.at.0,
                        other.at.1,
                        DOT_CLEARANCE * 2.0,
                        DOT_CLEARANCE * 2.0,
                    );
                    if rect.overlap(&dot) > 0.0 {
                        cost += CLASH;
                    } else if rect.distance(other.at) < own_distance + 2.0 {
                        // Would read as belonging to the other point.
                        cost += 40.0;
                    } else if rect.distance(other.at) < 16.0 {
                        cost += 12.0;
                    }
                    if gap >= LEADER_FROM && dot.touches_segment((ax, ay), rect.nearest((ax, ay))) {
                        cost += CROSSED_TEXT;
                    }
                }
                let leader = gap >= LEADER_FROM;
                out.push((Placement { wrap, rect, leader }, cost));
            }
        }
    }
    out.sort_by(|a, b| a.1.total_cmp(&b.1));
    out
}

/// Cost of label `i` sitting at `p` given where the others are.
fn clashes(items: &[Item], chosen: &[Placement], i: usize, p: &Placement) -> f64 {
    let padded = p.rect.inflate(PADDING);
    let mut cost = 0.0;
    for (j, other) in chosen.iter().enumerate() {
        if j == i {
            continue;
        }
        let area = padded.overlap(&other.rect.inflate(PADDING));
        if area > 0.0 {
            cost += CLASH + area;
        }
        let crosses = |from: usize, line: &Placement, label: &Rect| {
            line.leader && label.touches_segment(items[from].at, line.rect.nearest(items[from].at))
        };
        if crosses(i, p, &other.rect) || crosses(j, other, &p.rect) {
            cost += CROSSED_TEXT;
        }
    }
    cost
}

/// Ways to break `name` over one to three lines, each as even as possible.
pub fn wrappings(name: &str) -> Vec<Vec<String>> {
    let words: Vec<&str> = name.split(' ').collect();
    let longest = |lines: &[String]| lines.iter().map(|l| l.chars().count()).max().unwrap_or(0);
    let mut out = vec![vec![name.to_owned()]];

    let two = (1..words.len())
        .map(|a| vec![words[..a].join(" "), words[a..].join(" ")])
        .min_by_key(|l| longest(l));
    let three = (1..words.len())
        .flat_map(|a| (a + 1..words.len()).map(move |b| (a, b)))
        .map(|(a, b)| {
            vec![
                words[..a].join(" "),
                words[a..b].join(" "),
                words[b..].join(" "),
            ]
        })
        .min_by_key(|l| longest(l));
    out.extend(two);
    out.extend(three);
    out
}
