// Zero-dependency loader for kava_playground.wasm and Kava-compiled WASI modules.
// Supports batch runs (console / batch K3D1) and live tick-by-tick simulations
// driving exported `step(dt)` / `frame_count()` / optional `total_frames()` callbacks.
// Works identically in browsers and Node.js.

const encoder = new TextEncoder();
const decoder = new TextDecoder("utf-8");

class WasiExit extends Error {
  constructor(code) {
    super(`WASI exit ${code}`);
    this.code = code;
  }
}

function concatChunks(chunks) {
  let total = 0;
  for (const c of chunks) total += c.length;
  const merged = new Uint8Array(total);
  let off = 0;
  for (const c of chunks) {
    merged.set(c, off);
    off += c.length;
  }
  return merged;
}

export async function instantiateKavaWasm(wasmBytes) {
  let stdoutChunks = [];
  let stderrChunks = [];
  let memory = null;
  let dead = false;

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

  const { instance } = await WebAssembly.instantiate(wasmBytes, imports);
  const exports = instance.exports;
  memory = exports.memory;

  function runCall(fn) {
    if (dead) {
      throw new Error("Wasm simulation already exited or trapped; reset to restart");
    }
    stdoutChunks = [];
    stderrChunks = [];
    const t0 = performance.now();
    let status = 0;
    let value = undefined;
    try {
      value = fn();
    } catch (err) {
      if (err instanceof WasiExit) {
        status = err.code;
        if (status !== 0) dead = true;
      } else {
        dead = true;
        throw err;
      }
    }
    const execMs = performance.now() - t0;
    const stdout = concatChunks(stdoutChunks);
    const stderr = decoder.decode(concatChunks(stderrChunks));
    stdoutChunks = [];
    stderrChunks = [];
    return { status, stdout, stderr, execMs, value };
  }

  const boot = runCall(() => exports._start());
  const hasStep = typeof exports.step === "function";
  const hasAdvanceTo = typeof exports.advance_to === "function";
  const hasRenderFrame = typeof exports.render_frame === "function";
  const hasFrameCount = typeof exports.frame_count === "function";
  const hasTotalFrames = typeof exports.total_frames === "function";

  return {
    boot,
    hasStep,
    hasAdvanceTo,
    hasRenderFrame,
    hasFrameCount,
    hasTotalFrames,
    exports,
    kill() {
      dead = true;
    },
    frameCount() {
      if (!hasFrameCount) return null;
      const res = runCall(() => exports.frame_count());
      if (res.status !== 0) {
        throw new Error(`frame_count() exited ${res.status}: ${res.stderr.trim()}`);
      }
      return Number(res.value);
    },
    totalFrames() {
      if (!hasTotalFrames) return null;
      const res = runCall(() => exports.total_frames());
      if (res.status !== 0) {
        throw new Error(`total_frames() exited ${res.status}: ${res.stderr.trim()}`);
      }
      const n = Number(res.value);
      if (!Number.isInteger(n) || n < 1) {
        dead = true;
        throw new Error(`total_frames() returned invalid count: ${n} (expected integer >= 1)`);
      }
      return n;
    },
    step(dt) {
      if (!hasStep) {
        throw new Error("Wasm module does not export step(dt)");
      }
      const beforeCount = hasFrameCount ? this.frameCount() : null;
      const res = runCall(() => exports.step(dt));
      if (res.status !== 0) {
        throw new Error(`step(${dt}) trapped (exit ${res.status}): ${res.stderr.trim()}`);
      }
      const afterCount = hasFrameCount ? this.frameCount() : null;
      if (beforeCount !== null && afterCount !== beforeCount + 1) {
        dead = true;
        throw new Error(
          `step() history invariant violated: frame_count went from ${beforeCount} to ${afterCount} (expected +1)`
        );
      }
      return {
        bytes: res.stdout,
        stderr: res.stderr,
        execMs: res.execMs,
        frameCount: afterCount,
      };
    },
    advanceTo(targetIdx, dt) {
      if (!hasAdvanceTo) {
        throw new Error("Wasm module does not export advance_to(target_idx, dt)");
      }
      const res = runCall(() => exports.advance_to(BigInt(targetIdx), dt));
      if (res.status !== 0) {
        throw new Error(`advance_to(${targetIdx}, ${dt}) trapped (exit ${res.status}): ${res.stderr.trim()}`);
      }
      return { execMs: res.execMs, frameCount: hasFrameCount ? this.frameCount() : null };
    },
    renderFrame(idx) {
      if (!hasRenderFrame) {
        throw new Error("Wasm module does not export render_frame(idx)");
      }
      const res = runCall(() => exports.render_frame(BigInt(idx)));
      if (res.status !== 0) {
        throw new Error(`render_frame(${idx}) trapped (exit ${res.status}): ${res.stderr.trim()}`);
      }
      return { bytes: res.stdout, stderr: res.stderr, execMs: res.execMs };
    },
  };
}

