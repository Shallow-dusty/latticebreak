/**
 * GLSL ES 3.00 shaders for LATTICEBREAK's 5-Pass WebGL2 pipeline:
 *   Pass 0: Elastic Warping Lattice lines colored by local strain
 *   Pass 1: Single-Call Instanced 2D SDF Uber-Shader (9 shapes, fwidth sub-pixel AA)
 *   Pass 2-3: Dual-Kawase Downsample / Upsample Bloom
 *   Pass 4: ACES Filmic Tone Map + Trauma Chromatic Aberration + Subtle Vignette
 */

export const LATTICE_VERT = `#version 300 es
precision highp float;
layout(location = 0) in vec2 aPos;
layout(location = 1) in float aStrain;

uniform vec2 uArena;
uniform vec2 uShake;

out float vStrain;

void main() {
  vec2 p = aPos + uShake;
  vec2 ndc = (p / uArena) * 2.0 - 1.0;
  ndc.y = -ndc.y;
  gl_Position = vec4(ndc, 0.0, 1.0);
  vStrain = aStrain;
}
`;

export const LATTICE_FRAG = `#version 300 es
precision highp float;
in float vStrain;
out vec4 fragColor;

void main() {
  // Tier 0 Readability: muted indigo-slate at rest -> luminous ice-blue on shockwave strain
  vec3 restCol = vec3(0.082, 0.114, 0.200);
  vec3 midCol  = vec3(0.180, 0.290, 0.490);
  vec3 highCol = vec3(0.357, 0.643, 0.902);
  float s = clamp(vStrain, 0.0, 1.0);
  vec3 col = s < 0.45
    ? mix(restCol, midCol, s / 0.45)
    : mix(midCol, highCol, (s - 0.45) / 0.55);
  float alpha = mix(0.32, 0.92, s);
  fragColor = vec4(col * (1.0 + s * 0.9), alpha);
}
`;

export const SDF_VERT = `#version 300 es
precision highp float;

// Unit quad (-1..1)
layout(location = 0) in vec2 aCorner;
// Per-instance 32-byte layout (GpuInstance):
layout(location = 1) in vec4 aPosRotScale; // x, y, rot, scale
layout(location = 2) in uint aRgbaPacked;  // 0xAABBGGRR
layout(location = 3) in uint aShapeFlags;  // bits 0..7 shape, 8..15 flags, 16..23 layer
layout(location = 4) in vec2 aGlowAux;     // glow_param, aux_param

uniform vec2 uArena;
uniform vec2 uShake;

out vec2 vLocal;
out vec4 vColor;
flat out uint vShape;
flat out uint vFlags;
out vec2 vGlowAux;

void main() {
  float c = cos(aPosRotScale.z);
  float s = sin(aPosRotScale.z);
  uint shape = aShapeFlags & 0xFFu;

  // Give TelegraphBeam an elongated quad along +X
  vec2 halfExt = (shape == 8u)
    ? vec2(aPosRotScale.w, 10.0)
    : vec2(aPosRotScale.w * 1.45);
  vec2 offset = (shape == 8u)
    ? vec2((aCorner.x * 0.5 + 0.5) * halfExt.x, aCorner.y * halfExt.y)
    : aCorner * halfExt;

  vec2 rotated = vec2(offset.x * c - offset.y * s, offset.x * s + offset.y * c);
  vec2 worldPos = aPosRotScale.xy + rotated + uShake;
  vec2 ndc = (worldPos / uArena) * 2.0 - 1.0;
  ndc.y = -ndc.y;
  gl_Position = vec4(ndc, 0.0, 1.0);

  vLocal = (shape == 8u) ? vec2(aCorner.x * 0.5 + 0.5, aCorner.y) : aCorner * 1.45;
  vColor = vec4(
    float(aRgbaPacked & 0xFFu),
    float((aRgbaPacked >> 8u) & 0xFFu),
    float((aRgbaPacked >> 16u) & 0xFFu),
    float((aRgbaPacked >> 24u) & 0xFFu)
  ) / 255.0;
  vShape = shape;
  vFlags = (aShapeFlags >> 8u) & 0xFFu;
  vGlowAux = aGlowAux;
}
`;

