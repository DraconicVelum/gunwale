//! What the engine has no answer for, told to an extension by our part of it: the real script, run by
//! WebKit's script engine with a small stand-in for what Chromium gives an extension.
#![cfg(target_os = "linux")]

use gunwale::extensions::page_script;
use javascriptcore::{Context, ContextExt, ExceptionExt};

const MARK: &str = "0123456789abcdef0123456789abcdef";

/// As the engine sees it: each page is the one tab of a window of the type "popup". The panel is window 9,
/// the page behind it window 7, another page window 5.
const CHROME: &str = r#"
    var self = this, name = "", sent = [], made = [], listeners = [], clicks = [], created = [];
    var setTimeout = function () {}, clearTimeout = function () {};
    function URL(address) { this.href = address; }
    var pages = [{ id: 50, windowId: 5 }, { id: 70, windowId: 7 }, { id: 90, windowId: 9 }], focused = 7;
    function tabs(info) {
        return pages.filter(function (tab) {
            if (info.windowType && info.windowType !== "popup") return false;
            if (info.lastFocusedWindow || info.currentWindow) return tab.windowId === focused;
            return info.windowId === undefined || tab.windowId === info.windowId;
        });
    }
    function event(list) {
        return {
            addListener: function (f) { list.push(f); },
            removeListener: function (f) { list.splice(list.indexOf(f), 1); },
            dispatch: function (what) { clicks.push(what.id); },
        };
    }
    var chrome = {
        runtime: {
            id: "x", getURL: function (path) { return "x://" + path; }, onMessage: event(listeners),
            sendMessage: function (message) { sent.push(message); return Promise.resolve(); },
            getManifest: function () { return { options_page: "o.html" }; }, openOptionsPage: function () {},
        },
        tabs: {
            query: function (info) { return Promise.resolve(tabs(info)); },
            getCurrent: function () { return Promise.resolve(pages[2]); },
            create: function (info) { made.push(decodeURIComponent(info.url)); return Promise.resolve(); },
            onCreated: event(created),
        },
        windows: {
            WINDOW_ID_CURRENT: -2, create: function () {},
            getLastFocused: function () { return Promise.resolve({ id: focused }); },
        },
        extension: { getViews: function () { return []; } },
        action: { onClicked: event([]) },
    };
    var got = [];
    function ids(info) { chrome.tabs.query(info).then(function (found) { got.push(found.map(function (t) { return t.id; }).join()); }); }
"#;

/// Runs our script, in the panel or not, and then each step, with everything that waits done in between.
fn run(panel: bool, steps: &[&str]) -> String {
    let context = Context::new();
    let script = page_script(MARK, panel).replace("window.name", "self.name");
    for code in [CHROME, &script].iter().chain(steps) {
        let _ = context.evaluate(code);
        if let Some(e) = context.exception() {
            panic!("{}: {code}", e.message().unwrap_or_default());
        }
    }
    context.evaluate("JSON.stringify(got)").map(|v| v.to_string()).unwrap_or_default()
}

#[test]
fn the_page_on_the_screen_is_the_one_behind_the_panel() {
    let asks = [
        "focused = 9",
        "ids({ active: true, currentWindow: true })",
        "ids({ active: true, lastFocusedWindow: true, windowType: 'normal' })",
        "ids({ windowId: chrome.windows.WINDOW_ID_CURRENT })",
        "ids({ windowType: 'normal' })",
        "chrome.tabs.query({ currentWindow: true }, function (found) { got.push(found[0].id); })",
    ];
    assert_eq!(run(true, &asks), r#"["70","70","70","50,70,90",70]"#);
    // The background part learns it from the panel.
    let note = format!("listeners[0]({{ '{MARK}': {{ windows: {{ own: 9, front: pages[1] }} }} }})");
    assert_eq!(run(false, &[&[note.as_str()], &asks[..]].concat()), r#"["70","70","70","50,70,90",70]"#);
    // Without a panel the engine knows best.
    assert_eq!(run(false, &["focused = 5", asks[1]]), r#"["50"]"#);
    assert_eq!(run(false, &[&note, "focused = 5", asks[1]]), r#"["50"]"#);
}

/// Bitwarden was 25 pixels wide: it doesn't ask for a width in a tab.
#[test]
fn the_panel_is_no_tab() {
    let steps = [
        "chrome.tabs.getCurrent().then(function (tab) { got.push(!tab); })",
        "got.push(chrome.extension.getViews({ type: 'popup' })[0] === self, chrome.extension.getViews().length)",
    ];
    assert_eq!(run(true, &steps), "[true,true,0]");
    assert_eq!(run(false, &steps), "[false,false,0]");
}

#[test]
fn the_browser_opens_what_an_extension_asks_for() {
    let steps = [
        "chrome.tabs.create({ url: 'https://a.test/?q=1#x', active: false }).then(function (tab) { got.push(tab.id); })",
        "chrome.runtime.openOptionsPage()",
        "made.forEach(function (address) { got.push(address.replace(/^x:\\/\\/[0-9a-f]{32}/, '')); })",
        "created[0]({ id: 99 })",
    ];
    assert_eq!(run(false, &steps), r##"[".html#-https://a.test/?q=1#x",".html#+o.html",99]"##);
}

#[test]
fn a_use_of_the_button_reaches_the_background_part_with_the_page() {
    let note = format!("listeners[0]({{ '{MARK}': {{ click: true, windows: {{ own: 9, front: pages[1] }} }} }})");
    assert_eq!(run(false, &[&note, "got = clicks"]), "[70]");
    let other = "listeners[0]({ other: { click: true } }); listeners[0]('x'); got = clicks";
    assert_eq!(run(false, &[other]), "[]");
}
