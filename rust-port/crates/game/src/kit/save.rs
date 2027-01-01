//! Reading and writing the save in the player's data folder.
use bevy::prelude::*;
use chrono::{Datelike, Timelike};
use game_core::meta::{
    Game, SaveFile, Timestamp, options::KeyCode as FlashKey, save::SAVE_VERSION,
};
use std::{
    fs, io,
    io::Write,
    path::{Path, PathBuf},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use super::{
    Session,
    art::{Picture, info},
    button::{Clicked, Modal, button},
    stage::{at, layer, rel},
    text::Label,
};

const FILE: &str = "save.json";
const LOCK: &str = "running.lock";

/// Where the save goes. `None` keeps everything in memory.
#[derive(Resource, Clone, Debug)]
pub struct Storage(pub Option<PathBuf>);

impl Storage {
    /// The data folder of the current user, e.g. `~/Library/Application Support/Learn-to-Fly-2`.
    pub fn for_player() -> Self {
        let folders = directories::ProjectDirs::from("", "", "Learn to Fly 2");
        Self(folders.map(|folders| folders.data_dir().to_owned()))
    }
}

/// Keeps a second copy of the game away from the save for as long as the app lives. The system
/// releases it even after a crash.
#[derive(Resource)]
pub struct Claim {
    _lock: fs::File,
}

/// What [`claim`] found.
pub enum Claimed {
    /// Insert the claim into the app, if there is one. Without it the game still runs: the folder
    /// may be on a disk that knows no locks.
    Free(Option<Claim>),
    AlreadyRunning,
}

/// Takes the save in `storage` for this process.
pub fn claim(storage: &Storage) -> Claimed {
    let Some(folder) = &storage.0 else {
        return Claimed::Free(None);
    };
    let file = fs::create_dir_all(folder).and_then(|()| {
        // Not emptied: Windows may refuse that while the other copy holds the lock.
        fs::OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(false)
            .open(folder.join(LOCK))
    });
    let locked = file.and_then(|file| match file.try_lock() {
        Ok(()) => Ok(Some(file)),
        Err(fs::TryLockError::WouldBlock) => Ok(None),
        Err(fs::TryLockError::Error(error)) => Err(error),
    });
    match locked {
        Ok(Some(file)) => Claimed::Free(Some(Claim { _lock: file })),
        Ok(None) => Claimed::AlreadyRunning,
        Err(error) => {
            eprintln!("can't lock {}: {error}", folder.display());
            Claimed::Free(None)
        }
    }
}

/// Makes `app` nothing but a message that the game already runs.
pub fn already_running(app: &mut App) {
    let notice = "Learn to Fly 2 is already running. Close the other window first.";
    println!("{notice}");
    app.insert_resource(Storage(None))
        .insert_resource(Notice(notice.to_owned()))
        .add_systems(
            Update,
            (|mut exit: MessageWriter<AppExit>| {
                exit.write(AppExit::Success);
            })
            .run_if(not(super::modal_open).and_then(not(resource_exists::<Notice>))),
        );
}

/// What a start found on disk.
#[derive(Debug, Default, PartialEq)]
struct Loaded {
    save: SaveFile,
    /// Something the player has to know.
    notice: Option<String>,
    /// The file may be as good as new and must stay as it is.
    read_only: bool,
}

impl Loaded {
    fn problem(notice: String, read_only: bool) -> Self {
        let mut save = SaveFile::default();
        // The file may have them off, and then the game must not go online by itself.
        save.profile.options.auto_update = false;
        Self {
            save,
            notice: Some(notice),
            read_only,
        }
    }

    fn unreadable() -> Self {
        let notice = "Your save can't be read. It is left alone, and this time nothing will be \
                      saved.";
        Self::problem(notice.to_owned(), true)
    }
}

/// Reads the save. A damaged one is renamed, so that nothing overwrites it.
fn load(folder: &Path) -> Loaded {
    let path = folder.join(FILE);
    let bytes = match read_patiently(&path) {
        Ok(Some(bytes)) => bytes,
        Ok(None) => return Loaded::default(),
        Err(error) => {
            error!("can't read {}: {error}", path.display());
            return Loaded::unreadable();
        }
    };
    match serde_json::from_slice(&bytes) {
        Ok(save) => Loaded { save, ..default() },
        Err(error) if version(&bytes).is_some_and(|version| version > SAVE_VERSION) => {
            warn!("{}: {error}", path.display());
            let notice = "Your save was made by a newer version of the game. Update to continue it. \
                          This time, nothing will be saved.";
            Loaded::problem(notice.to_owned(), true)
        }
        Err(error) => {
            error!("{} is damaged: {error}", path.display());
            set_aside(&path)
        }
    }
}

/// A virus scanner or a backup may hold the file for a moment. `None` if there is no file.
fn read_patiently(path: &Path) -> io::Result<Option<Vec<u8>>> {
    let mut tries = 0;
    loop {
        tries += 1;
        match fs::read(path) {
            Ok(bytes) => return Ok(Some(bytes)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) if tries == 5 => return Err(error),
            Err(_) => std::thread::sleep(Duration::from_millis(100)),
        }
    }
}

/// The version of a save whose other contents may not be understood.
fn version(bytes: &[u8]) -> Option<u32> {
    let save: serde_json::Value = serde_json::from_slice(bytes).ok()?;
    save.get("version")?.as_u64()?.try_into().ok()
}

fn set_aside(path: &Path) -> Loaded {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |time| time.as_secs());
    let name = format!("save-damaged-{seconds}.json");
    match fs::rename(path, path.with_file_name(&name)) {
        Ok(()) => Loaded::problem(
            format!(
                "Your save could not be read. It was kept as {name}, and you start afresh, with \
                 automatic updates off."
            ),
            false,
        ),
        Err(error) => {
            error!("can't rename {}: {error}", path.display());
            Loaded::unreadable()
        }
    }
}

