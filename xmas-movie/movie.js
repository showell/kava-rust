// Pure-JS VCR movie player for compiled-Wasm `xmas_movie.wasm` (`K3D1` v1.1 + WebGL2).
// Read-only source browser alongside the 3D stage; Space = play/pause, Left/Right = step frame,
// Reset = Frame 1 paused, drag canvas = orbit camera.

import { isK3D1, createK3D1State, parseK3D1Stream, parseK3D1Records } from "./k3d_decoder.mjs";
import { createWebGLRenderer } from "./webgl_renderer.mjs";
import { instantiateKavaWasm } from "./loader.mjs";
import { SOURCES } from "./sources.js";

const STEP_DT = 1 / 30;

const canvas = document.getElementById("canvas");
const overlay = document.getElementById("overlay");
const overlayCtx = overlay ? overlay.getContext("2d") : null;

const SPEECH_TEXTS = {
  1: "Honey, please come help me take the turkey out of the oven!",
};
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
  if (overlay && (overlay.width !== w || overlay.height !== h)) {
    overlay.width = w;
    overlay.height = h;
  }
}

function projectToOverlay(pt, pass, cw, ch, oyaw, opitch) {
  const cam = pass.cam;
  const vp = pass.viewport || [0, 0, 1, 1];
  const vx = vp[0] * cw;
  const vy = vp[1] * ch;
  const vw = vp[2] * cw;
  const vh = vp[3] * ch;
  const aspect = vw / Math.max(1, vh);
  let dx = cam.eye[0] - cam.target[0];
  let dy = cam.eye[1] - cam.target[1];
  let dz = cam.eye[2] - cam.target[2];
  const dist = Math.max(0.05, Math.hypot(dx, dy, dz));
  let yaw = Math.atan2(dx, dz) + oyaw;
  let pitch = Math.max(-0.25, Math.min(1.35, Math.asin(Math.max(-1, Math.min(1, dy / dist))) + opitch));
  const eye = [
    cam.target[0] + dist * Math.cos(pitch) * Math.sin(yaw),
    cam.target[1] + dist * Math.sin(pitch),
    cam.target[2] + dist * Math.cos(pitch) * Math.cos(yaw),
  ];
  let fx = cam.target[0] - eye[0], fy = cam.target[1] - eye[1], fz = cam.target[2] - eye[2];
  const fl = Math.max(1e-6, Math.hypot(fx, fy, fz));
  fx /= fl; fy /= fl; fz /= fl;
  let rx = fz, ry = 0, rz = -fx;
  const rl = Math.max(1e-6, Math.hypot(rx, ry, rz));
  rx /= rl; rz /= rl;
  // Match WebGL2 `up = cross(fwd, right)` (`webgl_renderer.mjs:445`) so +Y is screen-up!
  const ux = fy * rz - fz * ry, uy = fz * rx - fx * rz, uz = fx * ry - fy * rx;
  const px = pt[0] - eye[0], py = pt[1] - eye[1], pz = pt[2] - eye[2];
  const camX = px * rx + py * ry + pz * rz;
  const camY = px * ux + py * uy + pz * uz;
  const camZ = px * fx + py * fy + pz * fz;
  if (camZ <= 0.15) return null;
  const ndcX = (camX * cam.focal + camZ * (cam.cx - 200)) / (200 * aspect * camZ);
  const ndcY = (camY * cam.focal + camZ * (200 - cam.cy)) / (200 * camZ);
  return { x: vx + (ndcX * 0.5 + 0.5) * vw, y: vy + (0.5 - ndcY * 0.5) * vh };
}

