// Thin WebGL2 hardware Z-buffer + 4x MSAA host for Kava World-space 3D meshes.
// Supports:
//  - Inverted-hull silhouette outlines along smooth vertex normals (perspective-scaled)
//  - Soft cel (toon) / smooth hemisphere / flat shading in fragment shader
//  - Depth-biased screen-space quad 3D box crease lines
//  - Depth-tested soft radial 3D billboards (billowing steam puffs, sorted far-to-near)
//  - Exact match to `xmas_stage.kava` Camera projection + drag-to-orbit inspection

const LINE_VS = `#version 300 es
precision highp float;
layout(location = 0) in vec3 a_pos;
layout(location = 1) in vec3 a_other;
layout(location = 2) in vec4 a_col; // rgb + side (+1 or -1 in .a)
uniform vec3 u_eye;
uniform vec3 u_right;
uniform vec3 u_up;
uniform vec3 u_fwd;
uniform vec3 u_proj;
uniform vec2 u_viewport;
uniform float u_line_px;
uniform float u_z_bias;
out vec4 v_col;
vec4 project_world(vec3 p, out float z_out) {
  vec3 d = p - u_eye;
  float rx = dot(d, u_right);
  float uy = dot(d, u_up);
  float z  = max(0.101, dot(d, u_fwd));
  z_out = z;
  float focal = u_proj.x;
  float cx = u_proj.y;
  float cy = u_proj.z;
  float near = 0.1;
  float far  = 40.0;
  float clip_x = (rx * focal + z * (cx - 200.0)) / 200.0;
  float clip_y = (uy * focal + z * (200.0 - cy)) / 200.0;
  float clip_z = (z * (far + near) - 2.0 * near * far) / (far - near) + u_z_bias * z;
  return vec4(clip_x, clip_y, clip_z, z);
}
void main() {
  float za, zb;
  vec4 ca = project_world(a_pos, za);
  vec4 cb = project_world(a_other, zb);
  vec2 ndc_a = ca.xy / ca.w;
  vec2 ndc_b = cb.xy / cb.w;
  vec2 half_vp = u_viewport * 0.5;
  vec2 dir_px = (ndc_b - ndc_a) * half_vp;
  float len_px = length(dir_px);
  vec2 perp_px = len_px > 0.001 ? vec2(-dir_px.y, dir_px.x) / len_px : vec2(0.0, 1.0);
  float side = a_col.a;
  vec2 off_ndc = (perp_px * (side * u_line_px * 0.5)) / half_vp;
  ca.xy += off_ndc * ca.w;
  gl_Position = ca;
  v_col = vec4(a_col.rgb, 1.0);
}`;

const LINE_FS = `#version 300 es
precision highp float;
in vec4 v_col;
out vec4 out_col;
void main() {
  out_col = v_col;
}`;

const PUFF_VS = `#version 300 es
precision highp float;
layout(location = 0) in vec3 a_center;
layout(location = 1) in vec3 a_corner; // (u in {-1,1}, v in {-1,1}, radius_m)
layout(location = 2) in vec4 a_col;
uniform vec3 u_eye;
uniform vec3 u_right;
uniform vec3 u_up;
uniform vec3 u_fwd;
uniform vec3 u_proj;
out vec2 v_uv;
out vec4 v_col;
void main() {
  vec3 pos = a_center + (u_right * a_corner.x + u_up * a_corner.y) * a_corner.z;
  vec3 d = pos - u_eye;
  float rx = dot(d, u_right);
  float uy = dot(d, u_up);
  float z  = max(0.101, dot(d, u_fwd));
  float focal = u_proj.x;
  float cx = u_proj.y;
  float cy = u_proj.z;
  float near = 0.1;
  float far  = 40.0;
  float clip_x = (rx * focal + z * (cx - 200.0)) / 200.0;
  float clip_y = (uy * focal + z * (200.0 - cy)) / 200.0;
  float clip_z = (z * (far + near) - 2.0 * near * far) / (far - near);
  gl_Position = vec4(clip_x, clip_y, clip_z, z);
  v_uv = a_corner.xy;
  v_col = a_col;
}`;