export const SDF_FRAG = `#version 300 es
precision highp float;

in vec2 vLocal;
in vec4 vColor;
flat in uint vShape;
flat in uint vFlags;
in vec2 vGlowAux;

out vec4 fragColor;

float sdCircle(vec2 p, float r) { return length(p) - r; }
float sdDiamond(vec2 p, float r) { return (abs(p.x) + abs(p.y)) * 0.7071 - r * 0.7071; }
float sdHexagon(vec2 p, float r) {
  const vec3 k = vec3(-0.8660254, 0.5, 0.57735027);
  p = abs(p);
  p -= 2.0 * min(dot(k.xy, p), 0.0) * k.xy;
  p -= vec2(clamp(p.x, -k.z * r, k.z * r), r);
  return length(p) * sign(p.y);
}
float sdOctagon(vec2 p, float r) {
  const vec3 k = vec3(-0.92387953, 0.38268343, 0.41421356);
  p = abs(p);
  p -= 2.0 * min(dot(vec2(k.x, k.y), p), 0.0) * vec2(k.x, k.y);
  p -= 2.0 * min(dot(vec2(-k.x, k.y), p), 0.0) * vec2(-k.x, k.y);
  p -= vec2(clamp(p.x, -k.z * r, k.z * r), r);
  return length(p) * sign(p.y);
}
float sdChevron(vec2 p) {
  // Point at +X, with a V carved out of the rear to expose the two fins.
  float outer = max((abs(p.y) + (p.x - 0.86) * 0.55) * 0.876, -p.x - 0.72);
  float notch = (p.x + abs(p.y) * 1.46 + 0.08) * 0.565;
  return max(outer, -notch);
}
float sdNeedle(vec2 p) {
  return length(vec2(p.x * 0.48, p.y * 1.65)) - 0.48;
}

void main() {
  bool whiteCore = (vFlags & 1u) != 0u;
  bool hollow    = (vFlags & 2u) != 0u;
  bool dashed    = (vFlags & 4u) != 0u;
  bool hitFlash  = (vFlags & 8u) != 0u;

  if (vShape == 8u) {
    if (!dashed) {
      // Same elongated mesh as a telegraph, but a thin, faint gold Snap link.
      float line = 1.0 - smoothstep(0.0, 0.13, abs(vLocal.y));
      float ends = smoothstep(0.0, 0.15, vLocal.x) * (1.0 - smoothstep(0.85, 1.0, vLocal.x));
      fragColor = vec4(vColor.rgb, line * ends * vColor.a);
      return;
    }
    // TelegraphBeam: >=600ms crimson dashed warning ray
    float dash = step(0.45, fract(vLocal.x * 16.0));
    float edge = 1.0 - smoothstep(0.18, 0.45, abs(vLocal.y));
    float a = edge * dash * vColor.a * (0.5 + 0.5 * vGlowAux.y);
    if (a < 0.02) discard;
    fragColor = vec4(vColor.rgb * 1.8, a);
    return;
  }

  float d = 1.0;
  if (vShape == 0u) d = sdCircle(vLocal, 0.65);
  else if (vShape == 1u) d = sdDiamond(vLocal, 0.72);
  else if (vShape == 2u) d = sdChevron(vLocal);
  else if (vShape == 3u) d = sdHexagon(vLocal, 0.72);
  else if (vShape == 4u) {
    float outer = abs(sdDiamond(vLocal, 0.82)) - 0.09;
    float inner = sdDiamond(vLocal, 0.36);
    d = min(outer, inner);
  }
  else if (vShape == 5u) d = sdNeedle(vLocal);
  else if (vShape == 6u) d = sdOctagon(vLocal, 0.74);
  else if (vShape == 7u) {
    float thick = dashed ? max(vGlowAux.y, 0.012) : 0.032;
    d = abs(sdCircle(vLocal, 0.92)) - thick;
    if (dashed) {
      float ang = atan(vLocal.y, vLocal.x);
      if (fract(ang * 5.09) < 0.48) discard;
    }
  }

  if (hollow && vShape != 7u) {
    d = abs(d) - 0.11;
  }

  float aa = max(fwidth(d), 0.015);
  float fillMask = 1.0 - smoothstep(-aa, aa, d);
  float halo = exp(-max(d, 0.0) * 6.5) * 0.42 * vGlowAux.x;
  float alpha = clamp(fillMask + halo, 0.0, 1.0) * vColor.a;
  float shield = 0.0;
  if ((vFlags & 16u) != 0u && vGlowAux.y > 0.0) {
    float angle = atan(vLocal.y, vLocal.x) / 6.2831853 + 0.5;
    float sector = fract(angle * 6.0);
    float coverage = 0.08 + clamp(vGlowAux.y, 0.0, 1.0) * 0.84;
    float arc = 1.0 - smoothstep(coverage * 0.5 - 0.020, coverage * 0.5 + 0.020, abs(sector - 0.5));
    float ring = 1.0 - smoothstep(0.027, 0.027 + aa, abs(length(vLocal) - 1.12));
    shield = arc * ring;
  }
  if (max(alpha, shield) < 0.015) discard;

  vec3 col = vColor.rgb;
  if (whiteCore) {
    float core = 1.0 - smoothstep(0.08, 0.34, length(vLocal));
    col = mix(col, vec3(1.0, 0.96, 0.97), core * 0.95);
  }
  if (hitFlash) {
    col = mix(col, vec3(1.0), 0.75);
  }
  vec3 hdr = col * (1.0 + vGlowAux.x * 0.55);
  fragColor = vec4(mix(hdr, vec3(1.34, 1.03, 0.54), shield), max(alpha, 0.86 * shield));
}
`;

