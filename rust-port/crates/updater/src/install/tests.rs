use super::*;
use crate::Updater;
use std::{
    io::{BufRead, BufReader},
    net::TcpListener,
    sync::atomic::{AtomicU32, Ordering},
};

const APP: App = App {
    repository: "someone/some-game",
    bin: "some-game",
    title: "Some Game",
    version: "0.9.1",
};

/// A folder with an installed game, and a server with a release.
struct Setup {
    folder: PathBuf,
    site: PathBuf,
    installation: Installation,
}

impl Setup {
    fn new() -> Self {
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let count = COUNT.fetch_add(1, Ordering::Relaxed);
        let folder = std::env::temp_dir().join(format!("updater-{}-{count}", std::process::id()));
        fs::remove_dir_all(&folder).ok();
        let site = folder.join("site");
        fs::create_dir_all(&site).unwrap();
        let games = folder.join("My games é");
        fs::create_dir_all(&games).unwrap();
        let target = games.join(if cfg!(target_os = "macos") {
            "Renamed.app"
        } else {
            "renamed.exe"
        });
        make_game(&target, "0.9.1");
        let mut installation = Installation::at(APP, serve(site.clone()), target).unwrap();
        // Windows does not run scripts as programs. There the install tests try the real game.
        if cfg!(windows) {
            installation.ask_version = |program| fs::read_to_string(program);
        }
        Self {
            folder,
            site,
            installation,
        }
    }

    fn write(&self, path: &str, text: &str) {
        let path = self.site.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    /// Packs a game as `packaging/` does.
    fn release(&self, version: &str) {
        let package = self
            .site
            .join(format!("download/v{version}"))
            .join(&self.installation.package);
        fs::create_dir_all(package.parent().unwrap()).unwrap();
        let staged = self.folder.join("staged").join(&self.installation.unpacked);
        fs::create_dir_all(staged.parent().unwrap()).unwrap();
        make_game(&staged, version);
        if cfg!(target_os = "macos") {
            let mut ditto = Command::new("/usr/bin/ditto");
            ditto.args(["-c", "-k", "--keepParent"]);
            assert!(ditto.arg(&staged).arg(&package).status().unwrap().success());
        } else if cfg!(target_os = "linux") {
            let mut tar = Command::new("tar");
            tar.arg("-C").arg(self.folder.join("staged"));
            tar.arg("-czf").arg(&package).arg(APP.bin);
            assert!(tar.status().unwrap().success());
        } else {
            fs::copy(&staged, &package).unwrap();
        }
        let sum: String = Sha256::digest(fs::read(&package).unwrap())
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        let name = &self.installation.package;
        self.write(
            &format!("download/v{version}/SHA256SUMS"),
            &format!("{}  another-file\n{sum}  {name}\n", "0".repeat(64)),
        );
        self.write("latest/download/VERSION", &format!("{version}\n"));
    }

    fn installed(&self) -> String {
        let text = fs::read_to_string(program(&self.installation.target)).unwrap();
        text.trim().rsplit(' ').next().unwrap().to_owned()
    }

    /// Nothing but the game is in its folder.
    fn is_tidy(&self) -> bool {
        let games = self.installation.target.parent().unwrap();
        fs::read_dir(games).unwrap().count() == 1
    }

    fn update(&self) -> Result<Status, Problem> {
        self.installation
            .update(&Talk::new(Status::Checking))
            .map_err(|stop| match stop {
                Stop::Problem(problem, _) => problem,
                Stop::Unwanted => panic!("nobody stopped it"),
            })
    }

    /// The updater for this game. Checks leave with `self`.
    fn updater(&mut self) -> Updater {
        let nothing = Installation::at(APP, String::new(), PathBuf::new()).unwrap();
        Updater::with(Some(std::mem::replace(&mut self.installation, nothing)))
    }
}

impl Drop for Setup {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.folder).ok();
    }
}

fn program(target: &Path) -> PathBuf {
    if cfg!(target_os = "macos") {
        target.join("Contents/MacOS").join(APP.bin)
    } else {
        target.to_owned()
    }
}

