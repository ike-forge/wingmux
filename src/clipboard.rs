//! The helper-process route to the clipboard, beside tmux's OSC 52: a tmux
//! with `set-clipboard off`, or a terminal without OSC 52, forwards nothing.

use std::io::Write;
use std::process::{Command, Stdio};

/// Read at the edge so the choice stays pure.
struct Reach {
    wsl: bool,
    wayland: bool,
    display: bool,
    mac: bool,
}

/// A list: an environment variable says a display exists, not that its tool is
/// installed. WSL first: with a GUI layer all three exist, but only `clip.exe`
/// reaches the Windows clipboard.
fn helpers(reach: &Reach) -> Vec<&'static [&'static str]> {
    let mut helpers: Vec<&'static [&'static str]> = Vec::new();
    if reach.mac {
        helpers.push(&["pbcopy"]);
    }
    if reach.wsl {
        helpers.push(&["clip.exe"]);
    }
    if reach.wayland {
        helpers.push(&["wl-copy"]);
    }
    if reach.display {
        helpers.push(&["xclip", "-selection", "clipboard"]);
    }
    helpers
}

/// Off the event loop: `xclip` and `wl-copy` live until the next copy, and
/// `clip.exe` costs 100 ms.
pub fn hand_off(text: &str) {
    let set = |name| std::env::var(name).is_ok_and(|v| !v.trim().is_empty());
    let candidates = helpers(&Reach {
        wsl: set("WSL_INTEROP") || set("WSL_DISTRO_NAME"),
        wayland: set("WAYLAND_DISPLAY"),
        display: set("DISPLAY"),
        mac: cfg!(target_os = "macos"),
    });
    if candidates.is_empty() {
        return;
    }
    let text = text.to_owned();
    std::thread::spawn(move || {
        for argv in candidates {
            let spawned = Command::new(argv[0])
                .args(&argv[1..])
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn();
            let Ok(mut child) = spawned else { continue };
            let wrote = child
                .stdin
                .take()
                .is_some_and(|mut stdin| stdin.write_all(text.as_bytes()).is_ok());
            if child.wait().is_ok_and(|s| s.success()) && wrote {
                return;
            }
        }
        log::warn!("no clipboard helper took the copy");
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wsl_goes_first_and_a_bare_ssh_session_has_no_helper() {
        let none = Reach {
            wsl: false,
            wayland: false,
            display: false,
            mac: false,
        };
        assert!(helpers(&none).is_empty());
        let wslg = Reach {
            wsl: true,
            wayland: true,
            display: true,
            mac: false,
        };
        assert_eq!(helpers(&wslg)[0], ["clip.exe"]);
    }
}
