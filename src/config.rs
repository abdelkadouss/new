use std::env;

use crate::utils::path;

const DEFAULT_TAMPLATES_DIR_ENV_VAR_NAME: &str = "NEW_TAMPLATES_DIR";
const DEFAULT_TAMPLATES_DIR: &str = "~/.config/new";

#[derive(Debug)]
pub struct Config {
    pub tamplates_dir: String,
}

impl Config {
    pub fn new() -> Self {
        let mut default_tamplates_dir = DEFAULT_TAMPLATES_DIR.to_string();
        path::expand(&mut default_tamplates_dir);

        Config {
            tamplates_dir: env::var(DEFAULT_TAMPLATES_DIR_ENV_VAR_NAME)
                .unwrap_or(default_tamplates_dir),
        }
    }
}
