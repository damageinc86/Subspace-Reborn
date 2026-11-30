//! Who may control bots: zone admins (the person who launched the zone is
//! always one). Each `?bot` command and the Zone Admin section can later
//! be opened to named players or to everyone.

/// Who may use something.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Level {
    Admin,
    Named(Vec<String>),
    Everyone,
}

impl Level {
    fn parse(s: &str) -> Level {
        let s = s.trim();
        if s.eq_ignore_ascii_case("admin") {
            Level::Admin
        } else if s.eq_ignore_ascii_case("everyone") {
            Level::Everyone
        } else {
            Level::Named(
                s.split(',')
                    .map(|n| n.trim().to_string())
                    .filter(|n| !n.is_empty())
                    .collect(),
            )
        }
    }

    fn text(&self) -> String {
        match self {
            Level::Admin => "admin".into(),
            Level::Everyone => "everyone".into(),
            Level::Named(v) => v.join(","),
        }
    }

    fn lets(&self, who: &str) -> bool {
        match self {
            Level::Admin => false,
            Level::Everyone => true,
            Level::Named(v) => v.iter().any(|n| n.eq_ignore_ascii_case(who)),
        }
    }
}

/// A zone's bot permissions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Permissions {
    pub admins: Vec<String>,
    pub zone_admin_section: Level,
    /// Sub-commands (e.g. "list") opened beyond admins.
    pub commands: Vec<(String, Level)>,
}

impl Permissions {
    /// Only `name` (the launcher) is an admin; nothing is opened.
    pub fn launcher(name: &str) -> Self {
        Self {
            admins: vec![name.to_string()],
            zone_admin_section: Level::Admin,
            commands: Vec::new(),
        }
    }

    fn is_admin(&self, who: &str, is_launcher: bool) -> bool {
        is_launcher || self.admins.iter().any(|a| a.eq_ignore_ascii_case(who))
    }

    /// Whether `who` may use `?bot <sub>`.
    pub fn may(&self, who: &str, is_launcher: bool, sub: &str) -> bool {
        self.is_admin(who, is_launcher)
            || self
                .commands
                .iter()
                .any(|(c, l)| c.eq_ignore_ascii_case(sub) && l.lets(who))
    }

    /// Whether `who` sees the Zone Admin section.
    pub fn may_see_zone_admin(&self, who: &str, is_launcher: bool) -> bool {
        self.is_admin(who, is_launcher) || self.zone_admin_section.lets(who)
    }

    /// Lines for the zone file: `Admin=`, `Section=`, `Command=sub:level`.
    pub fn to_text(&self) -> String {
        let mut out = String::new();
        for a in &self.admins {
            out += &format!("Admin={a}\n");
        }
        if self.zone_admin_section != Level::Admin {
            out += &format!("Section={}\n", self.zone_admin_section.text());
        }
        for (c, l) in &self.commands {
            out += &format!("Command={c}:{}\n", l.text());
        }
        out
    }

    /// Read the lines [`Permissions::to_text`] writes; other lines are
    /// ignored (the zone file holds other settings too).
    pub fn from_text(text: &str) -> Self {
        let mut p = Self {
            admins: Vec::new(),
            zone_admin_section: Level::Admin,
            commands: Vec::new(),
        };
        for line in text.lines() {
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            match k.trim().to_lowercase().as_str() {
                "admin" if !v.trim().is_empty() => p.admins.push(v.trim().to_string()),
                "section" => p.zone_admin_section = Level::parse(v),
                "command" => {
                    if let Some((c, l)) = v.split_once(':') {
                        p.commands.push((c.trim().to_lowercase(), Level::parse(l)));
                    }
                }
                _ => {}
            }
        }
        p
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn launcher_may_everything() {
        let p = Permissions::launcher("Damage");
        assert!(p.may("Damage", true, "add"));
        assert!(p.may("anyone", true, "load"));
        assert!(
            p.may("damage", false, "add"),
            "admins by name, any letter case"
        );
        assert!(p.may_see_zone_admin("Damage", false));
    }

    #[test]
    fn non_admin_may_nothing_by_default() {
        let p = Permissions::launcher("Damage");
        assert!(!p.may("Bob", false, "list"));
        assert!(!p.may("Bob", false, "add"));
        assert!(!p.may_see_zone_admin("Bob", false));
    }

    #[test]
    fn opening_one_command_to_everyone() {
        let p = Permissions::from_text("Admin=Damage\nCommand=list:everyone\n");
        assert!(p.may("Bob", false, "list"));
        assert!(!p.may("Bob", false, "add"));
    }

    #[test]
    fn named_lists_any_case() {
        let p = Permissions::from_text("Admin=Damage\nCommand=add:Bob,Sue\nSection=Sue\n");
        assert!(p.may("bob", false, "add"));
        assert!(p.may("SUE", false, "add"));
        assert!(!p.may("Tim", false, "add"));
        assert!(p.may_see_zone_admin("sue", false));
        assert!(!p.may_see_zone_admin("bob", false));
    }

    #[test]
    fn text_round_trip() {
        let p = Permissions::from_text("Admin=Damage\nAdmin=Pal\nSection=everyone\nCommand=list:everyone\nCommand=add:Bob,Sue\n");
        assert_eq!(Permissions::from_text(&p.to_text()), p);
        assert_eq!(p.admins, ["Damage", "Pal"]);
    }
}
