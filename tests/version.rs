use std::process::Command;

#[test]
fn version_prints_the_crate_version() {
    for flag in ["--version", "-V"] {
        let out = Command::new(env!("CARGO_BIN_EXE_wingmux"))
            .arg(flag)
            .output()
            .expect("run wingmux");
        assert!(out.status.success(), "{flag} must exit 0");
        let stdout = String::from_utf8(out.stdout).unwrap();
        assert_eq!(stdout, format!("wingmux {}\n", env!("CARGO_PKG_VERSION")));
    }
}
