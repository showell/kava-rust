// Thin WebGL2 hardware Z-buffer + 4x MSAA monitor for `K3D1` World-space 3D frames.
// Consumes frames decoded by `k3d_decoder.mjs`:
//  - Opaque & translucent meshes in tight 28-byte/vertex layout (6 x f32 + 4 x u8 RGBA)
//  - Perspective-scaled inverted-hull silhouette outlines along smooth vertex normals
//  - Crisp screen-space quad 3D box crease lines with per-edge logical pixel width
//  - Depth-tested soft volumetric 3D billboards sorted far-to-near per active orbit camera

import { VERTEX_STRIDE } from "./k3d_decoder.mjs";

const LINE_VS = `#version 300 es
precision highp float;
layout(location = 0) in vec3 a_pos;
layout(location = 1) in vec3 a_other;
layout(location = 2) in vec4 a_col; // rgb + signed width_px (+w or -w in .a)
uniform vec3 u_eye;
uniform vec3 u_right;
uniform vec3 u_up;
uniform vec3 u_fwd;
uniform vec3 u_proj;
uniform vec2 u_viewport;
uniform float u_dpr;
uniform float u_z_bias;
out vec4 v_col;
vec4 project_world(vec3 p) {
  vec3 d = p - u_eye;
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
  float clip_z = (z * (far + near) - 2.0 * near * far) / (far - near) + u_z_bias * z;
  return vec4(clip_x, clip_y, clip_z, z);
}
void main() {
  vec4 ca = project_world(a_pos);
  vec4 cb = project_world(a_other);
  vec2 ndc_a = ca.xy / ca.w;
  vec2 ndc_b = cb.xy / cb.w;
  vec2 half_vp = u_viewport * 0.5;
  vec2 dir_px = (ndc_b - ndc_a) * half_vp;
  float len_px = length(dir_px);
  vec2 perp_px = len_px > 0.001 ? vec2(-dir_px.y, dir_px.x) / len_px : vec2(0.0, 1.0);
  vec2 off_ndc = (perp_px * (a_col.a * u_dpr * 0.5)) / half_vp;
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
uniform float u_z_bias;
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
uniform int u_mode; // 0=soft cel, 1=smooth lit, 2=flat, 3=ink outline, 4=fresnel trans
uniform vec3 u_ink_col;
out vec4 out_col;
void main() {
  if (u_mode == 3) {
    out_col = vec4(u_ink_col, 1.0);
    return;
  }
  if (u_mode == 2) {
    out_col = v_col;
    return;
  }
  vec3 n = normalize(v_norm);
  vec3 v = normalize(u_eye - v_world);
  if (u_mode == 4) {
    float ndv = abs(dot(n, v));
    out_col = vec4(v_col.rgb, v_col.a * pow(ndv, 1.35));
    return;
  }
  vec3 key_dir = normalize(vec3(-0.46, 0.78, -0.42));
  float ndl = dot(n, key_dir);
  float hemi = 0.5 + 0.5 * n.y;
  vec3 warm = vec3(1.03, 1.01, 0.97);
  vec3 cool = vec3(0.88, 0.92, 0.98);
  if (u_mode == 0) {
    float band = 0.68
      + 0.18 * smoothstep(-0.12, 0.04, ndl)
      + 0.16 * smoothstep(0.42, 0.58, ndl);
    vec3 tint = mix(cool, warm, smoothstep(-0.1, 0.4, ndl));
    float rim = 0.04 * pow(1.0 - max(0.0, abs(dot(n, v))), 2.5) * max(0.0, ndl + 0.3);
    out_col = vec4(clamp(v_col.rgb * band * tint + vec3(rim), 0.0, 1.0), v_col.a);
  } else {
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

function norm3(v) {
  const l = Math.hypot(v[0], v[1], v[2]) || 1;
  return [v[0] / l, v[1] / l, v[2] / l];
}

export function createWebGLRenderer(canvas) {
  const gl = canvas.getContext("webgl2", { antialias: true, alpha: false, depth: true });
  if (!gl) throw new Error("WebGL2 not available in this browser");

  function linkProg(vsSrc, fsSrc) {
    const compile = (type, src) => {
      const sh = gl.createShader(type);
      gl.shaderSource(sh, src);
      gl.compileShader(sh);
      if (!gl.getShaderParameter(sh, gl.COMPILE_STATUS)) {
        throw new Error(gl.getShaderInfoLog(sh) || "shader compile failed");
      }
      return sh;
    };
    const p = gl.createProgram();
    const vs = compile(gl.VERTEX_SHADER, vsSrc);
    const fs = compile(gl.FRAGMENT_SHADER, fsSrc);
    gl.attachShader(p, vs);
    gl.attachShader(p, fs);
    gl.linkProgram(p);
    gl.deleteShader(vs);
    gl.deleteShader(fs);
    if (!gl.getProgramParameter(p, gl.LINK_STATUS)) {
      throw new Error(gl.getProgramInfoLog(p) || "program link failed");
    }
    return p;
  }

  const prog = linkProg(MAIN_VS, MAIN_FS);
  const lineProg = linkProg(LINE_VS, LINE_FS);
  const puffProg = linkProg(PUFF_VS, PUFF_FS);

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
  const luDpr = gl.getUniformLocation(lineProg, "u_dpr");
  const luZBias = gl.getUniformLocation(lineProg, "u_z_bias");

  const puEye = gl.getUniformLocation(puffProg, "u_eye");
  const puRight = gl.getUniformLocation(puffProg, "u_right");
  const puUp = gl.getUniformLocation(puffProg, "u_up");
  const puFwd = gl.getUniformLocation(puffProg, "u_fwd");
  const puProj = gl.getUniformLocation(puffProg, "u_proj");

  // VAO 1: 28-byte-per-vertex mesh stream (6 x f32 + 4 x u8 normalized RGBA)
  const meshVao = gl.createVertexArray();
  const meshVbo = gl.createBuffer();
  gl.bindVertexArray(meshVao);
  gl.bindBuffer(gl.ARRAY_BUFFER, meshVbo);
  gl.enableVertexAttribArray(0);
  gl.vertexAttribPointer(0, 3, gl.FLOAT, false, VERTEX_STRIDE, 0);
  gl.enableVertexAttribArray(1);
  gl.vertexAttribPointer(1, 3, gl.FLOAT, false, VERTEX_STRIDE, 12);
  gl.enableVertexAttribArray(2);
  gl.vertexAttribPointer(2, 4, gl.UNSIGNED_BYTE, true, VERTEX_STRIDE, 24);

  // VAO 2: 40-byte-per-vertex FX stream (creases & soft billboards, 10 x f32)
  const fxVao = gl.createVertexArray();
  const fxVbo = gl.createBuffer();
  gl.bindVertexArray(fxVao);
  gl.bindBuffer(gl.ARRAY_BUFFER, fxVbo);
  gl.enableVertexAttribArray(0);
  gl.vertexAttribPointer(0, 3, gl.FLOAT, false, 40, 0);
  gl.enableVertexAttribArray(1);
  gl.vertexAttribPointer(1, 3, gl.FLOAT, false, 40, 12);
  gl.enableVertexAttribArray(2);
  gl.vertexAttribPointer(2, 4, gl.FLOAT, false, 40, 24);

  gl.enable(gl.DEPTH_TEST);
  gl.depthFunc(gl.LESS);
  gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA);

  function renderFrame(frame, opts = {}) {
    const {
      orbitYaw = 0,
      orbitPitch = 0,
      showOutlines = true,
      showCreases = true,
      shadeMode = 0,
    } = opts;
    const { cam, bg, opaque, opaqueVerts, outlined, outlinedVerts, trans, transVerts, creases, creaseVerts, puffs } = frame;

    const dx = cam.eye[0] - cam.target[0];
    const dy = cam.eye[1] - cam.target[1];
    const dz = cam.eye[2] - cam.target[2];
    const radius = Math.max(1e-4, Math.hypot(dx, dy, dz));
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
    gl.bindVertexArray(meshVao);
    gl.bindBuffer(gl.ARRAY_BUFFER, meshVbo);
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
    if (opaqueVerts > 0) {
      gl.bufferData(gl.ARRAY_BUFFER, opaque, gl.STREAM_DRAW);
      gl.drawArrays(gl.TRIANGLES, 0, opaqueVerts);
    }

    // 2. Inverted-hull silhouette outlines
    if (showOutlines && outlinedVerts > 0) {
      gl.enable(gl.CULL_FACE);
      gl.cullFace(gl.FRONT);
      gl.uniform1f(uExtrude, 0.0028);
      gl.uniform1f(uZBias, 0.0);
      gl.uniform1i(uMode, 3);
      gl.bufferData(gl.ARRAY_BUFFER, outlined, gl.STREAM_DRAW);
      gl.drawArrays(gl.TRIANGLES, 0, outlinedVerts);
      gl.disable(gl.CULL_FACE);
    }

    // 3. Crisp screen-space quad 3D box crease edges
    if (showCreases && creaseVerts > 0) {
      const dpr = canvas.clientWidth > 0 ? canvas.width / canvas.clientWidth : 1.0;
      gl.useProgram(lineProg);
      gl.bindVertexArray(fxVao);
      gl.bindBuffer(gl.ARRAY_BUFFER, fxVbo);
      gl.uniform3fv(luEye, eye);
      gl.uniform3fv(luRight, right);
      gl.uniform3fv(luUp, up);
      gl.uniform3fv(luFwd, fwd);
      gl.uniform3f(luProj, cam.focal, cam.cx, cam.cy);
      gl.uniform2f(luViewport, canvas.width, canvas.height);
      gl.uniform1f(luDpr, dpr);
      gl.uniform1f(luZBias, -0.0010);
      gl.bufferData(gl.ARRAY_BUFFER, creases, gl.STREAM_DRAW);
      gl.drawArrays(gl.TRIANGLES, 0, creaseVerts);
    }

    // 4. Depth-tested soft volumetric billboards (sorted far-to-near for active orbit camera)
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
        data[off++] = x; data[off++] = y; data[off++] = z; data[off++] = -1; data[off++] = -1; data[off++] = rad; data[off++] = r; data[off++] = g; data[off++] = b; data[off++] = a;
        data[off++] = x; data[off++] = y; data[off++] = z; data[off++] =  1; data[off++] = -1; data[off++] = rad; data[off++] = r; data[off++] = g; data[off++] = b; data[off++] = a;
        data[off++] = x; data[off++] = y; data[off++] = z; data[off++] =  1; data[off++] =  1; data[off++] = rad; data[off++] = r; data[off++] = g; data[off++] = b; data[off++] = a;
        data[off++] = x; data[off++] = y; data[off++] = z; data[off++] = -1; data[off++] = -1; data[off++] = rad; data[off++] = r; data[off++] = g; data[off++] = b; data[off++] = a;
        data[off++] = x; data[off++] = y; data[off++] = z; data[off++] =  1; data[off++] =  1; data[off++] = rad; data[off++] = r; data[off++] = g; data[off++] = b; data[off++] = a;
        data[off++] = x; data[off++] = y; data[off++] = z; data[off++] = -1; data[off++] =  1; data[off++] = rad; data[off++] = r; data[off++] = g; data[off++] = b; data[off++] = a;
      }
      gl.enable(gl.BLEND);
      gl.depthMask(false);
      gl.disable(gl.CULL_FACE);
      gl.useProgram(puffProg);
      gl.bindVertexArray(fxVao);
      gl.bindBuffer(gl.ARRAY_BUFFER, fxVbo);
      gl.uniform3fv(puEye, eye);
      gl.uniform3fv(puRight, right);
      gl.uniform3fv(puUp, up);
      gl.uniform3fv(puFwd, fwd);
      gl.uniform3f(puProj, cam.focal, cam.cx, cam.cy);
      gl.bufferData(gl.ARRAY_BUFFER, data, gl.STREAM_DRAW);
      gl.drawArrays(gl.TRIANGLES, 0, sorted.length * 6);
      gl.depthMask(true);
      gl.disable(gl.BLEND);
    }

    // 5. Any remaining translucent triangle meshes
    if (transVerts > 0) {
      gl.useProgram(prog);
      gl.bindVertexArray(meshVao);
      gl.bindBuffer(gl.ARRAY_BUFFER, meshVbo);
      gl.enable(gl.BLEND);
      gl.depthMask(false);
      gl.enable(gl.CULL_FACE);
      gl.cullFace(gl.BACK);
      gl.uniform1f(uExtrude, 0.0);
      gl.uniform1f(uZBias, 0.0);
      gl.uniform1i(uMode, 4);
      gl.bufferData(gl.ARRAY_BUFFER, trans, gl.STREAM_DRAW);
      gl.drawArrays(gl.TRIANGLES, 0, transVerts);
      gl.disable(gl.CULL_FACE);
      gl.depthMask(true);
      gl.disable(gl.BLEND);
    }
  }

  return { renderFrame };
}
