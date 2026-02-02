use crate::commands::{FunctionalCommand, Var};

#[derive(Debug)]
pub enum EnvActionType {
    Load,
    LoadFromFile,
    Inject,
    Drop,
}

impl std::str::FromStr for EnvActionType {
    type Err = Box<dyn std::error::Error + Send + Sync + 'static>;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "load" => Ok(EnvActionType::Load),
            "load_from_file" => Ok(EnvActionType::LoadFromFile),
            "inject" => Ok(EnvActionType::Inject),
            "drop" => Ok(EnvActionType::Drop),
            _ => Err("env type name must be `load` or `drop`")?,
        }
    }
}

#[derive(knus::Decode, Debug)]
pub struct Env {
    #[knus(arguments)]
    vars: Vec<String>,
    #[knus(type_name)]
    action: EnvActionType,
}

impl FunctionalCommand for Env {
    fn run(
        &self,
        source: &std::path::PathBuf,
        target: &std::path::PathBuf,
        vars: &mut Vec<Var>,
    ) -> miette::Result<()> {
        todo!()
    }
}
