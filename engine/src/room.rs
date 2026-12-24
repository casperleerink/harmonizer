use crate::{
    block::{Block, LANES, Lanes},
    flush,
};

struct Line {
    samples: Box<[f32]>,
    position: usize,
}

impl Line {
    fn new(samples: usize) -> Self {
        Self { samples: vec![0.0; samples].into(), position: 0 }
    }

    fn run(&self) -> usize {
        self.samples.len() - self.position
    }

    fn next(&mut self, frames: usize) -> &mut [f32] {
        let first = self.position;
        self.position = (first + frames) % self.samples.len();
        &mut self.samples[first..first + frames]
    }

    fn swap(&mut self, mut signal: &mut [f32], mut exchange: impl FnMut(f32, f32) -> (f32, f32)) {
        while !signal.is_empty() {
            let (now, later) = signal.split_at_mut(self.run().min(signal.len()));
            for (cell, signal) in self.next(now.len()).iter_mut().zip(now) {
                (*cell, *signal) = exchange(*cell, *signal);
            }
            signal = later;
        }
    }
}

pub(crate) struct Room {
    lines: [Line; LANES],
    damped: Lanes,
    diffusion: [Line; 4],
    damping: f32,
    air: Line,
    low: f32,
    cutoff: f32,
}

impl Room {
    pub(crate) fn new(rate: f32) -> Self {
        let delay = |ms| Line::new((rate * 0.001 * ms) as usize | 1);
        Self {
            lines: [31.1, 45.7, 38.9, 54.7, 29.3, 50.9, 41.3, 35.3].map(delay),
            damped: Lanes::ZERO,
            diffusion: [4.7, 3.1, 7.7, 1.7].map(delay),
            air: delay(2.7),
            low: 0.0,
            cutoff: (-std::f32::consts::TAU * 1600.0 / rate).exp(),
            damping: 1.0 - (-std::f32::consts::TAU * 5400.0 / rate).exp(),
        }
    }

    pub(crate) fn reset(&mut self) {
        self.low = 0.0;
        self.damped = Lanes::ZERO;
        self.air.samples.fill(0.0);
        for line in self.lines.iter_mut().chain(&mut self.diffusion) {
            line.samples.fill(0.0);
        }
    }

    pub(crate) fn air(&mut self, signal: &mut [f32]) {
        self.air.swap(signal, |delayed, input| {
            self.low = self.cutoff * self.low + (1.0 - self.cutoff) * input;
            (input - self.low, delayed)
        });
        self.low = flush(self.low);
    }

    pub(crate) fn render(&mut self, input: &[Block; 2], frames: usize, output: &mut [Block; 2]) {
        let mut mono = Block::default();
        let sides = input[0].lanes(frames).iter().zip(input[1].lanes(frames));
        let share = const { Lanes::splat(0.125) };
        for (mono, (left, right)) in mono.lanes_mut(frames).iter_mut().zip(sides) {
            *mono = (*left + *right) * share;
        }
        let mono = mono.samples_mut(frames);
        for line in &mut self.diffusion {
            line.swap(mono, |delayed, input| {
                let feedback = delayed - 0.65 * input;
                (input + 0.65 * feedback, feedback)
            });
        }
        let [left, right] = output.each_mut().map(|side| side.samples_mut(frames));
        let polarity = Lanes::from_array([1.0, 1.0, 1.0, 1.0, -1.0, -1.0, -1.0, -1.0]);
        let decay = const { Lanes::splat(0.82) };
        let mut damped = self.damped;
        let mut done = 0;
        while done < frames {
            let run = self.lines.iter().map(Line::run).fold(frames - done, usize::min);
            let [a, b, c, d, e, f, g, h] = self.lines.each_mut().map(|line| line.next(run));
            for i in 0..run {
                let delayed = Lanes::from_array([a[i], b[i], c[i], d[i], e[i], f[i], g[i], h[i]]);
                let kept = polarity * mono[done + i] + (damped.reduce_add() * 0.25 - damped) * decay;
                [a[i], b[i], c[i], d[i], e[i], f[i], g[i], h[i]] = kept.to_array();
                damped += (delayed - damped) * self.damping;
                let sides = damped.to_array();
                left[done + i] = (sides[0] - sides[2]) + (sides[4] - sides[6]);
                right[done + i] = (sides[1] - sides[3]) + (sides[5] - sides[7]);
            }
            done += run;
        }
        self.damped = Lanes::from_array(damped.to_array().map(flush));
    }
}
