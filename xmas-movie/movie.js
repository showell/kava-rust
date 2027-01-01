// Pure-JS VCR movie player for compiled-Wasm `xmas_movie.wasm` (`K3D1` v1.1 + WebGL2).
// Read-only source browser alongside the 3D stage; Space = play/pause, Left/Right = step frame,
// Reset = Frame 1 paused, drag canvas = orbit camera.

import { isK3D1, createK3D1State, parseK3D1Stream, parseK3D1Records } from "./k3d_decoder.mjs";
import { createWebGLRenderer } from "./webgl_renderer.mjs";
import { instantiateKavaWasm } from "./loader.mjs";
import { SOURCES } from "./sources.js";

const STEP_DT = 1 / 30;

const canvas = document.getElementById("canvas");
const simPlay = document.getElementById("sim-play");
const simPrev = document.getElementById("sim-prev");
const simNext = document.getElementById("sim-next");
const simScrub = document.getElementById("sim-scrub");
const simReset = document.getElementById("sim-reset");
const simFrame = document.getElementById("sim-frame");
const orbitReset = document.getElementById("orbit-reset");
const stageMetrics = document.getElementById("stage-metrics");
const errorBox = document.getElementById("error-box");
const sourceSelect = document.getElementById("source-select");
const sourceInfo = document.getElementById("source-info");
const sourceView = document.getElementById("source-view");

// Populate read-only Kava source browser
for (const [i, entry] of SOURCES.entries()) {
  sourceSelect.add(new Option(entry.label, String(i)));
}
function showSelectedSource() {
  const entry = SOURCES[Number(sourceSelect.value)];
  if (!entry) return;
  const lineCount = entry.source.split("\n").length;
  sourceInfo.textContent = `${entry.role} (${lineCount} lines)`;
  sourceView.textContent = entry.source;
  sourceView.scrollTop = 0;
}
sourceSelect.addEventListener("change", () => {
  sourceSelect.blur();
  showSelectedSource();
});
showSelectedSource();

function syncCanvasDpr() {
  const dpr = Math.max(1, window.devicePixelRatio || 1);
  const cssW = canvas.clientWidth || 720;
  const cssH = canvas.clientHeight || 405;
  const w = Math.round(cssW * dpr);
  const h = Math.round(cssH * dpr);
  if (canvas.width !== w || canvas.height !== h) {
    canvas.width = w;
    canvas.height = h;
  }
}

let glRenderer = null;
function ensureGL() {
  if (!glRenderer) {
    syncCanvasDpr();
    glRenderer = createWebGLRenderer(canvas);
  }
  return glRenderer;
}

let wasmBytes = null;
let liveInst = null;
let k3dState = null;
let frameHistory = [];
let curPos = 0;
let maxFrames = 1;
let playing = false;
let rafId = null;
let lastRafTs = 0;
let accumSec = 0;
let orbitYaw = 0;
let orbitPitch = 0;
let lastStepMs = 0;
let lastDecodeMs = 0;
let wasmKb = 0;
let liveFailed = false;

function stopLoop() {
  if (rafId !== null) {
    cancelAnimationFrame(rafId);
    rafId = null;
  }
  playing = false;
  simPlay.textContent = "Play";
}

function showError(msg) {
  stopLoop();
  liveFailed = true;
  errorBox.textContent = msg;
  errorBox.hidden = false;
  stageMetrics.textContent = "simulation stopped due to error";
}

function isAtEnd() {
  return curPos + 1 >= maxFrames;
}

function drawCurrent() {
  const frame = frameHistory[curPos];
  if (!frame) return;
  syncCanvasDpr();
  ensureGL().renderFrame(frame, {
    orbitYaw,
    orbitPitch,
    showOutlines: true,
    showCreases: true,
    shadeMode: 0,
  });
  simScrub.max = String(Math.max(0, maxFrames - 1));
  simScrub.value = String(curPos);
  simFrame.textContent = `Frame ${curPos + 1} / ${maxFrames}`;
  const staticTris = frame.staticLayer ? frame.staticLayer.triCount : 0;
  const dynTris = frame.dynamicTriCount ?? frame.triCount;
  stageMetrics.textContent =
    `compiled Wasm (${wasmKb} KB) | step: ${lastStepMs.toFixed(1)} ms | decode: ${lastDecodeMs.toFixed(1)} ms | ` +
    `${staticTris} static tris + ${dynTris} dynamic tris, ${frame.lineCount} creases`;
}

function advanceOneFrame() {
  if (curPos + 1 < frameHistory.length) {
    curPos += 1;
    drawCurrent();
    if (isAtEnd()) stopLoop();
    return;
  }
  if (!liveInst || liveFailed || frameHistory.length >= maxFrames) {
    stopLoop();
    return;
  }
  try {
    const tick = liveInst.step(STEP_DT);
    const decoded = parseK3D1Records(tick.bytes, 0, k3dState);
    if (decoded.frames.length !== 1) {
      liveInst.kill();
      throw new Error(`step() emitted ${decoded.frames.length} K3D1 frames (expected 1)`);
    }
    lastStepMs = tick.execMs;
    lastDecodeMs = decoded.decodeMs;
    frameHistory.push(decoded.frames[0]);
    curPos = frameHistory.length - 1;
    drawCurrent();
    if (isAtEnd()) stopLoop();
  } catch (err) {
    if (liveInst) liveInst.kill();
    showError(String(err && err.message ? err.message : err));
  }
}

