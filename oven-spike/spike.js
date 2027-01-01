// Synchronized 2-way compiled-Wasm runner: Cel-Shaded Thin WebGL2 (K3D1 binary) vs 2D Vector Canvas.
import { parseOutput, renderCommands } from "./canvas_protocol.mjs";
import { parseK3D1Frames } from "./k3d_decoder.mjs";
import { createWebGLRenderer } from "./webgl_renderer.mjs";
import { SOURCES } from "./sources.js";

const decoder = new TextDecoder("utf-8");

class WasiExit extends Error {
  constructor(code) {
    super(`WASI exit ${code}`);
    this.code = code;
  }
}

async function runWasm(url) {
  const resp = await fetch(url);
  if (!resp.ok) throw new Error(`fetch ${url} failed: ${resp.status}`);
  const bytes = await resp.arrayBuffer();
  const stdoutChunks = [];
  const stderrChunks = [];
  let memory = null;

  const imports = {
    wasi_snapshot_preview1: {
      fd_write(fd, iovsPtr, iovsLen, nwrittenPtr) {
        if (fd !== 1 && fd !== 2) return 8;
        const target = fd === 1 ? stdoutChunks : stderrChunks;
        const view = new DataView(memory.buffer);
        const mem = new Uint8Array(memory.buffer);
        let written = 0;
        for (let i = 0; i < iovsLen; i++) {
          const ptr = view.getUint32(iovsPtr + i * 8, true);
          const len = view.getUint32(iovsPtr + i * 8 + 4, true);
          target.push(mem.slice(ptr, ptr + len));
          written += len;
        }
        view.setUint32(nwrittenPtr, written, true);
        return 0;
      },
      proc_exit(code) {
        throw new WasiExit(code);
      },
    },
  };

  const t0 = performance.now();
  const { instance } = await WebAssembly.instantiate(bytes, imports);
  memory = instance.exports.memory;
  let status = 0;
  try {
    instance.exports._start();
  } catch (err) {
    if (err instanceof WasiExit) status = err.code;
    else throw err;
  }
  const execMs = performance.now() - t0;

  let total = 0;
  for (const c of stdoutChunks) total += c.length;
  const merged = new Uint8Array(total);
  let off = 0;
  for (const c of stdoutChunks) {
    merged.set(c, off);
    off += c.length;
  }
  let errTotal = 0;
  for (const c of stderrChunks) errTotal += c.length;
  const errBuf = new Uint8Array(errTotal);
  let errOff = 0;
  for (const c of stderrChunks) {
    errBuf.set(c, errOff);
    errOff += c.length;
  }
  return {
    status,
    wasmBytes: bytes.byteLength,
    outBytes: total,
    execMs,
    bytes: merged,
    stderr: decoder.decode(errBuf).trim(),
  };
}

function fmtMetrics(runRes, frameCount, decodeMs, wireLabel, extra) {
  const perFrame = (runRes.execMs / Math.max(1, frameCount)).toFixed(2);
  const wasmKb = (runRes.wasmBytes / 1024).toFixed(0);
  const outKb = (runRes.outBytes / 1024).toFixed(0);
  return `wasm: ${runRes.execMs.toFixed(1)} ms (${perFrame} ms/f) | decode: ${decodeMs.toFixed(1)} ms | bin: ${wasmKb} KB | ${wireLabel}: ${outKb} KB${extra}`;
}

// Source browser tabs
const tabsEl = document.getElementById("source-tabs");
const codeEl = document.getElementById("source-code");
function showSource(idx) {
  codeEl.textContent = SOURCES[idx].source;
  [...tabsEl.children].forEach((b, k) => b.classList.toggle("active", k === idx));
}
SOURCES.forEach((s, idx) => {
  const b = document.createElement("button");
  b.textContent = s.label;
  b.addEventListener("click", () => showSource(idx));
  tabsEl.appendChild(b);
});
if (SOURCES.length > 0) showSource(0);

const statusEl = document.getElementById("status");
const playBtn = document.getElementById("play-btn");
const prevBtn = document.getElementById("prev-btn");
const nextBtn = document.getElementById("next-btn");
const resetOrbitBtn = document.getElementById("reset-orbit-btn");
const frontOrbitBtn = document.getElementById("front-orbit-btn");
const scrubber = document.getElementById("scrubber");
const frameLabel = document.getElementById("frame-label");
const chkOutlines = document.getElementById("chk-outlines");
const chkCreases = document.getElementById("chk-creases");
const selShade = document.getElementById("sel-shade");

const glCanvas = document.getElementById("cv-gl");
const ctxVec = document.getElementById("cv-vec").getContext("2d");

