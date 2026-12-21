use locale::tr;
macro_rules! message {
    ($en:literal,$nn:literal $(,$arg:expr)* $(,)?) => {
        if locale::nynorsk() {format!($nn $(,$arg)*)} else {format!($en $(,$arg)*)}
    }
}
mod locale;
mod prefixes;
mod runners;
mod status;
use std::{
    env, fs,
    io::Write,
    path::{Path, PathBuf},
    process::Command,
    thread,
    time::{Duration, Instant},
};
slint::include_modules!();
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
struct Profile {
    prefix: String,
    exe: String,
    wine: String,
    args: String,
    game: bool,
}
fn home() -> PathBuf {
    PathBuf::from(env::var_os("HOME").expect("HOME"))
}
fn data() -> PathBuf {
    storage_for(&home())
}
fn storage_for(h: &Path) -> PathBuf {
    let current = h.join(".local/share/wineverk");
    let legacy = h.join(".local/share/wine-tools");
    if !current.exists() && legacy.is_dir() {
        legacy
    } else {
        current
    }
}
fn dialog(args: &[&str]) -> Result<String> {
    let out = Command::new("kdialog")
        .args(args)
        .output()
        .map_err(|e| format!("KDialog: {e}"))?;
    if !out.status.success() {
        return Err(tr("Cancelled").into());
    }
    Ok(String::from_utf8(out.stdout)?
        .trim_end_matches('\n')
        .to_owned())
}
fn name() -> Result<String> {
    let n = dialog(&["--inputbox", tr("Enter a new name")])?;
    if n.trim().is_empty()
        || n.starts_with('.')
        || n.contains('/')
        || n.chars().any(char::is_control)
    {
        return Err(tr("Invalid name").into());
    }
    Ok(n)
}
fn check(c: &mut Command) -> Result<()> {
    let s = c.status()?;
    if !s.success() {
        return Err(message!("{:?} returned {s}", "{:?} returnerte {s}", c.get_program()).into());
    }
    Ok(())
}
fn prefix(p: &Path) -> bool {
    p.is_absolute() && p.join("drive_c").is_dir() && p.join("system.reg").is_file()
}
fn read(s: &str) -> Profile {
    let value = |k: &str| {
        s.lines()
            .find_map(|l| l.strip_prefix(k))
            .unwrap_or("")
            .to_string()
    };
    let wine = value("WINE=");
    Profile {
        prefix: value("PREFIX="),
        exe: value("EXE="),
        wine: if wine.is_empty() { "wine".into() } else { wine },
        args: value("ARGS="),
        game: value("GAMEMODE=") == "1",
    }
}
impl Profile {
    fn show(&self, a: &App) {
        a.set_prefix(self.prefix.as_str().into());
        a.set_program(self.exe.as_str().into());
        a.set_runner(self.wine.as_str().into());
        a.set_args(self.args.as_str().into());
        a.set_gaming(self.game);
    }
    fn run(&mut self, key: &str) -> Result<String> {
        let base = data();
        let profiles = base.join("applications");
        let prefixes = base.join("prefixes");
        let backups = base.join("backups");
        let p = PathBuf::from(&self.prefix);
        let wine = Path::new(&self.wine);
        if wine.file_name().is_none() && !matches!(key, "recent" | "file" | "folder" | "restore") {
            return Err(tr("Enter a Wine executable").into());
        }
        let proton = runners::proton(wine);
        if proton
            && matches!(
                key,
                "new"
                    | "winecfg"
                    | "taskmgr"
                    | "regedit"
                    | "control"
                    | "uninstaller"
                    | "winetricks"
                    | "stop"
            )
        {
            return Err(tr("This action requires Wine. Proton launches use UMU.").into());
        }
        let server = wine.parent().unwrap_or(Path::new("")).join("wineserver");
        match key {
            "custom" => {
                let path = dialog(&[
                    "--getopenfilename",
                    &home().to_string_lossy(),
                    tr("All files (*)"),
                ])?;
                runners::save(&path, true)?;
                self.wine = path;
                return Ok(tr("Runner added").into());
            }
            "default" => {
                runners::save(&self.wine, false)?;
                return Ok(tr("Default runner saved").into());
            }
            "folder" => self.prefix = dialog(&["--getexistingdirectory", &self.prefix])?,
            "file" => {
                self.exe = dialog(&[
                    "--getopenfilename",
                    &home().to_string_lossy(),
                    tr("Windows applications (*.exe *.EXE);;All files (*)"),
                ])?
            }
            "recent" => {
                let mut paths = vec![];
                for dir in [profiles, home().join(".local/share/wineqgui/applications")] {
                    if dir.exists() {
                        for f in fs::read_dir(dir)? {
                            let path = f?.path();
                            if path.extension().is_some_and(|s| s == "conf") && path.is_file() {
                                paths.push(path)
                            }
                        }
                    }
                }
                if paths.is_empty() {
                    return Err(
                        tr("No profiles found. Select an executable and use Save as.").into(),
                    );
                }
                paths.sort();
                let mut menu = vec!["--menu".to_string(), tr("Choose a profile").into()];
                for (i, path) in paths.iter().enumerate() {
                    menu.push(i.to_string());
                    menu.push(format!(
                        "{}  ({})",
                        path.file_stem().unwrap().to_string_lossy(),
                        if path.starts_with(&base) {
                            "WineVerk"
                        } else {
                            "WineQgui"
                        }
                    ));
                }
                let index = dialog(&menu.iter().map(String::as_str).collect::<Vec<_>>())?
                    .parse::<usize>()?;
                let chosen = paths.get(index).ok_or(tr("Invalid selection"))?;
                if chosen.starts_with(&base) {
                    let action = dialog(&[
                        "--menu",
                        &chosen.display().to_string(),
                        "load",
                        tr("Load profile"),
                        "remove",
                        tr("Remove profile…"),
                    ])?;
                    if action == "remove" {
                        dialog(&["--warningyesno",&message!("Remove this WineVerk profile?\n{}\n\nThe prefix and application will be kept.", "Fjerna denne WineVerk-profilen?\n{}\n\nDu beheld prefikset og programmet.",chosen.display())])?;
                        archive_profile(&base, chosen)?;
                        return Ok(tr("Profile moved to removed-profiles. Prefix kept.").into());
                    }
                }
                *self = read(&fs::read_to_string(
                    paths.get(index).ok_or(tr("Invalid selection"))?,
                )?);
                return Ok(
                    tr("Profile loaded. Check the Wine executable before launching.").into(),
                );
            }
            "save" => {
                if !Path::new(&self.exe).is_file() || !p.is_absolute() {
                    return Err(tr("Choose an executable and an absolute prefix path.").into());
                }
                if [&self.exe, &self.wine, &self.prefix, &self.args]
                    .iter()
                    .any(|v| v.contains(['\n', '\r']))
                {
                    return Err(tr("Invalid line break").into());
                }
                let n = name()?;
                fs::create_dir_all(&profiles)?;
                let mut file = fs::File::create_new(profiles.join(format!("{n}.conf")))?;
                writeln!(
                    file,
                    "NAME={n}\nEXE={}\nPREFIX={}\nWINE={}\nARGS={}\nGAMEMODE={}",
                    self.exe, self.prefix, self.wine, self.args, self.game as u8
                )?;
                return Ok(message!("Saved {n}", "Lagra {n}"));
            }
            "new" => {
                let mode = dialog(&[
                    "--menu",
                    tr("New Wine prefix"),
                    "standard",
                    "Standard",
                    "game",
                    tr("Gaming (GameMode)"),
                    "win10",
                    "Windows 10",
                    "win11",
                    "Windows 11",
                    "win32",
                    "32-bit",
                ])?;
                let dest = prefixes.join(name()?);
                fs::create_dir_all(&prefixes)?;
                fs::create_dir(&dest)?;
                let mut cmd = Command::new(wine);
                cmd.env("WINEPREFIX", &dest);
                cmd.env("WINEARCH", if mode == "win32" { "win32" } else { "win64" });
                check(cmd.args(["wineboot", "-u"]))?;
                let version = if mode == "win11" { "win11" } else { "win10" };
                check(
                    Command::new(wine)
                        .env("WINEPREFIX", &dest)
                        .args(["winecfg", "-v", version]),
                )?;
                self.prefix = dest.display().to_string();
                self.game = mode == "game";
                self.exe.clear();
                self.args.clear();
            }
            "restore" => {
                fs::create_dir_all(&backups)?;
                let archive = dialog(&[
                    "--getopenfilename",
                    &backups.to_string_lossy(),
                    tr("Wine prefix (*.tar.gz)"),
                ])?;
                let dest = prefixes.join(name()?);
                fs::create_dir_all(&prefixes)?;
                fs::create_dir(&dest)?;
                check(
                    Command::new("tar")
                        .args([
                            "--no-same-owner",
                            "--no-same-permissions",
                            "--strip-components=1",
                            "-xzf",
                            &archive,
                            "-C",
                        ])
                        .arg(&dest),
                )?;
                if !prefix(&dest) {
                    return Err(
                        tr("Invalid prefix archive. Check the newly created folder.").into(),
                    );
                }
                self.prefix = dest.display().to_string();
                self.exe.clear();
                self.args.clear();
            }
            _ => {
                if !p.is_absolute() || (!prefix(&p) && !(key == "launch" && !p.exists())) {
                    return Err(tr("Choose a Wine prefix or create one with New prefix.").into());
                }
                match key {
                    "backup" => {
                        fs::create_dir_all(&backups)?;
                        if backups.canonicalize()?.starts_with(p.canonicalize()?) {
                            return Err(tr("Backup directory inside prefix").into());
                        }
                        let n = name()?;
                        let file = fs::File::create_new(backups.join(format!("{n}.tar.gz")))?;
                        check(
                            Command::new("tar")
                                .stdout(file)
                                .args(["-czf", "-", "-C"])
                                .arg(p.parent().ok_or(tr("Missing parent"))?)
                                .arg("--")
                                .arg(p.file_name().ok_or(tr("Missing name"))?),
                        )?;
                        return Ok(message!(
                            "Saved {n}.tar.gz in {}",
                            "Lagra {n}.tar.gz i {}",
                            backups.display()
                        ));
                    }
                    "stop" => {
                        check(Command::new(&server).env("WINEPREFIX", &p).arg("-k"))?;
                        let mut child = Command::new(server)
                            .env("WINEPREFIX", &p)
                            .arg("-w")
                            .spawn()?;
                        let start = Instant::now();
                        loop {
                            if let Some(s) = child.try_wait()? {
                                if s.success() {
                                    return Ok(tr("Wine stopped for this prefix.").into());
                                }
                                return Err(tr("Unable to confirm shutdown").into());
                            }
                            if start.elapsed() > Duration::from_secs(10) {
                                let _ = child.kill();
                                let _ = child.wait();
                                return Err(tr(
                                    "Still waiting after 10 seconds. Check Task manager.",
                                )
                                .into());
                            }
                            thread::sleep(Duration::from_millis(100));
                        }
                    }
                    "launch" | "winecfg" | "taskmgr" | "regedit" | "control" | "uninstaller"
                    | "winetricks" => {
                        if proton {
                            if !wine.is_file() {
                                return Err(tr("Proton installation missing").into());
                            }
                            if !runners::has_umu() {
                                return Err(
                                    tr("Install umu-run to launch Proton applications.").into()
                                );
                            }
                        }
                        let mut cmd = if key == "winetricks" {
                            let mut c = Command::new("winetricks");
                            c.env("WINE", wine)
                                .env("WINESERVER", &server)
                                .env("WINEPREFIX", &p);
                            c
                        } else {
                            runners::command(wine, &p, self.game && key == "launch")?
                        };
                        if key == "launch" {
                            let exe = Path::new(&self.exe);
                            if !exe.is_absolute() || !exe.is_file() {
                                return Err(tr("Select an existing executable.").into());
                            }
                            cmd.current_dir(exe.parent().unwrap())
                                .arg(exe)
                                .args(shlex::split(&self.args).ok_or(tr("Check argument quotes"))?);
                        } else if key != "winetricks" {
                            cmd.arg(key);
                        }
                        if proton && p.exists() {
                            dialog(&["--warningyesno",&message!("Proton may change this existing prefix:\n{}\n\nUse a separate prefix for testing. Continue anyway?", "Proton kan endra dette prefikset:\n{}\n\nBruk eit eige prefiks til testing. Vil du halda fram?",p.display())])?;
                        }
                        let mut child = cmd.spawn()?;
                        thread::spawn(move || {
                            let _ = child.wait();
                        });
                        return Ok(tr("Launch requested.").into());
                    }
                    _ => return Err(tr("Unknown action").into()),
                }
            }
        }
        Ok(tr("Ready").into())
    }
}
fn theme_index(value: &str) -> i32 {
    value
        .trim()
        .parse::<i32>()
        .ok()
        .filter(|i| (0..=3).contains(i))
        .unwrap_or(0)
}

