// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

//! Reading repositories.

use alloc::string::String;

use crate::model::checkout_error::CheckoutError;
use crate::model::onboarding::onboarded_repo::OnboardedRepo;
use crate::model::snapshot::Snapshot;
use crate::model::sync_error::SyncError;
use crate::model::value::commit_hash::CommitHash;
use crate::model::value::timestamp::Timestamp;

/// Reads repositories.
pub trait RepoSource {
    /// Clones if needed, fetches, and reads the branch's commit and the recorded result.
    fn sync(&self, repo: &OnboardedRepo) -> Result<Snapshot, SyncError>;
    /// Clones if needed and fetches the branch, for the builds of the repositories that depend on it.
    fn update_clone(&self, repo: &OnboardedRepo) -> Result<(), SyncError>;
    /// Creates a detached checkout of `head` that nobody works in; returns its path.
    fn checkout(&self, repo: &OnboardedRepo, head: &CommitHash) -> Result<String, CheckoutError>;
    /// Removes the checkout, whatever state it is in.
    fn remove_checkout(&self, repo: &OnboardedRepo);
    /// When `commit` was committed, as git recorded it; `None` when it cannot be read.
    fn committed_at(&self, repo: &OnboardedRepo, commit: &CommitHash) -> Option<Timestamp>;
}
