# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

**Breaking, for both libraries**: modules move, so that every import between a crate's files follows its folder tree,
as cargo-mudball4rust asks; nothing else changes.

### Changed
- Every import between a crate's files follows the folder tree: no file in a subfolder imports a file sitting directly
  in an ancestor folder, and `protocol/` and `traits/` no longer import each other. The values the model's records
  share move into `model/value/`, `OutcomeKind` beside the records that publish it, `UnreadableList` beside the other
  failures the contracts return, and `WorkDir` out of `system/`, which holds the contracts' implementations, into a
  folder of its own. **Breaking, for both libraries:** the paths a dependent imports change --
  - `sentinel4rust::model::commit_hash` -> `sentinel4rust::model::value::commit_hash`
  - `sentinel4rust::model::counts` -> `sentinel4rust::model::value::counts`
  - `sentinel4rust::model::key_changes` -> `sentinel4rust::model::value::key_changes`
  - `sentinel4rust::model::located` -> `sentinel4rust::model::value::located`
  - `sentinel4rust::model::mutant_key` -> `sentinel4rust::model::value::mutant_key`
  - `sentinel4rust::model::timestamp` -> `sentinel4rust::model::value::timestamp`
  - `sentinel4rust::model::outcome_kind` -> `sentinel4rust::model::branch::outcome_kind`
  - `sentinel4rust::protocol::mutants::unreadable_list` -> `sentinel4rust::model::unreadable_list`
  - `sentinel4rust_cli::system::work_dir` -> `sentinel4rust_cli::layout::work_dir`
- Stage 2 runs cargo-mudball4rust right behind cargo-shear, on serge4rust 0.3.6: every import between a crate's
  files, and every dependency between the workspace's crates, follows the folder tree as one DAG, and no crate's
  figure rises above `mudball4rust-baseline.json`, which holds no offence. CI installs the tool.
- Stage 2 runs cargo-octopus4rust right before cargo-mudball4rust, on serge4rust 0.3.7: no struct holding injected
  collaborators writes two of them on one path in too many methods, or tangles them beyond a threshold. None does, so
  there is no baseline. CI installs the tool.

## [0.4.0] — 2026-12-07

A run's `mutants.out` enters the types that read it through their
constructors, as stern4rust 0.27.0's `constructor-injection` asks.
**Breaking, for both libraries**; what a run is read as is unchanged.

### Changed
- A run's `mutants.out` now enters the types that read it through their constructors, for stern4rust 0.27.0's
  `constructor-injection` rule, which holds here with the other thirty-nine: `MutantsOutLists::new(lists)` and
  `read()`, `OutcomeInterpreter::new(tail, mutants_out)` and `interpret(result)`, one interpreter per run.
  `CargoMutantsCli::new` takes the `LogTail` where it took an `OutcomeInterpreter`, and builds one for each run around
  that run's `MutantsOutDir`. What a run is read as is unchanged. **Breaking, for both libraries:** `MutantsOutLists`
  and `OutcomeInterpreter` gain a lifetime and lose their derives (`Debug`, `Clone`, `Copy`, and `Default` or
  `PartialEq` and `Eq`), and `MutantsOutLists::read`, `OutcomeInterpreter::new` and `interpret` and
  `CargoMutantsCli::new` change their parameters.

## [0.3.0] — 2026-11-30

### The third release

Both packages on crates.io at 0.3.0. A repository that depends on others the sentinel watches finds them up to date,
whatever the order of the visits: before a run, the clone of every other watched repository is made if missing and
fetched, unless it was last found unreachable. If cargo still cannot get a dependency, that says nothing about the
commit: the run is not published, and is tried again, at most 6 hours later, until the dependency can be had.
`sentinel4rust-core`'s API changes where Added says, as a 0.x minor release may; `rust-version` stays at 1.91.

### Added
- `[workspace.metadata.ripe4rust]` names `just stage1` and `just stage2` as the gates an upgrade has to pass, for
  ripe4rust, and `just ripe` runs `cargo ripe4rust plan`: which upgrades are ripe, none applied.
- `RepoSource::update_clone`, `RunOutcome::DependencyMissing` and `MissingDependencyClassifier`, for the two fixes
  below. **Breaking, for the library:** a `RepoSource` has one more method to implement, and `RunOutcome` one more
  variant to match.