/// Writes a new file and moves it over the old one, so that a crash leaves one or the other.
fn write(folder: &Path, save: &SaveFile) -> io::Result<()> {
    fs::create_dir_all(folder)?;
    let temporary = folder.join("save.json.tmp");
    let mut file = fs::File::create(&temporary)?;
    file.write_all(&serde_json::to_vec_pretty(save)?)?;
    file.sync_all()?;
    fs::rename(&temporary, folder.join(FILE))
}

fn now() -> Timestamp {
    let now = chrono::Local::now();
    Timestamp {
        year: now.year().clamp(0, i32::from(u16::MAX)) as u16,
        month: now.month() as u8,
        day: now.day() as u8,
        hour: now.hour() as u8,
        minute: now.minute() as u8,
    }
}

pub(super) fn plugin(app: &mut App) {
    let folder = app.world().resource::<Storage>().0.clone();
    let loaded = folder.as_deref().map(load).unwrap_or_default();
    let mut unwritten = Unwritten::new(folder.clone().filter(|_| !loaded.read_only));
    if let Some(notice) = loaded.notice {
        // So that the options are the same the next time.
        unwritten.save = Some(loaded.save.clone());
        app.insert_resource(Notice(notice));
    }
    // Demo games are the same each time.
    let seed = folder.as_ref().map_or(7, |_| {
        let now = SystemTime::now().duration_since(UNIX_EPOCH);
        now.map_or(1, |time| time.as_nanos() as u64)
    });
    app.insert_resource(Session(Game::new(loaded.save, seed)))
        .insert_resource(unwritten)
        .add_systems(
            Update,
            show_notice.run_if(resource_exists::<Notice>.and_then(not(super::modal_open))),
        )
        .add_systems(First, tell_time)
        .add_systems(Last, save_when_asked);
}

/// Something the player has to know. It is shown once, as soon as no other window is open.
#[derive(Resource)]
pub struct Notice(pub String);

#[derive(Component)]
struct NoticeWindow;

fn show_notice(mut commands: Commands, notice: Res<Notice>) {
    commands.remove_resource::<Notice>();
    let dialog = info("ui/dialog.png");
    let text = dialog.text_box("/text");
    commands
        .spawn((
            NoticeWindow,
            Modal,
            Picture::new("ui/dialog.png"),
            at(160.0, 150.0, layer::OPTIONS),
        ))
        .with_children(|window| {
            if let Some(text) = text {
                window.spawn(Label::in_box(&text, notice.0.clone()));
            }
            let (picture, hotspot, frames) = button("ui/button-done.png");
            window
                .spawn((
                    picture,
                    hotspot.key(FlashKey(13)),
                    frames,
                    rel(110.0, 118.0, 1.0),
                ))
                .observe(
                    |_: On<Clicked>,
                     mut commands: Commands,
                     windows: Query<Entity, With<NoticeWindow>>| {
                        for window in &windows {
                            commands.entity(window).despawn();
                        }
                    },
                );
        });
}

