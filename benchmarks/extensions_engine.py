"""What WebView2 gives an extension of the parts that the browser doesn't show: badges, commands, the side
panel and a New Tab page of its own. Run in the real program on Windows, with an extension written here.

    python benchmarks/extensions_engine.py target/debug/gunwale.exe

It states what it finds and fails only when it could not look: the findings are what the work on these
four starts from. The copy of the extension doesn't run our own script (`compat.js`), so these are the
functions of the engine.
"""

import http.server
import json
import os
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path

import devtools
import leftovers
from leftovers import WINDOWS, windows

PORT = 9334
# A public key made for this check: the id of the extension comes from it.
KEY = ("MIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8AMIIBCgKCAQEAwC5sE27rIKIEbx6TJlSF/9IJdZ51PAoUBvfvdBGin8okL123diXKaqWydwMlhDOMerB0ipLu5oucToHo"
       "0lqeM1dE88oL/JsC6c66mi03inoOZRxrMZfLHW1xoBXyd1FH4Ib6FTiLoHt2ijnlY+sHIJt1EL08o90plWOekW+5XqLareC/9JMvLdGE3cOmJVaRsQrOP7pCKUy"
       "YhHwCnY3i2baQ0Ac7fq++7FYnMyNBSpU0Kjnj6MGCIJ1iOqxiCJ/AEiFVpYVLLVbrM94/6xNoHWFY/vzzArtX8Xj8AURVff/r1JVpmpQQKSqb6P2foNePWVXG7"
       "8A4PnsOpEOg1Vh9+wIDAQAB")
ID = "ngmiibfnbkpoegjjaghhfkkhnfajbdpb"
MARK = "0123456789abcdef0123456789abcdef"

MANIFEST = {
    "manifest_version": 3, "name": "Probe", "version": "1.0", "key": KEY,
    "permissions": ["sidePanel", "storage", "tabs"],
    "background": {"service_worker": "worker.js"},
    "action": {"default_popup": "popup.html"},
    "side_panel": {"default_path": "side.html"},
    "chrome_url_overrides": {"newtab": "newtab.html"},
    "commands": {"_execute_action": {"suggested_key": {"default": "Ctrl+Shift+Y"}},
                 "say": {"suggested_key": {"default": "Alt+Shift+K"}, "description": "say"}},
}

WORKER = """self.fired = []; self.seen = [];
if (chrome.commands) chrome.commands.onCommand.addListener(function (name) { self.fired.push(name); });
chrome.windows.onFocusChanged.addListener(function (id) { self.seen.push("window " + id); });
chrome.tabs.onActivated.addListener(function (at) { self.seen.push("tab " + at.tabId); });
"""

# Each line on its own: one that fails says why, and the others still answer.
QUESTIONS = """(async function () {
  var out = {};
  async function ask(name, work) {
    try { out[name] = await Promise.race([work(), new Promise(function (r) { setTimeout(r, 5000, "no answer in 5 s"); })]); }
    catch (e) { out[name] = "error: " + (e && e.message || e); }
  }
  async function front() { return (await chrome.tabs.query({ active: true, lastFocusedWindow: true }))[0]; }
  await ask("engine", async function () { return navigator.userAgent; });
  await ask("parts", async function () { return Object.keys(chrome).sort(); });
  await ask("action", async function () { return chrome.action && Object.keys(chrome.action).sort(); });
  await ask("commands", async function () { return chrome.commands && Object.keys(chrome.commands).sort(); });
  await ask("sidePanel", async function () { return chrome.sidePanel && Object.keys(chrome.sidePanel).sort(); });
  await ask("badge", async function () {
    await chrome.action.setBadgeText({ text: "7" });
    await chrome.action.setBadgeBackgroundColor({ color: "#ff0000" });
    return [await chrome.action.getBadgeText({}), await chrome.action.getBadgeBackgroundColor({})];
  });
  await ask("badge of one tab", async function () {
    var tab = await front();
    await chrome.action.setBadgeText({ text: "9", tabId: tab.id });
    return { tab: tab.id, window: tab.windowId, url: tab.url, text: await chrome.action.getBadgeText({ tabId: tab.id }) };
  });
  await ask("commands of the manifest", async function () { return await chrome.commands.getAll(); });
  await ask("a command can be told", async function () {
    chrome.commands.onCommand.dispatch("told");
    await new Promise(function (r) { setTimeout(r, 200); });
    return self.fired.indexOf("told") >= 0;
  });
  await ask("side panel options", async function () {
    await chrome.sidePanel.setOptions({ path: "side.html", enabled: true });
    return await chrome.sidePanel.getOptions({});
  });
  await ask("side panel on the button", async function () {
    await chrome.sidePanel.setPanelBehavior({ openPanelOnActionClick: true });
    return await chrome.sidePanel.getPanelBehavior();
  });
  return out;
})()"""

