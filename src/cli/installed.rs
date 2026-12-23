//! `relearn installed` — which controls of the pack a project's configuration
//! files switch on, and which are missing. Read-only: it runs no tool of the
//! project's and writes nothing.

use std::path::PathBuf;
use std::process::ExitCode;

use clap::Args;

use crate::fsio::{self, ControlReadError};
use crate::installed;
use crate::resolve::{Language, LanguageError, Outcome};

/// The arguments of `relearn installed`.
#[derive(Debug, Args)]
pub(super) struct InstalledArgs {
    /// The project directory whose configuration files are read.
    #[arg(long, default_value = ".")]
    project: PathBuf,
    /// The controls pack to compare it with.
    #[arg(long, default_value = "controls-pack")]
    pack: PathBuf,
    /// Report this folder of the pack only; repeatable. Without it, every
    /// folder whose language the project's files show, and every folder whose
    /// language cannot be told from files.
    #[arg(long = "language")]
    languages: Vec<String>,
}

/// Why `relearn installed` could not read.
#[derive(Debug, thiserror::Error)]
pub enum InstalledCliError {
    /// The pack or the project could not be read.
    #[error(transparent)]
    Read(#[from] ControlReadError),
    /// `--language` with a malformed name.
    #[error("--language: {0}")]
    Language(#[from] LanguageError),
    /// `--language` naming no folder of the pack. Refused rather than reported
    /// as nothing missing.
    #[error("--language `{language}`: the pack has no such folder (it has: {known})")]
    NoSuchLanguage {
        /// The name given.
        language: Language,
        /// The pack's folders.
        known: String,
    },
}

/// Run `relearn installed`: 0 every control on, 1 any missing or off, 2 none
/// missing and some only named, copied or on by default.
pub(super) fn run(args: &InstalledArgs) -> Result<ExitCode, InstalledCliError> {
    let pack = fsio::read_controls_pack(&args.pack)?;
    let wanted = installed::wanted(&pack);
    let shipped = fsio::read_project(&args.pack, &wanted)?;
    let project = fsio::read_project(&args.project, &wanted)?;
    let folders: Vec<&Language> = pack.languages().iter().map(|l| l.language()).collect();
    let mut asked = Vec::new();
    for name in &args.languages {
        let language = Language::parse(name.as_str())?;
        let Some(folder) = folders.iter().find(|f| ***f == language) else {
            let known = folders
                .iter()
                .map(|f| f.as_str())
                .collect::<Vec<_>>()
                .join(", ");
            return Err(InstalledCliError::NoSuchLanguage { language, known });
        };
        asked.push(*folder);
    }
    let languages = if asked.is_empty() {
        installed::used_by(&pack, &project)
    } else {
        asked
    };
    let findings = installed::findings(&pack, &shipped, &project, &languages);
    for finding in &findings {
        println!(
            "{:<8}  {}  {}  {}  {}",
            finding.presence().label(),
            finding.language(),
            finding.row().tag(),
            finding.row().control(),
            finding.presence()
        );
    }
    let left_out: Vec<&str> = folders
        .iter()
        .filter(|f| !languages.contains(f))
        .map(|f| f.as_str())
        .collect();
    if !left_out.is_empty() {
        println!("NOT READ: {}", left_out.join(", "));
    }
    let count = |label: &str| {
        findings
            .iter()
            .filter(|f| f.presence().label() == label)
            .count()
    };
    let summary = format!(
        "{} control(s): {} on, {} off, {} named, {} copied, {} by default, {} missing",
        findings.len(),
        count("ON"),
        count("OFF"),
        count("NAMED"),
        count("COPIED"),
        count("DEFAULT"),
        count("MISSING")
    );
    if findings.is_empty() {
        println!("UNCHECKED: no folder of the pack applies, so nothing was compared");
        return Ok(ExitCode::from(2));
    }
    Ok(match installed::outcome(&findings) {
        Outcome::Pass => {
            println!("PASS: {summary}");
            ExitCode::SUCCESS
        }
        Outcome::Disarmed => {
            println!("UNCHECKED: {summary}");
            ExitCode::from(2)
        }
        Outcome::Fail => {
            println!("MISSING: {summary}");
            ExitCode::FAILURE
        }
    })
}
