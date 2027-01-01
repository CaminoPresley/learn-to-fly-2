use super::{App, Problem, Status, Version};
use sha2::{Digest, Sha256};
use std::{
    error::Error,
    fmt::Display,
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};

/// More than any package will ever be.
const MOST_BYTES: u64 = 1 << 30;

type Failure = (Problem, String);

fn because<E: Display>(problem: Problem) -> impl Fn(E) -> Failure {
    move |error| (problem, error.to_string())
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
        Some(Self {
            version: Version::parse(app.version)?,
            bin,
            releases: releases.trim_end_matches('/').to_owned(),
            package: format!("{bin}-{package}"),
            target,
            unpacked: unpacked.into(),
        })
    }

    /// Beside the target, so that the swap is a mere renaming.
    fn workshop(&self) -> PathBuf {
        self.target.with_file_name(format!(".{}-update", self.bin))
    }

    /// Windows cannot delete the old version while it runs, so that is left for the next start.
    pub fn tidy(&self) {
        fs::remove_dir_all(self.workshop()).ok();
    }

    pub fn update(&self, tell: impl Fn(Status)) -> Result<Status, Failure> {
        let agent = self.agent();
        let Some(version) = self.newest(&agent)? else {
            return Ok(Status::Newest);
        };
        if version <= self.version {
            return Ok(Status::Newest);
        }
        tell(Status::Downloading {
            version,
            percent: 0,
        });
        // Before the download, which would be for nothing in a folder that cannot be written. macOS
        // shows an app that was not moved since its download in such a folder.
        self.tidy();
        let workshop = self.workshop();
        fs::create_dir(&workshop).map_err(because(Problem::Folder))?;
        let result = self.fetch_and_swap(&agent, version, &workshop, tell);
        self.tidy();
        result.map(|()| Status::Ready(version))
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
    fn newest(&self, agent: &ureq::Agent) -> Result<Option<Version>, Failure> {
        let url = format!("{}/latest/download/VERSION", self.releases);
        match read_text(agent, &url) {
            Ok(text) => Version::parse(&text)
                .map(Some)
                .ok_or_else(|| (Problem::Failed, format!("{url} is not a version"))),
            Err(ureq::Error::StatusCode(404)) => Ok(None),
            Err(error) => Err(because(Problem::Offline)(error)),
        }
    }

    fn fetch_and_swap(
        &self,
        agent: &ureq::Agent,
        version: Version,
        workshop: &Path,
        tell: impl Fn(Status),
    ) -> Result<(), Failure> {
        // By number, as "latest" may change in between.
        let folder = format!("{}/download/v{version}", self.releases);
        let sums =
            read_text(agent, &format!("{folder}/SHA256SUMS")).map_err(because(Problem::Offline))?;
        let wanted = checksum_of(&self.package, &sums)
            .ok_or_else(|| (Problem::Failed, format!("no checksum for {}", self.package)))?;
        let package = workshop.join(&self.package);
        let found = download(
            agent,
            &format!("{folder}/{}", self.package),
            &package,
            |p| {
                tell(Status::Downloading {
                    version,
                    percent: p,
                });
            },
        )
        .map_err(because(Problem::Offline))?;
        if !found.eq_ignore_ascii_case(wanted) {
            let cause = format!("{} does not match its checksum", self.package);
            return Err((Problem::Failed, cause));
        }
        unpack(&package, workshop)
            .and_then(|()| self.swap(workshop))
            .map_err(because(Problem::Failed))
    }

    /// The old version goes back if the new one cannot take its place.
    fn swap(&self, workshop: &Path) -> io::Result<()> {
        let new = workshop.join(&self.unpacked);
        if !new.exists() {
            return Err(io::Error::other("the package does not hold the game"));
        }
        if cfg!(target_os = "linux") {
            return fs::rename(new, &self.target);
        }
        let old = workshop.join("old");
        fs::rename(&self.target, &old)?;
        fs::rename(new, &self.target).inspect_err(|_| {
            fs::rename(&old, &self.target).ok();
        })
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

/// Writes the file and returns its checksum. `tell` hears each new percentage.
fn download(
    agent: &ureq::Agent,
    url: &str,
    path: &Path,
    tell: impl Fn(u8),
) -> Result<String, Box<dyn Error>> {
    let body = agent.get(url).call()?.into_body();
    let size = body.content_length();
    let mut reader = body.into_reader().take(MOST_BYTES);
    let mut file = fs::File::create(path)?;
    let mut hash = Sha256::new();
    let mut buffer = vec![0; 1 << 16];
    let (mut done, mut told) = (0, 0);
    loop {
        let count = reader.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        file.write_all(&buffer[..count])?;
        hash.update(&buffer[..count]);
        done += count as u64;
        let percent = size.map_or(0, |size| (done * 100 / size.max(1)).min(100) as u8);
        if percent != told {
            told = percent;
            tell(percent);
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

#[cfg(test)]
mod tests;
