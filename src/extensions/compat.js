// What the engine has no answer for, because it knows no window with tabs: the page on the screen, and
// new tabs. Runs before the scripts of the extension, in its background part and in its pages.
//
// `{mark}` is a random name that only this extension and the browser know. A new tab is asked for with
// the address `{mark}.html#<+ or -><address>`, so the browser knows who asks: a website can't.
(function () {
  "use strict";
  var MARK = "{mark}";
  var c = self.chrome;
  if (!c || !c.runtime || !c.runtime.id || !c.tabs || self[MARK]) return;
  Object.defineProperty(self, MARK, { value: click });
  var PAGE = c.runtime.getURL(MARK + ".html");
  // The browser gives this name to the panel under the button.
  var panel = self.name === MARK;
  var query = c.tabs.query.bind(c.tabs), create = c.tabs.create.bind(c.tabs);

  // As the functions of the engine: with a promise, or with a function at the end.
  function replace(owner, name, work) {
    if (!owner || !owner[name]) return;
    owner[name] = function () {
      var args = [].slice.call(arguments);
      var done = typeof args[args.length - 1] === "function" ? args.pop() : null;
      var answer = work.apply(null, args);
      if (!done) return answer;
      answer.then(done, function () { done(); });
    };
  }

  function tell(note) {
    var message = {};
    message[MARK] = note;
    return c.runtime.sendMessage(message).catch(function () {});
  }

  // The panel is a window of its own for the engine, and gets the keyboard. `front`: the page behind it,
  // which still has it now.
  var windows = null;
  if (panel) {
    windows = Promise.all([c.tabs.getCurrent(), query({ active: true, lastFocusedWindow: true })]).then(function (found) {
      return { own: found[0] && found[0].windowId, front: found[1][0] };
    });
    windows.then(function (both) { tell({ windows: both }); });
    // Pages lay themselves out in another way in a tab, which this is for the engine.
    replace(c.tabs, "getCurrent", function () { return Promise.resolve(); });
    var views = c.extension && c.extension.getViews;
    if (views) c.extension.getViews = function (info) { return info && info.type === "popup" ? [self] : views.call(c.extension, info); };
  } else {
    c.runtime.onMessage.addListener(function (message) {
      var note = message && message[MARK];
      if (!note) return;
      windows = Promise.resolve(note.windows);
      var action = c.action || c.browserAction || c.pageAction;
      if (note.click && action) action.onClicked.dispatch(note.windows.front);
    });
  }

  // The browser calls it in `{mark}.html`. `site`: an extension that may only work on the page where its
  // button is used is allowed there by a question of the engine, once for each site.
  function click(site, popup) {
    var asked = site ? c.permissions.request({ origins: [site + "/*"] }).catch(function () {}) : null;
    Promise.all([windows, asked]).then(function (found) {
      if (popup) self.location.replace(c.runtime.getURL(popup));
      else tell({ windows: found[0], click: true }).then(function () { self.close(); });
    });
  }

  replace(c.tabs, "query", function (info) {
    var asks = Object.assign({}, info);
    // For the engine every page is in a window of the type "popup".
    if (asks.windowType === "normal") delete asks.windowType;
    var current = asks.currentWindow || asks.lastFocusedWindow || asks.windowId === c.windows.WINDOW_ID_CURRENT;
    if (!windows || !current) return query(asks);
    return Promise.all([windows, c.windows.getLastFocused()]).then(function (found) {
      if (panel || found[1].id === found[0].own) {
        delete asks.currentWindow;
        delete asks.lastFocusedWindow;
        asks.windowId = found[0].front && found[0].front.windowId;
      }
      return query(asks);
    });
  });

  // The engine makes the tab and says nothing about it.
  function open(url, active) {
    var address = new URL(url || "about:blank", c.runtime.getURL("")).href;
    return new Promise(function (resolve) {
      var limit = setTimeout(end, 5000);
      function end(tab) {
        clearTimeout(limit);
        c.tabs.onCreated.removeListener(end);
        resolve(tab);
      }
      c.tabs.onCreated.addListener(end);
      create({ url: PAGE + "#" + encodeURIComponent((active === false ? "-" : "+") + address) });
    });
  }
  replace(c.tabs, "create", function (info) { return open(info && info.url, info && info.active); });
  replace(c.windows, "create", function (info) {
    return Promise.all([].concat((info && info.url) || []).map(function (url) { return open(url); })).then(function (tabs) {
      return { id: tabs[0] && tabs[0].windowId, tabs: tabs, focused: true, type: "normal" };
    });
  });
  replace(c.runtime, "openOptionsPage", function () {
    var manifest = c.runtime.getManifest();
    return open((manifest.options_ui && manifest.options_ui.page) || manifest.options_page).then(function () {});
  });
})();
