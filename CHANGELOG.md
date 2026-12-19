# Changelog

All notable changes to this project are listed here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/).

## [Unreleased]

## [1.1.0] - 2026-12-19

### Fixed

- A Samsung soundbar plays. It showed the stream as connected, and the room showed no loss,
  but the soundbar stayed silent. The fix changes the order of the requests that start a
  stream (Nyx-Refrain pull request #22). Other speakers that use Apple's AirPlay kit for other
  brands may have had the same problem; they are untested.

### Changed

- Nyx-Refrain is pinned to upstream master after release 0.9.5 plus the fix above, taken from a
  fork until upstream merges it. Upstream changes since 0.9.5: discovery also sends a standard
  multicast query, so it finds receivers whose answers do not fit a legacy query.

## [1.0.3] - 2026-12-18

### Changed

- Updated the libraries the app uses to their latest compatible versions, among them tokio
  1.54.2.

## [1.0.2] - 2026-12-13

### Fixed

- A room's saved volume is kept at launch. With "Volume follows phone" on, the app used to
  show the volume the idle receiver reported instead (a HomePod goes back to its own level
  after a stream), so the slider opened at, for example, 86 instead of the saved 100.

## [1.0.1] - 2026-12-09

### Changed

- Building from source now needs Rust 1.100 or newer (was 1.95). The GUI library, gpui-kit
  0.13, needs it.
- Nyx-Refrain 0.9.5: steadier capture on sound cards whose clock runs far off (up to
  1000 ppm), and the capture follows a new default output device that has another format.
- A build that is not a release shows the commit after its version, such as
  `1.0.1+3.g780ceb5`, in the settings window, the log and `--version`.

## [1.0.0] - 2026-11-13

First public release.

- Streams Windows system audio to AirPlay 2 receivers (AirPlay 2 realtime, NTP timing, PCM),
  built on the Nyx-Refrain crates.
- Several rooms at once, each with its own volume and latency profile (Low, Balanced, Stable).
- Main window with the room list, a level meter, lag and loss per room; settings window with
  theme, window material, font, text size, accent color, playback defaults, hidden rooms, start
  with Windows and the firewall rule.
- Command line: `devices`, `receivers`, `firewall`, `stream`.

The sections below list the changes since the 0.1.0-alpha preview builds.

### Added

- Each room that plays shows the level of its sound in its volume rail, like the Windows volume
  mixer. It is the real level of what is sent to that room, timed to when the room plays it.
  It costs almost no CPU: the meters are drawn on their own, without redrawing the window.
- A room that loses its connection while playing reconnects by itself: up to 3 attempts, after
  2, 4 and 8 s. The row shows "Reconnecting, attempt 1 of 3…"; after the last attempt it says
  what to check.

### Changed

- Zephon is no longer marked as alpha: the window title is now "Zephon".
- The lag line at the bottom of the window is gone: its dots looked draggable but weren't, and
  each room already shows its lag. When rooms on different profiles play out of step, the
  footer now says by how much and which profile lines them up.
- Each room picks its latency profile on a 3-stop slider under its volume, in place of the
  drop-down. Drag the thumb or click a profile's name.

### Fixed

- While a room played, the close, maximize and minimize buttons, dragging the window and a
  double click on the title often took several tries. They now work on the first click.
- Dragging the window no longer stutters once the rooms are listed: the window redraws itself
  about 2.5 times faster (about 2.7 ms with eight rooms, four of them playing, down from about
  7 ms).
- Text and controls now meet WCAG AA contrast in both themes, whatever is behind the window:
  dim text such as IP addresses and "Offline" was too faint, and so were secondary text in
  the dark theme, the outline of a switch that is off, the slider rails and the scrollbar
  thumbs, which are now about twice as strong. The acrylic tint is a little denser, so a white
  or black window behind it no longer washes text out.
- Play is disabled while no room is on; its tooltip says to turn one on. Switching off the
  last room while playing now stops playback instead of leaving Stop showing with nothing on.

- When no room is left playing because they all failed, playback stops, so the footer shows
  Play instead of Stop. The footer no longer says "Connecting…" when nothing is connecting.
- A slow answer from a receiver on weak Wi-Fi no longer drops the room: it now gets 10 s, not
  3 s. Stop no longer waits for an answer either.
- A room whose start took over about a second no longer plays with its clock correction stuck
  at the limit for many minutes.

## [0.1.0-alpha] - unreleased

Preview builds only. This version was never published as a release.

- Streams Windows system audio to AirPlay 2 receivers (AirPlay 2 realtime, NTP timing, PCM),
  built on the Nyx-Refrain crates.
- Several rooms at once, each with its own volume and latency profile (Low, Balanced, Stable).
- Main window with the room list, loss per room and the lag line; settings window with theme,
  window material, font, text size, accent color, playback defaults, hidden rooms, start with
  Windows and the firewall rule.
- Command line: `devices`, `receivers`, `firewall`, `stream`.
