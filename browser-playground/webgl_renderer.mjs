// Thin WebGL2 hardware Z-buffer + 4x MSAA monitor for `K3D1` World-space 3D frames.
// Consumes frames decoded by `k3d_decoder.mjs`:
//  - Retained static World-space GPU VBOs (`STATIC_BEGIN`..`STATIC_END`) + dynamic meshes
//  - Multi-viewport scissor passes (`VIEWPORT`) for split-screen and growing insets
//  - Perspective-scaled inverted-hull silhouette outlines along smooth vertex normals
//  - Crisp screen-space quad 3D box crease lines with per-edge logical pixel width
//  - Depth-tested soft volumetric 3D billboards sorted far-to-near per active orbit camera
//  - Full-canvas fade overlay (`FADE`) for smooth transitions between acts

import { VERTEX_STRIDE } from "./k3d_decoder.mjs";

export const NEAR_PLANE_M = 0.2;
export const FAR_PLANE_M = 180.0;
export const CREASE_BIAS_MIN_M = 0.003;
export const CREASE_BIAS_MAX_M = 0.014;
export const CREASE_BIAS_SLOPE = 0.0012;

export function creaseBiasAt(z) {
  return Math.max(CREASE_BIAS_MIN_M, Math.min(CREASE_BIAS_MAX_M, CREASE_BIAS_SLOPE * z));
}

