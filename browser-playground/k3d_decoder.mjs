// Binary `K3D1` 3D mesh stream decoder shared between browser WebGL2 and Node verification.
// Decodes little-endian `K3D1` bytes into tight GPU-ready interleaved buffers:
//   - Mesh vertices: 28 bytes/vertex (6 x f32 pos+normal, 4 x u8 normalized RGBA)
//   - Crease quads:  40 bytes/vertex (6 x f32 pos+other, 3 x f32 rgb, 1 x f32 signed width_px)
//   - Puffs:         lightweight objects sorted far-to-near per active orbit camera
//   - Retained static layer (`STATIC_BEGIN`..`STATIC_END`), multi-viewport passes (`VIEWPORT`),
//     and full-screen fade overlays (`FADE`).

export const VERTEX_STRIDE = 28; // 6*4 + 4*1 bytes
const DEFAULT_CREASE_PX = 1.45;

const TAG_CAMERA = 0x01;
const TAG_BG = 0x02;
const TAG_VIEWPORT = 0x03;
const TAG_FADE = 0x04;
const TAG_TRI_FLAT = 0x10;
const TAG_TRI_FLAT_OUT = 0x11;
const TAG_TRI_SMOOTH = 0x12;
const TAG_TRI_SMOOTH_OUT = 0x13;
const TAG_QUAD_FLAT = 0x14;
const TAG_QUAD_FLAT_OUT = 0x15;
const TAG_QUAD_SMOOTH = 0x16;
const TAG_QUAD_SMOOTH_OUT = 0x17;
const TAG_CREASE = 0x20;
const TAG_PUFF = 0x30;
const TAG_CALLOUT = 0x34;
const TAG_STATIC_BEGIN = 0x40;
const TAG_STATIC_END = 0x41;
const TAG_FRAME_END = 0x7f;

export function isK3D1(bytes) {
  return (
    bytes &&
    bytes.byteLength >= 8 &&
    bytes[0] === 0x4b &&
    bytes[1] === 0x33 &&
    bytes[2] === 0x44 &&
    bytes[3] === 0x31
  );
}

// Growable interleaved 28-byte-per-vertex buffer (6 x f32 + 4 x u8 RGBA).
class MeshBuf {
  constructor(initVerts = 256) {
    this.capVerts = initVerts;
    this.verts = 0;
    this.ab = new ArrayBuffer(initVerts * VERTEX_STRIDE);
    this.f32 = new Float32Array(this.ab);
    this.u8 = new Uint8Array(this.ab);
  }

  ensure(extraVerts) {
    const need = this.verts + extraVerts;
    if (need <= this.capVerts) return;
    let next = this.capVerts * 2;
    while (next < need) next *= 2;
    const ab = new ArrayBuffer(next * VERTEX_STRIDE);
    new Uint8Array(ab).set(this.u8.subarray(0, this.verts * VERTEX_STRIDE));
    this.capVerts = next;
    this.ab = ab;
    this.f32 = new Float32Array(ab);
    this.u8 = new Uint8Array(ab);
  }

  pushVert(px, py, pz, nx, ny, nz, r, g, b, a) {
    const fi = this.verts * 7;
    const f = this.f32;
    f[fi] = px;
    f[fi + 1] = py;
    f[fi + 2] = pz;
    f[fi + 3] = nx;
    f[fi + 4] = ny;
    f[fi + 5] = nz;
    const bi = this.verts * VERTEX_STRIDE + 24;
    const u = this.u8;
    u[bi] = r;
    u[bi + 1] = g;
    u[bi + 2] = b;
    u[bi + 3] = a;
    this.verts += 1;
  }

