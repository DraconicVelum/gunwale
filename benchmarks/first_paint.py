"""What the window shows while a page opens, on Windows: light flashes, and pictures that nobody asked for.

    python benchmarks/first_paint.py target/debug/gunwale.exe

Starts the program with a clean profile and a dark theme, opens dark pages of a small server on this computer
(in a new tab, and from one site to another in the same tab), and reads the window from the screen all the
time. Such a window has no reason to be light at any moment. For each step it says

    light    how long some part of the window was light, and how much of it at most
    back     parts of the window that changed and were what they had been again, within a second
    pictures how many times the window changed while nobody did anything (steps "at rest")

The last page names no colour of its own: it has to be white, as in every browser. That also proves that
the reading of the screen works.
"""

import ctypes
import http.server
import json
import os
import subprocess
import sys
import tempfile
import threading
import time
import uuid
from ctypes import wintypes
from pathlib import Path

GRID = (48, 32)
LIGHT = 140
# Text, icons and the line of the address bar are light too: a flash is larger.
PART = 0.05
PAGES = {
    "dark": "<body style='background:#0d0f12;color:#9aa'>a dark page",
    "plain": "a page without a colour",
    "move": "<body style='background:#0d0f12;color:#9aa'>on the way"
    "<script>setTimeout(() => { location = location.search.slice(1); }, 1500)</script>",
}

user32, gdi32 = ctypes.WinDLL("user32"), ctypes.WinDLL("gdi32")
for library, name, result, arguments in [
    (user32, "GetDC", wintypes.HDC, [wintypes.HWND]),
    (user32, "SetWindowPos", wintypes.BOOL, [wintypes.HWND, wintypes.HWND] + [ctypes.c_int] * 4 + [wintypes.UINT]),
    (gdi32, "CreateCompatibleDC", wintypes.HDC, [wintypes.HDC]),
    (gdi32, "CreateDIBSection", wintypes.HBITMAP,
     [wintypes.HDC, ctypes.c_void_p, wintypes.UINT, ctypes.POINTER(ctypes.c_void_p), wintypes.HANDLE, wintypes.DWORD]),
    (gdi32, "SelectObject", wintypes.HGDIOBJ, [wintypes.HDC, wintypes.HGDIOBJ]),
    (gdi32, "StretchBlt", wintypes.BOOL,
     [wintypes.HDC] + [ctypes.c_int] * 4 + [wintypes.HDC] + [ctypes.c_int] * 4 + [wintypes.DWORD]),
]:
    function = getattr(library, name)
    function.restype, function.argtypes = result, arguments


