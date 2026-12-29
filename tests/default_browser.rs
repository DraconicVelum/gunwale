//! The default browser of a Linux desktop, with the real lists of the desktop in a folder of the test.
#![cfg(target_os = "linux")]

use std::fs;
use std::path::Path;
use std::sync::mpsc;
use std::time::Duration;

use gunwale::default_browser::{Standing, Way};
use gunwale::{branding, platform};

const SOON: Duration = Duration::from_secs(20);

fn standing() -> Standing {
    let (tell, told) = mpsc::channel();
    platform::default_browser(move |standing| tell.send(standing).unwrap());
    told.recv_timeout(SOON).expect("an answer")
}

/// What stands in the lists now. GIO hears of a change by another program a moment later.
fn standing_until(wanted: impl Fn(&Standing) -> bool) -> Standing {
    let mut last = standing();
    for _ in 0..50 {
        if wanted(&last) {
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
        last = standing();
    }
    last
}

// One test: the folders of the desktop are read once in a process.
#[test]
fn the_desktop_decides_and_a_copy_without_a_package_can_be_chosen() {
    let folder = tempfile::tempdir().unwrap();
    let at = |name: &str| folder.path().join(name);
    let write = |file: &Path, text: &str| {
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    };
    let kinds = "MimeType=text/html;application/xhtml+xml;x-scheme-handler/http;x-scheme-handler/https;x-scheme-handler/mailto;";
    write(&at("system/applications/other.desktop"), &format!("[Desktop Entry]\nType=Application\nName=Other\nExec=/bin/true %U\n{kinds}\n"));
    let lists = at("config/mimeapps.list");
    write(&lists, "[Default Applications]\nx-scheme-handler/http=other.desktop\nx-scheme-handler/https=other.desktop\nx-scheme-handler/mailto=other.desktop\ntext/html=other.desktop\n");
    // SAFETY: the only test of this program, before anything reads the environment.
    unsafe {
        std::env::set_var("XDG_DATA_HOME", at("data"));
        std::env::set_var("XDG_CONFIG_HOME", at("config"));
        std::env::set_var("XDG_DATA_DIRS", at("system"));
        std::env::set_var("XDG_CONFIG_DIRS", at("none"));
        std::env::remove_var("XDG_CURRENT_DESKTOP");
    }
    assert_eq!(standing(), Standing { links: Some(false), files: Some(false), way: Way::Sets });
    let entry = at("data/applications").join(format!("{}.desktop", branding::APP_ID));
    assert!(!entry.exists(), "asking writes nothing");

    let make = || {
        let (tell, told) = mpsc::channel();
        platform::make_default_browser(move |done| tell.send(done).unwrap());
        told.recv_timeout(SOON).expect("an answer")
    };
    assert!(make());
    let ours = |standing: &Standing| standing.links == Some(true);
    assert_eq!(standing(), Standing { links: Some(true), files: Some(true), way: Way::Sets }, "known at once");
    let written = fs::read_to_string(&lists).unwrap();
    assert!(written.contains("x-scheme-handler/mailto=other.desktop"), "what is not ours stays: {written}");
    let program = std::env::current_exe().unwrap();
    assert!(fs::read_to_string(&entry).unwrap().contains(&format!("Exec=\"{}\" %U", program.display())));

    // The file goes to another folder: the entry still names the old one.
    let good = fs::read_to_string(&entry).unwrap();
    write(&entry, &good.replace(&*program.to_string_lossy(), "/nowhere/Gunwale.AppImage"));
    let moved = standing_until(|standing| !ours(standing));
    assert_eq!(moved, Standing { links: Some(false), files: Some(false), way: Way::Repairs });
    assert!(make());
    assert_eq!(standing_until(ours).links, Some(true), "one click and links arrive again");

    // Another program takes it, outside.
    write(&lists, "[Default Applications]\nx-scheme-handler/http=other.desktop\nx-scheme-handler/https=other.desktop\n");
    assert_eq!(standing_until(|standing| !ours(standing)).links, Some(false));
}
