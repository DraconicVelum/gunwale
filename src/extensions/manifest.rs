//! What an extension says about itself in `manifest.json`: its name, its pages and what it may do.

use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::Path;

use serde_json::Value;

use super::zip::safe_path;

/// A manifest or a file of texts larger than this is not one.
const MAX_JSON: u64 = 4 * 1024 * 1024;
const MAX_ICON: u64 = 2 * 1024 * 1024;
const MAX_NAME: usize = 75;
const MAX_DESCRIPTION: usize = 300;
/// Sites named in the list of what an extension may do. More of them are only counted.
const MAX_HOSTS: usize = 50;

/// Prefix of the entries of [`Details::grants`] that name one site.
pub const HOST_GRANT: &str = "host:";
/// The extension reads and changes every website.
pub const ALL_SITES: &str = "allSites";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ManifestError {
    Unreadable,
    /// A theme, an app of Chrome or something else that is not an extension.
    NotAnExtension,
}

/// What the browser shows and uses of an extension.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Details {
    pub name: String,
    pub description: String,
    pub version: String,
    /// The page with its settings.
    pub options: Option<String>,
    /// A small picture, as a `data:` address.
    pub icon: Option<String>,
    /// What it may do, as keys of `extensions.grant` or a site after [`HOST_GRANT`].
    pub grants: Vec<String>,
    /// It has a button: a popup, or something that happens with a click.
    pub button: bool,
    /// It may work with a page only once the person used its button there (`activeTab`).
    pub per_site: bool,
    /// What of it can't work here, as keys of `extensions.note`.
    pub notes: Vec<String>,
}

fn read_limited(path: &Path, limit: u64) -> io::Result<Vec<u8>> {
    if fs::metadata(path)?.len() > limit {
        return Err(io::ErrorKind::FileTooLarge.into());
    }
    fs::read(path)
}

/// Chrome lets a manifest have `//` and `/* */` comments. They become spaces, never inside a text.
fn without_comments(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    let mut in_text = false;
    while let Some(c) = chars.next() {
        match (c, chars.peek()) {
            ('\\', Some(_)) if in_text => {
                out.push(c);
                out.extend(chars.next());
                continue;
            }
            ('"', _) => in_text = !in_text,
            ('/', Some('/')) if !in_text => {
                while chars.next_if(|c| *c != '\n').is_some() {}
                continue;
            }
            ('/', Some('*')) if !in_text => {
                chars.next();
                let mut last = ' ';
                for c in chars.by_ref() {
                    if last == '*' && c == '/' {
                        break;
                    }
                    last = c;
                }
                out.push(' ');
                continue;
            }
            _ => {}
        }
        out.push(c);
    }
    out
}

fn read_json(path: &Path) -> Option<Value> {
    let bytes = read_limited(path, MAX_JSON).ok()?;
    let text = std::str::from_utf8(&bytes).ok()?.trim_start_matches('\u{feff}');
    serde_json::from_str(text).or_else(|_| serde_json::from_str(&without_comments(text))).ok()
}

/// Read `manifest.json` in the folder of an extension.
pub fn load(dir: &Path) -> Result<Value, ManifestError> {
    let manifest = read_json(&dir.join("manifest.json")).ok_or(ManifestError::Unreadable)?;
    let is_extension = matches!(manifest["manifest_version"].as_u64(), Some(2 | 3))
        && manifest["name"].is_string()
        && manifest["version"].is_string();
    if !is_extension || manifest.get("theme").is_some() || manifest.get("app").is_some() {
        return Err(if manifest.is_object() { ManifestError::NotAnExtension } else { ManifestError::Unreadable });
    }
    Ok(manifest)
}

