# Changelog

All notable changes to this project will be documented in this file.

- - -
## v1.8.0 - 2026-12-03
#### Features
- filter roles by suffix - (d5be99f) - containerscrew
#### Tests
- add OIDC contract and polling tests - (ceef700) - containerscrew
#### Build system
- (**deps**) update Rust dependencies - (9314ba2) - containerscrew
#### Miscellaneous Chores
- (**deps**) bump the cargo-minor-patch group with 5 updates - (f3596d6) - dependabot[bot]

- - -

## v1.7.1 - 2026-10-20
#### Documentation
- document cog bump --patch in AGENTS.md - (f0cebcb) - containerscrew
- reword docstrings as code documentation in AGENTS.md - (17d91c6) - containerscrew
- reword AI-usage note: document the code - (af0ca07) - containerscrew
- align AI-usage note in README - (f6c38bc) - containerscrew
#### Build system
- (**deps**) update Cargo.lock - (8efecc5) - containerscrew
- (**deps**) raise minimum dependency versions - (c965869) - containerscrew
#### Continuous Integration
- (**security**) run cargo-audit directly - (8134657) - containerscrew
#### Refactoring
- (**aws**) use try_collect for paginators - (9e090bf) - containerscrew

- - -

## v1.7.0 - 2026-10-04
#### Features
- (**aws**) paginate accounts and roles - (607222a) - containerscrew
#### Documentation
- (**readme**) replace pre-commit with prek - (f9bb275) - containerscrew
- remove pagination limits and close roadmap item - (44344c5) - containerscrew
- document concurrency cap and 100 account limit - (fd9dc2d) - containerscrew
- update example-1 image - (67cf163) - containerscrew

- - -

## v1.6.0 - 2026-10-03
#### Features
- (**cli**) add --with-timestamp and tiny-tracing - (526584e) - containerscrew
- poll device auth, drop progress bar - (7def483) - containerscrew
#### Bug Fixes
- (**cog**) set v tag prefix - (7c5143f) - containerscrew
- (**deps**) drop legacy rustls from aws sdk - (271ad2f) - containerscrew
#### Documentation
- (**roadmap**) order items by priority - (84c4635) - containerscrew
- document polling and logging options - (9cd195a) - containerscrew
- add AGENTS.md and roadmap, update README - (5c8e7b3) - containerscrew
#### Build system
- (**install**) rewrite install script - (4ec65f1) - containerscrew
- pin toolchain and add rustfmt config - (d7a8bb2) - containerscrew
#### Continuous Integration
- replace workflows with a single pipeline - (74336af) - containerscrew
#### Refactoring
- use buffer_unordered, drop tokio spawn - (98808e6) - containerscrew
- remove semaphore and --workers flag - (dfcdf0f) - containerscrew
#### Miscellaneous Chores
- add cocogitto separator to changelog - (0e90d24) - containerscrew
- fix clippy warnings - (c5fa358) - containerscrew
- inline git pre-commit hook in cog.toml - (4511fb5) - containerscrew
- remove git-cliff config - (359368d) - containerscrew
- add cocogitto config and update hooks - (3cb5907) - containerscrew

- - -

## [1.3.0] - 2025-06-30

- Fix(cli): after help message

- Update README

- Doc and dev dependencies

- Fix: install.sh help message

- Move install.sh script to scripts/ folder

- Update console requirement from 0.15.11 to 0.16.0

