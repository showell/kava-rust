// Verifies compiled WebGL2 3D mesh Wasm and Vector Canvas Wasm under Node.js.
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

const siteDir = process.argv[2];
if (!siteDir) {
  console.error("usage: node verify_under_node.mjs SITE_DIR");
  process.exit(2);
}

const { parseOutput } = await import(pathToFileURL(join(siteDir, "canvas_protocol.mjs")).href);
const { parseMeshFrames } = await import(pathToFileURL(join(siteDir, "webgl_renderer.mjs")).href);

class WasiExit extends Error {
  constructor(code) {
    super(`WASI exit ${code}`);
    this.code = code;
  }
}

async function runWasmFile(filePath) {
  const bytes = readFileSync(filePath);
  const chunks = [];
  let memory = null;
  const t0 = performance.now();
  const { instance } = await WebAssembly.instantiate(bytes, {
    wasi_snapshot_preview1: {
      fd_write(fd, iovsPtr, iovsLen, nwrittenPtr) {
        if (fd !== 1 && fd !== 2) return 8;
        const view = new DataView(memory.buffer);
        const mem = new Uint8Array(memory.buffer);
        let written = 0;
        for (let i = 0; i < iovsLen; i++) {
          const ptr = view.getUint32(iovsPtr + i * 8, true);
          const len = view.getUint32(iovsPtr + i * 8 + 4, true);
          if (fd === 1) chunks.push(mem.slice(ptr, ptr + len));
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
  const ms = performance.now() - t0;
  if (status !== 0) throw new Error(`${filePath} exited ${status}`);
  const text = Buffer.concat(chunks).toString("utf8");
  return { ms, bytes: bytes.length, text };
}

const glRun = await runWasmFile(join(siteDir, "oven_webgl.wasm"));
const glParsed = parseMeshFrames(glRun.text);
if (glParsed.frames.length !== 34) {
  throw new Error(`oven_webgl: expected 34 frames, got ${glParsed.frames.length}`);
}
let maxPuffs = 0;
for (let k = 0; k < glParsed.frames.length; k++) {
  const f = glParsed.frames[k];
  if (
    f.opaque.length === 0 ||
    f.outlined.length === 0 ||
    f.creases.length === 0 ||
    !f.opaque.every(Number.isFinite) ||
    !f.outlined.every(Number.isFinite) ||
    !f.creases.every(Number.isFinite) ||
    !f.trans.every(Number.isFinite)
  ) {
    throw new Error(`oven_webgl frame ${k}: non-finite or empty mesh buffer`);
  }
  for (const p of f.puffs) {
    if (
      !Number.isFinite(p.x) || !Number.isFinite(p.y) || !Number.isFinite(p.z) ||
      !Number.isFinite(p.rad) || p.rad <= 0 ||
      !Number.isFinite(p.a) || p.a <= 0
    ) {
      throw new Error(`oven_webgl frame ${k}: invalid puff ${JSON.stringify(p)}`);
    }
  }
  if (f.puffs.length > maxPuffs) maxPuffs = f.puffs.length;
}
if (maxPuffs < 10) {
  throw new Error(`oven_webgl: expected rich steam puffs (>= 10 peak), got ${maxPuffs}`);
}

const vec = await runWasmFile(join(siteDir, "oven_vector.wasm"));
const vecParsed = parseOutput(vec.text);
if (vecParsed.frames.length !== 34) {
  throw new Error(`oven_vector: expected 34 frames, got ${vecParsed.frames.length}`);
}

console.log(
  `ok oven-spike verified under node (34 frames each): ` +
    `webgl=${glRun.ms.toFixed(0)}ms (${(glRun.ms / 34).toFixed(1)} ms/f, decode=${glParsed.decodeMs.toFixed(0)}ms, ` +
    `${glParsed.frames[0].triCount} tris + ${glParsed.frames[0].lineCount} creases/f, peak ${maxPuffs} puffs), ` +
    `vector=${vec.ms.toFixed(0)}ms (${(vec.text.length / 1024).toFixed(0)} KB)`
);
