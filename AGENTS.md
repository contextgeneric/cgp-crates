# AGENTS.md: CGP's standalone crates

Follow these rules for every change to this repository. Read [README.md](README.md) for what the
crates are and their checks, and [sibling-projects.md](sibling-projects.md) for the related
repositories.

## Universal rules

These rules hold in every CGP repository. The
[knowledge base's AGENTS.md](https://github.com/contextgeneric/cgp-knowledge-base/blob/main/AGENTS.md)
holds their canonical wording: read it first, and change a rule there before updating this block:

- Learn CGP and its tools from the `/cgp` skill and the knowledge base; never restate them in this
  file.
- Prefer the local sibling checkout when reading another project.
- Write a cross-project link as a GitHub URL on `main`.
- Name official release versions only, never a pre-release.
- Commit only when the user explicitly asks, on the current branch.
- Verify a claim against the source before writing it.
- Keep every view of the same truth in sync in the same change.
- Ask the user when a decision is ambiguous.
- Apply point-first writing to internal prose, and natural writing to public-facing documents
  such as READMEs, using the optional `/point-first-writing` skill when it is available.

## Orient before any task

Read what a task touches in the skill, the knowledge base, and `cgp` before changing the code:

- Invoke the `/cgp` skill before reading, writing, reviewing, or debugging CGP code, and re-invoke it
  when you move into an unfamiliar construct.
- Read the `cgp` source behind each CGP item a crate here uses, from the local checkout at `../cgp`.
- Load the optional `/point-first-writing` skill, when it is available, before editing Markdown or
  inline comments.

## Layout

The repository is one Cargo workspace, with a directory per family of crates:

- Put each crate in its family's directory under `crates/`, such as `crates/error/` for the error
  backends and `crates/log/` for the logging backends.
- Put an end-to-end test crate, which runs a crate against its library's real implementations, under
  `crates/tests/`, so a published crate does not take those implementations even as a
  dev-dependency.
- Put tests that run several crates of a family together in an unpublished crate under
  `crates/tests/` too, as `cgp-error-tests` does.
- Mark a test-only crate `publish = false`.

## Code rules

Each crate depends on `cgp` and on the one library it serves, through the workspace:

- Declare every dependency once in `[workspace.dependencies]` and reference it with
  `{ workspace = true }`.
- Add a `///` to every public item, and keep inline docs brief.
- Keep tests out of `src/`; a crate's tests live in its `tests/` directory.
- Run the checks that [the CI workflow](.github/workflows/tests.yml) lists before committing.

## Sibling projects

The crates here depend on `cgp`, so a change to what they use there reaches them:

- Keep the code dependency one-way: no `cgp` crate may depend on a crate here.
- Build against a local `cgp` change through a `--config` patch of the workspace's Git source, as
  `--config "patch.'https://github.com/contextgeneric/cgp'.cgp.path='../cgp/crates/main/cgp'"` run
  from the repository's root, and keep the patched `Cargo.lock` out of commits.