const PUFF_FS = `#version 300 es
precision highp float;
in vec2 v_uv;
in vec4 v_col;
out vec4 out_col;
void main() {
  float r = length(v_uv);
  if (r >= 1.0) discard;
  // Soft billowing storybook cloud disc with subtle top-lit volume shading
  float soft = 1.0 - smoothstep(0.42, 1.0, r);
  vec3 cloud = v_col.rgb * mix(vec3(0.90, 0.93, 0.97), vec3(1.0, 1.0, 1.0), 0.5 + 0.5 * v_uv.y);
  out_col = vec4(cloud, v_col.a * soft);
}`;

const MAIN_VS = `#version 300 es
precision highp float;
layout(location = 0) in vec3 a_pos;
layout(location = 1) in vec3 a_norm;
layout(location = 2) in vec4 a_col;
uniform vec3 u_eye;
uniform vec3 u_right;
uniform vec3 u_up;
uniform vec3 u_fwd;
uniform vec3 u_proj; // (focal, cx, cy) on 400x400 logical canvas
uniform float u_extrude; // >0 for inverted-hull outline pass
uniform float u_z_bias;  // negative pulls slightly closer (for crease lines)
out vec3 v_world;
out vec3 v_norm;
out vec4 v_col;
void main() {
  vec3 pos = a_pos;
  vec3 d0 = pos - u_eye;
  float z0 = max(0.2, dot(d0, u_fwd));
  if (u_extrude > 0.0) {
    pos += normalize(a_norm) * (u_extrude * z0);
  }
  vec3 d = pos - u_eye;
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
  float clip_z = (z * (far + near) - 2.0 * near * far) / (far - near) + u_z_bias * z;
  gl_Position = vec4(clip_x, clip_y, clip_z, z);
  v_world = pos;
  v_norm = a_norm;
  v_col = a_col;
}`;

const MAIN_FS = `#version 300 es
precision highp float;
in vec3 v_world;
in vec3 v_norm;
in vec4 v_col;
uniform vec3 u_eye;
uniform int u_mode; // 0=soft cel, 1=smooth lit, 2=flat, 3=ink outline, 4=fresnel steam, 5=crease line
uniform vec3 u_ink_col;
out vec4 out_col;
void main() {
  if (u_mode == 3) {
    out_col = vec4(u_ink_col, 1.0);
    return;
  }
  if (u_mode == 5 || u_mode == 2) {
    out_col = v_col;
    return;
  }
  vec3 n = normalize(v_norm);
  vec3 v = normalize(u_eye - v_world);
  if (u_mode == 4) {
    // Soft Fresnel-faded billowing steam puff
    float ndv = abs(dot(n, v));
    float alpha = v_col.a * pow(ndv, 1.35);
    out_col = vec4(v_col.rgb, alpha);
    return;
  }
  vec3 key_dir = normalize(vec3(-0.46, 0.78, -0.42));
  float ndl = dot(n, key_dir);
  float hemi = 0.5 + 0.5 * n.y;
  vec3 warm = vec3(1.03, 1.01, 0.97);
  vec3 cool = vec3(0.88, 0.92, 0.98);
  if (u_mode == 0) {
    // Soft storybook 3-band cel shading + subtle warm/cool tint
    float band = 0.68
      + 0.18 * smoothstep(-0.12, 0.04, ndl)
      + 0.16 * smoothstep(0.42, 0.58, ndl);
    vec3 tint = mix(cool, warm, smoothstep(-0.1, 0.4, ndl));
    float rim = 0.04 * pow(1.0 - max(0.0, abs(dot(n, v))), 2.5) * max(0.0, ndl + 0.3);
    out_col = vec4(clamp(v_col.rgb * band * tint + vec3(rim), 0.0, 1.0), v_col.a);
  } else {
    // Smooth hemisphere + Lambertian lighting
    float lit = 0.58 + 0.34 * max(0.0, ndl) + 0.10 * hemi;
    vec3 tint = mix(cool, warm, max(0.0, ndl));
    out_col = vec4(clamp(v_col.rgb * lit * tint, 0.0, 1.0), v_col.a);
  }
}`;

function cross3(a, b) {
  return [
    a[1] * b[2] - a[2] * b[1],
    a[2] * b[0] - a[0] * b[2],
    a[0] * b[1] - a[1] * b[0],
  ];
}

