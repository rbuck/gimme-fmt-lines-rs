use std::{
    env, fs,
    path::{Path, PathBuf},
    process::ExitCode,
};

fn collect(path: &Path, files: &mut Vec<PathBuf>) -> std::io::Result<()> {
    let metadata = fs::symlink_metadata(path)?;
    if metadata.is_symlink() {
        return Ok(());
    }
    if metadata.is_dir() {
        for entry in fs::read_dir(path)? {
            let entry = entry?;
            let name = entry.file_name();
            if name == "target" || name.to_string_lossy().starts_with('.') {
                continue;
            }
            collect(&entry.path(), files)?;
        }
    } else if metadata.is_file() && path.extension().is_some_and(|ext| ext == "rs") {
        files.push(path.canonicalize()?);
    }
    Ok(())
}

fn run() -> Result<bool, Box<dyn std::error::Error>> {
    let mut check = false;
    let mut paths = Vec::new();
    let mut options = true;

    for arg in env::args_os().skip(1) {
        if options && arg == "--" {
            options = false;
        } else if options && arg == "--check" {
            check = true;
        } else if options && (arg == "--help" || arg == "-h") {
            println!(
                "Usage: gimmelines [--check] [PATH ...]\n       gimmelines --version | -V\nDefaults to the current directory."
            );
            return Ok(false);
        } else if options && (arg == "--version" || arg == "-V") {
            println!("gimmelines {}", env!("CARGO_PKG_VERSION"));
            return Ok(false);
        } else if options && arg.to_string_lossy().starts_with('-') {
            return Err(format!("Unknown option: {}", arg.to_string_lossy()).into());
        } else {
            paths.push(PathBuf::from(arg));
        }
    }

    if paths.is_empty() {
        paths.push(PathBuf::from("."));
    }

    let mut files = Vec::new();
    for path in paths {
        collect(&path, &mut files)?;
    }
    files.sort();
    files.dedup();

    let mut changed = false;

    // Validate every file before writing any changes.
    let mut updates = Vec::new();
    for path in files {
        let source = fs::read_to_string(&path)?;
        let output =
            gimmelines::format(&source).map_err(|err| format!("{}: {err}", path.display()))?;
        if output != source {
            updates.push((path, output));
        }
    }
    for (path, output) in updates {
        changed = true;
        if !check {
            fs::write(&path, output)?;
        }
        println!(
            "{}: {}",
            if check {
                "Needs formatting"
            } else {
                "Formatted"
            },
            path.display()
        );
    }
    Ok(check && changed)
}

fn main() -> ExitCode {
    match run() {
        Ok(false) => ExitCode::SUCCESS,
        Ok(true) => ExitCode::from(1),
        Err(err) => {
            eprintln!("gimmelines: {err}");
            ExitCode::from(2)
        }
    }
}
