//! The NIRU Login look (Appearance, Login screen): the schema, its
//! validation and version gate, and Apply running `nirux login sync
//! --no-password`. A fake `nirux` and `nirulogin` on PATH stand in for the
//! real ones (the real apply needs root and is tested in NIRUX's
//! tests/login-style.sh); nothing outside a temporary directory is touched.
use nirusettings::schema::{self, Kind};
use nirusettings::store::Store;
use nirusettings::{cli, validate};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

fn script(dir: &Path, name: &str, body: &str) {
    let p = dir.join(name);
    std::fs::write(&p, format!("#!/bin/sh\n{body}\n")).unwrap();
    std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
}

#[test]
fn login_style_schema_gate_and_apply() {
    let (schemas, errors) = schema::builtin();
    assert!(errors.is_empty(), "{errors:?}");
    let s = schemas
        .iter()
        .find(|s| s.component == "nirulogin")
        .expect("the nirulogin schema");
    assert_eq!(s.file, "nirux/login.toml");
    assert_eq!(s.binary, "nirulogin");
    assert_eq!(
        s.modes[&s.apply].run,
        ["nirux", "login", "sync", "--no-password"]
    );
    let style = s.settings.iter().find(|st| st.key == "style").unwrap();
    assert_eq!(style.kind, Kind::Enum);
    assert_eq!(style.section, "Appearance");
    assert_eq!(style.label, "Login screen style");
    assert_eq!(
        style.default,
        Some(toml::Value::String("haxxrain-calm".into()))
    );
    let values: Vec<String> = style
        .choices
        .iter()
        .map(|c| schema::plain(&c.value))
        .collect();
    assert_eq!(
        values,
        [
            "haxxrain-calm",
            "ascii",
            "classic",
            "chrome",
            "deck",
            "studio"
        ]
    );
    assert_eq!(
        style.preview,
        ["nirulogin", "--preview", "--style", "{value}"]
    );

    // Validation: only the six names.
    let v = |t: &str| toml::Value::String(t.into());
    for ok in [
        "haxxrain-calm",
        "ascii",
        "classic",
        "chrome",
        "deck",
        "studio",
    ] {
        validate::value(style, &v(ok), &[]).unwrap();
    }
    for bad in ["vaporwave", "", "Deck;rm"] {
        assert!(validate::value(style, &v(bad), &[]).is_err(), "{bad}");
    }
    // The version gate: the new looks need NIRULOGIN 0.4.
    for new in ["chrome", "deck", "studio"] {
        assert!(style.too_new(&v(new), Some("0.3.1")).is_some(), "{new}");
        assert!(style.too_new(&v(new), Some("0.4.0")).is_none(), "{new}");
    }
    assert!(style.too_new(&v("classic"), Some("0.3.1")).is_none());
    // haxxrain-calm needs NIRULOGIN 0.8.
    assert!(style.too_new(&v("haxxrain-calm"), Some("0.7.0")).is_some());
    assert!(style.too_new(&v("haxxrain-calm"), Some("0.8.0")).is_none());

    // Apply, end to end: the file is written and NIRUX is asked to sync.
    let tmp = std::env::temp_dir().join(format!("nirusettings-login-{}", std::process::id()));
    let bin = tmp.join("bin");
    let home = tmp.join("config");
    std::fs::create_dir_all(&bin).unwrap();
    std::fs::create_dir_all(&home).unwrap();
    let log = tmp.join("nirux.log");
    script(
        &bin,
        "nirux",
        &format!("echo \"$*\" >> '{}'", log.display()),
    );
    script(&bin, "nirulogin", "echo 'NIRULOGIN 0.3.1'");
    let path = format!(
        "{}:{}",
        bin.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    std::env::set_var("PATH", path);
    std::env::set_var("XDG_CONFIG_HOME", &home);
    std::env::remove_var("NIRUSETTINGS_NO_APPLY");

    let mut store = Store::new(schemas.clone());
    let refused = cli::set(&mut store, "nirulogin:style", Some("deck")).unwrap_err();
    assert!(refused.contains("0.4"), "{refused}");
    assert!(
        !home.join("nirux/login.toml").exists(),
        "refused, not written"
    );

    script(&bin, "nirulogin", "echo 'NIRULOGIN 0.4.0'");
    let msg = cli::set(&mut store, "nirulogin:style", Some("deck")).unwrap();
    assert!(msg.contains("next time the login screen starts"), "{msg}");
    let text = std::fs::read_to_string(home.join("nirux/login.toml")).unwrap();
    assert!(text.contains("style = \"deck\""), "{text}");
    assert_eq!(
        std::fs::read_to_string(&log).unwrap().trim(),
        "login sync --no-password"
    );
    cli::set(&mut store, "nirulogin:wallpaper", Some("true")).unwrap();
    let text = std::fs::read_to_string(home.join("nirux/login.toml")).unwrap();
    assert!(
        text.contains("wallpaper = true") && text.contains("style = \"deck\""),
        "{text}"
    );
    assert!(cli::set(&mut store, "nirulogin:style", Some("bogus")).is_err());
    let _ = std::fs::remove_dir_all(&tmp);
}
