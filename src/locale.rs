use super::*;
use std::sync::atomic::{AtomicBool, Ordering};
static NN: AtomicBool = AtomicBool::new(false);
pub fn nynorsk() -> bool {
    NN.load(Ordering::Relaxed)
}
pub fn tr(s: &'static str) -> &'static str {
    if !nynorsk() {
        return s;
    }
    match s {
        "Cancelled" => "Avbrote",
        "Enter a new name" => "Skriv inn eit nytt namn",
        "Invalid name" => "Ugyldig namn",
        "Enter a Wine executable" => "Vel ei køyrbar Wine-fil",
        "This action requires Wine. Proton launches use UMU." => {
            "Denne handlinga krev Wine. Proton brukar UMU."
        }
        "All files (*)" => "Alle filer (*)",
        "Runner added" => "Køyremiljø lagt til",
        "Default runner saved" => "Standard køyremiljø lagra",
        "Windows applications (*.exe *.EXE);;All files (*)" => {
            "Windows-program (*.exe *.EXE);;Alle filer (*)"
        }
        "No profiles found. Select an executable and use Save as." => {
            "Fann ingen profilar. Vel ei programfil og bruk «Lagra som»."
        }
        "Choose a profile" => "Vel ein profil",
        "Invalid selection" => "Ugyldig val",
        "Load profile" => "Opna profil",
        "Remove profile…" => "Fjern profil…",
        "Profile moved to removed-profiles. Prefix kept." => {
            "Profilen er flytta til removed-profiles. Prefikset er teke vare på."
        }
        "Profile loaded. Check the Wine executable before launching." => {
            "Profilen er opna. Kontroller køyremiljøet før du startar."
        }
        "Choose an executable and an absolute prefix path." => {
            "Vel ei programfil og ein fullstendig sti til prefikset."
        }
        "Invalid line break" => "Ugyldig linjeskift",
        "New Wine prefix" => "Nytt Wine-prefiks",
        "Gaming (GameMode)" => "Spel (GameMode)",
        "Wine prefix (*.tar.gz)" => "Wine-prefiks (*.tar.gz)",
        "Invalid prefix archive. Check the newly created folder." => {
            "Ugyldig prefiksarkiv. Kontroller den nye mappa."
        }
        "Choose a Wine prefix or create one with New prefix." => {
            "Vel eit Wine-prefiks eller opprett eit med «Nytt prefiks»."
        }
        "Backup directory inside prefix" => "Mappa for tryggleikskopiar ligg i prefikset",
        "Missing parent" => "Manglar overordna mappe",
        "Missing name" => "Manglar namn",
        "Wine stopped for this prefix." => "Wine er stoppa for dette prefikset.",
        "Unable to confirm shutdown" => "Klarte ikkje å stadfesta at Wine er stoppa",
        "Still waiting after 10 seconds. Check Task manager." => {
            "Ventar framleis etter 10 sekund. Sjekk oppgåvehandsamaren."
        }
        "Proton installation missing" => "Finn ikkje Proton-installasjonen",
        "Install umu-run to launch Proton applications." => {
            "Installer umu-run for å starta Proton-program."
        }
        "Select an existing executable." => "Vel ei programfil som finst.",
        "Check argument quotes" => "Kontroller hermeteikna i startargumenta",
        "Launch requested." => "Bad om programstart.",
        "Unknown action" => "Ukjend handling",
        "Ready" => "Klar",
        "Theme saved" => "Tema lagra",
        "Runner list refreshed" => "Lista over køyremiljø er oppdatert",
        "Working…" => "Arbeider…",
        "Not a WineVerk profile" => "Dette er ikkje ein WineVerk-profil",
        "System Wine" => "System-Wine",
        "  (missing)" => "  (manglar)",
        "UMU available" => "UMU tilgjengeleg",
        "UMU missing" => "UMU manglar",
        "Choose an executable Wine binary or a Proton file named proton." => {
            "Vel ei køyrbar Wine-fil eller ei Proton-fil med namnet proton."
        }
        "Invalid Proton directory" => "Ugyldig Proton-mappe",
        "Unavailable" => "Ikkje tilgjengeleg",
        "Remembered" => "Lagra",
        "Invalid prefix path" => "Ugyldig sti til prefikset",
        "System Wine unavailable" => "Finn ikkje Wine på systemet",
        _ => s,
    }
}
fn norwegian(value: &str) -> bool {
    matches!(
        value
            .split(['_', '-', '.', '@'])
            .next()
            .unwrap_or("")
            .to_ascii_lowercase()
            .as_str(),
        "nn" | "nb" | "no"
    )
}
fn resolve(choice: i32, system: &str) -> bool {
    match choice {
        1 => true,
        2 => false,
        _ => norwegian(system),
    }
}
fn apply(a: &App, index: i32) {
    let system = ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .filter_map(|k| env::var(k).ok())
        .find(|s| !s.is_empty())
        .unwrap_or_default();
    let nn = resolve(index, &system);
    NN.store(nn, Ordering::Relaxed);
    a.set_nn(nn);
    a.set_language(index);
}
pub fn setup(a: &App) {
    let file = data().join("language");
    let stored = fs::read_to_string(&file).unwrap_or_default();
    let options = ["system", "nn", "en"];
    apply(
        a,
        options
            .iter()
            .position(|s| *s == stored.trim())
            .unwrap_or(0) as i32,
    );
    let weak = a.as_weak();
    let reset = slint::Timer::default();
    a.on_language_changed(move |index| {
        let Some(a) = weak.upgrade() else { return };
        let Some(code) = options.get(index as usize) else {
            return;
        };
        apply(&a, index);
        runners::refresh(&a);
        if !a.get_scanning() {
            prefixes::refresh(&a);
        }
        let result = fs::create_dir_all(data()).and_then(|_| fs::write(&file, code));
        reset.stop();
        match result {
            Ok(()) => {
                let saved = if nynorsk() { "Språkval lagra" } else { "Language saved" };
                a.set_status(saved.into());
                let window = a.as_weak();
                reset.start(slint::TimerMode::SingleShot, Duration::from_secs(5), move || {
                    let Some(app) = window.upgrade() else { return };
                    if should_reset(app.get_status().as_str(), saved, app.get_busy()) {
                        app.set_status(tr("Ready").into());
                    }
                });
            }
            Err(e) => a.set_status(message!(
                "Could not save language — {e}",
                "Klarte ikkje å lagra språkvalet — {e}"
            ).into()),
        }
    });
}
#[test]
fn automatic_language() {
    for lang in ["nn_NO.UTF-8", "nb_NO", "no", "nn-NO"] {
        assert!(resolve(0, lang));
    }
    for lang in ["C", "en_GB.UTF-8", "de_DE", ""] {
        assert!(!resolve(0, lang));
    }
}
#[test]
fn override_system() {
    assert!(resolve(1, "en_US"));
    assert!(!resolve(2, "nn_NO.UTF-8"));
}

fn should_reset(current: &str, saved: &str, busy: bool) -> bool {
    !busy && current == saved
}

#[test]
fn language_notice_keeps_newer_status() {
    for saved in ["Språkval lagra", "Language saved"] {
        assert!(should_reset(saved, saved, false));
        assert!(!should_reset("Tema lagra", saved, false));
        assert!(!should_reset(saved, saved, true));
    }
}
