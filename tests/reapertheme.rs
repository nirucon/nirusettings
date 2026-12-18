//! The wood cheeks setting (NIRUX AUDIO) also rebuilds the REAPER theme
//! NIRUX Studio Wood: its apply mode runs `nirux-reapertheme sync-wood
//! --quiet`, an optional command that is skipped quietly where the extra
//! is not installed. A fake `nirux-reapertheme` on PATH stands in for the
//! real one; nothing outside a temporary directory is touched.
use nirusettings::cli;
use nirusettings::schema;
use nirusettings::store::Store;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

fn script(dir: &Path, name: &str, body: &str) {
    let p = dir.join(name);
    std::fs::write(&p, format!("#!/bin/sh\n{body}\n")).unwrap();
    std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
}

#[test]
fn cheeks_rebuild_the_reaper_theme() {
    let (schemas, errors) = schema::builtin();
    assert!(errors.is_empty(), "{errors:?}");
    let s = schemas
        .iter()
        .find(|s| s.component == "nirux-audio")
        .expect("the nirux-audio schema");
    let cheeks = s.settings.iter().find(|st| st.key == "cheeks").unwrap();
    let mode = &s.modes[cheeks.apply.as_deref().expect("its own apply mode")];
    assert_eq!(mode.run, ["nirux-reapertheme", "sync-wood", "--quiet"]);
    assert!(mode.optional && mode.live);
    // The other settings of the file keep the plain watch mode.
    assert!(s.modes[&s.apply].run.is_empty());

    let tmp = std::env::temp_dir().join(format!("nirusettings-wood-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    let bin = tmp.join("bin");
    let home = tmp.join("config");
    std::fs::create_dir_all(&bin).unwrap();
    std::fs::create_dir_all(&home).unwrap();
    // Only the fake and the system's own tools: a real nirux-reapertheme
    // in ~/.local/bin must not run.
    std::env::set_var("PATH", format!("{}:/usr/bin:/bin", bin.display()));
    std::env::set_var("XDG_CONFIG_HOME", &home);
    std::env::remove_var("NIRUSETTINGS_NO_APPLY");
    assert!(
        nirusettings::paths::which("nirux-reapertheme").is_none(),
        "a nirux-reapertheme outside the test's PATH"
    );

    // Not installed: written, the hook skipped quietly (no "not applied").
    assert!(mode.command().is_empty());
    let mut store = Store::new(schemas.clone());
    let msg = cli::set(&mut store, "nirux-audio:cheeks", Some("ebony")).unwrap();
    assert!(!msg.contains("not installed"), "{msg}");
    let file = home.join("nirux-audio/config.toml");
    let text = std::fs::read_to_string(&file).unwrap();
    assert!(text.contains("cheeks = \"ebony\""), "{text}");

    // Installed: run after the file is written, with the new value in it.
    let log = tmp.join("rt.log");
    script(
        &bin,
        "nirux-reapertheme",
        &format!(
            "echo \"$* $(grep -c 'cheeks = \"walnut\"' '{}')\" >> '{}'",
            file.display(),
            log.display()
        ),
    );
    assert_eq!(mode.command(), mode.run);
    let msg = cli::set(&mut store, "nirux-audio:cheeks", Some("walnut")).unwrap();
    assert!(msg.contains("NIRUX Studio Wood"), "{msg}");
    assert_eq!(
        std::fs::read_to_string(&log).unwrap().trim(),
        "sync-wood --quiet 1"
    );
    // A failing hook is reported (the file is still written).
    script(&bin, "nirux-reapertheme", "echo 'it broke' >&2; exit 1");
    let msg = cli::set(&mut store, "nirux-audio:cheeks", Some("off")).unwrap();
    assert!(msg.contains("it broke"), "{msg}");
    assert!(std::fs::read_to_string(&file)
        .unwrap()
        .contains("cheeks = \"off\""));

    let _ = std::fs::remove_dir_all(&tmp);
}

/// A mode that is not optional keeps reporting a missing program.
#[test]
fn optional_only_where_said() {
    let a: schema::Apply =
        toml::from_str("run = [\"nirusettings-no-such-program\"]\nsays = \"x\"\nlive = true\n")
            .unwrap();
    assert!(!a.optional);
    assert_eq!(a.command(), a.run);
    let b: schema::Apply =
        toml::from_str("run = [\"nirusettings-no-such-program\"]\nsays = \"x\"\noptional = true\n")
            .unwrap();
    assert!(b.command().is_empty());
}
