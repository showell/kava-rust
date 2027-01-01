// Verifies compiled K3D1 binary WebGL2 Wasm and Vector Canvas Wasm under Node.js.
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

const siteDir = process.argv[2];
if (!siteDir) {
  console.error("usage: node verify_under_node.mjs SITE_DIR");
  process.exit(2);
}

const { parseOutput } = await import(pathToFileURL(join(siteDir, "canvas_protocol.mjs")).href);
const { isK3D1, parseK3D1Frames, VERTEX_STRIDE } = await import(
  pathToFileURL(join(siteDir, "k3d_decoder.mjs")).href
);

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
  const out = Buffer.concat(chunks);
  return { ms, bytes: bytes.length, out };
}

function checkMeshVerts(buf, verts, label) {
  if (buf.byteLength !== verts * VERTEX_STRIDE) {
    throw new Error(`${label}: byteLength ${buf.byteLength} != ${verts * VERTEX_STRIDE}`);
  }
  const dv = new DataView(buf.buffer, buf.byteOffset, buf.byteLength);
  for (let i = 0; i < verts; i++) {
    const off = i * VERTEX_STRIDE;
    for (let k = 0; k < 6; k++) {
      if (!Number.isFinite(dv.getFloat32(off + k * 4, true))) {
        throw new Error(`${label}: non-finite float at vert ${i} field ${k}`);
      }
    }
  }
}

const glRun = await runWasmFile(join(siteDir, "oven_webgl.wasm"));
const glBytes = new Uint8Array(glRun.out.buffer, glRun.out.byteOffset, glRun.out.byteLength);
if (!isK3D1(glBytes)) {
  throw new Error("oven_webgl: stdout missing K3D1 magic header");
}
const glParsed = parseK3D1Frames(glBytes);
if (glParsed.frames.length !== 34) {
  throw new Error(`oven_webgl: expected 34 frames, got ${glParsed.frames.length}`);
}
let maxPuffs = 0;
for (let k = 0; k < glParsed.frames.length; k++) {
  const f = glParsed.frames[k];
  if (f.opaqueVerts === 0 || f.outlinedVerts === 0 || f.creaseVerts === 0) {
    throw new Error(`oven_webgl frame ${k}: empty mesh or crease buffer`);
  }
  checkMeshVerts(f.opaque, f.opaqueVerts, `frame ${k} opaque`);
  checkMeshVerts(f.outlined, f.outlinedVerts, `frame ${k} outlined`);
  checkMeshVerts(f.trans, f.transVerts, `frame ${k} trans`);
  if (!f.creases.every(Number.isFinite)) {
    throw new Error(`oven_webgl frame ${k}: non-finite crease buffer`);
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
const vecText = vec.out.toString("utf8");
const vecParsed = parseOutput(vecText);
if (vecParsed.frames.length !== 34) {
  throw new Error(`oven_vector: expected 34 frames, got ${vecParsed.frames.length}`);
}

console.log(
  `ok oven-spike K3D1 verified under node (34 frames each): ` +
    `webgl=${glRun.ms.toFixed(1)}ms (${(glRun.ms / 34).toFixed(2)} ms/f, decode=${glParsed.decodeMs.toFixed(1)}ms, ` +
    `K3D1=${(glBytes.byteLength / 1024).toFixed(0)} KB, ` +
    `${glParsed.frames[0].triCount} tris + ${glParsed.frames[0].lineCount} creases/f, peak ${maxPuffs} puffs), ` +
    `vector=${vec.ms.toFixed(1)}ms (${(vecText.length / 1024).toFixed(0)} KB)`
);