### Fixed
- A commit whose build needed another watched repository could fail because that repository's clone did not exist
  yet, or had not been fetched since the locked commit was pushed. Now, before a run, the clone of every other watched
  repository is made if missing and fetched, unless it was last found unreachable.
- Such a failure was published as `baseline-failed`, so that commit was never run again. A baseline that fails because
  cargo could not get a dependency now backs off, with the reason in the journal. It is never published, and runs again
  until the dependency can be had. A dependency that arrived and is wrong is still a `baseline-failed`.

### Changed
- The xtask takes its gates from serge4rust 0.3.2, on crates.io: every gate, the stage, the runner, the failures, the
  crap report and the commit scoring, set in `xtask/src/main.rs` with this repository's constants, as before. It keeps
  two gates of its own on serge4rust's `Gate` and `CommandRunner`: the end-to-end gate, and the iceberg gate, whose
  arguments serge4rust's orders differently. The 141 tests of what moved go with it, to serge4rust's own suite; the 13
  of the two gates stay. Every gate's arguments, streamed output and verdict, and the scores a commit carries, are as
  they were. What changes is serge4rust's wording of two failures: a tool exiting with a code it does not document says
  `could not run, exit code Some(<n>)`, or `could not run, exit code None` for a signal, where it said `exit code
  Some(<n>)` or `could not run, exit code <n>`, and `exit code None` or `could not run, terminated by signal`; and a
  single crappy function is `1 crappy function detected`.
- `xtask` depends on `serge4rust` alone. `serde`, `serde_json`, `syn` and `tempfile` leave it, and `serde`, `syn` and
  `tempfile` leave `[workspace.dependencies]`; the lock file loses `syn` 2, and `tempfile` with the crates only it
  needed. No version in it moves.

### Removed
- `just sync` and `cargo xtask sync`: stage 1 no longer starts with `cargo update`. `just ripe` plans each compatible
  move and the round applies it under both stages; a blind sync inside them moved more than the upgrade being checked.

## [0.2.0] — 2026-11-25

### The second release

Both packages on crates.io at 0.2.0. The watched repositories are only read, and every result goes to one shared
results repository; a GitHub App finds the repositories that ask to be tested, private ones included. Then the
sentinel's run of its own core at 8301391 was answered: its survivors killed by tests or restated, and what they
pointed at fixed -- no loop a mutant can stall, booleans out of the TOML subset, raw control characters in strings and
dates the calendar does not have refused. `sentinel4rust-core`'s API changes where Changed and Removed say, as a 0.x
minor release may; `rust-version` is 1.91.

### One shared results repository

On 2026-11-14 the first real onboarding, of braintax4rust, showed the rulesets do not hold a write deploy key: GitHub
listed both as active and applying, and accepted the probe branch and the probe tag pushed with the key. The key and
the rulesets were deleted, and the design changed (`docs/ADRs/ADR-SharedResultsRepository.md`): the watched
repositories are only read, and every result goes to one results repository, `umbgtt10/mutants`, made private the
same day.

### Added
- Discovery through a GitHub App (`docs/ADRs/ADR-GithubAppDiscovery.md`): with `github_app_id`,
  `github_app_installation_id` and `github_app_key` in the roster, every repository the App's installation covers,
  not archived, with a `.cargo/mutants.toml` on its default branch is watched, found again every `discovery_minutes`
  (60) with no restart, and read over https with an installation token the sentinel mints -- its JWT signed by
  `openssl`, exchanged by `curl`, its secrets in mode-600 files and never on a command line, git getting it through
  the environment. `[[repo]]` entries become optional and win over a discovered repository of the same name.
  `--status` discovers too. New journal lines `discovery repos=… added=… removed=…` and `discovery failed`; the
  start-up line says `discovery every <n>m`. `serde_json` reads the API's answers in `cli`.
- The run unit's own git configuration, `~sentinel/.config/sentinel4rust/run-unit.gitconfig`, written by
  `deploy/provision.sh`: a git dependency on any watched repository of the owner's is fetched from the sentinel's
  clone in the run unit; `provision.sh` warns of redirects left in `~sentinel/.gitconfig`. `deploy/onboard.sh` sets up
  the results repository alone when given no repository. `deploy/PROVISION.md` gains "Moving to the GitHub App".
