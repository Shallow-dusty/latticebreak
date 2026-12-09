import { ARENA_H, ARENA_W, FLOATS_PER_INSTANCE } from "../wasmBridge";
import {
  ATMOSPHERE_FRAG,
  COMPOSITE_FRAG,
  FULLSCREEN_VERT,
  KAWASE_DOWN_FRAG,
  KAWASE_UP_FRAG,
  LATTICE_FRAG,
  LATTICE_VERT,
  SDF_FRAG,
  SDF_VERT,
} from "./shaders";

const MAX_INSTANCES = 16384;
const MAX_LATTICE_FLOATS = 9016 * 3;

interface RenderTarget {
  fbo: WebGLFramebuffer;
  tex: WebGLTexture;
  w: number;
  h: number;
}

export class Gl2Renderer {
  private readonly gl: WebGL2RenderingContext;
  private readonly atmosphereProg: WebGLProgram;
  private readonly latticeProg: WebGLProgram;
  private readonly sdfProg: WebGLProgram;
  private readonly downProg: WebGLProgram;
  private readonly upProg: WebGLProgram;
  private readonly compProg: WebGLProgram;

  private readonly latticeVao: WebGLVertexArrayObject;
  private readonly latticeVbo: WebGLBuffer;
  private readonly sdfVao: WebGLVertexArrayObject;
  private readonly instanceVbo: WebGLBuffer;
  private readonly emptyVao: WebGLVertexArrayObject;

  private sceneRt!: RenderTarget;
  private bloomDown: RenderTarget[] = [];
  private bloomUp: RenderTarget[] = [];
  private width = 1280;
  private height = 720;

  constructor(private readonly canvas: HTMLCanvasElement) {
    const gl = canvas.getContext("webgl2", {
      alpha: false,
      antialias: false,
      depth: false,
      stencil: false,
      powerPreference: "high-performance",
    });
    if (!gl) {
      throw new Error("WebGL2 is required for LATTICEBREAK.");
    }
    this.gl = gl;

    // Optional half-float HDR FBO support (falls back cleanly to RGBA8 if unavailable)
    gl.getExtension("EXT_color_buffer_float");

    this.atmosphereProg = this.link(FULLSCREEN_VERT, ATMOSPHERE_FRAG);
    this.latticeProg = this.link(LATTICE_VERT, LATTICE_FRAG);
    this.sdfProg = this.link(SDF_VERT, SDF_FRAG);
    this.downProg = this.link(FULLSCREEN_VERT, KAWASE_DOWN_FRAG);
    this.upProg = this.link(FULLSCREEN_VERT, KAWASE_UP_FRAG);
    this.compProg = this.link(FULLSCREEN_VERT, COMPOSITE_FRAG);

    // Pre-allocate Lattice VBO (DYNAMIC_DRAW -> bufferSubData every frame, zero reallocs!)
    this.latticeVao = gl.createVertexArray()!;
    this.latticeVbo = gl.createBuffer()!;
    gl.bindVertexArray(this.latticeVao);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.latticeVbo);
    gl.bufferData(gl.ARRAY_BUFFER, MAX_LATTICE_FLOATS * 4, gl.DYNAMIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 12, 0);
    gl.enableVertexAttribArray(1);
    gl.vertexAttribPointer(1, 1, gl.FLOAT, false, 12, 8);

