use super::*;
use slint::{ModelRc, SharedString, VecModel};
use std::{collections::BTreeMap, os::unix::fs::PermissionsExt};

fn executable(p: &Path) -> bool {
    p.metadata()
        .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}
fn lookup(name: &str) -> Option<PathBuf> {
    env::split_paths(&env::var_os("PATH").unwrap_or_default())
        .filter(|p| p.is_absolute())
        .map(|p| p.join(name))
        .find(|p| executable(p))
}
pub fn proton(p: &Path) -> bool {
    p.file_name().is_some_and(|f| f == "proton")
}
fn check_dir(root: &Path, found: &mut BTreeMap<PathBuf, PathBuf>) {
    for suffix in ["proton", "bin/wine", "bin/wine64"] {
        let p = root.join(suffix);
        if executable(&p) {
            found
                .entry(p.canonicalize().unwrap_or_else(|_| p.clone()))
                .or_insert(p);
            break;
        }
    }
}
fn children(root: &Path) -> impl Iterator<Item = PathBuf> {
    fs::read_dir(root)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
}
fn scan(h: &Path) -> Vec<String> {
    let mut found = BTreeMap::new();
    let mut roots = vec![PathBuf::from("/opt")];
    for base in [
        h.join(".local/share"),
        h.join(".var/app/net.lutris.Lutris/data"),
        h.join(".var/app/com.usebottles.bottles/data"),
        h.join(".var/app/com.heroicgameslauncher.hgl/data"),
    ] {
        for sub in [
            "lutris/runners/wine",
            "lutris/runners/proton",
            "bottles/runners",
            "umu",
            "Steam/compatibilitytools.d",
            "compatibilitytools.d",
        ] {
            roots.push(base.join(sub));
        }
    }
    for base in [
        h.join(".config/heroic/tools"),
        h.join(".var/app/com.heroicgameslauncher.hgl/config/heroic/tools"),
    ] {
        roots.push(base.join("wine"));
        roots.push(base.join("proton"));
    }
    for steam in [
        h.join(".steam/steam"),
        h.join(".steam/root"),
        h.join(".local/share/Steam"),
        h.join(".var/app/com.valvesoftware.Steam/data/Steam"),
    ] {
        roots.push(steam.join("compatibilitytools.d"));
        roots.push(steam.join("steamapps/common"));
        if let Ok(vdf) = fs::read_to_string(steam.join("steamapps/libraryfolders.vdf")) {
            for line in vdf.lines() {
                let mut parts = line.split('"');
                if parts.nth(1) == Some("path") {
                    if let Some(path) = parts.nth(1).filter(|p| p.starts_with('/')) {
                        roots.push(Path::new(path).join("steamapps/common"));
                    }
                }
            }
        }
    }
    roots.sort();
    roots.dedup();
    for dir in roots {
        for child in children(&dir) {
            if dir.ends_with("steamapps/common") && !child.join("proton").is_file() {
                continue;
            }
            check_dir(&child, &mut found);
        }
    }
    let mut list = vec!["wine".to_string()];
    if let Some(p) = lookup("wine") {
        found.remove(&p.canonicalize().unwrap_or(p));
    }
    list.extend(found.into_values().map(|p| p.display().to_string()));
    list
}
fn file(key: &str) -> String {
    fs::read_to_string(data().join(key)).unwrap_or_default()
}
pub fn default_runner() -> String {
    let v = file("default-runner");
    if v.is_empty() {
        "wine".into()
    } else {
        v
    }
}
pub fn model(v: Vec<String>) -> ModelRc<SharedString> {
    ModelRc::new(VecModel::from(
        v.into_iter().map(SharedString::from).collect::<Vec<_>>(),
    ))
}
fn label(raw: &str) -> String {
    if raw == "wine" {
        return tr("System Wine").into();
    }
    let p = Path::new(raw);
    let folder = p
        .parent()
        .map(|d| {
            if d.ends_with("bin") {
                d.parent().unwrap_or(d)
            } else {
                d
            }
        })
        .unwrap_or(p);
    let name = folder.file_name().unwrap_or_default().to_string_lossy();
    if proton(p) {
        format!("Proton · {name}")
    } else {
        format!("Wine · {name}")
    }
}
pub fn refresh(a: &App) {
    let mut list = scan(&home());
    let default = default_runner();
    let current = a.get_runner().to_string();
    for item in file("custom-runners").lines().chain([&*default, &*current]) {
        if !item.is_empty() && !list.iter().any(|p| p == item) {
            list.push(item.into());
        }
    }
    let mut labels = vec![];
    let mut paths = vec![];
    for raw in &list {
        let path = if raw == "wine" {
            lookup(raw).unwrap_or_default()
        } else {
            PathBuf::from(raw)
        };
        let mut title = label(raw);
        if raw == &default {
            title.push_str("  ★")
        }
        if !executable(&path) {
            title.push_str(tr("  (missing)"))
        }
        labels.push(title);
        paths.push(path.display().to_string());
    }
    a.set_umu(
        if lookup("umu-run").is_some() {
            tr("UMU available")
        } else {
            tr("UMU missing")
        }
        .into(),
    );
    let index = list.iter().position(|s| s == &current).unwrap_or(0) as i32;
    a.set_labels(model(labels));
    a.set_paths(model(paths));
    a.set_choices(model(list));
    a.set_runner_index(index);
}
pub fn save(raw: &str, custom: bool) -> Result<()> {
    if raw.contains(['\n', '\r'])
        || !(if raw == "wine" {
            lookup(raw).is_some()
        } else {
            Path::new(raw).is_absolute() && executable(Path::new(raw))
        })
    {
        return Err(tr("Choose an executable Wine binary or a Proton file named proton.").into());
    }
    fs::create_dir_all(data())?;
    if custom {
        if !file("custom-runners").lines().any(|line| line == raw) {
            writeln!(
                fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(data().join("custom-runners"))?,
                "{raw}"
            )?;
        }
    } else {
        fs::write(data().join("default-runner"), raw)?
    }
    Ok(())
}
pub fn command(wine: &Path, p: &Path, game: bool) -> Result<Command> {
    let is_proton = proton(wine);
    let program = if is_proton {
        Path::new("umu-run")
    } else {
        wine
    };
    let mut cmd = if game {
        let mut c = Command::new("gamemoderun");
        c.arg(program);
        c
    } else {
        Command::new(program)
    };
    if is_proton {
        let dir = wine
            .parent()
            .filter(|d| d.is_absolute())
            .ok_or(tr("Invalid Proton directory"))?;
        cmd.env("PROTONPATH", dir).env("GAMEID", "umu-default");
    }
    cmd.env("WINEPREFIX", p);
    Ok(cmd)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn proton_env() {
        let cmd = command(
            Path::new("/opt/GE Proton/proton"),
            Path::new("/tmp/Test prefix"),
            true,
        )
        .unwrap();
        assert_eq!(cmd.get_program(), "gamemoderun");
        assert_eq!(cmd.get_args().next().unwrap(), "umu-run");
        assert!(cmd
            .get_envs()
            .any(|(k, v)| k == "PROTONPATH" && v.unwrap() == "/opt/GE Proton"));
    }
    #[test]
    fn direct_wine() {
        let cmd = command(Path::new("/opt/test/bin/wine"), Path::new("/tmp/P"), false).unwrap();
        assert_eq!(cmd.get_program(), "/opt/test/bin/wine");
        assert!(!cmd.get_envs().any(|(k, _)| k == "PROTONPATH"));
    }
    #[test]
    fn detect() {
        let dir = env::temp_dir().join(format!("wine-scan-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let mut map = BTreeMap::new();
        for f in [
            "GE/proton",
            "GE/bin/wine",
            "Lutris/bin/wine",
            "Steam/Proton/proton",
        ] {
            let path = dir.join(f);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, "").unwrap();
            fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
        }
        for d in ["GE", "Lutris", "Steam/Proton", "GE", "Missing"] {
            check_dir(&dir.join(d), &mut map);
        }
        assert_eq!(map.len(), 3);
        assert!(!map.contains_key(&dir.join("GE/bin/wine")));
        fs::remove_dir_all(dir).unwrap();
    }
}
pub fn has_umu() -> bool {
    lookup("umu-run").is_some()
}

#[test]
fn scan_library_and_lutris() {
    let h = env::temp_dir().join(format!("wine-discovery-{}", std::process::id()));
    fs::create_dir(&h).unwrap();
    let steam = h.join(".local/share/Steam/steamapps");
    fs::create_dir_all(&steam).unwrap();
    fs::write(
        steam.join("libraryfolders.vdf"),
        format!("\t\"path\"\t\"{}/Second Disk\"", h.display()),
    )
    .unwrap();
    let files = [
        "Second Disk/steamapps/common/Proton Experimental/proton",
        ".local/share/lutris/runners/wine/Wine-GE/bin/wine",
        ".var/app/com.valvesoftware.Steam/data/Steam/compatibilitytools.d/GE-Proton/proton",
    ];
    for f in files {
        let p = h.join(f);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(&p, "").unwrap();
        fs::set_permissions(p, fs::Permissions::from_mode(0o755)).unwrap();
    }
    let list = scan(&h);
    for f in files {
        assert!(list.contains(&h.join(f).display().to_string()));
    }
    fs::remove_dir_all(h).unwrap();
}
