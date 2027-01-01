// Automated end-to-end Node verifier for the assembled 3D WebGL2 + Console playground site.
// Verifies live `export function step(dt)` K3D1 simulations (including the belt-and-suspenders
// 1-frame-per-step + frame_count +1 invariant), console demos across VM/Wasm/Pascal,
// compile-time refusals (including export ABI refusals), and runtime traps.

import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [siteArg] = process.argv.slice(2);
if (!siteArg) {
  console.error("usage: node browser-playground/verify_under_node.mjs <site-dir>");
  process.exit(2);
}

const siteDir = resolve(siteArg);
const { loadPlayground } = await import(pathToFileURL(join(siteDir, "loader.mjs")).href);
const { isK3D1, createK3D1State, parseK3D1Stream, parseK3D1Records, VERTEX_STRIDE } = await import(
  pathToFileURL(join(siteDir, "k3d_decoder.mjs")).href
);
const { PROGRAMS, MODULES } = await import(pathToFileURL(join(siteDir, "programs.js")).href);

const wasmBytes = readFileSync(join(siteDir, "kava_playground.wasm"));
const kava = await loadPlayground(wasmBytes);
kava.clearModules();
for (const [name, modSrc] of Object.entries(MODULES)) {
  kava.setModule(name, modSrc);
}

