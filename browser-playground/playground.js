// Unified compiled-Wasm WebGL2 (`K3D1`) + Console playground host.
// Auto-detects:
//   1. Live 3D Simulation (`K3D1` header + exported `step(dt)`): ticks via rAF,
//      enforces 1 frame per step (belt & suspenders), caches frames for instant rewind.
//   2. Batch 3D Clip (`K3D1` header without `step`): decodes all frames for scrubbing.
//   3. Console Program: displays UTF-8 stdout.

import { isK3D1, createK3D1State, parseK3D1Stream, parseK3D1Records } from "./k3d_decoder.mjs";
import { createWebGLRenderer } from "./webgl_renderer.mjs";
import { loadPlayground } from "./loader.mjs";
import { PROGRAMS, MODULES } from "./programs.js";

const decoder = new TextDecoder("utf-8");
const STEP_DT = 1 / 15; // crisp 15 fps simulation tick (66.7 ms)
const MAX_CACHED_FRAMES = 360;

const programs = document.getElementById("programs");
const source = document.getElementById("source");
const runBtn = document.getElementById("run");
const showPascal = document.getElementById("show-pascal");
const ending = document.getElementById("ending");
const stagePane = document.getElementById("stage-pane");
const simControls = document.getElementById("sim-controls");
const simPlay = document.getElementById("sim-play");
const simPrev = document.getElementById("sim-prev");
const simNext = document.getElementById("sim-next");
const simScrub = document.getElementById("sim-scrub");
const simReset = document.getElementById("sim-reset");
const simFrameLabel = document.getElementById("sim-frame");
const orbitReset = document.getElementById("orbit-reset");
const orbitFront = document.getElementById("orbit-front");
const chkOutlines = document.getElementById("chk-outlines");
const chkCreases = document.getElementById("chk-creases");
const selShade = document.getElementById("sel-shade");
const canvas = document.getElementById("canvas");
const stageMetrics = document.getElementById("stage-metrics");
const consolePane = document.getElementById("console");
const output = document.getElementById("output");
const pascalDialog = document.getElementById("pascal");
const pascalText = document.getElementById("pascal-text");
const showModules = document.getElementById("show-modules");
const modulesDialog = document.getElementById("modules");
const moduleSelect = document.getElementById("module-select");
const modulesText = document.getElementById("modules-text");

function syncCanvasDpr() {
  const dpr = Math.max(1, window.devicePixelRatio || 1);
  const cssW = canvas.clientWidth || 460;
  const cssH = canvas.clientHeight || 460;
  const w = Math.round(cssW * dpr);
  const h = Math.round(cssH * dpr);
  if (canvas.width !== w || canvas.height !== h) {
    canvas.width = w;
    canvas.height = h;
  }
}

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

let glRenderer = null;
function ensureGL() {
  if (!glRenderer) {
    syncCanvasDpr();
    glRenderer = createWebGLRenderer(canvas);
  }
  return glRenderer;
}

// Active session state (live 3D sim or batch 3D clip)
let activeMode = "none"; // "none" | "live" | "batch" | "console"
let liveInst = null;
let k3dState = null;
let frameHistory = [];
let frameBase = 0; // global frame index of frameHistory[0]
let curPos = 0;    // index into frameHistory
let playing = false;
let rafId = null;
let lastRafTs = 0;
let accumSec = 0;
let orbitYaw = 0;
let orbitPitch = 0;
let lastStepMs = 0;
let lastDecodeMs = 0;
let lastWasmKb = 0;
let currentRunId = 0;

function failLive(err) {
  stopLoop();
  if (liveInst) liveInst.kill();
  const msg = String(err && err.message ? err.message : err);
  ending.textContent = `trapped: ${msg}`;
  output.textContent = msg;
  showPanes(true, true);
}

function stopLoop() {
  if (rafId !== null) {
    cancelAnimationFrame(rafId);
    rafId = null;
  }
  playing = false;
  simPlay.textContent = "Play";
}

function resetSession() {
  stopLoop();
  activeMode = "none";
  liveInst = null;
  k3dState = null;
  frameHistory = [];
  frameBase = 0;
  curPos = 0;
  accumSec = 0;
  simControls.hidden = true;
  stageMetrics.textContent = "";
}

function showPanes(showStage, showConsole) {
  stagePane.hidden = !showStage;
  consolePane.hidden = !showConsole;
}

