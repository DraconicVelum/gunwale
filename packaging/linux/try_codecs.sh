#!/usr/bin/env bash
# What the browser says about videos on a fresh system, and whether its command is the right one
# (in a container, as root).
#
# Usage: try_codecs.sh FILE.AppImage FILM.mp4 OUT_DIR
#
# A page with an MP4 (H.264 and AAC) is opened in a clean profile. Either it plays, or the browser names
# the command that is missing. That command is run here, word for word, and then the same page has to play
# in another clean profile, with nothing said. The setup is photographed before and after.

set -uo pipefail

FILE="$1"
FILM="$2"
OUT="$3"
TRY="$(mktemp -d)"
FAILED=0
mkdir -p "${OUT}"
chmod 755 "${TRY}"
say() { printf '\n=== %s\n' "$*"; }
check() {
  local name="$1"
  shift
  if "$@"; then echo "ok - ${name}"; else echo "FAILED - ${name}"; FAILED=1; fi
}
# install COMMAND...: the command of a person, without the questions.
install() {
  local command="${*#sudo }"
  case "${command}" in
    pacman*) command="pacman -Sy >/dev/null; ${command} --noconfirm" ;;
    zypper*) command="zypper --non-interactive --gpg-auto-import-keys ${command#zypper }" ;;
    apt*) command="apt-get update; DEBIAN_FRONTEND=noninteractive ${command} -y" ;;
    *) command="${command} -y" ;;
  esac
  sh -c "{ ${command}; } >>'${OUT}/packages.log' 2>&1" || { tail -n 20 "${OUT}/packages.log"; return 1; }
}

. /etc/os-release
say "${PRETTY_NAME}"
case " ${ID} ${ID_LIKE:-} " in
  *" arch "*) pacman -Syu --noconfirm >>"${OUT}/packages.log" 2>&1; install pacman -S --needed tar gzip xorg-server-xvfb imagemagick dbus python ttf-dejavu ;;
  *" fedora "*) install dnf install tar gzip util-linux xorg-x11-server-Xvfb ImageMagick dbus-daemon python3 dejavu-sans-fonts ;;
  *suse*) install zypper install tar gzip util-linux xorg-x11-server-Xvfb ImageMagick dbus-1-daemon python3 dejavu-fonts shadow ;;
  *) install apt-get install xvfb imagemagick dbus dbus-x11 python3 fonts-dejavu-core ;;
esac
useradd -m person 2>/dev/null
cp "${FILE}" "${TRY}/Gunwale.AppImage" && chmod 755 "${TRY}/Gunwale.AppImage"
(cd "${TRY}" && ./Gunwale.AppImage --appimage-extract >/dev/null 2>&1)
chmod -R a+rX "${TRY}"
RUN="${TRY}/squashfs-root/AppRun"

ENGINE="$("${RUN}" --version 2>&1 | sed -n 's/^    sudo //p')"
say "The engine: ${ENGINE}"
if [ -n "${ENGINE}" ]; then check "the engine is installed" install "${ENGINE}"; fi
"${RUN}" --version || exit 1