function assertEq(label, got, want) {
  if (got !== want) {
    console.error(`FAIL ${label}:`);
    console.error(`  want (${want.length} B): ${JSON.stringify(want.slice(0, 200))}`);
    console.error(`  got  (${got.length} B): ${JSON.stringify(got.slice(0, 200))}`);
    process.exit(1);
  }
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

let liveDemos = 0;
let consoleDemos = 0;

for (const prog of PROGRAMS) {
  if (prog.live) {
    liveDemos += 1;
    // Live 3D simulation: compile to Wasm in-browser, boot frame 0, then step 48 ticks.
    const res = await kava.instantiateWasm(prog.source);
    if (res.status !== 0) {
      throw new Error(`${prog.name}: compile failed: ${res.error}`);
    }
    const inst = res.instance;
    if (inst.boot.status !== 0) {
      throw new Error(`${prog.name}: _start failed (${inst.boot.status}): ${inst.boot.stderr}`);
    }
    if (!inst.hasStep || !inst.hasFrameCount) {
      throw new Error(`${prog.name}: live demo must export step(dt) and frame_count()`);
    }
    if (!inst.hasTotalFrames) {
      throw new Error(`${prog.name}: bounded playground demo must export total_frames()`);
    }
    const totalFrames = inst.totalFrames();
    if (totalFrames < 10) {
      throw new Error(`${prog.name}: expected total_frames() >= 10, got ${totalFrames}`);
    }
    if (!isK3D1(inst.boot.stdout)) {
      throw new Error(`${prog.name}: boot stdout missing K3D1 magic header`);
    }
    const state = createK3D1State();
    const bootParsed = parseK3D1Stream(inst.boot.stdout, state);
    if (bootParsed.frames.length !== 1) {
      throw new Error(`${prog.name}: expected 1 initial frame on boot, got ${bootParsed.frames.length}`);
    }
    assertEq(`${prog.name} boot frame_count`, String(inst.frameCount()), "1");

    let maxPuffs = bootParsed.frames[0].puffs.length;
    let totalStepMs = 0;
    let totalDecodeMs = bootParsed.decodeMs;
    const TICKS = totalFrames - 1;
    for (let k = 1; k <= TICKS; k++) {
      const tick = inst.step(1 / 15);
      assertEq(`${prog.name} tick ${k} frame_count`, String(tick.frameCount), String(k + 1));
      const decoded = parseK3D1Records(tick.bytes, 0, state);
      if (decoded.frames.length !== 1) {
        throw new Error(`${prog.name} tick ${k}: expected 1 K3D1 frame, got ${decoded.frames.length}`);
      }
      const f = decoded.frames[0];
      if (f.opaqueVerts === 0 || f.outlinedVerts === 0 || f.creaseVerts === 0) {
        throw new Error(`${prog.name} tick ${k}: empty mesh/crease buffer`);
      }
      checkMeshVerts(f.opaque, f.opaqueVerts, `${prog.name} tick ${k} opaque`);
      checkMeshVerts(f.outlined, f.outlinedVerts, `${prog.name} tick ${k} outlined`);
      checkMeshVerts(f.trans, f.transVerts, `${prog.name} tick ${k} trans`);
      if (!f.creases.every(Number.isFinite)) {
        throw new Error(`${prog.name} tick ${k}: non-finite crease buffer`);
      }
      if (f.puffs.length > maxPuffs) maxPuffs = f.puffs.length;
      totalStepMs += tick.execMs;
      totalDecodeMs += decoded.decodeMs;
    }
    if (prog.name === "xmas_oven_live" && maxPuffs < 10) {
      throw new Error(`${prog.name}: expected rich live steam puffs (>= 10), got ${maxPuffs}`);
    }
    // Also confirm Pascal backend compiles cleanly for live simulations.
    const pas = kava.compilePascal(prog.source);
    assertEq(`${prog.name} (pascal status)`, String(pas.status), "0");
    console.log(
      `ok live 3D ${prog.name}: 1 boot + ${TICKS} ticks (${totalFrames} frames) verified ` +
        `(avg step=${(totalStepMs / TICKS).toFixed(2)} ms, avg decode=${(totalDecodeMs / totalFrames).toFixed(2)} ms, ` +
        `wasm=${(res.wasmBytes / 1024).toFixed(0)} KB, peak ${maxPuffs} puffs)`
    );
  } else {
    consoleDemos += 1;
    const wantOut = readFileSync(join("kava-programs", `${prog.name}.out`), "utf8");
    const wantPas = readFileSync(join("expected-pascal", `${prog.name}.pas`), "utf8");

    const vm = kava.runVm(prog.source);
    assertEq(`${prog.name} (vm status)`, String(vm.status), "0");
    assertEq(`${prog.name} (vm out)`, vm.text, wantOut);

    const wasm = await kava.runWasm(prog.source);
    assertEq(`${prog.name} (wasm status)`, String(wasm.status), "0");
    assertEq(`${prog.name} (wasm out)`, wasm.text, wantOut);

    const pas = kava.compilePascal(prog.source);
    assertEq(`${prog.name} (pascal status)`, String(pas.status), "0");
    assertEq(`${prog.name} (pascal source)`, pas.text, wantPas);
  }
}

// Verify compile-time refusals (including export ABI refusals) across VM, Wasm, and Pascal.
for (const refName of ["string_arithmetic", "export_bad_param", "export_bad_return", "export_reserved_name"]) {
  const refusedSrc = readFileSync(`kava-programs/${refName}.kava`, "utf8");
  const wantRefused = readFileSync(`kava-programs/${refName}.refused`, "utf8");
  for (const [label, res] of [
    [`${refName} (vm)`, kava.runVm(refusedSrc)],
    [`${refName} (wasm)`, await kava.runWasm(refusedSrc)],
    [`${refName} (pascal)`, kava.compilePascal(refusedSrc)],
  ]) {
    assertEq(`${label} status`, String(res.status), "1");
    assertEq(`${label} text`, res.text, wantRefused);
  }
}

// Verify runtime expect failure & OOM trap on both VM and browser-hosted Wasm.
for (const trapName of ["string_expect_fail", "trap_string_out_of_memory"]) {
  const src = readFileSync(`kava-programs/${trapName}.kava`, "utf8");
  const want =
    readFileSync(`kava-programs/${trapName}.out`, "utf8") +
    readFileSync(`kava-programs/${trapName}.trap`, "utf8");
  const vm = kava.runVm(src);
  assertEq(`${trapName} (vm status)`, String(vm.status), "1");
  assertEq(`${trapName} (vm out)`, vm.text, want);
  const wasm = await kava.runWasm(src);
  assertEq(`${trapName} (wasm status)`, String(wasm.status), "1");
  assertEq(`${trapName} (wasm out)`, wasm.text, want);
}

// Verify static module imports in playground loader across VM, browser Wasm, and Pascal.
{
  kava.clearModules();
  kava.setModule("mod_vec", readFileSync("kava-programs/modules/mod_vec.kava", "utf8"));
  kava.setModule("mod_cam", readFileSync("kava-programs/modules/mod_cam.kava", "utf8"));
  const modSrc = readFileSync("kava-programs/static_imports.kava", "utf8");
  const modOut = readFileSync("kava-programs/static_imports.out", "utf8");
  const modPas = readFileSync("expected-pascal/static_imports.pas", "utf8");

  assertEq("static_imports (vm)", kava.runVm(modSrc).text, modOut);
  assertEq("static_imports (wasm)", (await kava.runWasm(modSrc)).text, modOut);
  assertEq("static_imports (pascal)", kava.compilePascal(modSrc).text, modPas);
  kava.clearModules();
}

console.log(
  `ok playground verified under node: ${liveDemos} live 3D WebGL2 sim + ${consoleDemos} console demos, 4 refusals, 2 traps across VM + browser Wasm + Pascal`
);
