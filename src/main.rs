mod config;
mod utils;

use config::Config;

fn main() -> miette::Result<()> {
    let config = Config::new();
    todo!();

    Ok(())
}
