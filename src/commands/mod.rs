mod copy;
mod env;
mod input;
mod log;
mod rm;
mod run;

use std::path::PathBuf;

use copy::Copy;
use env::Env;
use input::Input;
use log::Log;
use miette::Result;
use rm::Rm;
use run::Run;

#[derive(knus::Decode, Debug)]
pub enum Command {
    Copy(Copy),
    Log(Log),
    Env(Env),
    Run(Run),
    Input(Input),
    Rm(Rm),
}

pub trait FunctionalCommand {
    fn run(&self, source: &PathBuf, target: &PathBuf) -> Result<()>;
}

impl FunctionalCommand for Command {
    fn run(&self, source: &PathBuf, target: &PathBuf) -> Result<()> {
        match self {
            Command::Env(it) => it.run(source, target),
            Command::Copy(it) => it.run(source, target),
            Command::Log(it) => it.run(source, target),
            Command::Run(it) => it.run(source, target),
            Command::Input(it) => it.run(source, target),
            Command::Rm(it) => it.run(source, target),
        }
    }
}
