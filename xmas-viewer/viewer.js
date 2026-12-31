// Read-only compiled-Wasm animation viewer & multi-module Kava source browser.
// Executes ahead-of-time compiled WASI xmas_card.wasm directly (no VM).

import { parseOutput, renderCommands } from "./canvas_protocol.mjs";
import { SOURCES } from "./sources.js";

const decoder = new TextDecoder("utf-8");

class WasiExit extends Error {
  constructor(code) {
    super(`WASI exit ${code}`);
    this.code = code;
  }
}

async function runCompiledWasm(wasmBytes) {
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
  const { instance } = await WebAssembly.instantiate(wasmBytes, imports);
  memory = instance.exports.memory;

  let status = 0;
  try {
    instance.exports._start();
  } catch (err) {
    if (err instanceof WasiExit) {
      status = err.code;
    } else {
      throw err;
    }
  }
  const execMs = performance.now() - t0;

  function mergeChunks(list) {
    let total = 0;
    for (const c of list) total += c.length;
    const merged = new Uint8Array(total);
    let off = 0;
    for (const c of list) {
      merged.set(c, off);
      off += c.length;
    }
    return decoder.decode(merged);
  }
  return { status, text: mergeChunks(stdoutChunks), stderr: mergeChunks(stderrChunks), execMs };
}

// --- Kava Syntax Highlighter & Symbol Indexer ---

const KEYWORDS = new Set([
  "import", "enum", "record", "function", "const", "let",
  "if", "else", "while", "for", "of", "match", "return",
  "break", "continue", "and", "or", "not", "void", "expect",
]);
const BUILTIN_TYPES = new Set(["f64", "i64", "i32", "u64", "u32", "u8", "string"]);

function escapeHtml(s) {
  return s
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;")
    .replaceAll("'", "&#39;");
}

const MODULE_IDS = new Set(SOURCES.map((s) => s.id));

function highlightLine(line) {
  const impMatch = /^(\s*)(import)(\s+)([a-z][a-z0-9_]*)(;.*)$/.exec(line);
  if (impMatch && MODULE_IDS.has(impMatch[4])) {
    const [, lead, kw, sp, modName, rest] = impMatch;
    return (
      escapeHtml(lead) +
      `<span class="tok-kw">${kw}</span>` +
      escapeHtml(sp) +
      `<span class="tok-mod" data-jump-mod="${modName}">${modName}</span>` +
      highlightCodeSegment(rest)
    );
  }
  return highlightCodeSegment(line);
}

function highlightCodeSegment(line) {
  let out = "";
  let i = 0;
  const n = line.length;
  while (i < n) {
    const ch = line[i];
    if (ch === "/" && i + 1 < n && line[i + 1] === "/") {
      out += `<span class="tok-com">${escapeHtml(line.slice(i))}</span>`;
      break;
    }
    if (ch === '"') {
      let j = i + 1;
      while (j < n && line[j] !== '"') {
        if (line[j] === "\\" && j + 1 < n) j += 2;
        else j += 1;
      }
      if (j < n) j += 1;
      out += `<span class="tok-str">${escapeHtml(line.slice(i, j))}</span>`;
      i = j;
      continue;
    }
    if (/[0-9]/.test(ch)) {
      let j = i + 1;
      while (j < n && /[0-9.]/.test(line[j])) j += 1;
      out += `<span class="tok-num">${escapeHtml(line.slice(i, j))}</span>`;
      i = j;
      continue;
    }
    if (/[A-Za-z_]/.test(ch)) {
      let j = i + 1;
      while (j < n && /[A-Za-z0-9_]/.test(line[j])) j += 1;
      const word = line.slice(i, j);
      if (KEYWORDS.has(word)) {
        out += `<span class="tok-kw">${word}</span>`;
      } else if (BUILTIN_TYPES.has(word)) {
        out += `<span class="tok-ty">${word}</span>`;
      } else if (MODULE_IDS.has(word) && j < n && line[j] === ".") {
        out += `<span class="tok-mod" data-jump-mod="${word}">${word}</span>`;
      } else {
        out += escapeHtml(word);
      }
      i = j;
      continue;
    }
    out += escapeHtml(ch);
    i += 1;
  }
  return out;
}

