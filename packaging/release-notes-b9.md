# Notes for Gunwale 1.0-b9 (draft)

Parts that have to be in `release-notes.md` when the version changes to 1.0.0-beta.9. Nothing publishes this file: delete it once they are there.

## The button with three lines

It opens a menu now: new tab, window and private window, bookmarks (all of them, without the bar), history, downloads, settings, zoom, print, find in page and more. Settings is in the menu, and `Ctrl+,` still opens it.

## Turkish and Hindi

The browser speaks Turkish and Hindi now, six languages in all.

## A switch for dark websites

Settings > Layout > Toolbar buttons can put a "Darken websites" button on the toolbar. It is not there unless you ask for it, and it is the same switch as the one in Settings.

## Going back to 1.0-b8

**Time Machine saves pages again in 1.0-b8.** In 1.0-b9 it is off until you turn it on, also if you used it before. 1.0-b8 has no such switch, so after going back it saves pages as before, in the way you had chosen (by itself, unless you changed that). The copies you already have stay. 1.0-b8 forgets the switch, so it is off again when you return to 1.0-b9.

## Memory on Linux, next to WebKit's MiniBrowser

Gunwale takes a little more than the engine's own test browser with little open, and less with many sites or after closing tabs. Memory is PSS in MB of the browser and every engine process (video memory not counted): median of three rounds, lowest to highest in brackets.

| Case | Gunwale | MiniBrowser |
| --- | --- | --- |
| New Tab page | 216 (215–220) | 203 (203–204) |
| Two Wikipedia pages | 479 (473–483) | 469 (463–473) |
| Ten real sites | 1,889 (1,812–1,915) | 2,527 (2,294–2,568) |
| Two minutes after closing the ten sites | 289 (287–289) | 1,407 (1,344–1,409) |
| Thirty local pages | 1,795 (1,793–1,800) | 1,917 (1,906–1,924) |
| Two minutes after closing the thirty | 259 (258–262) | 285 (285–286) |

**How it was measured**

- One computer: Dell Alienware 14, Intel i5-4200M held at 798 MHz, 16 GB, pages drawn by Intel HD 4600, X11, WebKitGTK 2.50.3 (Ubuntu 24.04 packages), window of 1100 × 760.
- Gunwale: a release build of commit `4f85713` with a profile of its own and its ad blocker on, as it comes. This was before 1.0-b9 was finished: Time Machine was still on by default. For Gunwale the first three rows have four rounds.
- MiniBrowser: from the same system package, private window, no ad blocker. Both ran with `WEBKIT_DMABUF_RENDERER_FORCE_SHM=1`, which Gunwale sets by itself on this computer.
- Read from `/proc/PID/smaps_rollup`, 25 seconds on the New Tab page and 30 seconds after the last site or tab.
- Sites: wikipedia.org, Wikipedia's article "Web browser", GitHub, BBC News, YouTube, Stack Overflow, Reddit, The Guardian, Hacker News and MDN. They change from day to day.
- After its tabs are closed MiniBrowser keeps 12 engine processes, which is where its 1.4 GB come from.
- The difference with ten sites has not been traced to the ad blocker: with it off Gunwale took 1,894 MB (1,694 to 2,183).

## Thanks

To @ItzKubass for the pull requests [#55](https://github.com/Hansolox80/gunwale/pull/55) (View page source on Windows), [#63](https://github.com/Hansolox80/gunwale/pull/63) (the empty row in private New Tab pages) and [#66](https://github.com/Hansolox80/gunwale/pull/66) (playlists in background tabs). 1.0-b9 corrects the three with code of its own.

To @emreucar0402 for the Turkish translation ([#67](https://github.com/Hansolox80/gunwale/pull/67)), reviewed line by line and completed for 1.0-b9, and to @DeadLyBro for asking for it ([#51](https://github.com/Hansolox80/gunwale/issues/51)).
