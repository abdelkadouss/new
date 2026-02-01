#![allow(dead_code)]
use crate::commands::FunctionalCommand;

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
    type_name: LogLevel,
}

impl FunctionalCommand for Log {
    fn run(&self, source: &std::path::PathBuf, target: &std::path::PathBuf) -> miette::Result<()> {
        todo!()
    }
}