function dot3(a, b) {
  return a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
}

function norm3(v) {
  const l = Math.hypot(v[0], v[1], v[2]) || 1;
  return [v[0] / l, v[1] / l, v[2] / l];
}

// Push a triangle with canonical outward CCW screen winding relative to its outward normal
// (remember: our camera clip space has +z into screen, so outward CCW has dot(cross(p1-p0,p2-p0), N) < 0).
function pushCanonTri(arr, p0, n0, p1, n1, p2, n2, r, g, b, a) {
  const e1 = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
  const e2 = [p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]];
  const avgN = [n0[0] + n1[0] + n2[0], n0[1] + n1[1] + n2[1], n0[2] + n1[2] + n2[2]];
  if (dot3(cross3(e1, e2), avgN) > 0) {
    arr.push(
      p0[0], p0[1], p0[2], n0[0], n0[1], n0[2], r, g, b, a,
      p2[0], p2[1], p2[2], n2[0], n2[1], n2[2], r, g, b, a,
      p1[0], p1[1], p1[2], n1[0], n1[1], n1[2], r, g, b, a
    );
  } else {
    arr.push(
      p0[0], p0[1], p0[2], n0[0], n0[1], n0[2], r, g, b, a,
      p1[0], p1[1], p1[2], n1[0], n1[1], n1[2], r, g, b, a,
      p2[0], p2[1], p2[2], n2[0], n2[1], n2[2], r, g, b, a
    );
  }
}

