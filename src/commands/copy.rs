#![allow(dead_code)]
use std::{fs, path::PathBuf};

use miette::IntoDiagnostic;

use crate::commands::{FunctionalCommand, Var};

#[derive(knus::Decode, Debug)]
pub struct If {
    #[knus(property)]
    var: String,
    #[knus(property)]
    is: Option<String>,
    #[knus(property)]
    include: Option<String>,
    #[knus(property)]
    exclude: Option<String>,
}

#[derive(knus::Decode, Debug)]
pub struct Ignore {
    #[knus(arguments)]
    files: Vec<String>,
}

#[derive(knus::Decode, Debug)]
pub struct Format {
    #[knus(arguments)]
    files: Vec<String>,
}

#[derive(knus::Decode, Debug)]
pub struct Copy {
    #[knus(argument)]
    from: String,
    #[knus(argument)]
    to: String,
    #[knus(children(name = "format"))]
    formats: Vec<Format>,
    #[knus(children(name = "if"))]
    conditions: Vec<If>,
    #[knus(children(name = "ignore"))]
    ignore: Vec<Ignore>,
}

impl FunctionalCommand for Copy {
    fn run(&self, source: &PathBuf, target: &PathBuf, vars: &mut Vec<Var>) -> miette::Result<()> {
        for format in &self.formats {
            format.run(source, target, vars)?
        }

        for condition in &self.conditions {
            condition.run(source, target, vars)?
        }

        fs::copy(source.join(&self.from), target.join(&self.to))
            .map(|_| ())
            .into_diagnostic()
    }
}

impl FunctionalCommand for Format {
    fn run(&self, source: &PathBuf, target: &PathBuf, vars: &mut Vec<Var>) -> miette::Result<()> {
        todo!()
    }
}

impl FunctionalCommand for If {
    fn run(&self, source: &PathBuf, target: &PathBuf, vars: &mut Vec<Var>) -> miette::Result<()> {
        todo!()
    }
}
