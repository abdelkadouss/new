#![allow(dead_code)]
use std::{fs, path::PathBuf};

use miette::IntoDiagnostic;

use crate::commands::{FunctionalCommand, Var, VarType};

const DEFAULT_PLACE_HOSLDER: &str = "{{:?:}}";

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
        let ph_vec = DEFAULT_PLACE_HOSLDER.split('?').collect::<Vec<&str>>();
        let (ph_left_part, ph_right_part) = (ph_vec[0], ph_vec[1]);

        let vars_with_place_holder = vars
            .iter()
            .map(|var| {
                let value = match &var.value {
                    VarType::Str(str) => str.to_string(),
                    VarType::Bool(bool) => bool.to_string(),
                };

                (format!("{ph_left_part}{}{ph_right_part}", var.name), value)
            })
            .collect::<Vec<(String, String)>>();

        for file in &self.files {
            for (ph, val) in &vars_with_place_holder {
                let formated_file = fs::read_to_string(source.join(file))
                    .into_diagnostic()?
                    .replace(ph, val);

                fs::write(target.join(file), formated_file).into_diagnostic()?;
            }
        }

        Ok(())
    }
}

impl FunctionalCommand for If {
    fn run(&self, source: &PathBuf, target: &PathBuf, vars: &mut Vec<Var>) -> miette::Result<()> {
        todo!()
    }
}
