use super::{App, Problem, Status, Talk, Version, lock};
use sha2::{Digest, Sha256};
use std::{
    error::Error,
    fmt::Display,
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant, SystemTime},
};

/// More than any package will ever be.
const MOST_BYTES: u64 = 1 << 30;

/// Windows renames no file that another program reads, such as a virus scanner or a backup. They
/// are done after a while.
const PATIENCE: Duration = Duration::from_secs(30);

/// Marks a folder as made here, and is locked as long as it is in use.
const MARK: &str = "made-by-the-updater";

/// Why there is no new version in place.
#[derive(Debug, PartialEq, Eq)]
pub enum Stop {
    Unwanted,
    Problem(Problem, String),
}

fn because<E: Display>(problem: Problem) -> impl Fn(E) -> Stop {
    move |error| Stop::Problem(problem, error.to_string())
}

fn failed(cause: impl Into<String>) -> Stop {
    Stop::Problem(Problem::Failed, cause.into())
}

/// This copy of the game, and where newer ones come from.
pub struct Installation {
    version: Version,
    bin: &'static str,
    /// The page with the releases, without a slash at the end.
    releases: String,
    package: String,
    /// What the package holds and an update replaces: the program, or the whole app on a Mac.
    target: PathBuf,
    /// Where that lies inside the unpacked package.
    unpacked: PathBuf,
    /// Where the program lies inside the target. Empty if it is the target.
    program: PathBuf,
    /// The program as it was at the start. Should it change, someone else has replaced it.
    look: Option<(u64, SystemTime)>,
    ask_version: fn(&Path) -> io::Result<String>,
}

impl Installation {
    pub fn of_this_program(app: App, releases: String) -> Option<Self> {
        let program = std::env::current_exe().ok()?.canonicalize().ok()?;
        let target = if cfg!(target_os = "macos") {
            // Learn to Fly.app/Contents/MacOS/learn-to-fly
            let bundle = program.ancestors().nth(3)?;
            bundle.extension().filter(|ending| *ending == "app")?;
            bundle.to_owned()
        } else {
            program
        };
        Self::at(app, releases, target)
    }

