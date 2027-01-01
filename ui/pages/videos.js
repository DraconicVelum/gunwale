// The package that a Linux system lacks to play videos: the same in the setup and in Settings. The system
// is asked when the place appears and when the person comes back to the window. It is said only when a
// file is missing on the disk and the engine of this page says too that it can't decode.
(function () {
  "use strict";

  var MB = window.MB;
  var NEEDED = ['audio/mp4; codecs="mp4a.40.2"', 'video/mp4; codecs="avc1.4d401f"'];
  var COPIED_FOR = 2000;

  function t(key, more) { return MB.t("videos." + key, more); }

  function el(tag, cls, text) {
    var node = document.createElement(tag);
    if (cls) node.className = cls;
    if (text) node.textContent = text;
    return node;
  }

  // Asked only when a file is missing: the answer makes the engine load its decoders.
  var lacks = null;
  function engineLacks() {
    if (lacks === null) {
      var media = window.MediaSource;
      lacks = !!media && NEEDED.some(function (type) { return !media.isTypeSupported(type); });
    }
    return lacks;
  }

  // Writes into `place`, which is hidden while there is nothing to say.
  //   goOn: what "Continue anyway" does. Without it there is no such button.
  //   none: says that nothing is missing, instead of hiding.
  // Returns what to do with the answer, and with a new language.
  MB.videos = function (place, o) {
    var known = false, missing = null, wasMissing = false, leftOut = false;

    function ask() { MB.send({ cmd: "getVideoPackages" }); }

    function copyButton() {
      var copy = el("button", o.goOn ? "btn primary" : "btn", t("copy"));
      copy.type = "button";
      copy.addEventListener("click", function () {
        MB.send({ cmd: "copyVideoCommand" });
        copy.textContent = t("copied");
        setTimeout(function () { copy.textContent = t("copy"); }, COPIED_FOR);
      });
      return copy;
    }

    function render() {
      if (!known) return;
      place.textContent = "";
      place.hidden = leftOut || !(missing || wasMissing || o.none);
      if (place.hidden) return;
      if (!missing) {
        place.appendChild(el("p", "", t(wasMissing ? "installed" : "none")));
        return;
      }
      var row = el("div", "btn-row");
      if (o.goOn) place.appendChild(el("h3", "", t("title"))); // in Settings the row has a name
      place.append(
        el("p", "", t("text", { system: missing.system || t("thisSystem"), packages: missing.packages.join(", ") })),
        el("p", "", t(missing.command ? "run" : "noCommand"))
      );
      if (missing.command) {
        place.appendChild(el("code", "", missing.command));
        row.appendChild(copyButton());
      }
      if (o.goOn) {
        var on = el("button", "btn", t("goOn"));
        on.type = "button";
        on.addEventListener("click", function () {
          leftOut = true;
          render();
          o.goOn();
        });
        row.appendChild(on);
      }
      if (row.children.length) place.appendChild(row);
    }

    window.addEventListener("focus", ask);
    ask();

    return {
      render: render,
      hasCommand: function () { return !place.hidden && !!missing && !!missing.command; },
      receive: function (msg) {
        var now = msg.missing && engineLacks() ? msg.missing : null;
        // The same answer again: a button that has the keyboard stays.
        if (known && JSON.stringify(now) === JSON.stringify(missing)) return;
        known = true;
        missing = now;
        wasMissing = wasMissing || !!now;
        render();
      },
    };
  };
})();