fn tell_time(time: Res<Time<Real>>, mut session: ResMut<Session>, mut next: Local<f32>) {
    let elapsed = time.elapsed_secs();
    if elapsed >= *next {
        *next = elapsed + 5.0;
        session.set_clock(now());
    }
}

/// The state that still has to go to disk. Writes it at the latest when it is dropped, which is
/// also what happens when macOS ends the game with Cmd+Q.
#[derive(Resource, Default)]
pub struct Unwritten {
    /// `None` if this run keeps nothing.
    folder: Option<PathBuf>,
    save: Option<SaveFile>,
    /// No writing before this time.
    next: Duration,
    /// The last try failed.
    failing: bool,
}

impl Unwritten {
    /// A slider asks for a save with each step.
    const PAUSE: Duration = Duration::from_secs(1);
    const RETRY_AFTER: Duration = Duration::from_secs(3);

    fn new(folder: Option<PathBuf>) -> Self {
        let mut unwritten = Self::default();
        unwritten.folder = folder;
        unwritten
    }

    /// Returns true if saving stopped working just now.
    fn write(&mut self, now: Duration) -> bool {
        if now < self.next {
            return false;
        }
        let (Some(folder), Some(save)) = (&self.folder, &self.save) else {
            self.save = None;
            return false;
        };
        let result = write(folder, save);
        let was_failing = std::mem::replace(&mut self.failing, result.is_err());
        if let Err(error) = result {
            self.next = now + Self::RETRY_AFTER;
            if !was_failing {
                error!("can't save to {}: {error}", folder.display());
            }
            return !was_failing;
        }
        if was_failing {
            info!("saving works again");
        }
        self.save = None;
        self.next = now + Self::PAUSE;
        false
    }

    /// There is no next time, so it insists.
    fn write_at_the_end(&mut self) {
        for tries_left in (0..5).rev() {
            self.next = Duration::ZERO;
            self.write(Duration::ZERO);
            if self.save.is_none() {
                return;
            }
            if tries_left > 0 {
                std::thread::sleep(Duration::from_millis(200));
            }
        }
        // `drop` need not try again.
        self.save = None;
    }
}

impl Drop for Unwritten {
    fn drop(&mut self) {
        self.write_at_the_end();
    }
}

