// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::support::world::World;
use sentinel4rust::model::onboarding::onboarded_repo::OnboardedRepo;
use sentinel4rust::model::sync_error::SyncError;
use sentinel4rust::model::value::timestamp::Timestamp;
use sentinel4rust::patrol::clone_updates::CloneUpdates;
use sentinel4rust::patrol::schedule::Schedule;
use std::rc::Rc;
use std::time::Duration;

fn repo(name: &str) -> OnboardedRepo {
    OnboardedRepo {
        name: name.to_string(),
        url: format!("u/{name}.git"),
        branch: "main".to_string(),
        jobs: 1,
        run_timeout: Duration::from_secs(3600),
    }
}

fn repos() -> Vec<OnboardedRepo> {
    ["a", "b", "c"].map(repo).to_vec()
}

fn schedule() -> Schedule {
    Schedule::new(Duration::from_secs(300))
}

fn updated(world: &World) -> Vec<String> {
    world
        .clone_updates
        .borrow()
        .iter()
        .map(|update| update.repo.clone())
        .collect()
}

#[test]
fn before_a_run_of_updates_every_other_repository() {
    // Arrange
    let world = Rc::new(World::default());

    // Act
    CloneUpdates::new(world.clone()).before_a_run_of(&repo("b"), &repos(), &schedule());

    // Assert
    assert_eq!(updated(&world), ["a", "c"]);
}

// One that cannot be updated does not keep the next from being tried.
#[test]
fn before_a_run_of_with_failing_updates_tries_every_other_repository() {
    // Arrange
    let world = Rc::new(World::default());
    *world.clone_update_error.borrow_mut() = Some(SyncError::Transient("timed out".to_string()));

    // Act
    CloneUpdates::new(world.clone()).before_a_run_of(&repo("a"), &repos(), &schedule());

    // Assert
    assert_eq!(updated(&world), ["b", "c"]);
}

#[test]
fn before_a_run_of_with_one_found_unreachable_leaves_it_to_its_own_visit() {
    // Arrange
    let world = Rc::new(World::default());
    let mut schedule = schedule();
    schedule.unreachable("b", Timestamp::from_unix(0));

    // Act
    CloneUpdates::new(world.clone()).before_a_run_of(&repo("a"), &repos(), &schedule);

    // Assert
    assert_eq!(updated(&world), ["c"]);
}
