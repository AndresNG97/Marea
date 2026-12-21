//! The part of Marea that is always there: plays the wallpaper and nothing else.
#![windows_subsystem = "windows"]

mod host;
mod playback;
mod scheduler;
mod stage;

use std::{fs::OpenOptions, io::Write, thread, time::Duration};

use marea_windows::{desktop, paths, process, system};

use host::Host;
use scheduler::Scheduler;
use stage::Stage;

const RETRY_AFTER: Duration = Duration::from_secs(2);

fn main() {
    let Some(_only_one) = process::claim_single_instance("MareaEngineInstance") else { return };
    desktop::use_real_pixels();
    system::prefer_efficiency();
    let host = match Host::new() {
        Ok(host) => host,
        Err(error) => return log(&error),
    };
    // A driver update or crash invalidates everything on the GPU: start over instead of dying.
    while let Err(error) = run(&host) {
        log(&error);
        thread::sleep(RETRY_AFTER);
    }
    desktop::repaint_desktop();
}

fn run(host: &Host) -> anyhow::Result<()> {
    let mut scheduler = Scheduler::new()?;
    let mut stage = Stage::new(paths::home())?;
    loop {
        let events = host.pump();
        if events.quit {
            return Ok(());
        }
        let wake_at = stage.step(&events)?;
        host.publish(stage.status(), stage.is_paused());
        scheduler.sleep_until(wake_at);
    }
}

fn log(error: &anyhow::Error) {
    let path = paths::home().join("engine.log");
    // Only the latest problems matter.
    let large = path.metadata().is_ok_and(|m| m.len() > 64 * 1024);
    if let Ok(mut file) = OpenOptions::new().create(true).write(true).truncate(large).append(!large).open(path) {
        let _ = writeln!(file, "{error:#}");
    }
}
