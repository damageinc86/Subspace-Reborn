//! The original game's random number generator.
//!
//! A Park-Miller style generator used by SubSpace/Continuum for start
//! positions, prizes, doors and more. Formula as recorded by the reference
//! clients `nullspace-rs` and `zero` (`VieRng` / `VieRNG`).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VieRng {
    pub seed: i32,
}

impl VieRng {
    pub fn new(seed: i32) -> Self {
        Self { seed }
    }

    /// Advance and return the new value.
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> u32 {
        let s = self.seed as u32;
        let mut n = (s % 0x1F31D)
            .wrapping_mul(0x41A7)
            .wrapping_sub((s / 0x1F31D).wrapping_mul(0xB14))
            .wrapping_add(0x7B);
        if n >> 31 > 0 {
            n = n.wrapping_add(0x7FFF_FFFF);
        }
        self.seed = n as i32;
        n
    }

    /// The xorshift step used to derive a second seed.
    pub fn xorshift(seed: u32) -> u32 {
        let mut s = seed;
        s ^= s << 13;
        s ^= s >> 17;
        s ^= s << 5;
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_sequence() {
        // Worked by hand from the formula: 1 -> 1*16807 + 123 = 16930, ...
        let mut r = VieRng::new(1);
        assert_eq!(r.next(), 16_930);
        assert_eq!(r.next(), 284_542_633); // 16930 * 16807 + 123
                                           // Same seed, same numbers.
        let (mut a, mut b) = (VieRng::new(12345), VieRng::new(12345));
        for _ in 0..1000 {
            assert_eq!(a.next(), b.next());
        }
    }
}