#[test]
fn theme_settings() {
    for i in 0..4 {
        assert_eq!(theme_index(&i.to_string()), i);
    }
    for bad in ["", "-1", "4", "bad"] {
        assert_eq!(theme_index(bad), 0);
    }
}

fn main() -> Result<()> {
    let app = App::new()?;
    slint::set_xdg_app_id("wineverk")?;
    locale::setup(&app);
    let saved = fs::read_to_string(data().join("theme")).unwrap_or_default();
    app.global::<Theme>().set_index(theme_index(&saved));
    let window = app.as_weak();
    app.on_theme_changed(move |index| {
        let result = fs::create_dir_all(data())
            .and_then(|_| fs::write(data().join("theme"), index.to_string()));
        if let Some(ui) = window.upgrade() {
            ui.set_status(match result {
                Ok(()) => tr("Theme saved").into(),
                Err(e) => message!(
                    "Could not save theme — {e}",
                    "Klarte ikkje å lagra temaet — {e}"
                )
                .into(),
            });
        }
    });
    app.set_prefix(home().join(".wine").to_string_lossy().as_ref().into());
    app.set_runner(runners::default_runner().into());
    runners::refresh(&app);
    app.set_status(tr("Ready").into());
    prefixes::refresh(&app);
    let weak = app.as_weak();
    app.on_action(move |key| {
        let Some(a) = weak.upgrade() else { return };
        if a.get_busy() {
            return;
        }
        if key.as_str() == "prefix-scan" {
            if !a.get_scanning() {
                prefixes::refresh(&a);
            }
            return;
        }
        if key.as_str() == "scan" {
            runners::refresh(&a);
            a.set_status(tr("Runner list refreshed").into());
            return;
        }
        let mut profile = Profile {
            prefix: a.get_prefix().to_string(),
            exe: a.get_program().to_string(),
            wine: a.get_runner().to_string(),
            args: a.get_args().to_string(),
            game: a.get_gaming(),
        };
        a.set_busy(true);
        a.set_status(tr("Working…").into());
        let ui = weak.clone();
        let key = key.to_string();
        thread::spawn(move || {
            let result = profile.run(&key);
            let success = result.is_ok();
            let mut message = result.unwrap_or_else(|e| e.to_string());
            if success
                && (key == "launch" || (key == "folder" && prefix(Path::new(&profile.prefix))))
            {
                if let Err(e) = prefixes::remember(&profile.prefix) {
                    message.push_str(&message!(
                        " · Cannot remember prefix: {e}",
                        " · Klarte ikkje å lagra prefikset: {e}"
                    ));
                }
            }
            let _ = ui.upgrade_in_event_loop(move |a| {
                profile.show(&a);
                if success
                    && matches!(
                        key.as_str(),
                        "folder" | "new" | "restore" | "recent" | "save" | "launch"
                    )
                    && !a.get_scanning()
                {
                    prefixes::refresh(&a);
                }
                if matches!(key.as_str(), "custom" | "default" | "recent") {
                    runners::refresh(&a);
                }
                a.set_status(message.into());
                a.set_busy(false);
            });
        });
    });
    status::monitor(&app);
    app.run()?;
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn old_profile() {
        let p = read(
            "NAME=Demo\nPREFIX=/tmp/My Wine\nEXE=/tmp/test.exe\nARGS=--name=a=b\nGAMEMODE=1\n",
        );
        assert_eq!(p.prefix, "/tmp/My Wine");
        assert_eq!(p.args, "--name=a=b");
        assert!(p.game);
        assert_eq!(p.wine, "wine");
    }
    #[test]
    fn bad_prefix() {
        let mut p = read("PREFIX=/\n");
        assert!(p.run("stop").is_err());
    }
    #[test]
    fn quoted_args() {
        assert_eq!(
            shlex::split("--name 'two words'").unwrap(),
            ["--name", "two words"]
        );
    }

    #[test]
    fn stop_is_scoped_to_selected_prefix() {
        use std::os::unix::fs::PermissionsExt;
        let root = env::temp_dir().join(format!("wineverk-test-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let dest = root.join("Selected prefix");
        fs::create_dir_all(dest.join("drive_c")).unwrap();
        fs::write(dest.join("system.reg"), "").unwrap();
        let stub = root.join("wineserver");
        fs::write(
            &stub,
            "#!/bin/sh\necho \"$WINEPREFIX $1\" >> \"$WINEPREFIX/calls\"\n",
        )
        .unwrap();
        fs::set_permissions(&stub, fs::Permissions::from_mode(0o700)).unwrap();
        let mut profile = read(&format!(
            "WINE={}/wine\nPREFIX={}\n",
            root.display(),
            dest.display()
        ));
        profile.run("stop").unwrap();
        let events = fs::read_to_string(dest.join("calls")).unwrap();
        assert_eq!(events, format!("{0} -k\n{0} -w\n", dest.display()));
        fs::remove_dir_all(root).unwrap();
    }
}

fn archive_profile(base: &Path, chosen: &Path) -> Result<()> {
    if chosen.parent() != Some(base.join("applications").as_path())
        || !chosen.extension().is_some_and(|e| e == "conf")
        || !chosen.symlink_metadata()?.is_file()
    {
        return Err(tr("Not a WineVerk profile").into());
    }
    let dir = base.join("removed-profiles");
    fs::create_dir_all(&dir)?;
    let id = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_nanos();
    let dest = dir.join(id.to_string());
    fs::create_dir(&dest)?;
    fs::rename(chosen, dest.join(chosen.file_name().unwrap()))?;
    Ok(())
}
#[test]
fn archive_only_config() {
    let base = env::temp_dir().join(format!("wt-archive-{}", std::process::id()));
    fs::create_dir(&base).unwrap();
    fs::create_dir(base.join("applications")).unwrap();
    let p = base.join("applications/demo.conf");
    fs::write(&p, "NAME=Demo").unwrap();
    let unrelated = base.join("test.conf");
    fs::write(&unrelated, "keep").unwrap();
    assert!(archive_profile(&base, &unrelated).is_err());
    archive_profile(&base, &p).unwrap();
    assert!(!p.exists() && unrelated.exists());
    let dest = fs::read_dir(base.join("removed-profiles"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    assert!(dest.join("demo.conf").is_file());
    fs::remove_dir_all(base).unwrap();
}

#[test]
fn upgrade_keeps_profiles_and_settings() {
    let h = env::temp_dir().join(format!("wineverk-upgrade-{}", std::process::id()));
    fs::create_dir(&h).unwrap();
    let new = h.join(".local/share/wineverk");
    let old = h.join(".local/share/wine-tools");
    assert_eq!(storage_for(&h), new);
    fs::create_dir_all(old.join("applications")).unwrap();
    for (file, value) in [
        ("theme", "3"),
        ("default-runner", "wine"),
        ("custom-runners", "/opt/wine/bin/wine"),
        ("known-prefixes", "/games/test"),
        ("applications/test.conf", "NAME=Demo"),
    ] {
        fs::write(old.join(file), value).unwrap();
        assert_eq!(
            fs::read_to_string(storage_for(&h).join(file)).unwrap(),
            value
        );
    }
    assert!(!new.exists());
    fs::create_dir(&new).unwrap();
    assert_eq!(storage_for(&h), new);
    fs::remove_dir_all(h).unwrap();
}
