//! Downloads a release of the Peppol BIS Billing rules into `spec/`.
//!
//! Every release is a tag in the public repository
//! `OpenPEPPOL/peppol-bis-invoice-3`. The task downloads the source archive
//! of that tag and keeps the parts this workspace uses: the Schematron rules,
//! the unit tests and examples that come with them, and the code lists.
//!
//! Downloading and unpacking are left to `curl` and `tar`, which ship with
//! macOS, Linux and Windows. That keeps an HTTP client and its dependency
//! tree out of a tool that runs twice a year.

use std::path::{Path, PathBuf};
use std::process::Command;

type FetchResult<T> = Result<T, Box<dyn std::error::Error>>;

const REPOSITORY: &str = "https://github.com/OpenPEPPOL/peppol-bis-invoice-3";

/// The folders of the upstream repository that are kept, relative to its root.
const KEPT_FOLDERS: &[&str] = &["rules/sch", "rules/examples", "structure/codelist"];
/// Folders directly below `rules/` with this prefix hold the unit tests.
const UNIT_TEST_PREFIX: &str = "unit-UBL-";

/// Downloads release `version` into `spec_dir/<version>`.
///
/// Fails when that folder exists: files from upstream are never overwritten,
/// so a release that is already present has to be removed by hand first.
pub fn fetch_peppol(version: &str, spec_dir: &Path) -> FetchResult<PathBuf> {
    if !is_version(version) {
        return Err(format!("`{version}` is not a version such as 3.0.22").into());
    }
    let target = spec_dir.join(version);
    if target.exists() {
        return Err(format!("{} already exists", target.display()).into());
    }

    let work_dir =
        std::env::temp_dir().join(format!("xtask-peppol-{version}-{}", std::process::id()));
    std::fs::create_dir_all(&work_dir)?;
    let result =
        download(version, &work_dir).and_then(|source| copy_kept_folders(&source, &target));
    // The download is only needed during this call, whether it succeeded or not.
    let _ = std::fs::remove_dir_all(&work_dir);

    result.map(|()| target)
}

/// A version is digits separated by dots. Checking that also keeps the value
/// safe to use in a path and a URL.
fn is_version(version: &str) -> bool {
    !version.is_empty()
        && version.split('.').all(|part| {
            !part.is_empty() && part.chars().all(|character| character.is_ascii_digit())
        })
}

/// The tag names a version can have. Upstream tagged 3.0.19 and 3.0.20 with a
/// leading `v` and every other release without.
fn tag_candidates(version: &str) -> [String; 2] {
    [version.to_owned(), format!("v{version}")]
}

/// Downloads and unpacks the tag of `version`, and returns the folder that
/// holds the content of the repository.
fn download(version: &str, work_dir: &Path) -> FetchResult<PathBuf> {
    let archive = work_dir.join("source.tar.gz");
    let downloaded = tag_candidates(version).iter().any(|tag| {
        let url = format!("{REPOSITORY}/archive/refs/tags/{tag}.tar.gz");
        // Silent on purpose: the first candidate is expected to fail for the
        // releases that carry the prefix, and the caller reports a miss.
        run(Command::new("curl")
            .args(["--fail", "--silent", "--location", "--output"])
            .arg(&archive)
            .arg(url))
        .is_ok()
    });
    if !downloaded {
        return Err(format!("no tag for version {version} in {REPOSITORY}").into());
    }

    let source = work_dir.join("source");
    std::fs::create_dir_all(&source)?;
    // The archive wraps everything in one folder named after the tag.
    run(Command::new("tar")
        .arg("-xzf")
        .arg(&archive)
        .arg("-C")
        .arg(&source)
        .arg("--strip-components=1"))?;
    Ok(source)
}

fn run(command: &mut Command) -> FetchResult<()> {
    let program = command.get_program().to_string_lossy().into_owned();
    let status = command
        .status()
        .map_err(|error| format!("`{program}` could not be started: {error}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("`{program}` failed with {status}").into())
    }
}

/// Name of the link that points at the release everything is built from.
const LATEST: &str = "latest";

/// Points `spec_dir/latest` at `version` when that release is newer than the
/// one the link points at now. Returns whether the link was moved.
///
/// An older release is downloaded to compare against, not to switch to, so
/// it leaves the link alone.
pub fn promote_if_newer(version: &str, spec_dir: &Path) -> FetchResult<bool> {
    let link = spec_dir.join(LATEST);
    let current = std::fs::read_link(&link).ok();
    let is_newer = current
        .as_deref()
        .and_then(Path::to_str)
        .is_none_or(|current| version_key(version) > version_key(current));
    if !is_newer {
        return Ok(false);
    }

    if current.is_some() {
        std::fs::remove_file(&link)?;
    }
    link_to(version, &link)?;
    Ok(true)
}

/// The numeric parts of a version, which compare the way versions do:
/// 3.0.9 is older than 3.0.22, unlike in a comparison of the text.
fn version_key(version: &str) -> Vec<u32> {
    version
        .split('.')
        .filter_map(|part| part.parse().ok())
        .collect()
}

#[cfg(unix)]
fn link_to(version: &str, link: &Path) -> FetchResult<()> {
    // A relative target keeps the link valid wherever the repository is cloned.
    std::os::unix::fs::symlink(version, link)?;
    Ok(())
}

#[cfg(not(unix))]
fn link_to(version: &str, link: &Path) -> FetchResult<()> {
    // Creating a symbolic link on Windows needs developer mode or elevated
    // rights, so the step is left to the person running the task.
    Err(format!("point {} at `{version}` by hand", link.display()).into())
}

fn copy_kept_folders(source: &Path, target: &Path) -> FetchResult<()> {
    let mut folders: Vec<PathBuf> = KEPT_FOLDERS.iter().map(PathBuf::from).collect();
    for entry in std::fs::read_dir(source.join("rules"))? {
        let name = entry?.file_name();
        if name.to_string_lossy().starts_with(UNIT_TEST_PREFIX) {
            folders.push(Path::new("rules").join(name));
        }
    }

    for folder in folders {
        let from = source.join(&folder);
        // Older releases lack some folders, such as the examples.
        if from.is_dir() {
            copy_dir(&from, &target.join(&folder))?;
        }
    }
    Ok(())
}

fn copy_dir(from: &Path, to: &Path) -> FetchResult<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let destination = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_dir(&entry.path(), &destination)?;
        } else {
            std::fs::copy(entry.path(), destination)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_version_accepts_dotted_numbers() {
        assert!(is_version("3.0.22"));
    }

    #[test]
    fn is_version_rejects_a_tag_prefix() {
        assert!(!is_version("v3.0.20"));
    }

    #[test]
    fn is_version_rejects_a_path() {
        assert!(!is_version("../3.0.22"));
    }

    #[test]
    fn is_version_rejects_an_empty_part() {
        assert!(!is_version("3..22"));
    }

    #[test]
    fn tag_candidates_try_the_plain_version_first() {
        assert_eq!(
            tag_candidates("3.0.20"),
            ["3.0.20".to_owned(), "v3.0.20".to_owned()]
        );
    }

    #[test]
    fn version_key_orders_versions_numerically() {
        assert!(version_key("3.0.22") > version_key("3.0.9"));
    }

    #[test]
    fn fetch_peppol_returns_error_when_the_version_is_malformed() {
        let error = fetch_peppol("latest", Path::new("unused")).unwrap_err();

        assert_eq!(
            error.to_string(),
            "`latest` is not a version such as 3.0.22"
        );
    }
}