Updates the requirements on [console](https://github.com/console-rs/console) to permit the latest version.

- [Release notes](https://github.com/console-rs/console/releases)
- [Changelog](https://github.com/console-rs/console/blob/main/CHANGELOG.md)
- [Commits](https://github.com/console-rs/console/compare/0.15.11...0.16.0)

---

updated-dependencies:

- dependency-name: console
  dependency-version: 0.16.0
  dependency-type: direct:production
  ...

Signed-off-by: dependabot[bot] <support@github.com>

- Merge pull request #12 from containerscrew/dependabot/cargo/console-0.16.0

Update console requirement from 0.15.11 to 0.16.0

- Feat: print device code & improve log

- Update pipeline dependencies

- Restore release pipeline

## [1.2.0] - 2025-06-11

- Feat(cli): help message package metadata

## [1.1.0] - 2025-06-11

- Changelog & update README

- Fix: install.sh script

- Fix installation script

- Fix: installation script arch

- Refactor: cli help flag

- Update Cargo.toml

- Update Cargo.toml to 1.1.0

## [1.0.0] - 2025-06-11

- Fix global variable in fish function

- Massive refactor

- Refactor(logger): logger format

- Refactor(utils): log info

- Refactor(main): log info

- Add lint pipeline

- Wip: pipelines

- Pipeline cache

- Pre-commit

- Merge pull request #8 from containerscrew/feat/v1.0.0

Massive refactor, new clean version v1.0.0

- Update aws-sdk-sso requirement from 0.39.0 to 1.72.0

---

updated-dependencies:

- dependency-name: aws-sdk-sso
  dependency-version: 1.72.0
  dependency-type: direct:production
  ...

Signed-off-by: dependabot[bot] <support@github.com>

- Merge pull request #9 from containerscrew/dependabot/cargo/aws-sdk-sso-1.72.0

Update aws-sdk-sso requirement from 0.39.0 to 1.72.0

- Update webbrowser requirement from 0.8.15 to 1.0.4

Updates the requirements on [webbrowser](https://github.com/amodm/webbrowser-rs) to permit the latest version.

- [Release notes](https://github.com/amodm/webbrowser-rs/releases)
- [Changelog](https://github.com/amodm/webbrowser-rs/blob/main/CHANGELOG.md)
- [Commits](https://github.com/amodm/webbrowser-rs/compare/v0.8.15...v1.0.4)

---

updated-dependencies:

- dependency-name: webbrowser
  dependency-version: 1.0.4
  dependency-type: direct:production
  ...

Signed-off-by: dependabot[bot] <support@github.com>

- Merge pull request #11 from containerscrew/dependabot/cargo/webbrowser-1.0.4

Update webbrowser requirement from 0.8.15 to 1.0.4

- Update aws-sdk-ssooidc requirement from 0.39.0 to 1.73.0

---

updated-dependencies:

- dependency-name: aws-sdk-ssooidc
  dependency-version: 1.73.0
  dependency-type: direct:production
  ...

Signed-off-by: dependabot[bot] <support@github.com>

- Merge pull request #10 from containerscrew/dependabot/cargo/aws-sdk-ssooidc-1.73.0

Update aws-sdk-ssooidc requirement from 0.39.0 to 1.73.0

- Fix: panic unwrap option

- Add example

- Add example-2

## [0.4.1] - 2023-11-19

- Update README

- Edit help message for --log-level flag

- Update version of Cargo.toml

## [0.4.0] - 2023-11-19

- Update README

- Change default workers&retries & info logging message

## [0.3.0] - 2023-11-18

- Fix cli --version flag, rename pipeline release

- Create new tag v0.3.0

## [0.2.0] - 2023-11-18

- Update README

- Fix install script

- Remove release-please in release pipeline

- Fix error messages

- Generate release notes in release pipeline

- Merge pull request #7 from containerscrew/fix/error-handling

Fix error messages

## [0.1.0] - 2023-11-18

- Initial commit

- Iniital commit, first BETA version v0.1.0

- Update README.md

- Update docs

- Update README.md and pre-commit config

- Create pipeline for Rust

- Add pipelines for test and release

- Fix rust version for release pipeline

- Set rust version + disable release pipeline

- Fix rust version

- Add platform information

- Implement concurrent async threads

- Feature: split main and async_main functions

- Add new console messages & testing release github action pipeline

- Merge pull request #1 from containerscrew/feature/multi-threadding

Multi threadding & refactor some console prints

- Fix release pipeline

- Testing only darwin release

- Refactoring pipeline for automatic release github deploy

- Trigger pipeline release

- Merge pull request #2 from containerscrew/feature/github-release

Feature/GitHub release

- Remove --locked flag in mac osx build

- Testing: add pipeline release when tags

- Implement semaphore to control number of concurrent threads (spawned tasks)

- Implementing config subcommand & refactor code

- Implement start subcommand

- Merge pull request #3 from containerscrew/implementing-config-subcommand

Implementing config&start subcommand

- Refactoring

- Merge pull request #4 from containerscrew/implementing-config-subcommand

Refactoring

- Adding new pipeline for coverage

- Testing coverage pipeline

- Testing rust release pipeline

- Testing

- Fix coverage pipeline

- Updating README & refactor release pipeline

- Testing release pipeline

- Setup release for linux

- Fix pipeline release

- Remove --locked flag when build

- Improve release pipeline & cargo fmt code

- Pre-commit update

- Add target for linux aarch64

- Fix warnings

- Testing with cross

- Wip

- Remove --offline flag when build

- Fix musl-tools

- Release pipeline step

- Package zip && upgrade cargo dependencies version

- Packaging binaries

- Merging to master

- Merge pull request #5 from containerscrew/feature/new-pipelines

Refactoring pipelines

- Update README

- Doctoc

- Add release-please

- Coverage pipeline only for main branch

- Modify codecoverage pipeline

- Create installation script + fix release pipeline

- Update install.sh script

- Pre-commit

- Update documentation, code warnings and logging

- Merge pull request #6 from containerscrew/latest_refactors

Latest refactors

<!-- generated by git-cliff -->