    pub fn at(app: App, releases: String, target: PathBuf) -> Option<Self> {
        let bin = app.bin;
        let (package, unpacked) = if cfg!(target_os = "macos") {
            ("macos-universal.zip", format!("{}.app", app.title))
        } else if cfg!(all(windows, target_arch = "x86_64")) {
            ("windows-x64.exe", format!("{bin}-windows-x64.exe"))
        } else if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
            ("linux-x64.tar.gz", format!("{bin}/{bin}"))
        } else {
            return None;
        };
        let mut installation = Self {
            version: Version::parse(app.version)?,
            bin,
            releases: releases.trim_end_matches('/').to_owned(),
            package: format!("{bin}-{package}"),
            target,
            unpacked: unpacked.into(),
            program: if cfg!(target_os = "macos") {
                Path::new("Contents/MacOS").join(bin)
            } else {
                PathBuf::new()
            },
            look: None,
            ask_version,
        };
        installation.look = installation.look_now();
        Some(installation)
    }

    /// `of` itself if the program is all there is: joining nothing would add a slash.
    fn program_in(&self, of: &Path) -> PathBuf {
        if self.program.as_os_str().is_empty() {
            of.to_owned()
        } else {
            of.join(&self.program)
        }
    }

    fn look_now(&self) -> Option<(u64, SystemTime)> {
        let data = fs::metadata(self.program_in(&self.target)).ok()?;
        Some((data.len(), data.modified().ok()?))
    }

    /// The names of the folders for work in progress begin like this. They are beside the target,
    /// so that the swap is a mere renaming.
    fn prefix(&self) -> String {
        format!(".{}-update-", self.bin)
    }

    /// Removes what was left behind. Windows cannot delete the old version while it runs, so that
    /// stays until the next start.
    pub fn tidy(&self) {
        // Should the game itself be missing, the only copy of it may be in there.
        if !self.target.exists() {
            return;
        }
        let beside = self.target.parent().map(fs::read_dir);
        for entry in beside.into_iter().flatten().flatten().flatten() {
            let ours = entry
                .file_name()
                .to_string_lossy()
                .starts_with(&self.prefix());
            if ours {
                remove_if_unused(&entry.path());
            }
        }
    }

    pub fn update(&self, talk: &Talk) -> Result<Status, Stop> {
        wanted(talk)?;
        let agent = self.agent();
        let newest = self.newest(&agent)?;
        let Some(version) = newest.filter(|version| *version > self.version) else {
            return Ok(Status::Newest);
        };
        wanted(talk)?;
        talk.tell(Status::Downloading {
            version,
            percent: 0,
        });
        // Before the download, which would be for nothing in a folder that cannot be written. macOS
        // shows an app that was not moved since its download in such a folder.
        self.tidy();
        let (workshop, mark) = self.open_workshop().map_err(because(Problem::Folder))?;
        let result = self.fetch_and_swap(&agent, version, &workshop, talk);
        let_go(mark);
        self.tidy();
        result.map(|()| Status::Ready(version))
    }

    fn open_workshop(&self) -> io::Result<(PathBuf, fs::File)> {
        let name = format!("{}{}", self.prefix(), std::process::id());
        let folder = self.target.with_file_name(name);
        fs::create_dir(&folder)?;
        let mark = fs::File::create(folder.join(MARK))?;
        // Some disks know no locks.
        mark.try_lock().ok();
        Ok((folder, mark))
    }

    fn agent(&self) -> ureq::Agent {
        ureq::Agent::config_builder()
            .https_only(self.releases.starts_with("https:"))
            .user_agent(self.bin)
            .timeout_connect(Some(Duration::from_secs(15)))
            .timeout_recv_response(Some(Duration::from_secs(30)))
            .timeout_recv_body(Some(Duration::from_secs(60 * 60)))
            .build()
            .into()
    }

    /// `None` before the first release.
    fn newest(&self, agent: &ureq::Agent) -> Result<Option<Version>, Stop> {
        let url = format!("{}/latest/download/VERSION", self.releases);
        match read_text(agent, &url) {
            Ok(text) => Version::parse(&text)
                .map(Some)
                .ok_or_else(|| failed(format!("{url} is not a version"))),
            Err(ureq::Error::StatusCode(404)) => Ok(None),
            Err(error) => Err(because(Problem::Offline)(error)),
        }
    }

    fn fetch_and_swap(
        &self,
        agent: &ureq::Agent,
        version: Version,
        workshop: &Path,
        talk: &Talk,
    ) -> Result<(), Stop> {
        // By number, as "latest" may change in between.
        let folder = format!("{}/download/v{version}", self.releases);
        let sums =
            read_text(agent, &format!("{folder}/SHA256SUMS")).map_err(because(Problem::Offline))?;
        let name = &self.package;
        let sum =
            checksum_of(name, &sums).ok_or_else(|| failed(format!("no checksum for {name}")))?;
        let package = workshop.join(name);
        let go_on = |percent| {
            if talk.is_wanted() {
                talk.tell(Status::Downloading { version, percent });
            }
            talk.is_wanted()
        };
        wanted(talk)?;
        let found = download(agent, &format!("{folder}/{name}"), &package, go_on);
        wanted(talk)?;
        if !found
            .map_err(because(Problem::Offline))?
            .eq_ignore_ascii_case(sum)
        {
            return Err(failed(format!("{name} does not match its checksum")));
        }
        unpack(&package, workshop).map_err(because(Problem::Failed))?;
        wanted(talk)?;
        self.try_out(version, &workshop.join(&self.unpacked))?;

        let limit = Instant::now() + PATIENCE;
        loop {
            let closing = lock(&talk.closing);
            wanted(talk)?;
            if *closing {
                return Err(Stop::Unwanted);
            }
            if self.look.is_none() || self.look != self.look_now() {
                return Err(failed("the game was replaced meanwhile"));
            }
            match self.swap(workshop) {
                Ok(()) => return Ok(()),
                Err(error) if !cfg!(windows) || Instant::now() > limit => {
                    return Err(because(Problem::Failed)(error));
                }
                Err(_) => {}
            }
            // Not while waiting: the game may want to end, and the player to stop this.
            drop(closing);
            thread::sleep(Duration::from_millis(100));
        }
    }

    /// The new version must be complete and start on this computer.
    fn try_out(&self, version: Version, new: &Path) -> Result<(), Stop> {
        let answer = (self.ask_version)(&self.program_in(new))
            .map_err(|error| failed(format!("the new version does not start: {error}")))?;
        if Version::parse(&answer) == Some(version) {
            Ok(())
        } else {
            Err(failed(format!("version {version} calls itself {answer:?}")))
        }
    }

    /// The old version goes back if the new one cannot take its place.
    fn swap(&self, workshop: &Path) -> io::Result<()> {
        let new = workshop.join(&self.unpacked);
        #[cfg(target_os = "linux")]
        return fs::rename(new, &self.target);
        // In one step, where the disk can.
        #[cfg(target_os = "macos")]
        if exchange(&new, &self.target).is_ok() {
            return Ok(());
        }
        #[cfg(not(target_os = "linux"))]
        {
            let old = workshop.join("old");
            fs::rename(&self.target, &old)?;
            fs::rename(new, &self.target).inspect_err(|_| {
                for _ in 0..50 {
                    if fs::rename(&old, &self.target).is_ok() {
                        break;
                    }
                    thread::sleep(Duration::from_millis(20));
                }
            })
        }
    }
}

