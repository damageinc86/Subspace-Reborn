//! How good a bot is: it changes how a bot reacts, never what the physics
//! allows.

use sim::rng::VieRng;

/// A bot's skill level.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Skill {
    Easy,
    #[default]
    Normal,
    Hard,
}

impl Skill {
    pub const ALL: [Skill; 3] = [Skill::Easy, Skill::Normal, Skill::Hard];

    /// Ticks before reacting to a newly seen enemy or shot.
    pub fn reaction_ticks(self) -> u32 {
        match self {
            Skill::Easy => 60,
            Skill::Normal => 30,
            Skill::Hard => 10,
        }
    }

    /// A random aiming mistake, in rotation units (1000 = one of the
    /// ship's 40 directions).
    pub fn aim_error(self, rng: &mut VieRng) -> i64 {
        let r = rng.next() as i64;
        match self {
            Skill::Easy => r % 6001 - 3000,
            Skill::Normal => r % 2001 - 1000,
            Skill::Hard => {
                let e = r % 1001;
                if rng.next().is_multiple_of(2) {
                    e
                } else {
                    -e
                }
            }
        }
    }

    /// Chance (percent) of dodging a shot it has noticed.
    pub fn dodge_percent(self) -> u32 {
        match self {
            Skill::Easy => 30,
            Skill::Normal => 60,
            Skill::Hard => 90,
        }
    }

    /// Whether it uses repels, bursts, portals and warps.
    pub fn uses_items(self) -> bool {
        self != Skill::Easy
    }

    pub fn name(self) -> &'static str {
        match self {
            Skill::Easy => "Easy",
            Skill::Normal => "Normal",
            Skill::Hard => "Hard",
        }
    }

    /// Read a skill name, any letter case.
    pub fn parse(s: &str) -> Option<Skill> {
        Skill::ALL
            .into_iter()
            .find(|k| k.name().eq_ignore_ascii_case(s.trim()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::rng::VieRng;

    #[test]
    fn numbers_per_level() {
        assert_eq!(Skill::Easy.reaction_ticks(), 60);
        assert_eq!(Skill::Normal.reaction_ticks(), 30);
        assert_eq!(Skill::Hard.reaction_ticks(), 10);
        assert_eq!(Skill::Easy.dodge_percent(), 30);
        assert_eq!(Skill::Normal.dodge_percent(), 60);
        assert_eq!(Skill::Hard.dodge_percent(), 90);
        assert!(!Skill::Easy.uses_items());
        assert!(Skill::Normal.uses_items() && Skill::Hard.uses_items());
    }

    #[test]
    fn skill_aim_error_ranges() {
        let mut rng = VieRng::new(3);
        let (mut lo, mut hi) = (i64::MAX, i64::MIN);
        for _ in 0..10_000 {
            let e = Skill::Easy.aim_error(&mut rng);
            assert!((-3000..=3000).contains(&e));
            lo = lo.min(e);
            hi = hi.max(e);
            let n = Skill::Normal.aim_error(&mut rng);
            assert!((-1000..=1000).contains(&n));
            let h = Skill::Hard.aim_error(&mut rng).abs();
            assert!(h <= 1000);
        }
        assert!(
            lo < -2500 && hi > 2500,
            "easy errors should spread: {lo}..{hi}"
        );
    }

    #[test]
    fn names_round_trip() {
        for s in [Skill::Easy, Skill::Normal, Skill::Hard] {
            assert_eq!(Skill::parse(s.name()), Some(s));
            assert_eq!(Skill::parse(&s.name().to_uppercase()), Some(s));
        }
        assert_eq!(Skill::parse("expert"), None);
    }
}
