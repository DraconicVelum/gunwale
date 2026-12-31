"""The names of the interface fonts in Settings while the language changes, in the real program on Windows.

    python benchmarks/settings_language.py target/debug/gunwale.exe

A clean profile. With each font selected, every language of the browser is picked in the list of Settings.
Each time the closed field has to show the name of that font in that language (what the engine says it
shows, not only what the page asked for), the list has to have the names of that language, the choice has
to be the same and the font of the page too. A picture of the last state of each language is printed.
The page is driven through the debugging port of WebView2; other systems have none.
"""

import base64
import json
import os
import socket
import struct
import subprocess
import sys
import tempfile
import time
import urllib.request
from pathlib import Path

import leftovers
from leftovers import WINDOWS, windows
from time_machine import press_ctrl, write

PORT = 9333
ROOT = Path(__file__).resolve().parent.parent
FONTS = {"system": "fontSystem", "sans": "fontSans", "geometric": "fontGeometric", "mono": "fontMono"}

failures = []


def check(what, right, found=""):
    print(f"settings language: {'ok' if right else 'FAILED'} - {what}{'' if right else f' ({found})'}")
    if not right:
        failures.append(what)


def until(right, seconds=30):
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        found = right()
        if found:
            return found
        time.sleep(0.3)
    return None


class Page:
    """The protocol of the debugging port, over a WebSocket written by hand: nothing to install."""

    def __init__(self, address):
        host, path = address.removeprefix("ws://").split("/", 1)
        name, port = host.split(":")
        self.socket = socket.create_connection((name, int(port)), 30)
        key = base64.b64encode(os.urandom(16)).decode()
        self.socket.sendall(f"GET /{path} HTTP/1.1\r\nHost: {host}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n"
                            f"Sec-WebSocket-Key: {key}\r\nSec-WebSocket-Version: 13\r\n\r\n".encode())
        answer = b""
        while b"\r\n\r\n" not in answer:
            answer += self.read(1)
        assert b" 101 " in answer.split(b"\r\n")[0], answer
        self.asked = 0

    def read(self, count):
        data = b""
        while len(data) < count:
            piece = self.socket.recv(count - len(data))
            if not piece:
                raise OSError("the debugging port closed")
            data += piece
        return data

    def message(self):
        text = b""
        while True:
            first, second = self.read(2)
            length = second & 127
            if length > 125:
                length = struct.unpack(">H" if length == 126 else ">Q", self.read(2 if length == 126 else 8))[0]
            payload = self.read(length)
            if first & 15 in (0, 1):
                text += payload
                if first & 128:
                    return json.loads(text)

    def ask(self, method, **params):
        self.asked += 1
        body = json.dumps({"id": self.asked, "method": method, "params": params}).encode()
        size = len(body)
        head = b"\x81" + (bytes([128 | size]) if size < 126 else b"\xfe" + struct.pack(">H", size) if size < 65536
                          else b"\xff" + struct.pack(">Q", size))
        mask = os.urandom(4)
        self.socket.sendall(head + mask + bytes(byte ^ mask[i % 4] for i, byte in enumerate(body)))
        while True:
            answer = self.message()
            if answer.get("id") == self.asked:
                return answer.get("result", {})

    def run(self, script):
        return self.ask("Runtime.evaluate", expression=script, returnByValue=True).get("result", {}).get("value")

    def shown(self, selector):
        """What the engine says that the field shows."""
        root = self.ask("DOM.getDocument")["root"]["nodeId"]
        node = self.ask("DOM.querySelector", nodeId=root, selector=selector)["nodeId"]
        nodes = self.ask("Accessibility.getPartialAXTree", nodeId=node, fetchRelatives=False)["nodes"]
        return nodes[0].get("value", {}).get("value")


def open_pages():
    """The pages that the debugging port names, or why it names none."""
    try:
        with urllib.request.urlopen(f"http://127.0.0.1:{PORT}/json", timeout=2) as answer:
            return json.load(answer)
    except OSError as error:
        return str(error)


