//! Tells the player when the game cannot go on. Without this a missing graphics driver looks like
//! nothing happening at all, as there is no console window on Windows.
use std::{
    backtrace::Backtrace,
    fs, panic,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
};

/// From now on a panic writes `folder/crash.log`, shows a message unless `quiet`, and ends the game.
pub fn install(folder: Option<PathBuf>, quiet: bool) {
    static BUSY: AtomicBool = AtomicBool::new(false);
    let print = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        print(info);
        // Other threads fall over once the first one is gone.
        if BUSY.swap(true, Ordering::SeqCst) {
            return;
        }
        let cause = info.to_string();
        let log = folder
            .as_deref()
            .and_then(|folder| write_log(folder, &cause));
        if !quiet {
            show(&message(&cause, log.as_deref()));
        }
        std::process::exit(101);
    }));
}

/// Tells why the game doesn't start.
pub fn refuse(cause: &str, quiet: bool) {
    eprintln!("{cause}");
    if !quiet {
        show(cause);
    }
}

fn write_log(folder: &Path, cause: &str) -> Option<PathBuf> {
    let path = folder.join("crash.log");
    let report = format!(
        "Learn to Fly 2 {} on {} {}\n{cause}\n\n{}\n",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        std::env::consts::ARCH,
        Backtrace::force_capture()
    );
    fs::create_dir_all(folder).ok()?;
    fs::write(&path, report).ok()?;
    Some(path)
}

fn message(cause: &str, log: Option<&Path>) -> String {
    // Words of Bevy's and wgpu's own messages.
    let graphics = ["GPU", "wgpu", "adapter", "surface"]
        .iter()
        .any(|word| cause.contains(word));
    let mut text = String::from(if graphics {
        "Learn to Fly 2 could not use the graphics card. Updating the graphics driver usually helps."
    } else {
        "Learn to Fly 2 ran into a problem and had to stop."
    });
    if let Some(log) = log {
        text += &format!("\n\nThe details are in {}", log.display());
    }
    text
}

/// A message box of the system, which needs no graphics driver.
#[cfg(windows)]
fn show(text: &str) {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn MessageBoxW(
            owner: *const std::ffi::c_void,
            text: *const u16,
            title: *const u16,
            kind: u32,
        ) -> i32;
    }
    const ERROR_ICON: u32 = 0x10;
    const IN_FRONT: u32 = 0x1_0000;
    let wide = |text: &str| -> Vec<u16> { text.encode_utf16().chain([0]).collect() };
    let (text, title) = (wide(text), wide("Learn to Fly 2"));
    // SAFETY: both strings end in a zero and live until the box is closed.
    unsafe {
        MessageBoxW(
            std::ptr::null(),
            text.as_ptr(),
            title.as_ptr(),
            ERROR_ICON | IN_FRONT,
        );
    }
}

/// Programs that show a message, with what comes before the text.
#[cfg(target_os = "macos")]
const BOXES: &[&[&str]] = &[&[
    "osascript",
    "-e",
    "on run words",
    "-e",
    "display alert \"Learn to Fly 2\" message (item 1 of words) as critical",
    "-e",
    "end run",
]];
#[cfg(not(any(windows, target_os = "macos")))]
const BOXES: &[&[&str]] = &[
    &[
        "zenity",
        "--error",
        "--title=Learn to Fly 2",
        "--no-markup",
        "--text",
    ],
    &["kdialog", "--title", "Learn to Fly 2", "--error"],
    &["xmessage"],
    &["notify-send", "Learn to Fly 2"],
];

/// A message box of the system, which needs no graphics driver.
#[cfg(not(windows))]
fn show(text: &str) {
    for command in BOXES {
        let mut program = std::process::Command::new(command[0]);
        if program.args(&command[1..]).arg(text).status().is_ok() {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_message_names_the_likely_cause_and_the_log() {
        let folder = std::env::temp_dir().join(format!("ltf2-crash-{}", std::process::id()));
        let cause = "panicked at renderer/mod.rs:308:\nUnable to find a GPU!";
        let log = write_log(&folder, cause).unwrap();
        assert!(fs::read_to_string(&log).unwrap().contains(cause));
        let text = message(cause, Some(&log));
        assert!(text.contains("graphics driver") && text.ends_with("crash.log"));
        assert!(!message("index out of bounds", None).contains("graphics"));
        fs::remove_dir_all(&folder).unwrap();
    }
}
