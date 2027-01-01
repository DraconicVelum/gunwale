//! Which package a Linux system lacks to play videos, and the command that installs it.
//!
//! WebKitGTK decodes with the plugins of GStreamer, and most distributions leave the ones for AAC and
//! H.264 out of what the engine needs. A missing file is only half of the proof: a page also asks the
//! engine what it can play (`MB.videos`, [`VIDEO_FAILED_SCRIPT`]), and where it can, nothing is said.

use serde::Serialize;

/// `packaging/linux/try_codecs.sh` runs each of these commands on a fresh system.
const TABLE: &str = include_str!("../packaging/linux/codecs.txt");
/// The plugin that decodes both, for systems that the table doesn't name.
const USUAL: &str = "libgstlibav.so";
const USUAL_PACKAGE: &str = "gst-libav";

/// What is missing, as the pages show it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Missing {
    /// The name of the system, as it calls itself. Empty when it has none.
    pub system: String,
    pub packages: Vec<String>,
    /// None where one command can't be right: a system that isn't known, or that can't be written to.
    pub command: Option<String>,
}

struct Family {
    ids: &'static str,
    plugins: &'static str,
    install: &'static str,
    packages: &'static str,
}

fn families() -> impl Iterator<Item = Family> {
    TABLE.lines().filter(|line| !line.starts_with('#')).filter_map(|line| {
        let mut cells = line.split('|').map(str::trim);
        Some(Family { ids: cells.next()?, plugins: cells.next()?, install: cells.next()?, packages: cells.next()? })
    })
}

/// A value of `/etc/os-release`, without its quotes.
fn value<'a>(os_release: &'a str, key: &str) -> &'a str {
    let line = os_release.lines().find_map(|line| line.trim().strip_prefix(key)?.strip_prefix('='));
    line.unwrap_or_default().trim_matches(['"', '\''])
}

/// The systems made from Red Hat's have neither package in their own sources, although they are "like"
/// Fedora.
fn is_of_red_hat(id: &str) -> bool {
    matches!(id, "rhel" | "centos" | "rocky" | "almalinux" | "ol")
}

fn family_of(os_release: &str) -> Option<Family> {
    let ids = || std::iter::once(value(os_release, "ID")).chain(value(os_release, "ID_LIKE").split_whitespace());
    if ids().any(is_of_red_hat) {
        return None;
    }
    // "opensuse-tumbleweed" and "opensuse-leap" are openSUSE; "ID_LIKE=suse" alone can be SLES.
    let is = |known: &str| ids().any(|id| id == known || id.strip_prefix(known).is_some_and(|rest| rest.starts_with('-')));
    families().find(|family| family.ids.split_whitespace().any(is))
}

/// `read_only`: the system keeps its programs where nobody can write (Silverblue, SteamOS), so its
/// command would fail. `has`: whether the engine finds a plugin of this name.
pub fn missing(os_release: &str, read_only: bool, has: impl Fn(&str) -> bool) -> Option<Missing> {
    let name = value(os_release, "NAME");
    let system = name.chars().filter(|c| !c.is_control()).take(40).collect();
    let Some(family) = family_of(os_release) else {
        return (!has(USUAL)).then(|| Missing { system, packages: vec![USUAL_PACKAGE.to_string()], command: None });
    };
    if family.plugins.split_whitespace().all(has) {
        return None;
    }
    Some(Missing {
        system,
        packages: family.packages.split_whitespace().map(str::to_string).collect(),
        command: (!read_only).then(|| format!("{} {}", family.install, family.packages)),
    })
}

/// Tells once when a video of the page can't play because the engine lacks a codec. Part of
/// `webview::page_script`, and only there while a plugin is missing and nothing was said yet.
///
/// A video that fails for another reason must not count. So a file has to have arrived (one that the
/// network or the site refused leaves no entry), to be an MP4 and not protected, and the engine itself has
/// to say that it can't decode one. YouTube never gives such a file to the engine: its player needs the
/// sound as AAC or Opus, and gives up without both.
pub const VIDEO_FAILED_SCRIPT: &str = r#"
  var engine = window.MediaSource && window.MediaSource.isTypeSupported.bind(window.MediaSource);
  var lackTold = false, arrived = null, MP4 = /\.(mp4|m4v|m4a|mov|aac)$/i;
  function lacks(type) { return !engine(type); }
  function lacksSound() { return lacks('audio/mp4; codecs="mp4a.40.2"'); }
  function tellLack() {
    lackTold = true;
    send('{"cmd":"videoFailed","token":"' + TOKEN + '"}');
  }
  function isMp4(address) {
    try { return MP4.test(new URL(address).pathname); } catch (_) { return false; }
  }
  function watchesYouTube() {
    if (lackTold) return;
    var watches = /(^|\.)youtube(-nocookie)?\.com$/.test(location.hostname)
      ? /^\/(watch|shorts|live|embed|clip)\b/.test(location.pathname)
      : document.querySelector('iframe[src*="youtube.com/embed/"],iframe[src*="youtube-nocookie.com/embed/"]');
    if (watches && lacksSound() && lacks('audio/webm; codecs="opus"')) tellLack();
  }
  if (engine) {
    window.addEventListener("loadstart", function (e) {
      if (arrived || !e.isTrusted) return;
      arrived = {};
      new PerformanceObserver(function (list) {
        list.getEntries().forEach(function (r) { if (isMp4(r.name) && !(r.responseStatus >= 400)) arrived[r.name] = 1; });
      }).observe({ type: "resource", buffered: true });
    }, true);
    window.addEventListener("error", function (e) {
      var from = e.target;
      if (lackTold || !e.isTrusted || !from || !/^(VIDEO|AUDIO|SOURCE)$/.test(from.tagName)) return;
      var player = from.tagName === "SOURCE" ? from.parentNode : from, address = from.currentSrc || from.src;
      setTimeout(function () {
        if (lackTold || !player || player.networkState !== 3 || player.mediaKeys || !arrived || !arrived[address]) return;
        if (lacksSound() || (player.tagName === "VIDEO" && lacks('video/mp4; codecs="avc1.4d401f"'))) tellLack();
      }, 600);
    }, true);
    window.addEventListener("load", watchesYouTube);
    document.addEventListener("yt-navigate-finish", watchesYouTube);
  }"#;

