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
uniform float uAct;
uniform float uTime;
out vec4 fragColor;

void main() {
  // Tier 0 Readability: muted indigo-slate at rest -> luminous ice-blue on shockwave strain
  vec3 restCol = vec3(0.082, 0.114, 0.200);
  vec3 midCol  = vec3(0.180, 0.290, 0.490);
  vec3 highCol = vec3(0.357, 0.643, 0.902);
  float warm = smoothstep(1.0, 2.0, uAct) * (1.0 - smoothstep(2.0, 3.0, uAct));
  float violet = smoothstep(2.0, 3.0, uAct);
  restCol = mix(restCol, vec3(0.129, 0.113, 0.232), violet);
  highCol = mix(mix(highCol, vec3(0.90, 0.59, 0.30), warm * 0.8), vec3(0.54, 0.43, 0.89), violet * 0.75);
  float s = pow(clamp(vStrain, 0.0, 1.0), mix(1.0, 0.75, violet));
  highCol *= 0.96 + 0.04 * sin(uTime * 1.55);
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
flat out uint vLayer;
out vec2 vGlowAux;

void main() {
  float c = cos(aPosRotScale.z);
  float s = sin(aPosRotScale.z);
  uint shape = aShapeFlags & 0xFFu;

  // Beams and mirror edges share an elongated quad along +X.
  bool elongated = shape == 8u || shape == 9u;
  vec2 halfExt = elongated
    ? vec2(aPosRotScale.w, 10.0)
    : vec2(aPosRotScale.w * 1.45);
  vec2 offset = elongated
    ? vec2((aCorner.x * 0.5 + 0.5) * halfExt.x, aCorner.y * halfExt.y)
    : aCorner * halfExt;

  vec2 rotated = vec2(offset.x * c - offset.y * s, offset.x * s + offset.y * c);
  vec2 worldPos = aPosRotScale.xy + rotated + uShake;
  vec2 ndc = (worldPos / uArena) * 2.0 - 1.0;
  ndc.y = -ndc.y;
  gl_Position = vec4(ndc, 0.0, 1.0);

  vLocal = elongated ? vec2(aCorner.x * 0.5 + 0.5, aCorner.y) : aCorner * 1.45;
  vColor = vec4(
    float(aRgbaPacked & 0xFFu),
    float((aRgbaPacked >> 8u) & 0xFFu),
    float((aRgbaPacked >> 16u) & 0xFFu),
    float((aRgbaPacked >> 24u) & 0xFFu)
  ) / 255.0;
  vShape = shape;
  vFlags = (aShapeFlags >> 8u) & 0xFFu;
  vLayer = (aShapeFlags >> 16u) & 0xFFu;
  vGlowAux = aGlowAux;
}
`;

export const SDF_FRAG = `#version 300 es
precision highp float;

in vec2 vLocal;
in vec4 vColor;
flat in uint vShape;
flat in uint vFlags;
flat in uint vLayer;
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
  bool fracture = (vFlags & 64u) != 0u;
  bool cutCrystal = (vFlags & 32u) != 0u;
  bool tacticalRing = vLayer == 2u && vShape == 7u && hollow;

  if (vShape == 9u) {
    float line = 1.0 - smoothstep(0.045, 0.19, abs(vLocal.y));
    float sheen = 0.45 + 0.55 * pow(abs(cos(vLocal.x * 16.0)), 12.0);
    vec3 mirror = mix(vColor.rgb, vec3(1.0, 0.85, 0.53), sheen * 0.63);
    fragColor = vec4(mirror, line * (0.58 + 0.42 * sheen) * vColor.a);
    return;
  }
  if (vShape == 8u) {
    if (vLayer == 2u) {
      float x = vLocal.x;
      float y = abs(vLocal.y);
      if (fracture) {
        float strand = abs(vLocal.y - 0.22 * sin(x * 23.0 - vGlowAux.y));
        float core = 1.0 - smoothstep(0.035, 0.19, strand);
        float halo = 1.0 - smoothstep(0.08, 0.75, y);
        float ends = smoothstep(0.0, 0.09, x) * (1.0 - smoothstep(0.91, 1.0, x));
        fragColor = vec4(mix(vColor.rgb, vec3(0.72, 0.49, 1.0), x * 0.83) * (1.0 + core * 0.44),
                         ends * (0.79 * core + 0.27 * halo) * vColor.a);
      } else if (dashed) {
        float dash = step(0.27, fract(x * 4.0 + 0.30));
        float taper = 1.0 - smoothstep(0.8, 1.0, x);
        float line = 1.0 - smoothstep(0.06, 0.22, y);
        fragColor = vec4(vColor.rgb * 1.22, dash * line * taper * vColor.a);
      } else {
        // Taper both ends of the slash, with a hot edge over the broader colored wake.
        float width = vGlowAux.y * (0.37 + 0.63 * sin(3.14159 * x));
        float core = 1.0 - smoothstep(0.06 * width, 0.38 * width + 0.055, y);
        float wake = 1.0 - smoothstep(width * 0.33, width + 0.09, y);
        float ends = smoothstep(0.0, 0.10, x) * (1.0 - smoothstep(0.96, 1.0, x));
        float trim = 1.0 - smoothstep(width * 0.88, width + 0.18, y);
        vec3 tint = vColor.rgb / max(max(vColor.r, vColor.g), vColor.b);
        vec3 edge = pow(tint, vec3(1.9));
        vec3 hue = mix(mix(vec3(0.04, 0.03, 0.07), edge, wake), vec3(1.0, 0.99, 0.95), core);
        fragColor = vec4(hue, max(core, trim * 0.93) * ends * vColor.a);
      }
      return;
    }
    if (!dashed) {
      float x = vLocal.x;
      if (vGlowAux.y >= 2.0) {
        // Sharp alternating kinks on the shared elongated quad, tied to the hop's lifetime.
        float teeth = abs(fract(x * 5.5) - 0.5) * 4.0 - 1.0;
        float y = abs(vLocal.y - teeth * 0.42 * sin(3.14159 * x));
        float edge = 1.0 - smoothstep(0.07, 0.19, y);
        float halo = (1.0 - smoothstep(0.11, 0.47, y)) * 0.18;
        fragColor = vec4(vColor.rgb * (0.78 + 0.62 * edge), (edge + halo) * vColor.a);
        return;
      }
      if (vGlowAux.y >= 1.0) {
        float y = abs(vLocal.y);
        float core = 1.0 - smoothstep(0.09, 0.25, y);
        float glow = 1.0 - smoothstep(0.22, 0.94, y);
        float facets = 0.69 + 0.31 * cos(33.0 * x + vGlowAux.y * 10.0 + y * 7.0);
        vec3 hue = mix(vColor.rgb, vec3(1.0, 0.87, 0.56), core * 0.56);
        fragColor = vec4(hue, (0.72 * core + glow * facets * 0.40) * vColor.a);
        return;
      }
      // Same elongated mesh as a telegraph, but a thin gold Snap link.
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
    float thick = (dashed || tacticalRing || fracture) ? max(vGlowAux.y, 0.012) : 0.032;
    d = abs(sdCircle(vLocal, tacticalRing ? 1.0 : 0.92)) - thick;
    if (dashed || fracture) {
      float ang = atan(vLocal.y, vLocal.x);
      if (fract(ang * (fracture ? 0.6366198 : 5.09)) < (fracture ? 0.24 : 0.48)) discard;
    }
  }

  if (vShape == 4u && cutCrystal) {
    // Monolith hull: four cut obsidian faces and a beveled emissive rim.
    vec2 p = vLocal;
    float hull = sdDiamond(p * vec2(0.89, 1.14), 1.02);
    float bevel = 1.0 - smoothstep(0.01, 0.075, abs(hull + 0.02));
    float face = 0.5 + 0.22 * sign(p.x) - 0.15 * sign(p.y);
    float seam = 1.0 - smoothstep(0.007, 0.022, min(abs(p.x), abs(p.y)));
    float body = 1.0 - smoothstep(-0.012, 0.015, hull);
    vec3 glass = mix(vec3(0.029, 0.018, 0.042), vColor.rgb * 0.34, face + seam * 0.16);
    vec3 rim = mix(vColor.rgb * 1.3, vec3(0.74, 0.40, 0.21), vGlowAux.y * (0.35 + face * 0.48));
    float corona = exp(-max(hull, 0.0) * 15.0) * 0.26 * vGlowAux.x;
    fragColor = vec4(mix(glass, rim, max(bevel, 1.0 - body)), max(body, corona) * vColor.a);
    return;
  }

  if (hollow && vShape != 7u) {
    d = abs(d) - (cutCrystal ? 0.048 : 0.11);
  }

  float aa = max(fwidth(d), 0.015);
  float fillMask = 1.0 - smoothstep(-aa, aa, d);
  float haloFalloff = cutCrystal || tacticalRing ? 17.0 : 6.5;
  float halo = exp(-max(d, 0.0) * haloFalloff) * 0.42 * vGlowAux.x;
  float alpha = clamp(fillMask + halo, 0.0, 1.0) * vColor.a;
  float shield = 0.0;
  if ((vFlags & 16u) != 0u && vGlowAux.y > 0.0) {
    float angle = atan(vLocal.y, vLocal.x) / 6.2831853 + 0.5;
    float sector = fract(angle * 6.0);
    float coverage = 0.08 + clamp(vGlowAux.y, 0.0, 1.0) * 0.73;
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
  // The scene target is RGBA8. Preserve hue instead of clipping every bright channel to white.
  if (fracture || (vLayer == 2u && (vShape == 2u || vShape == 5u))
      || (vLayer == 3u && (vShape == 4u || vShape == 6u || cutCrystal))) {
    hdr /= max(1.0, max(hdr.r, max(hdr.g, hdr.b)));
  }
  fragColor = vec4(mix(hdr, vec3(1.0, 0.72, 0.34), shield), max(alpha, 0.91 * shield));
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

// Drawn beneath the lattice, so distant lines can never cover a gameplay silhouette.
export const ATMOSPHERE_FRAG = `#version 300 es
precision highp float;
in vec2 vUv;
uniform float uAct;
uniform float uTime;
out vec4 fragColor;

float etched(float distanceToLine, float width) {
  return 1.0 - smoothstep(width, width + 0.003, abs(distanceToLine));
}
float strata(vec2 p, float drift) {
  float a = atan(p.y, p.x) + drift;
  float r = length(p);
  // Hexagonal architecture overlaid with an incomplete circular instrument dial.
  float h = cos((fract(a * 0.95493 + 0.5) - 0.5) * 1.0472) * r;
  float shell = etched(h - 0.52, 0.001) * step(0.22, fract(a * 1.90986 + 0.35));
  float dial = etched(r - 0.70, 0.0007) * step(0.14, fract(a * 2.86479));
  float ticks = etched(fract(a * 7.63944) - 0.5, 0.023) * step(0.70, r) * (1.0 - step(0.717, r));
  return shell * 0.42 + dial * 0.33 + ticks * 0.39;
}

void main() {
  vec2 p = (vUv - 0.5) * vec2(1.78, 1.0);
  float r = length(p);
  float t = uTime;
  float glow = exp(-4.5 * dot(p,p));
  vec3 neutral = vec3(0.027, 0.031, 0.059);
  float amber = smoothstep(1.0, 2.0, uAct) * (1.0 - smoothstep(2.0, 3.0, uAct));
  float violet = smoothstep(2.0, 3.0, uAct);
  vec3 voidCol = neutral + vec3(0.005, 0.010, 0.022) * glow;
  voidCol += vec3(0.020, 0.013, -0.003) * amber * smoothstep(0.22, 0.92, r);
  voidCol += vec3(0.016, 0.003, 0.034) * violet * smoothstep(0.20, 0.88, r);

  float etchedRings = strata(p, t * 0.032) + 0.38 * strata(p * 1.34 + vec2(0.11, -0.08), -t * 0.019);
  vec2 dust = p * 38.0 + vec2(t * 0.065, -t * 0.035);
  vec2 cell = floor(dust);
  float h = fract(sin(dot(cell,vec2(27.619,91.237))) * 413.771);
  float point = (1.0 - smoothstep(0.013, 0.064, length(fract(dust) - vec2(h,fract(h*11.8))))) * step(0.91,h);
  vec3 motif = mix(vec3(0.18,0.31,0.39),vec3(0.31,0.24,0.43),violet);
  voidCol += motif * min(0.12, etchedRings * 0.10 + point * 0.055);
  fragColor = vec4(voidCol,1.0);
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
uniform float uAct;
uniform float uTime;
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

  // Restrict the Act IV crimson-temperature shift to dim perimeter pixels.
  // The hot threat channel is neither recolored nor brightened by atmosphere.
  float peripheral = smoothstep(0.32, 0.68, length(dir * vec2(1.34, 1.0)));
  float darkPixel = 1.0 - smoothstep(0.08, 0.21, max(scene.r,max(scene.g,scene.b)));
  float breath = 0.70 + 0.30 * sin(uTime * 0.80);
  col += vec3(0.044, 0.004, 0.009) * peripheral * darkPixel * breath * smoothstep(3.0,4.0,uAct);

  // Subtle dark-prism vignette
  float vig = 1.0 - dot(dir, dir) * 0.32;
  fragColor = vec4(col * vig, 1.0);
}
`;