- Private watched repositories: `deploy/onboard.sh` gives one a read-only deploy key and host alias of its own, and
  refuses one only while the results repository is public. A private git dependency that is itself watched is served
  to the run unit from the sentinel's clone, which now also keeps its branch at `refs/heads/<branch>`, through a
  redirect in `~sentinel/.gitconfig` and cargo's `net.git-fetch-with-cli`.
- `CommentStripper::code`: a line up to its comment, `None` when a string is left open, for a reader with no line to
  name; `strip` is `code` with the line named in its error.
- Tests for the other 21 survivors the sentinel found in its own core at 8301391, each a behaviour no test pinned:
  three separators and the seconds of `Timestamp::parse`, each wrong on its own, and a century's first of March
  without a leap day before it; a signed line or column in `Located`; bare keys with `-` and `_`, keys and table names
  outside the bare set, and `false` in the TOML subset; `TomlWriter::quote`'s exact escapes, which a round trip cannot
  see; the six hours of `MAX_BACKOFF`, which every test read back from the constant itself; `StatusReport` at exactly
  its staleness limit; `LogTail` cutting inside a character; and `OutsidePaths` with `.`, empty and down-and-back-up
  segments.

### Fixed
- `deploy/onboard.sh` reads deploy keys through GitHub's REST API: `gh repo deploy-key list` answered `readOnly =
  null` for a write key, so a re-run refused the results repository's key as lacking write access.
- `OutsidePaths` no longer reads a key that ends in a second `path`, `pathpath = "../x"`, as a `path` key: its scan
  judged the character before each `path` from where the one before had ended, so the second of two adjacent ones
  looked like a whole key. Found while restating the scan, below.
- A raw control character in a basic string -- U+0000 to U+001F but the tab, and U+007F -- is refused, as TOML 1.0
  has it, with "unescaped control character `U+0007`" on its own line; the parser used to read it as text.
  `TomlWriter` already escaped every one.
- `Timestamp::parse` refuses a day its month does not have -- `02-31` was read as `03-03`, `02-29` of a common year
  as `03-01` -- and a sign in any field, `+` or `-`, which it read as part of the number. It reads the times in
  `summary.toml` and the GitHub App token's expiry, both written well-formed, so nothing the tool reads changes.

### Changed
- Results are published to the results repository the roster's new, required `results_url` names, on its `main`, one
  folder per watched repository: `<repo>/summary.toml`, `missed.txt`, `timeout.txt` (when any) and `located/`, with
  a `README.md` at the root. Each publication is one commit replacing exactly its repository's folder; commit messages
  are led by the repository's name, `<repo>: Mutants of <short hash>: ...`. A push rejected because the branch moved
  backs off, as before. Records are read from the same folder; nothing is pushed to, or read from, a `mutants` branch
  of a watched repository any more.
- A watched repository is read over https with no credential: its `[[repo]]` url is
  `https://github.com/<owner>/<repo>.git`, and it must be public.
- `cli`: `ResultsClone` (`cli/src/system/git/results_clone.rs`), the results repository's bare clone at
  `<work_dir>/results.git`, reads and publishes the records; `GitCli::new` takes the results URL; `RecordReader` and
  `PlumbingCommit` take the repository's folder; `BareClone::ensure_at` and `WorkDir::results_clone` are new;
  `RESULTS_BRANCH` and `RESULTS_REMOTE_REF` replace `MUTANTS_REMOTE_REF`. `core`: `Roster::results_url`;
  `BranchLayout::files` and `message` take the folder.
- `deploy/onboard.sh` makes one key, `~sentinel/.ssh/sentinel_mutants`, its host alias `github-mutants` and its write
  deploy key on the results repository (`--results`, default `mutants`) -- the one GitHub change, still only with
  `--apply-github` -- sets `results_url` before the roster's first `[[repo]]`, and per watched repository checks it is
  public, refuses it if it carries a deploy key titled `sentinel4rust`, and appends its entry with its https URL.
- `deploy/verify-access.sh <results url> [<watched url>...]` reads each watched repository's `main` with no
  credential, and proves the key writes the results repository by creating and deleting a branch,
  `sentinel4rust-probe`; it never touches a `main`. `--include-main` is gone.
