//! 64x36 Elastic Warping Lattice (Geometry Wars / Michael Hoffman spring-mass physics).
//! Tuned and stability-verified under 20x simultaneous mega-explosions (0 NaN, <=75px clamp).

use crate::config::{
    LATTICE_COLS, LATTICE_LINE_VERTS, LATTICE_MAX_DISP, LATTICE_NODES, LATTICE_ROWS,
    LATTICE_SPACING, LATTICE_V_MAX,
};

#[derive(Clone, Copy)]
struct StructuralSpring {
    i1: u16,
    i2: u16,
    target_len: f32,
}

#[derive(Clone, Copy)]
struct AnchorSpring {
    idx: u16,
    stiffness: f32,
    damping: f32,
}

pub struct WarpingLattice {
    pub(crate) enabled: bool,
    rx: Vec<f32>,
    ry: Vec<f32>,
    px: Vec<f32>,
    py: Vec<f32>,
    vx: Vec<f32>,
    vy: Vec<f32>,
    ax: Vec<f32>,
    ay: Vec<f32>,
    inv_mass: Vec<f32>,
    damping: Vec<f32>,
    strain: Vec<f32>,
    springs: Vec<StructuralSpring>,
    anchors: Vec<AnchorSpring>,
    /// Interleaved GPU vertex buffer: `[x, y, strain]` per line endpoint.
    pub gpu_line_verts: Vec<f32>,
    pub max_strain: f32,
}

impl WarpingLattice {
    pub fn new() -> Self {
        let mut rx = vec![0.0; LATTICE_NODES];
        let mut ry = vec![0.0; LATTICE_NODES];
        let mut inv_mass = vec![1.0; LATTICE_NODES];

        for r in 0..LATTICE_ROWS {
            for c in 0..LATTICE_COLS {
                let i = r * LATTICE_COLS + c;
                rx[i] = c as f32 * LATTICE_SPACING;
                ry[i] = r as f32 * LATTICE_SPACING;
                if r == 0 || r == LATTICE_ROWS - 1 || c == 0 || c == LATTICE_COLS - 1 {
                    inv_mass[i] = 0.0; // Fixed outer frame
                }
            }
        }

        let mut springs = Vec::with_capacity(LATTICE_NODES * 2);
        let target_len = LATTICE_SPACING * 0.95; // Slightly taut at rest
        for r in 0..LATTICE_ROWS {
            for c in 0..LATTICE_COLS {
                let i = r * LATTICE_COLS + c;
                if c + 1 < LATTICE_COLS {
                    springs.push(StructuralSpring {
                        i1: i as u16,
                        i2: (i + 1) as u16,
                        target_len,
                    });
                }
                if r + 1 < LATTICE_ROWS {
                    springs.push(StructuralSpring {
                        i1: i as u16,
                        i2: (i + LATTICE_COLS) as u16,
                        target_len,
                    });
                }
            }
        }

        let mut anchors = Vec::with_capacity(700);
        for r in 1..(LATTICE_ROWS - 1) {
            for c in 1..(LATTICE_COLS - 1) {
                let i = (r * LATTICE_COLS + c) as u16;
                if r == 1 || r == LATTICE_ROWS - 2 || c == 1 || c == LATTICE_COLS - 2 {
                    anchors.push(AnchorSpring {
                        idx: i,
                        stiffness: 0.12,
                        damping: 0.10,
                    });
                } else if r % 2 == 0 && c % 2 == 0 {
                    // Tuned 2x2 internal anchor settles mega blasts cleanly within ~1.8s
                    anchors.push(AnchorSpring {
                        idx: i,
                        stiffness: 0.008,
                        damping: 0.035,
                    });
                }
            }
        }

        let px = rx.clone();
        let py = ry.clone();

        let mut grid = Self {
            enabled: true,
            rx,
            ry,
            px,
            py,
            vx: vec![0.0; LATTICE_NODES],
            vy: vec![0.0; LATTICE_NODES],
            ax: vec![0.0; LATTICE_NODES],
            ay: vec![0.0; LATTICE_NODES],
            inv_mass,
            damping: vec![0.975; LATTICE_NODES],
            strain: vec![0.0; LATTICE_NODES],
            springs,
            anchors,
            gpu_line_verts: vec![0.0; LATTICE_LINE_VERTS * 3],
            max_strain: 0.0,
        };
        grid.pack_gpu_lines();
        grid
    }