/// Folders of `_locales` to look in for `language`, the best one first.
fn locale_folders(language: &str, default: Option<&str>) -> Vec<String> {
    let whole = language.replace('-', "_");
    let mut folders = vec![whole.clone()];
    folders.extend(whole.split_once('_').map(|(base, _)| base.to_string()));
    folders.extend(default.map(str::to_string));
    folders.push("en".to_string());
    // The name comes from the manifest: it is one folder, never a path.
    folders.retain(|f| safe_path(f).is_some_and(|p| p.components().count() == 1));
    let mut seen = BTreeSet::new();
    folders.retain(|f| seen.insert(f.clone()));
    folders
}

/// Texts such as `__MSG_appName__`, in the language of the browser.
struct Texts<'a> {
    dir: &'a Path,
    folders: Vec<String>,
    loaded: Vec<Option<Value>>,
}

impl Texts<'_> {
    fn resolve(&mut self, text: &str) -> String {
        let Some(key) = text.strip_prefix("__MSG_").and_then(|t| t.strip_suffix("__")) else { return text.to_string() };
        for at in 0..self.folders.len() {
            if self.loaded.len() == at {
                self.loaded.push(read_json(&self.dir.join("_locales").join(&self.folders[at]).join("messages.json")));
            }
            // The keys don't tell capitals from small letters.
            let found = self.loaded[at].as_ref().and_then(Value::as_object).and_then(|texts| {
                texts.iter().find(|(name, _)| name.eq_ignore_ascii_case(key)).and_then(|(_, t)| t["message"].as_str())
            });
            if let Some(found) = found.filter(|t| !t.trim().is_empty()) {
                return found.to_string();
            }
        }
        key.to_string()
    }
}

/// One line of plain text: no control characters, and none that turn the direction of the writing.
pub(crate) fn plain(text: &str, limit: usize) -> String {
    let mut out = String::new();
    let clean = text
        .chars()
        .filter(
            |c| !matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{2069}' | '\u{feff}'),
        )
        .map(|c| if c.is_control() { ' ' } else { c });
    for word in clean.collect::<String>().split_whitespace() {
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(word);
    }
    match out.char_indices().nth(limit) {
        Some((end, _)) => format!("{}…", &out[..end]),
        None => out,
    }
}

/// A page of the extension: a relative address without anything that leads elsewhere.
fn page(value: &Value) -> Option<String> {
    let text = value.as_str()?.trim_start_matches("./").trim_start_matches('/');
    let file = text.split(['?', '#']).next()?;
    safe_path(file).map(|_| text.to_string())
}

/// The site of a match pattern: `None` for one that is not about websites.
fn host_of_pattern(pattern: &str) -> Option<&str> {
    if pattern == "<all_urls>" {
        return Some("*");
    }
    let (scheme, rest) = pattern.split_once("://")?;
    let host = rest.split('/').next()?;
    matches!(scheme, "*" | "http" | "https" | "ws" | "wss").then(|| host.strip_prefix("*.").unwrap_or(host))
}

/// The keys of `extensions.grant` for a permission. What is missing here needs no word: storage,
/// alarms, and the ones that only do something on a site that is named anyway.
fn grant_of(permission: &str) -> Option<&'static str> {
    Some(match permission {
        "tabs" | "history" | "topSites" | "webNavigation" | "sessions" => "history",
        "declarativeNetRequest" | "declarativeNetRequestWithHostAccess" | "webRequest" | "webRequestBlocking" => {
            "requests"
        }
        "bookmarks" => "bookmarks",
        _ if permission.split('.').next() == Some("downloads") => "downloads",
        "clipboardRead" => "clipboardRead",
        "clipboardWrite" => "clipboardWrite",
        "geolocation" => "location",
        "nativeMessaging" => "programs",
        "notifications" => "notifications",
        "proxy" | "vpnProvider" => "proxy",
        "privacy" | "contentSettings" | "browsingData" => "privacy",
        "management" => "extensions",
        "debugger" => "debugger",
        "tabCapture" | "desktopCapture" | "pageCapture" | "audioCapture" | "videoCapture" => "capture",
        _ => return None,
    })
}