const NEAR_GLSL = NEAR_PLANE_M.toFixed(4);
const FAR_GLSL = FAR_PLANE_M.toFixed(4);
const BIAS_MIN_GLSL = CREASE_BIAS_MIN_M.toFixed(4);
const BIAS_MAX_GLSL = CREASE_BIAS_MAX_M.toFixed(4);
const BIAS_SLOPE_GLSL = CREASE_BIAS_SLOPE.toFixed(4);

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
uniform float u_aspect;
uniform vec2 u_viewport;
uniform float u_dpr;
out vec4 v_col;
vec4 project_world(vec3 p) {
  vec3 d = p - u_eye;
  float rx = dot(d, u_right);
  float uy = dot(d, u_up);
  float z  = dot(d, u_fwd);
  float focal = u_proj.x;
  float cx = u_proj.y;
  float cy = u_proj.z;
  float near = ${NEAR_GLSL};
  float far  = ${FAR_GLSL};
  float clip_x = (rx * focal + z * (cx - 200.0)) / (200.0 * u_aspect);
  float clip_y = (uy * focal + z * (200.0 - cy)) / 200.0;
  float bias_m = clamp(${BIAS_SLOPE_GLSL} * z, ${BIAS_MIN_GLSL}, ${BIAS_MAX_GLSL});
  float zb = max(0.05, z - bias_m);
  float ndc_zb = (zb * (far + near) - 2.0 * near * far) / ((far - near) * zb);
  float clip_z = ndc_zb * z;
  return vec4(clip_x, clip_y, clip_z, z);
}
void main() {
  float z_clip = ${NEAR_GLSL} + ${BIAS_MAX_GLSL} + 0.005;
  float za = dot(a_pos - u_eye, u_fwd);
  float zb = dot(a_other - u_eye, u_fwd);
  if (za < z_clip && zb < z_clip) {
    gl_Position = vec4(0.0, 0.0, -2.0, 1.0);
    v_col = vec4(0.0);
    return;
  }
  vec3 pa = a_pos;
  vec3 pb = a_other;
  if (za < z_clip) {
    float t = (z_clip - za) / max(1e-5, zb - za);
    pa = mix(a_pos, a_other, t);
  } else if (zb < z_clip) {
    float t = (z_clip - zb) / max(1e-5, za - zb);
    pb = mix(a_other, a_pos, t);
  }
  vec4 ca = project_world(pa);
  vec4 cb = project_world(pb);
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
uniform float u_aspect;
out vec2 v_uv;
out vec4 v_col;
void main() {
  vec3 pos = a_center + (u_right * a_corner.x + u_up * a_corner.y) * a_corner.z;
  vec3 d = pos - u_eye;
  float rx = dot(d, u_right);
  float uy = dot(d, u_up);
  float z  = dot(d, u_fwd);
  float focal = u_proj.x;
  float cx = u_proj.y;
  float cy = u_proj.z;
  float near = ${NEAR_GLSL};
  float far  = ${FAR_GLSL};
  float clip_x = (rx * focal + z * (cx - 200.0)) / (200.0 * u_aspect);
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
uniform float u_aspect; // viewport width / height (1.0 for square)
uniform float u_extrude; // >0 for inverted-hull outline pass
out vec3 v_world;
out vec3 v_norm;
out vec4 v_col;
void main() {
  vec3 pos = a_pos;
  vec3 d0 = pos - u_eye;
  float z0 = max(${NEAR_GLSL}, dot(d0, u_fwd));
  if (u_extrude > 0.0) {
    float px_to_world = (200.0 * z0) / max(1.0, u_proj.x);
    pos += normalize(a_norm) * (u_extrude * px_to_world);
  }
  vec3 d = pos - u_eye;
  float rx = dot(d, u_right);
  float uy = dot(d, u_up);
  float z  = dot(d, u_fwd);
  float focal = u_proj.x;
  float cx = u_proj.y;
  float cy = u_proj.z;
  float near = ${NEAR_GLSL};
  float far  = ${FAR_GLSL};
  float clip_x = (rx * focal + z * (cx - 200.0)) / (200.0 * u_aspect);
  float clip_y = (uy * focal + z * (200.0 - cy)) / 200.0;
  float clip_z = (z * (far + near) - 2.0 * near * far) / (far - near);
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

const FADE_VS = `#version 300 es
precision highp float;
void main() {
  vec2 p = vec2((gl_VertexID == 1) ? 3.0 : -1.0, (gl_VertexID == 2) ? 3.0 : -1.0);
  gl_Position = vec4(p, 0.0, 1.0);
}`;

const FADE_FS = `#version 300 es
precision highp float;
uniform vec4 u_fade_col;
out vec4 out_col;
void main() {
  out_col = u_fade_col;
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
  const fadeProg = linkProg(FADE_VS, FADE_FS);

  const uEye = gl.getUniformLocation(prog, "u_eye");
  const uRight = gl.getUniformLocation(prog, "u_right");
  const uUp = gl.getUniformLocation(prog, "u_up");
  const uFwd = gl.getUniformLocation(prog, "u_fwd");
  const uProj = gl.getUniformLocation(prog, "u_proj");
  const uAspect = gl.getUniformLocation(prog, "u_aspect");
  const uExtrude = gl.getUniformLocation(prog, "u_extrude");
  const uMode = gl.getUniformLocation(prog, "u_mode");
  const uInkCol = gl.getUniformLocation(prog, "u_ink_col");

  const luEye = gl.getUniformLocation(lineProg, "u_eye");
  const luRight = gl.getUniformLocation(lineProg, "u_right");
  const luUp = gl.getUniformLocation(lineProg, "u_up");
  const luFwd = gl.getUniformLocation(lineProg, "u_fwd");
  const luProj = gl.getUniformLocation(lineProg, "u_proj");
  const luAspect = gl.getUniformLocation(lineProg, "u_aspect");
  const luViewport = gl.getUniformLocation(lineProg, "u_viewport");
  const luDpr = gl.getUniformLocation(lineProg, "u_dpr");

  const puEye = gl.getUniformLocation(puffProg, "u_eye");
  const puRight = gl.getUniformLocation(puffProg, "u_right");
  const puUp = gl.getUniformLocation(puffProg, "u_up");
  const puFwd = gl.getUniformLocation(puffProg, "u_fwd");
  const puProj = gl.getUniformLocation(puffProg, "u_proj");
  const puAspect = gl.getUniformLocation(puffProg, "u_aspect");

  const fuFadeCol = gl.getUniformLocation(fadeProg, "u_fade_col");

  function makeMeshVao() {
    const vao = gl.createVertexArray();
    const vbo = gl.createBuffer();
    gl.bindVertexArray(vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, vbo);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 3, gl.FLOAT, false, VERTEX_STRIDE, 0);
    gl.enableVertexAttribArray(1);
    gl.vertexAttribPointer(1, 3, gl.FLOAT, false, VERTEX_STRIDE, 12);
    gl.enableVertexAttribArray(2);
    gl.vertexAttribPointer(2, 4, gl.UNSIGNED_BYTE, true, VERTEX_STRIDE, 24);
    return { vao, vbo };
  }

  function makeFxVao() {
    const vao = gl.createVertexArray();
    const vbo = gl.createBuffer();
    gl.bindVertexArray(vao);
    gl.bindBuffer(gl.ARRAY_BUFFER, vbo);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 3, gl.FLOAT, false, 40, 0);
    gl.enableVertexAttribArray(1);
    gl.vertexAttribPointer(1, 3, gl.FLOAT, false, 40, 12);
    gl.enableVertexAttribArray(2);
    gl.vertexAttribPointer(2, 4, gl.FLOAT, false, 40, 24);
    return { vao, vbo };
  }

  const dynMesh = makeMeshVao();
  const dynFx = makeFxVao();
  const staticOpaque = makeMeshVao();
  const staticOutlined = makeMeshVao();
  const staticCrease = makeFxVao();
  const fadeVao = gl.createVertexArray();

  let cachedStaticLayer = null;
  let cachedStaticOpaqueVerts = 0;
  let cachedStaticOutlinedVerts = 0;
  let cachedStaticCreaseVerts = 0;

  function syncStaticLayer(layer) {
    if (!layer) {
      cachedStaticLayer = null;
      cachedStaticOpaqueVerts = 0;
      cachedStaticOutlinedVerts = 0;
      cachedStaticCreaseVerts = 0;
      return;
    }
    if (layer === cachedStaticLayer) return;
    cachedStaticLayer = layer;
    cachedStaticOpaqueVerts = layer.opaqueVerts;
    cachedStaticOutlinedVerts = layer.outlinedVerts;
    cachedStaticCreaseVerts = layer.creaseVerts;
    if (layer.opaqueVerts > 0) {
      gl.bindBuffer(gl.ARRAY_BUFFER, staticOpaque.vbo);
      gl.bufferData(gl.ARRAY_BUFFER, layer.opaque, gl.STATIC_DRAW);
    }
    if (layer.outlinedVerts > 0) {
      gl.bindBuffer(gl.ARRAY_BUFFER, staticOutlined.vbo);
      gl.bufferData(gl.ARRAY_BUFFER, layer.outlined, gl.STATIC_DRAW);
    }
    if (layer.creaseVerts > 0) {
      gl.bindBuffer(gl.ARRAY_BUFFER, staticCrease.vbo);
      gl.bufferData(gl.ARRAY_BUFFER, layer.creases, gl.STATIC_DRAW);
    }
  }

  gl.enable(gl.DEPTH_TEST);
  gl.depthFunc(gl.LESS);
  gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA);

  function renderPass(pass, vpPx, opts) {
    const { orbitYaw, orbitPitch, showOutlines, showCreases, shadeMode } = opts;
    const { cam, bg, opaque, opaqueVerts, outlined, outlinedVerts, trans, transVerts, creases, creaseVerts, puffs } = pass;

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

    gl.viewport(vpPx[0], vpPx[1], vpPx[2], vpPx[3]);
    const sx0 = Math.max(0, vpPx[0]);
    const sy0 = Math.max(0, vpPx[1]);
    const sx1 = Math.min(canvas.width, vpPx[0] + vpPx[2]);
    const sy1 = Math.min(canvas.height, vpPx[1] + vpPx[3]);
    gl.scissor(sx0, sy0, Math.max(1, sx1 - sx0), Math.max(1, sy1 - sy0));
    gl.clearColor(bg[0], bg[1], bg[2], 1.0);
    gl.depthMask(true);
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);

    const aspect = vpPx[2] / Math.max(1, vpPx[3]);
    gl.useProgram(prog);
    gl.uniform3fv(uEye, eye);
    gl.uniform3fv(uRight, right);
    gl.uniform3fv(uUp, up);
    gl.uniform3fv(uFwd, fwd);
    gl.uniform3f(uProj, cam.focal, cam.cx, cam.cy);
    gl.uniform1f(uAspect, aspect);
    gl.uniform3f(uInkCol, 0.16, 0.21, 0.28);

    // 1. Opaque shaded pass (retained static + dynamic)
    gl.disable(gl.BLEND);
    gl.disable(gl.CULL_FACE);
    gl.depthMask(true);
    gl.uniform1f(uExtrude, 0.0);
    gl.uniform1i(uMode, shadeMode);
    if (cachedStaticOpaqueVerts > 0) {
      gl.bindVertexArray(staticOpaque.vao);
      gl.drawArrays(gl.TRIANGLES, 0, cachedStaticOpaqueVerts);
    }
    if (opaqueVerts > 0) {
      gl.bindVertexArray(dynMesh.vao);
      gl.bindBuffer(gl.ARRAY_BUFFER, dynMesh.vbo);
      gl.bufferData(gl.ARRAY_BUFFER, opaque, gl.STREAM_DRAW);
      gl.drawArrays(gl.TRIANGLES, 0, opaqueVerts);
    }

    // 2. Inverted-hull silhouette outlines
    if (showOutlines && (cachedStaticOutlinedVerts > 0 || outlinedVerts > 0)) {
      gl.enable(gl.CULL_FACE);
      gl.cullFace(gl.FRONT);
      gl.uniform1f(uExtrude, 0.0046);
      gl.uniform1i(uMode, 3);
      if (cachedStaticOutlinedVerts > 0) {
        gl.bindVertexArray(staticOutlined.vao);
        gl.drawArrays(gl.TRIANGLES, 0, cachedStaticOutlinedVerts);
      }
      if (outlinedVerts > 0) {
        gl.bindVertexArray(dynMesh.vao);
        gl.bindBuffer(gl.ARRAY_BUFFER, dynMesh.vbo);
        gl.bufferData(gl.ARRAY_BUFFER, outlined, gl.STREAM_DRAW);
        gl.drawArrays(gl.TRIANGLES, 0, outlinedVerts);
      }
      gl.disable(gl.CULL_FACE);
    }

    // 3. Crisp screen-space quad 3D box crease edges (constant world-space Z bias, no Z writes)
    if (showCreases && (cachedStaticCreaseVerts > 0 || creaseVerts > 0)) {
      const dpr = canvas.clientWidth > 0 ? canvas.width / canvas.clientWidth : 1.0;
      gl.depthMask(false);
      gl.useProgram(lineProg);
      gl.uniform3fv(luEye, eye);
      gl.uniform3fv(luRight, right);
      gl.uniform3fv(luUp, up);
      gl.uniform3fv(luFwd, fwd);
      gl.uniform3f(luProj, cam.focal, cam.cx, cam.cy);
      gl.uniform1f(luAspect, aspect);
      gl.uniform2f(luViewport, vpPx[2], vpPx[3]);
      gl.uniform1f(luDpr, dpr);
      if (cachedStaticCreaseVerts > 0) {
        gl.bindVertexArray(staticCrease.vao);
        gl.drawArrays(gl.TRIANGLES, 0, cachedStaticCreaseVerts);
      }
      if (creaseVerts > 0) {
        gl.bindVertexArray(dynFx.vao);
        gl.bindBuffer(gl.ARRAY_BUFFER, dynFx.vbo);
        gl.bufferData(gl.ARRAY_BUFFER, creases, gl.STREAM_DRAW);
        gl.drawArrays(gl.TRIANGLES, 0, creaseVerts);
      }
      gl.depthMask(true);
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
      gl.bindVertexArray(dynFx.vao);
      gl.bindBuffer(gl.ARRAY_BUFFER, dynFx.vbo);
      gl.uniform3fv(puEye, eye);
      gl.uniform3fv(puRight, right);
      gl.uniform3fv(puUp, up);
      gl.uniform3fv(puFwd, fwd);
      gl.uniform3f(puProj, cam.focal, cam.cx, cam.cy);
      gl.uniform1f(puAspect, aspect);
      gl.bufferData(gl.ARRAY_BUFFER, data, gl.STREAM_DRAW);
      gl.drawArrays(gl.TRIANGLES, 0, sorted.length * 6);
      gl.depthMask(true);
      gl.disable(gl.BLEND);
    }

    // 5. Any remaining translucent triangle meshes
    if (transVerts > 0) {
      gl.useProgram(prog);
      gl.bindVertexArray(dynMesh.vao);
      gl.bindBuffer(gl.ARRAY_BUFFER, dynMesh.vbo);
      gl.enable(gl.BLEND);
      gl.depthMask(false);
      gl.enable(gl.CULL_FACE);
      gl.cullFace(gl.BACK);
      gl.uniform1f(uExtrude, 0.0);
      gl.uniform1i(uMode, 4);
      gl.bufferData(gl.ARRAY_BUFFER, trans, gl.STREAM_DRAW);
      gl.drawArrays(gl.TRIANGLES, 0, transVerts);
      gl.depthMask(true);
      gl.disable(gl.CULL_FACE);
      gl.disable(gl.BLEND);
    }
  }

  function renderFrame(frame, opts = {}) {
    const merged = {
      orbitYaw: opts.orbitYaw ?? 0,
      orbitPitch: opts.orbitPitch ?? 0,
      showOutlines: opts.showOutlines ?? true,
      showCreases: opts.showCreases ?? true,
      shadeMode: opts.shadeMode ?? 0,
    };
    syncStaticLayer(frame.staticLayer ?? null);
    const passes = frame.passes && frame.passes.length > 0 ? frame.passes : [frame];
    const cw = canvas.width;
    const ch = canvas.height;

    if (passes.length > 1) {
      gl.disable(gl.SCISSOR_TEST);
      gl.viewport(0, 0, cw, ch);
      gl.clearColor(0, 0, 0, 1);
      gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
    }
    gl.enable(gl.SCISSOR_TEST);
    for (const pass of passes) {
      const vp = pass.viewport ?? [0, 0, 1, 1];
      const x0 = Math.round(vp[0] * cw);
      const x1 = Math.round((vp[0] + vp[2]) * cw);
      const y1 = Math.round(ch - vp[1] * ch);
      const y0 = Math.round(ch - (vp[1] + vp[3]) * ch);
      renderPass(pass, [x0, y0, Math.max(1, x1 - x0), Math.max(1, y1 - y0)], merged);
    }
    gl.disable(gl.SCISSOR_TEST);

    // 6. Optional full-canvas fade overlay (transitions between acts)
    if (frame.fade && frame.fade[3] > 0.001) {
      gl.viewport(0, 0, cw, ch);
      gl.disable(gl.DEPTH_TEST);
      gl.enable(gl.BLEND);
      gl.useProgram(fadeProg);
      gl.bindVertexArray(fadeVao);
      gl.uniform4fv(fuFadeCol, frame.fade);
      gl.drawArrays(gl.TRIANGLES, 0, 3);
      gl.disable(gl.BLEND);
      gl.enable(gl.DEPTH_TEST);
    }
  }

  return { renderFrame };
}