/// A program that only knows its version.
fn make_game(target: &Path, version: &str) {
    let program = program(target);
    fs::create_dir_all(program.parent().unwrap()).unwrap();
    let text = if cfg!(windows) {
        version.to_owned()
    } else {
        format!("#!/bin/sh\necho {version}\n")
    };
    fs::write(&program, text).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
    }
}

/// Answers for as long as the tests run.
fn serve(site: PathBuf) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let mut lines = BufReader::new(stream.try_clone().unwrap()).lines();
            let request = lines.next().unwrap().unwrap();
            for line in lines {
                if line.unwrap().is_empty() {
                    break;
                }
            }
            let path = request.split(' ').nth(1).unwrap();
            let (state, body) = match fs::read(site.join(&path[1..])) {
                Ok(body) => ("200 OK", body),
                Err(_) => ("404 Not Found", Vec::new()),
            };
            let length = body.len();
            let head = format!(
                "HTTP/1.1 {state}\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n"
            );
            stream.write_all(head.as_bytes()).unwrap();
            stream.write_all(&body).unwrap();
        }
    });
    format!("http://{address}/")
}

#[test]
fn versions_compare_by_number() {
    let version = |text| Version::parse(text).unwrap();
    assert!(version("0.10.0") > version("0.9.12"));
    assert!(version("1.0.0\n") > version("0.99.99"));
    assert_eq!(version("1.2.3").to_string(), "1.2.3");
    for bad in ["", "1.2", "1.2.3.4", "v1.2.3", "1.2.x", "../../x", "<html>"] {
        assert_eq!(Version::parse(bad), None, "{bad}");
    }
}

#[test]
fn a_newer_version_takes_the_place_of_this_one() {
    let setup = Setup::new();
    setup.release("0.10.0");
    let talk = Talk::new(Status::Checking);
    let end = setup.installation.update(&talk);
    let version = Version([0, 10, 0]);
    assert_eq!(end, Ok(Status::Ready(version)));
    let whole = Status::Downloading {
        version,
        percent: 100,
    };
    assert_eq!(*lock(&talk.status), whole);
    assert_eq!(setup.installed(), "0.10.0");
    assert!(setup.is_tidy());
    #[cfg(unix)]
    assert_eq!(
        ask_version(&program(&setup.installation.target)).unwrap(),
        "0.10.0\n"
    );
}

#[test]
fn the_same_or_an_older_version_changes_nothing() {
    let setup = Setup::new();
    assert_eq!(setup.update(), Ok(Status::Newest), "no release yet");
    for version in ["0.9.1", "0.9.0"] {
        setup.release(version);
        assert_eq!(setup.update(), Ok(Status::Newest));
        assert_eq!(setup.installed(), "0.9.1");
    }
}

#[test]
fn a_bad_download_changes_nothing() {
    let setup = Setup::new();
    setup.release("1.0.0");
    let name = setup.installation.package.clone();
    let package = format!("download/v1.0.0/{name}");
    let good = fs::read(setup.site.join(&package)).unwrap();

    setup.write(&package, "something else");
    assert_eq!(setup.update(), Err(Problem::Failed));
    fs::remove_file(setup.site.join(&package)).unwrap();
    assert_eq!(setup.update(), Err(Problem::Offline));
    fs::write(setup.site.join(&package), good).unwrap();
    setup.write("download/v1.0.0/SHA256SUMS", "no such line\n");
    assert_eq!(setup.update(), Err(Problem::Failed));
    setup.write(
        "latest/download/VERSION",
        "<html>Sign in to the Wi-Fi</html>",
    );
    assert_eq!(setup.update(), Err(Problem::Failed));
    assert_eq!(setup.installed(), "0.9.1");
    assert!(setup.is_tidy());
}

