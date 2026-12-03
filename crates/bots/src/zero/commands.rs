//! Translated from zero's `zero/commands/CommandSystem.cpp/.h`
//! (plushmonkey, MIT licence; see THIRD_PARTY_NOTICES.md): the chat
//! commands a zero bot answers. A line starting with `!` or `.`, several
//! commands split by `;`, each allowed on some chat types and from some
//! security level up.
//!
//! zero's levels come from its config's `[Operators]`; here Zone Admin
//! (and whoever launched the game) has level 10, as a zero bot's owner,
//! and everyone else level 0 (`*default*`). Left out: `!go` (moving to
//! another arena: there is one arena per game here). `!quit` sends the bot
//! out of the arena; `!reload` has no config file to read.

/// The chat a command came on (zero's `ChatType` numbers).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChatType {
    Arena = 0,
    PublicMacro = 1,
    Public = 2,
    Team = 3,
    OtherTeam = 4,
    Private = 5,
    RemotePrivate = 7,
    Chat = 9,
}

const ACCESS_PRIVATE: u32 = 1 << ChatType::Private as u32;
const ACCESS_REMOTE_PRIVATE: u32 = 1 << ChatType::RemotePrivate as u32;
/// `CommandAccess_Standard`.
const ACCESS_STANDARD: u32 = (1 << ChatType::Public as u32)
    | (1 << ChatType::PublicMacro as u32)
    | (1 << ChatType::Team as u32)
    | (1 << ChatType::OtherTeam as u32)
    | ACCESS_PRIVATE
    | ACCESS_REMOTE_PRIVATE;

/// zero's `*default*` and `*arena*` security levels.
pub const DEFAULT_SECURITY_LEVEL: i32 = 0;
pub const ARENA_SECURITY_LEVEL: i32 = 5;
/// The level Zone Admin gets (a zero bot owner's).
pub const OPERATOR_LEVEL: i32 = 10;

/// A command zero knows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Help,
    Commands,
    SetShip,
    SetFreq,
    Info,
    Say,
    Behavior,
    Behaviors,
    Quit,
    Reload,
    Lock,
}

impl Command {
    pub const ALL: [Command; 11] = [
        Command::Help,
        Command::Commands,
        Command::SetShip,
        Command::SetFreq,
        Command::Info,
        Command::Say,
        Command::Behavior,
        Command::Behaviors,
        Command::Quit,
        Command::Reload,
        Command::Lock,
    ];

    /// `GetAliases` (lowercase).
    pub fn aliases(self) -> &'static [&'static str] {
        match self {
            Command::Help => &["help", "h"],
            Command::Commands => &["commands", "c"],
            Command::SetShip => &["setship", "ss"],
            Command::SetFreq => &["setfreq", "sf"],
            Command::Info => &["info", "i"],
            Command::Say => &["say"],
            Command::Behavior => &["behavior", "b"],
            Command::Behaviors => &["behaviors"],
            Command::Quit => &["quit"],
            Command::Reload => &["reload"],
            Command::Lock => &["lock"],
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Command::Help => "Helps",
            Command::Commands => "Shows available commands",
            Command::SetShip => "Sets the ship",
            Command::SetFreq => "Sets the frequency.",
            Command::Info => "Displays current state of bot.",
            Command::Say => "Repeats a message publicly",
            Command::Behavior => "Sets the active behavior.",
            Command::Behaviors => "Lists all possible behaviors.",
            Command::Quit => "Shuts the bot down completely.",
            Command::Reload => "Reloads the config file.",
            Command::Lock => "Toggles command locking. !lock, !lock true, !lock false",
        }
    }

    /// `GetAccess`.
    pub fn access(self) -> u32 {
        match self {
            Command::Help | Command::Behaviors => ACCESS_PRIVATE | ACCESS_REMOTE_PRIVATE,
            Command::Commands | Command::Lock => ACCESS_PRIVATE,
            _ => ACCESS_STANDARD,
        }
    }

    /// `SetDefaultSecurityLevels`.
    pub fn security_level(self) -> i32 {
        match self {
            Command::Behaviors | Command::Info | Command::Help | Command::Commands => 0,
            Command::Behavior | Command::SetShip | Command::SetFreq => 1,
            Command::Say | Command::Quit | Command::Reload | Command::Lock => 10,
        }
    }

    /// `GetFlags`: every command is lockable.
    pub fn lockable(self) -> bool {
        true
    }

    pub fn find(trigger: &str) -> Option<Command> {
        Command::ALL
            .into_iter()
            .find(|c| c.aliases().contains(&trigger))
    }
}

