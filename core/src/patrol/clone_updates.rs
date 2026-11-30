// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

//! What a run's build can find of the other watched repositories.
//!
//! The build reads them from their clones, each otherwise fetched only at its own visit. Updated once the commit to
//! run is known, they hold whatever it locks on their watched branches, whatever the order of the visits.

use alloc::rc::Rc;

use crate::model::onboarding::onboarded_repo::OnboardedRepo;
use crate::patrol::schedule::Schedule;
use crate::traits::repo_source::RepoSource;

/// Brings the other watched repositories' clones up to date before a run.
pub struct CloneUpdates {
    source: Rc<dyn RepoSource>,
}

impl CloneUpdates {
    /// Updates clones through `source`.
    pub fn new(source: Rc<dyn RepoSource>) -> Self {
        Self { source }
    }

    /// Updates the clone of every one of `repos` but `repo`, leaving out those last found unreachable. One that
    /// fails is its own visit's to report, as the run may not need it, and does not keep the next from being tried.
    pub fn before_a_run_of(
        &self,
        repo: &OnboardedRepo,
        repos: &[OnboardedRepo],
        schedule: &Schedule,
    ) {
        for other in repos {
            if other.name != repo.name && !schedule.is_unreachable(&other.name) {
                let _ = self.source.update_clone(other);
            }
        }
    }
}
