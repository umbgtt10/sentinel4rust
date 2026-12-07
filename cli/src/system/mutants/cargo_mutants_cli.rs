// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

//! cargo-mutants, run in a checkout.

use std::fs;
use std::path::Path;
use std::rc::Rc;
use std::time::Duration;

use crate::system::mutants::mutants_out_dir::MutantsOutDir;
use crate::system::work_dir::WorkDir;
use sentinel4rust::model::command::Command;
use sentinel4rust::model::mutation_run::MutationRun;
use sentinel4rust::model::onboarding::onboarded_repo::OnboardedRepo;
use sentinel4rust::model::run_outcome::RunOutcome;
use sentinel4rust::protocol::mutants::log_tail::LogTail;
use sentinel4rust::protocol::mutants::outcome_interpreter::OutcomeInterpreter;
use sentinel4rust::traits::command_runner::CommandRunner;
use sentinel4rust::traits::mutation_runner::MutationRunner;

const VERSION_TIMEOUT: Duration = Duration::from_secs(60);
/// What is kept of each output stream of a run, which can go on for hours: more than its log tail needs.
const CAPTURE_BYTES: usize = 64 * 1024;

/// cargo-mutants, run through a [`CommandRunner`].
pub struct CargoMutantsCli {
    runner: Rc<dyn CommandRunner>,
    work_dir: WorkDir,
    cargo: String,
    tail: LogTail,
}

impl CargoMutantsCli {
    /// Runs `cargo` (or a stand-in, for tests), writes output where `work_dir` says and reads each run's with an
    /// [`OutcomeInterpreter`] of its own, which keeps `tail` of a failing run's output.
    pub fn new(
        runner: Rc<dyn CommandRunner>,
        work_dir: WorkDir,
        cargo: String,
        tail: LogTail,
    ) -> Self {
        Self {
            runner,
            work_dir,
            cargo,
            tail,
        }
    }

    /// The arguments given to cargo, `--output` excluded (it is machine-specific).
    pub fn arguments(jobs: u32) -> Vec<String> {
        vec![
            "mutants".to_string(),
            "--jobs".to_string(),
            jobs.to_string(),
        ]
    }

    /// `cargo mutants --version` as installed, read in the work directory; `None` when it cannot be read.
    pub fn installed_version(&self) -> Option<String> {
        self.version(
            &self.cargo,
            &["mutants", "--version"],
            &self.work_dir.root().to_string_lossy(),
        )
    }

    /// Removes the temporary files a killed run left behind.
    pub fn prune(&self) {
        let _ = fs::remove_dir_all(self.work_dir.tmp_root());
    }

    fn anchored(mutants: &[String]) -> String {
        let escaped: Vec<String> = mutants
            .iter()
            .map(|name| {
                name.chars().fold(String::new(), |mut text, c| {
                    if "\\.+*?()|[]{}^$#&-~".contains(c) {
                        text.push('\\');
                    }
                    text.push(c);
                    text
                })
            })
            .collect();
        format!("^(?:{})$", escaped.join("|"))
    }

    fn create_all(dirs: [&Path; 2]) -> Result<(), String> {
        for dir in dirs {
            fs::create_dir_all(dir)
                .map_err(|error| format!("create {}: {error}", dir.display()))?;
        }
        Ok(())
    }

    fn mutate(
        &self,
        checkout: &str,
        arguments: &[String],
        timeout: Duration,
        out: &Path,
        tmp: &Path,
    ) -> RunOutcome {
        if let Err(reason) = Self::create_all([out, tmp]) {
            return RunOutcome::ToolFailed {
                reason,
                log_tail: String::new(),
            };
        }
        let out_text = out.to_string_lossy().into_owned();
        let tmp_text = tmp.to_string_lossy().into_owned();
        let mut args: Vec<&str> = arguments.iter().map(String::as_str).collect();
        args.extend(["--output", &out_text]);
        let command = Command::new(&self.cargo, &args, checkout, timeout)
            .with_env("CARGO_TERM_COLOR", "never")
            .with_env("NO_COLOR", "1")
            .with_env("TMPDIR", &tmp_text)
            .with_capture_limit(CAPTURE_BYTES);
        let lists = MutantsOutDir::new(out.join("mutants.out"));
        OutcomeInterpreter::new(self.tail, &lists).interpret(&self.runner.run(&command))
    }

    fn version(&self, program: &str, args: &[&str], dir: &str) -> Option<String> {
        self.runner
            .run(&Command::new(program, args, dir, VERSION_TIMEOUT))
            .success()
            .map(|s| s.trim().to_string())
    }
}

impl MutationRunner for CargoMutantsCli {
    fn run(
        &self,
        repo: &OnboardedRepo,
        checkout: &str,
        jobs: u32,
        timeout: Duration,
    ) -> MutationRun {
        let out = self.work_dir.mutants_out(repo);
        let tmp = self.work_dir.tmp(repo);
        let _ = fs::remove_dir_all(&out);
        let _ = fs::remove_dir_all(&tmp);
        let cargo_mutants_version = self
            .version(&self.cargo, &["mutants", "--version"], checkout)
            .unwrap_or_else(|| "unknown".to_string());
        let rustc = self.runner.run(&Command::new(
            "rustc",
            &["--version"],
            checkout,
            VERSION_TIMEOUT,
        ));
        let arguments = Self::arguments(jobs);
        let (outcome, rustc_version) = match rustc.success() {
            None => (
                RunOutcome::ToolchainMissing {
                    message: rustc.describe(),
                },
                "unknown".to_string(),
            ),
            Some(version) => (
                self.mutate(checkout, &arguments, timeout, &out, &tmp),
                version.trim().to_string(),
            ),
        };
        let _ = fs::remove_dir_all(&out);
        let _ = fs::remove_dir_all(&tmp);
        MutationRun {
            outcome,
            cargo_mutants_version,
            rustc_version,
            arguments: arguments.join(" "),
        }
    }

    fn recheck(
        &self,
        repo: &OnboardedRepo,
        checkout: &str,
        jobs: u32,
        timeout: Duration,
        mutants: &[String],
    ) -> RunOutcome {
        let out = self.work_dir.mutants_out(repo);
        let tmp = self.work_dir.tmp(repo);
        let _ = fs::remove_dir_all(&out);
        let _ = fs::remove_dir_all(&tmp);
        let mut arguments = Self::arguments(jobs);
        arguments.extend(["--re".to_string(), Self::anchored(mutants)]);
        let outcome = self.mutate(checkout, &arguments, timeout, &out, &tmp);
        let _ = fs::remove_dir_all(&out);
        let _ = fs::remove_dir_all(&tmp);
        outcome
    }
}