#[test]
fn a_version_that_does_not_start_changes_nothing() {
    let mut setup = Setup::new();
    setup.release("1.0.0");
    let good = setup.installation.ask_version;
    for ask_version in [
        // Another version than promised, and none at all.
        (|_| Ok("0.9.1".into())) as fn(&Path) -> io::Result<String>,
        |_| Err(io::Error::other("a library is missing")),
    ] {
        setup.installation.ask_version = ask_version;
        assert_eq!(setup.update(), Err(Problem::Failed));
    }
    setup.installation.ask_version = good;
    let unpacked = std::mem::replace(&mut setup.installation.unpacked, "elsewhere".into());
    assert_eq!(setup.update(), Err(Problem::Failed), "no game in there");
    assert_eq!(setup.installed(), "0.9.1");
    assert!(setup.is_tidy());
    setup.installation.unpacked = unpacked;
    assert!(setup.update().is_ok());
}

#[cfg(target_os = "macos")]
#[test]
fn an_app_without_its_program_changes_nothing() {
    let setup = Setup::new();
    setup.release("1.0.0");
    let app = setup.folder.join("staged/Some Game.app");
    fs::remove_file(program(&app)).unwrap();
    let release = setup.site.join("download/v1.0.0");
    let package = release.join(&setup.installation.package);
    let mut ditto = Command::new("/usr/bin/ditto");
    ditto.args(["-c", "-k", "--keepParent"]);
    assert!(ditto.arg(&app).arg(&package).status().unwrap().success());
    let sum = Sha256::digest(fs::read(&package).unwrap());
    let sum: String = sum.iter().map(|byte| format!("{byte:02x}")).collect();
    let line = format!("{sum}  {}\n", setup.installation.package);
    setup.write("download/v1.0.0/SHA256SUMS", &line);
    assert_eq!(setup.update(), Err(Problem::Failed));
    assert_eq!(setup.installed(), "0.9.1");
}

#[test]
fn a_game_that_someone_else_replaced_is_left_alone() {
    let setup = Setup::new();
    setup.release("1.0.0");
    make_game(&setup.installation.target, "0.9.1-by-hand");
    assert_eq!(setup.update(), Err(Problem::Failed));
    assert_eq!(setup.installed(), "0.9.1-by-hand");
}

#[cfg(windows)]
#[test]
fn whoever_reads_the_game_only_delays_the_update() {
    use std::os::windows::fs::OpenOptionsExt;
    const FILE_SHARE_READ: u32 = 1;
    let setup = Setup::new();
    setup.release("1.0.0");
    let mut options = fs::OpenOptions::new();
    options.read(true).share_mode(FILE_SHARE_READ);
    let reader = options.open(&setup.installation.target).unwrap();
    assert!(fs::rename(&setup.installation.target, setup.folder.join("x")).is_err());
    let done = thread::spawn(move || {
        thread::sleep(Duration::from_secs(1));
        drop(reader);
    });
    assert!(setup.update().is_ok());
    assert!(done.is_finished());
    assert_eq!(setup.installed(), "1.0.0");
}

#[test]
fn only_folders_of_the_updater_are_removed() {
    let setup = Setup::new();
    let games = setup.installation.target.parent().unwrap();
    let prefix = setup.installation.prefix();
    // Somebody's own, in spite of the name.
    let own = games.join(format!("{prefix}backup"));
    fs::create_dir(&own).unwrap();
    fs::write(own.join("save.json"), "precious").unwrap();
    #[cfg(unix)]
    {
        fs::create_dir(setup.folder.join("far")).unwrap();
        fs::write(setup.folder.join("far").join(MARK), "").unwrap();
        fs::write(setup.folder.join("far/save.json"), "precious").unwrap();
        let link = games.join(format!("{prefix}link"));
        std::os::unix::fs::symlink(setup.folder.join("far"), link).unwrap();
    }
    // Left behind by a game that was ended.
    let left = games.join(format!("{prefix}123"));
    fs::create_dir(&left).unwrap();
    fs::write(left.join(MARK), "").unwrap();
    fs::write(left.join("half a package"), "...").unwrap();
    // Another copy is at work in here.
    let (busy, mark) = setup.installation.open_workshop().unwrap();

    setup.installation.tidy();
    assert!(own.join("save.json").exists());
    #[cfg(unix)]
    assert!(setup.folder.join("far/save.json").exists());
    assert!(!left.exists());
    assert!(busy.exists());
    let_go(mark);
    // The only copy of the game may be in there if it is missing.
    fs::rename(&setup.installation.target, games.join("away")).unwrap();
    setup.installation.tidy();
    assert!(busy.exists());
    fs::rename(games.join("away"), &setup.installation.target).unwrap();
    setup.installation.tidy();
    assert!(!busy.exists());
}