  // Canonical outward CCW screen winding relative to outward normal
  // (camera clip space has +z into screen, so outward CCW has dot(cross(p1-p0,p2-p0), avgN) < 0).
  pushCanonTri(
    p0x, p0y, p0z, n0x, n0y, n0z,
    p1x, p1y, p1z, n1x, n1y, n1z,
    p2x, p2y, p2z, n2x, n2y, n2z,
    r, g, b, a
  ) {
    this.ensure(3);
    const e1x = p1x - p0x, e1y = p1y - p0y, e1z = p1z - p0z;
    const e2x = p2x - p0x, e2y = p2y - p0y, e2z = p2z - p0z;
    const cx = e1y * e2z - e1z * e2y;
    const cy = e1z * e2x - e1x * e2z;
    const cz = e1x * e2y - e1y * e2x;
    const dot = cx * (n0x + n1x + n2x) + cy * (n0y + n1y + n2y) + cz * (n0z + n1z + n2z);
    if (dot > 0) {
      this.pushVert(p0x, p0y, p0z, n0x, n0y, n0z, r, g, b, a);
      this.pushVert(p2x, p2y, p2z, n2x, n2y, n2z, r, g, b, a);
      this.pushVert(p1x, p1y, p1z, n1x, n1y, n1z, r, g, b, a);
    } else {
      this.pushVert(p0x, p0y, p0z, n0x, n0y, n0z, r, g, b, a);
      this.pushVert(p1x, p1y, p1z, n1x, n1y, n1z, r, g, b, a);
      this.pushVert(p2x, p2y, p2z, n2x, n2y, n2z, r, g, b, a);
    }
  }

  appendSlice(srcBytes, startByte, vertCount) {
    this.ensure(vertCount);
    const len = vertCount * VERTEX_STRIDE;
    this.u8.set(srcBytes.subarray(startByte, startByte + len), this.verts * VERTEX_STRIDE);
    this.verts += vertCount;
  }

  finish() {
    return {
      bytes: new Uint8Array(this.ab, 0, this.verts * VERTEX_STRIDE),
      verts: this.verts,
    };
  }
}

// Growable Float32Array for 10-float screen-space quad crease vertices.
class CreaseBuf {
  constructor(initLines = 128) {
    this.cap = initLines * 60;
    this.len = 0;
    this.data = new Float32Array(this.cap);
  }

  pushLine(ax, ay, az, bx, by, bz, r, g, b, wPx) {
    if (this.len + 60 > this.cap) {
      const next = new Float32Array(this.cap * 2);
      next.set(this.data.subarray(0, this.len));
      this.data = next;
      this.cap = next.length;
    }
    const d = this.data;
    let o = this.len;
    // At B (other=A), dir_px reverses, so B(-w) aligns with A(+w) and B(+w) with A(-w).
    d[o++] = ax; d[o++] = ay; d[o++] = az; d[o++] = bx; d[o++] = by; d[o++] = bz; d[o++] = r; d[o++] = g; d[o++] = b; d[o++] = -wPx;
    d[o++] = ax; d[o++] = ay; d[o++] = az; d[o++] = bx; d[o++] = by; d[o++] = bz; d[o++] = r; d[o++] = g; d[o++] = b; d[o++] =  wPx;
    d[o++] = bx; d[o++] = by; d[o++] = bz; d[o++] = ax; d[o++] = ay; d[o++] = az; d[o++] = r; d[o++] = g; d[o++] = b; d[o++] = -wPx;
    d[o++] = ax; d[o++] = ay; d[o++] = az; d[o++] = bx; d[o++] = by; d[o++] = bz; d[o++] = r; d[o++] = g; d[o++] = b; d[o++] = -wPx;
    d[o++] = bx; d[o++] = by; d[o++] = bz; d[o++] = ax; d[o++] = ay; d[o++] = az; d[o++] = r; d[o++] = g; d[o++] = b; d[o++] = -wPx;
    d[o++] = bx; d[o++] = by; d[o++] = bz; d[o++] = ax; d[o++] = ay; d[o++] = az; d[o++] = r; d[o++] = g; d[o++] = b; d[o++] =  wPx;
    this.len = o;
  }

  finish() {
    return this.data.subarray(0, this.len);
  }
}

function newPassAcc(viewport, cam, bg) {
  return {
    viewport,
    cam,
    bg,
    opaque: new MeshBuf(1024),
    outlined: new MeshBuf(512),
    trans: new MeshBuf(32),
    creases: new CreaseBuf(160),
    puffs: [],
    hasExplicitViewport: false,
  };
}

function passHasContent(acc) {
  return (
    acc.opaque.verts > 0 ||
    acc.outlined.verts > 0 ||
    acc.trans.verts > 0 ||
    acc.creases.len > 0 ||
    acc.puffs.length > 0
  );
}

