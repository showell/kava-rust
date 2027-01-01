import { parseOutput, renderCommands } from "./canvas_protocol.mjs";
import { loadPlayground } from "./loader.mjs";
import { PROGRAMS, MODULES } from "./programs.js";

const CONSOLE_ONLY = new Set([
  "prime_sieve",
  "fibonacci_sequence",
]);

const programs = document.getElementById("programs");
const source = document.getElementById("source");
const runBtn = document.getElementById("run");
const showPascal = document.getElementById("show-pascal");
const ending = document.getElementById("ending");
const canvas = document.getElementById("canvas");
const pen = canvas.getContext("2d");
const output = document.getElementById("output");
const drawing = document.getElementById("drawing");
const animControls = document.getElementById("anim-controls");
const animToggle = document.getElementById("anim-toggle");
const animStatus = document.getElementById("anim-status");
const consolePane = document.getElementById("console");
const pascalDialog = document.getElementById("pascal");
const pascalText = document.getElementById("pascal-text");
const showModules = document.getElementById("show-modules");
const modulesDialog = document.getElementById("modules");
const moduleSelect = document.getElementById("module-select");
const modulesText = document.getElementById("modules-text");

for (const name of Object.keys(MODULES)) {
  moduleSelect.add(new Option(`${name}.kava`, name));
}
const showSelectedModule = () => {
  modulesText.textContent = MODULES[moduleSelect.value] ?? "";
};
moduleSelect.addEventListener("change", showSelectedModule);
showModules.addEventListener("click", () => {
  const cleaned = source.value.replace(/\/\/[^\n]*/g, "");
  const matches = [
    ...cleaned.matchAll(
      /^\s*import\s+([A-Za-z_][A-Za-z0-9_]*)(?:\s+as\s+[A-Za-z_][A-Za-z0-9_]*|\s*\{[^}]*\})?\s*;/gm
    ),
  ];
  for (let i = matches.length - 1; i >= 0; i--) {
    const name = matches[i][1];
    if (Object.prototype.hasOwnProperty.call(MODULES, name)) {
      moduleSelect.value = name;
      break;
    }
  }
  showSelectedModule();
  modulesDialog.showModal();
});
document.getElementById("close-modules").addEventListener("click", () => modulesDialog.close());

let animTimer = null;
let animFrames = [];
let animIndex = 0;
let animPlaying = false;

function stopAnimation() {
  if (animTimer !== null) {
    clearTimeout(animTimer);
    animTimer = null;
  }
  animPlaying = false;
  animFrames = [];
  animIndex = 0;
  animControls.hidden = true;
}

function renderAnimFrame(idx) {
  const frame = animFrames[idx];
  if (!frame) return;
  renderCommands(pen, canvas.width, canvas.height, frame.commands);
  animStatus.textContent = `Frame ${idx + 1} / ${animFrames.length}`;
}

function scheduleNextFrame() {
  if (!animPlaying || animFrames.length <= 1) return;
  const delay = animFrames[animIndex].durationMs || 50;
  animTimer = setTimeout(() => {
    animTimer = null;
    if (!animPlaying || animFrames.length <= 1) return;
    animIndex = (animIndex + 1) % animFrames.length;
    renderAnimFrame(animIndex);
    scheduleNextFrame();
  }, delay);
}

function startAnimation(frames) {
  stopAnimation();
  if (frames.length === 0) return;
  if (frames.length === 1) {
    renderCommands(pen, canvas.width, canvas.height, frames[0].commands);
    return;
  }
  animFrames = frames;
  animIndex = 0;
  animPlaying = true;
  animControls.hidden = false;
  animToggle.textContent = "Pause";
  renderAnimFrame(0);
  scheduleNextFrame();
}

animToggle.addEventListener("click", () => {
  if (animFrames.length <= 1) return;
  if (animPlaying) {
    if (animTimer !== null) {
      clearTimeout(animTimer);
      animTimer = null;
    }
    animPlaying = false;
    animToggle.textContent = "Play";
  } else {
    animPlaying = true;
    animToggle.textContent = "Pause";
    scheduleNextFrame();
  }
});

function show(drew, wrote) {
  drawing.hidden = !drew;
  consolePane.hidden = !wrote;
}

for (const [i, { title }] of PROGRAMS.entries()) {
  programs.add(new Option(title, String(i)));
}

const choose = () => {
  stopAnimation();
  source.value = PROGRAMS[Number(programs.value)].source;
  output.textContent = "";
  ending.textContent = "";
  pen.clearRect(0, 0, canvas.width, canvas.height);
  show(false, false);
};
programs.addEventListener("change", choose);
choose();

try {
  const response = await fetch("./kava_playground.wasm");
  if (!response.ok) {
    throw new Error(`failed to fetch kava_playground.wasm (${response.status})`);
  }
  const kava = await loadPlayground(await response.arrayBuffer());
  kava.clearModules();
  for (const [name, modSrc] of Object.entries(MODULES)) {
    kava.setModule(name, modSrc);
  }

  const go = () => {
    stopAnimation();
    output.textContent = "";
    pen.clearRect(0, 0, canvas.width, canvas.height);
    ending.textContent = "running\u2026";
    const t0 = performance.now();
    try {
      const selected = PROGRAMS[Number(programs.value)];
      const { status, text } = kava.runVm(source.value);
      const elapsed = Math.round(performance.now() - t0);
      const consoleOnly = CONSOLE_ONLY.has(selected.name) && source.value === selected.source;
      if (consoleOnly) {
        output.textContent = text;
        show(false, text !== "");
      } else {
        const parsed = parseOutput(text);
        if (parsed.drew) {
          startAnimation(parsed.frames);
        }
        output.textContent = parsed.consoleText;
        show(parsed.drew, parsed.consoleText !== "");
      }
      ending.textContent = `exit ${status} (${elapsed} ms)`;
    } catch (e) {
      ending.textContent = `playground error: ${e.message ?? e}`;
    }
  };

  runBtn.addEventListener("click", go);
  showPascal.addEventListener("click", () => {
    try {
      const { text } = kava.compilePascal(source.value);
      pascalText.textContent = text;
    } catch (e) {
      pascalText.textContent = `playground error: ${e.message ?? e}`;
    }
    pascalDialog.showModal();
  });
  document.getElementById("close-pascal").addEventListener("click", () => pascalDialog.close());
  source.addEventListener("keydown", (e) => {
    if (e.key === "Enter" && (e.ctrlKey || e.metaKey)) {
      e.preventDefault();
      go();
    }
  });

  runBtn.disabled = false;
  showPascal.disabled = false;
  ending.textContent = "ready (Ctrl+Enter runs)";
} catch (e) {
  ending.textContent = `playground failed to load: ${e.message ?? e}`;
}
