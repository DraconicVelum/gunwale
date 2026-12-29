//! The page of the bookmarks, run by WebKit's script engine against the stand-in page of `top_bar`.
#![cfg(target_os = "linux")]

use javascriptcore::{Context, ContextExt, ExceptionExt};

const START: &str = r#"
  var FIELDS = { query: 100 }, MB_I18N = {}, MB_META = { language: "en", platform: "linux", scheme: "x", hosts: [] };
"#;

// What the lists need and the top bar doesn't.
const PAGE: &str = r#"
  Object.defineProperty(Element.prototype, "content", { get: function () { return this; } });
  Element.prototype.cloneNode = function () { return new Element(this.tagName); };
  document.getElementsByClassName = function () { return []; };
"#;

const HELPERS: &str = r#"
  var all = ["a", "b", "c", "d", "e", "f"].map(function (n) { return { url: "https://" + n + ".example/", title: n }; });
  function rows() {
    var out = [];
    (function look(el) {
      if ((" " + el.className + " ").indexOf(" list-row ") >= 0) out.push(el);
      else el.children.forEach(look);
    })(document.getElementById("list"));
    return out;
  }
  function names() { return rows().map(function (r) { return r.dataset.url.slice(8, 9); }).join(""); }
  // What a pointer that stays where it is does: `count` is what the engine says for clicks in one place.
  function click(count, at) {
    var buttons = rows()[1].querySelectorAll(".row-action");
    fire(buttons[buttons.length - 1], "click", { detail: count, timeStamp: at });
  }
  function expect(what, got, wanted) { if (got !== wanted) throw new Error(what + ": " + got + ", not " + wanted); }
  mbReceive({ type: "bookmarks", items: all, folders: [] });
"#;

fn run(scenario: &str) {
    let context = Context::new();
    for (name, code) in [
        ("texts", START),
        ("dom.js", include_str!("top_bar/dom.js")),
        ("page", PAGE),
        ("common.js", include_str!("../ui/shared/common.js")),
        ("lists.js", include_str!("../ui/pages/lists.js")),
        ("bookmarks.js", include_str!("../ui/pages/bookmarks.js")),
        ("helpers", HELPERS),
        ("scenario", scenario),
    ] {
        let _ = context.evaluate_with_source_uri(code, name, 1);
        if let Some(e) = context.exception() {
            let file = e.source_uri().unwrap_or_default();
            panic!("{file}:{}: {}", e.line_number(), e.message().unwrap_or_default());
        }
    }
}

/// In 1.0-b8 every click after the first was taken for the end of a double click, until the person paused.
#[test]
fn clicks_in_a_row_remove_one_bookmark_each() {
    run(r#"
      [1, 2, 3, 4].forEach(function (n) { click(n, 1000 + 300 * n); });
      expect("300 ms apart", names(), "af");
    "#);
    run(r#"
      [1, 2, 3, 4].forEach(function (n) { click(n, 1000 + 120 * n); });
      expect("a quick hand loses only the second click", names(), "aef");
    "#);
    run(r#"
      click(1, 1000); click(2, 1150);
      expect("a double click removes one", names(), "acdef");
    "#);
}

/// A list that was on its way when a bookmark was removed still has it.
#[test]
fn an_older_list_brings_no_removed_bookmark_back() {
    run(r#"
      click(1, 1000);
      mbReceive({ type: "bookmarks", items: all, folders: [] });
      expect("the older list", names(), "acdef");
      mbReceive({ type: "bookmarks", items: all.filter(function (b) { return b.title !== "b"; }), folders: [] });
      expect("the new one", names(), "acdef");
      mbReceive({ type: "bookmarks", items: all, folders: [] });
      expect("saved again later", names(), "abcdef");
    "#);
}
