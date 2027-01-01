//! Replaces the game with its newest release, on a thread of its own. The running game is not
//! disturbed: the new version starts the next time.
//!
//! A release holds `VERSION`, `SHA256SUMS` and one package for each system. The game asks GitHub
//! for `VERSION`, and sends nothing but the request. If that is newer, it downloads the package
//! into a folder beside itself, compares the checksum, unpacks it and swaps the two.
mod install;

use install::Installation;
use std::{
    fmt,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    thread,
};

/// The names in a release, and what is running now.
#[derive(Clone, Copy, Debug)]
pub struct App {
    /// `owner/name` on GitHub.
    pub repository: &'static str,
    pub bin: &'static str,
    pub title: &'static str,
    pub version: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version([u32; 3]);

impl Version {
    fn parse(text: &str) -> Option<Self> {
        let parts: Vec<u32> = text
            .trim()
            .split('.')
            .map(|part| part.parse().ok())
            .collect::<Option<_>>()?;
        Some(Self(parts.try_into().ok()?))
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let [major, minor, patch] = self.0;
        write!(f, "{major}.{minor}.{patch}")
    }
}

/// Why there was no update.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    /// No connection, or the server did not answer.
    Offline,
    /// The game may not write to the folder it is in.
    Folder,
    /// The download was damaged or could not be put in place. The old version is still there.
    Failed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// This copy was not made by the release scripts, or there is no package for this system.
    Unavailable,
    Idle,
    Checking,
    Newest,
    Downloading {
        version: Version,
        percent: u8,
    },
    /// In place. It starts the next time.
    Ready(Version),
    Problem(Problem),
}

impl Status {
    pub fn is_busy(self) -> bool {
        matches!(self, Self::Checking | Self::Downloading { .. })
    }

    /// For a button that starts the check and tells how it went.
    pub fn line(self) -> String {
        match self {
            Self::Unavailable => "No updates for this copy".into(),
            Self::Idle => "Check for updates".into(),
            Self::Checking => "Checking...".into(),
            Self::Newest => "You have the newest version".into(),
            Self::Downloading { version, percent } => format!("Getting {version}: {percent}%"),
            Self::Ready(version) => format!("Restart to play {version}"),
            Self::Problem(Problem::Offline) => "Could not check. Try again".into(),
            Self::Problem(Problem::Folder) if cfg!(target_os = "macos") => {
                "Move it to Applications first".into()
            }
            Self::Problem(Problem::Folder) => "Not allowed in this folder".into(),
            Self::Problem(Problem::Failed) => "Update failed. Try again".into(),
        }
    }
}

impl Status {
    /// What the player should know without asking, for the main menu.
    pub fn notice(self) -> Option<String> {
        match self {
            Self::Ready(version) => Some(format!(
                "Version {version} is installed. It starts the next time you open the game."
            )),
            Self::Problem(Problem::Folder) if cfg!(target_os = "macos") => Some(
                "There is a new version. Move the game to your Applications folder to get it."
                    .into(),
            ),
            Self::Problem(Problem::Folder) => {
                Some("There is a new version, but the game may not write to its folder.".into())
            }
            _ => None,
        }
    }
}

type Shared = Arc<Mutex<Status>>;

fn lock(status: &Shared) -> MutexGuard<'_, Status> {
    status.lock().unwrap_or_else(PoisonError::into_inner)
}

pub struct Updater {
    status: Shared,
    installation: Option<Arc<Installation>>,
}

impl Updater {
    /// Also removes what an earlier update left behind. Only the packages from `packaging/` update
    /// themselves, so that a copy built by hand is never replaced.
    ///
    /// `LTF_UPDATE_URL` stands in for the releases page on GitHub, for the install tests.
    pub fn new(app: App) -> Self {
        let installation = option_env!("LTF_PACKAGED").and_then(|_| {
            let releases = std::env::var("LTF_UPDATE_URL")
                .unwrap_or_else(|_| format!("https://github.com/{}/releases", app.repository));
            Installation::of_this_program(app, releases)
        });
        Self::with(installation)
    }

    /// For runs that must not change anything.
    pub fn off() -> Self {
        Self::with(None)
    }

    fn with(installation: Option<Installation>) -> Self {
        let status = match &installation {
            Some(installation) => {
                installation.tidy();
                Status::Idle
            }
            None => Status::Unavailable,
        };
        Self {
            status: Arc::new(Mutex::new(status)),
            installation: installation.map(Arc::new),
        }
    }

    pub fn status(&self) -> Status {
        *lock(&self.status)
    }

    /// Looks for a newer version and installs it. Does nothing while that is under way or done.
    pub fn start(&self) {
        let Some(installation) = self.installation.clone() else {
            return;
        };
        let mut status = lock(&self.status);
        if status.is_busy() || matches!(*status, Status::Ready(_)) {
            return;
        }
        *status = Status::Checking;
        let shared = self.status.clone();
        let work = move || {
            let end = match installation.update(|status| *lock(&shared) = status) {
                Ok(end) => end,
                Err((problem, cause)) => {
                    eprintln!("no update: {cause}");
                    Status::Problem(problem)
                }
            };
            *lock(&shared) = end;
        };
        if let Err(error) = thread::Builder::new().name("updater".into()).spawn(work) {
            eprintln!("no update: {error}");
            *status = Status::Problem(Problem::Failed);
        }
    }
}
