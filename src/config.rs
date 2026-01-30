use crate::utils::path;
// use miette::IntoDiagnostic;

#[derive(knus::Decode, Debug)]
pub struct Config {
    #[knus(child, unwrap(argument))]
    pub tamplates_dir: String,
}

impl Config {
    pub fn new() -> miette::Result<Self, miette::Report> {
        let tamplates_dir = &mut default::CONFIG_FILE_PATH.to_string();

        path::expand(tamplates_dir);

        Ok(Config {
            tamplates_dir: tamplates_dir.to_owned(),
        })
    }
}

mod default {
    pub const CONFIG_FILE_PATH: &str = "~/.config/new/config.kdl";
}
