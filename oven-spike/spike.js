// Synchronized 3-way compiled-Wasm runner: Thin WebGL2 vs Kava 2x2 SSAA Z-Buffer vs 2D Vector Canvas.
import { parseOutput, renderCommands } from "./canvas_protocol.mjs";
import { parseMeshFrames, createWebGLRenderer } from "./webgl_renderer.mjs";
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
  return {
    status,
    wasmBytes: bytes.byteLength,
    outBytes: total,
    execMs,
    text: decoder.decode(merged),
  };
}

export function parsePixelFrames(text) {
  const t0 = performance.now();
  const frames = [];
  const lines = text.split("\n");
  let i = 0;
  while (i < lines.length) {
    const line = lines[i++];
    if (!line.startsWith("pixels ")) continue;
    const parts = line.split(" ");
    const w = Number(parts[1]);
    const h = Number(parts[2]);
    const buf = new Uint8ClampedArray(w * h * 4);
    let px = 0;
    while (i < lines.length) {
      const rl = lines[i++];
      if (rl === "pixels_end") break;
      const sp = rl.indexOf(" ");
      if (sp <= 0) continue;
      const rgb = Number(rl.slice(0, sp));
      const count = Number(rl.slice(sp + 1));
      const r = (rgb >> 16) & 255;
      const g = (rgb >> 8) & 255;
      const b = rgb & 255;
      let end = px + count;
      if (end > w * h) end = w * h;
      while (px < end) {
        const o = px * 4;
        buf[o] = r;
        buf[o + 1] = g;
        buf[o + 2] = b;
        buf[o + 3] = 255;
        px++;
      }
    }
    let durationMs = 85;
    if (i < lines.length && lines[i].startsWith("frame ")) {
      durationMs = Math.max(16, Math.min(5000, Number(lines[i].slice(6)) || 85));
      i++;
    }
    frames.push({ w, h, rgba: buf, durationMs });
  }
  return { frames, decodeMs: performance.now() - t0 };
}

function fmtMetrics(runRes, frameCount, decodeMs, extra) {
  const perFrame = (runRes.execMs / Math.max(1, frameCount)).toFixed(1);
  const wasmKb = (runRes.wasmBytes / 1024).toFixed(0);
  const outKb = (runRes.outBytes / 1024).toFixed(0);
  return `wasm: ${runRes.execMs.toFixed(0)} ms (${perFrame} ms/f) | decode: ${decodeMs.toFixed(0)} ms | out: ${outKb} KB | bin: ${wasmKb} KB${extra}`;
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
const scrubber = document.getElementById("scrubber");
const frameLabel = document.getElementById("frame-label");

const glCanvas = document.getElementById("cv-gl");
const ctxZ2 = document.getElementById("cv-z2").getContext("2d");
const ctxVec = document.getElementById("cv-vec").getContext("2d");

async function boot() {
  const glRenderer = createWebGLRenderer(glCanvas);
  const [glRun, z2Run, vecRun] = await Promise.all([
    runWasm("./oven_webgl.wasm"),
    runWasm("./oven_zbuf_2x.wasm"),
    runWasm("./oven_vector.wasm"),
  ]);

  const glParsed = parseMeshFrames(glRun.text);
  const z2Parsed = parsePixelFrames(z2Run.text);
  const tVec0 = performance.now();
  const vecParsed = parseOutput(vecRun.text);
  const vecDecodeMs = performance.now() - tVec0;

  const nFrames = Math.min(glParsed.frames.length, z2Parsed.frames.length, vecParsed.frames.length);
  scrubber.max = String(Math.max(0, nFrames - 1));

  const tris = glParsed.frames[0]?.triCount ?? 0;
  document.getElementById("metrics-gl").textContent = fmtMetrics(
    glRun, glParsed.frames.length, glParsed.decodeMs, ` | ${tris} tris/f`
  );
  document.getElementById("metrics-z2").textContent = fmtMetrics(z2Run, z2Parsed.frames.length, z2Parsed.decodeMs, "");
  document.getElementById("metrics-vec").textContent = fmtMetrics(vecRun, vecParsed.frames.length, vecDecodeMs, "");
  statusEl.textContent = `Ready (${nFrames} synchronized frames — drag WebGL canvas to orbit)`;

  const imgZ2 = z2Parsed.frames.map((f) => new ImageData(f.rgba, f.w, f.h));

  let cur = 0;
  let playing = true;
  let timer = null;
  let orbitYaw = 0;
  let orbitPitch = 0;

  function drawGL() {
    glRenderer.renderFrame(glParsed.frames[cur], orbitYaw, orbitPitch);
  }

  function drawFrame(idx) {
    cur = ((idx % nFrames) + nFrames) % nFrames;
    drawGL();
    ctxZ2.putImageData(imgZ2[cur], 0, 0);
    renderCommands(ctxVec, 400, 400, vecParsed.frames[cur].commands);
    scrubber.value = String(cur);
    frameLabel.textContent = `Frame ${cur + 1} / ${nFrames}`;
  }

  // Interactive drag-to-orbit on WebGL2 canvas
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
