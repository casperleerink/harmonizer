struct Line {
    samples: Box<[f32]>,
    cursor: usize,
    damped: f32,
}

impl Line {
    fn new(length: usize) -> Self {
        Self { samples: vec![0.0; length].into(), cursor: 0, damped: 0.0 }
    }

    fn reset(&mut self) {
        self.samples.fill(0.0);
        self.cursor = 0;
        self.damped = 0.0;
    }

    #[inline]
    fn replace(&mut self, value: f32) -> f32 {
        let old = self.samples[self.cursor];
        self.samples[self.cursor] = crate::flush(value);
        self.cursor = (self.cursor + 1) % self.samples.len();
        old
    }

    #[inline]
    fn diffuse(&mut self, input: f32) -> f32 {
        let feedback = self.samples[self.cursor] - 0.65 * input;
        self.replace(input + 0.65 * feedback);
        feedback
    }
}

pub(crate) struct Room {
    lines: [Line; 8],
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
            diffusion: [4.7, 3.1, 7.7, 1.7].map(delay),
            air: delay(2.7),
            low: 0.0,
            cutoff: 1.0 - (-std::f32::consts::TAU * 1600.0 / rate).exp(),
            damping: 1.0 - (-std::f32::consts::TAU * 5400.0 / rate).exp(),
        }
    }

    pub(crate) fn reset(&mut self) {
        self.air.reset();
        self.low = 0.0;
        for line in self.lines.iter_mut().chain(&mut self.diffusion) {
            line.reset();
        }
    }

    #[inline]
    pub(crate) fn air(&mut self, signal: f32) -> f32 {
        self.low = crate::flush(self.low + self.cutoff * (signal - self.low));
        self.air.replace(signal - self.low)
    }

    #[inline]
    pub(crate) fn sample(&mut self, input: [f32; 2]) -> [f32; 2] {
        let mut mono = (input[0] + input[1]) * 0.125;
        for line in &mut self.diffusion {
            mono = line.diffuse(mono);
        }
        let sum = self.lines.iter().map(|line| line.damped).sum::<f32>() * 0.25;
        let mut output = [0.0; 2];
        for (i, line) in self.lines.iter_mut().enumerate() {
            let send = if i < 4 { mono } else { -mono };
            let delayed = line.replace(send + 0.82 * (sum - line.damped));
            line.damped = crate::flush(line.damped + self.damping * (delayed - line.damped));
            let sign = if i & 2 == 0 { 1.0 } else { -1.0 };
            output[i & 1] += sign * line.damped;
        }
        output
    }
}
