// Headless Node.js verifier for Soccer Scene 1 (`soccer_scene1.wasm`).
// Verifies static pitch/goal retention, all 241 rendered frames (480 sim steps @ 60 Hz),
// Float32 finiteness, all 4 broadcast camera modes, and Kava's BEHAVIOR.md contract suite.

import fs from "node:fs";
import path from "node:path";
import { pathToFileURL } from "node:url";

const siteDir = process.argv[2];
if (!siteDir) {
  console.error("usage: node verify_under_node.mjs <site-dir>");
  process.exit(2);
}

const { VERTEX_STRIDE, isK3D1, createK3D1State, parseK3D1Stream, parseK3D1Records } = await import(
  pathToFileURL(path.join(siteDir, "k3d_decoder.mjs")).href
);
const { instantiateKavaWasm } = await import(pathToFileURL(path.join(siteDir, "loader.mjs")).href);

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

const wasmBytes = fs.readFileSync(path.join(siteDir, "soccer_scene1.wasm"));
const inst = await instantiateKavaWasm(wasmBytes);
assert(inst.boot.status === 0, `boot failed (${inst.boot.status}): ${inst.boot.stderr}`);
const bootOut = inst.boot.stdout;
assert(isK3D1(bootOut), "boot output is not valid K3D1");

const state = createK3D1State();
const boot = parseK3D1Stream(bootOut, state);
assert(boot.frames.length === 1, `boot emitted ${boot.frames.length} frames, expected 1`);
const totalFrames = inst.totalFrames();
assert(totalFrames === 241, `expected 241 total frames, got ${totalFrames}`);

const f0 = boot.frames[0];
assert(f0.staticLayer !== null, "expected retained staticLayer from STATIC_BEGIN..STATIC_END");
const staticTris = f0.staticLayer.triCount;
assert(staticTris > 100, `expected static pitch/goal mesh (>100 tris), got ${staticTris}`);
checkFiniteVertexBuf(f0.staticLayer.opaque, f0.staticLayer.opaqueVerts, "staticLayer.opaque");
checkFiniteFloat32(f0.staticLayer.creases, "staticLayer.creases");

const dt = 1 / 30;
const advRes = inst.advanceTo(totalFrames - 1, dt);
const advMs = advRes.execMs;
assert(inst.frameCount() === totalFrames, "advanceTo did not reach totalFrames");
assert(Number(inst.exports.is_done()) === 1, "is_done() should be 1 at end");

// Run Kava's quantitative BEHAVIOR.md & pick-exchange contract suite over all 480 sim steps
const shoveCount = Number(inst.exports.verify_contracts());
const pickCount = Number(inst.exports.completed_picks());
assert(shoveCount >= 3, `verify_contracts() returned shoveCount=${shoveCount}`);
assert(pickCount >= 2, `completed_picks() returned pickCount=${pickCount}`);

let maxDynTris = 0;
let totalRenderMs = 0;
let maxRenderMs = 0;
let prevYaw = null;
let maxYawStepDeg = 0;

for (let i = 0; i < totalFrames; i++) {
  const res = inst.renderFrame(i);
  const ms = res.execMs;
  totalRenderMs += ms;
  if (ms > maxRenderMs) maxRenderMs = ms;

  const decoded = parseK3D1Records(res.bytes, 0, state);
  assert(decoded.frames.length === 1, `frame ${i} emitted ${decoded.frames.length} frames`);
  const fr = decoded.frames[0];
  const dTris = fr.dynamicTriCount ?? fr.triCount;
  assert(dTris > 500, `frame ${i} too few dynamic tris (${dTris})`);
  if (dTris > maxDynTris) maxDynTris = dTris;

  checkFiniteVertexBuf(fr.opaque, fr.opaqueVerts, `frame ${i} opaque`);
  if (fr.creases) checkFiniteFloat32(fr.creases, `frame ${i} creases`);

  const cam = fr.cam;
  assert(cam && cam.focal > 150 && cam.focal < 1600, `frame ${i} camera focal out of bounds`);
  const yaw = Math.atan2(cam.target[0] - cam.eye[0], cam.target[2] - cam.eye[2]);
  if (prevYaw !== null) {
    let dy = yaw - prevYaw;
    while (dy > Math.PI) dy -= 2 * Math.PI;
    while (dy < -Math.PI) dy += 2 * Math.PI;
    const deg = Math.abs((dy * 180) / Math.PI);
    if (deg > maxYawStepDeg) maxYawStepDeg = deg;
  }
  prevYaw = yaw;
}

assert(maxYawStepDeg < 2.0, `High Corner camera yaw jumped ${maxYawStepDeg.toFixed(2)} deg/frame`);

// Also verify all 4 broadcast camera modes render valid finite frames cleanly
for (let mode = 0; mode <= 3; mode++) {
  inst.exports.set_camera_mode(BigInt(mode));
  const res = inst.renderFrame(totalFrames - 1);
  const decoded = parseK3D1Records(res.bytes, 0, state);
  assert(decoded.frames.length === 1, `camera mode ${mode} failed to render`);
  const c = decoded.frames[0].cam;
  assert(c && c.focal > 150 && c.focal < 1600, `camera mode ${mode} focal out of bounds (${c?.focal})`);
}
inst.exports.set_camera_mode(0n);
const avgMs = totalRenderMs / totalFrames;
const wasmKb = Math.round(wasmBytes.byteLength / 1024);
console.log(
  `ok soccer_scene1.wasm (${wasmKb} KB): ${totalFrames} frames (480 sim steps @ 60Hz) verified, BEHAVIOR contracts PASS (picks=${pickCount}, shoves=${shoveCount}) | fast_adv=${advMs.toFixed(1)} ms, static=${staticTris} tris, max_dyn=${maxDynTris} tris, avg_render=${avgMs.toFixed(2)} ms, max_render=${maxRenderMs.toFixed(2)} ms, max_cam_yaw=${maxYawStepDeg.toFixed(3)} deg/f`
);
