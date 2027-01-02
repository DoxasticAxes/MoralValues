(() => {
  const DATA = window.QUIZ_DATA;
  const STORAGE_KEY = "axiom_determinacy_quiz_v1";

  // DOM refs
  const startScreen = document.getElementById("start-screen");
  const quizScreen = document.getElementById("quiz-screen");
  const resultsScreen = document.getElementById("results-screen");

  const quizTitle = document.getElementById("quiz-title");
  const quizSubtitle = document.getElementById("quiz-subtitle");
  const resumeBanner = document.getElementById("resume-banner");
  const resumeInfo = document.getElementById("resume-info");
  const btnResume = document.getElementById("btn-resume");
  const btnDiscard = document.getElementById("btn-discard");

  const qCounter = document.getElementById("q-counter");
  const progressFill = document.getElementById("progress-fill");
  const qText = document.getElementById("q-text");
  const btnBack = document.getElementById("btn-back");
  const btnHome = document.getElementById("btn-home");
  const likertBtns = Array.from(document.querySelectorAll(".likert-btn"));

  const resQuadrant = document.getElementById("res-quadrant");
  const resClosestLine = document.getElementById("res-closest-line");
  const scoreXEl = document.getElementById("score-x");
  const scoreYEl = document.getElementById("score-y");
  const scoreXLabel = document.getElementById("score-x-label");
  const scoreYLabel = document.getElementById("score-y-label");
  const matchesList = document.getElementById("matches-list");
  const canvas = document.getElementById("compass-canvas");
  const btnDownload = document.getElementById("btn-download");
  const btnRetake = document.getElementById("btn-retake");

  // State
  let state = {
    tier: 30,
    questionIds: [],
    index: 0,
    answers: {}
  };

  function init() {
    quizTitle.textContent = DATA.meta.title;
    quizSubtitle.textContent = DATA.meta.subtitle;
    checkSavedProgress();

    document.querySelectorAll(".tier-btn").forEach(btn => {
      btn.addEventListener("click", () => startQuiz(Number(btn.dataset.tier)));
    });

    btnResume.addEventListener("click", resumeQuiz);
    btnDiscard.addEventListener("click", () => {
      clearSaved();
      resumeBanner.classList.add("hidden");
    });

    likertBtns.forEach(btn => {
      btn.addEventListener("click", () => recordAnswer(Number(btn.dataset.val)));
    });

    btnBack.addEventListener("click", goBack);
    btnHome.addEventListener("click", () => {
      saveState();
      showScreen("start");
      checkSavedProgress();
    });

    btnRetake.addEventListener("click", () => {
      clearSaved();
      showScreen("start");
      checkSavedProgress();
    });

    btnDownload.addEventListener("click", downloadPNG);

    // Keyboard shortcuts
    document.addEventListener("keydown", (e) => {
      if (quizScreen.classList.contains("hidden")) return;
      const keyMap = { "1": -2, "2": -1, "3": 0, "4": 1, "5": 2 };
      if (keyMap[e.key] !== undefined) {
        recordAnswer(keyMap[e.key]);
      } else if (e.key === "Backspace" || e.key === "ArrowLeft") {
        goBack();
      }
    });
  }

  function showScreen(name) {
    startScreen.classList.toggle("hidden", name !== "start");
    quizScreen.classList.toggle("hidden", name !== "quiz");
    resultsScreen.classList.toggle("hidden", name !== "results");
  }

  function saveState() {
    try {
      localStorage.setItem(STORAGE_KEY, JSON.stringify(state));
    } catch (_) {}
  }

  function clearSaved() {
    try {
      localStorage.removeItem(STORAGE_KEY);
    } catch (_) {}
  }

  function loadSaved() {
    try {
      const raw = localStorage.getItem(STORAGE_KEY);
      return raw ? JSON.parse(raw) : null;
    } catch (_) {
      return null;
    }
  }

  function checkSavedProgress() {
    const saved = loadSaved();
    if (saved && Array.isArray(saved.questionIds) && saved.questionIds.length > 0 && saved.index < saved.questionIds.length) {
      const answeredCount = Object.keys(saved.answers || {}).length;
      resumeInfo.textContent = `${saved.tier}-question quiz • ${answeredCount} of ${saved.questionIds.length} answered`;
      resumeBanner.classList.remove("hidden");
    } else {
      resumeBanner.classList.add("hidden");
    }
  }

  function shuffle(arr) {
    const a = arr.slice();
    for (let i = a.length - 1; i > 0; i--) {
      const j = Math.floor(Math.random() * (i + 1));
      [a[i], a[j]] = [a[j], a[i]];
    }
    return a;
  }

  function startQuiz(tier) {
    const subset = DATA.questions.filter(q => q.tier <= tier).map(q => q.id);
    state = {
      tier,
      questionIds: shuffle(subset),
      index: 0,
      answers: {}
    };
    saveState();
    showScreen("quiz");
    renderQuestion();
  }

  function resumeQuiz() {
    const saved = loadSaved();
    if (!saved) return;
    state = saved;
    showScreen("quiz");
    renderQuestion();
  }

  function getQuestionById(id) {
    return DATA.questions.find(q => q.id === id);
  }

  function renderQuestion() {
    const total = state.questionIds.length;
    const qId = state.questionIds[state.index];
    const q = getQuestionById(qId);

    qCounter.textContent = `Question ${state.index + 1} of ${total}`;
    progressFill.style.width = `${((state.index) / total) * 100}%`;
    qText.textContent = q.text;
    btnBack.disabled = state.index === 0;

    const existing = state.answers[qId];
    likertBtns.forEach(btn => {
      btn.classList.toggle("selected", existing !== undefined && Number(btn.dataset.val) === existing);
    });
  }

  function recordAnswer(val) {
    const qId = state.questionIds[state.index];
    state.answers[qId] = val;
    if (state.index + 1 < state.questionIds.length) {
      state.index += 1;
      saveState();
      renderQuestion();
    } else {
      clearSaved();
      showResults();
    }
  }

  function goBack() {
    if (state.index > 0) {
      state.index -= 1;
      saveState();
      renderQuestion();
    }
  }

  function computeScores() {
    let axSum = 0, axMax = 0;
    let dtSum = 0, dtMax = 0;

    state.questionIds.forEach(id => {
      const q = getQuestionById(id);
      const ans = state.answers[id] ?? 0;
      if (q.axis === "axiom") {
        axSum += ans * q.dir;
        axMax += 2;
      } else {
        dtSum += ans * q.dir;
        dtMax += 2;
      }
    });

    const x = axMax ? +( (axSum / axMax) * 10 ).toFixed(2) : 0;
    const y = dtMax ? +( (dtSum / dtMax) * 10 ).toFixed(2) : 0;
    return { x, y };
  }

  function getQuadrantName(x, y) {
    const ax = x >= 0 ? "Low Axioms" : "High Axioms";
    const dt = y >= 0 ? "High Determinacy" : "Low Determinacy";
    return `${ax}, ${dt}`;
  }

  function rankFrameworks(x, y) {
    const maxDist = Math.hypot(20, 20);
    return DATA.frameworks
      .map(fw => {
        const dist = Math.hypot(fw.x - x, fw.y - y);
        const pct = Math.max(0, Math.round((1 - dist / maxDist) * 100));
        return { ...fw, dist, pct };
      })
      .sort((a, b) => a.dist - b.dist);
  }

  function showResults() {
    showScreen("results");
    const { x, y } = computeScores();
    const ranked = rankFrameworks(x, y);
    const closest = ranked[0];

    resQuadrant.textContent = getQuadrantName(x, y);
    resClosestLine.textContent = `Closest match: ${closest.name} (${closest.pct}% similarity)`;

    scoreXEl.textContent = (x > 0 ? `+${x.toFixed(1)}` : x.toFixed(1));
    scoreYEl.textContent = (y > 0 ? `+${y.toFixed(1)}` : y.toFixed(1));
    scoreXLabel.textContent = x >= 0 ? "Leans Low Axioms" : "Leans High Axioms";
    scoreYLabel.textContent = y >= 0 ? "Leans High Determinacy" : "Leans Low Determinacy";

    matchesList.innerHTML = ranked.slice(0, 3).map((fw, i) => `
      <div class="match-card">
        <div class="match-top">
          <span class="match-name">${i + 1}. ${fw.name}</span>
          <span class="match-pct">${fw.pct}% match</span>
        </div>
        <p class="match-desc">${fw.desc}</p>
      </div>
    `).join("");

    drawCompass(x, y, closest.name);
  }

  function drawCompass(userX, userY, closestName) {
    const ctx = canvas.getContext("2d");
    const W = canvas.width;
    const H = canvas.height;
    const pad = 74;
    const plotW = W - pad * 2;
    const plotH = H - pad * 2;

    const toPxX = val => pad + ((val + 10) / 20) * plotW;
    const toPxY = val => pad + ((10 - val) / 20) * plotH;

    // Background
    ctx.fillStyle = "#0b1120";
    ctx.fillRect(0, 0, W, H);

    // Quadrant tints
    const midX = toPxX(0);
    const midY = toPxY(0);
    ctx.fillStyle = "rgba(244, 63, 94, 0.08)"; // Top-Left
    ctx.fillRect(pad, pad, plotW / 2, plotH / 2);
    ctx.fillStyle = "rgba(56, 189, 248, 0.08)"; // Top-Right
    ctx.fillRect(midX, pad, plotW / 2, plotH / 2);
    ctx.fillStyle = "rgba(168, 85, 247, 0.08)"; // Bottom-Left
    ctx.fillRect(pad, midY, plotW / 2, plotH / 2);
    ctx.fillStyle = "rgba(34, 197, 94, 0.08)"; // Bottom-Right
    ctx.fillRect(midX, midY, plotW / 2, plotH / 2);

    // Grid lines
    ctx.strokeStyle = "rgba(148, 163, 184, 0.14)";
    ctx.lineWidth = 1;
    for (let v = -10; v <= 10; v += 2) {
      ctx.beginPath();
      ctx.moveTo(toPxX(v), pad);
      ctx.lineTo(toPxX(v), pad + plotH);
      ctx.stroke();

      ctx.beginPath();
      ctx.moveTo(pad, toPxY(v));
      ctx.lineTo(pad + plotW, toPxY(v));
      ctx.stroke();
    }

    // Center axes
    ctx.strokeStyle = "rgba(241, 245, 249, 0.45)";
    ctx.lineWidth = 2;
    ctx.beginPath();
    ctx.moveTo(midX, pad);
    ctx.lineTo(midX, pad + plotH);
    ctx.moveTo(pad, midY);
    ctx.lineTo(pad + plotW, midY);
    ctx.stroke();

    // Outer border
    ctx.strokeStyle = "rgba(148, 163, 184, 0.35)";
    ctx.strokeRect(pad, pad, plotW, plotH);

    // Axis titles
    ctx.fillStyle = "#e2e8f0";
    ctx.font = "bold 18px -apple-system, BlinkMacSystemFont, sans-serif";
    ctx.textAlign = "center";
    ctx.fillText("HIGH DETERMINACY (Crisp Answers)", W / 2, 38);
    ctx.fillText("LOW DETERMINACY (High Ambiguity)", W / 2, H - 24);

    ctx.save();
    ctx.translate(32, H / 2);
    ctx.rotate(-Math.PI / 2);
    ctx.fillText("HIGH AXIOMS (Heavy Presuppositions)", 0, 0);
    ctx.restore();

    ctx.save();
    ctx.translate(W - 26, H / 2);
    ctx.rotate(Math.PI / 2);
    ctx.fillText("LOW AXIOMS (Lean Foundation)", 0, 0);
    ctx.restore();

    // Plot frameworks
    ctx.font = "12px -apple-system, BlinkMacSystemFont, sans-serif";
    DATA.frameworks.forEach(fw => {
      const px = toPxX(fw.x);
      const py = toPxY(fw.y);

      ctx.fillStyle = "#94a3b8";
      ctx.beginPath();
      ctx.arc(px, py, 5, 0, Math.PI * 2);
      ctx.fill();

      ctx.fillStyle = "rgba(226, 232, 240, 0.82)";
      ctx.textAlign = fw.x > 6.5 ? "right" : fw.x < -6.5 ? "left" : "center";
      const offsetX = fw.x > 6.5 ? -8 : fw.x < -6.5 ? 8 : 0;
      ctx.fillText(fw.name, px + offsetX, py - 9);
    });

    // Plot user marker
    const ux = toPxX(userX);
    const uy = toPxY(userY);

    ctx.fillStyle = "rgba(56, 189, 248, 0.25)";
    ctx.beginPath();
    ctx.arc(ux, uy, 22, 0, Math.PI * 2);
    ctx.fill();

    ctx.fillStyle = "#38bdf8";
    ctx.strokeStyle = "#ffffff";
    ctx.lineWidth = 3;
    ctx.beginPath();
    ctx.arc(ux, uy, 9, 0, Math.PI * 2);
    ctx.fill();
    ctx.stroke();

    ctx.fillStyle = "#ffffff";
    ctx.font = "bold 14px -apple-system, BlinkMacSystemFont, sans-serif";
    ctx.textAlign = "center";
    ctx.fillText("YOU", ux, uy + 26);

    // Subtle footer watermark for exported PNG
    ctx.fillStyle = "rgba(148, 163, 184, 0.65)";
    ctx.font = "12px -apple-system, BlinkMacSystemFont, sans-serif";
    ctx.textAlign = "right";
    ctx.fillText(`Closest: ${closestName} (${userX.toFixed(1)}, ${userY.toFixed(1)})`, W - pad, H - 52);
  }

  function downloadPNG() {
    const link = document.createElement("a");
    link.download = "axiom-determinacy-result.png";
    link.href = canvas.toDataURL("image/png");
    link.click();
  }

  init();
})();
