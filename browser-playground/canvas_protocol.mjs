// Parses kava's stdout canvas wire protocol into drawing commands + console text.
// Shared between the browser UI and Node verification.

function parseNumber(word) {
  if (word === "nan") return NaN;
  if (word === "inf") return Infinity;
  if (word === "-inf") return -Infinity;
  const n = Number(word);
  return Number.isNaN(n) ? null : n;
}

export function parseOutput(text) {
  const commands = [];
  const consoleLines = [];
  let start = 0;

  while (start < text.length) {
    const nl = text.indexOf("\n", start);
    const hasNl = nl !== -1;
    const rawLine = hasNl ? text.slice(start, nl) : text.slice(start);
    start = hasNl ? nl + 1 : text.length;

    if (rawLine.startsWith("background ")) {
      commands.push({ kind: "background", color: rawLine.slice("background ".length) });
      continue;
    }

    if (rawLine.startsWith("stroke ")) {
      const rest = rawLine.slice("stroke ".length);
      const sp = rest.indexOf(" ");
      if (sp > 0) {
        const width = parseNumber(rest.slice(0, sp));
        if (width !== null) {
          commands.push({ kind: "stroke", width, color: rest.slice(sp + 1) });
          continue;
        }
      }
    }

    if (rawLine.startsWith("line ")) {
      const parts = rawLine.slice("line ".length).split(" ");
      if (parts.length === 4) {
        const coords = parts.map(parseNumber);
        if (coords.every((c) => c !== null)) {
          commands.push({
            kind: "line",
            x1: coords[0],
            y1: coords[1],
            x2: coords[2],
            y2: coords[3],
          });
          continue;
        }
      }
    }

    consoleLines.push(hasNl ? rawLine + "\n" : rawLine);
  }

  return {
    commands,
    consoleText: consoleLines.join(""),
    drew: commands.length > 0,
  };
}

export function renderCommands(pen, width, height, commands) {
  pen.clearRect(0, 0, width, height);
  pen.strokeStyle = "black";
  pen.lineWidth = 1;
  pen.lineCap = "round";

  for (const cmd of commands) {
    if (cmd.kind === "background") {
      pen.fillStyle = cmd.color;
      pen.fillRect(0, 0, width, height);
    } else if (cmd.kind === "stroke") {
      pen.strokeStyle = cmd.color;
      pen.lineWidth = cmd.width;
    } else if (cmd.kind === "line") {
      pen.beginPath();
      pen.moveTo(cmd.x1, cmd.y1);
      pen.lineTo(cmd.x2, cmd.y2);
      pen.stroke();
    }
  }
}
