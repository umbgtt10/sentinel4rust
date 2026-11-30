// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

//! Telling a dependency that did not arrive from a commit that does not build.
//!
//! cargo-mutants exits 4 for both. A dependency that arrived and is wrong -- no manifest, a broken one -- fails with
//! the same first lines as one that did not arrive; only the causes below them differ.

use alloc::format;
use alloc::string::String;

/// cargo-mutants' words for a baseline that did not build. cargo fetches what it needs while it builds, so the same
/// words from a failing test are the test's own.
const BUILD_FAILED: &str = "cargo build failed in an unmutated tree";
/// cargo's words for a crate it could not download.
const CRATE_NOT_DOWNLOADED: &str = "error: failed to download from `";
/// cargo's words for a dependency it could not read: it did not arrive, or it is wrong.
const DEPENDENCY_NOT_READ: &str = "error: failed to get `";
/// The causes, below those words, that mean it did not arrive: its repository, its locked commit, its registry.
const NOT_ARRIVED: &[&str] = &[
    "failed to clone into",
    "failed to fetch into",
    "revspec '",
    "download of ",
];

/// Reads a failed baseline's output for a dependency that did not arrive.
#[derive(Debug, Clone, Copy, Default)]
pub struct MissingDependencyClassifier;

impl MissingDependencyClassifier {
    /// What cargo could not get, and why, in one line; `None` when the failure is the commit's own.
    pub fn reason(&self, output: &str) -> Option<String> {
        if !output.contains(BUILD_FAILED) {
            return None;
        }
        Self::crate_not_downloaded(output).or_else(|| Self::dependency_not_arrived(output))
    }

    fn crate_not_downloaded(output: &str) -> Option<String> {
        output
            .lines()
            .find(|line| line.starts_with(CRATE_NOT_DOWNLOADED))
            .map(Self::without_prefix)
    }

    fn dependency_not_arrived(output: &str) -> Option<String> {
        let mut lines = output
            .lines()
            .skip_while(|line| !line.starts_with(DEPENDENCY_NOT_READ));
        let error = Self::without_prefix(lines.next()?);
        lines
            .map(str::trim)
            .find(|line| NOT_ARRIVED.iter().any(|cause| line.starts_with(cause)))
            .map(|cause| format!("{error}: {cause}"))
    }

    fn without_prefix(line: &str) -> String {
        String::from(line.trim_start_matches("error: "))
    }
}