- `deploy/SETUP.md`, `deploy/PROVISION.md`, `deploy/roster.example.toml`, the README, `docs/ARCHITECTURE.md`,
  `docs/IMPLEMENTED-FEATURES.md`, `docs/ROADMAP.md` and `docs/OPEN_POINTS.md` (points 5, 14, 15, 17, 18, 20 and 21)
  follow; `ADR-DeployKeyAndRuleset` and `ADR-OrphanMutantsBranch` are superseded by `ADR-SharedResultsRepository`.
- Two survivors the sentinel found in its own core at 8301391 were equivalent, and their code is restated, its
  behaviour unchanged: `Base64` builds each three-byte group with `u32::from_be_bytes` instead of OR-ing disjoint
  bits (where `^` did the same as `|`), and `OutsidePaths::escapes` strips comments with `CommentStripper::code`
  instead of computing a line number for an error it discarded.
- The loops that moved their position by hand are driven by the standard library, so no mutant can stall them: the
  sentinel's run of its own core at 8301391 had 14 timeouts there, each a full test timeout on the server per run.
  `Located::parse` walks `match_indices(':')`, `BasicString::read` is driven by `char_indices`, `OutsidePaths` finds
  its keys with `match_indices("path")`, and `LogTail::of` cuts at `str::ceil_char_boundary`; behaviour unchanged but
  for the `OutsidePaths` fix above. `Sentinel::run_forever` reads the clock itself each round and hands the time to
  `Sentinel::step_at`, new, which `Sentinel::step` calls with the clock's time; the test fake `World` panics after
  `clock_limit` clock reads, so a mutant that empties the step fails at once where it left a loop that touched
  nothing a test could stop. `step_at` is public, not private, so that `sentinel.rs` stays under the file-risk ceiling.
- `Located::position` checks and parses a line or column in one step, all ASCII digits and then parsed, where it
  checked for digits and for emptiness and then parsed again: `parse` already refused an empty one, so the emptiness
  check could never decide. A sign is still refused; behaviour unchanged.
- `rust-version` is 1.91, for `str::ceil_char_boundary`. Durations are written in the largest whole unit,
  `Duration::from_hours(6)` for `MAX_BACKOFF`, as clippy asks from that version on.

### Removed
- `deploy/rulesets/` and both rulesets, `sentinel: only mutants` and `sentinel: no tags`: a write deploy key got
  through them.
- Booleans from the TOML subset, and `Value::Boolean` with them: nothing read one, so `jobs = true` in a roster
  failed as "`jobs` must be an integer" on its table's first line. `true` and `false` are now refused as an
  unsupported value, on their own line. The test that pinned `false` being read now pins its refusal.

## [0.1.0] — 2026-11-13

### The first release