/// One command to run: what, with which argument.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Parsed {
    pub command: Command,
    pub arg: String,
}

/// `Tokenize`: split on `delim`, skipping empty pieces.
pub fn tokenize(message: &str, delim: char) -> Vec<&str> {
    message.split(delim).filter(|t| !t.is_empty()).collect()
}

/// `CommandSystem::OnChatPacket`'s parsing and access checks: the commands
/// in `msg` that `level` may run on `chat`, given whether the bot is
/// locked. Empty unless the line starts with `!` or `.`.
pub fn parse(msg: &str, chat: ChatType, level: i32, locked: bool) -> Vec<Parsed> {
    let mut out = Vec::new();
    let Some(rest) = msg.strip_prefix('!').or_else(|| msg.strip_prefix('.')) else {
        return out;
    };
    for current in tokenize(rest, ';') {
        let (trigger, arg) = match current.find(' ') {
            Some(i) => (&current[..i], &current[i + 1..]),
            None => (current, ""),
        };
        let Some(command) = Command::find(&trigger.to_lowercase()) else {
            continue;
        };
        if (1u32 << chat as u32) & command.access() == 0 {
            continue;
        }
        let level = if chat == ChatType::Arena {
            ARENA_SECURITY_LEVEL
        } else {
            level
        };
        if level < command.security_level() {
            continue;
        }
        if command.lockable() && locked && level <= DEFAULT_SECURITY_LEVEL {
            continue;
        }
        out.push(Parsed {
            command,
            arg: arg.to_string(),
        });
    }
    out
}

/// `CommandsCommand`: one line per command `level` may use, sorted.
pub fn commands_list(level: i32) -> Vec<String> {
    let mut triggers: Vec<(String, Command)> = Command::ALL
        .into_iter()
        .filter(|c| level >= c.security_level())
        .map(|c| {
            let t = c
                .aliases()
                .iter()
                .map(|a| format!("-- !{a}"))
                .collect::<Vec<_>>()
                .join("/");
            (t, c)
        })
        .collect();
    triggers.sort_by(|a, b| a.0.cmp(&b.0));
    triggers
        .into_iter()
        .map(|(t, c)| format!("{t} - {} [{}]", c.description(), c.security_level()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_like_zero() {
        // zero strips one '!' from the line, then splits on ';'.
        let p = parse("!b solo;sf 1", ChatType::Private, OPERATOR_LEVEL, false);
        assert_eq!(p.len(), 2);
        assert_eq!(
            parse("!b solo;!sf 1", ChatType::Private, 10, false).len(),
            1
        );
        assert_eq!(p[0].command, Command::Behavior);
        assert_eq!(p[0].arg, "solo");
        assert_eq!(p[1].command, Command::SetFreq);
        assert_eq!(p[1].arg, "1");
        // '.' works too; letter case of the trigger doesn't matter.
        assert_eq!(
            parse(".BEHAVIOR basing", ChatType::Private, 10, false).len(),
            1
        );
        // Not a command line.
        assert!(parse("behavior solo", ChatType::Private, 10, false).is_empty());
    }

    #[test]
    fn levels_and_access() {
        // A player (level 0) may list but not set behaviours.
        assert!(parse("!behavior solo", ChatType::Private, 0, false).is_empty());
        assert_eq!(parse("!behaviors", ChatType::Private, 0, false).len(), 1);
        // !behaviors only answers private messages.
        assert!(parse("!behaviors", ChatType::Public, 10, false).is_empty());
        // !behavior works in public chat for an operator.
        assert_eq!(
            parse("!behavior solo", ChatType::Public, 10, false).len(),
            1
        );
        // Locked: only operators.
        assert!(parse("!info", ChatType::Private, 0, true).is_empty());
        assert_eq!(parse("!info", ChatType::Private, 10, true).len(), 1);
    }

    #[test]
    fn commands_list_is_sorted_with_levels() {
        let l = commands_list(0);
        assert!(l.contains(&"-- !behaviors - Lists all possible behaviors. [0]".to_string()));
        assert!(!l.iter().any(|x| x.contains("!say")));
        let mut sorted = l.clone();
        sorted.sort();
        assert_eq!(l, sorted);
        assert!(commands_list(10)
            .iter()
            .any(|x| x.starts_with("-- !behavior/-- !b - ")));
    }
}
