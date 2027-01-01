// Thin WebGL2 hardware Z-buffer + 4x MSAA host for Kava World-space 3D meshes.
// Matches `xmas_stage.kava` Camera projection pixel-for-pixel, with optional drag-to-orbit.

const VS_SRC = `#version 300 es
precision highp float;
layout(location = 0) in vec3 a_pos;
layout(location = 1) in vec4 a_col;
uniform vec3 u_eye;
uniform vec3 u_right;
uniform vec3 u_up;
uniform vec3 u_fwd;
uniform vec3 u_proj; // (focal, cx, cy) on 400x400 logical canvas
out vec4 v_col;
void main() {
  vec3 d = a_pos - u_eye;
  float rx = dot(d, u_right);
  float uy = dot(d, u_up);
  float z  = dot(d, u_fwd);
  float focal = u_proj.x;
  float cx = u_proj.y;
  float cy = u_proj.z;
  float near = 0.1;
  float far  = 40.0;
  float clip_x = (rx * focal + z * (cx - 200.0)) / 200.0;
  float clip_y = (uy * focal + z * (200.0 - cy)) / 200.0;
  float clip_z = (z * (far + near) - 2.0 * near * far) / (far - near);
  gl_Position = vec4(clip_x, clip_y, clip_z, z);
  v_col = a_col;
}`;

const FS_SRC = `#version 300 es
precision highp float;
in vec4 v_col;
out vec4 out_col;
void main() {
  out_col = v_col;
}`;

export function parseMeshFrames(text) {
  const t0 = performance.now();
  const frames = [];
  const lines = text.split("\n");
  let cam = { eye: [-2.65, 1.65, -2.55], target: [-0.18, 0.92, -0.42], focal: 355, cx: 200, cy: 212 };
  let bg = [243 / 255, 234 / 255, 219 / 255];
  let opaque = [];
  let trans = [];

  function pushVert(arr, x, y, z, r, g, b, a) {
    arr.push(x, y, z, r, g, b, a);
  }

  for (let i = 0; i < lines.length; i++) {
    const line = lines[i];
    if (line.length === 0) continue;
    const sp0 = line.indexOf(" ");
    if (sp0 <= 0) continue;
    const tag = line.slice(0, sp0);
    const ps = line.slice(sp0 + 1).split(" ");
    if (tag === "cam" && ps.length === 9) {
      cam = {
        eye: [Number(ps[0]), Number(ps[1]), Number(ps[2])],
        target: [Number(ps[3]), Number(ps[4]), Number(ps[5])],
        focal: Number(ps[6]),
        cx: Number(ps[7]),
        cy: Number(ps[8]),
      };
    } else if (tag === "bg" && ps.length === 3) {
      bg = [Number(ps[0]) / 255, Number(ps[1]) / 255, Number(ps[2]) / 255];
    } else if (tag === "t" && ps.length === 13) {
      const aByte = Number(ps[12]);
      const arr = aByte < 255 ? trans : opaque;
      const r = Number(ps[9]) / 255, g = Number(ps[10]) / 255, b = Number(ps[11]) / 255, a = aByte / 255;
      pushVert(arr, Number(ps[0]), Number(ps[1]), Number(ps[2]), r, g, b, a);
      pushVert(arr, Number(ps[3]), Number(ps[4]), Number(ps[5]), r, g, b, a);
      pushVert(arr, Number(ps[6]), Number(ps[7]), Number(ps[8]), r, g, b, a);
    } else if (tag === "q" && ps.length === 16) {
      const aByte = Number(ps[15]);
      const arr = aByte < 255 ? trans : opaque;
      const x0 = Number(ps[0]), y0 = Number(ps[1]), z0 = Number(ps[2]);
      const x1 = Number(ps[3]), y1 = Number(ps[4]), z1 = Number(ps[5]);
      const x2 = Number(ps[6]), y2 = Number(ps[7]), z2 = Number(ps[8]);
      const x3 = Number(ps[9]), y3 = Number(ps[10]), z3 = Number(ps[11]);
      const r = Number(ps[12]) / 255, g = Number(ps[13]) / 255, b = Number(ps[14]) / 255, a = aByte / 255;
      pushVert(arr, x0, y0, z0, r, g, b, a);
      pushVert(arr, x1, y1, z1, r, g, b, a);
      pushVert(arr, x2, y2, z2, r, g, b, a);
      pushVert(arr, x0, y0, z0, r, g, b, a);
      pushVert(arr, x2, y2, z2, r, g, b, a);
      pushVert(arr, x3, y3, z3, r, g, b, a);
    } else if (tag === "frame" && ps.length === 1) {
      const durationMs = Math.max(16, Math.min(5000, Number(ps[0]) || 85));
      frames.push({
        cam,
        bg,
        opaque: new Float32Array(opaque),
        trans: new Float32Array(trans),
        triCount: (opaque.length + trans.length) / 21,
        durationMs,
      });
      opaque = [];
      trans = [];
    }
  }
  return { frames, decodeMs: performance.now() - t0 };
}

