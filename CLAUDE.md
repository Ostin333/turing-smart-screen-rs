# Project rules

## Build output

Debug and release builds of this workspace take about 5 GB together. Separate build folders add up fast: they once grew to 70 GB.

- Use only the default `target/` folder at the workspace root, for the main session and every subagent.
- Never pass `--target-dir` or set `CARGO_TARGET_DIR`, and never run cargo with a target folder inside `crates/` or `apps/`.
- Run cargo from the workspace root. Use `-p <crate>` to build or test one crate.
- When parallel subagents need cargo, let them share `target/`: cargo waits for the lock on its own. If a subagent truly needs an isolated build, it removes that folder before it finishes.
- Release builds: `cargo build --release`, output in `target/release`.
- Before finishing a task, check the size of `target/`. If it is over 15 GB, run `cargo clean` and say so.

## Temporary files

- Scratch files, test copies of the installed app, screenshots and simulated-screen captures go to the session scratchpad or the system temp folder, never into the repository.
- Delete test copies and large temporary files when the task is done.
- Commit only source, themes, fonts, and the images the README uses (`docs/screenshots/`). Keep screenshots under 500 KB each.

## Commits

- Do not add `Co-Authored-By` or any other Claude attribution lines to commit messages or pull request descriptions.

## Themes

- Creating, porting or fixing a theme: follow `.claude/skills/theme-authoring/SKILL.md` and check every theme with `scripts/compare-theme.ps1` at 2x before calling it done.