    pub fn reset(&mut self) {
        self.px.copy_from_slice(&self.rx);
        self.py.copy_from_slice(&self.ry);
        self.vx.fill(0.0);
        self.vy.fill(0.0);
        self.ax.fill(0.0);
        self.ay.fill(0.0);
        self.damping.fill(0.975);
        self.strain.fill(0.0);
        self.max_strain = 0.0;
        self.pack_gpu_lines();
    }

    /// Outward shockwave ripple (Chain Detonations, bullets, boss breaks).
    pub fn apply_explosive_force(&mut self, fx: f32, fy: f32, force: f32, radius: f32) {
        if !self.enabled {
            return;
        }
        let r2 = radius * radius;
        let min_c = (((fx - radius) / LATTICE_SPACING).floor() as isize)
            .clamp(1, (LATTICE_COLS - 2) as isize) as usize;
        let max_c = (((fx + radius) / LATTICE_SPACING).ceil() as isize)
            .clamp(1, (LATTICE_COLS - 2) as isize) as usize;
        let min_r = (((fy - radius) / LATTICE_SPACING).floor() as isize)
            .clamp(1, (LATTICE_ROWS - 2) as isize) as usize;
        let max_r = (((fy + radius) / LATTICE_SPACING).ceil() as isize)
            .clamp(1, (LATTICE_ROWS - 2) as isize) as usize;

        for r in min_r..=max_r {
            let base = r * LATTICE_COLS;
            for c in min_c..=max_c {
                let i = base + c;
                let dx = self.px[i] - fx;
                let dy = self.py[i] - fy;
                let d2 = dx * dx + dy * dy;
                if d2 < r2 {
                    let s = (100.0 * force) / (10000.0 + d2);
                    self.ax[i] += dx * s;
                    self.ay[i] += dy * s;
                    self.damping[i] *= 0.62;
                }
            }
        }
    }

    /// Inward gravity well (Phase-Snap pull, Siphon vortex, Singularity Collapse).
    pub fn apply_implosive_force(&mut self, fx: f32, fy: f32, force: f32, radius: f32) {
        if !self.enabled {
            return;
        }
        let r2 = radius * radius;
        let min_c = (((fx - radius) / LATTICE_SPACING).floor() as isize)
            .clamp(1, (LATTICE_COLS - 2) as isize) as usize;
        let max_c = (((fx + radius) / LATTICE_SPACING).ceil() as isize)
            .clamp(1, (LATTICE_COLS - 2) as isize) as usize;
        let min_r = (((fy - radius) / LATTICE_SPACING).floor() as isize)
            .clamp(1, (LATTICE_ROWS - 2) as isize) as usize;
        let max_r = (((fy + radius) / LATTICE_SPACING).ceil() as isize)
            .clamp(1, (LATTICE_ROWS - 2) as isize) as usize;

        for r in min_r..=max_r {
            let base = r * LATTICE_COLS;
            for c in min_c..=max_c {
                let i = base + c;
                let dx = fx - self.px[i];
                let dy = fy - self.py[i];
                let d2 = dx * dx + dy * dy;
                if d2 < r2 {
                    let s = (10.0 * force) / (100.0 + d2);
                    self.ax[i] += dx * s;
                    self.ay[i] += dy * s;
                    self.damping[i] *= 0.62;
                }
            }
        }
    }