#[cfg(target_os = "macos")]
fn exchange(a: &Path, b: &Path) -> io::Result<()> {
    use rustix::fs::{CWD, RenameFlags, renameat_with};
    Ok(renameat_with(CWD, a, CWD, b, RenameFlags::EXCHANGE)?)
}

fn wanted(talk: &Talk) -> Result<(), Stop> {
    if talk.is_wanted() {
        Ok(())
    } else {
        Err(Stop::Unwanted)
    }
}

/// Closing the file is not enough: a program that another thread starts right now has it open too, for
/// a moment.
fn let_go(mark: fs::File) {
    mark.unlock().ok();
}

/// Deletes a folder from [`Installation::open_workshop`], unless another copy works in it.
fn remove_if_unused(folder: &Path) {
    // A link may lead to somebody's own.
    if !fs::symlink_metadata(folder).is_ok_and(|data| data.is_dir()) {
        return;
    }
    let Ok(mark) = fs::File::open(folder.join(MARK)) else {
        return;
    };
    if matches!(mark.try_lock(), Err(fs::TryLockError::WouldBlock)) {
        return;
    }
    let_go(mark);
    // The mark goes last, so that a folder which cannot be emptied yet is known the next time.
    let entries = fs::read_dir(folder).into_iter().flatten().flatten();
    let mut empty = true;
    for entry in entries.filter(|entry| entry.file_name() != MARK) {
        let path = entry.path();
        let gone = if path.is_dir() {
            fs::remove_dir_all(path)
        } else {
            fs::remove_file(path)
        };
        empty &= gone.is_ok();
    }
    if empty {
        fs::remove_dir_all(folder).ok();
    }
}

fn read_text(agent: &ureq::Agent, url: &str) -> Result<String, ureq::Error> {
    agent.get(url).call()?.body_mut().read_to_string()
}

/// The line `<checksum>  <name>` of `sha256sum`.
fn checksum_of<'a>(name: &str, sums: &'a str) -> Option<&'a str> {
    sums.lines().find_map(|line| {
        let (sum, file) = line.split_once(char::is_whitespace)?;
        (file.trim_start().trim_start_matches('*') == name).then_some(sum)
    })
}

/// Writes the file and returns its checksum. `go_on` hears the percentage and may end it.
fn download(
    agent: &ureq::Agent,
    url: &str,
    path: &Path,
    go_on: impl Fn(u8) -> bool,
) -> Result<String, Box<dyn Error>> {
    let body = agent.get(url).call()?.into_body();
    let size = body.content_length();
    let mut reader = body.into_reader().take(MOST_BYTES);
    let mut file = fs::File::create(path)?;
    let mut hash = Sha256::new();
    let mut buffer = vec![0; 1 << 16];
    let mut done = 0;
    loop {
        let count = reader.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        file.write_all(&buffer[..count])?;
        hash.update(&buffer[..count]);
        done += count as u64;
        let percent = size.map_or(0, |size| (done * 100 / size.max(1)).min(100) as u8);
        if !go_on(percent) {
            return Err("not wanted any more".into());
        }
    }
    file.sync_all()?;
    Ok(hash.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

/// With the tools every system has. The one for Windows is not packed.
fn unpack(package: &Path, folder: &Path) -> io::Result<()> {
    let mut command = if cfg!(target_os = "macos") {
        let mut ditto = Command::new("/usr/bin/ditto");
        ditto.args(["-x", "-k"]).arg(package).arg(folder);
        ditto
    } else if cfg!(target_os = "linux") {
        let mut tar = Command::new("tar");
        tar.arg("-xzf").arg(package).arg("-C").arg(folder);
        tar
    } else {
        return Ok(());
    };
    let status = command.status()?;
    if status.success() {
        Ok(())
    } else {
        Err(io::Error::other(format!("unpacking ended with {status}")))
    }
}

/// See [`answers_for_its_version`](crate::answers_for_its_version).
fn ask_version(program: &Path) -> io::Result<String> {
    let mut child = Command::new(program)
        .arg("--version")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    // A virus scanner may look at it first.
    let limit = Instant::now() + Duration::from_secs(60);
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if Instant::now() > limit {
            child.kill().ok();
            child.wait().ok();
            return Err(io::Error::other("no answer"));
        }
        thread::sleep(Duration::from_millis(20));
    };
    if !status.success() {
        return Err(io::Error::other(format!("it ended with {status}")));
    }
    let mut answer = String::new();
    if let Some(output) = child.stdout.take() {
        output.take(100).read_to_string(&mut answer)?;
    }
    Ok(answer)
}

#[cfg(test)]
mod tests;
