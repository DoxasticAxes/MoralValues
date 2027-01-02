// Regenerates, from the original (unmodified) JavaScript app in legacy/:
//   data/quiz_data.json            - the object literal of data.js, byte for byte
//   tests/fixtures/js_parity.json  - outputs of the original app.js scoring code
// Usage: node tools/generate-fixtures.mjs
import { readFileSync, writeFileSync } from "node:fs";
import vm from "node:vm";

const root = new URL("../", import.meta.url);
const read = p => readFileSync(new URL(p, root), "utf8");

// --- data ------------------------------------------------------------------
const dataJs = read("legacy/data.js");
const json = dataJs.slice(dataJs.indexOf("{"), dataJs.lastIndexOf("}") + 1) + "\n";
const DATA = JSON.parse(json); // data.js's literal is already strict JSON
writeFileSync(new URL("data/quiz_data.json", root), json);

// --- run the original app.js against a stub DOM ------------------------------
const elements = new Map();
const ctx2d = new Proxy({}, { get: (t, k) => t[k] ?? (() => {}), set: (t, k, v) => ((t[k] = v), true) });
const makeEl = () => ({
  textContent: "", innerHTML: "", style: {}, dataset: {}, width: 900, height: 900,
  classList: { add() {}, remove() {}, toggle() {}, contains: () => false },
  addEventListener() {}, getContext: () => ctx2d
});
const el = id => elements.get(id) ?? elements.set(id, makeEl()).get(id);

// Deterministic Math.random (mulberry32) so runs are reproducible.
let seed = 1;
const random = () => {
  seed = (seed + 0x6d2b79f5) | 0;
  let t = Math.imul(seed ^ (seed >>> 15), 1 | seed);
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
};

const sandbox = {
  window: {},
  document: { getElementById: el, querySelectorAll: () => [], addEventListener() {} },
  localStorage: { getItem: () => null, setItem() {}, removeItem() {} }
};
vm.createContext(sandbox);
sandbox.__seeded = random;
vm.runInContext("Math.random = __seeded", sandbox);
vm.runInContext(dataJs, sandbox);
// Only addition: expose the closure's own functions. None of its code is changed.
const appJs = read("legacy/app.js");
const tail = "  init();\n})();";
if (!appJs.includes(tail)) throw new Error("unexpected end of legacy/app.js");
vm.runInContext(appJs.replace(tail, `  init();
  globalThis.api = { startQuiz, shuffle, showResults, computeScores, rankFrameworks,
    getState: () => state, setAnswers: a => { state.answers = a; } };
})();`), sandbox);
const { api } = sandbox;

function snapshot(tier, answerFor) {
  api.startQuiz(tier);
  const ids = [...api.getState().questionIds];
  const answers = Object.fromEntries(ids.map(id => [id, answerFor(DATA.questions.find(q => q.id === id))]));
  api.setAnswers(answers);
  api.showResults();
  const { x, y } = api.computeScores();
  const t = id => el(id).textContent;
  return {
    tier, questionIds: ids, answers, x, y,
    quadrant: t("res-quadrant"), closestLine: t("res-closest-line"),
    scoreX: t("score-x"), scoreY: t("score-y"),
    scoreXLabel: t("score-x-label"), scoreYLabel: t("score-y-label"),
    ranked: api.rankFrameworks(x, y).map(f => ({ name: f.name, dist: f.dist, pct: f.pct }))
  };
}

const cases = [];
for (const tier of [30, 50, 75, 100]) {
  for (const v of [-2, -1, 0, 1, 2]) cases.push(snapshot(tier, () => v));
  for (const ax of [-2, 2]) for (const dt of [-2, 2])
    cases.push(snapshot(tier, q => q.dir * (q.axis === "axiom" ? ax : dt)));
  for (let i = 0; i < 25; i++) {
    const biasA = random() * 4 - 2, biasD = random() * 4 - 2;
    cases.push(snapshot(tier, q => {
      const bias = q.dir * (q.axis === "axiom" ? biasA : biasD);
      return Math.max(-2, Math.min(2, Math.round(bias + random() * 3 - 1.5)));
    }));
  }
}

// Every coordinate any quiz length can produce, with its displayed rounding.
const coordinates = [];
const maxes = new Set();
for (const tier of [30, 50, 75, 100]) for (const axis of ["axiom", "determinacy"])
  maxes.add(DATA.questions.filter(q => q.tier <= tier && q.axis === axis).length * 2);
for (const max of maxes) for (let sum = -max; sum <= max; sum++) {
  const v = +((sum / max) * 10).toFixed(2);
  coordinates.push([sum, max, v, v.toFixed(1)]);
}

// Shuffle parity: recorded Math.random draws and the resulting order.
const draws = [];
sandbox.record = () => { const r = random(); draws.push(r); return r; };
vm.runInContext("Math.random = record", sandbox);
const shuffled = [...api.shuffle(DATA.questions.map(q => q.id))];

const lines = a => "[\n" + a.map(v => JSON.stringify(v)).join(",\n") + "\n]";
writeFileSync(new URL("tests/fixtures/js_parity.json", root),
  `{"cases": ${lines(cases)},\n"coordinates": ${lines(coordinates)},\n"shuffle": ${JSON.stringify({ draws, result: shuffled })}}\n`);
console.log(`${cases.length} cases, ${coordinates.length} coordinates`);