The first version on [crates.io](https://crates.io/crates/sentinel4rust/0.1.0) of both packages: `sentinel4rust`,
the service, in place of the 0.0.1 placeholder that only reserved its name, and `sentinel4rust-core`, its
technology-free core, new. The repository is public from this release on.

The first implementation (`48c8fb1`) is the service as `docs/IMPLEMENTED-FEATURES.md` describes it. Since then the
repository has been brought under the gates and the layout of the other `*4rust` tools. The service's behaviour is
unchanged: the same command line and exit codes, the same roster format, the same journal lines and the same
files and commit messages on `mutants`. The library's paths all changed; it had never been published, and nothing
outside this repository used it.

The repository then splits into a technology-free core and a cli crate
(`docs/history/[IMPLEMENTED] CORE_CLI_SPLIT.md`), with the same behaviour, checked after each step against the tree
before the split.

Then, on 2026-11-13, what a run publishes and reports changes where a run's timeouts went unseen: see Changed.

### Added
- Stage 2 gains a first gate, "Technology-free core": the core's manifest may name no crate, in any section; its
  crate root must carry `#![no_std]` and `#![forbid(unsafe_code)]`; and no file under `core/src` or `core/tests` may
  reach `std::{env,fs,io,net,os,process,thread}`, the printing macros, the file-system methods of `Path` or
  `extern crate std`. It is iceberg4rust's gate, under `xtask/src/gates/boundary/`; the xtask gains `syn`, and
  `tempfile` for its tests.
- A second ruleset per repository, `sentinel: no tags` (`deploy/rulesets/sentinel-no-tags.json`): every tag's
  creation, update and deletion restricted to the repository admin role, since a write key can write every ref and
  the branch ruleset covers no tag. `deploy/onboard.sh` creates it after the branch ruleset, before the deploy key;
  `deploy/verify-access.sh` also tries to create a tag, which must be rejected; `deploy/SETUP.md` section 2 has it by
  hand (open point 20).
- `deploy/PROVISION.md`: the machine's set-up written for an agent, Claude Code on the machine in the owner's
  checkout. Preconditions first; then numbered steps, each with its command, the check that proves it and when to
  stop and ask; GitHub changed only after the owner's go in the chat, on a plan that lists what changes per
  repository; `gh auth logout` at the end. It covers failures, re-runs, onboarding one more repository, restarting,
  reading the service's state, and a `status-check.sh` roster, cron line and user timer for another machine.
  `deploy/SETUP.md` and the README point to it; `SETUP.md` stays the reference of what each step does by hand, and
  its host aliases gain `StrictHostKeyChecking yes`. Open points 17 to 21 record what only the machine can prove, a
  private repository on the free plan, a restart during a run, tags, and the deploy keys' tie to `gh`.
- `deploy/go-live.sh`, run with sudo: with the service stopped, the first `sentinel4rust --once` pass as
  `sentinel`, in a transient unit with the service's user and limits, so that it outlives the script; its journal
  lines; then, only if no visit failed, `systemctl enable --now sentinel4rust` and a check that it stays active.
  Re-run after an interruption, it waits for the running pass and decides on a quick second one.
  `deploy/status-check.sh`, for another machine: `--status` over a roster with that machine's own access, quiet
  while nothing needs attention, otherwise printing the lines, mailing them with `--mail`, and exiting with
  `--status`'s code, for cron or a systemd user timer.
- `deploy/provision.sh`, run with sudo: `deploy/SETUP.md` sections 1, 3 and 6 as one idempotent script, with
  `--dry-run`, which prints each file it would write or the change to it. It installs the packages, sets up
  unattended security upgrades that reboot at 04:30 when one needs it, and checks the time sync. It creates the
  `sentinel` user, with rustup, Rust 1.99.1 and cargo-mutants 27.1.0, and builds sentinel4rust from a `git archive`
  of the checkout's HEAD (`cargo install --path core --locked`). It writes a roster skeleton that it never
  overwrites, and adds GitHub's SSH host keys, refusing any whose fingerprint GitHub does not publish. It installs
  the two units and the polkit rule (drop-ins for a work directory other than the default), and adds
  `run_unit = "sentinel4rust-mutants"` to the roster only once `deploy/verify-isolation.sh` passes. It does not
  enable the service.
- `deploy/onboard.sh <repo>...`: onboards repositories as `deploy/SETUP.md` section 2 does by hand -- per
  repository the sentinel's key and SSH host alias, on GitHub the ruleset (`deploy/rulesets/sentinel-only-mutants.json`,
  section 2's ruleset as the API body) and then the deploy key with write access, the access proof, and the
  `[[repo]]` entry with the date it was verified. Idempotent, with `--dry-run`, which reads GitHub and writes
  nothing; it changes GitHub only with `--apply-github`, and blocks a repository on which GitHub offers no ruleset.
  `--local <dir>` tests it against `file://` bare repositories, without sudo, GitHub or the access proof.
- `.cargo/mutants.toml`, so sentinel4rust can be onboarded on itself: `sentinel4rust-core` is mutated, against its
  own tests only (`examine_globs = ["core/src/**/*.rs"]`, `test_workspace = false`); `cli/` and `xtask/` are not.
  550 mutants, where the package before the split had 685.
  `deploy/SETUP.md` section 7 says how to decide what a public repository publishes, and the roster example records
  the decision per repository (open point 15).
- `run_unit` in the roster: cargo-mutants then runs in a systemd template unit of its own,
  `deploy/sentinel4rust-mutants@.service`, which cannot read `~/.ssh`, started through the polkit rule in `deploy/`;
  git and the deploy keys stay in the service. The command goes in as a job file and comes back as a result file and
  its output, written by the unit's `sentinel4rust --run-job <dir>`; `deploy/verify-isolation.sh` proves the
  isolation on the machine (open point 5). Not yet proven there.
- `--status`: a read-only pass saying how far each repository's record is behind `main` and how long `main`'s head
  has waited, exiting 1 when one has waited longer than the roster's new `stale_after_hours` (24 by default) or
  could not be judged, so a dead sentinel shows from another machine (open point 12). `RepoSource` gains
  `committed_at`; `Roster` gains `stale_after`; `CommandLine` gains `Status`.
- New survivors -- whose keys the previous record did not list -- are re-checked once in the same checkout with
  `cargo mutants --re` on exactly their names before publishing; one caught on the re-check counts as caught (open
  point 11). `MutationRunner` gains `recheck`; `MutantKey::of_each` keys each line in place.
- A checkout in which rustc does not run -- its `rust-toolchain.toml` names a toolchain the machine lacks -- is
  skipped with `toolchain-missing` and rustup's message, instead of counting as a tool failure; cargo-mutants is not
  started (open point 10, toolchains). `RunOutcome` and `SkipReason` gain a `ToolchainMissing { message }` variant.
- A repository whose manifests have a `path` dependency outside it is skipped with `path-outside-repo`, naming the
  manifest, instead of failing its baseline in a checkout that has no sibling (open point 10, path dependencies).
  `SkipReason` gains `PathOutsideRepo { manifest }` and is no longer `Copy`.
- A commit with submodules has them initialised in the run's worktree, recursively, before cargo-mutants runs (open
  point 10, the submodule part).
