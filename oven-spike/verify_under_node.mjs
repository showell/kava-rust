// Verifies all three compiled Wasm bundles in target/oven-spike-site/ under Node.js.
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

const siteDir = process.argv[2];
if (!siteDir) {
  console.error("usage: node verify_under_node.mjs SITE_DIR");
  process.exit(2);
}

const { parseOutput } = await import(pathToFileURL(join(siteDir, "canvas_protocol.mjs")).href);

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

function verifyRlePixels(label, text, expectFrames) {
  const lines = text.split("\n");
  let frames = 0;
  let i = 0;
  while (i < lines.length) {
    const line = lines[i++];
    if (!line.startsWith("pixels ")) continue;
    const [, ws, hs] = line.split(" ");
    const w = Number(ws), h = Number(hs);
    if (w !== 400 || h !== 400) throw new Error(`${label}: unexpected dims ${w}x${h}`);
    let px = 0;
    while (i < lines.length) {
      const rl = lines[i++];
      if (rl === "pixels_end") break;
      const sp = rl.indexOf(" ");
      const rgb = Number(rl.slice(0, sp));
      const count = Number(rl.slice(sp + 1));
      if (!Number.isInteger(rgb) || rgb < 0 || rgb > 0xffffff || !Number.isInteger(count) || count <= 0) {
        throw new Error(`${label}: malformed RLE run "${rl}"`);
      }
      px += count;
    }
    if (px !== w * h) throw new Error(`${label} frame ${frames}: got ${px} pixels, expected ${w * h}`);
    frames++;
  }
  if (frames !== expectFrames) throw new Error(`${label}: got ${frames} frames, expected ${expectFrames}`);
  return frames;
}

const vec = await runWasmFile(join(siteDir, "oven_vector.wasm"));
const vecParsed = parseOutput(vec.text);
if (vecParsed.frames.length !== 34) {
  throw new Error(`oven_vector: expected 34 frames, got ${vecParsed.frames.length}`);
}

const z1 = await runWasmFile(join(siteDir, "oven_zbuf_1x.wasm"));
verifyRlePixels("oven_zbuf_1x", z1.text, 34);

const z2 = await runWasmFile(join(siteDir, "oven_zbuf_2x.wasm"));
verifyRlePixels("oven_zbuf_2x", z2.text, 34);

console.log(
  `ok oven-spike verified under node (34 frames each): ` +
    `vector=${vec.ms.toFixed(0)}ms (${(vec.text.length / 1024).toFixed(0)} KB), ` +
    `zbuf_1x=${z1.ms.toFixed(0)}ms (${(z1.ms / 34).toFixed(1)} ms/f, ${(z1.text.length / 1024).toFixed(0)} KB), ` +
    `zbuf_2x=${z2.ms.toFixed(0)}ms (${(z2.ms / 34).toFixed(1)} ms/f, ${(z2.text.length / 1024).toFixed(0)} KB)`
);
