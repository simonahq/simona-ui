/// Monotonic easing curves (no overshoot).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Easing {
    Linear,
    Standard,
    StandardDecelerate,
    StandardAccelerate,
    EmphasizedDecelerate,
    EmphasizedAccelerate,
}

impl Easing {
    #[inline]
    pub fn sample(self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        match self {
            Self::Linear => t,
            Self::Standard => {
                // Smooth cubic ease-in-out.
                if t < 0.5 {
                    4.0 * t * t * t
                } else {
                    1.0 - (-2.0 * t + 2.0).powi(3) * 0.5
                }
            }
            Self::StandardDecelerate => {
                let inv = 1.0 - t;
                1.0 - inv * inv * inv
            }
            Self::StandardAccelerate => t * t * t,
            Self::EmphasizedDecelerate => {
                let inv = 1.0 - t;
                let inv2 = inv * inv;
                1.0 - inv2 * inv2
            }
            Self::EmphasizedAccelerate => {
                let t2 = t * t;
                t2 * t2
            }
        }
    }
}

/// Duration (seconds) and easing curve pair.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AnimationPreset {
    pub duration: f32,
    pub easing: Easing,
}

impl AnimationPreset {
    pub const fn new(duration: f32, easing: Easing) -> Self {
        Self { duration, easing }
    }
}

/// Standard transition duration and easing presets.
pub struct AnimationPresets;

impl AnimationPresets {
    pub const SHORT1: f32 = 0.05;
    pub const SHORT2: f32 = 0.10;
    pub const SHORT3: f32 = 0.15;
    pub const SHORT4: f32 = 0.20;
    pub const MEDIUM1: f32 = 0.25;
    pub const MEDIUM2: f32 = 0.30;

    pub const FAST: AnimationPreset = AnimationPreset::new(Self::SHORT2, Easing::StandardDecelerate);
    pub const SMOOTH: AnimationPreset =
        AnimationPreset::new(Self::SHORT3, Easing::EmphasizedDecelerate);
    pub const UTILITY: AnimationPreset = AnimationPreset::new(Self::MEDIUM2, Easing::Standard);
    pub const ENTER: AnimationPreset =
        AnimationPreset::new(Self::MEDIUM1, Easing::StandardDecelerate);
    pub const EXIT: AnimationPreset =
        AnimationPreset::new(Self::SHORT4, Easing::StandardAccelerate);
    pub const EMPHASIZED_ENTER: AnimationPreset =
        AnimationPreset::new(0.45, Easing::EmphasizedDecelerate);
    pub const EMPHASIZED_EXIT: AnimationPreset =
        AnimationPreset::new(0.35, Easing::EmphasizedAccelerate);
}

/// Stack-allocated animated `f32` value stepped by `dt` (seconds).
#[derive(Debug, Clone, Copy)]
pub struct AnimValue {
    start: f32,
    current: f32,
    target: f32,
    elapsed: f32,
    duration: f32,
    easing: Easing,
}

impl AnimValue {
    pub const fn new(initial: f32, duration: f32, easing: Easing) -> Self {
        Self {
            start: initial,
            current: initial,
            target: initial,
            elapsed: duration,
            duration,
            easing,
        }
    }

    pub const fn with_preset(initial: f32, preset: AnimationPreset) -> Self {
        Self::new(initial, preset.duration, preset.easing)
    }

    /// Default 150ms emphasized-decelerate transition.
    pub const fn smooth(initial: f32) -> Self {
        Self::with_preset(initial, AnimationPresets::SMOOTH)
    }

    /// Fast 100ms decelerate transition for hover and press feedback.
    pub const fn fast(initial: f32) -> Self {
        Self::with_preset(initial, AnimationPresets::FAST)
    }

    #[inline]
    pub fn snap(&mut self, value: f32) {
        self.start = value;
        self.current = value;
        self.target = value;
        self.elapsed = self.duration;
    }

    /// Starts a transition to `target` using the given `AnimationPreset`.
    #[inline]
    pub fn run(&mut self, target: f32, preset: AnimationPreset) {
        if (self.current - target).abs() <= f32::EPSILON
            && (self.target - target).abs() <= f32::EPSILON
        {
            self.duration = preset.duration;
            self.easing = preset.easing;
            self.elapsed = self.duration;
            return;
        }
        if (self.target - target).abs() > f32::EPSILON
            || (self.duration - preset.duration).abs() > f32::EPSILON
            || self.easing != preset.easing
        {
            self.start = self.current;
            self.target = target;
            self.duration = preset.duration;
            self.easing = preset.easing;
            self.elapsed = 0.0;
        }
    }

    #[inline]
    pub fn set_target(&mut self, target: f32) {
        if (self.target - target).abs() > f32::EPSILON {
            self.start = self.current;
            self.target = target;
            self.elapsed = 0.0;
        }
    }

    #[inline]
    pub fn update(&mut self, dt: f32) -> f32 {
        if self.duration <= 0.0 || self.elapsed >= self.duration {
            self.current = self.target;
            return self.current;
        }
        self.elapsed = (self.elapsed + dt.max(0.0)).min(self.duration);
        let progress = (self.elapsed / self.duration).clamp(0.0, 1.0);
        let k = self.easing.sample(progress);
        self.current = self.start + (self.target - self.start) * k;
        self.current
    }

    #[inline]
    pub const fn is_alive(&self) -> bool {
        self.elapsed < self.duration && (self.current - self.target).abs() > 1e-4
    }

    #[inline]
    pub const fn value(&self) -> f32 {
        self.current
    }
}

#[inline]
pub fn lerp_color(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    let t = t.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
        a[3] + (b[3] - a[3]) * t,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn anim_reaches_target_without_overshoot() {
        let mut a = AnimValue::with_preset(0.0, AnimationPresets::ENTER);
        a.run(1.0, AnimationPresets::ENTER);
        for _ in 0..30 {
            let v = a.update(0.01);
            assert!((0.0..=1.0).contains(&v));
        }
        assert!((a.value() - 1.0).abs() < 1e-5);
        assert!(!a.is_alive());
    }
}
