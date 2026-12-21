use super::*;
use std::collections::{BTreeMap, BTreeSet};
#[derive(Default)]
struct Entry {
    path: String,
    profiles: BTreeSet<String>,
    exists: bool,
    remembered: bool,
}
type Index = BTreeMap<PathBuf, Entry>;
fn add(index: &mut Index, path: &Path, profile: Option<String>, remembered: bool) {
    if !path.is_absolute() {
        return;
    }
    let valid = prefix(path);
    if !valid && profile.is_none() {
        return;
    }
    let id = path.canonicalize().unwrap_or_else(|_| path.to_owned());
    let item = index.entry(id).or_insert_with(|| Entry {
        path: path.display().to_string(),
        exists: valid,
        ..Entry::default()
    });
    if let Some(name) = profile {
        item.profiles.insert(name);
    }
    item.remembered |= remembered;
}
fn children(dir: &Path) -> impl Iterator<Item = PathBuf> {
    fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
}
fn scan(h: &Path, selected: &str) -> Vec<Entry> {
    let mut index = Index::new();
    let base = storage_for(h);
    let old = h.join(".local/share/wineqgui");
    add(&mut index, Path::new(selected), None, false);
    add(&mut index, &h.join(".wine"), None, false);
    for path in children(h).filter(|p| {
        p.file_name()
            .is_some_and(|s| s.to_string_lossy().starts_with(".wine"))
    }) {
        add(&mut index, &path, None, false);
    }
    for root in [
        base.join("prefixes"),
        old.join("prefixes"),
        h.join("Games"),
        h.join(".local/share/bottles/bottles"),
        h.join(".var/app/com.usebottles.bottles/data/bottles/bottles"),
        h.join("Games/Heroic/Prefixes/default"),
    ] {
        for dir in children(&root) {
            add(&mut index, &dir, None, false);
            for sub in ["pfx", "prefix"] {
                add(&mut index, &dir.join(sub), None, false);
            }
        }
    }
    let mut libraries = BTreeSet::new();
    for root in [
        ".steam/steam",
        ".steam/root",
        ".local/share/Steam",
        ".var/app/com.valvesoftware.Steam/data/Steam",
    ] {
        let apps = h.join(root).join("steamapps");
        if let Ok(vdf) = fs::read_to_string(apps.join("libraryfolders.vdf")) {
            for line in vdf.lines() {
                let mut fields = line.split('"');
                if fields.nth(1) == Some("path") {
                    if let Some(path) = fields.nth(1).filter(|p| p.starts_with('/')) {
                        libraries.insert(Path::new(path).join("steamapps"));
                    }
                }
            }
        }
        if let Ok(p) = apps.canonicalize() {
            libraries.insert(p);
        }
    }
    for apps in libraries {
        for dir in children(&apps.join("compatdata")) {
            add(&mut index, &dir.join("pfx"), None, false);
        }
    }
    for path in fs::read_to_string(base.join("known-prefixes"))
        .unwrap_or_default()
        .lines()
    {
        add(&mut index, Path::new(path), None, true);
    }
    for root in [base, old] {
        for path in children(&root.join("applications")) {
            if !path.extension().is_some_and(|s| s == "conf") || !path.is_file() {
                continue;
            }
            if let Ok(text) = fs::read_to_string(&path) {
                let profile = read(&text);
                let name = text
                    .lines()
                    .find_map(|l| l.strip_prefix("NAME="))
                    .filter(|s| !s.is_empty())
                    .map(str::to_owned)
                    .unwrap_or_else(|| {
                        path.file_stem()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .into_owned()
                    });
                add(&mut index, Path::new(&profile.prefix), Some(name), false);
            }
        }
    }
    let mut rows: Vec<_> = index.into_values().collect();
    rows.sort_by_key(|r| {
        (
            r.path != selected,
            !r.exists,
            r.profiles.is_empty(),
            !r.remembered,
            r.path.to_lowercase(),
        )
    });
    rows
}
fn title(row: &Entry) -> String {
    let p = Path::new(&row.path);
    let name = if p.ends_with("pfx") || p.ends_with("prefix") {
        p.parent().unwrap_or(p)
    } else {
        p
    };
    let name = name.file_name().unwrap_or_default().to_string_lossy();
    let label = if p.ends_with("pfx")
        && p.parent()
            .and_then(Path::parent)
            .is_some_and(|p| p.ends_with("compatdata"))
    {
        let manifest = p
            .ancestors()
            .nth(3)
            .unwrap_or(p)
            .join(format!("appmanifest_{name}.acf"));
        fs::read_to_string(manifest)
            .ok()
            .and_then(|s| steam_name(&s))
            .map(|game| format!("Steam · {game} ({name})"))
            .unwrap_or_else(|| format!("Steam · {name}"))
    } else {
        name.into_owned()
    };
    let mut parts = vec![label];
    if !row.exists {
        parts.push(tr("Unavailable").into())
    }
    if !row.profiles.is_empty() {
        parts.push(message!(
            "Profiles: {}",
            "Profilar: {}",
            row.profiles.iter().cloned().collect::<Vec<_>>().join(", ")
        ))
    } else if row.remembered {
        parts.push(tr("Remembered").into())
    }
    parts.join("   ·   ")
}
pub fn remember(path: &str) -> Result<()> {
    if path.contains(['\n', '\r']) || !Path::new(path).is_absolute() {
        return Err(tr("Invalid prefix path").into());
    }
    let file = data().join("known-prefixes");
    if !fs::read_to_string(&file)
        .unwrap_or_default()
        .lines()
        .any(|s| s == path)
    {
        fs::create_dir_all(data())?;
        writeln!(
            fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(file)?,
            "{path}"
        )?;
    }
    Ok(())
}
pub fn refresh(a: &App) {
    let selected = a.get_prefix().to_string();
    let weak = a.as_weak();
    a.set_scanning(true);
    thread::spawn(move || {
        let language = locale::nynorsk();
        let rows = scan(&home(), &selected);
        let labels = rows.iter().map(title).collect();
        let paths = rows.into_iter().map(|r| r.path).collect();
        let _ = weak.upgrade_in_event_loop(move |a| {
            if language != locale::nynorsk() || a.get_prefix().as_str() != selected {
                refresh(&a);
                return;
            }
            a.set_prefix_paths(runners::model(paths));
            a.set_prefix_labels(runners::model(labels));
            a.set_scanning(false);
        });
    });
}
#[test]
fn prefix_sources() {
    use std::os::unix::fs::symlink;
    let h = env::temp_dir().join(format!("wt-index-{}", std::process::id()));
    fs::create_dir(&h).unwrap();
    for d in [
        ".wine",
        ".wine-jamstix",
        "Games/utherverse",
        "Other Disk/test",
        ".local/share/Steam/steamapps/compatdata/123/pfx",
    ] {
        let dir = h.join(d);
        fs::create_dir_all(dir.join("drive_c")).unwrap();
        fs::write(dir.join("system.reg"), "").unwrap();
    }
    fs::create_dir_all(h.join("Games/invalid/drive_c")).unwrap();
    symlink(h.join(".wine"), h.join("Games/alias")).unwrap();
    for (app, name) in [("wineverk", "A"), ("wineqgui", "B")] {
        let dir = h.join(".local/share").join(app).join("applications");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("app.conf"),
            format!("NAME={name}\nPREFIX={}/.wine-jamstix", h.display()),
        )
        .unwrap();
    }
    fs::write(
        h.join(".local/share/wineverk/known-prefixes"),
        format!("{}/Other Disk/test\n", h.display()),
    )
    .unwrap();
    fs::write(
        h.join(".local/share/wineverk/applications/lost.conf"),
        format!("PREFIX={}/lost", h.display()),
    )
    .unwrap();
    let rows = scan(&h, h.join("Games/utherverse").to_str().unwrap());
    assert_eq!(rows.len(), 6);
    assert!(rows[0].path.ends_with("utherverse"));
    assert!(rows.iter().any(|r| title(r).contains("A, B")));
    assert!(rows.iter().any(|r| title(r).contains("Steam · 123")));
    assert!(!rows.last().unwrap().exists);
    fs::remove_dir_all(h).unwrap();
}

fn steam_name(text: &str) -> Option<String> {
    text.lines().find_map(|line| {
        let mut fields = line.split('"');
        if fields.nth(1)? != "name" {
            return None;
        }
        let value = fields.nth(1)?.trim();
        (!value.is_empty()).then(|| value.to_owned())
    })
}
#[test]
fn steam_title() {
    assert_eq!(
        steam_name(r#""name"   "A Game""#).as_deref(),
        Some("A Game")
    );
    assert!(steam_name("bad").is_none());
}