export function parseMeshFrames(text) {
  const t0 = performance.now();
  const frames = [];
  const lines = text.split("\n");
  let cam = { eye: [-2.65, 1.65, -2.55], target: [-0.18, 0.92, -0.42], focal: 355, cx: 200, cy: 212 };
  let bg = [243 / 255, 234 / 255, 219 / 255];
  let opaque = [];
  let outlined = [];
  let trans = [];
  let creases = [];
  let puffs = [];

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
    } else if (tag === "p" && ps.length === 8) {
      puffs.push({
        x: Number(ps[0]),
        y: Number(ps[1]),
        z: Number(ps[2]),
        rad: Number(ps[3]),
        r: Number(ps[4]) / 255,
        g: Number(ps[5]) / 255,
        b: Number(ps[6]) / 255,
        a: Number(ps[7]) / 255,
      });
    } else if (tag === "l" && ps.length === 9) {
      const ax = Number(ps[0]), ay = Number(ps[1]), az = Number(ps[2]);
      const bx = Number(ps[3]), by = Number(ps[4]), bz = Number(ps[5]);
      const r = Number(ps[6]) / 255, g = Number(ps[7]) / 255, b = Number(ps[8]) / 255;
      // Note: at B (other=A), dir_px reverses, so B(-1) aligns with A(+1) and B(+1) with A(-1).
      creases.push(
        ax, ay, az, bx, by, bz, r, g, b, -1,
        ax, ay, az, bx, by, bz, r, g, b,  1,
        bx, by, bz, ax, ay, az, r, g, b, -1,
        ax, ay, az, bx, by, bz, r, g, b, -1,
        bx, by, bz, ax, ay, az, r, g, b, -1,
        bx, by, bz, ax, ay, az, r, g, b,  1
      );
    } else if (tag === "t" && ps.length === 17) {
      const p0 = [Number(ps[0]), Number(ps[1]), Number(ps[2])];
      const p1 = [Number(ps[3]), Number(ps[4]), Number(ps[5])];
      const p2 = [Number(ps[6]), Number(ps[7]), Number(ps[8])];
      const n = [Number(ps[9]), Number(ps[10]), Number(ps[11])];
      const r = Number(ps[12]) / 255, g = Number(ps[13]) / 255, b = Number(ps[14]) / 255;
      const aByte = Number(ps[15]), outFlag = Number(ps[16]);
      const arr = aByte < 255 ? trans : opaque;
      pushCanonTri(arr, p0, n, p1, n, p2, n, r, g, b, aByte / 255);
      if (outFlag === 1 && aByte === 255) {
        pushCanonTri(outlined, p0, n, p1, n, p2, n, r, g, b, 1);
      }
    } else if (tag === "q" && ps.length === 20) {
      const p0 = [Number(ps[0]), Number(ps[1]), Number(ps[2])];
      const p1 = [Number(ps[3]), Number(ps[4]), Number(ps[5])];
      const p2 = [Number(ps[6]), Number(ps[7]), Number(ps[8])];
      const p3 = [Number(ps[9]), Number(ps[10]), Number(ps[11])];
      const n = [Number(ps[12]), Number(ps[13]), Number(ps[14])];
      const r = Number(ps[15]) / 255, g = Number(ps[16]) / 255, b = Number(ps[17]) / 255;
      const aByte = Number(ps[18]), outFlag = Number(ps[19]);
      const arr = aByte < 255 ? trans : opaque;
      pushCanonTri(arr, p0, n, p1, n, p2, n, r, g, b, aByte / 255);
      pushCanonTri(arr, p0, n, p2, n, p3, n, r, g, b, aByte / 255);
      if (outFlag === 1 && aByte === 255) {
        pushCanonTri(outlined, p0, n, p1, n, p2, n, r, g, b, 1);
        pushCanonTri(outlined, p0, n, p2, n, p3, n, r, g, b, 1);
      }
    } else if (tag === "qs" && ps.length === 29) {
      const p0 = [Number(ps[0]), Number(ps[1]), Number(ps[2])];
      const n0 = [Number(ps[3]), Number(ps[4]), Number(ps[5])];
      const p1 = [Number(ps[6]), Number(ps[7]), Number(ps[8])];
      const n1 = [Number(ps[9]), Number(ps[10]), Number(ps[11])];
      const p2 = [Number(ps[12]), Number(ps[13]), Number(ps[14])];
      const n2 = [Number(ps[15]), Number(ps[16]), Number(ps[17])];
      const p3 = [Number(ps[18]), Number(ps[19]), Number(ps[20])];
      const n3 = [Number(ps[21]), Number(ps[22]), Number(ps[23])];
      const r = Number(ps[24]) / 255, g = Number(ps[25]) / 255, b = Number(ps[26]) / 255;
      const aByte = Number(ps[27]), outFlag = Number(ps[28]);
      const arr = aByte < 255 ? trans : opaque;
      pushCanonTri(arr, p0, n0, p1, n1, p2, n2, r, g, b, aByte / 255);
      pushCanonTri(arr, p0, n0, p2, n2, p3, n3, r, g, b, aByte / 255);
      if (outFlag === 1 && aByte === 255) {
        pushCanonTri(outlined, p0, n0, p1, n1, p2, n2, r, g, b, 1);
        pushCanonTri(outlined, p0, n0, p2, n2, p3, n3, r, g, b, 1);
      }
    } else if (tag === "frame" && ps.length === 1) {
      const durationMs = Math.max(16, Math.min(5000, Number(ps[0]) || 85));
      frames.push({
        cam,
        bg,
        opaque: new Float32Array(opaque),
        outlined: new Float32Array(outlined),
        trans: new Float32Array(trans),
        creases: new Float32Array(creases),
        puffs,
        triCount: (opaque.length + trans.length) / 30,
        lineCount: creases.length / 60,
        durationMs,
      });
      opaque = [];
      outlined = [];
      trans = [];
      creases = [];
      puffs = [];
    }
  }
  return { frames, decodeMs: performance.now() - t0 };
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
  gl.attachShader(prog, compile(gl.VERTEX_SHADER, MAIN_VS));
  gl.attachShader(prog, compile(gl.FRAGMENT_SHADER, MAIN_FS));
  gl.linkProgram(prog);
  if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) {
    throw new Error(gl.getProgramInfoLog(prog) || "program link failed");
  }

  const lineProg = gl.createProgram();
  gl.attachShader(lineProg, compile(gl.VERTEX_SHADER, LINE_VS));
  gl.attachShader(lineProg, compile(gl.FRAGMENT_SHADER, LINE_FS));
  gl.linkProgram(lineProg);
  if (!gl.getProgramParameter(lineProg, gl.LINK_STATUS)) {
    throw new Error(gl.getProgramInfoLog(lineProg) || "line program link failed");
  }

  const puffProg = gl.createProgram();
  gl.attachShader(puffProg, compile(gl.VERTEX_SHADER, PUFF_VS));
  gl.attachShader(puffProg, compile(gl.FRAGMENT_SHADER, PUFF_FS));
  gl.linkProgram(puffProg);
  if (!gl.getProgramParameter(puffProg, gl.LINK_STATUS)) {
    throw new Error(gl.getProgramInfoLog(puffProg) || "puff program link failed");
  }

  const uEye = gl.getUniformLocation(prog, "u_eye");
  const uRight = gl.getUniformLocation(prog, "u_right");
  const uUp = gl.getUniformLocation(prog, "u_up");
  const uFwd = gl.getUniformLocation(prog, "u_fwd");
  const uProj = gl.getUniformLocation(prog, "u_proj");
  const uExtrude = gl.getUniformLocation(prog, "u_extrude");
  const uZBias = gl.getUniformLocation(prog, "u_z_bias");
  const uMode = gl.getUniformLocation(prog, "u_mode");
  const uInkCol = gl.getUniformLocation(prog, "u_ink_col");

  const luEye = gl.getUniformLocation(lineProg, "u_eye");
  const luRight = gl.getUniformLocation(lineProg, "u_right");
  const luUp = gl.getUniformLocation(lineProg, "u_up");
  const luFwd = gl.getUniformLocation(lineProg, "u_fwd");
  const luProj = gl.getUniformLocation(lineProg, "u_proj");
  const luViewport = gl.getUniformLocation(lineProg, "u_viewport");
  const luLinePx = gl.getUniformLocation(lineProg, "u_line_px");
  const luZBias = gl.getUniformLocation(lineProg, "u_z_bias");

  const puEye = gl.getUniformLocation(puffProg, "u_eye");
  const puRight = gl.getUniformLocation(puffProg, "u_right");
  const puUp = gl.getUniformLocation(puffProg, "u_up");
  const puFwd = gl.getUniformLocation(puffProg, "u_fwd");
  const puProj = gl.getUniformLocation(puffProg, "u_proj");

  const vao = gl.createVertexArray();
  const vbo = gl.createBuffer();
  gl.bindVertexArray(vao);
  gl.bindBuffer(gl.ARRAY_BUFFER, vbo);
  const STRIDE = 10 * 4;
  gl.enableVertexAttribArray(0);
  gl.vertexAttribPointer(0, 3, gl.FLOAT, false, STRIDE, 0);
  gl.enableVertexAttribArray(1);
  gl.vertexAttribPointer(1, 3, gl.FLOAT, false, STRIDE, 3 * 4);
  gl.enableVertexAttribArray(2);
  gl.vertexAttribPointer(2, 4, gl.FLOAT, false, STRIDE, 6 * 4);

  gl.enable(gl.DEPTH_TEST);
  gl.depthFunc(gl.LESS);
  gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA);

  function renderFrame(frame, opts = {}) {
    const {
      orbitYaw = 0,
      orbitPitch = 0,
      showOutlines = true,
      showCreases = true,
      shadeMode = 0, // 0=soft cel, 1=smooth, 2=flat
    } = opts;
    const { cam, bg, opaque, outlined, trans, creases } = frame;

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
    gl.bindBuffer(gl.ARRAY_BUFFER, vbo);
    gl.uniform3fv(uEye, eye);
    gl.uniform3fv(uRight, right);
    gl.uniform3fv(uUp, up);
    gl.uniform3fv(uFwd, fwd);
    gl.uniform3f(uProj, cam.focal, cam.cx, cam.cy);
    gl.uniform3f(uInkCol, 0.16, 0.21, 0.28);

    // 1. Opaque shaded pass
    gl.disable(gl.BLEND);
    gl.disable(gl.CULL_FACE);
    gl.depthMask(true);
    gl.uniform1f(uExtrude, 0.0);
    gl.uniform1f(uZBias, 0.0);
    gl.uniform1i(uMode, shadeMode);
    gl.bufferData(gl.ARRAY_BUFFER, opaque, gl.STREAM_DRAW);
    gl.drawArrays(gl.TRIANGLES, 0, opaque.length / 10);

    // 2. Inverted-hull silhouette outlines (back faces extruded outward along smooth vertex normals)
    if (showOutlines && outlined.length > 0) {
      gl.enable(gl.CULL_FACE);
      gl.cullFace(gl.FRONT);
      gl.uniform1f(uExtrude, 0.0028);
      gl.uniform1f(uZBias, 0.0);
      gl.uniform1i(uMode, 3);
      gl.bufferData(gl.ARRAY_BUFFER, outlined, gl.STREAM_DRAW);
      gl.drawArrays(gl.TRIANGLES, 0, outlined.length / 10);
      gl.disable(gl.CULL_FACE);
    }

    // 3. Crisp screen-space quad 3D box crease edges (uniform width on all GPUs & DPRs)
    if (showCreases && creases.length > 0) {
      const dpr = canvas.clientWidth > 0 ? canvas.width / canvas.clientWidth : 1.0;
      gl.useProgram(lineProg);
      gl.bindVertexArray(vao);
      gl.bindBuffer(gl.ARRAY_BUFFER, vbo);
      gl.uniform3fv(luEye, eye);
      gl.uniform3fv(luRight, right);
      gl.uniform3fv(luUp, up);
      gl.uniform3fv(luFwd, fwd);
      gl.uniform3f(luProj, cam.focal, cam.cx, cam.cy);
      gl.uniform2f(luViewport, canvas.width, canvas.height);
      gl.uniform1f(luLinePx, 1.45 * dpr);
      gl.uniform1f(luZBias, -0.0010);
      gl.bufferData(gl.ARRAY_BUFFER, creases, gl.STREAM_DRAW);
      gl.drawArrays(gl.TRIANGLES, 0, creases.length / 10);
      gl.useProgram(prog);
    }

    // 4. Translucent depth-tested soft volumetric billboards (sorted far-to-near for active orbit camera!)
    const { puffs } = frame;
    if (puffs && puffs.length > 0) {
      const sorted = puffs
        .map((p) => ({
          p,
          d: (p.x - eye[0]) * fwd[0] + (p.y - eye[1]) * fwd[1] + (p.z - eye[2]) * fwd[2],
        }))
        .sort((a, b) => b.d - a.d);
      const data = new Float32Array(sorted.length * 60);
      let off = 0;
      for (const { p } of sorted) {
        const { x, y, z, rad, r, g, b, a } = p;
        data.set([
          x, y, z, -1, -1, rad, r, g, b, a,
          x, y, z,  1, -1, rad, r, g, b, a,
          x, y, z,  1,  1, rad, r, g, b, a,
          x, y, z, -1, -1, rad, r, g, b, a,
          x, y, z,  1,  1, rad, r, g, b, a,
          x, y, z, -1,  1, rad, r, g, b, a,
        ], off);
        off += 60;
      }
      gl.enable(gl.BLEND);
      gl.depthMask(false);
      gl.disable(gl.CULL_FACE);
      gl.useProgram(puffProg);
      gl.bindVertexArray(vao);
      gl.bindBuffer(gl.ARRAY_BUFFER, vbo);
      gl.uniform3fv(puEye, eye);
      gl.uniform3fv(puRight, right);
      gl.uniform3fv(puUp, up);
      gl.uniform3fv(puFwd, fwd);
      gl.uniform3f(puProj, cam.focal, cam.cx, cam.cy);
      gl.bufferData(gl.ARRAY_BUFFER, data, gl.STREAM_DRAW);
      gl.drawArrays(gl.TRIANGLES, 0, data.length / 10);
      gl.depthMask(true);
      gl.disable(gl.BLEND);
      gl.useProgram(prog);
    }

    // 5. Any remaining translucent triangle meshes
    if (trans.length > 0) {
      gl.enable(gl.BLEND);
      gl.depthMask(false);
      gl.enable(gl.CULL_FACE);
      gl.cullFace(gl.BACK);
      gl.uniform1f(uExtrude, 0.0);
      gl.uniform1f(uZBias, 0.0);
      gl.uniform1i(uMode, 4);
      gl.bufferData(gl.ARRAY_BUFFER, trans, gl.STREAM_DRAW);
      gl.drawArrays(gl.TRIANGLES, 0, trans.length / 10);
      gl.disable(gl.CULL_FACE);
      gl.depthMask(true);
      gl.disable(gl.BLEND);
    }
  }

  return { renderFrame };
}