function drawCurrent() {
  const frame = frameHistory[curPos];
  if (!frame) return;
  syncCanvasDpr();
  ensureGL().renderFrame(frame, {
    orbitYaw,
    orbitPitch,
    showOutlines: chkOutlines.checked,
    showCreases: chkCreases.checked,
    shadeMode: Number(selShade.value),
  });
  simScrub.max = String(Math.max(0, frameHistory.length - 1));
  simScrub.value = String(curPos);
  const globalIdx = frameBase + curPos + 1;
  const totalShown = frameBase + frameHistory.length;
  simFrameLabel.textContent =
    activeMode === "live"
      ? `Frame ${globalIdx} (cached ${frameHistory.length})`
      : `Frame ${globalIdx} / ${totalShown}`;
  stageMetrics.textContent =
    `${activeMode === "live" ? "live sim" : "batch 3D"} | step: ${lastStepMs.toFixed(1)} ms | ` +
    `decode: ${lastDecodeMs.toFixed(1)} ms | wasm: ${lastWasmKb} KB | ` +
    `${frame.triCount} tris, ${frame.lineCount} creases, ${frame.puffs.length} puffs`;
}

function pushCachedFrame(frame) {
  frameHistory.push(frame);
  if (frameHistory.length > MAX_CACHED_FRAMES) {
    frameHistory.shift();
    frameBase += 1;
    if (curPos > 0) curPos -= 1;
  }
}

function advanceLiveOneFrame() {
  const tick = liveInst.step(STEP_DT);
  const decoded = parseK3D1Records(tick.bytes, 0, k3dState);
  // V1 belt-and-suspenders invariant: each step(dt) emits exactly 1 K3D1 frame.
  if (decoded.frames.length !== 1) {
    liveInst.kill();
    throw new Error(
      `step() K3D1 invariant violated: expected exactly 1 frame per step, got ${decoded.frames.length}`
    );
  }
  lastStepMs = tick.execMs;
  lastDecodeMs = decoded.decodeMs;
  pushCachedFrame(decoded.frames[0]);
  curPos = frameHistory.length - 1;
}

function stepForwardOne() {
  if (curPos + 1 < frameHistory.length) {
    curPos += 1;
    drawCurrent();
    return;
  }
  if (activeMode === "live" && liveInst) {
    try {
      advanceLiveOneFrame();
      drawCurrent();
    } catch (err) {
      failLive(err);
    }
  } else if (activeMode === "batch" && frameHistory.length > 0) {
    curPos = (curPos + 1) % frameHistory.length;
    drawCurrent();
  }
}

function rafLoop(ts) {
  if (!playing) {
    rafId = null;
    return;
  }
  if (lastRafTs === 0) lastRafTs = ts;
  const elapsed = Math.min(0.1, (ts - lastRafTs) / 1000);
  lastRafTs = ts;
  accumSec += elapsed;

  const targetDt =
    activeMode === "batch"
      ? Math.max(0.016, (frameHistory[curPos]?.durationMs ?? 67) / 1000)
      : STEP_DT;

  if (accumSec >= targetDt) {
    accumSec -= targetDt;
    stepForwardOne();
  }
  if (playing) {
    rafId = requestAnimationFrame(rafLoop);
  }
}

function startPlaying() {
  if (playing) return;
  playing = true;
  simPlay.textContent = "Pause";
  lastRafTs = 0;
  accumSec = 0;
  rafId = requestAnimationFrame(rafLoop);
}

simPlay.addEventListener("click", () => {
  if (playing) stopLoop();
  else startPlaying();
});

simPrev.addEventListener("click", () => {
  stopLoop();
  if (curPos > 0) {
    curPos -= 1;
    drawCurrent();
  }
});

simNext.addEventListener("click", () => {
  stopLoop();
  stepForwardOne();
});

simScrub.addEventListener("input", () => {
  stopLoop();
  curPos = Math.max(0, Math.min(frameHistory.length - 1, Number(simScrub.value)));
  drawCurrent();
});

chkOutlines.addEventListener("change", drawCurrent);
chkCreases.addEventListener("change", drawCurrent);
selShade.addEventListener("change", drawCurrent);

let dragging = false;
let lastX = 0;
let lastY = 0;
canvas.addEventListener("pointerdown", (e) => {
  dragging = true;
  lastX = e.clientX;
  lastY = e.clientY;
  canvas.setPointerCapture(e.pointerId);
});
canvas.addEventListener("pointermove", (e) => {
  if (!dragging) return;
  orbitYaw -= (e.clientX - lastX) * 0.01;
  orbitPitch += (e.clientY - lastY) * 0.008;
  lastX = e.clientX;
  lastY = e.clientY;
  drawCurrent();
});
canvas.addEventListener("pointerup", () => { dragging = false; });
canvas.addEventListener("pointercancel", () => { dragging = false; });
orbitReset.addEventListener("click", () => {
  orbitYaw = 0;
  orbitPitch = 0;
  drawCurrent();
});
orbitFront.addEventListener("click", () => {
  orbitYaw = 1.65;
  orbitPitch = -0.10;
  drawCurrent();
});

