#[cfg(not(target_os = "macos"))]
compile_error!("mac-autoclicker only builds for macOS");

use clap::{Parser, ValueEnum};
use core_graphics::event::{CGEvent, CGEventTapLocation, CGEventType, CGMouseButton, EventField};
use core_graphics::event_source::{CGEventSource, CGEventSourceStateID};
use core_graphics::geometry::CGPoint;
use std::process::ExitCode;
use std::thread;
use std::time::Duration;

#[derive(Parser)]
#[command(name = "autoclicker", version, about = "Tiny autoclicker for macOS")]
struct Cli {
    /// delay between clicks in milliseconds
    #[arg(short, long, default_value_t = 100, value_parser = clap::value_parser!(u64).range(1..))]
    interval: u64,

    /// mouse button to click
    #[arg(short, long, value_enum, default_value_t = Button::Left)]
    button: Button,

    /// number of click cycles, 0 = until ctrl-c
    #[arg(short, long, default_value_t = 0)]
    count: u64,

    /// seconds to wait before clicking
    #[arg(short, long, default_value_t = 3)]
    delay: u64,

    /// double-click each cycle
    #[arg(long)]
    double: bool,
}

#[derive(Clone, Copy, ValueEnum)]
enum Button {
    Left,
    Right,
    Middle,
}

struct ButtonSpec {
    down: CGEventType,
    up: CGEventType,
    button: CGMouseButton,
    number: i64,
}

impl Button {
    fn spec(self) -> ButtonSpec {
        match self {
            Button::Left => ButtonSpec {
                down: CGEventType::LeftMouseDown,
                up: CGEventType::LeftMouseUp,
                button: CGMouseButton::Left,
                number: 0,
            },
            Button::Right => ButtonSpec {
                down: CGEventType::RightMouseDown,
                up: CGEventType::RightMouseUp,
                button: CGMouseButton::Right,
                number: 1,
            },
            Button::Middle => ButtonSpec {
                down: CGEventType::OtherMouseDown,
                up: CGEventType::OtherMouseUp,
                button: CGMouseButton::Center,
                number: 2,
            },
        }
    }
}

fn click(source: &CGEventSource, spec: &ButtonSpec, point: CGPoint, state: i64) -> Result<(), ()> {
    for ty in [spec.down, spec.up] {
        let event = CGEvent::new_mouse_event(source.clone(), ty, point, spec.button)?;
        event.set_integer_value_field(EventField::MOUSE_EVENT_CLICK_STATE, state);
        event.set_integer_value_field(EventField::MOUSE_EVENT_BUTTON_NUMBER, spec.number);
        event.post(CGEventTapLocation::HID);
    }
    Ok(())
}

fn cursor_position(source: &CGEventSource) -> Result<CGPoint, ()> {
    CGEvent::new(source.clone()).map(|event| event.location())
}

fn run(cli: Cli) -> Result<(), ()> {
    let source = CGEventSource::new(CGEventSourceStateID::CombinedSessionState)?;
    let spec = cli.button.spec();

    if cli.delay > 0 {
        println!("starting in {}s, ctrl-c to stop", cli.delay);
        thread::sleep(Duration::from_secs(cli.delay));
    }

    let interval = Duration::from_millis(cli.interval);
    let mut done = 0u64;

    while cli.count == 0 || done < cli.count {
        let point = cursor_position(&source)?;
        click(&source, &spec, point, 1)?;

        if cli.double {
            thread::sleep(Duration::from_millis(40));
            let point = cursor_position(&source)?;
            click(&source, &spec, point, 2)?;
        }

        done += 1;
        if cli.count != 0 && done >= cli.count {
            break;
        }
        thread::sleep(interval);
    }

    Ok(())
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    if run(cli).is_ok() {
        ExitCode::SUCCESS
    } else {
        eprintln!("error: could not create or post mouse events");
        ExitCode::FAILURE
    }
}