#[test]
fn nobody_answers() {
    let mut setup = Setup::new();
    let free = TcpListener::bind("127.0.0.1:0").unwrap();
    setup.installation.releases = format!("http://{}", free.local_addr().unwrap());
    drop(free);
    assert_eq!(setup.update(), Err(Problem::Offline));
}

#[cfg(unix)]
#[test]
fn a_folder_that_cannot_be_written_is_told_before_the_download() {
    use std::os::unix::fs::PermissionsExt;
    let setup = Setup::new();
    setup.release("1.0.0");
    let games = setup.installation.target.parent().unwrap();
    let allow = |mode| fs::set_permissions(games, fs::Permissions::from_mode(mode)).unwrap();
    allow(0o555);
    let end = setup.update();
    allow(0o755);
    assert_eq!(end, Err(Problem::Folder));
    assert_eq!(setup.installed(), "0.9.1");
}

#[test]
fn an_update_that_is_not_wanted_any_more_stops() {
    let setup = Setup::new();
    setup.release("1.0.0");
    let talk = Talk::new(Status::Checking);
    talk.unwanted.store(true, Ordering::SeqCst);
    assert_eq!(setup.installation.update(&talk), Err(Stop::Unwanted));
    // Before anything was downloaded.
    assert_eq!(*lock(&talk.status), Status::Checking);
    assert!(setup.is_tidy());
}

#[test]
fn no_swap_begins_once_the_game_ends() {
    let setup = Setup::new();
    setup.release("1.0.0");
    let talk = Talk::new(Status::Checking);
    *lock(&talk.closing) = true;
    assert_eq!(setup.installation.update(&talk), Err(Stop::Unwanted));
    assert_eq!(setup.installed(), "0.9.1");
    assert!(setup.is_tidy());
}

fn wait_for(updater: &Updater) -> Status {
    let begun = Instant::now();
    while updater.status().is_busy() {
        assert!(begun.elapsed() < Duration::from_secs(20));
        thread::sleep(Duration::from_millis(5));
    }
    updater.status()
}

#[test]
fn the_updater_works_in_the_background_and_only_once() {
    let mut setup = Setup::new();
    setup.release("1.0.0");
    let updater = setup.updater();
    assert_eq!(updater.status(), Status::Idle);
    updater.start();
    updater.stop();
    // Either it was quick enough or it gave up. Asked again, it goes on.
    wait_for(&updater);
    updater.start();
    let ready = Status::Ready(Version([1, 0, 0]));
    assert_eq!(wait_for(&updater), ready);
    updater.start();
    assert_eq!(updater.status(), ready);
}

#[test]
fn a_copy_built_by_hand_is_left_alone() {
    let updater = Updater::off();
    updater.start();
    assert_eq!(updater.status(), Status::Unavailable);
}

/// Needs the internet: `cargo test -p updater -- --ignored`.
#[test]
#[ignore = "asks GitHub"]
fn github_answers() {
    let mut setup = Setup::new();
    setup.installation.releases = "https://github.com/cli/cli/releases".into();
    let agent = setup.installation.agent();
    // No `VERSION` in there, but a redirect, a certificate and an honest 404.
    assert_eq!(setup.installation.newest(&agent), Ok(None));
    let url = "https://github.com/cli/cli/releases/download/v2.60.0/gh_2.60.0_checksums.txt";
    assert!(read_text(&agent, url).unwrap().contains("gh_2.60.0"));
}