window.addEventListener("keydown", (e) => {
  if (activeMode !== "live" || !liveInst || !liveInst.hasOnKey) return;
  if (document.activeElement === source) return;
  try {
    liveInst.onKey(e.keyCode || 0, true);
  } catch (err) {
    failLive(err);
  }
});
window.addEventListener("keyup", (e) => {
  if (activeMode !== "live" || !liveInst || !liveInst.hasOnKey) return;
  if (document.activeElement === source) return;
  try {
    liveInst.onKey(e.keyCode || 0, false);
  } catch (err) {
    failLive(err);
  }
});

for (const [i, { title }] of PROGRAMS.entries()) {
  programs.add(new Option(title, String(i)));
}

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

  const go = async () => {
    const runId = ++currentRunId;
    resetSession();
    output.textContent = "";
    ending.textContent = "compiling to Wasm\u2026";
    const t0 = performance.now();
    try {
      const res = await kava.instantiateWasm(source.value);
      if (runId !== currentRunId) return;
      const compileAndBootMs = performance.now() - t0;
      if (res.status !== 0) {
        output.textContent = res.error;
        showPanes(false, true);
        ending.textContent = `refused in ${compileAndBootMs.toFixed(0)} ms`;
        return;
      }
      const inst = res.instance;
      lastWasmKb = Math.round(res.wasmBytes / 1024);

      if (inst.boot.status !== 0) {
        output.textContent = decoder.decode(inst.boot.stdout) + inst.boot.stderr;
        showPanes(false, true);
        ending.textContent = `exited ${inst.boot.status} in ${compileAndBootMs.toFixed(0)} ms`;
        return;
      }

      if (isK3D1(inst.boot.stdout)) {
        showPanes(true, false);
        k3dState = createK3D1State();
        const bootParsed = parseK3D1Stream(inst.boot.stdout, k3dState);
        lastStepMs = inst.boot.execMs;
        lastDecodeMs = bootParsed.decodeMs;

        if (inst.hasStep) {
          activeMode = "live";
          liveInst = inst;
          for (const f of bootParsed.frames) pushCachedFrame(f);
          if (frameHistory.length === 0) {
            advanceLiveOneFrame();
          }
          curPos = frameHistory.length - 1;
          simControls.hidden = false;
          drawCurrent();
          startPlaying();
          ending.textContent = `compiled + booted live Wasm in ${compileAndBootMs.toFixed(0)} ms`;
        } else {
          activeMode = "batch";
          frameHistory = bootParsed.frames;
          curPos = 0;
          simControls.hidden = frameHistory.length <= 1;
          drawCurrent();
          if (frameHistory.length > 1) startPlaying();
          ending.textContent = `compiled + ran batch 3D Wasm in ${compileAndBootMs.toFixed(0)} ms`;
        }
      } else {
        activeMode = "console";
        const text = decoder.decode(inst.boot.stdout) + inst.boot.stderr;
        output.textContent = text;
        showPanes(false, true);
        ending.textContent = `compiled + ran Wasm (${lastWasmKb} KB) in ${compileAndBootMs.toFixed(0)} ms`;
      }
    } catch (err) {
      output.textContent = String(err.message || err);
      showPanes(false, true);
      ending.textContent = "error";
    }
  };

  const openPascal = () => {
    const t0 = performance.now();
    const res = kava.compilePascal(source.value);
    const ms = Math.round(performance.now() - t0);
    pascalText.textContent = res.text;
    pascalDialog.showModal();
    ending.textContent =
      (res.status === 0 ? "Pascal emitted" : `Pascal refused (exit ${res.status})`) +
      ` in ${ms} ms`;
  };

  const choose = () => {
    source.value = PROGRAMS[Number(programs.value)].source;
    orbitYaw = 0;
    orbitPitch = 0;
    go();
  };

  programs.addEventListener("change", choose);
  runBtn.addEventListener("click", go);
  simReset.addEventListener("click", go);
  showPascal.addEventListener("click", openPascal);
  document.getElementById("close-pascal").addEventListener("click", () => pascalDialog.close());
  runBtn.disabled = false;
  showPascal.disabled = false;
  choose();
} catch (err) {
  ending.textContent = "compiler failed to load";
  output.textContent = String(err);
  showPanes(false, true);
}