class Site(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        # /dark/600: the page "dark", which comes after 600 ms.
        name, _, wait = self.path.split("?")[0].strip("/").partition("/")
        page = PAGES.get(name)
        time.sleep(int(wait or 0) / 1000 if page else 0)
        self.send_response(200 if page else 404)
        self.send_header("Content-Type", "text/html")
        self.send_header("Cache-Control", "no-store")
        self.end_headers()
        self.wfile.write((page or "").encode())

    def log_message(self, *_):
        pass


class Screen:
    """The screen, read into a picture of a fixed size."""

    def __init__(self, width, height):
        header = (ctypes.c_uint32 * 11)(40, width, ctypes.c_uint32(-height).value, 1 | 32 << 16)
        self.size, self.screen, bits = (width, height), user32.GetDC(None), ctypes.c_void_p()
        self.canvas = gdi32.CreateCompatibleDC(self.screen)
        picture = gdi32.CreateDIBSection(self.canvas, header, 0, ctypes.byref(bits), None, 0)
        gdi32.SelectObject(self.canvas, picture)
        self.bits, self.length = bits, width * height * 4

    def read(self, box):
        left, top, right, bottom = box
        gdi32.StretchBlt(self.canvas, 0, 0, *self.size, self.screen, left, top, right - left, bottom - top, 0x00CC0020)
        gdi32.GdiFlush()
        return ctypes.string_at(self.bits, self.length)


def window_of(process):
    found = []

    @ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
    def look(window, _):
        owner, box = wintypes.DWORD(), wintypes.RECT()
        user32.GetWindowThreadProcessId(window, ctypes.byref(owner))
        user32.GetWindowRect(window, ctypes.byref(box))
        if owner.value == process.pid and user32.IsWindowVisible(window) and box.right - box.left > 400:
            found.append(window)
        return True

    user32.EnumWindows(look, 0)
    return found[0] if found else None


def box_of(window):
    box = wintypes.RECT()
    user32.GetWindowRect(window, ctypes.byref(box))
    # Without the line around the window, and only what is on the screen.
    return (max(box.left, 0) + 2, max(box.top, 0) + 2, min(box.right, user32.GetSystemMetrics(0)) - 2,
            min(box.bottom, user32.GetSystemMetrics(1)) - 2)


def watch(screen, box, seconds):
    """Every different look of the window, with its time."""
    looks, started, count = [], time.perf_counter(), 0
    while (now := time.perf_counter() - started) < seconds:
        picture = screen.read(box)
        count += 1
        if not looks or looks[-1][1] != picture:
            looks.append((now, picture))
    return looks, count


def judge(looks, seconds):
    """How long the window was light, how much of it, and how many of its parts went back to what they were."""
    cells = [[(p[i] + 2 * p[i + 1] + p[i + 2]) // 4 for i in range(0, len(p), 4)] for _, p in looks]
    ends = [at for at, _ in looks[1:]] + [seconds]
    shares = [sum(value > LIGHT for value in cell) / len(cell) for cell in cells]
    before = shares[0]
    light = sum(end - at for (at, _), end, share in zip(looks, ends, shares) if share - before > PART)
    back = 0
    for cell in range(GRID[0] * GRID[1]):
        kept = [(0.0, cells[0][cell])]
        for (at, _), values in zip(looks[1:], cells[1:]):
            if abs(values[cell] - kept[-1][1]) > 40:
                kept.append((at, values[cell]))
        back += any(abs(a[1] - c[1]) < 12 and c[0] - b[0] < 1 for a, b, c in zip(kept, kept[1:], kept[2:]))
    return light * 1000, max(shares) - before, back, shares[-1]


def run(program, server, theme, layout, maximized):
    print(f"-- {theme}, {layout}, {'maximized' if maximized else 'restored'}")
    profile = Path(tempfile.gettempdir()) / f"gunwale-paint-{uuid.uuid4().hex}"
    (profile / "config").mkdir(parents=True)
    settings = {"onboardingCompleted": True, "language": "en", "updates": {"autoCheck": False},
                "appearance": {"theme": theme, "layout": layout}, "tabs": {"confirmCloseMultiple": False}}
    (profile / "config" / "config.json").write_text(json.dumps(settings))
    environment = os.environ | {"MB_PROFILE_DIR": str(profile)}
    process = subprocess.Popen([program], env=environment)
    flashes = 0
    try:
        for _ in range(60):
            time.sleep(1)
            if process.poll() is not None:
                raise SystemExit(f"the browser ended with code {process.returncode}")
            if window := window_of(process):
                break
        else:
            raise SystemExit("no window after a minute")
        if maximized:
            user32.ShowWindowAsync(window, 3)
        user32.SetWindowPos(window, wintypes.HWND(-1), 0, 0, 0, 0, 0x0001 | 0x0002 | 0x0010)
        # The first start loads the engine, and the cursor of the address bar stops blinking after 5 s.
        time.sleep(12)
        box = box_of(window)
        small, whole = Screen(*GRID), Screen(box[2] - box[0], box[3] - box[1])

        def rest(name):
            looks, count = watch(whole, box, 5)
            print(f"{name:34} pictures {len(looks) - 1:3} in 5 s ({count} looks)")

        def step(name, address, seconds=3.0, expected_light=False):
            started = threading.Thread(target=lambda: subprocess.run([program, address], env=environment, timeout=30))
            started.start()
            looks, count = watch(small, box, seconds)
            started.join()
            light, most, back, end = judge(looks, seconds)
            print(f"{name:34} light {light:5.0f} ms, up to {most:4.0%} | back {back:4} | {count / seconds:3.0f} looks/s")
            if expected_light:
                print(f"{'':34} at the end {end:.0%} of the window is light")
                return 0 if end > 0.5 else 1
            return light > 0

        here, other = (f"http://{host}:{server.server_port}" for host in ("127.0.0.1", "localhost"))
        rest("New Tab page at rest")
        for turn in range(2):
            flashes += step(f"new tab, slow site ({turn + 1})", f"{here}/dark/600?{turn}")
            flashes += step(f"new tab, quick site ({turn + 1})", f"{other}/dark/0?{turn}")
        flashes += step("from site to site, slow", f"{here}/move/0?{other}/dark/600", 4.5)
        rest("dark site at rest")
        flashes += step("a page without a colour", f"{here}/plain/0", expected_light=True)
    finally:
        subprocess.run(["taskkill", "/T", "/F", "/PID", str(process.pid)], capture_output=True)
    return flashes


def main():
    ctypes.WinDLL("shcore").SetProcessDpiAwareness(2)
    program = str(Path(sys.argv[1]).resolve())
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Site)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    wrong = run(program, server, "oled-black", "standard", False)
    wrong += run(program, server, "default-dark", "sidebarLeft", True)
    print(f"{wrong} steps with a wrong picture")
    return 1 if wrong else 0


if __name__ == "__main__":
    sys.stdout.reconfigure(line_buffering=True)
    sys.exit(main())