fn save_when_asked(
    mut commands: Commands,
    time: Res<Time<Real>>,
    mut session: ResMut<Session>,
    mut unwritten: ResMut<Unwritten>,
    mut exits: MessageReader<AppExit>,
) {
    if session.bypass_change_detection().take_save_request() {
        unwritten.save = Some(session.save_file());
    }
    if exits.read().count() > 0 {
        unwritten.write_at_the_end();
    } else if unwritten.write(time.elapsed()) {
        let notice = "Your progress could not be saved. The game keeps trying. Maybe the disk is \
                      full or protected?";
        commands.insert_resource(Notice(notice.to_owned()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let path = std::env::temp_dir().join(format!("ltf2-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&path);
            Self(path)
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_save_comes_back() {
        let folder = Folder::new("roundtrip");
        assert_eq!(load(&folder.0).save, SaveFile::default());
        let mut save = SaveFile::default();
        save.profile.points = 1234;
        write(&folder.0, &save).unwrap();
        save.profile.points = 1300;
        write(&folder.0, &save).unwrap();
        assert_eq!(load(&folder.0), Loaded { save, ..default() });
        assert_eq!(fs::read_dir(&folder.0).unwrap().count(), 1);
    }

    #[test]
    fn a_damaged_save_is_kept_and_the_game_starts() {
        let folder = Folder::new("damaged");
        fs::create_dir_all(&folder.0).unwrap();
        fs::write(folder.0.join(FILE), b"{\"version\": 1, \"profi").unwrap();
        let mut expected = SaveFile::default();
        expected.profile.options.auto_update = false;
        assert_eq!(load(&folder.0).save, expected);
        let kept: Vec<_> = fs::read_dir(&folder.0)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        assert_eq!(kept.len(), 1);
        assert!(kept[0].starts_with("save-damaged-"));
    }

    #[test]
    fn only_one_copy_gets_the_save() {
        let folder = Folder::new("lock");
        let storage = Storage(Some(folder.0.clone()));
        let Claimed::Free(Some(first)) = claim(&storage) else {
            panic!("a fresh folder is free");
        };
        assert!(matches!(claim(&storage), Claimed::AlreadyRunning));
        drop(first);
        assert!(matches!(claim(&storage), Claimed::Free(Some(_))));
        // Demo games have no folder and leave no trace.
        assert!(matches!(claim(&Storage(None)), Claimed::Free(None)));
    }

    fn points(points: i64) -> Option<SaveFile> {
        let mut save = SaveFile::default();
        save.profile.points = points;
        Some(save)
    }

    #[test]
    fn a_dragged_slider_writes_once_a_second_and_at_the_end() {
        let folder = Folder::new("slider");
        let mut unwritten = Unwritten::new(Some(folder.0.clone()));
        let mut written = Vec::new();
        for frame in 0..150 {
            unwritten.save = points(frame);
            assert!(!unwritten.write(Duration::from_secs_f64(frame as f64 / 60.0)));
            if unwritten.save.is_none() {
                written.push(load(&folder.0).save.profile.points);
            }
        }
        assert_eq!(written, [0, 60, 120]);
        drop(unwritten);
        assert_eq!(load(&folder.0).save.profile.points, 149);
    }

    #[test]
    fn a_failed_save_is_told_once_and_tried_again() {
        let folder = Folder::new("retry");
        // A file where the folder should be.
        fs::write(&folder.0, "").unwrap();
        let data = folder.0.join("data");
        let mut unwritten = Unwritten::new(Some(data.clone()));
        unwritten.save = points(5);
        assert!(unwritten.write(Duration::ZERO));
        assert!(!unwritten.write(Duration::from_secs(4)));
        assert!(unwritten.save.is_some());
        fs::remove_file(&folder.0).unwrap();
        unwritten.write(Duration::from_secs(5));
        assert!(unwritten.save.is_some(), "it waits a little first");
        unwritten.write(Duration::from_secs(7));
        assert!(unwritten.save.is_none());
        assert_eq!(load(&data).save.profile.points, 5);
    }

    #[test]
    fn what_is_pending_is_written_in_the_last_frame() {
        let folder = Folder::new("exit");
        let mut app = App::new();
        let mut unwritten = Unwritten::new(Some(folder.0.clone()));
        // As just after another save.
        unwritten.next = Duration::from_secs(99);
        app.insert_resource(unwritten)
            .init_resource::<Time<Real>>()
            .insert_resource(Session(Game::new(SaveFile::default(), 1)))
            .add_systems(Last, save_when_asked)
            // Closing the window ends the app after the frame in which this is written.
            .add_systems(
                Update,
                |mut session: ResMut<Session>, mut exit: MessageWriter<AppExit>| {
                    session.options_mut().music_volume = 12;
                    exit.write(AppExit::Success);
                },
            );
        app.update();
        assert!(app.should_exit().is_some());
        assert_eq!(load(&folder.0).save.profile.options.music_volume, 12);
    }

    #[test]
    fn a_save_that_cannot_be_read_is_left_alone() {
        let folder = Folder::new("unreadable");
        // A folder in its place fails to read on every system.
        let path = folder.0.join(FILE);
        fs::create_dir_all(&path).unwrap();
        let loaded = load(&folder.0);
        assert!(loaded.read_only && loaded.notice.is_some());
        assert!(!loaded.save.profile.options.auto_update);
        assert!(path.exists());
        assert_eq!(fs::read_dir(&folder.0).unwrap().count(), 1);
    }

    #[test]
    fn a_newer_save_is_left_alone() {
        let folder = Folder::new("newer");
        fs::create_dir_all(&folder.0).unwrap();
        fs::write(folder.0.join(FILE), b"{\"version\": 999, \"later\": {}}").unwrap();
        let loaded = load(&folder.0);
        assert!(loaded.read_only);
        assert!(loaded.notice.is_some());
        assert!(folder.0.join(FILE).exists());
    }
}
