// Pure-JS VCR viewer for compiled-Wasm `soccer_scene1.wasm` (`K3D1` + WebGL2).
// Space = play/pause, Left/Right = step frame, Reset = Frame 1 paused, drag = orbit.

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
const camButtons = Array.from(document.querySelectorAll(".cam-btn"));
const toggleSource = document.getElementById("toggle-source");
const sourceDrawer = document.getElementById("source-drawer");
const stageMetrics = document.getElementById("stage-metrics");
const errorBox = document.getElementById("error-box");
const sourceSelect = document.getElementById("source-select");
const sourceInfo = document.getElementById("source-info");
const sourceView = document.getElementById("source-view");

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

let liveInst = null;
let k3dState = null;
let curFrame = null;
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
  if (!curFrame) return;
  syncCanvasDpr();
  ensureGL().renderFrame(curFrame, {
    orbitYaw,
    orbitPitch,
    showOutlines: true,
    showCreases: true,
    shadeMode: 0,
  });
  const sec = (curPos * STEP_DT).toFixed(2);
  simFrame.textContent = `Frame ${curPos + 1} / ${maxFrames} (${sec}s)`;
  simScrub.max = String(Math.max(0, maxFrames - 1));
  simScrub.value = String(curPos);
  simPrev.disabled = curPos <= 0;
  simNext.disabled = isAtEnd();
  const sTris = curFrame.staticLayer ? curFrame.staticLayer.triCount : 0;
  const dTris = curFrame.dynamicTriCount ?? curFrame.triCount;
  stageMetrics.textContent =
    `soccer_scene1.wasm (${wasmKb} KB) | ${sTris} static + ${dTris} dyn tris | draw ${lastStepMs.toFixed(1)} ms, decode ${lastDecodeMs.toFixed(1)} ms`;
}

function renderHistoryFrame(idx) {
  const res = liveInst.renderFrame(idx);
  const decoded = parseK3D1Records(res.bytes, 0, k3dState);
  lastStepMs = res.execMs;
  lastDecodeMs = decoded.decodeMs;
  if (decoded.frames.length !== 1) {
    throw new Error(`render_frame(${idx}) emitted ${decoded.frames.length} frames, expected 1`);
  }
  curFrame = decoded.frames[0];
  curPos = idx;
  drawCurrent();
}

function seekTo(idx) {
  if (liveFailed || !liveInst) return;
  const clamped = Math.max(0, Math.min(maxFrames - 1, idx));
  try {
    const have = liveInst.frameCount();
    if (clamped >= have) {
      liveInst.advanceTo(clamped, STEP_DT);
    }
    renderHistoryFrame(clamped);
  } catch (err) {
    showError(String(err));
  }
}

function stepForwardOne() {
  if (isAtEnd()) {
    stopLoop();
    return false;
  }
  seekTo(curPos + 1);
  return true;
}

function rafTick(ts) {
  if (!playing) return;
  if (lastRafTs === 0) lastRafTs = ts;
  const dt = Math.min(0.1, (ts - lastRafTs) / 1000);
  lastRafTs = ts;
  accumSec += dt;
  if (accumSec >= STEP_DT) {
    accumSec -= STEP_DT;
    if (!stepForwardOne()) return;
  }
  rafId = requestAnimationFrame(rafTick);
}

function startLoop() {
  if (playing || liveFailed) return;
  if (isAtEnd()) seekTo(0);
  playing = true;
  simPlay.textContent = "Pause";
  lastRafTs = 0;
  accumSec = 0;
  rafId = requestAnimationFrame(rafTick);
}

simPlay.addEventListener("click", () => {
  if (playing) stopLoop();
  else startLoop();
});
simPrev.addEventListener("click", () => {
  stopLoop();
  seekTo(curPos - 1);
});
simNext.addEventListener("click", () => {
  stopLoop();
  seekTo(curPos + 1);
});
simScrub.addEventListener("input", () => {
  stopLoop();
  seekTo(Number(simScrub.value));
});
simReset.addEventListener("click", () => {
  stopLoop();
  seekTo(0);
});
orbitReset.addEventListener("click", () => {
  orbitYaw = 0;
  orbitPitch = 0;
  drawCurrent();
});