    pub fn step(&mut self) {
        if !self.enabled {
            return;
        }
        const K_STRUCT: f32 = 0.28;
        const B_STRUCT: f32 = 0.06;

        // Pull-only structural springs
        for sp in &self.springs {
            let i1 = sp.i1 as usize;
            let i2 = sp.i2 as usize;
            let dx = self.px[i1] - self.px[i2];
            let dy = self.py[i1] - self.py[i2];
            let d2 = dx * dx + dy * dy;
            if d2 <= sp.target_len * sp.target_len || d2 < 1e-12 {
                continue;
            }
            let d = d2.sqrt();
            let excess = (d - sp.target_len) / d;
            let sx = dx * excess;
            let sy = dy * excess;
            let dvx = self.vx[i2] - self.vx[i1];
            let dvy = self.vy[i2] - self.vy[i1];
            let fx = K_STRUCT * sx - dvx * B_STRUCT;
            let fy = K_STRUCT * sy - dvy * B_STRUCT;
            self.ax[i1] -= fx * self.inv_mass[i1];
            self.ay[i1] -= fy * self.inv_mass[i1];
            self.ax[i2] += fx * self.inv_mass[i2];
            self.ay[i2] += fy * self.inv_mass[i2];
        }

        // Rest-position anchor springs
        for a in &self.anchors {
            let i = a.idx as usize;
            let dx = self.px[i] - self.rx[i];
            let dy = self.py[i] - self.ry[i];
            self.ax[i] += -a.stiffness * dx - a.damping * self.vx[i];
            self.ay[i] += -a.stiffness * dy - a.damping * self.vy[i];
        }

        // Symplectic Euler + velocity/displacement hard clamp + denormal flush
        let vmax2 = LATTICE_V_MAX * LATTICE_V_MAX;
        let mut max_disp = 0.0f32;
        for i in 0..LATTICE_NODES {
            if self.inv_mass[i] == 0.0 {
                self.ax[i] = 0.0;
                self.ay[i] = 0.0;
                continue;
            }
            let mut vx = self.vx[i] + self.ax[i];
            let mut vy = self.vy[i] + self.ay[i];
            let v2 = vx * vx + vy * vy;
            if v2 > vmax2 {
                let s = LATTICE_V_MAX / v2.sqrt();
                vx *= s;
                vy *= s;
            }
            let mut px = self.px[i] + vx;
            let mut py = self.py[i] + vy;
            let ddx = px - self.rx[i];
            let ddy = py - self.ry[i];
            let mut disp = (ddx * ddx + ddy * ddy).sqrt();
            if disp > LATTICE_MAX_DISP {
                let s = LATTICE_MAX_DISP / disp;
                px = self.rx[i] + ddx * s;
                py = self.ry[i] + ddy * s;
                disp = LATTICE_MAX_DISP;
            }
            self.px[i] = px;
            self.py[i] = py;
            self.strain[i] = (disp / 36.0).min(1.0);
            if disp > max_disp {
                max_disp = disp;
            }
            self.ax[i] = 0.0;
            self.ay[i] = 0.0;
            if v2 < 1e-6 {
                self.vx[i] = 0.0;
                self.vy[i] = 0.0;
            } else {
                let d_eff = self.damping[i].max(0.35);
                self.vx[i] = vx * d_eff;
                self.vy[i] = vy * d_eff;
            }
            self.damping[i] = 0.975;
        }
        self.max_strain = max_disp;
    }

    /// Packs `[x, y, strain]` pairs for WebGL2 `GL_LINES` upload.
    pub fn pack_gpu_lines(&mut self) {
        let mut out = 0usize;
        for r in 0..LATTICE_ROWS {
            let base = r * LATTICE_COLS;
            for c in 0..(LATTICE_COLS - 1) {
                let i1 = base + c;
                let i2 = i1 + 1;
                self.gpu_line_verts[out] = self.px[i1];
                self.gpu_line_verts[out + 1] = self.py[i1];
                self.gpu_line_verts[out + 2] = self.strain[i1];
                self.gpu_line_verts[out + 3] = self.px[i2];
                self.gpu_line_verts[out + 4] = self.py[i2];
                self.gpu_line_verts[out + 5] = self.strain[i2];
                out += 6;
            }
        }
        for c in 0..LATTICE_COLS {
            for r in 0..(LATTICE_ROWS - 1) {
                let i1 = r * LATTICE_COLS + c;
                let i2 = i1 + LATTICE_COLS;
                self.gpu_line_verts[out] = self.px[i1];
                self.gpu_line_verts[out + 1] = self.py[i1];
                self.gpu_line_verts[out + 2] = self.strain[i1];
                self.gpu_line_verts[out + 3] = self.px[i2];
                self.gpu_line_verts[out + 4] = self.py[i2];
                self.gpu_line_verts[out + 5] = self.strain[i2];
                out += 6;
            }
        }
    }
}

impl Default for WarpingLattice {
    fn default() -> Self {
        Self::new()
    }
}
