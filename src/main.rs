mod commands;
mod config;
mod utils;

use std::{
    env, fs,
    path::PathBuf,
    process::{self, Stdio},
};

use commands::Command;
use config::Config;
use miette::{Diagnostic, IntoDiagnostic, Result};
use thiserror::Error;

use crate::commands::FunctionalCommand;

const DEFAULT_TAMPLATE_DECLARATION_FILE_NAME: &str = "new.kdl";
const TMPS_BASE_DIR: &str = "/tmp/new";

#[derive(Debug)]
enum SourceType {
    RemoteRepo,
    Path,
    DeclatedTamplate,
}

#[derive(Error, Debug, Diagnostic)]
pub enum NewError {
    #[error("wrong usege {issue_desc}")]
    #[diagnostic(
        code(cli::use_error),
        help(
            "use: {cli_name} <source> <target>\nsource: [opts: repo, path, dir_name_from_tamp_dir]\ntarget: [opts: path, default: my-<source_name>]"
        ),
        url("https://github.com/abdelkadouss/new?tab=readme-ov-file#usege")
    )]
    WrongUsege {
        cli_name: String,
        issue_desc: &'static str,
    },

    #[error("the source is not a valid path or repo or a declared tamplate")]
    #[diagnostic(
        code(cli::use_error),
        help("make sure this given source are correct, if it a repo make sure it's exists")
    )]
    UnValudSource,

    #[error("faild to get the tamplate name from repo: {repo}")]
    #[diagnostic(code(internal::impl_error))]
    FaildToGetTamplateNameFromRepo { repo: String },

    #[error("faild clone the repo: {repo}")]
    #[diagnostic(code(git::clone_fiald))]
    GitFaildToCloneRepo { repo: String },

    #[error(
        "the tamplates config file {DEFAULT_TAMPLATE_DECLARATION_FILE_NAME} not exists in source!"
    )]
    #[diagnostic(
        code(user::no_config),
        help(
            "the source that u pass should contain {DEFAULT_TAMPLATE_DECLARATION_FILE_NAME} that describe how to make the tamplate"
        ),
        url("https://github.com/abdelkadouss/new?tab=readme-ov-file#usege")
    )]
    TamplatesConfigFileNotExists,

    #[error("the target `{target}` dir is alrady exists")]
    #[diagnostic(
        code(user::no_config),
        help("specify the target name as the secand arge")
    )]
    TargetFileAlradyExists { target: PathBuf },
}

fn main() -> Result<(), miette::Report> {
    let config = Config::new();

    // haundle the cli args
    let mut args = env::args();
    let cli_name = args.next().unwrap();

    match args.len() {
        2 | 1 => {}
        0 => Err(NewError::WrongUsege {
            cli_name,
            issue_desc: "u must specify the source",
        })?,
        _ => Err(NewError::WrongUsege {
            cli_name,
            issue_desc: "",
        })?,
    }

    let source = &args.next().unwrap();

    let cource_tamplates_path = PathBuf::from(&config.tamplates_dir).join(source);
    let source_type: SourceType =
        if cource_tamplates_path.exists() && cource_tamplates_path.is_dir() {
            SourceType::DeclatedTamplate
        } else if PathBuf::from(source).exists()
            && PathBuf::from(source).is_dir()
            && PathBuf::from(source)
                .join(DEFAULT_TAMPLATE_DECLARATION_FILE_NAME)
                .exists()
            && PathBuf::from(source)
                .join(DEFAULT_TAMPLATE_DECLARATION_FILE_NAME)
                .is_file()
        // TEST: make sure this work with symlinks insha'Allah
        {
            SourceType::Path
        } else if process::Command::new("git")
            .arg("ls-remote")
            .arg("--quiet")
            .arg(source)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|exit_status| exit_status.success())
        {
            SourceType::RemoteRepo
        } else {
            Err(NewError::UnValudSource)?
        };

    let source_name = match source_type {
        SourceType::RemoteRepo => helpers::get_source_name_from_repo(source.clone())?,
        _ => cource_tamplates_path
            .file_name()
            .unwrap()
            .to_str()
            .unwrap()
            .to_string(),
    };

    let source_path = match source_type {
        SourceType::RemoteRepo => {
            let tmp_dir = helpers::mktmp_dir();

            fs::create_dir_all(&tmp_dir).into_diagnostic()?;

            let _ = process::Command::new("git")
                .arg("clone")
                .arg("--recurse-submodules")
                .arg(source)
                .arg(&tmp_dir)
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .map_err(|_| NewError::GitFaildToCloneRepo {
                    repo: source.clone(),
                })
                .into_diagnostic()?
                .wait();

            tmp_dir
        }
        SourceType::DeclatedTamplate => {
            let mut tamplates_dir = config.tamplates_dir;

            utils::path::expand(&mut tamplates_dir);

            let tamplates_dir = PathBuf::from(tamplates_dir);

            tamplates_dir.join(&source_name)
        }
        SourceType::Path => PathBuf::from(source),
    };

    let config_file = PathBuf::from(&source_path).join(DEFAULT_TAMPLATE_DECLARATION_FILE_NAME);

    if !config_file.exists() {
        Err(NewError::TamplatesConfigFileNotExists)?
    }

    let cwd = env::current_dir().into_diagnostic()?;
    let target = cwd.join(args.next().unwrap_or(format!("my-{source_name}")));

    #[cfg(debug_assertions)]
    let _ = fs::remove_dir_all(&target);

    if target.exists() {
        Err(NewError::TargetFileAlradyExists {
            target: target.clone(),
        })?
    }

    fs::create_dir_all(&target).into_diagnostic()?;

    let commands = knus::parse::<Vec<Command>>(
        &config_file.to_string_lossy(),
        fs::read_to_string(&config_file).unwrap().as_str(),
        // FIXME: change unwrap
    );

    for command in commands?.iter() {
        println!("command: {:#?}", command);
        command.run(&source_path, &target, &mut vec![])?
    }

    Ok(())
}

mod helpers {
    use super::NewError;
    use miette::Result;

    use super::{TMPS_BASE_DIR, utils};

    use std::{
        path::PathBuf,
        time::{SystemTime, UNIX_EPOCH},
    };

    pub fn get_source_name_from_repo(mut repo: String) -> Result<String> {
        if repo.ends_with(".git") {
            repo = repo.split('.').take(2).last().unwrap().to_string();
        };

        if let Some(name) = repo.split('/').next_back() {
            Ok(name.to_string())
        } else {
            Err(NewError::FaildToGetTamplateNameFromRepo { repo: repo.clone() })?
        }
    }

    pub fn mktmp_dir() -> PathBuf {
        loop {
            let timestamp = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos();

            let mut tmp_base_dir = TMPS_BASE_DIR.to_string();
            utils::path::expand(&mut tmp_base_dir);

            let tmp_dir = PathBuf::from(tmp_base_dir).join(format!("{timestamp}"));

            if !tmp_dir.exists() {
                break tmp_dir;
            }
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn get_source_name_from_repo() {
        let repo: String = "protocol://host.something/owner/repo".to_string();
        let expected = "repo".to_string();
        assert_eq!(helpers::get_source_name_from_repo(repo).unwrap(), expected);

        let repo: String = "protocol://host.something/owner/repo.git".to_string();
        assert_eq!(helpers::get_source_name_from_repo(repo).unwrap(), expected);
    }
}