function drawOverlay(frame) {
  if (!overlayCtx || !overlay) return;
  const cw = overlay.width;
  const ch = overlay.height;
  const dpr = cw / Math.max(1, canvas.clientWidth || 720);
  overlayCtx.clearRect(0, 0, cw, ch);
  const passes = frame.passes && frame.passes.length > 0 ? frame.passes : [frame];
  const fadeA = frame.fade ? frame.fade[3] : 0;
  if (fadeA > 0.99) return;
  overlayCtx.save();
  overlayCtx.globalAlpha = Math.max(0, 1 - fadeA);

  // Split divider (50/50) or top-right inset rim (`xmas_card/v4/draw/split.mjs:23-58`)
  if (passes.length > 1) {
    const vp = passes[1].viewport || [0.5, 0, 0.5, 1];
    const isInset = vp[2] < 0.495 || vp[3] < 0.995 || vp[1] > 0.002;
    if (isInset) {
      const rim = Math.max(2, Math.round(3 * dpr));
      const rx = Math.round(vp[0] * cw);
      const ry = Math.round(vp[1] * ch);
      const rw = Math.round(vp[2] * cw);
      const rh = Math.round(vp[3] * ch);
      overlayCtx.strokeStyle = "#111";
      overlayCtx.lineWidth = rim;
      overlayCtx.strokeRect(rx - rim * 0.5, ry - rim * 0.5, rw + rim, rh + rim);
    } else {
      overlayCtx.fillStyle = "#111";
      const barW = Math.max(2, Math.round(2 * dpr));
      overlayCtx.fillRect(Math.round(cw * 0.5 - barW * 0.5), 0, barW, ch);
    }
  }

  for (const co of frame.callouts || []) {
    const pass = passes[co.passIdx] || passes[0];
    const p = projectToOverlay(co.anchor, pass, cw, ch, orbitYaw, orbitPitch);
    if (!p) continue;
    if (co.kind === 1) {
      // Shaking red/white-outlined "BZZZ" alert above oven timer (`v4/draw/kitchen.mjs:75-86`)
      const shakeX = Math.sin(co.phase * 58) * 3.5 * dpr;
      const shakeY = Math.cos(co.phase * 47) * 2.0 * dpr;
      const x = p.x + shakeX;
      const y = p.y - 16 * dpr + shakeY;
      overlayCtx.font = `900 ${Math.round(17 * dpr)}px system-ui, sans-serif`;
      overlayCtx.textAlign = "center";
      overlayCtx.textBaseline = "middle";
      overlayCtx.lineWidth = Math.max(3, 4.5 * dpr);
      overlayCtx.strokeStyle = "#fff";
      overlayCtx.strokeText("BZZZ", x, y);
      overlayCtx.fillStyle = "#e11d2a";
      overlayCtx.fillText("BZZZ", x, y);
    } else if (co.kind === 2) {
      // Centered split-straddling speech bubble (`v4/draw/speech.mjs:15-38`)
      const text = SPEECH_TEXTS[co.msgId] || "";
      if (!text) continue;
      const fontSize = Math.round(15 * dpr);
      overlayCtx.font = `600 ${fontSize}px system-ui, sans-serif`;
      const padX = 16 * dpr;
      const padY = 10 * dpr;
      const tw = overlayCtx.measureText(text).width;
      const bw = Math.min(cw - 24 * dpr, tw + padX * 2);
      const bh = fontSize + padY * 2;
      const bx = (cw - bw) * 0.5;
      const by = 16 * dpr;
      const r = 12 * dpr;
      const tipX = Math.max(24 * dpr, Math.min(cw - 24 * dpr, p.x));
      const tipY = Math.max(by + bh + 12 * dpr, Math.min(ch - 20 * dpr, p.y - 8 * dpr));
      const baseX = Math.max(bx + r + 18 * dpr, Math.min(bx + bw - r - 18 * dpr, tipX));

      overlayCtx.beginPath();
      overlayCtx.roundRect(bx, by, bw, bh, r);
      overlayCtx.fillStyle = "#fffef9";
      overlayCtx.fill();
      overlayCtx.lineWidth = Math.max(1.5, 2.2 * dpr);
      overlayCtx.strokeStyle = "#2b2b2b";
      overlayCtx.stroke();

      // Tail pointing down-left toward Wife's head
      overlayCtx.beginPath();
      overlayCtx.moveTo(baseX - 9 * dpr, by + bh - 1);
      overlayCtx.lineTo(tipX, tipY);
      overlayCtx.lineTo(baseX + 9 * dpr, by + bh - 1);
      overlayCtx.closePath();
      overlayCtx.fillStyle = "#fffef9";
      overlayCtx.fill();
      overlayCtx.beginPath();
      overlayCtx.moveTo(baseX - 9 * dpr, by + bh);
      overlayCtx.lineTo(tipX, tipY);
      overlayCtx.lineTo(baseX + 9 * dpr, by + bh);
      overlayCtx.stroke();

      overlayCtx.fillStyle = "#1e242c";
      overlayCtx.textAlign = "center";
      overlayCtx.textBaseline = "middle";
      overlayCtx.fillText(text, bx + bw * 0.5, by + bh * 0.5 + 0.5 * dpr, bw - padX);
    }
  }
  overlayCtx.restore();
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
  drawOverlay(frame);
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