function sealPass(acc) {
  const op = acc.opaque.finish();
  const ol = acc.outlined.finish();
  const tr = acc.trans.finish();
  const cr = acc.creases.finish();
  return {
    viewport: acc.viewport,
    cam: acc.cam,
    bg: acc.bg,
    opaque: op.bytes,
    opaqueVerts: op.verts,
    outlined: ol.bytes,
    outlinedVerts: ol.verts,
    trans: tr.bytes,
    transVerts: tr.verts,
    creases: cr,
    creaseVerts: cr.length / 10,
    puffs: acc.puffs,
    triCount: (op.verts + tr.verts) / 3,
    lineCount: cr.length / 60,
  };
}

let nextGlobalStaticId = 1;

export function createK3D1State() {
  return {
    cam: { eye: [-2.65, 1.65, -2.55], target: [-0.18, 0.92, -0.42], focal: 355, cx: 200, cy: 212 },
    bg: [243 / 255, 234 / 255, 219 / 255],
    staticLayer: null,
  };
}

export function parseK3D1Records(bytes, startOffset, state) {
  const t0 = performance.now();
  const dv = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  const end = bytes.byteLength;
  const frames = [];
  let cam = state.cam;
  let bg = state.bg;
  let passes = [];
  let cur = newPassAcc([0, 0, 1, 1], cam, bg);
  let callouts = [];
  let fade = null;
  let inStatic = false;
  let staticAcc = null;

  let pos = startOffset;
  const need = (n, tag) => {
    if (pos + n > end) {
      throw new Error(`K3D1: truncated record 0x${tag.toString(16)} at byte ${pos}`);
    }
  };

  while (pos < end) {
    const tag = bytes[pos++];
    const target = inStatic ? staticAcc : cur;
    if (tag === TAG_STATIC_BEGIN) {
      if (inStatic) {
        throw new Error(`K3D1: nested STATIC_BEGIN at byte ${pos - 1}`);
      }
      inStatic = true;
      staticAcc = newPassAcc([0, 0, 1, 1], cam, bg);
    } else if (tag === TAG_STATIC_END) {
      if (!inStatic) {
        throw new Error(`K3D1: STATIC_END without STATIC_BEGIN at byte ${pos - 1}`);
      }
      const sealed = sealPass(staticAcc);
      state.staticLayer = {
        id: nextGlobalStaticId++,
        opaque: sealed.opaque,
        opaqueVerts: sealed.opaqueVerts,
        outlined: sealed.outlined,
        outlinedVerts: sealed.outlinedVerts,
        creases: sealed.creases,
        creaseVerts: sealed.creaseVerts,
        triCount: sealed.opaqueVerts / 3,
        lineCount: sealed.lineCount,
      };
      inStatic = false;
      staticAcc = null;
    } else if (tag === TAG_VIEWPORT) {
      if (inStatic) {
        throw new Error(`K3D1: VIEWPORT not allowed inside STATIC block at byte ${pos - 1}`);
      }
      need(16, tag);
      const vp = [
        dv.getFloat32(pos, true),
        dv.getFloat32(pos + 4, true),
        dv.getFloat32(pos + 8, true),
        dv.getFloat32(pos + 12, true),
      ];
      pos += 16;
      if (cur.hasExplicitViewport || passHasContent(cur)) {
        passes.push(sealPass(cur));
        cur = newPassAcc(vp, cam, bg);
      } else {
        cur.viewport = vp;
      }
      cur.hasExplicitViewport = true;
    } else if (tag === TAG_FADE) {
      if (inStatic) {
        throw new Error(`K3D1: FADE not allowed inside STATIC block at byte ${pos - 1}`);
      }
      need(4, tag);
      fade = [bytes[pos] / 255, bytes[pos + 1] / 255, bytes[pos + 2] / 255, bytes[pos + 3] / 255];
      pos += 4;
    } else if (tag === TAG_CAMERA) {
      if (inStatic) {
        throw new Error(`K3D1: CAMERA not allowed inside STATIC block at byte ${pos - 1}`);
      }
      need(36, tag);
      cam = {
        eye: [dv.getFloat32(pos, true), dv.getFloat32(pos + 4, true), dv.getFloat32(pos + 8, true)],
        target: [dv.getFloat32(pos + 12, true), dv.getFloat32(pos + 16, true), dv.getFloat32(pos + 20, true)],
        focal: dv.getFloat32(pos + 24, true),
        cx: dv.getFloat32(pos + 28, true),
        cy: dv.getFloat32(pos + 32, true),
      };
      pos += 36;
      cur.cam = cam;
    } else if (tag === TAG_BG) {
      if (inStatic) {
        throw new Error(`K3D1: BG not allowed inside STATIC block at byte ${pos - 1}`);
      }
      need(4, tag);
      bg = [bytes[pos] / 255, bytes[pos + 1] / 255, bytes[pos + 2] / 255];
      pos += 4;
      cur.bg = bg;
    } else if (tag === TAG_TRI_FLAT || tag === TAG_TRI_FLAT_OUT) {
      need(52, tag);
      const p0x = dv.getFloat32(pos, true), p0y = dv.getFloat32(pos + 4, true), p0z = dv.getFloat32(pos + 8, true);
      const p1x = dv.getFloat32(pos + 12, true), p1y = dv.getFloat32(pos + 16, true), p1z = dv.getFloat32(pos + 20, true);
      const p2x = dv.getFloat32(pos + 24, true), p2y = dv.getFloat32(pos + 28, true), p2z = dv.getFloat32(pos + 32, true);
      const nx = dv.getFloat32(pos + 36, true), ny = dv.getFloat32(pos + 40, true), nz = dv.getFloat32(pos + 44, true);
      const r = bytes[pos + 48], g = bytes[pos + 49], b = bytes[pos + 50], a = bytes[pos + 51];
      pos += 52;
      if (inStatic && a < 255) {
        throw new Error(`K3D1: translucent triangle not allowed inside STATIC block at byte ${pos - 53}`);
      }
      const dst = a < 255 ? target.trans : target.opaque;
      const startByte = dst.verts * VERTEX_STRIDE;
      dst.pushCanonTri(p0x, p0y, p0z, nx, ny, nz, p1x, p1y, p1z, nx, ny, nz, p2x, p2y, p2z, nx, ny, nz, r, g, b, a);
      if (tag === TAG_TRI_FLAT_OUT && a === 255) {
        target.outlined.appendSlice(dst.u8, startByte, 3);
      }
    } else if (tag === TAG_TRI_SMOOTH || tag === TAG_TRI_SMOOTH_OUT) {
      need(76, tag);
      const p0x = dv.getFloat32(pos, true), p0y = dv.getFloat32(pos + 4, true), p0z = dv.getFloat32(pos + 8, true);
      const n0x = dv.getFloat32(pos + 12, true), n0y = dv.getFloat32(pos + 16, true), n0z = dv.getFloat32(pos + 20, true);
      const p1x = dv.getFloat32(pos + 24, true), p1y = dv.getFloat32(pos + 28, true), p1z = dv.getFloat32(pos + 32, true);
      const n1x = dv.getFloat32(pos + 36, true), n1y = dv.getFloat32(pos + 40, true), n1z = dv.getFloat32(pos + 44, true);
      const p2x = dv.getFloat32(pos + 48, true), p2y = dv.getFloat32(pos + 52, true), p2z = dv.getFloat32(pos + 56, true);
      const n2x = dv.getFloat32(pos + 60, true), n2y = dv.getFloat32(pos + 64, true), n2z = dv.getFloat32(pos + 68, true);
      const r = bytes[pos + 72], g = bytes[pos + 73], b = bytes[pos + 74], a = bytes[pos + 75];
      pos += 76;
      if (inStatic && a < 255) {
        throw new Error(`K3D1: translucent triangle not allowed inside STATIC block at byte ${pos - 77}`);
      }
      const dst = a < 255 ? target.trans : target.opaque;
      const startByte = dst.verts * VERTEX_STRIDE;
      dst.pushCanonTri(p0x, p0y, p0z, n0x, n0y, n0z, p1x, p1y, p1z, n1x, n1y, n1z, p2x, p2y, p2z, n2x, n2y, n2z, r, g, b, a);
      if (tag === TAG_TRI_SMOOTH_OUT && a === 255) {
        target.outlined.appendSlice(dst.u8, startByte, 3);
      }
    } else if (tag === TAG_QUAD_FLAT || tag === TAG_QUAD_FLAT_OUT) {
      need(64, tag);
      const p0x = dv.getFloat32(pos, true), p0y = dv.getFloat32(pos + 4, true), p0z = dv.getFloat32(pos + 8, true);
      const p1x = dv.getFloat32(pos + 12, true), p1y = dv.getFloat32(pos + 16, true), p1z = dv.getFloat32(pos + 20, true);
      const p2x = dv.getFloat32(pos + 24, true), p2y = dv.getFloat32(pos + 28, true), p2z = dv.getFloat32(pos + 32, true);
      const p3x = dv.getFloat32(pos + 36, true), p3y = dv.getFloat32(pos + 40, true), p3z = dv.getFloat32(pos + 44, true);
      const nx = dv.getFloat32(pos + 48, true), ny = dv.getFloat32(pos + 52, true), nz = dv.getFloat32(pos + 56, true);
      const r = bytes[pos + 60], g = bytes[pos + 61], b = bytes[pos + 62], a = bytes[pos + 63];
      pos += 64;
      if (inStatic && a < 255) {
        throw new Error(`K3D1: translucent quad not allowed inside STATIC block at byte ${pos - 65}`);
      }
      const dst = a < 255 ? target.trans : target.opaque;
      const startByte = dst.verts * VERTEX_STRIDE;
      dst.pushCanonTri(p0x, p0y, p0z, nx, ny, nz, p1x, p1y, p1z, nx, ny, nz, p2x, p2y, p2z, nx, ny, nz, r, g, b, a);
      dst.pushCanonTri(p0x, p0y, p0z, nx, ny, nz, p2x, p2y, p2z, nx, ny, nz, p3x, p3y, p3z, nx, ny, nz, r, g, b, a);
      if (tag === TAG_QUAD_FLAT_OUT && a === 255) {
        target.outlined.appendSlice(dst.u8, startByte, 6);
      }
    } else if (tag === TAG_QUAD_SMOOTH || tag === TAG_QUAD_SMOOTH_OUT) {
      need(100, tag);
      const p0x = dv.getFloat32(pos, true), p0y = dv.getFloat32(pos + 4, true), p0z = dv.getFloat32(pos + 8, true);
      const n0x = dv.getFloat32(pos + 12, true), n0y = dv.getFloat32(pos + 16, true), n0z = dv.getFloat32(pos + 20, true);
      const p1x = dv.getFloat32(pos + 24, true), p1y = dv.getFloat32(pos + 28, true), p1z = dv.getFloat32(pos + 32, true);
      const n1x = dv.getFloat32(pos + 36, true), n1y = dv.getFloat32(pos + 40, true), n1z = dv.getFloat32(pos + 44, true);
      const p2x = dv.getFloat32(pos + 48, true), p2y = dv.getFloat32(pos + 52, true), p2z = dv.getFloat32(pos + 56, true);
      const n2x = dv.getFloat32(pos + 60, true), n2y = dv.getFloat32(pos + 64, true), n2z = dv.getFloat32(pos + 68, true);
      const p3x = dv.getFloat32(pos + 72, true), p3y = dv.getFloat32(pos + 76, true), p3z = dv.getFloat32(pos + 80, true);
      const n3x = dv.getFloat32(pos + 84, true), n3y = dv.getFloat32(pos + 88, true), n3z = dv.getFloat32(pos + 92, true);
      const r = bytes[pos + 96], g = bytes[pos + 97], b = bytes[pos + 98], a = bytes[pos + 99];
      pos += 100;
      if (inStatic && a < 255) {
        throw new Error(`K3D1: translucent quad not allowed inside STATIC block at byte ${pos - 101}`);
      }
      const dst = a < 255 ? target.trans : target.opaque;
      const startByte = dst.verts * VERTEX_STRIDE;
      dst.pushCanonTri(p0x, p0y, p0z, n0x, n0y, n0z, p1x, p1y, p1z, n1x, n1y, n1z, p2x, p2y, p2z, n2x, n2y, n2z, r, g, b, a);
      dst.pushCanonTri(p0x, p0y, p0z, n0x, n0y, n0z, p2x, p2y, p2z, n2x, n2y, n2z, p3x, p3y, p3z, n3x, n3y, n3z, r, g, b, a);
      if (tag === TAG_QUAD_SMOOTH_OUT && a === 255) {
        target.outlined.appendSlice(dst.u8, startByte, 6);
      }
    } else if (tag === TAG_CREASE) {
      need(28, tag);
      const ax = dv.getFloat32(pos, true), ay = dv.getFloat32(pos + 4, true), az = dv.getFloat32(pos + 8, true);
      const bx = dv.getFloat32(pos + 12, true), by = dv.getFloat32(pos + 16, true), bz = dv.getFloat32(pos + 20, true);
      const r = bytes[pos + 24] / 255, g = bytes[pos + 25] / 255, b = bytes[pos + 26] / 255;
      const wq = bytes[pos + 27];
      pos += 28;
      target.creases.pushLine(ax, ay, az, bx, by, bz, r, g, b, wq > 0 ? wq / 16 : DEFAULT_CREASE_PX);
    } else if (tag === TAG_PUFF) {
      if (inStatic) {
        throw new Error(`K3D1: PUFF not allowed inside STATIC block at byte ${pos - 1}`);
      }
      need(20, tag);
      target.puffs.push({
        x: dv.getFloat32(pos, true),
        y: dv.getFloat32(pos + 4, true),
        z: dv.getFloat32(pos + 8, true),
        rad: dv.getFloat32(pos + 12, true),
        r: bytes[pos + 16] / 255,
        g: bytes[pos + 17] / 255,
        b: bytes[pos + 18] / 255,
        a: bytes[pos + 19] / 255,
      });
      pos += 20;
    } else if (tag === TAG_CALLOUT) {
      if (inStatic) {
        throw new Error(`K3D1: CALLOUT not allowed inside STATIC block at byte ${pos - 1}`);
      }
      need(20, tag);
      callouts.push({
        passIdx: passes.length,
        kind: bytes[pos],
        msgId: bytes[pos + 1],
        anchor: [
          dv.getFloat32(pos + 4, true),
          dv.getFloat32(pos + 8, true),
          dv.getFloat32(pos + 12, true),
        ],
        phase: dv.getFloat32(pos + 16, true),
      });
      pos += 20;
    } else if (tag === TAG_FRAME_END) {
      if (inStatic) {
        throw new Error(`K3D1: unclosed STATIC_BEGIN before FRAME_END at byte ${pos - 1}`);
      }
      need(4, tag);
      const rawMs = dv.getFloat32(pos, true);
      pos += 4;
      const durationMs = Math.max(16, Math.min(5000, Number.isFinite(rawMs) && rawMs > 0 ? rawMs : 85));
      passes.push(sealPass(cur));
      const p0 = passes[0];
      let dynamicTriCount = 0;
      let dynamicLineCount = 0;
      for (const p of passes) {
        dynamicTriCount += p.triCount;
        dynamicLineCount += p.lineCount;
      }
      const triCount = (state.staticLayer ? state.staticLayer.triCount : 0) + dynamicTriCount;
      const lineCount = (state.staticLayer ? state.staticLayer.lineCount : 0) + dynamicLineCount;
      frames.push({
        cam: p0.cam,
        bg: p0.bg,
        opaque: p0.opaque,
        opaqueVerts: p0.opaqueVerts,
        outlined: p0.outlined,
        outlinedVerts: p0.outlinedVerts,
        trans: p0.trans,
        transVerts: p0.transVerts,
        creases: p0.creases,
        creaseVerts: p0.creaseVerts,
        puffs: p0.puffs,
        passes,
        callouts,
        staticLayer: state.staticLayer,
        fade,
        triCount,
        dynamicTriCount,
        lineCount,
        durationMs,
      });
      passes = [];
      cur = newPassAcc([0, 0, 1, 1], cam, bg);
      callouts = [];
      fade = null;
    } else {
      throw new Error(`K3D1: unknown record tag 0x${tag.toString(16)} at byte ${pos - 1}`);
    }
  }

  if (inStatic) {
    throw new Error("K3D1: unclosed STATIC_BEGIN at end of stream");
  }
  state.cam = cam;
  state.bg = bg;
  return { frames, decodeMs: performance.now() - t0 };
}

export function parseK3D1Stream(bytes, state) {
  if (!isK3D1(bytes)) {
    throw new Error("K3D1: missing magic header");
  }
  const dv = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  const flags = dv.getUint32(4, true);
  if (flags !== 0) {
    throw new Error(`K3D1: unsupported flags ${flags}`);
  }
  return parseK3D1Records(bytes, 8, state);
}

export function parseK3D1Frames(bytes) {
  return parseK3D1Stream(bytes, createK3D1State());
}
