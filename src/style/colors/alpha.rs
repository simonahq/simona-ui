use std::sync::atomic::{AtomicU32, Ordering};

static ACTIVE_ALPHA_BITS: AtomicU32 = AtomicU32::new(1.0f32.to_bits());

#[inline]
pub fn current_alpha() -> f32 {
    f32::from_bits(ACTIVE_ALPHA_BITS.load(Ordering::Relaxed))
}

/// Multiplies a color's alpha channel by the active window fade alpha.
#[inline]
pub fn apply_alpha(mut c: [f32; 4]) -> [f32; 4] {
    c[3] *= current_alpha();
    c
}

/// RAII guard that multiplies the active DrawList alpha scope for nested custom rendering.
pub struct RenderAlphaGuard {
    prev_bits: u32,
}

impl Drop for RenderAlphaGuard {
    fn drop(&mut self) {
        ACTIVE_ALPHA_BITS.store(self.prev_bits, Ordering::Relaxed);
    }
}

pub fn push_render_alpha(alpha: f32) -> RenderAlphaGuard {
    let safe_alpha = if alpha.is_finite() {
        alpha.clamp(0.0, 1.0)
    } else {
        1.0
    };
    let prev_bits = ACTIVE_ALPHA_BITS.load(Ordering::Relaxed);
    let next = (f32::from_bits(prev_bits) * safe_alpha).to_bits();
    ACTIVE_ALPHA_BITS.store(next, Ordering::Relaxed);
    RenderAlphaGuard { prev_bits }
}
