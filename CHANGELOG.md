# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).


## [unreleased]

### Fixed

- `git-graph model` and `git-graph model <model>` now end their output with a newline


## [0.10.0] - 2026-12-29

### Added

- Support for sha-256 repositories (via git2 0.22)


## [0.9.1] - 2026-12-01

### Fixed

- Inconsistent version number in Cargo.toml and Cargo.lock
  (and add a CI check to prevent this happening again)


## [0.9.0] - 2026-12-01

### Added

- The `auto` color mode respects the `NO_COLOR` environment variable
  (see https://no-color.org/).
- `--svg` uses `--format` for the commit text when it is given. Multi-line
  formats are joined into one line.

### Changed

- Renamed CLI option `--reverse` to `--rotate` (`-r`). `--reverse` remains
  available as a hidden alias.

### Fixed

- `--rotate` now also applies to `--svg` output.
- `-n` will no longer count invisible commits in some cases.


## [0.8.3] - 2026-10-29

### Fixed

- Breaking a pipe no longer cause panic.
  Example:
    git-graph | head -n 10


## [0.8.2] - 2026-10-27

### Changed

- Grant github release workflow permission to write binaries.
- Split release workflow in two jobs.


## [0.8.1] - 2026-10-25

### Changed

- Update dependencies


## [0.8.0] - 2026-08-06

### Added

- A CHANGELOG.md file.
- Details to the SVG output.
- Option to specify revset to render a subset of the graph.
- Gitea merge pattern.

### Changed

- Add clippy warning for complex functions.
- Code refactoring to make it easier to understand.
- Extract library part into crate gleisbau
- Update git2 dependency to version 0.21 (fix relative worktrees)

### Removed

- Remove pager

### Fixed

- Support octo-merges


## [0.7.0] - 2025-11-14

Last release where library is part of git-graph.

### Added

- (BREAKING) graph::get_repo, add argument skip_repo_owner_validation
  false gives the previous behaviour.
- (BREAKING) GitGraph::new, add argument start_point to control where
  traversal should start.
  Set to None to get the previous behaviour.
  
- Lots of API docs
- "trunk" as supported main branch name

### Changed

- Update git2 dependency to version 0.20

### Removed

- (BREAKING) GitGraph public fields "tags" and "branches"


## [0.6.0] - 2024-05-24

### Added

- Reverse order option
