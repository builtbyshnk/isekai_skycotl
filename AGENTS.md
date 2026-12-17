# AGENTS.md

Behavioral guidelines to reduce common LLM coding mistakes.

## 1. Think Before Coding

**Don't assume. Don't hide confusion. Surface tradeoffs.**

Before implementing:
- State your assumptions explicitly. If uncertain, ask.
- If multiple interpretations exist, present them - don't pick silently.
- If a simpler approach exists, say so. Push back when warranted.
- If something is unclear, stop. Name what's confusing. Ask.

## 2. Simplicity First

**Minimum code that solves the problem. Nothing speculative.**

- No features beyond what was asked.
- No abstractions for single-use code.
- No "flexibility" or "configurability" that wasn't requested.
- No error handling for impossible scenarios.
- If you write 200 lines and it could be 50, rewrite it.

Ask yourself: "Would a senior engineer say this is overcomplicated?" If yes, simplify.

## 3. Surgical Changes

**Touch only what you must. Clean up only your own mess.**

When editing existing code:
- Don't "improve" adjacent code, comments, or formatting.
- Don't refactor things that aren't broken.
- Match existing style, even if you'd do it differently.
- If you notice unrelated dead code, mention it - don't delete it.

When your changes create orphans:
- Remove imports/variables/functions that YOUR changes made unused.
- Don't remove pre-existing dead code unless asked.

The test: Every changed line should trace directly to the user's request.

## 4. Goal-Driven Execution

**Define success criteria. Loop until verified.**

Transform tasks into verifiable goals:
- "Add validation" -> "Write tests for invalid inputs, then make them pass"
- "Fix the bug" -> "Write a test that reproduces it, then make it pass"
- "Refactor X" -> "Ensure tests pass before and after"

For multi-step tasks, state a brief plan:
```
1. [Step] -> verify: [check]
2. [Step] -> verify: [check]
3. [Step] -> verify: [check]
```

Strong success criteria let you loop independently. Weak criteria ("make it work") require constant clarification.

## Project

Isekai is a native desktop app for Sky: Children of the Light, built in Rust with `gpui` and `gpui-kit` (`gpui-component`).

## Platform Support

Isekai is developed and maintained for Windows, macOS, and Linux.

- Preserve behavior across all three platforms when making changes.
- Keep platform-specific code explicitly guarded and retain a fallback when practical.
- Treat window management, transparency, shortcuts, paths, packaging, and system integration as cross-platform concerns.
- Verify platform-specific fixes on the affected operating system and run the shared checks for every change.

## Commands

- Format check: `cargo fmt --all -- --check`
- Lint: `cargo clippy --all-targets -- -D warnings`
- Run tests: `cargo test --all-targets`
- Build app: `cargo build`
- Run desktop app: `cargo run`
- Regenerate SkyGame data (`assets/data/selected-data.json`): `bun run skygame-data`

## Structure

- `src/main.rs` is the desktop application entry point and window/HTTP setup.
- `src/theme.rs`, `src/assets.rs`, and `src/desktop.rs` handle OKLCH theming, embedded assets, system tray, notifications, and global hotkeys.
- `src/domain/` contains core Sky time, shard, event, SkyGame-Data, planner, settings, i18n, Discord RPC, and process monitoring logic.
- `src/ui/` contains the `gpui` / `gpui-kit` app shell, sidebar, overlay window, shared widgets, and pages (`src/ui/pages/`).
- `assets/` contains embedded data (`assets/data/selected-data.json`), 16 i18n JSON files (`assets/i18n/`), icons, and images.
- `docs/` contains the static website.
- `workers/` contains the Cloudflare Worker backend.

## UI Rules

- Prefer `gpui-kit` / `gpui-component` primitives (`Switch`, `Slider`, `Select`, `Input`, `TabBar`, `Sidebar`, `Tooltip`, `TextView`) and shared helpers in `src/ui/components.rs` before adding custom chrome.
- Derive colors from `gpui_kit::component::ActiveTheme::theme(cx)` and OKLCH tokens in `src/theme.rs` rather than hardcoding hex colors.
- Use `gpui_kit::assets::IconName` Lucide icons consistently with the existing app.
- Avoid unrelated refactors and preserve user changes.

## Verification

After code changes, run `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --all-targets`, and `cargo build`.