for (const btn of camButtons) {
  btn.addEventListener("click", () => {
    btn.blur();
    const mode = Number(btn.dataset.cam);
    if (!liveInst || liveFailed || !Number.isFinite(mode)) return;
    try {
      liveInst.exports.set_camera_mode(BigInt(mode));
      for (const b of camButtons) {
        b.classList.toggle("active", b === btn);
      }
      orbitYaw = 0;
      orbitPitch = 0;
      renderHistoryFrame(curPos);
    } catch (err) {
      showError(String(err));
    }
  });
}

toggleSource.addEventListener("click", () => {
  toggleSource.blur();
  const show = sourceDrawer.hidden;
  sourceDrawer.hidden = !show;
  toggleSource.textContent = show ? "Hide Source" : "Kava Source";
  if (show) sourceDrawer.scrollIntoView({ behavior: "smooth", block: "nearest" });
});

window.addEventListener("keydown", (e) => {
  if (e.target && (e.target.tagName === "INPUT" || e.target.tagName === "SELECT")) return;
  if (e.code === "Space") {
    e.preventDefault();
    if (playing) stopLoop();
    else startLoop();
  } else if (e.code === "ArrowLeft") {
    e.preventDefault();
    stopLoop();
    seekTo(curPos - 1);
  } else if (e.code === "ArrowRight") {
    e.preventDefault();
    stopLoop();
    seekTo(curPos + 1);
  }
});

let dragging = false;
let dragX = 0;
let dragY = 0;
canvas.addEventListener("pointerdown", (e) => {
  dragging = true;
  dragX = e.clientX;
  dragY = e.clientY;
  canvas.setPointerCapture(e.pointerId);
});
canvas.addEventListener("pointermove", (e) => {
  if (!dragging) return;
  const dx = e.clientX - dragX;
  const dy = e.clientY - dragY;
  dragX = e.clientX;
  dragY = e.clientY;
  orbitYaw += dx * 0.008;
  orbitPitch = Math.max(-0.35, Math.min(1.25, orbitPitch + dy * 0.006));
  drawCurrent();
});
canvas.addEventListener("pointerup", () => {
  dragging = false;
});
canvas.addEventListener("pointercancel", () => {
  dragging = false;
});
window.addEventListener("resize", () => drawCurrent());

async function boot() {
  try {
    const resp = await fetch("soccer_scene1.wasm");
    if (!resp.ok) throw new Error(`HTTP ${resp.status} loading soccer_scene1.wasm`);
    const wasmBytes = new Uint8Array(await resp.arrayBuffer());
    wasmKb = Math.round(wasmBytes.byteLength / 1024);

    liveInst = await instantiateKavaWasm(wasmBytes);
    if (liveInst.boot.status !== 0) {
      throw new Error(`boot trapped (${liveInst.boot.status}): ${liveInst.boot.stderr}`);
    }
    lastStepMs = liveInst.boot.execMs;
    const bootOut = liveInst.boot.stdout;

    if (!isK3D1(bootOut)) throw new Error("boot output is not a valid K3D1 stream");
    k3dState = createK3D1State();
    const decoded = parseK3D1Stream(bootOut, k3dState);
    lastDecodeMs = decoded.decodeMs;
    if (decoded.frames.length !== 1) {
      throw new Error(`boot emitted ${decoded.frames.length} frames, expected 1`);
    }

    maxFrames = liveInst.totalFrames();
    curFrame = decoded.frames[0];
    curPos = 0;
    drawCurrent();
    startLoop();
  } catch (err) {
    showError(String(err));
  }
}

boot();