cat >"${TRY}/server.py" <<'PY'
import http.server, pathlib, sys
FILM = pathlib.Path(sys.argv[1]).read_bytes()
PAGE = b"""<!doctype html><title>Film</title><h1>Film</h1><video id="v" src="/film.mp4" muted controls></video><script>
function tell(what) { fetch("/said?" + what); }
var kinds = { aac: 'audio/mp4; codecs="mp4a.40.2"', h264: 'video/mp4; codecs="avc1.4d401f"', opus: 'audio/webm; codecs="opus"', vp9: 'video/webm; codecs="vp9"' };
tell("decodes=" + Object.keys(kinds).filter(function (k) { return MediaSource.isTypeSupported(kinds[k]); }).join("+"));
v.onerror = function () { tell("error=" + v.error.code); };
v.ontimeupdate = function () { if (v.currentTime > 0.5) { v.ontimeupdate = null; tell(v.videoWidth ? "played" : "sound-only"); } };
v.play().catch(function () {});
</script>"""
class Handler(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        kind, body = ("video/mp4", FILM) if self.path == "/film.mp4" else ("text/html", PAGE)
        start, end, asked = 0, len(body) - 1, self.headers.get("Range", "")
        if asked.startswith("bytes="):
            first, _, last = asked[6:].partition("-")
            start, end = int(first or 0), min(int(last or end), end)
        part = body[start:end + 1]
        self.send_response(206 if asked else 200)
        if asked: self.send_header("Content-Range", f"bytes {start}-{end}/{len(body)}")
        self.send_header("Accept-Ranges", "bytes")
        self.send_header("Content-Type", kind); self.send_header("Content-Length", str(len(part))); self.end_headers()
        try: self.wfile.write(part)
        except OSError: pass
    def log_message(self, *args):
        if self.path.startswith("/said?"): print(self.path[6:], flush=True)
http.server.ThreadingHTTPServer(("127.0.0.1", 8000), Handler).serve_forever()
PY
python3 "${TRY}/server.py" "${FILM}" >"${OUT}/server.log" 2>/dev/null &
SERVER=$!
Xvfb :99 -screen 0 1280x860x24 >/dev/null 2>&1 &
SCREEN=$!
sleep 2

# look NAME SETUP_DONE [ADDRESS]: opens the browser in a clean profile, and keeps a picture.
look() {
  local name="$1" profile="${TRY}/profile-$1"
  mkdir -p "${profile}/config" "${TRY}/run"
  echo "{\"onboardingCompleted\":$2,\"language\":\"en\",\"updates\":{\"autoCheck\":false}}" >"${profile}/config/config.json"
  chown -R person "${profile}" "${TRY}/run"
  : >"${OUT}/server.log"
  (sleep 16; DISPLAY=:99 import -window root "${OUT}/${name}.png") &
  local picture=$!
  runuser -u person -- env HOME=/home/person XDG_RUNTIME_DIR="${TRY}/run" DISPLAY=:99 MB_PROFILE_DIR="${profile}" \
    RUST_LOG=gunwale=info NO_COLOR=1 dbus-run-session -- timeout --kill-after=5 19 "${RUN}" ${3:+"$3"} >"${OUT}/${name}.log" 2>&1
  wait "${picture}"
  echo "${name}: $(tr '\n' ' ' <"${OUT}/server.log")"
}
# What the browser said, in the setup and beside a video.
command_in() { sed -n 's/.*\(a video needs codecs of the system\|the system lacks codecs for videos\): //p' "${OUT}/$1.log" | head -n 1; }
played() { grep -qx played "${OUT}/server.log"; }

say "As the system comes"
look setup-before false
look film-before true http://127.0.0.1:8000/
COMMAND="$(command_in setup-before)"
BESIDE="$(command_in film-before)"
if played; then
  check "the film plays, and nothing is said" test -z "${COMMAND}${BESIDE}"
else
  check "the film doesn't play, and the setup says what to run: ${COMMAND}" grep -q '^sudo ' <<<"${COMMAND}"
  if grep -qx sound-only "${OUT}/server.log"; then
    # Without H.264 a page can't tell this film from a file that has only sound: nothing is proven.
    check "a film without its picture says nothing beside it" test -z "${BESIDE}"
  else
    check "beside the film it says the same" test "${BESIDE}" = "${COMMAND}"
  fi
  check "the command works" install "${COMMAND}"
  say "With that command"
  look setup-after false
  look film-after true http://127.0.0.1:8000/
  check "the film plays, with its picture" played
  check "nothing is said any more" test -z "$(command_in setup-after)$(command_in film-after)"
fi
kill "${SERVER}" "${SCREEN}"
exit "${FAILED}"
