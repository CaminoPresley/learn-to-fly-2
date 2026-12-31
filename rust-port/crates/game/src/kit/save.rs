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
    time::{SystemTime, UNIX_EPOCH},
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
    /// `LTF_DATA_DIR` replaces it.
    pub fn for_player() -> Self {
        let chosen = std::env::var_os("LTF_DATA_DIR").map(PathBuf::from);
        let default = || {
            directories::ProjectDirs::from("", "", "Learn to Fly 2")
                .map(|dirs| dirs.data_dir().to_owned())
        };
        Self(chosen.or_else(default))
    }
}

/// Keeps a second copy of the game away from the save for as long as the app lives. The system
/// releases it even after a crash.
#[derive(Resource)]
pub struct Claim(#[allow(dead_code)] fs::File);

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
    let file = fs::create_dir_all(folder).and_then(|()| fs::File::create(folder.join(LOCK)));
    let locked = file.and_then(|file| match file.try_lock() {
        Ok(()) => Ok(Some(file)),
        Err(fs::TryLockError::WouldBlock) => Ok(None),
        Err(fs::TryLockError::Error(error)) => Err(error),
    });
    match locked {
        Ok(Some(file)) => Claimed::Free(Some(Claim(file))),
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
        .insert_resource(Session(Game::new(SaveFile::default(), 1)))
        .insert_resource(Notice(notice.to_owned()))
        .add_systems(
            Update,
            (|mut exit: MessageWriter<AppExit>| {
                exit.write(AppExit::Success);
            })
            .run_if(not(super::modal_open)),
        );
}

/// What a start found on disk.
#[derive(Debug, Default, PartialEq)]
struct Loaded {
    save: SaveFile,
    /// Something the player has to know.
    notice: Option<String>,
    /// The file belongs to a newer version and must stay as it is.
    read_only: bool,
}

impl Loaded {
    fn problem(notice: String, read_only: bool) -> Self {
        Self {
            notice: Some(notice),
            read_only,
            ..default()
        }
    }
}

/// Reads the save. One that can't be read is renamed, so that nothing overwrites it.
fn load(folder: &Path) -> Loaded {
    let path = folder.join(FILE);
    let bytes = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Loaded::default(),
        Err(error) => {
            error!("can't read {}: {error}", path.display());
            return set_aside(&path);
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
            format!("Your save could not be read. It was kept as {name}, and you start afresh."),
            false,
        ),
        Err(error) => {
            error!("can't rename {}: {error}", path.display());
            let notice = "Your save could not be read. To keep it safe, nothing will be saved.";
            Loaded::problem(notice.to_owned(), true)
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
    // Developer scenes bring their own session and storage.
    if !app.world().contains_resource::<Storage>() {
        app.insert_resource(Storage::for_player());
    }
    if !app.world().contains_resource::<Session>() {
        let folder = app.world().resource::<Storage>().0.clone();
        let loaded = folder.as_deref().map(load).unwrap_or_default();
        if loaded.read_only {
            app.insert_resource(Storage(None));
        }
        if let Some(notice) = loaded.notice {
            app.insert_resource(Notice(notice));
        }
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(1, |time| time.as_nanos() as u64);
        app.insert_resource(Session(Game::new(loaded.save, seed)));
    }
    app.add_systems(Startup, show_notice.run_if(resource_exists::<Notice>))
        .add_systems(First, tell_time)
        .add_systems(Last, save_when_asked);
}

#[derive(Resource)]
pub struct Notice(pub String);

fn show_notice(mut commands: Commands, notice: Res<Notice>) {
    let dialog = info("ui/dialog.png");
    let text = dialog.text_box("/text");
    commands
        .spawn((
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
                     windows: Query<Entity, With<Modal>>| {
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

fn save_when_asked(storage: Res<Storage>, mut session: ResMut<Session>) {
    // `options_mut` asks for a save on every step of a slider; the check is cheap, writing is not.
    if !session.bypass_change_detection().take_save_request() {
        return;
    }
    if let Some(folder) = &storage.0
        && let Err(error) = write(folder, &session.save_file())
    {
        error!("can't save to {}: {error}", folder.display());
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
        assert_eq!(load(&folder.0).save, SaveFile::default());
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

    #[test]
    fn what_is_pending_is_written_in_the_last_frame() {
        let folder = Folder::new("exit");
        let mut app = App::new();
        app.insert_resource(Storage(Some(folder.0.clone())))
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
