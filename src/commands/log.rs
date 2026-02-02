use std::time::{SystemTime, UNIX_EPOCH};

use crate::commands::{FunctionalCommand, Var, VarType};
use owo_colors::{AnsiColors, OwoColorize};

#[derive(knus::Decode, Debug)]
enum LogLevel {
    Error,
    Wron,
    Info,
    Hint,
}

impl std::str::FromStr for LogLevel {
    type Err = Box<dyn std::error::Error + Send + Sync + 'static>;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "error" => Ok(LogLevel::Error),
            "worn" => Ok(LogLevel::Wron),
            "info" => Ok(LogLevel::Info),
            "hint" => Ok(LogLevel::Hint),
            _ => Err("log type name must be `error`, `worn`, `info` or `hint`")?,
        }
    }
}

#[derive(knus::Decode, Debug)]
pub struct Log {
    #[knus(argument)]
    msg: String,
    #[knus(type_name)]
    level: LogLevel,
}

impl FunctionalCommand for Log {
    fn run(
        &self,
        _: &std::path::PathBuf,
        _: &std::path::PathBuf,
        vars: &mut Vec<Var>,
    ) -> miette::Result<()> {
        let (signs, prefix, color) = match self.level {
            LogLevel::Error => ('🚨', "ERROR", AnsiColors::Red),
            LogLevel::Wron => ('🚧', "WRON", AnsiColors::Yellow),
            LogLevel::Info => ('📎', "INFO", AnsiColors::Blue),
            LogLevel::Hint => ('💡', "HINT", AnsiColors::Cyan),
        };

        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos(); // FIXME: make this more readable

        let mut msg = self.msg.clone();
        vars.iter().for_each(|var| {
            let value = match &var.value {
                VarType::Str(str) => str.to_string(),
                VarType::Bool(bool) => bool.to_string(),
            };

            msg = msg.replace(var.name.as_str(), value.as_str())
        });

        println!(
            "{}",
            format!("{}|{}{}|: {}", timestamp, signs, prefix.to_uppercase(), msg).color(color)
        );

        Ok(())
    }
}