function stepBackwardOne() {
  stopLoop();
  if (curPos > 0) {
    curPos -= 1;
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
  if (accumSec >= STEP_DT) {
    accumSec = Math.min(accumSec - STEP_DT, STEP_DT);
    advanceOneFrame();
  }
  if (playing) {
    rafId = requestAnimationFrame(rafLoop);
  }
}

function startPlaying() {
  if (playing || liveFailed) return;
  if (isAtEnd()) {
    curPos = 0;
    drawCurrent();
  }
  if (isAtEnd()) return;
  playing = true;
  simPlay.textContent = "Pause";
  lastRafTs = 0;
  accumSec = 0;
  rafId = requestAnimationFrame(rafLoop);
}

function togglePlay() {
  if (playing) stopLoop();
  else startPlaying();
}

async function ensureWasmLoaded() {
  if (wasmBytes) return;
  const res = await fetch("./xmas_movie.wasm");
  if (!res.ok) throw new Error(`failed to fetch xmas_movie.wasm (${res.status})`);
  wasmBytes = new Uint8Array(await res.arrayBuffer());
  wasmKb = Math.round(wasmBytes.byteLength / 1024);
}

async function bootMovie(autoPlay) {
  stopLoop();
  errorBox.hidden = true;
  liveFailed = false;
  frameHistory = [];
  curPos = 0;
  try {
    await ensureWasmLoaded();
    const t0 = performance.now();
    const inst = await instantiateKavaWasm(wasmBytes);
    if (inst.boot.status !== 0) {
      throw new Error(`xmas_movie.wasm exited ${inst.boot.status}: ${inst.boot.stderr}`);
    }
    if (!isK3D1(inst.boot.stdout)) {
      throw new Error("xmas_movie.wasm did not emit a K3D1 stream");
    }
    k3dState = createK3D1State();
    const bootParsed = parseK3D1Stream(inst.boot.stdout, k3dState);
    if (bootParsed.frames.length < 1) {
      throw new Error("xmas_movie.wasm boot did not emit Frame 0");
    }
    liveInst = inst;
    maxFrames = inst.hasTotalFrames ? inst.totalFrames() : 260;
    lastStepMs = performance.now() - t0;
    lastDecodeMs = bootParsed.decodeMs;
    for (const f of bootParsed.frames) frameHistory.push(f);
    curPos = 0;
    drawCurrent();
    if (autoPlay && !isAtEnd()) startPlaying();
    else stopLoop();
  } catch (err) {
    showError(String(err && err.message ? err.message : err));
  }
}

simPlay.addEventListener("click", () => {
  simPlay.blur();
  if (liveFailed) {
    bootMovie(true);
    return;
  }
  togglePlay();
});
simPrev.addEventListener("click", () => {
  simPrev.blur();
  stepBackwardOne();
});
simNext.addEventListener("click", () => {
  simNext.blur();
  stopLoop();
  advanceOneFrame();
});
function stepToFrame(targetIdx) {
  const clamped = Math.max(0, Math.min(maxFrames - 1, targetIdx));
  while (frameHistory.length - 1 < clamped && liveInst && !liveFailed) {
    try {
      const tick = liveInst.step(STEP_DT);
      const decoded = parseK3D1Records(tick.bytes, 0, k3dState);
      if (decoded.frames.length !== 1) {
        liveInst.kill();
        throw new Error(`step() emitted ${decoded.frames.length} K3D1 frames (expected 1)`);
      }
      lastStepMs = tick.execMs;
      lastDecodeMs = decoded.decodeMs;
      frameHistory.push(decoded.frames[0]);
    } catch (err) {
      if (liveInst) liveInst.kill();
      showError(String(err && err.message ? err.message : err));
      return;
    }
  }
  curPos = Math.min(clamped, frameHistory.length - 1);
  drawCurrent();
}

simScrub.addEventListener("input", () => {
  stopLoop();
  stepToFrame(Number(simScrub.value));
});
simScrub.addEventListener("change", () => simScrub.blur());
simScrub.addEventListener("pointerup", () => simScrub.blur());
simReset.addEventListener("click", () => {
  simReset.blur();
  stopLoop();
  if (!liveFailed && frameHistory.length > 0) {
    curPos = 0;
    drawCurrent();
  } else {
    bootMovie(false);
  }
});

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
  orbitPitch = Math.max(-0.85, Math.min(1.1, orbitPitch + (e.clientY - lastY) * 0.008));
  lastX = e.clientX;
  lastY = e.clientY;
  drawCurrent();
});
canvas.addEventListener("pointerup", () => { dragging = false; });
canvas.addEventListener("pointercancel", () => { dragging = false; });
orbitReset.addEventListener("click", () => {
  orbitReset.blur();
  orbitYaw = 0;
  orbitPitch = 0;
  drawCurrent();
});

window.addEventListener("keydown", (e) => {
  if (e.metaKey || e.ctrlKey || e.altKey) return;
  const active = document.activeElement;
  if (active === sourceSelect || active === simScrub) return;
  if (e.code === "Space" || e.key === " ") {
    if (active && active.tagName === "BUTTON") return;
    e.preventDefault();
    togglePlay();
  } else if (e.key === "ArrowLeft") {
    e.preventDefault();
    stepBackwardOne();
  } else if (e.key === "ArrowRight") {
    e.preventDefault();
    stopLoop();
    advanceOneFrame();
  }
});

window.addEventListener("resize", () => drawCurrent());

await bootMovie(true);
