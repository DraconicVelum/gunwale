//! The import of the first setup, run by WebKit's script engine against the stand-in page of `top_bar`.
#![cfg(target_os = "linux")]

use javascriptcore::{Context, ContextExt, ExceptionExt};

const HELPERS: &str = r#"
  function el(id) { return document.getElementById(id); }
  function step(n) { DOTS[n - 1].click(); }
  function strong(id) { return el(id).classList.contains("primary") && !el(id).disabled && !el(id).hidden; }
  function text(key, more) { return MB.t(key, more); }
  function config(links) { return { appearance: {}, privacy: {}, performance: {}, quickLinks: links }; }
  mbReceive({ type: "state", config: config(["first"]) });
"#;

fn run(scenario: &str) {
    for language in ["en", "pt-BR", "fr", "ru"] {
        let texts = std::fs::read_to_string(format!("ui/locales/{language}.json")).expect("the texts");
        let start = format!(
            "var FIELDS = {{}}, MB_I18N = {texts}, MB_META = {{ language: '{language}', platform: 'linux', scheme: 'x', hosts: [] }};"
        );
        let page = r#"
          var DOTS = [1, 2, 3, 4, 5].map(function (n) {
            var dot = document.createElement("button");
            dot.dataset.stepDot = String(n);
            return dot;
          });
          var ways = ["w-back", "w-next", "w-finish", "welcome-skip", "w-scan-browsers"];
          var others = document.querySelectorAll;
          document.querySelectorAll = function (q) {
            if (q.indexOf("[data-step-dot]") < 0) return others(q);
            return q === "[data-step-dot]" ? DOTS : DOTS.concat(ways.map(function (id) { return document.getElementById(id); }));
          };
          var plain = Element.prototype.setAttribute;
          Element.prototype.setAttribute = function (k, v) {
            plain.call(this, k, v);
            if (k.indexOf("data-") === 0) this.dataset[k.slice(5).replace(/-./g, function (m) { return m[1].toUpperCase(); })] = String(v);
          };
        "#;
        let context = Context::new();
        for (name, code) in [
            ("texts", &*start),
            ("dom.js", include_str!("top_bar/dom.js")),
            ("page", page),
            ("common.js", include_str!("../ui/shared/common.js")),
            ("welcome.js", include_str!("../ui/pages/welcome.js")),
            ("helpers", HELPERS),
            ("scenario", scenario),
        ] {
            let _ = context.evaluate_with_source_uri(code, name, 1);
            if let Some(e) = context.exception() {
                let file = e.source_uri().unwrap_or_default();
                panic!("{language}: {file}:{}: {}", e.line_number(), e.message().unwrap_or_default());
            }
        }
    }
}

/// In 1.0-b8 the browser was chosen, its bookmarks were counted, and "Next" went on without them.
#[test]
fn going_on_without_the_import_is_said() {
    run(r#"
        same(strong("w-next"), true, "the other steps have their Next");
        step(4);
        same(messages("detectBrowsers").length, 1, "it looks by itself");
        mbReceive({ type: "browsers", browsers: [] });
        same([el("w-next").textContent, strong("w-next")], [text("welcome.next"), true], "nothing to import");
        mbReceive({ type: "browsers", browsers: [{ id: "a", name: "Brave" }, { id: "b", name: "Opera" }] });
        same([strong("w-import-btn"), strong("w-next")], [true, false], "the strong button imports");
        same(el("w-next").textContent, text("welcome.nextWithout"), "and the other says what it does");
        step(3); same([el("w-next").textContent, strong("w-next")], [text("welcome.next"), true], "only in that step");
        step(4); el("w-import-btn").click();
        same(messages("importFromBrowser").map(function (m) { return m.browserId; }), ["a"], "one import");
        el("w-import-btn").click();
        same(messages("importFromBrowser").length, 1, "and not a second one");
        same(["w-next", "w-back", "welcome-skip", "w-scan-browsers"].some(function (id) { return !el(id).disabled; }) || !DOTS[4].disabled,
            false, "nobody leaves before the answer");
        mbReceive({ type: "importResult", ok: false, error: "Why." });
        same([el("w-import-status").hidden, el("w-import-status").textContent.indexOf("Why.") > 0], [false, true], "the failure is shown");
        same([strong("w-import-btn"), el("w-next").disabled, el("w-next").textContent], [true, false, text("welcome.nextWithout")], "try again, or go on");
        el("w-import-btn").click();
        mbReceive({ type: "importResult", ok: true, bookmarksImported: 2, historyImported: 5, quickLinksAdded: 1, bookmarksSkipped: 3, warning: "Not all." });
        var said = el("w-import-status").textContent;
        same([strong("w-next"), el("w-next").textContent, strong("w-import-btn")], [true, text("welcome.next"), false], "done");
        same([said.indexOf(text("settings.migration.duplicatesSkipped") + ": 3") > 0, said.indexOf("Not all.") > 0], [true, true], "with what was left out");
    "#);
}

/// Every change of the setup saves all settings: with the older ones it took back the links and the
/// search engines that the import had brought.
#[test]
fn a_change_after_the_import_keeps_what_it_brought() {
    run(r#"
        step(4);
        mbReceive({ type: "browsers", browsers: [{ id: "a", name: "Brave" }] });
        el("w-import-btn").click();
        mbReceive({ type: "state", config: config(["first", "imported"]) });
        mbReceive({ type: "importResult", ok: true });
        step(3); el("w-sleep-after").value = "1h"; fire(el("w-sleep-after"), "change");
        same(messages("saveConfig").map(function (m) { return m.config.quickLinks; }).pop(), ["first", "imported"], "both are kept");
    "#);
}

/// The setup imports without asking what: Settings, which asks, starts from the same.
#[test]
fn both_screens_import_the_same() {
    let (setup, settings) = (include_str!("../ui/pages/welcome.js"), include_str!("../ui/pages/settings.html"));
    let kinds = [
        ("bookmarks", "imp-bookmarks"),
        ("preserveFolders", "imp-preserve-folders"),
        ("history", "imp-history"),
        ("quickLinks", "imp-quicklinks"),
        ("searchEngines", "imp-search-engines"),
        ("tabs", "imp-tabs"),
    ];
    for (kind, id) in kinds {
        assert!(setup.contains(&format!("{kind}: true")), "{kind} in the setup");
        assert!(settings.contains(&format!("id=\"{id}\" checked")), "{kind} in Settings");
    }
    assert!(setup.contains(r#"historyRange: "days90""#) && settings.contains(r#"value="days90" data-i18n="settings.migration.range90d" selected"#));
}
