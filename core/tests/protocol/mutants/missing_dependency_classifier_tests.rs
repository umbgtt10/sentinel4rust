// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

// Every cargo message here is what cargo 1.98.1 printed on 2026-11-30 for a
// package made to fail that way, its paths and names replaced. The line that
// follows them is cargo-mutants 27.1.0's, on a baseline that does not build.

use sentinel4rust::protocol::mutants::missing_dependency_classifier::MissingDependencyClassifier;

const BUILD_FAILED: &str =
    "ERROR cargo build failed in an unmutated tree, so no mutants were tested";
const CRATE_NOT_DOWNLOADED: &str = "\
 Downloading crates ...
error: failed to download from `http://crates.example/dl/dependency/1.0.0/download`

Caused by:
  [7] Could not connect to server
";
const TEST_FAILED: &str = "ERROR cargo test failed in an unmutated tree, so no mutants were tested";

fn after_the_update(causes: &str) -> String {
    format!(
        "error: failed to get `dependency` as a dependency of package `consumer v0.1.0 (/consumer)`\n\n\
         Caused by:\n  failed to load source for dependency `dependency`\n\n\
         Caused by:\n  unable to update https://git.example/dependency?branch=main\n{causes}"
    )
}

fn baseline(cargo: &str, verdict: &str) -> String {
    format!("FAILED   Unmutated baseline in 1s build\n\n{cargo}\n{verdict}")
}

fn reason(cause: &str) -> String {
    format!(
        "failed to get `dependency` as a dependency of package `consumer v0.1.0 (/consumer)`: {cause}"
    )
}

// Cargo prints a broken manifest's error above the chain, which ends there.
#[test]
fn reason_for_a_dependency_that_arrived_with_a_broken_manifest_is_none() {
    // Arrange
    let output = baseline(
        &format!(
            "error: key with no value, expected `=`\n --> Cargo.toml:1:5\n{}",
            after_the_update("")
        ),
        BUILD_FAILED,
    );

    // Act
    let found = MissingDependencyClassifier.reason(&output);

    // Assert
    assert_eq!(found, None);
}

// The dependency arrived, and its manifest is missing: trying again changes
// nothing, and the failure is the commit's. Only the last cause differs from a
// dependency that did not arrive.
#[test]
fn reason_for_a_dependency_that_arrived_without_a_manifest_is_none() {
    // Arrange
    let output = baseline(
        &after_the_update(
            "\nCaused by:\n  could not find `Cargo.toml` in `/checkouts/dependency/cde2a49`\n",
        ),
        BUILD_FAILED,
    );

    // Act
    let found = MissingDependencyClassifier.reason(&output);

    // Assert
    assert_eq!(found, None);
}

#[test]
fn reason_for_a_dependency_whose_repository_cannot_be_cloned_names_it() {
    // Arrange
    let output = baseline(
        &after_the_update("\nCaused by:\n  failed to clone into: /git/db/dependency-07b9\n"),
        BUILD_FAILED,
    );

    // Act
    let found = MissingDependencyClassifier.reason(&output);

    // Assert
    assert_eq!(
        found,
        Some(reason("failed to clone into: /git/db/dependency-07b9"))
    );
}

#[test]
fn reason_for_a_dependency_whose_repository_cannot_be_fetched_names_it() {
    // Arrange
    let output = baseline(
        &after_the_update(
            "\nCaused by:\n  failed to fetch into: /git/db/dependency-07b9\n\n\
             Caused by:\n  revision aaaaaaaa not found\n",
        ),
        BUILD_FAILED,
    );

    // Act
    let found = MissingDependencyClassifier.reason(&output);

    // Assert
    assert_eq!(
        found,
        Some(reason("failed to fetch into: /git/db/dependency-07b9"))
    );
}

#[test]
fn reason_for_a_dependency_without_the_locked_commit_names_it() {
    // Arrange
    let cause = "revspec 'aaaaaaaa' not found; class=Reference (4); code=NotFound (-3)";
    let output = baseline(
        &after_the_update(&format!("\nCaused by:\n  {cause}\n")),
        BUILD_FAILED,
    );

    // Act
    let found = MissingDependencyClassifier.reason(&output);

    // Assert
    assert_eq!(found, Some(reason(cause)));
}

#[test]
fn reason_for_a_missing_package_a_bad_path_or_a_compile_error_is_none() {
    // Arrange
    let failures = [
        "error: no matching package named `nosuch` found\nlocation searched: Git repository https://git.example/dependency?branch=main\n",
        "error: failed to load manifest for dependency `dependency`\n\nCaused by:\n  failed to read `/consumer/missing/Cargo.toml`\n",
        "error: failed to select a version for the requirement `dependency = \"^2\"`\n",
        "error[E0308]: mismatched types\nerror: could not compile `consumer` (lib) due to 1 previous error\n",
    ];

    // Act
    let found =
        failures.map(|cargo| MissingDependencyClassifier.reason(&baseline(cargo, BUILD_FAILED)));

    // Assert
    assert_eq!(found, [None, None, None, None]);
}

#[test]
fn reason_for_a_registry_that_cannot_be_read_names_the_dependency() {
    // Arrange
    let output = baseline(
        &after_the_update("\nCaused by:\n  download of config.json failed\n"),
        BUILD_FAILED,
    );

    // Act
    let found = MissingDependencyClassifier.reason(&output);

    // Assert
    assert_eq!(found, Some(reason("download of config.json failed")));
}

#[test]
fn reason_for_an_undownloaded_crate_is_cargos_error() {
    // Arrange
    let output = baseline(CRATE_NOT_DOWNLOADED, BUILD_FAILED);

    // Act
    let found = MissingDependencyClassifier.reason(&output);

    // Assert
    assert_eq!(
        found.as_deref(),
        Some("failed to download from `http://crates.example/dl/dependency/1.0.0/download`")
    );
}

// A test that prints cargo's own words is a failing test: cargo fetches what it
// needs while it builds, before any test runs.
#[test]
fn reason_for_the_same_words_from_a_failing_test_is_none() {
    // Arrange
    let outputs = [
        baseline(CRATE_NOT_DOWNLOADED, TEST_FAILED),
        baseline(
            &after_the_update("\nCaused by:\n  failed to clone into: /git/db/dependency-07b9\n"),
            TEST_FAILED,
        ),
    ];

    // Act
    let found = outputs.map(|output| MissingDependencyClassifier.reason(&output));

    // Assert
    assert_eq!(found, [None, None]);
}
