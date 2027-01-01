// Automated end-to-end Node verifier for the assembled browser playground site.
// Checks VM, browser-hosted Wasm JIT, Pascal emitter, and canvas protocol parsing
// against kava-programs/ and expected-pascal/ goldens.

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
const { parseOutput } = await import(pathToFileURL(join(siteDir, "canvas_protocol.mjs")).href);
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

let drawnPrograms = 0;
let totalCommands = 0;

for (const prog of PROGRAMS) {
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

  const parsed = parseOutput(wasm.text);
  if (parsed.drew) {
    drawnPrograms += 1;
    totalCommands += parsed.commands.length;
    if (parsed.frames.length === 0) {
      throw new Error(`${prog.name}: drew=true with 0 frames`);
    }
    for (const f of parsed.frames) {
      if (f.commands.length === 0) {
        throw new Error(`${prog.name}: empty frame emitted`);
      }
    }
    if (prog.name === "xmas_robot_walk_animation" && parsed.frames.length !== 16) {
      throw new Error(`${prog.name}: expected 16 frames, got ${parsed.frames.length}`);
    }
    for (const cmd of parsed.commands) {
      if (cmd.kind === "stroke" && !Number.isFinite(cmd.width)) {
        throw new Error(`${prog.name}: non-finite stroke width`);
      }
      if (
        cmd.kind === "line" &&
        (!Number.isFinite(cmd.x1) ||
          !Number.isFinite(cmd.y1) ||
          !Number.isFinite(cmd.x2) ||
          !Number.isFinite(cmd.y2))
      ) {
        throw new Error(`${prog.name}: non-finite line coordinate`);
      }
      if (
        cmd.kind === "circle" &&
        (!Number.isFinite(cmd.cx) || !Number.isFinite(cmd.cy) || !Number.isFinite(cmd.r))
      ) {
        throw new Error(`${prog.name}: non-finite circle coordinate`);
      }
      if (cmd.kind === "polygon" && !cmd.coords.every(Number.isFinite)) {
        throw new Error(`${prog.name}: non-finite polygon coordinate`);
      }
      if (cmd.kind === "frame" && (!Number.isFinite(cmd.ms) || cmd.ms <= 0)) {
        throw new Error(`${prog.name}: invalid frame duration ${cmd.ms}`);
      }
    }
  }
}

// Verify compile-time refusal on VM, Wasm, and Pascal.
const refusedSrc = readFileSync("kava-programs/string_arithmetic.kava", "utf8");
const wantRefused = readFileSync("kava-programs/string_arithmetic.refused", "utf8");
for (const [label, res] of [
  ["refusal (vm)", kava.runVm(refusedSrc)],
  ["refusal (wasm)", await kava.runWasm(refusedSrc)],
  ["refusal (pascal)", kava.compilePascal(refusedSrc)],
]) {
  assertEq(`${label} status`, String(res.status), "1");
  assertEq(`${label} text`, res.text, wantRefused);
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

  const vm = kava.runVm(modSrc);
  assertEq("static_imports (vm status)", String(vm.status), "0");
  assertEq("static_imports (vm out)", vm.text, modOut);

  const wasm = await kava.runWasm(modSrc);
  assertEq("static_imports (wasm status)", String(wasm.status), "0");
  assertEq("static_imports (wasm out)", wasm.text, modOut);

  const pas = kava.compilePascal(modSrc);
  assertEq("static_imports (pascal status)", String(pas.status), "0");
  assertEq("static_imports (pascal source)", pas.text, modPas);

  kava.clearModules();
}

// Verify canvas_protocol.mjs frame-splitting & whitespace edge cases.
{
  const leadingOnly = parseOutput("frame 50\n");
  assertEq("leading-only frame drew", String(leadingOnly.drew), "false");
  assertEq("leading-only frame count", String(leadingOnly.frames.length), "0");

  const multi = parseOutput(
    "frame 50\nbackground #fff\nframe -5\ncircle 1 2 3\nframe 99999\nline 0 0 1 1\n"
  );
  assertEq("multi frame count", String(multi.frames.length), "3");
  assertEq("clamped negative duration", String(multi.frames[0].durationMs), "50");
  assertEq("clamped huge duration", String(multi.frames[1].durationMs), "5000");
  assertEq("trailing frame duration", String(multi.frames[2].durationMs), "0");

  const stray = parseOutput("frame  50\npolygon      \ncircle  1 2\n");
  assertEq("stray whitespace drew", String(stray.drew), "false");
  assertEq("stray whitespace console", stray.consoleText, "frame  50\npolygon      \ncircle  1 2\n");
}

console.log(
  `ok playground verified under node: ${PROGRAMS.length} showcase programs (${drawnPrograms} canvas / ${totalCommands} draw cmds), 1 refusal, 2 traps across VM + browser Wasm + Pascal`
);
