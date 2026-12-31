// Zero-dependency loader for kava_playground.wasm and Kava-compiled WASI modules.
// Works identically in browsers and Node.js.

const encoder = new TextEncoder();
const decoder = new TextDecoder("utf-8");

class WasiExit extends Error {
  constructor(code) {
    super(`WASI exit ${code}`);
    this.code = code;
  }
}

async function runCompiledWasm(wasmBytes) {
  const chunks = [];
  let memory = null;

  const imports = {
    wasi_snapshot_preview1: {
      fd_write(_fd, iovsPtr, iovsLen, nwrittenPtr) {
        const view = new DataView(memory.buffer);
        const mem = new Uint8Array(memory.buffer);
        let written = 0;
        for (let i = 0; i < iovsLen; i++) {
          const ptr = view.getUint32(iovsPtr + i * 8, true);
          const len = view.getUint32(iovsPtr + i * 8 + 4, true);
          chunks.push(mem.slice(ptr, ptr + len));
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
  memory = instance.exports.memory;

  let status = 0;
  try {
    instance.exports._start();
  } catch (err) {
    if (err instanceof WasiExit) {
      status = err.code;
    } else {
      throw err;
    }
  }

  let total = 0;
  for (const c of chunks) total += c.length;
  const merged = new Uint8Array(total);
  let off = 0;
  for (const c of chunks) {
    merged.set(c, off);
    off += c.length;
  }
  return { status, text: decoder.decode(merged) };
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
      return { status, text: decoder.decode(bytes) };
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
        return { status: compiled.status, text: compiled.error };
      }
      return await runCompiledWasm(compiled.wasm);
    },
    compilePascal(sourceText) {
      const { status, bytes } = callCompiler(exports.compile_pascal, sourceText);
      return { status, text: decoder.decode(bytes) };
    },
  };
}
