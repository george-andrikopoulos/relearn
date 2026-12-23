//! `binding-lint [--core CRATE] [--no-python DIR] SRC...`: checks on PyO3 source that clippy has no lint for.
//! `--core` names a crate whose calls must run detached. `--no-python` is the folder of the core: its Cargo.toml
//! and source may not name pyo3.
//!
//! 0 nothing found / 1 findings / 2 could not check. One line each: `path:line: check: message`.
//! Silence one finding, with a reason, on its line or the line above: `// allow[check]: reason`.
#![forbid(unsafe_code)]

mod checks;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use checks::Problem;

fn sources(path: &Path, into: &mut Vec<PathBuf>) -> std::io::Result<()> {
    if path.is_dir() {
        for entry in std::fs::read_dir(path)? {
            sources(&entry?.path(), into)?;
        }
    } else if path.extension().is_some_and(|e| e == "rs") {
        into.push(path.to_owned());
    }
    Ok(())
}

fn run() -> Result<usize, Problem> {
    let (mut core, mut paths, mut python_free) = (Vec::new(), Vec::new(), Vec::new());
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--core" {
            core.push(args.next().ok_or(Problem::OptionWithoutValue)?);
        } else if arg == "--no-python" {
            python_free.push(PathBuf::from(args.next().ok_or(Problem::OptionWithoutValue)?));
        } else {
            sources(Path::new(&arg), &mut paths)
                .map_err(|source| Problem::Read { path: PathBuf::from(&arg), source })?;
        }
    }
    if paths.is_empty() {
        return Err(Problem::NothingToRead);
    }
    paths.sort();
    let files = paths.into_iter().map(checks::File::read).collect::<Result<Vec<_>, _>>()?;
    let found = checks::all(&files, &core);
    for f in &found {
        println!("{f}");
    }
    let mut count = found.len();
    for dir in python_free {
        let mut files = vec![dir.join("Cargo.toml")];
        sources(&dir.join("src"), &mut files).map_err(|source| Problem::Read { path: dir.clone(), source })?;
        for path in files {
            let text = std::fs::read_to_string(&path).map_err(|source| Problem::Read { path: path.clone(), source })?;
            let place = path.display().to_string().replace('\\', "/");
            for (n, _) in text.lines().enumerate().filter(|(_, l)| l.contains("pyo3")) {
                println!("{place}:{}: core-knows-python: the core is tested and used without an interpreter", n + 1);
                count += 1;
            }
        }
    }
    Ok(count)
}

fn main() -> ExitCode {
    match run() {
        Ok(0) => ExitCode::SUCCESS,
        Ok(_) => ExitCode::from(1),
        Err(problem) => {
            eprintln!("binding-lint: {problem}");
            ExitCode::from(2)
        }
    }
}