/// The order in which they are shown: what matters most comes first.
const GRANT_ORDER: [&str; 15] = [
    ALL_SITES,
    "debugger",
    "programs",
    "history",
    "requests",
    "capture",
    "clipboardRead",
    "clipboardWrite",
    "proxy",
    "privacy",
    "extensions",
    "bookmarks",
    "downloads",
    "location",
    "notifications",
];

fn strings(value: &Value) -> Vec<String> {
    value.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_string).collect()
}

/// `activeTab` lets an extension into the page on which its button is used. The engine never gives it
/// that, because it has no such button, so the extension has to ask for each site instead. One that
/// may open every website anyway has no need to.
pub fn is_per_site(manifest: &Value) -> bool {
    let mut wanted = strings(&manifest["permissions"]);
    let asks = wanted.iter().any(|p| p == "activeTab");
    wanted.extend(strings(&manifest["host_permissions"]));
    asks && !wanted.iter().any(|w| host_of_pattern(w) == Some("*"))
}

/// Everything the extension may do from the start.
pub fn grants(manifest: &Value) -> Vec<String> {
    let mut wanted = strings(&manifest["permissions"]);
    wanted.extend(strings(&manifest["host_permissions"]));
    for script in manifest["content_scripts"].as_array().into_iter().flatten() {
        wanted.extend(strings(&script["matches"]));
    }
    let hosts: BTreeSet<&str> = wanted.iter().filter_map(|w| host_of_pattern(w)).filter(|h| !h.is_empty()).collect();
    let mut keys: BTreeSet<&str> = wanted.iter().filter_map(|w| grant_of(w)).collect();
    let everywhere = hosts.contains("*");
    if everywhere {
        // Whoever reads every page also sees which ones are open.
        keys.remove("history");
        keys.remove("requests");
        keys.insert(ALL_SITES);
    }
    let mut out: Vec<String> = GRANT_ORDER.iter().filter(|k| keys.contains(*k)).map(|k| k.to_string()).collect();
    if !everywhere {
        // Which sites it touches is the first thing to know.
        let named = hosts.iter().take(MAX_HOSTS).map(|h| format!("{HOST_GRANT}{}", plain(h, 100)));
        out.splice(0..0, named);
    }
    out
}

/// Whether `new` lets the extension do something that `old` did not.
pub fn asks_for_more(old: &[String], new: &[String]) -> bool {
    let had_all = old.iter().any(|g| g == ALL_SITES);
    new.iter().any(|g| {
        let covered = had_all && (g.starts_with(HOST_GRANT) || g == "history" || g == "requests");
        !covered && !old.contains(g)
    })
}

fn icon_path(manifest: &Value) -> Option<String> {
    let sizes = [&manifest["icons"], &manifest["action"]["default_icon"], &manifest["browser_action"]["default_icon"]];
    for set in sizes {
        if set.is_string() {
            return page(set);
        }
        let mut found: Vec<(u32, &Value)> =
            set.as_object().into_iter().flatten().filter_map(|(size, path)| Some((size.parse().ok()?, path))).collect();
        found.sort_by_key(|(size, _)| *size);
        // The smallest one that stays sharp on a dense screen.
        let best = found.iter().find(|(size, _)| *size >= 32).or(found.last());
        if let Some(path) = best.and_then(|(_, path)| page(path)) {
            return Some(path);
        }
    }
    None
}

fn icon(dir: &Path, manifest: &Value) -> Option<String> {
    use base64::Engine;
    let bytes = read_limited(&dir.join(safe_path(&icon_path(manifest)?)?), MAX_ICON).ok()?;
    let png = crate::favicons::normalize_raster(&bytes)?;
    Some(format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(png)))
}

