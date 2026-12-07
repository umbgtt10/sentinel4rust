// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

//! What a cargo-mutants run ended as.

use alloc::format;
use alloc::string::String;
use alloc::string::ToString;

use crate::model::command_result::CommandResult;
use crate::model::run_outcome::RunOutcome;
use crate::protocol::mutants::log_tail::LogTail;
use crate::protocol::mutants::missing_dependency_classifier::MissingDependencyClassifier;
use crate::protocol::mutants::mutants_out_lists::MutantsOutLists;
use crate::traits::mutants_out::MutantsOut;

/// Turns the process result and one run's `mutants.out` into an outcome (the exit-code table of
/// `ADR-ResultsFailuresAndBackOff`).
pub struct OutcomeInterpreter<'a> {
    tail: LogTail,
    lists: MutantsOutLists<'a>,
}

impl<'a> OutcomeInterpreter<'a> {
    /// Reads what one run left in `mutants_out`; failures keep `tail` of the run's output.
    pub fn new(tail: LogTail, mutants_out: &'a dyn MutantsOut) -> Self {
        Self {
            tail,
            lists: MutantsOutLists::new(mutants_out),
        }
    }

    /// 0, 2 and 3 completed (the lists say what), 4 is a failing baseline -- or one that could not be built for want
    /// of a dependency --, anything else the tool failing.
    pub fn interpret(&self, result: &CommandResult) -> RunOutcome {
        match result {
            CommandResult::FailedToStart(message) => RunOutcome::ToolFailed {
                reason: format!("could not start cargo-mutants: {message}"),
                log_tail: String::new(),
            },
            CommandResult::TimedOut { stdout, stderr } => RunOutcome::ToolFailed {
                reason: "run cap hit".to_string(),
                log_tail: self.tail.of(stdout, stderr),
            },
            CommandResult::Exited {
                code,
                stdout,
                stderr,
            } => match code {
                Some(0 | 2 | 3) => {
                    self.lists
                        .read()
                        .unwrap_or_else(|error| RunOutcome::ToolFailed {
                            reason: error.to_string(),
                            log_tail: self.tail.of(stdout, stderr),
                        })
                }
                Some(4) => self.failed_baseline(stdout, stderr),
                Some(code) => RunOutcome::ToolFailed {
                    reason: format!("cargo-mutants exited with {code}"),
                    log_tail: self.tail.of(stdout, stderr),
                },
                None => RunOutcome::ToolFailed {
                    reason: "cargo-mutants was killed by a signal".to_string(),
                    log_tail: self.tail.of(stdout, stderr),
                },
            },
        }
    }

    fn failed_baseline(&self, stdout: &str, stderr: &str) -> RunOutcome {
        MissingDependencyClassifier
            .reason(&format!("{stdout}\n{stderr}"))
            .map_or_else(
                || RunOutcome::BaselineFailed {
                    log_tail: self.tail.of(stdout, stderr),
                },
                |reason| RunOutcome::DependencyMissing { reason },
            )
    }
}
