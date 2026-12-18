# mac-autoclicker

tiny cli autoclicker for macOS, written in rust. posts real quartz mouse events, so the clicks work in any app.

## build

needs rust and the xcode command line tools (for the linker).

```sh
cargo build --release
# binary at target/release/autoclicker
```

## usage

```sh
./autoclicker                       # left click every 100ms until ctrl-c
./autoclicker -i 50 -c 20           # 20 left clicks, 50ms apart
./autoclicker -b right -d 5         # right click, 5s to move the cursor
./autoclicker --double -i 500       # double click every 500ms
```

| flag | default | description |
| --- | --- | --- |
| `-i, --interval <ms>` | `100` | delay between click cycles |
| `-b, --button <left\|right\|middle>` | `left` | mouse button |
| `-c, --count <n>` | `0` | number of cycles, `0` means until ctrl-c |
| `-d, --delay <secs>` | `3` | wait before starting |
| `--double` | off | double-click each cycle |

clicks happen wherever the cursor is at the time of the click.

## permissions

macOS drops synthetic input unless the process has accessibility access.

open system settings -> privacy & security -> accessibility, and enable your terminal app (terminal, iterm2, ghostty, ...) or the `autoclicker` binary itself.

if clicks do nothing, that permission is almost always the reason.

## notes

- `--double` counts as one cycle. click state 1 then 2 is posted 40ms apart.
- ctrl-c exits immediately, there is no cleanup to do.
- only builds on macOS.