#[cfg(test)]
mod tests {
    use super::*;

    const NONE: fn(&str) -> bool = |_| false;

    fn on(os_release: &str) -> Missing {
        missing(os_release, false, NONE).expect("without any plugin something is missing")
    }

    /// The first lines are those of the files of the real systems.
    #[test]
    fn each_distribution_gets_its_own_command() {
        let apt = "sudo apt install gstreamer1.0-libav";
        let pacman = "sudo pacman -S --needed gst-libav gst-plugins-good";
        let dnf = "sudo dnf install gstreamer1-plugin-libav gstreamer1-plugin-openh264";
        let zypper = "sudo zypper install gstreamer-plugins-libav gstreamer-plugins-bad";
        for (os_release, command) in [
            ("NAME=\"Ubuntu\"\nID=ubuntu\nID_LIKE=debian", apt),
            ("NAME=\"Debian GNU/Linux\"\nID=debian", apt),
            ("NAME=\"Linux Mint\"\nID=linuxmint\nID_LIKE=\"ubuntu debian\"", apt),
            ("NAME=\"Pop!_OS\"\nID=pop\nID_LIKE=\"ubuntu debian\"", apt),
            ("NAME=\"Zorin OS\"\nID=zorin\nID_LIKE=\"ubuntu debian\"", apt),
            ("NAME=\"Arch Linux\"\nID=arch", pacman),
            ("NAME=\"CachyOS Linux\"\nID=cachyos\nID_LIKE=arch", pacman),
            ("NAME=\"Manjaro Linux\"\nID=manjaro\nID_LIKE=arch", pacman),
            ("NAME=EndeavourOS\nID=endeavouros\nID_LIKE=arch", pacman),
            ("NAME=\"Fedora Linux\"\nVERSION_ID=45\nID=fedora", dnf),
            ("NAME=\"Ultramarine Linux\"\nID=ultramarine\nID_LIKE=fedora", dnf),
            ("NAME=\"openSUSE Tumbleweed\"\nID=\"opensuse-tumbleweed\"\nID_LIKE=\"opensuse suse\"", zypper),
            ("NAME=\"openSUSE Leap\"\nID=\"opensuse-leap\"\nID_LIKE=\"suse opensuse\"", zypper),
        ] {
            let said = on(os_release);
            assert_eq!(said.command.as_deref(), Some(command), "{os_release}");
            assert!(!said.system.is_empty() && !said.system.contains('"'), "{os_release}");
            assert!(said.packages.iter().all(|package| command.contains(package.as_str())), "{os_release}");
        }
    }

    /// A command that can't work is worse than none.
    #[test]
    fn no_command_is_guessed() {
        for os_release in [
            "",
            "NAME=Gentoo\nID=gentoo",
            "NAME=Void\nID=void",
            "NAME=\"Rocky Linux\"\nID=\"rocky\"\nID_LIKE=\"rhel centos fedora\"",
            "NAME=\"Red Hat Enterprise Linux\"\nID=rhel\nID_LIKE=fedora",
            "NAME=SLES\nID=sles\nID_LIKE=suse",
            "NAME=Archipelago\nID=archipelago",
        ] {
            let said = on(os_release);
            assert_eq!((said.command, said.packages), (None, vec!["gst-libav".to_string()]), "{os_release}");
        }
        let silverblue = missing("NAME=\"Fedora Linux\"\nID=fedora", true, NONE).unwrap();
        assert_eq!(silverblue.command, None, "a system that can't be written to");
        assert_eq!(silverblue.packages, ["gstreamer1-plugin-libav", "gstreamer1-plugin-openh264"]);
    }

    #[test]
    fn nothing_is_said_when_the_plugins_are_there() {
        let without = |lacking: &'static str| move |plugin: &str| plugin != lacking;
        for (os_release, needs_h264) in [("ID=ubuntu", false), ("ID=arch", false), ("ID=fedora", true), ("ID=opensuse-leap", true), ("ID=void", false)] {
            assert_eq!(missing(os_release, false, |_| true), None, "{os_release}");
            assert!(missing(os_release, false, without("libgstlibav.so")).is_some(), "{os_release}");
            assert_eq!(missing(os_release, false, without("libgstopenh264.so")).is_some(), needs_h264, "{os_release}");
        }
        assert!(missing("ID=arch", false, without("libgstisomp4.so")).is_some());
    }

    #[test]
    fn every_line_of_the_table_is_whole() {
        assert_eq!(families().count(), 4);
        for family in families() {
            assert!(family.plugins.split_whitespace().all(|plugin| plugin.starts_with("libgst") && plugin.ends_with(".so")));
            assert!(family.install.starts_with("sudo ") && !family.packages.is_empty() && !family.ids.is_empty());
        }
    }
}