/// Read what the browser needs to know of the extension in `dir`.
pub fn details(dir: &Path, manifest: &Value, language: &str) -> Details {
    let folders = locale_folders(language, manifest["default_locale"].as_str());
    let mut texts = Texts { dir, folders, loaded: Vec::new() };
    let mut text = |value: &Value, limit| plain(&texts.resolve(value.as_str().unwrap_or_default()), limit);
    let options = page(&manifest["options_ui"]["page"]).or_else(|| page(&manifest["options_page"]));
    Details {
        name: text(&manifest["name"], MAX_NAME),
        description: text(&manifest["description"], MAX_DESCRIPTION),
        version: text(&manifest["version"], 40),
        options,
        icon: icon(dir, manifest),
        grants: grants(manifest),
        button: ["action", "browser_action", "page_action"].iter().any(|key| manifest.get(key).is_some()),
        per_site: is_per_site(manifest),
        // Chrome lets the person turn this on for an extension, and the engine has no such switch.
        notes: strings(&manifest["permissions"]).iter().filter(|p| *p == "userScripts").cloned().collect(),
    }
}

/// Whether version `a` is newer than `b`: up to four numbers with points between them.
pub fn is_newer(a: &str, b: &str) -> bool {
    let numbers = |v: &str| -> [u64; 4] {
        let mut out = [0; 4];
        for (slot, part) in out.iter_mut().zip(v.split('.')) {
            *slot = part.trim().parse().unwrap_or(0);
        }
        out
    };
    numbers(a) > numbers(b)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn folder(files: &[(&str, &str)]) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        for (name, text) in files {
            let path = dir.path().join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
        dir
    }

    #[test]
    fn a_manifest_may_have_comments_and_a_mark_at_the_start() {
        let text = "\u{feff}{ // name\n \"manifest_version\": 3, /* two\n lines */ \"name\": \"a // b /* c */ \\\" d\", \"version\": \"1\" }";
        let dir = folder(&[("manifest.json", text)]);
        assert_eq!(load(dir.path()).unwrap()["name"], "a // b /* c */ \" d");
        for (text, error) in [
            ("{", ManifestError::Unreadable),
            ("[]", ManifestError::Unreadable),
            (r#"{"manifest_version":1,"name":"a","version":"1"}"#, ManifestError::NotAnExtension),
            (r#"{"manifest_version":3,"name":"a","version":"1","theme":{}}"#, ManifestError::NotAnExtension),
            (r#"{"manifest_version":2,"name":"a","version":"1","app":{}}"#, ManifestError::NotAnExtension),
        ] {
            assert_eq!(load(folder(&[("manifest.json", text)]).path()), Err(error), "{text}");
        }
        assert_eq!(load(folder(&[]).path()), Err(ManifestError::Unreadable));
    }

    #[test]
    fn names_come_in_the_language_of_the_browser() {
        let dir = folder(&[
            ("_locales/en/messages.json", r#"{"appName":{"message":"English"},"only":{"message":"Only here"}}"#),
            ("_locales/pt_BR/messages.json", r#"{"APPNAME":{"message":"Português"}}"#),
            ("_locales/fr/messages.json", r#"{"appname":{"message":" "}}"#),
        ]);
        let manifest = json!({ "name": "__MSG_appName__", "description": "__MSG_only__", "version": "1.2", "default_locale": "en" });
        let read = |language| details(dir.path(), &manifest, language);
        assert_eq!(read("pt-BR").name, "Português");
        assert_eq!(read("pt-BR").description, "Only here");
        assert_eq!(read("fr").name, "English", "an empty text is none");
        assert_eq!(read("ru").name, "English");
        let missing = json!({ "name": "__MSG_nope__", "default_locale": "../../x" });
        assert_eq!(details(dir.path(), &missing, "en").name, "nope");
    }

    #[test]
    fn a_name_can_not_break_out_of_its_line() {
        assert_eq!(plain("  Safe\n\u{202e}kcolB  er ", 75), "Safe kcolB er");
        assert_eq!(plain("ééééé", 3), "ééé…");
    }

    #[test]
    fn pages_stay_inside_the_extension() {
        assert_eq!(page(&json!("/ui/popup.html?a=1#b")).as_deref(), Some("ui/popup.html?a=1#b"));
        assert_eq!(page(&json!("./popup.html")).as_deref(), Some("popup.html"));
        for bad in ["", "../x.html", "https://a.test/", "javascript:alert(1)", "//a.test/x"] {
            assert!(page(&json!(bad)).is_none_or(|p| !p.contains(':') && !p.starts_with('/')), "{bad}");
        }
        assert_eq!(page(&json!("https://a.test/")), None);
    }

    #[test]
    fn what_an_extension_may_do_is_said_once_and_in_order() {
        let all = json!({
            "permissions": ["storage", "tabs", "nativeMessaging", "clipboardWrite"],
            "host_permissions": ["https://*/*", "https://a.test/*"],
        });
        assert_eq!(grants(&all), [ALL_SITES, "programs", "clipboardWrite"]);
        let some = json!({
            "permissions": ["tabs", "http://old.test/*", "chrome://favicon/"],
            "content_scripts": [{ "matches": ["*://*.b.test/x/*", "https://a.test/*", "file:///*"] }],
        });
        assert_eq!(grants(&some), ["host:a.test", "host:b.test", "host:old.test", "history"]);
        assert_eq!(grants(&json!({ "permissions": ["storage", "alarms"] })), [""; 0]);
        assert_eq!(grants(&json!({ "permissions": "tabs", "content_scripts": 3 })), [""; 0]);
    }

    #[test]
    fn only_an_extension_without_every_site_asks_for_each() {
        assert!(is_per_site(&json!({ "permissions": ["activeTab"] })));
        assert!(is_per_site(&json!({ "permissions": ["activeTab"], "host_permissions": ["https://a.test/*"] })));
        // Its scripts run everywhere, which lets it into no page by itself.
        assert!(is_per_site(
            &json!({ "permissions": ["activeTab"], "content_scripts": [{ "matches": ["<all_urls>"] }] })
        ));
        assert!(!is_per_site(&json!({ "permissions": ["activeTab", "<all_urls>"] })));
        assert!(!is_per_site(&json!({ "permissions": ["activeTab"], "host_permissions": ["*://*/*"] })));
        assert!(!is_per_site(&json!({ "permissions": ["tabs"] })));
    }

    #[test]
    fn an_update_that_may_do_more_has_to_ask() {
        let list = |items: &[&str]| items.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let sites = list(&["host:a.test", "history"]);
        assert!(!asks_for_more(&sites, &sites));
        assert!(!asks_for_more(&sites, &list(&["host:a.test"])));
        assert!(asks_for_more(&sites, &list(&["host:a.test", "host:b.test"])));
        assert!(asks_for_more(&sites, &list(&[ALL_SITES])));
        assert!(!asks_for_more(&list(&[ALL_SITES]), &list(&["host:a.test", "history", "requests"])));
        assert!(asks_for_more(&list(&[ALL_SITES]), &list(&[ALL_SITES, "programs"])));
    }

    #[test]
    fn versions_are_compared_by_number() {
        assert!(is_newer("1.10", "1.9") && is_newer("2026.1223.54", "2026.1220.99") && is_newer("1.0.1", "1"));
        assert!(!is_newer("1.0", "1") && !is_newer("1.9", "1.10") && !is_newer("", "0"));
    }

    #[test]
    fn the_picture_is_the_smallest_sharp_one() {
        let m = json!({ "icons": { "16": "16.png", "128": "128.png", "48": "/48.png" } });
        assert_eq!(icon_path(&m).as_deref(), Some("48.png"));
        assert_eq!(icon_path(&json!({ "icons": { "16": "16.png" } })).as_deref(), Some("16.png"));
        assert_eq!(icon_path(&json!({ "browser_action": { "default_icon": "i.png" } })).as_deref(), Some("i.png"));
        assert_eq!(icon_path(&json!({ "icons": { "48": "../../secret.png" } })), None);
    }
}
