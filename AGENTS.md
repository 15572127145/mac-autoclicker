# agents.md

notes for assistants working in this repo.

## what this is

a single-binary macOS autoclicker. `src/main.rs` is the whole thing: clap cli, then a loop posting `CGEvent` mouse down/up pairs at the current cursor location via `core-graphics`.

## build / check

- only compiles for macOS (`compile_error!` elsewhere). on linux, typecheck with `rustup target add aarch64-apple-darwin && cargo check --target aarch64-apple-darwin`.
- `cargo fmt --check` before committing.

## gotchas

- `core-graphics` exposes event fields on `EventField`, not `CGEventField` (that's just a `u32` alias).
- clicks are posted at `CGEventTapLocation::HID`. don't switch to `Session`; some apps ignore it.
- no accessibility permission means events are silently dropped, not an error.