export const FULLSCREEN_VERT = `#version 300 es
precision highp float;
out vec2 vUv;
void main() {
  // Oversized single fullscreen triangle (no VBO needed)
  vec2 pos = vec2((gl_VertexID == 1) ? 3.0 : -1.0, (gl_VertexID == 2) ? 3.0 : -1.0);
  vUv = pos * 0.5 + 0.5;
  gl_Position = vec4(pos, 0.0, 1.0);
}
`;

export const KAWASE_DOWN_FRAG = `#version 300 es
precision highp float;
in vec2 vUv;
uniform sampler2D uTex;
uniform vec2 uTexel;
uniform float uThreshold;
out vec4 fragColor;

vec3 softThreshold(vec3 c) {
  float lum = max(c.r, max(c.g, c.b));
  float soft = clamp((lum - uThreshold) / max(lum, 1e-4), 0.0, 1.0);
  return c * soft;
}

void main() {
  vec2 o = uTexel;
  vec3 sum = texture(uTex, vUv).rgb * 4.0;
  sum += texture(uTex, vUv + vec2(-o.x, -o.y)).rgb;
  sum += texture(uTex, vUv + vec2( o.x, -o.y)).rgb;
  sum += texture(uTex, vUv + vec2(-o.x,  o.y)).rgb;
  sum += texture(uTex, vUv + vec2( o.x,  o.y)).rgb;
  vec3 avg = sum / 8.0;
  fragColor = vec4(uThreshold > 0.0 ? softThreshold(avg) : avg, 1.0);
}
`;

export const KAWASE_UP_FRAG = `#version 300 es
precision highp float;
in vec2 vUv;
uniform sampler2D uTex;
uniform vec2 uTexel;
out vec4 fragColor;

void main() {
  vec2 o = uTexel;
  vec3 sum = vec3(0.0);
  sum += texture(uTex, vUv + vec2(-o.x * 2.0, 0.0)).rgb;
  sum += texture(uTex, vUv + vec2( o.x * 2.0, 0.0)).rgb;
  sum += texture(uTex, vUv + vec2(0.0, -o.y * 2.0)).rgb;
  sum += texture(uTex, vUv + vec2(0.0,  o.y * 2.0)).rgb;
  sum += texture(uTex, vUv + vec2(-o.x, -o.y)).rgb * 2.0;
  sum += texture(uTex, vUv + vec2( o.x, -o.y)).rgb * 2.0;
  sum += texture(uTex, vUv + vec2(-o.x,  o.y)).rgb * 2.0;
  sum += texture(uTex, vUv + vec2( o.x,  o.y)).rgb * 2.0;
  fragColor = vec4(sum / 12.0, 1.0);
}
`;

export const COMPOSITE_FRAG = `#version 300 es
precision highp float;
in vec2 vUv;
uniform sampler2D uScene;
uniform sampler2D uBloom;
uniform float uChroma;
out vec4 fragColor;

vec3 acesFilm(vec3 x) {
  float a = 2.51, b = 0.03, c = 2.43, d = 0.59, e = 0.14;
  return clamp((x * (a * x + b)) / (x * (c * x + d) + e), 0.0, 1.0);
}

void main() {
  vec2 dir = vUv - 0.5;
  float ca = uChroma * 0.0055;
  vec3 scene;
  scene.r = texture(uScene, vUv + dir * ca).r;
  scene.g = texture(uScene, vUv).g;
  scene.b = texture(uScene, vUv - dir * ca).b;

  vec3 bloom = texture(uBloom, vUv).rgb * 0.65;
  vec3 col = acesFilm(scene + bloom);

  // Subtle dark-prism vignette
  float vig = 1.0 - dot(dir, dir) * 0.32;
  fragColor = vec4(col * vig, 1.0);
}
`;
