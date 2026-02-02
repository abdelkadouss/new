#![allow(dead_code)]
use std::path::PathBuf;

use miette::IntoDiagnostic;

use crate::commands::{FunctionalCommand, Var};

#[derive(knus::Decode, Debug)]
pub struct Rm {
    #[knus(arguments)]
    files: Vec<String>,
}

impl FunctionalCommand for Rm {
    fn run(&self, source: &PathBuf, target: &PathBuf, vars: &mut Vec<Var>) -> miette::Result<()> {
        todo!()
    }
}
