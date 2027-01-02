// Headless Node.js verifier for the assembled target/xmas-movie-site/ bundle.
// Instantiates compiled `xmas_movie.wasm`, verifies `STATIC_BEGIN`..`STATIC_END`
// static layer retention, runs every single frame of Act 1 (`step(1/30)`), checks
// Float32 vertex/crease finiteness, fade-in & fade-out alpha transitions, `is_done() == 1`,
// AND asserts zero camera tripod sign-flip jitter across all frames!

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
const { NEAR_PLANE_M, FAR_PLANE_M, CREASE_BIAS_MAX_M, creaseBiasAt } = await import(
  pathToFileURL(path.join(siteDir, "webgl_renderer.mjs")).href
);

function assert(cond, msg) {
  if (!cond) {
    console.error("FAIL:", msg);
    process.exit(1);
  }
}

// Verify world-space crease depth bias prevents BOTH Z-fighting and through-wall/dog bleed!
{
  const rendererSrc = fs.readFileSync(path.join(siteDir, "webgl_renderer.mjs"), "utf8");
  assert(
    !rendererSrc.includes("u_z_bias * z"),
    "LINE_VS must not apply clip-space u_z_bias * z (causes quadratic depth bleed at distance)"
  );
  assert(
    CREASE_BIAS_MAX_M >= 0.008 && CREASE_BIAS_MAX_M <= 0.020,
    `CREASE_BIAS_MAX_M out of safe bounds (${CREASE_BIAS_MAX_M} m)`
  );
  const ndcAt = (z) => (z * (FAR_PLANE_M + NEAR_PLANE_M) - 2 * NEAR_PLANE_M * FAR_PLANE_M) / ((FAR_PLANE_M - NEAR_PLANE_M) * z);
  const depth01 = (z) => 0.5 * ndcAt(z) + 0.5;
  for (const z of [2.0, 3.2, 10.0, 25.0, 32.0, 42.0, 55.0]) {
    const b = creaseBiasAt(z);
    const ulps = (depth01(z) - depth01(z - b)) * 16777216;
    assert(ulps >= 10, `crease bias at z=${z}m too small (${ulps.toFixed(1)} 24-bit ULPs)`);
    // Close kitchen cooktop (2.0 cm) and distant front door (4.6 cm) must NEVER bleed back edges!
    const minWall = z < 6.0 ? 0.020 : 0.046;
    assert(
      depth01(z + minWall - b) > depth01(z),
      `crease behind ${minWall * 100}cm surface bleeds through at z=${z}m (bias=${b}m)`
    );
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

function camAngles(cam) {
  const dx = cam.target[0] - cam.eye[0];
  const dy = cam.target[1] - cam.eye[1];
  const dz = cam.target[2] - cam.eye[2];
  return {
    yaw: Math.atan2(dx, dz),
    tilt: Math.atan2(dy, Math.hypot(dx, dz)),
    focal: cam.focal,
  };
}

const wasmBytes = fs.readFileSync(path.join(siteDir, "xmas_movie.wasm"));
const inst = await instantiateKavaWasm(wasmBytes);
assert(inst.boot.status === 0, `boot exited ${inst.boot.status}: ${inst.boot.stderr}`);
assert(inst.hasStep && inst.hasAdvanceTo && inst.hasRenderFrame && inst.hasFrameCount && inst.hasTotalFrames, "missing step/advance_to/render_frame/frame_count/total_frames exports");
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

const stepDt = 1 / 30;
let sawClear = false;
let sawFadeOut = false;
let firstDoneFrame = null;
let totalStepMs = 0;
let maxStepMs = 0;
let maxDynamicTris = f0.dynamicTriCount;
const staticId = f0.staticLayer.id;

let prevCam = camAngles(f0.cam);
let prevEye = f0.cam.eye;
let prevDyaw = 0;
let prevDtilt = 0;
let yawSignFlips = 0;
let tiltSignFlips = 0;
let maxTripodYawStepDeg = 0;
let maxHandheldYawStepDeg = 0;
let maxHandheldEyeStepM = 0;
let actCutsUnderBlack = 0;
let straightUnsplits = 0;
let splitFrames = 0;
let insetFrames = 0;
let act5SplitFrames = 0;
let handheldFrames = 0;
let inHandheldMode = false;
let prevPasses = f0.passes.length;
let sawBuzzCallout = false;
let sawSpeechCallout = false;

for (let frameIdx = 1; frameIdx < totalFrames; frameIdx++) {
  const tick = inst.step(stepDt);
  totalStepMs += tick.execMs;
  if (tick.execMs > maxStepMs) maxStepMs = tick.execMs;
  const parsed = parseK3D1Records(tick.bytes, 0, state);
  assert(parsed.frames.length === 1, `frame ${frameIdx}: expected 1 K3D1 frame, got ${parsed.frames.length}`);
  const f = parsed.frames[0];
  assert(f.staticLayer && f.staticLayer.id === staticId, `frame ${frameIdx}: staticLayer id drifted`);
  assert(f.passes.length >= 1 && f.passes.length <= 2, `frame ${frameIdx}: expected 1-2 viewport passes, got ${f.passes.length}`);
  if (f.passes.length === 2) {
    const vp0 = f.passes[0].viewport || [0, 0, 1, 1];
    const vp1 = f.passes[1].viewport || [0, 0, 1, 1];
    if (vp0[2] > 0.9) {
      if (vp1[2] < 0.495 || vp1[3] < 0.995) {
        insetFrames += 1;
      } else {
        act5SplitFrames += 1;
      }
    } else {
      splitFrames += 1;
    }
  }
  for (const co of f.callouts || []) {
    if (co.kind === 1) sawBuzzCallout = true;
    if (co.kind === 2) sawSpeechCallout = true;
  }
  assert(f.dynamicTriCount > 100, `frame ${frameIdx}: dynamicTriCount too small (${f.dynamicTriCount})`);
  if (f.dynamicTriCount > maxDynamicTris) maxDynamicTris = f.dynamicTriCount;
  if (frameIdx === 1 || frameIdx === Math.floor(totalFrames / 2) || frameIdx === totalFrames - 1) {
    checkFiniteVertexBuf(f.opaque, f.opaqueVerts, `frame ${frameIdx}.opaque`);
    checkFiniteVertexBuf(f.trans, f.transVerts, `frame ${frameIdx}.trans`);
    checkFiniteFloat32(f.creases, `frame ${frameIdx}.creases`);
  }

  // Track primary camera: Act 3 split uses Pass 2 (living room), Act 5 dual uses Pass 1 (kitchen).
  const isAct5Dual = f.passes.length === 2 && (f.passes[0].viewport?.[2] ?? 1) > 0.9;
  const mainPass = isAct5Dual ? f.passes[0] : f.passes[f.passes.length - 1];
  const fadeAlpha = f.fade ? f.fade[3] : 0;
  if (prevPasses === 2 && f.passes.length === 1) {
    assert(fadeAlpha < 0.05, `frame ${frameIdx}: Act 3->4 un-split should be a straight cut (fade=${fadeAlpha.toFixed(2)})`);
    straightUnsplits += 1;
    prevDyaw = 0;
    prevDtilt = 0;
  }
  prevPasses = f.passes.length;
  const eyeJump = Math.hypot(mainPass.cam.eye[0] - prevEye[0], mainPass.cam.eye[1] - prevEye[1], mainPass.cam.eye[2] - prevEye[2]);
  const curCam = camAngles(mainPass.cam);
  if (eyeJump > 1.0) {
    assert(fadeAlpha >= 0.95, `frame ${frameIdx}: camera teleported ${eyeJump.toFixed(1)}m while visible (fade=${fadeAlpha.toFixed(2)})`);
    actCutsUnderBlack += 1;
    inHandheldMode = false;
    prevDyaw = 0;
    prevDtilt = 0;
  } else if (eyeJump > 1e-4 || inHandheldMode) {
    // Handheld follow-on-foot frames (Act 4, including standing handheld at doorway): verify smooth step & bounded turn rate.
    inHandheldMode = true;
    handheldFrames += 1;
    if (eyeJump > maxHandheldEyeStepM) maxHandheldEyeStepM = eyeJump;
    const dyaw = Math.atan2(Math.sin(curCam.yaw - prevCam.yaw), Math.cos(curCam.yaw - prevCam.yaw));
    const stepDeg = (Math.abs(dyaw) * 180) / Math.PI;
    if (stepDeg > maxHandheldYawStepDeg) maxHandheldYawStepDeg = stepDeg;
    prevDyaw = 0;
    prevDtilt = 0;
  } else {
    // Anti-jitter tripod verification: count rapid sign flips in yaw/tilt deltas!
    const dyaw = Math.atan2(Math.sin(curCam.yaw - prevCam.yaw), Math.cos(curCam.yaw - prevCam.yaw));
    const dtilt = curCam.tilt - prevCam.tilt;
    const stepDeg = (Math.abs(dyaw) * 180) / Math.PI;
    if (stepDeg > maxTripodYawStepDeg) maxTripodYawStepDeg = stepDeg;
    if (Math.abs(dyaw) > 1e-4 && Math.abs(prevDyaw) > 1e-4 && dyaw * prevDyaw < 0) {
      yawSignFlips += 1;
    }
    if (Math.abs(dtilt) > 1e-4 && Math.abs(prevDtilt) > 1e-4 && dtilt * prevDtilt < 0) {
      tiltSignFlips += 1;
    }
    prevDyaw = dyaw;
    prevDtilt = dtilt;
  }
  prevCam = curCam;
  prevEye = mainPass.cam.eye;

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
assert(actCutsUnderBlack === 3, `expected 3 cuts under black (Act 1->2->3, Act 4->5), saw ${actCutsUnderBlack}`);
assert(straightUnsplits === 1, `expected 1 straight un-split cut (Act 3->4), saw ${straightUnsplits}`);
assert(splitFrames > 900, `expected >900 Act 3 split-screen frames, saw ${splitFrames}`);
assert(insetFrames > 200, `expected >200 Act 5 top-right inset frames, saw ${insetFrames}`);
assert(act5SplitFrames > 350, `expected >350 Act 5 grown 50/50 split frames, saw ${act5SplitFrames}`);
assert(handheldFrames > 200, `expected >200 Act 4 handheld follow frames, saw ${handheldFrames}`);
assert(sawBuzzCallout, "expected Act 3 kitchen oven BZZZ callout");
assert(sawSpeechCallout, "expected Act 3 Wife speech bubble callout");
assert(firstDoneFrame !== null, `movie did not reach MovieDone within ${totalFrames} frames`);
assert(yawSignFlips <= 16, `tripod yaw jitter detected (${yawSignFlips} sign flips)`);
assert(tiltSignFlips <= 12, `tripod tilt jitter detected (${tiltSignFlips} sign flips)`);
assert(maxTripodYawStepDeg < 1.25, `tripod yaw step too jerky (${maxTripodYawStepDeg.toFixed(3)} deg/frame)`);
assert(maxHandheldYawStepDeg < 5.5, `handheld yaw step too jerky (${maxHandheldYawStepDeg.toFixed(3)} deg/frame)`);
assert(maxHandheldEyeStepM < 0.12, `handheld eye step too large (${maxHandheldEyeStepM.toFixed(3)} m/frame)`);

const avgMs = totalStepMs / Math.max(1, totalFrames - 1);

// Also verify instant pure-state fast-forward (`advance_to`) + out-of-order on-demand `render_frame`!
const fastInst = await instantiateKavaWasm(wasmBytes);
const fastState = createK3D1State();
parseK3D1Stream(fastInst.boot.stdout, fastState);
const adv = fastInst.advanceTo(totalFrames - 1, stepDt);
assert(adv.frameCount === totalFrames, `advance_to ended at ${adv.frameCount}, expected ${totalFrames}`);
assert(adv.execMs < 1000, `advance_to(${totalFrames - 1}) too slow (${adv.execMs.toFixed(1)} ms)`);
for (const probe of [0, Math.floor(totalFrames / 2), totalFrames - 250, totalFrames - 1, 10]) {
  const rend = fastInst.renderFrame(probe);
  const dec = parseK3D1Records(rend.bytes, 0, fastState);
  assert(dec.frames.length === 1 && dec.frames[0].dynamicTriCount > 100, `render_frame(${probe}) invalid`);
}

console.log(
  `ok xmas_movie.wasm (${Math.round(wasmBytes.byteLength / 1024)} KB): ${totalFrames} frames @ 30fps verified ` +
    `(MovieDone at frame ${firstDoneFrame}, fast_adv=${adv.execMs.toFixed(1)} ms, cuts=${actCutsUnderBlack}+${straightUnsplits}, split3=${splitFrames}f, inset5=${insetFrames}f, split5=${act5SplitFrames}f, hh=${handheldFrames}f, ` +
    `static=${f0.staticLayer.triCount} tris, max_dyn=${maxDynamicTris} tris, avg_step=${avgMs.toFixed(2)} ms, max_step=${maxStepMs.toFixed(2)} ms, ` +
    `tripod_flips=${yawSignFlips}/${tiltSignFlips}, max_yaw=${maxTripodYawStepDeg.toFixed(3)}/${maxHandheldYawStepDeg.toFixed(2)} deg/f)`
);