- Stage 2 runs the real cargo-mutants 27.1.0 on a crate with a failing baseline and on one with a mutant that loops,
  beside the survivors' fixture; the lists those runs wrote are kept in `core/tests/fixtures/mutants_out/` and read
  in stage 1 (open point 9).
- `run_timeout_hours` per `[[repo]]`, defaulting to the roster's, so one large repository can have a longer cap than
  the rest; `deploy/SETUP.md` gains a procedure for measuring a repository and sizing its `jobs` and cap from it
  (open point 3). `OnboardedRepo` carries the cap as `run_timeout`.
- Stage 1, `just stage1`: `cargo fmt`, clippy pedantic with `-D warnings` on every target, the tests. Stage 2,
  `just stage2`: stern4rust, the release on PATH (0.18.0 or later; a pinned commit installed under
  `target/stern4rust` until that release), cargo-shear, dry4rust, crap4rust, twin4rust and iceberg4rust, then the end-to-end tests against the real
  cargo-mutants 27.1.0. Every gate passes with nothing baselined.
- Stage 1 starts with a lock sync, `just sync`: `cargo update`, every dependency to its newest compatible version,
  in the lock file only; a manifest's requirements never move.
- Stage 2 ends with cargo-deny, judging advisories, licences, bans and sources against `deny.toml`: licences MIT,
  Apache-2.0 and Unicode-3.0, crates.io as the only source, duplicate versions a warning. The advisory database is
  fetched first, up to three times, and the check runs `--frozen`; the exit code, one bit per failed check, is
  decoded into the checks' names. Last, because advisories change without the code changing.
- The `xtask` rebuilt as `Gate` implementations against a `CommandRunner`, with tests of its own; a `cargo xtask`
  alias; a `justfile`; the compiler pinned at 1.99.1; CI running both stages on Linux.