async function runCompiledWasm(wasmBytes) {
  const inst = await instantiateKavaWasm(wasmBytes);
  const combined =
    inst.boot.stderr.length > 0
      ? decoder.decode(inst.boot.stdout) + inst.boot.stderr
      : decoder.decode(inst.boot.stdout);
  return {
    status: inst.boot.status,
    bytes: inst.boot.stdout,
    stderr: inst.boot.stderr,
    text: combined,
    execMs: inst.boot.execMs,
  };
}

export async function loadPlayground(wasmBytes) {
  const { instance } = await WebAssembly.instantiate(wasmBytes, {});
  const exports = instance.exports;

  function callCompiler(fn, sourceText) {
    const encoded = encoder.encode(sourceText);
    const ptr = encoded.length > 0 ? exports.alloc(encoded.length) : 0;
    try {
      if (encoded.length > 0) {
        new Uint8Array(exports.memory.buffer, ptr, encoded.length).set(encoded);
      }
      const status = fn(ptr, encoded.length);
      const outPtr = exports.result_ptr();
      const outLen = exports.result_len();
      const bytes = new Uint8Array(exports.memory.buffer, outPtr, outLen).slice();
      return { status, bytes };
    } finally {
      if (encoded.length > 0) {
        exports.dealloc(ptr, encoded.length);
      }
    }
  }

  return {
    clearModules() {
      exports.clear_modules();
    },
    setModule(name, sourceText) {
      const nameEnc = encoder.encode(name);
      const srcEnc = encoder.encode(sourceText);
      let namePtr = 0;
      let srcPtr = 0;
      try {
        namePtr = nameEnc.length > 0 ? exports.alloc(nameEnc.length) : 0;
        srcPtr = srcEnc.length > 0 ? exports.alloc(srcEnc.length) : 0;
        if (nameEnc.length > 0) {
          new Uint8Array(exports.memory.buffer, namePtr, nameEnc.length).set(nameEnc);
        }
        if (srcEnc.length > 0) {
          new Uint8Array(exports.memory.buffer, srcPtr, srcEnc.length).set(srcEnc);
        }
        exports.set_module(namePtr, nameEnc.length, srcPtr, srcEnc.length);
      } finally {
        if (srcPtr !== 0) exports.dealloc(srcPtr, srcEnc.length);
        if (namePtr !== 0) exports.dealloc(namePtr, nameEnc.length);
      }
    },
    runVm(sourceText) {
      const { status, bytes } = callCompiler(exports.run_vm, sourceText);
      return { status, bytes, text: decoder.decode(bytes) };
    },
    compileWasm(sourceText) {
      const { status, bytes } = callCompiler(exports.compile_wasm, sourceText);
      if (status !== 0) {
        return { status, wasm: null, error: decoder.decode(bytes) };
      }
      return { status: 0, wasm: bytes, error: null };
    },
    async runWasm(sourceText) {
      const compiled = this.compileWasm(sourceText);
      if (compiled.status !== 0) {
        return { status: compiled.status, bytes: new Uint8Array(), stderr: "", text: compiled.error };
      }
      return await runCompiledWasm(compiled.wasm);
    },
    async instantiateWasm(sourceText) {
      const compiled = this.compileWasm(sourceText);
      if (compiled.status !== 0) {
        return { status: compiled.status, error: compiled.error, instance: null, wasmBytes: 0 };
      }
      const inst = await instantiateKavaWasm(compiled.wasm);
      return { status: 0, error: null, instance: inst, wasmBytes: compiled.wasm.byteLength };
    },
    compilePascal(sourceText) {
      const { status, bytes } = callCompiler(exports.compile_pascal, sourceText);
      return { status, text: decoder.decode(bytes) };
    },
  };
}
