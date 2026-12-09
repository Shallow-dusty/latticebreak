//! Fixed-size render history; sampled in simulation ticks, never from a clock.
#[derive(Clone, Copy, Default)]
pub(crate) struct Ghost {
    pub x: f32,
    pub y: f32,
    pub angle: f32,
    pub tick: u32,
}

#[derive(Default)]
pub(crate) struct Trail {
    pub history: [Ghost; 10],
    cursor: usize,
    pub snap_path: [Ghost; 6],
}

impl Trail {
    pub fn record(&mut self, tick: u32, from: (f32, f32), to: (f32, f32), angle: f32) {
        let d2 = (to.0 - from.0).powi(2) + (to.1 - from.1).powi(2);
        if (9.0..=64.0).contains(&d2) {
            self.history[self.cursor] = Ghost {
                x: from.0,
                y: from.1,
                angle,
                tick,
            };
            self.cursor = (self.cursor + 1) % self.history.len();
        }
    }

    pub fn snap(&mut self, tick: u32, from: (f32, f32), to: (f32, f32), angle: f32) {
        for (i, ghost) in self.snap_path.iter_mut().enumerate() {
            let t = (i + 1) as f32 / 7.0;
            *ghost = Ghost {
                x: from.0 + (to.0 - from.0) * t,
                y: from.1 + (to.1 - from.1) * t,
                angle,
                tick,
            };
        }
    }
}