function syncCanvasDpr() {
  const dpr = Math.max(1, window.devicePixelRatio || 1);
  const w = Math.round(480 * dpr);
  const h = Math.round(480 * dpr);
  if (glCanvas.width !== w || glCanvas.height !== h) {
    glCanvas.width = w;
    glCanvas.height = h;
  }
}
syncCanvasDpr();

async function boot() {
  const glRenderer = createWebGLRenderer(glCanvas);
  const [glRun, vecRun] = await Promise.all([
    runWasm("./oven_webgl.wasm"),
    runWasm("./oven_vector.wasm"),
  ]);
  if (glRun.status !== 0) {
    throw new Error(`oven_webgl.wasm exited ${glRun.status}: ${glRun.stderr}`);
  }
  if (vecRun.status !== 0) {
    throw new Error(`oven_vector.wasm exited ${vecRun.status}: ${vecRun.stderr}`);
  }

  const glParsed = parseK3D1Frames(glRun.bytes);
  const tVec0 = performance.now();
  const vecParsed = parseOutput(decoder.decode(vecRun.bytes));
  const vecDecodeMs = performance.now() - tVec0;

  const nFrames = Math.min(glParsed.frames.length, vecParsed.frames.length);
  scrubber.max = String(Math.max(0, nFrames - 1));

  const tris = glParsed.frames[0]?.triCount ?? 0;
  const lns = glParsed.frames[0]?.lineCount ?? 0;
  document.getElementById("metrics-gl").textContent = fmtMetrics(
    glRun, glParsed.frames.length, glParsed.decodeMs, "K3D1", ` | ${tris} tris, ${lns} lines/f`
  );
  document.getElementById("metrics-vec").textContent = fmtMetrics(vecRun, vecParsed.frames.length, vecDecodeMs, "text", "");
  statusEl.textContent = `Ready (${nFrames} synchronized frames)`;

  let cur = 0;
  let playing = true;
  let timer = null;
  let orbitYaw = 0;
  let orbitPitch = 0;

  function drawGL() {
    glRenderer.renderFrame(glParsed.frames[cur], {
      orbitYaw,
      orbitPitch,
      showOutlines: chkOutlines.checked,
      showCreases: chkCreases.checked,
      shadeMode: Number(selShade.value),
    });
  }

  function drawFrame(idx) {
    cur = ((idx % nFrames) + nFrames) % nFrames;
    drawGL();
    renderCommands(ctxVec, 400, 400, vecParsed.frames[cur].commands);
    scrubber.value = String(cur);
    frameLabel.textContent = `Frame ${cur + 1} / ${nFrames}`;
  }

  chkOutlines.addEventListener("change", drawGL);
  chkCreases.addEventListener("change", drawGL);
  selShade.addEventListener("change", drawGL);

  let dragging = false;
  let lastX = 0;
  let lastY = 0;
  glCanvas.addEventListener("pointerdown", (e) => {
    dragging = true;
    lastX = e.clientX;
    lastY = e.clientY;
    glCanvas.setPointerCapture(e.pointerId);
  });
  glCanvas.addEventListener("pointermove", (e) => {
    if (!dragging) return;
    orbitYaw -= (e.clientX - lastX) * 0.01;
    orbitPitch += (e.clientY - lastY) * 0.008;
    lastX = e.clientX;
    lastY = e.clientY;
    drawGL();
  });
  glCanvas.addEventListener("pointerup", () => { dragging = false; });
  glCanvas.addEventListener("pointercancel", () => { dragging = false; });
  resetOrbitBtn.addEventListener("click", () => {
    orbitYaw = 0;
    orbitPitch = 0;
    drawGL();
  });
  frontOrbitBtn.addEventListener("click", () => {
    orbitYaw = 1.65;
    orbitPitch = -0.10;
    drawGL();
  });

  function schedule() {
    if (!playing) return;
    const ms = vecParsed.frames[cur]?.durationMs ?? 90;
    timer = setTimeout(() => {
      drawFrame(cur + 1);
      schedule();
    }, ms);
  }

  playBtn.addEventListener("click", () => {
    playing = !playing;
    playBtn.textContent = playing ? "Pause" : "Play";
    if (timer) clearTimeout(timer);
    if (playing) schedule();
  });
  prevBtn.addEventListener("click", () => {
    playing = false;
    playBtn.textContent = "Play";
    if (timer) clearTimeout(timer);
    drawFrame(cur - 1);
  });
  nextBtn.addEventListener("click", () => {
    playing = false;
    playBtn.textContent = "Play";
    if (timer) clearTimeout(timer);
    drawFrame(cur + 1);
  });
  scrubber.addEventListener("input", () => {
    playing = false;
    playBtn.textContent = "Play";
    if (timer) clearTimeout(timer);
    drawFrame(Number(scrubber.value));
  });

  drawFrame(0);
  schedule();
}

boot().catch((err) => {
  statusEl.textContent = `Error: ${err.message}`;
  console.error(err);
});
