//! Find Solidity files to analyze
use std::{
    num::NonZero,
    path::{Path, PathBuf},
    sync::{Arc, mpsc},
    thread::available_parallelism,
};

use ignore::{WalkBuilder, WalkState, types::TypesBuilder};

use crate::{
    error::{ErrorKind, Result},
    prelude::OrPanic as _,
};

/// Find paths to Solidity files in the provided parent paths, in parallel.
///
/// An optional list of excluded paths (files or folders) can be provided too.
/// `.ignore`, `.gitignore` and `.nsignore` files are honored when filtering the files.
/// Global git ignore configurations as well as parent folder gitignores are not taken into account.
/// Hidden files are included.
/// Returned paths are canonicalized, sorted and without duplicates.
pub fn find_sol_files<T: AsRef<Path>>(
    paths: &[T],
    exclude: &[T],
    threads: usize,
) -> Result<Vec<PathBuf>> {
    // canonicalize exclude paths
    let exclude = exclude
        .iter()
        .map(|p| {
            dunce::canonicalize(p.as_ref()).map_err(|err| {
                ErrorKind::IOError {
                    path: p.as_ref().to_path_buf(),
                    err,
                }
                .into()
            })
        })
        .collect::<Result<Vec<_>>>()?;
    let exclude = Arc::new(exclude.iter().map(PathBuf::as_path).collect::<Vec<_>>());

    // types filter to only consider Solidity files
    let types = TypesBuilder::new()
        .add_defaults()
        .select("solidity")
        .build()
        .or_panic("types builder should build");

    // build the walker
    let mut walker: Option<WalkBuilder> = None;
    for path in paths {
        let path = dunce::canonicalize(path.as_ref()).map_err(|err| ErrorKind::IOError {
            path: path.as_ref().to_path_buf(),
            err,
        })?;
        if path.is_file()
            && let Some(ext) = path.extension()
            && ext != "sol"
        {
            // if users submit paths to non-solidity files, we ignore them
            continue;
        }
        if let Some(ref mut w) = walker {
            w.add(path);
        } else {
            walker = Some(WalkBuilder::new(path));
        }
    }
    let Some(mut walker) = walker else {
        // no path was provided
        return Ok(Vec::new());
    };
    walker
        .hidden(false)
        .git_global(false)
        .git_exclude(false)
        .add_custom_ignore_filename(".nsignore")
        .types(types);

    let threads = if threads == 0 {
        // similar to ripgrep, limit to 12 because there are diminishing returns above
        available_parallelism().map_or(1, NonZero::get).min(12)
    } else {
        threads
    };
    // we use the parallel version even for 1 thread, to allow short-circuiting some branches present
    // in the exclude list, which the non-parallel one does not support
    let walker = walker.threads(threads).build_parallel();
    let (tx, rx) = mpsc::channel::<PathBuf>();
    walker.run(|| {
        let tx = tx.clone();
        let exclude = Arc::clone(&exclude);
        // function executed for each DirEntry
        Box::new(move |result| {
            let Ok(entry) = result else {
                return WalkState::Continue;
            };
            let path = entry.path();
            // skip path if excluded (don't descend into directories and skip files)
            if exclude.contains(&path) {
                return WalkState::Skip;
            }
            // descend into other directories
            if path.is_dir() {
                return WalkState::Continue;
            }
            // we found a suitable file
            tx.send(path.to_path_buf()).ok();
            WalkState::Continue
        })
    });

    drop(tx);
    // this cannot happen before tx is dropped safely
    let mut files = Vec::new();
    while let Ok(path) = rx.recv() {
        files.push(path);
    }
    files.sort_unstable();
    files.dedup();
    Ok(files)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use temp_dir::TempDir;

    use super::*;

    #[test]
    fn test_dir_with_dot() {
        let d = TempDir::new().unwrap();
        let dir = d.path().join("v0.8");
        fs::create_dir(&dir).unwrap();
        fs::write(dir.join("Foo.sol"), "").unwrap();
        fs::write(d.path().join("foo.txt"), "").unwrap();
        let files = find_sol_files(&[dir.clone(), d.path().join("foo.txt")], &[], 1).unwrap();
        assert_eq!(
            files,
            vec![dunce::canonicalize(dir.join("Foo.sol")).unwrap()]
        );
    }

    #[test]
    fn test_overlap() {
        let d = TempDir::new().unwrap();
        let file = d.path().join("Foo.sol");
        fs::write(&file, "").unwrap();
        let files = find_sol_files(&[d.path().to_path_buf(), file.clone()], &[], 1).unwrap();
        assert_eq!(files, vec![dunce::canonicalize(file).unwrap()]);
    }
}
