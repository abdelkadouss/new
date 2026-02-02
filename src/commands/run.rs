use crate::commands::{FunctionalCommand, Var};

#[derive(Debug)]
enum RunArgType {
    File,
    Shell,
}

impl std::str::FromStr for RunArgType {
    type Err = Box<dyn std::error::Error + Send + Sync + 'static>;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "file" => Ok(RunArgType::File),
            "shell" => Ok(RunArgType::Shell),
            _ => Err("run type name must be `shell` or `file`")?,
        }
    }
}

#[derive(knus::Decode, Debug)]
pub struct Run {
    #[knus(argument)]
    cmd: String,
    #[knus(type_name)]
    arg_type: Option<RunArgType>,
}

impl FunctionalCommand for Run {
    fn run(
        &self,
        source: &std::path::PathBuf,
        target: &std::path::PathBuf,
        vars: &mut Vec<Var>,
    ) -> miette::Result<()> {
        todo!()
    }
}