OPEN_PANEL = """(async function () {
  try {
    var tab = (await chrome.tabs.query({ active: true, lastFocusedWindow: true }))[0];
    var done = chrome.sidePanel.open({ tabId: tab.id }).then(function () { return "open() answered"; });
    return await Promise.race([done, new Promise(function (r) { setTimeout(r, 5000, "no answer in 5 s"); })]);
  } catch (e) { return "error: " + (e && e.message || e); }
})()"""

TABS = """chrome.tabs.query({}).then(function (tabs) {
  return { tabs: tabs.map(function (t) { return [t.id, t.windowId, t.active, t.url]; }), seen: self.seen };
})"""

failures = []


def found(what, value):
    print(f"extensions engine: {what} = {json.dumps(value)}")


def check(what, right, seen=""):
    print(f"extensions engine: {'ok' if right else 'FAILED'} - {what}{'' if right else f' ({seen})'}")
    if not right:
        failures.append(what)
    return right


def until(right, seconds=30):
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        answer = right()
        if answer:
            return answer
        time.sleep(0.3)
    return None


class Site(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        body = f"<!DOCTYPE html><title>{self.path[1:]}</title><p style='font:40px sans-serif'>{self.path[1:]}".encode()
        self.send_response(200)
        self.send_header("Content-Type", "text/html")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, *_):
        pass


def profile(folder):
    (folder / "config").mkdir()
    settings = {"version": 2, "onboardingCompleted": True, "language": "en", "updates": {"autoCheck": False}}
    (folder / "config" / "config.json").write_text(json.dumps(settings))
    version = {"mark": MARK, "version": "1.0", "name": "Probe", "popup": "popup.html", "bytes": 1}
    listed = {"id": ID, "source": "own", "enabled": True, "pinned": True, "now": version}
    (folder / "config" / "extensions.json").write_text(json.dumps({"list": [listed]}))
    files = folder / "data" / "extensions" / MARK
    files.mkdir(parents=True)
    (files / "manifest.json").write_text(json.dumps(MANIFEST))
    (files / "worker.js").write_text(WORKER)
    for name in ("popup", "side", "newtab"):
        (files / f"{name}.html").write_text(f"<!DOCTYPE html><title>{name}</title><body style='width:200px'>{name}")


def addresses():
    pages = devtools.open_pages(PORT)
    return pages if isinstance(pages, str) else [f"{p.get('type')} {p.get('url')}" for p in pages]


def keys(*codes):
    for code in codes:
        leftovers.user32.keybd_event(code, 0, 0, 0)
    for code in reversed(codes):
        leftovers.user32.keybd_event(code, 0, 2, 0)
    time.sleep(2)


def main():
    if not WINDOWS:
        print("extensions engine: only Windows has extensions")
        return
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Site)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    at = f"http://127.0.0.1:{server.server_port}/"
    folder = Path(tempfile.mkdtemp(prefix="gunwale-extensions-"))
    profile(folder)
    program = str(Path(sys.argv[1]).resolve())
    env = os.environ | {"MB_PROFILE_DIR": str(folder), "MB_DEBUG_PORT": str(PORT)}
    quiet = {"stdout": subprocess.DEVNULL, "stderr": subprocess.DEVNULL}
    browser = subprocess.Popen([program, at + "first"], env=env, **quiet)
    try:
        check("the window opens", until(lambda: windows(browser.pid), 60))
        worker = until(lambda: devtools.target(
            PORT, lambda p: p.get("type") == "service_worker" and ID in p.get("url", "")), 90)
        if not check("the engine runs the extension", worker, addresses()):
            found("extensions.json", (folder / "config" / "extensions.json").read_text())
            return
        time.sleep(5)
        page = devtools.Page(worker["webSocketDebuggerUrl"])
        for what, value in (page.run(QUESTIONS, awaitPromise=True) or {}).items():
            found(what, value)

        window = windows(browser.pid)[0]
        leftovers.user32.SetForegroundWindow(window)
        keys(0x12, 0x10, ord("K"))  # Alt+Shift+K
        found("the engine runs Alt+Shift+K by itself", page.run("self.fired"))
        keys(0x11, 0x10, ord("Y"))  # Ctrl+Shift+Y
        found("pages after Ctrl+Shift+Y", addresses())
        keys(0x1B)

        found("chrome.sidePanel.open", page.run(OPEN_PANEL, awaitPromise=True, userGesture=True))
        time.sleep(3)
        found("pages after opening the side panel", addresses())

        subprocess.Popen([program, at + "second"], env=env, **quiet).wait(20)
        time.sleep(6)
        found("two tabs, the second in front", page.run(TABS, awaitPromise=True))
        page.run("self.seen = []")
        keys(0x11, ord("1"))
        time.sleep(2)
        found("back on the first tab", page.run(TABS, awaitPromise=True))
    finally:
        for window in windows(browser.pid):
            leftovers.close(window)
        try:
            browser.wait(30)
        except subprocess.TimeoutExpired:
            browser.kill()


main()
sys.exit(1 if failures else 0)
