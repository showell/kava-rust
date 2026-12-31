import { parseOutput, renderCommands } from "./canvas_protocol.mjs";
import { loadPlayground } from "./loader.mjs";
import { PROGRAMS } from "./programs.js";

const CONSOLE_ONLY = new Set([
  "xmas_camera_fit",
  "xmas_cover_order_records",
  "tagged_unions",
  "rocco_records",
  "break_continue",
  "strings",
  "fibonacci_bignum",
]);

const programs = document.getElementById("programs");
const source = document.getElementById("source");
const runBtn = document.getElementById("run");
const showPascal = document.getElementById("show-pascal");
const ending = document.getElementById("ending");
const canvas = document.getElementById("canvas");
const pen = canvas.getContext("2d");
const output = document.getElementById("output");
const drawing = document.getElementById("drawing");
const consolePane = document.getElementById("console");
const pascalDialog = document.getElementById("pascal");
const pascalText = document.getElementById("pascal-text");

function show(drew, wrote) {
  drawing.hidden = !drew;
  consolePane.hidden = !wrote;
}

for (const [i, { title }] of PROGRAMS.entries()) {
  programs.add(new Option(title, String(i)));
}

const choose = () => {
  source.value = PROGRAMS[Number(programs.value)].source;
  output.textContent = "";
  ending.textContent = "";
  pen.clearRect(0, 0, canvas.width, canvas.height);
  show(false, false);
};
programs.addEventListener("change", choose);
choose();

try {
  const response = await fetch("./kava_playground.wasm");
  if (!response.ok) {
    throw new Error(`failed to fetch kava_playground.wasm (${response.status})`);
  }
  const kava = await loadPlayground(await response.arrayBuffer());

  const go = () => {
    output.textContent = "";
    pen.clearRect(0, 0, canvas.width, canvas.height);
    ending.textContent = "running\u2026";
    const t0 = performance.now();
    try {
      const selected = PROGRAMS[Number(programs.value)];
      const { status, text } = kava.runVm(source.value);
      const elapsed = Math.round(performance.now() - t0);
      const consoleOnly = CONSOLE_ONLY.has(selected.name) && source.value === selected.source;
      if (consoleOnly) {
        output.textContent = text;
        show(false, text !== "");
      } else {
        const parsed = parseOutput(text);
        if (parsed.drew) {
          renderCommands(pen, canvas.width, canvas.height, parsed.commands);
        }
        output.textContent = parsed.consoleText;
        show(parsed.drew, parsed.consoleText !== "");
      }
      ending.textContent = `exit ${status} (${elapsed} ms)`;
    } catch (e) {
      ending.textContent = `playground error: ${e.message ?? e}`;
    }
  };

  runBtn.addEventListener("click", go);
  showPascal.addEventListener("click", () => {
    try {
      const { text } = kava.compilePascal(source.value);
      pascalText.textContent = text;
    } catch (e) {
      pascalText.textContent = `playground error: ${e.message ?? e}`;
    }
    pascalDialog.showModal();
  });
  document.getElementById("close-pascal").addEventListener("click", () => pascalDialog.close());
  source.addEventListener("keydown", (e) => {
    if (e.key === "Enter" && (e.ctrlKey || e.metaKey)) {
      e.preventDefault();
      go();
    }
  });

  runBtn.disabled = false;
  showPascal.disabled = false;
  ending.textContent = "ready (Ctrl+Enter runs)";
} catch (e) {
  ending.textContent = `playground failed to load: ${e.message ?? e}`;
}
