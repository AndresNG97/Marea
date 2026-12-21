//! Drives the real app without a window. These use the network, Steam and the graphics card, so they
//! only run on request, with `MAREA_HOME` pointing at a disposable library:
//! `cargo test --profile quick -p marea -- --ignored <name>`. Pictures of every step go to `MAREA_HOME/shots`.

use std::{
    cell::RefCell,
    rc::Rc,
    thread,
    time::{Duration, Instant},
};

use egui::{Event, Key, Modifiers, PointerButton, Pos2, pos2, vec2};
use egui_kittest::Harness;
use marea_core::settings::Settings;
use marea_windows::{desktop, paths};

use crate::{app::App, pages::Page};

struct Robot {
    harness: Harness<'static>,
    app: Rc<RefCell<Option<App>>>,
}

impl Robot {
    fn open(page: Page) -> Self {
        assert!(std::env::var_os("MAREA_HOME").is_some(), "never on the user's own library");
        desktop::use_real_pixels();
        let app: Rc<RefCell<Option<App>>> = Rc::default();
        let shown = app.clone();
        let harness = Harness::builder().with_size(vec2(1180.0, 760.0)).wgpu().build_ui(move |ui| {
            let mut slot = shown.borrow_mut();
            // Fonts set during a pass exist from the next one on.
            match slot.as_mut() {
                Some(app) => app.draw(ui),
                None => *slot = Some(App::new(ui.ctx(), page)),
            }
        });
        let mut robot = Self { harness, app };
        robot.wait(1.0);
        robot
    }

    fn wait(&mut self, seconds: f32) {
        let start = Instant::now();
        while start.elapsed().as_secs_f32() < seconds {
            self.harness.step();
            thread::sleep(Duration::from_millis(15));
        }
    }

    fn until(&mut self, limit: u64, what: &str, done: impl Fn(&App) -> bool) {
        let start = Instant::now();
        while !self.app.borrow().as_ref().is_some_and(&done) {
            assert!(start.elapsed().as_secs() < limit, "{what} never happened; notice: {:?}", self.look(|a| a.shared.notice_text().map(str::to_owned)));
            self.wait(0.1);
        }
    }

    fn look<T>(&self, question: impl FnOnce(&App) -> T) -> T {
        question(self.app.borrow().as_ref().unwrap())
    }

    fn press(&mut self, at: Pos2, button: PointerButton) {
        self.harness.event(Event::PointerMoved(at));
        self.wait(0.1);
        for pressed in [true, false] {
            self.harness.event(Event::PointerButton { pos: at, button, pressed, modifiers: Modifiers::NONE });
            // Every step counts as a quarter of a second: more than one would be a long press.
            self.harness.step();
        }
        self.wait(0.3);
    }

    fn click(&mut self, x: f32, y: f32) {
        self.press(pos2(x, y), PointerButton::Primary);
    }

    fn type_and_enter(&mut self, text: &str) {
        self.harness.event(Event::Text(text.into()));
        self.wait(0.1);
        self.harness.key_press(Key::Enter);
        self.wait(0.1);
    }

    fn shot(&mut self, name: &str) {
        let folder = paths::home().join("shots");
        std::fs::create_dir_all(&folder).unwrap();
        let picture = self.harness.render().unwrap();
        image::RgbaImage::from_raw(picture.width(), picture.height(), picture.into_raw()).unwrap().save(folder.join(format!("{name}.png"))).unwrap();
    }
}

#[test]
#[ignore = "network"]
fn search_and_download() {
    let mut robot = Robot::open(Page::Explore);
    robot.wait(2.0);
    robot.click(1040.0, 69.0);
    robot.type_and_enter("sunset");
    robot.wait(3.0);
    robot.shot("explore-1-search");
    robot.click(380.0, 270.0);
    robot.wait(2.0);
    robot.shot("explore-2-detail");
    let before = robot.look(|a| a.shared.wallpapers.len());
    // The second button is the small version.
    robot.click(530.0, 578.0);
    robot.wait(0.3);
    robot.shot("explore-3-downloading");
    robot.until(60, "the download", |a| a.shared.wallpapers.len() == before + 1);
    robot.wait(0.5);
    robot.shot("explore-4-done");
}

#[test]
#[ignore = "network"]
fn workshop() {
    let mut robot = Robot::open(Page::Steam);
    robot.click(404.0, 129.0);
    robot.wait(4.0);
    robot.shot("workshop");
}

#[test]
#[ignore = "opens Wallpaper Engine"]
fn cancelling_a_recording_leaves_nothing() {
    let mut robot = Robot::open(Page::Steam);
    robot.click(690.0, 250.0);
    robot.until(40, "the recording", |a| a.shared.jobs.current().is_some_and(|j| j.progress().is_some()));
    robot.wait(1.0);
    robot.shot("record-1-running");
    robot.look(|a| a.shared.jobs.current().unwrap().cancel());
    robot.until(20, "the cancellation", |a| a.shared.jobs.current().is_none());
    robot.wait(0.3);
    robot.shot("record-2-cancelled");
    let hidden = std::fs::read_dir(paths::library()).unwrap().flatten().filter(|e| e.file_name().to_string_lossy().starts_with('.')).count();
    assert_eq!(hidden, 0);
}

#[test]
#[ignore = "changes the desktop"]
fn assign_and_delete() {
    let mut robot = Robot::open(Page::Library);
    robot.shot("library-1");
    robot.click(610.0, 131.0); // second monitor
    robot.click(386.0, 320.0); // first card
    robot.wait(1.0);
    robot.shot("library-2-assigned");
    assert_eq!(robot.look(|a| a.shared.settings.monitors.len()), 1);
    robot.press(pos2(386.0, 320.0), PointerButton::Secondary);
    robot.shot("library-3-menu");
    let doomed = robot.look(|a| a.shared.wallpapers[0].clone());
    robot.app.borrow_mut().as_mut().unwrap().shared.deleting = Some(doomed.clone());
    robot.harness.key_press(Key::Escape);
    robot.wait(0.3);
    robot.app.borrow_mut().as_mut().unwrap().shared.deleting = Some(doomed.clone());
    robot.wait(0.4);
    robot.shot("library-4-confirm");
    robot.app.borrow_mut().as_mut().unwrap().shared.delete(&doomed);
    robot.wait(1.0);
    robot.shot("library-5-deleted");
    assert!(robot.look(|a| a.shared.settings.monitors.is_empty() && !a.shared.library.folder(&doomed.id).exists()));
}

#[test]
#[ignore = "pictures only"]
fn settings() {
    let mut robot = Robot::open(Page::Settings);
    robot.shot("settings-1");
    assert_eq!(robot.look(|a| a.shared.settings.max_fps), Some(60));
    robot.click(795.0, 371.0); // the smallest limit
    robot.shot("settings-2-limited");
    assert_eq!(robot.look(|a| Settings::load(&a.shared.home).max_fps), Some(15));
}

/// The picture of the README. It describes no real computer: one ordinary monitor and nothing else.
#[test]
#[ignore = "pictures only"]
fn readme_picture() {
    let mut robot = Robot::open(Page::Library);
    {
        let mut app = robot.app.borrow_mut();
        let shared = &mut app.as_mut().unwrap().shared;
        shared.monitors.truncate(1);
        shared.autostart = true;
    }
    robot.wait(1.5);
    // Notices carry folders of this computer.
    assert_eq!(robot.look(|a| a.shared.notice_text().map(str::to_owned)), None);
    robot.shot("readme");
}