def settings_target():
    pages = open_pages()
    if isinstance(pages, str):
        return None
    return next((p["webSocketDebuggerUrl"] for p in pages if "settings" in p.get("url", "")), None)


def main():
    if not WINDOWS:
        print("settings language: only the engine of Windows has a debugging port")
        return
    locales = {path.stem: json.loads(path.read_text(encoding="utf-8")) for path in (ROOT / "ui" / "locales").glob("*.json")}
    folder = Path(tempfile.mkdtemp(prefix="gunwale-language-"))
    (folder / "config").mkdir()
    settings = {"version": 2, "onboardingCompleted": True, "language": "pt-BR", "updates": {"autoCheck": False}}
    (folder / "config" / "config.json").write_text(json.dumps(settings))
    # A debug build reads this one. The variable of WebView2 is ignored where the program runs as administrator.
    env = os.environ | {"MB_PROFILE_DIR": str(folder), "MB_DEBUG_PORT": str(PORT)}
    browser = subprocess.Popen([str(Path(sys.argv[1]).resolve())], env=env,
                               stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    try:
        check("the window opens", until(lambda: windows(browser.pid), 60))
        time.sleep(3)
        press_ctrl("l")
        write("gunwale://settings/#appearance")
        address = until(settings_target, 60)
        found = open_pages()
        check("Settings answers on the debugging port", address,
              found if isinstance(found, str) else [p.get("url") for p in found])
        if not address:
            return
        page = Page(address)
        font_field = 'select[data-bind="appearance.uiFont"]'
        check("the section is there", until(lambda: page.run(f"!!document.querySelector('{font_field}')"), 60))

        def choose(selector, value):
            page.run(f"(function(s){{s.value={json.dumps(value)};s.dispatchEvent(new Event('change',{{bubbles:true}}));}})"
                     f"(document.querySelector({json.dumps(selector)}))")

        state = (f"(function(s){{return {{value:s.value,names:[].map.call(s.options,function(o){{return o.textContent}}),"
                 f"font:document.documentElement.dataset.font,lang:document.documentElement.lang}}}})"
                 f"(document.querySelector('{font_field}'))")
        order = ["pt-BR"] + sorted(code for code in locales if code != "pt-BR") + ["pt-BR"]
        for font in FONTS:
            choose(font_field, font)
            check(f"{font} is applied", until(lambda: page.run(state)["font"] == font, 15), page.run(state))
            for language in order:
                choose("#language-select", language)
                texts = locales[language]["settings"]["appearance"]
                names = [texts[key] for key in FONTS.values()]
                until(lambda: page.run(state)["names"] == names, 15)
                time.sleep(0.5)
                seen, shown = page.run(state), page.shown(font_field)
                check(f"{font} in {language}: the field shows \"{texts[FONTS[font]]}\"", shown == texts[FONTS[font]], shown)
                check(f"{font} in {language}: the list, the choice and the font of the page",
                      (seen["names"], seen["value"], seen["font"]) == (names, font, font), seen)
                if font == "mono":
                    # The language and the font, side by side with their names, for a person to look at.
                    box = page.run("(function(){var s=document.querySelector('#language-select');s.scrollIntoView();"
                                   "var r=s.closest('.card').getBoundingClientRect();"
                                   "return {x:r.x+scrollX,y:r.y+scrollY,width:r.width,height:r.height}})()")
                    time.sleep(0.5)
                    picture = page.ask("Page.captureScreenshot", clip=box | {"scale": 0.5})["data"]
                    print(f"settings language picture {language}: {picture}")
    finally:
        for window in windows(browser.pid):
            leftovers.close(window)
        try:
            browser.wait(30)
        except subprocess.TimeoutExpired:
            browser.kill()


main()
sys.exit(1 if failures else 0)
