// Automated Node.js verifier for the compiled-Wasm xmas-viewer bundle.
// Instantiates target/xmas-card-site/xmas_card.wasm directly under Node's Wasm
// runtime, checks byte-exact parity against native x86 reference output,
// validates all 36 frames and draw commands, and verifies sources.js completeness.

import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [siteArg, refOutArg] = process.argv.slice(2);
if (!siteArg || !refOutArg) {
  console.error("usage: node xmas-viewer/verify_under_node.mjs <site-dir> <ref-out-file>");
  process.exit(2);
}

const siteDir = resolve(siteArg);
const { parseOutput } = await import(pathToFileURL(join(siteDir, "canvas_protocol.mjs")).href);
const { SOURCES } = await import(pathToFileURL(join(siteDir, "sources.js")).href);

const wasmBytes = readFileSync(join(siteDir, "xmas_card.wasm"));
const refOut = readFileSync(resolve(refOutArg), "utf8");
const decoder = new TextDecoder("utf-8");

class WasiExit extends Error {
  constructor(code) {
    super(`WASI exit ${code}`);
    this.code = code;
  }
}

const chunks = [];
const errChunks = [];
let memory = null;
const t0 = performance.now();
const { instance } = await WebAssembly.instantiate(wasmBytes, {
  wasi_snapshot_preview1: {
    fd_write(fd, iovsPtr, iovsLen, nwrittenPtr) {
      if (fd !== 1 && fd !== 2) return 8;
      const target = fd === 1 ? chunks : errChunks;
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
});
memory = instance.exports.memory;

let status = 0;
try {
  instance.exports._start();
} catch (err) {
  if (err instanceof WasiExit) status = err.code;
  else throw err;
}
const execMs = performance.now() - t0;

if (status !== 0 || errChunks.length > 0) {
  console.error(`FAIL xmas_card.wasm exited with status ${status}, stderr chunks=${errChunks.length}`);
  process.exit(1);
}

let total = 0;
for (const c of chunks) total += c.length;
const merged = new Uint8Array(total);
let off = 0;
for (const c of chunks) {
  merged.set(c, off);
  off += c.length;
}
const wasmOut = decoder.decode(merged);

if (wasmOut !== refOut) {
  console.error(`FAIL xmas_card.wasm output differs from native x86 reference (${wasmOut.length} B vs ${refOut.length} B)`);
  process.exit(1);
}

const parsed = parseOutput(wasmOut);
if (!parsed.drew || parsed.frames.length !== 36) {
  console.error(`FAIL expected 36 frames, got ${parsed.frames.length}`);
  process.exit(1);
}
if (parsed.consoleText.length !== 0) {
  console.error(`FAIL unexpected console text: ${JSON.stringify(parsed.consoleText.slice(0, 120))}`);
  process.exit(1);
}

for (let fi = 0; fi < parsed.frames.length; fi++) {
  const f = parsed.frames[fi];
  if (f.commands.length === 0) {
    console.error(`FAIL frame ${fi} has 0 commands`);
    process.exit(1);
  }
  for (const cmd of f.commands) {
    if (cmd.kind === "stroke" && !Number.isFinite(cmd.width)) {
      throw new Error(`frame ${fi}: non-finite stroke width`);
    }
    if (
      cmd.kind === "line" &&
      (!Number.isFinite(cmd.x1) || !Number.isFinite(cmd.y1) || !Number.isFinite(cmd.x2) || !Number.isFinite(cmd.y2))
    ) {
      throw new Error(`frame ${fi}: non-finite line coordinate`);
    }
    if (
      cmd.kind === "circle" &&
      (!Number.isFinite(cmd.cx) || !Number.isFinite(cmd.cy) || !Number.isFinite(cmd.r))
    ) {
      throw new Error(`frame ${fi}: non-finite circle`);
    }
    if (cmd.kind === "polygon" && !cmd.coords.every(Number.isFinite)) {
      throw new Error(`frame ${fi}: non-finite polygon`);
    }
  }
}

if (SOURCES.length !== 7) {
  console.error(`FAIL expected 7 Kava source entries in sources.js, got ${SOURCES.length}`);
  process.exit(1);
}
for (const s of SOURCES) {
  if (!s.id || !s.path || !s.source || s.source.length < 40) {
    console.error(`FAIL invalid source entry: ${JSON.stringify(s.id)}`);
    process.exit(1);
  }
}

console.log(
  `ok xmas-card verified under node: xmas_card.wasm (${(wasmBytes.byteLength / 1024).toFixed(1)} KB, ${execMs.toFixed(1)} ms), ${parsed.frames.length} frames, ${parsed.commands.length} draw cmds, byte-exact with native x86, ${SOURCES.length} Kava sources`
);