- The copyright header on every `.rs` file, named in `stern4rust.toml`.
- `docs/ARCHITECTURE.md`, `docs/ADRs/` (the design's decisions, one per file), `docs/ROADMAP.md`,
  `docs/IMPLEMENTED-FEATURES.md`, `docs/history/`, this changelog, `DONATE.md`, `CODE_OF_CONDUCT.md`, and
  `.github/rulesets/main.json`, the copy of record for `main`'s ruleset.

### Changed
- A published run whose timeouts outnumber its caught mutants is flagged, by a new `TimeoutWarning`:
  `warning=timeouts-outnumber-caught` on its journal line, before `duration_s`, and on its repository's `--status`
  line, current or behind, which then needs attention -- so `--status`, and `deploy/status-check.sh` with it, exits 1.
  `--help`, the README, `deploy/SETUP.md` and `docs/IMPLEMENTED-FEATURES.md` say so.
- `summary.toml` records `test_timeout_seconds`, the test timeout cargo-mutants set from the baseline, read from
  `mutants.out/debug.log` -- the only file that states it -- by a new `TestTimeoutLine`; absent when the log does not
  say it, and in records written before. A completed `RunOutcome` and the `RunRecord` carry it; a survivor re-check
  keeps the first run's. The `mutants` branch's README names it. Open point 10 and `deploy/SETUP.md` section 4 record
  why it is needed: cargo-mutants 27.1.0 times its baseline without the packages `test_package` names.
- A completed run's commit message on `mutants` names its timeouts when there are any: `Mutants of 1a2b3c4: 0 missed
  (+0 -0), 74 caught, 121 timed out`. Without them, a run whose mutants nearly all timed out -- a test timeout below
  the tests' own run time -- read as a clean one (seen onboarding beggar on the development laptop, 2026-11-13).
- Packages: `sentinel4rust` is now the binary's package (`cli/`), with a library, `sentinel4rust_cli`; the library
  `sentinel4rust` is published by a new package, `sentinel4rust-core` (`core/`). Both share the workspace's version.
  `invocation::*` moves to `sentinel4rust_cli::invocation::*`. The binary is installed with `cargo install --path cli
  --locked`, as `deploy/provision.sh`, `deploy/status-check.sh`, `deploy/SETUP.md` and `deploy/PROVISION.md` now say.
  The core's crate root forbids unsafe code, as the workspace's lints already did.
- Paths are text in the library's model and contracts, which carry them and never treat them as paths: `Command::new`
  takes the directory as `&str` and `Command::dir` returns one; `Roster::work_dir` is a `String`;
  `RepoSource::checkout` returns the checkout as a `String`, and `MutationRunner::run` and `recheck` take it as
  `&str`. Each comes from UTF-8 text -- the command line, the roster, `job.toml` -- and the implementations turn
  it into a `Path` where they touch the disk.
- `MutantsOutLists::read` and `OutcomeInterpreter::interpret` read a run's lists through a new contract,
  `traits::mutants_out::MutantsOut` (`list`, failing with `UnreadableList`), where they took the directory: a
  required list that cannot be read fails as before, an optional one counts as empty as before.
  `system::mutants::mutants_out_dir::MutantsOutDir` reads it on disk, for `CargoMutantsCli`.
- The library keeps what needs no technology, and the implementations move to `sentinel4rust_cli`:
  `system::{git, mutants, process, unit}::*` become `sentinel4rust_cli::system::*`, and `model::work_dir::WorkDir`
  becomes `sentinel4rust_cli::system::work_dir::WorkDir`. Ten files that only read text stay in the library, as
  `protocol::git::{outside_paths, remote_listing, unreachable_classifier}`,
  `protocol::mutants::{log_tail, mutants_out_lists, outcome_interpreter, unreadable_list}` and
  `protocol::unit::{job_error, job_toml, result_toml}`.
- The library is `#![no_std]`, with `alloc`, and still depends on nothing. `Schedule` keeps its states in a
  `BTreeMap`, which it only looks up, so nothing reads them in a different order.
- Stage 2 runs dry4rust once, from the workspace root, with `xtask/` and `core/tests/` excluded by full path, so a
  copy from one crate into another will be seen; what it judges is unchanged. `DryGate::new` takes the exclusions.
- `BaselineRetry::run` takes the previous record's survivors, to tell the new ones.
- `Sentinel::new` takes the installed cargo-mutants version, and `RecordCurrency::new` the same beside the
  `config_version`; `CargoMutantsCli::installed_version` reads it.
- The journal has a sixth step, `unreadable`, and `RoundStep` a sixth variant, `Unreadable { reason }`; the
  snapshot's record is a `RecordState` (absent, present, unreadable) instead of an `Option`.
- The library is laid out as the family's: `invocation/` (the command line and `EntryPoint`, the composition root),
  `traits/` (one contract per file), `model/` (with `branch/`, `onboarding/` and `toml/`), `patrol/` (the loop) and
  `system/` (`process/`, `git/`, `mutants/`), one object per file and records where their readers put them. For
  example, `sentinel4rust::git::GitCli` is now `sentinel4rust::system::git::git_cli::GitCli`.
- Behaviour that lived in free functions belongs to named objects: `SummaryToml`, `BranchLayout` and
  `RecordCurrency` for the record, `TomlRoster` for the roster, `PublicationBuilder` and `JournalLine` in the loop,
  `OutcomeInterpreter`, `MutantsOutLists` and `LogTail` for cargo-mutants, `ProcessGroup` and `StreamReader` for
  processes. `GitCli` is a facade over parts with one job each.
- Failures are typed: `checkout` and `publish` fail with `CheckoutError` and `PublishError`, the command line with
  `UsageError`, start-up with `StartupError`, a git command with `GitFailure`, a missing list with `UnreadableList`.
  Each prints what the service printed before.
- `Command` keeps its fields private, with getters and `with_env`; `WorkDir` owns every path under the work
  directory; `Dependencies` holds `Rc<dyn _>`, so one `GitCli` fills two roles; `StdoutJournal` takes the writer it
  prints to; the log-tail sizes are `LogTail::new` arguments chosen in `EntryPoint`.
- Every `#[cfg(test)]` module moved to a mirrored file under `core/tests/`, in Arrange/Act/Assert and named
  `<method>_<conditions>_<result>`, with every assertion; the two tests that read the clock or slept assert on
  captured output and on the clock adapter instead.
- The xtask's fakes -- `FakeGate`, `FakeCommandRunner` and `InMemorySourceFiles` -- move to
  `xtask/tests/gates/support/`, one file each. The mirrors that held them, of `Gate`, `CommandRunner` and
  `SourceFiles`, go: those traits carry no behaviour, and twin4rust 0.7.0 finds their mirrors unearned. Ten of the
  fakes' own tests go with them, each already exercised by the gate and stage tests that use the fake; the eleventh,
  that the runner records the program it ran, nothing else checks, and it moves unchanged into `stern_gate_tests.rs`.
- `docs/DESIGN.md` moved, unchanged, to `docs/history/[SUPERSEDED] DESIGN.md`.

### Fixed
- Stopping or restarting the service now ends a run in progress in the run unit, which it used to leave running
  for the new service to wait on and read as its own: `deploy/sentinel4rust.service` stops the unit's instances
  before it starts and after it stops, while no other pass holds the work directory's lock (`flock`,
  `SENTINEL4RUST_LOCK`). The polkit rule lets the `sentinel` user stop the run unit as well as start it, and
  `deploy/verify-isolation.sh` proves the stop. The stopped run's repository runs again from the start (open point
  19).
