//! The binary with a config file and a user theme file.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn dir(name: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Renders a snippet in `cwd` and returns the PNG's bytes. HOME points into `cwd` so a real user config never leaks in.
fn plaq(cwd: &Path, args: &[&str]) -> Vec<u8> {
    plaq_in(cwd, None, args)
}

fn plaq_in(cwd: &Path, xdg: Option<&Path>, args: &[&str]) -> Vec<u8> {
    let out = cwd.join("out.png");
    let mut child = Command::new(env!("CARGO_BIN_EXE_plaq"))
        .current_dir(cwd)
        .env("HOME", cwd)
        .env_remove("XDG_CONFIG_HOME")
        .envs(xdg.map(|x| ("XDG_CONFIG_HOME", x)))
        .args(["-", "-l", "ts", "--scale", "1", "-o", "out.png"])
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    std::io::Write::write_all(&mut child.stdin.take().unwrap(), b"const a = 1;\n").unwrap();
    let done = child.wait_with_output().unwrap();
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    std::fs::read(out).unwrap()
}

#[test]
fn config_sets_defaults_and_flags_override_it() {
    let d = dir("cli-config");
    let plain = plaq(&d, &["--theme", "candy", "--light", "-p", "16"]);
    std::fs::write(d.join("plaq.json"), r#"{ "theme": "candy", "light": true, "padding": 16 }"#).unwrap();
    assert_eq!(plaq(&d, &[]), plain, "the config alone gives the same image as the flags");
    assert_ne!(plaq(&d, &["--theme", "brick"]), plain, "a flag beats the config");
    assert_eq!(plaq(&d, &["--dark"]), plaq(&d, &["--theme", "candy", "--dark", "-p", "16"]), "--dark beats light in the config");
}

#[test]
fn ligatures_are_on_unless_the_flag_or_config_turns_them_off() {
    let d = dir("cli-ligatures");
    let render = |args: &[&str]| {
        let mut child = Command::new(env!("CARGO_BIN_EXE_plaq"))
            .current_dir(&d)
            .env("HOME", &d)
            .env_remove("XDG_CONFIG_HOME")
            .args(["-", "-l", "ts", "--scale", "1", "--font", "fira-code", "-o", "out.png"])
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        std::io::Write::write_all(&mut child.stdin.take().unwrap(), b"const f = (a) => a === 1;\n").unwrap();
        assert!(child.wait().unwrap().success());
        std::fs::read(d.join("out.png")).unwrap()
    };
    let on = render(&[]);
    let off = render(&["--no-ligatures"]);
    assert_ne!(on, off);
    std::fs::write(d.join("plaq.json"), r#"{ "ligatures": false }"#).unwrap();
    assert_eq!(render(&[]), off, "the config turns them off");
    std::fs::write(d.join("plaq.json"), r#"{ "ligatures": true }"#).unwrap();
    assert_eq!(render(&["--no-ligatures"]), off, "the flag beats the config");
    assert_eq!(render(&[]), on);
}

#[test]
fn config_theme_path_starts_from_the_config_folder() {
    let d = dir("cli-config-path");
    std::fs::create_dir_all(d.join("conf")).unwrap();
    std::fs::write(d.join("conf/mine.json"), r#"{ "extends": "candy" }"#).unwrap();
    let plain = plaq(&d, &["--theme", "candy"]);
    let xdg = d.join("xdg");
    std::fs::create_dir_all(xdg.join("plaq")).unwrap();
    std::fs::write(xdg.join("plaq/config.json"), r#"{ "theme": "../../conf/mine.json" }"#).unwrap();
    assert_eq!(plaq_in(&d, Some(&xdg), &[]), plain);
}

#[test]
fn a_user_theme_file_with_a_look_renders() {
    let d = dir("cli-user-theme");
    std::fs::write(
        d.join("mine.json"),
        r##"{ "extends": "candy", "background": { "to": "#102030" },
              "look": { "window": { "radius": 2 }, "under": [{ "rect": { "x": 0, "y": 0, "w": "w", "h": 4, "fill": "#ff0000" } }] } }"##,
    )
    .unwrap();
    let mine = plaq(&d, &["--theme", "mine.json"]);
    assert_eq!(mine[..4], [0x89, b'P', b'N', b'G']);
    assert_ne!(mine, plaq(&d, &["--theme", "candy"]));
}

#[test]
fn a_bad_look_names_the_file_and_expression() {
    let d = dir("cli-bad-look");
    std::fs::write(d.join("bad.json"), r#"{ "extends": "candy", "look": { "under": [{ "rect": { "x": "wx +", "y": 0, "w": 1, "h": 1, "fill": "fg" } }] } }"#).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_plaq")).current_dir(&d).env("HOME", &d).args(["-", "--theme", "bad.json"]).stdin(Stdio::null()).output().unwrap();
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success() && err.contains("bad.json") && err.contains("wx +"), "{err}");
}