function indexFile(entry) {
  const lines = entry.source.replace(/\n$/, "").split("\n");
  const imports = [];
  const symbols = [];
  for (let i = 0; i < lines.length; i++) {
    const l = lines[i];
    const imp = /^\s*import\s+([a-z][a-z0-9_]*)\s*;/.exec(l);
    if (imp) imports.push(imp[1]);
    const rec = /^\s*record\s+([A-Za-z][A-Za-z0-9_]*)/.exec(l);
    if (rec) symbols.push({ kind: "rec", name: rec[1], line: i + 1 });
    const enm = /^\s*enum\s+([A-Za-z][A-Za-z0-9_]*)/.exec(l);
    if (enm) symbols.push({ kind: "enum", name: enm[1], line: i + 1 });
    const fn = /^\s*function\s+([A-Za-z][A-Za-z0-9_]*)\s*\(/.exec(l);
    if (fn) symbols.push({ kind: "fn", name: fn[1], line: i + 1 });
  }
  return { lines, imports, symbols };
}

// --- Source Browser UI ---

const tabsEl = document.getElementById("tabs");
const filePathEl = document.getElementById("file-path");
const fileLinesEl = document.getElementById("file-lines");
const fileDescEl = document.getElementById("file-desc");
const importChipsEl = document.getElementById("import-chips");
const symbolChipsEl = document.getElementById("symbol-chips");
const codeScrollEl = document.getElementById("code-scroll");
const codeTableEl = document.getElementById("code-table");

const indexed = new Map();
for (const entry of SOURCES) {
  indexed.set(entry.id, { entry, ...indexFile(entry) });
}

function selectFile(id, pushHash = true, highlightLineNo = 0) {
  if (!indexed.has(id)) return;
  const targetHash = `#file=${id}`;
  if (window.location.hash !== targetHash) {
    if (pushHash) {
      history.pushState(null, "", targetHash);
    } else {
      history.replaceState(null, "", targetHash);
    }
  }
  for (const btn of tabsEl.querySelectorAll(".tab")) {
    const isAct = btn.dataset.id === id;
    btn.classList.toggle("active", isAct);
    btn.setAttribute("aria-selected", isAct ? "true" : "false");
  }
  const info = indexed.get(id);
  filePathEl.textContent = info.entry.path;
  fileLinesEl.textContent = `${info.lines.length} lines`;
  fileDescEl.textContent = info.entry.description;

  importChipsEl.innerHTML = "";
  if (info.imports.length > 0) {
    const lbl = document.createElement("span");
    lbl.className = "chip-label";
    lbl.textContent = "Imports:";
    importChipsEl.appendChild(lbl);
    for (const mod of info.imports) {
      const b = document.createElement("button");
      b.type = "button";
      b.className = "chip imp";
      b.textContent = mod;
      b.addEventListener("click", () => selectFile(mod));
      importChipsEl.appendChild(b);
    }
  }

  symbolChipsEl.innerHTML = "";
  if (info.symbols.length > 0) {
    const lbl = document.createElement("span");
    lbl.className = "chip-label";
    lbl.textContent = "Symbols:";
    symbolChipsEl.appendChild(lbl);
    for (const sym of info.symbols) {
      const b = document.createElement("button");
      b.type = "button";
      b.className = `chip sym-${sym.kind}`;
      b.textContent = sym.kind === "fn" ? `${sym.name}()` : sym.name;
      b.title = `Jump to line ${sym.line}`;
      b.addEventListener("click", () => scrollToLine(sym.line));
      symbolChipsEl.appendChild(b);
    }
  }

  const rows = [];
  for (let i = 0; i < info.lines.length; i++) {
    const ln = i + 1;
    const hl = ln === highlightLineNo ? ' class="hl"' : "";
    rows.push(
      `<tr data-line="${ln}"${hl}><td class="ln">${ln}</td><td class="src">${highlightLine(info.lines[i])}</td></tr>`
    );
  }
  codeTableEl.innerHTML = rows.join("");
  if (highlightLineNo > 0) {
    scrollToLine(highlightLineNo);
  } else {
    codeScrollEl.scrollTop = 0;
  }
}

function scrollToLine(lineNo) {
  for (const prev of codeTableEl.querySelectorAll("tr.hl")) {
    prev.classList.remove("hl");
  }
  const row = codeTableEl.querySelector(`tr[data-line="${lineNo}"]`);
  if (row) {
    row.classList.add("hl");
    row.scrollIntoView({ block: "center", behavior: "smooth" });
  }
}

codeTableEl.addEventListener("click", (ev) => {
  const target = ev.target;
  if (target instanceof HTMLElement && target.dataset.jumpMod) {
    selectFile(target.dataset.jumpMod);
  }
});

for (const entry of SOURCES) {
  const btn = document.createElement("button");
  btn.type = "button";
  btn.className = "tab";
  btn.setAttribute("role", "tab");
  btn.dataset.id = entry.id;
  btn.innerHTML = `${escapeHtml(entry.label)}<span class="role">${escapeHtml(entry.role)}</span>`;
  btn.addEventListener("click", () => selectFile(entry.id));
  tabsEl.appendChild(btn);
}

function selectFromHash() {
  const hashMatch = /^#file=([a-z0-9_]+)$/.exec(window.location.hash);
  selectFile(hashMatch && indexed.has(hashMatch[1]) ? hashMatch[1] : SOURCES[0].id, false);
}
window.addEventListener("hashchange", selectFromHash);
selectFromHash();

// --- Compiled-Wasm Animation Stage ---

const canvas = document.getElementById("stage");
const pen = canvas.getContext("2d");
const playBtn = document.getElementById("play-btn");
const prevBtn = document.getElementById("prev-btn");
const nextBtn = document.getElementById("next-btn");
const scrubber = document.getElementById("scrubber");
const frameLabel = document.getElementById("frame-label");
const speedSel = document.getElementById("speed");
const statSize = document.getElementById("stat-size");
const statExec = document.getElementById("stat-exec");
const statFrames = document.getElementById("stat-frames");
const statCmds = document.getElementById("stat-cmds");
const statusErr = document.getElementById("status-err");

let frames = [];
let frameIdx = 0;
let playing = true;
let speed = 1;
let lastSwapMs = 0;
let rafId = 0;

function showFrame(idx) {
  if (frames.length === 0) return;
  frameIdx = ((idx % frames.length) + frames.length) % frames.length;
  renderCommands(pen, canvas.width, canvas.height, frames[frameIdx].commands);
  scrubber.value = String(frameIdx);
  frameLabel.textContent = `Frame ${frameIdx + 1} / ${frames.length}`;
}

function scheduleTick() {
  if (rafId === 0 && playing && frames.length > 1) {
    rafId = requestAnimationFrame(tick);
  }
}

function stopTick() {
  if (rafId !== 0) {
    cancelAnimationFrame(rafId);
    rafId = 0;
  }
}

function tick(now) {
  rafId = 0;
  if (!playing || frames.length <= 1) return;
  const dur = (frames[frameIdx].durationMs || 55) / speed;
  if (now - lastSwapMs >= dur) {
    lastSwapMs = now;
    showFrame(frameIdx + 1);
  }
  scheduleTick();
}

playBtn.addEventListener("click", () => {
  playing = !playing;
  playBtn.textContent = playing ? "Pause" : "Play";
  if (playing) {
    lastSwapMs = performance.now();
    scheduleTick();
  } else {
    stopTick();
  }
});
prevBtn.addEventListener("click", () => {
  playing = false;
  stopTick();
  playBtn.textContent = "Play";
  showFrame(frameIdx - 1);
});
nextBtn.addEventListener("click", () => {
  playing = false;
  stopTick();
  playBtn.textContent = "Play";
  showFrame(frameIdx + 1);
});
scrubber.addEventListener("input", () => {
  playing = false;
  stopTick();
  playBtn.textContent = "Play";
  showFrame(Number(scrubber.value));
});
speedSel.addEventListener("change", () => {
  speed = Number(speedSel.value) || 1;
});

async function boot() {
  try {
    const resp = await fetch("./xmas_card.wasm");
    if (!resp.ok) throw new Error(`HTTP ${resp.status} fetching xmas_card.wasm`);
    const wasmBytes = new Uint8Array(await resp.arrayBuffer());
    statSize.textContent = `${(wasmBytes.byteLength / 1024).toFixed(1)} KB`;

    const res = await runCompiledWasm(wasmBytes);
    if (res.status !== 0) {
      const detail = res.stderr.trim() ? `: ${res.stderr.trim()}` : "";
      throw new Error(`xmas_card.wasm exited with status ${res.status}${detail}`);
    }
    const parsed = parseOutput(res.text);
    if (!parsed.drew || parsed.frames.length === 0) {
      throw new Error("xmas_card.wasm emitted no canvas frames");
    }

    frames = parsed.frames;
    scrubber.max = String(frames.length - 1);
    statExec.textContent = `${res.execMs.toFixed(1)} ms`;
    statFrames.textContent = String(frames.length);
    statCmds.textContent = parsed.commands.length.toLocaleString();

    showFrame(0);
    lastSwapMs = performance.now();
    scheduleTick();
  } catch (err) {
    statusErr.style.display = "block";
    statusErr.textContent = `Error: ${err instanceof Error ? err.message : String(err)}`;
    frameLabel.textContent = "Error";
  }
}

boot();