    // Pre-allocate Single-Call Instanced SDF VAO
    this.sdfVao = gl.createVertexArray()!;
    gl.bindVertexArray(this.sdfVao);
    const quadVbo = gl.createBuffer()!;
    gl.bindBuffer(gl.ARRAY_BUFFER, quadVbo);
    gl.bufferData(
      gl.ARRAY_BUFFER,
      new Float32Array([-1, -1, 1, -1, -1, 1, -1, 1, 1, -1, 1, 1]),
      gl.STATIC_DRAW
    );
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);

    this.instanceVbo = gl.createBuffer()!;
    gl.bindBuffer(gl.ARRAY_BUFFER, this.instanceVbo);
    gl.bufferData(gl.ARRAY_BUFFER, MAX_INSTANCES * FLOATS_PER_INSTANCE * 4, gl.DYNAMIC_DRAW);
    const stride = FLOATS_PER_INSTANCE * 4; // 32 bytes
    gl.enableVertexAttribArray(1);
    gl.vertexAttribPointer(1, 4, gl.FLOAT, false, stride, 0);
    gl.vertexAttribDivisor(1, 1);
    gl.enableVertexAttribArray(2);
    gl.vertexAttribIPointer(2, 1, gl.UNSIGNED_INT, stride, 16);
    gl.vertexAttribDivisor(2, 1);
    gl.enableVertexAttribArray(3);
    gl.vertexAttribIPointer(3, 1, gl.UNSIGNED_INT, stride, 20);
    gl.vertexAttribDivisor(3, 1);
    gl.enableVertexAttribArray(4);
    gl.vertexAttribPointer(4, 2, gl.FLOAT, false, stride, 24);
    gl.vertexAttribDivisor(4, 1);

    this.emptyVao = gl.createVertexArray()!;
    gl.bindVertexArray(null);

    this.resize();
  }

  resize(): void {
    const dpr = Math.min(window.devicePixelRatio || 1, 2);
    // The CSS canvas is the fitted arena; use that same rectangle for render resolution and aim.
    const rect = this.canvas.getBoundingClientRect();
    const w = Math.max(1, Math.round(rect.width * dpr));
    const h = Math.max(1, Math.round(rect.height * dpr));
    if (this.canvas.width === w && this.canvas.height === h && this.sceneRt) return;
    this.canvas.width = w;
    this.canvas.height = h;
    this.width = w;
    this.height = h;
    this.rebuildTargets(w, h);
  }

  private rebuildTargets(w: number, h: number): void {
    const gl = this.gl;
    const destroy = (rt?: RenderTarget) => {
      if (!rt) return;
      gl.deleteFramebuffer(rt.fbo);
      gl.deleteTexture(rt.tex);
    };
    destroy(this.sceneRt);
    this.bloomDown.forEach(destroy);
    this.bloomUp.forEach(destroy);
    this.bloomDown = [];
    this.bloomUp = [];

    this.sceneRt = this.createTarget(w, h);
    let bw = Math.max(2, w >> 1);
    let bh = Math.max(2, h >> 1);
    for (let i = 0; i < 3; i++) {
      this.bloomDown.push(this.createTarget(bw, bh));
      this.bloomUp.push(this.createTarget(bw, bh));
      bw = Math.max(2, bw >> 1);
      bh = Math.max(2, bh >> 1);
    }
  }

  private createTarget(w: number, h: number): RenderTarget {
    const gl = this.gl;
    const tex = gl.createTexture()!;
    gl.bindTexture(gl.TEXTURE_2D, tex);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, w, h, 0, gl.RGBA, gl.UNSIGNED_BYTE, null);

    const fbo = gl.createFramebuffer()!;
    gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, tex, 0);
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    return { fbo, tex, w, h };
  }

  render(
    latticeVerts: Float32Array,
    latticeVertCount: number,
    instances: Float32Array,
    instanceCount: number,
    shakeX: number,
    shakeY: number,
    chroma: number,
    act: number,
    time: number,
  ): void {
    const gl = this.gl;

    // --- PASS 0 + PASS 1: Scene FBO (Void + Warping Lattice + Single-Call SDF) ---
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.sceneRt.fbo);
    gl.viewport(0, 0, this.width, this.height);
    gl.disable(gl.BLEND);
    gl.useProgram(this.atmosphereProg);
    this.atmosphereClock(this.atmosphereProg, act, time);
    gl.bindVertexArray(this.emptyVao);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA);

    // Pass 0: Elastic Warping Lattice
    gl.useProgram(this.latticeProg);
    this.atmosphereClock(this.latticeProg, act, time);
    gl.uniform2f(gl.getUniformLocation(this.latticeProg, "uArena"), ARENA_W, ARENA_H);
    gl.uniform2f(gl.getUniformLocation(this.latticeProg, "uShake"), shakeX, shakeY);
    gl.bindVertexArray(this.latticeVao);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.latticeVbo);
    gl.bufferSubData(gl.ARRAY_BUFFER, 0, latticeVerts);
    gl.drawArrays(gl.LINES, 0, latticeVertCount);

    // Pass 1: Single-Call Instanced SDF Entities
    if (instanceCount > 0) {
      gl.useProgram(this.sdfProg);
      gl.uniform2f(gl.getUniformLocation(this.sdfProg, "uArena"), ARENA_W, ARENA_H);
      gl.uniform2f(gl.getUniformLocation(this.sdfProg, "uShake"), shakeX, shakeY);
      gl.bindVertexArray(this.sdfVao);
      gl.bindBuffer(gl.ARRAY_BUFFER, this.instanceVbo);
      gl.bufferSubData(gl.ARRAY_BUFFER, 0, instances);
      gl.drawArraysInstanced(gl.TRIANGLES, 0, 6, instanceCount);
    }

    // --- PASS 2: 3-Level Dual-Kawase Downsample ---
    gl.disable(gl.BLEND);
    gl.bindVertexArray(this.emptyVao);
    gl.useProgram(this.downProg);
    let srcTex = this.sceneRt.tex;
    let srcW = this.width;
    let srcH = this.height;
    for (let i = 0; i < this.bloomDown.length; i++) {
      const dst = this.bloomDown[i];
      gl.bindFramebuffer(gl.FRAMEBUFFER, dst.fbo);
      gl.viewport(0, 0, dst.w, dst.h);
      gl.activeTexture(gl.TEXTURE0);
      gl.bindTexture(gl.TEXTURE_2D, srcTex);
      gl.uniform1i(gl.getUniformLocation(this.downProg, "uTex"), 0);
      gl.uniform2f(gl.getUniformLocation(this.downProg, "uTexel"), 1.0 / srcW, 1.0 / srcH);
      gl.uniform1f(gl.getUniformLocation(this.downProg, "uThreshold"), i === 0 ? 0.62 : 0.0);
      gl.drawArrays(gl.TRIANGLES, 0, 3);
      srcTex = dst.tex;
      srcW = dst.w;
      srcH = dst.h;
    }

    // --- PASS 3: Dual-Kawase Upsample ---
    gl.useProgram(this.upProg);
    let upSrc = this.bloomDown[this.bloomDown.length - 1];
    for (let i = this.bloomUp.length - 2; i >= 0; i--) {
      const dst = this.bloomUp[i];
      gl.bindFramebuffer(gl.FRAMEBUFFER, dst.fbo);
      gl.viewport(0, 0, dst.w, dst.h);
      gl.activeTexture(gl.TEXTURE0);
      gl.bindTexture(gl.TEXTURE_2D, upSrc.tex);
      gl.uniform1i(gl.getUniformLocation(this.upProg, "uTex"), 0);
      gl.uniform2f(gl.getUniformLocation(this.upProg, "uTexel"), 1.0 / upSrc.w, 1.0 / upSrc.h);
      gl.drawArrays(gl.TRIANGLES, 0, 3);
      upSrc = dst;
    }

    // --- PASS 4: ACES Filmic Composite + Trauma Chromatic Aberration ---
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    gl.viewport(0, 0, this.width, this.height);
    gl.useProgram(this.compProg);
    this.atmosphereClock(this.compProg, act, time);
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, this.sceneRt.tex);
    gl.uniform1i(gl.getUniformLocation(this.compProg, "uScene"), 0);
    gl.activeTexture(gl.TEXTURE1);
    gl.bindTexture(gl.TEXTURE_2D, upSrc.tex);
    gl.uniform1i(gl.getUniformLocation(this.compProg, "uBloom"), 1);
    gl.uniform1f(gl.getUniformLocation(this.compProg, "uChroma"), chroma);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
  }

  private atmosphereClock(program: WebGLProgram, act: number, time: number): void {
    const gl = this.gl;
    gl.uniform1f(gl.getUniformLocation(program, "uAct"), act);
    gl.uniform1f(gl.getUniformLocation(program, "uTime"), time);
  }

  private link(vsSrc: string, fsSrc: string): WebGLProgram {
    const gl = this.gl;
    const compile = (type: number, src: string) => {
      const sh = gl.createShader(type)!;
      gl.shaderSource(sh, src);
      gl.compileShader(sh);
      if (!gl.getShaderParameter(sh, gl.COMPILE_STATUS)) {
        throw new Error(`Shader compile error: ${gl.getShaderInfoLog(sh)}`);
      }
      return sh;
    };
    const p = gl.createProgram()!;
    gl.attachShader(p, compile(gl.VERTEX_SHADER, vsSrc));
    gl.attachShader(p, compile(gl.FRAGMENT_SHADER, fsSrc));
    gl.linkProgram(p);
    if (!gl.getProgramParameter(p, gl.LINK_STATUS)) {
      throw new Error(`Program link error: ${gl.getProgramInfoLog(p)}`);
    }
    return p;
  }
}
