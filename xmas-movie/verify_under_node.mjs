// Headless Node.js verifier for the assembled target/xmas-movie-site/ bundle.
// Instantiates compiled `xmas_movie.wasm`, verifies `STATIC_BEGIN`..`STATIC_END`
// static layer retention, runs every single frame of Act 1 (`step(1/15)`), checks
// finite vertex/crease data, fade-in & fade-out alpha transitions, and `is_done() == 1`.

import fs from "node:fs";
import path from "node:path";
import { pathToFileURL } from "node:url";

const siteDir = process.argv[2];
if (!siteDir) {
  console.error("usage: node verify_under_node.mjs <site-dir>");
  process.exit(2);
}

const { instantiateKavaWasm } = await import(pathToFileURL(path.join(siteDir, "loader.mjs")).href);
const { VERTEX_STRIDE, isK3D1, createK3D1State, parseK3D1Stream, parseK3D1Records } = await import(
  pathToFileURL(path.join(siteDir, "k3d_decoder.mjs")).href
);

function assert(cond, msg) {
  if (!cond) {
    console.error("FAIL:", msg);
    process.exit(1);
  }
}

function checkFiniteVertexBuf(bytes, vertCount, label) {
  const dv = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  for (let v = 0; v < vertCount; v++) {
    const base = v * VERTEX_STRIDE;
    for (let f = 0; f < 6; f++) {
      const val = dv.getFloat32(base + f * 4, true);
      if (!Number.isFinite(val)) {
        assert(false, `${label} vert ${v} float ${f} is non-finite (${val})`);
      }
    }
  }
}

function checkFiniteFloat32(arr, label) {
  for (let i = 0; i < arr.length; i++) {
    if (!Number.isFinite(arr[i])) {
      assert(false, `${label}[${i}] is non-finite (${arr[i]})`);
    }
  }
}

const wasmBytes = fs.readFileSync(path.join(siteDir, "xmas_movie.wasm"));
const inst = await instantiateKavaWasm(wasmBytes);
assert(inst.boot.status === 0, `boot exited ${inst.boot.status}: ${inst.boot.stderr}`);
assert(inst.hasStep && inst.hasFrameCount && inst.hasTotalFrames, "missing step/frame_count/total_frames exports");
assert(isK3D1(inst.boot.stdout), "boot did not emit K3D1 stream");

const state = createK3D1State();
const boot = parseK3D1Stream(inst.boot.stdout, state);
assert(boot.frames.length === 1, `expected 1 boot frame, got ${boot.frames.length}`);
const f0 = boot.frames[0];
assert(f0.staticLayer !== null, "expected retained staticLayer from STATIC_BEGIN..STATIC_END");
assert(f0.staticLayer.opaqueVerts > 100, `staticLayer too small (${f0.staticLayer.opaqueVerts} verts)`);
assert(f0.dynamicTriCount > 100, `frame 0 dynamicTriCount too small (${f0.dynamicTriCount})`);
assert(f0.fade && f0.fade[3] > 0.9, `expected frame 0 to start faded in from black, got fade=${f0.fade}`);
checkFiniteVertexBuf(f0.staticLayer.opaque, f0.staticLayer.opaqueVerts, "staticLayer.opaque");
checkFiniteFloat32(f0.staticLayer.creases, "staticLayer.creases");

const totalFrames = inst.totalFrames();
assert(inst.frameCount() === 1, `expected boot frameCount 1, got ${inst.frameCount()}`);

const stepDt = 1 / 15;
let sawClear = false;
let sawFadeOut = false;
let firstDoneFrame = null;
let totalStepMs = 0;
let maxStepMs = 0;
let maxDynamicTris = f0.dynamicTriCount;
const staticId = f0.staticLayer.id;

for (let frameIdx = 1; frameIdx < totalFrames; frameIdx++) {
  const tick = inst.step(stepDt);
  totalStepMs += tick.execMs;
  if (tick.execMs > maxStepMs) maxStepMs = tick.execMs;
  const parsed = parseK3D1Records(tick.bytes, 0, state);
  assert(parsed.frames.length === 1, `frame ${frameIdx}: expected 1 K3D1 frame, got ${parsed.frames.length}`);
  const f = parsed.frames[0];
  assert(f.staticLayer && f.staticLayer.id === staticId, `frame ${frameIdx}: staticLayer id drifted`);
  assert(f.passes.length === 1, `frame ${frameIdx}: expected 1 viewport pass, got ${f.passes.length}`);
  assert(f.dynamicTriCount > 100, `frame ${frameIdx}: dynamicTriCount too small (${f.dynamicTriCount})`);
  if (f.dynamicTriCount > maxDynamicTris) maxDynamicTris = f.dynamicTriCount;
  if (frameIdx === 1 || frameIdx === Math.floor(totalFrames / 2) || frameIdx === totalFrames - 1) {
    checkFiniteVertexBuf(f.opaque, f.opaqueVerts, `frame ${frameIdx}.opaque`);
    checkFiniteVertexBuf(f.trans, f.transVerts, `frame ${frameIdx}.trans`);
    checkFiniteFloat32(f.creases, `frame ${frameIdx}.creases`);
  }
  const fadeAlpha = f.fade ? f.fade[3] : 0;
  if (fadeAlpha === 0) sawClear = true;
  if (sawClear && fadeAlpha > 0.5) sawFadeOut = true;
  if (firstDoneFrame === null && typeof inst.exports.is_done === "function") {
    if (Number(inst.exports.is_done()) === 1) {
      firstDoneFrame = frameIdx + 1;
    }
  }
}

assert(inst.frameCount() === totalFrames, `expected final frameCount ${totalFrames}, got ${inst.frameCount()}`);
assert(sawClear, "movie never cleared fade-in");
assert(sawFadeOut, "movie never reached fade-out");
assert(firstDoneFrame !== null, `Act 1 did not reach MovieDone within ${totalFrames} frames`);

const avgMs = totalStepMs / Math.max(1, totalFrames - 1);
console.log(
  `ok xmas_movie.wasm (${Math.round(wasmBytes.byteLength / 1024)} KB): ${totalFrames} frames verified ` +
    `(MovieDone at frame ${firstDoneFrame}, static=${Math.round(f0.staticLayer.opaqueVerts / 3)} tris, ` +
    `max_dyn=${maxDynamicTris} tris, avg_step=${avgMs.toFixed(2)} ms, max_step=${maxStepMs.toFixed(2)} ms)`
);