function norm3(v) {
  const l = Math.hypot(v[0], v[1], v[2]) || 1;
  return [v[0] / l, v[1] / l, v[2] / l];
}

function cross3(a, b) {
  return [
    a[1] * b[2] - a[2] * b[1],
    a[2] * b[0] - a[0] * b[2],
    a[0] * b[1] - a[1] * b[0],
  ];
}

export function createWebGLRenderer(canvas) {
  const gl = canvas.getContext("webgl2", { antialias: true, alpha: false, depth: true });
  if (!gl) throw new Error("WebGL2 not available in this browser");

  function compile(type, src) {
    const sh = gl.createShader(type);
    gl.shaderSource(sh, src);
    gl.compileShader(sh);
    if (!gl.getShaderParameter(sh, gl.COMPILE_STATUS)) {
      throw new Error(gl.getShaderInfoLog(sh) || "shader compile failed");
    }
    return sh;
  }

  const prog = gl.createProgram();
  gl.attachShader(prog, compile(gl.VERTEX_SHADER, VS_SRC));
  gl.attachShader(prog, compile(gl.FRAGMENT_SHADER, FS_SRC));
  gl.linkProgram(prog);
  if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) {
    throw new Error(gl.getProgramInfoLog(prog) || "program link failed");
  }

  const uEye = gl.getUniformLocation(prog, "u_eye");
  const uRight = gl.getUniformLocation(prog, "u_right");
  const uUp = gl.getUniformLocation(prog, "u_up");
  const uFwd = gl.getUniformLocation(prog, "u_fwd");
  const uProj = gl.getUniformLocation(prog, "u_proj");

  const vao = gl.createVertexArray();
  const vbo = gl.createBuffer();
  gl.bindVertexArray(vao);
  gl.bindBuffer(gl.ARRAY_BUFFER, vbo);
  gl.enableVertexAttribArray(0);
  gl.vertexAttribPointer(0, 3, gl.FLOAT, false, 7 * 4, 0);
  gl.enableVertexAttribArray(1);
  gl.vertexAttribPointer(1, 4, gl.FLOAT, false, 7 * 4, 3 * 4);

  gl.enable(gl.DEPTH_TEST);
  gl.depthFunc(gl.LESS);
  gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA);

  function renderFrame(frame, orbitYaw = 0, orbitPitch = 0) {
    const { cam, bg, opaque, trans } = frame;
    const dx = cam.eye[0] - cam.target[0];
    const dy = cam.eye[1] - cam.target[1];
    const dz = cam.eye[2] - cam.target[2];
    const radius = Math.hypot(dx, dy, dz);
    const baseYaw = Math.atan2(dx, dz);
    const basePitch = Math.asin(Math.max(-0.98, Math.min(0.98, dy / radius)));
    const yaw = baseYaw + orbitYaw;
    const pitch = Math.max(-0.25, Math.min(1.35, basePitch + orbitPitch));
    const eye = [
      cam.target[0] + radius * Math.cos(pitch) * Math.sin(yaw),
      cam.target[1] + radius * Math.sin(pitch),
      cam.target[2] + radius * Math.cos(pitch) * Math.cos(yaw),
    ];
    const fwd = norm3([cam.target[0] - eye[0], cam.target[1] - eye[1], cam.target[2] - eye[2]]);
    const right = norm3(cross3([0, 1, 0], fwd));
    const up = cross3(fwd, right);

    gl.viewport(0, 0, canvas.width, canvas.height);
    gl.clearColor(bg[0], bg[1], bg[2], 1.0);
    gl.depthMask(true);
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);

    gl.useProgram(prog);
    gl.bindVertexArray(vao);
    gl.uniform3fv(uEye, eye);
    gl.uniform3fv(uRight, right);
    gl.uniform3fv(uUp, up);
    gl.uniform3fv(uFwd, fwd);
    gl.uniform3f(uProj, cam.focal, cam.cx, cam.cy);

    // 1. Opaque pass (writes depth)
    gl.disable(gl.BLEND);
    gl.depthMask(true);
    gl.bindBuffer(gl.ARRAY_BUFFER, vbo);
    gl.bufferData(gl.ARRAY_BUFFER, opaque, gl.STREAM_DRAW);
    gl.drawArrays(gl.TRIANGLES, 0, opaque.length / 7);

    // 2. Translucent pass (reads depth, does not write depth)
    if (trans.length > 0) {
      gl.enable(gl.BLEND);
      gl.depthMask(false);
      gl.bufferData(gl.ARRAY_BUFFER, trans, gl.STREAM_DRAW);
      gl.drawArrays(gl.TRIANGLES, 0, trans.length / 7);
      gl.depthMask(true);
      gl.disable(gl.BLEND);
    }
  }

  return { renderFrame };
}