- A cargo-mutants run no longer keeps its whole output in memory for as long as it runs: each stream keeps its last
  64 KiB, `Command::with_capture_limit`; git's output is kept whole. The roster example says the default `jobs` is 1
  (open point 16, which records the rest).
- The four statements of the original design that the code contradicted -- publishing, the exit codes' provenance,
  the parser's fixtures, stage 2 having run -- are stated as they hold in ARCHITECTURE and the ADRs, and the stub at
  `docs/DESIGN.md` names them (open point 8).
- Upgrading cargo-mutants no longer needs a `config_version` bump: a record made by another cargo-mutants than the
  installed one is not current, and the commit runs again. The installed version is read once on start; when it
  cannot be read it decides nothing (open point 13).
- A `summary.toml` that does not parse no longer reruns the commit on every visit, silently: the visit logs
  `step=unreadable` with the reason once, backs off to the 6-hour cap and never runs over the record; it recovers
  when the record reads again. `--once` counts it as a failure (open point 4).
- cargo-mutants' copies of the tree no longer go to the service's private `/tmp`, often RAM: each run gets
  `TMPDIR=<work_dir>/tmp/<name>`, removed after the run and, when a killed run left it, on start (open point 1).
- `deploy/SETUP.md` no longer offers `cargo install sentinel4rust`, which installs the 0.0.1 placeholder: it
  installs from the repository with `--path` until 0.1.0 is published (open point 2).
- `deploy/verify-access.sh --include-main` no longer force-pushes `main`: putting it back, and the delete probe,
  carry a lease, so a commit pushed to `main` meanwhile is kept and reported; and it fetches `main`'s whole history,
  so `main` can be put back after the delete probe (open point 14).

### Removed
- The stray `src/main.rs` at the repository root, the 0.0.1 placeholder's leftover.
- The `forward_through_rc!` macro, made unneeded by `Rc<dyn _>`.
