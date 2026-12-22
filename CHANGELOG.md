# Changelog

All notable changes to K86 Studio. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and versions follow [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [1.2.3] - 2026-12-22

### Fixed
- The window stayed blank until the app was ended in Task Manager if WebView2 (the Windows component that draws it) was closed while the app was running. The app now restarts by itself, staying in the tray if its window was hidden, and reloads the page if only the page crashed.

## [1.2.2] - 2026-12-15

### Fixed
- Start with Windows: turning K86 off in Settings › Apps › Startup (or Task Manager) now shows as off in the app, and turning it back on in the app clears that, so Windows starts it again at sign-in. The app read that flag from the wrong registry key.

## [1.2.1] - 2026-12-15

### Fixed
- Knob set to Scroll: the knob drawing now turns with the physical knob, also with the window out of focus. The keyboard scrolls on its own, so the app didn't see those turns before.

## [1.2.0] - 2026-12-15

### Added
- Knob: drag around the knob drawing to turn it (one notch per 15°, clockwise turns up), like the mouse wheel. Clicking it without turning does the Press action when the app can do it itself (the mutes, the microphone and Switch output).

### Changed
- Knob, linked outputs: when none of the linked outputs is connected (for example, the headphones were unplugged), turning and pressing control the Windows output instead of doing nothing. The linked outputs stay saved and work again when one comes back. The Knob screen shows which output it controls and lists the disconnected ones apart, under "Not connected"; an output that was linked once stays there even after unlinking it, so it can be linked again.
- One segmented control across the app (Knob step, Lighting style and direction, Screen fit, side strip sync, profile picker), and Lighting's Keys / Side strip switch is now a pair of text tabs.
- The settings and window buttons use the same icon style as the rest of the app.
- Gray text darkens when the background opacity is low, so it stays readable over dark windows behind the app.
- Page content fades out as it scrolls under the window buttons, and the scrollbar starts below them.

### Fixed
- Pages showed a scrollbar with nothing below: a closed dropdown list still counted toward the page's height, and the keyboard drawing behind Knob and Screen could keep a taller height than the page.
- A dropdown list that fit neither below nor above its button ran past the page; the page now scrolls just enough to show it all.
- The battery stayed on "reading" on 2.4G when the keyboard answered 0; after 5 tries it shows "Battery: unknown". The 2.4G icon's top arc is no longer cut off.
- A dark edge showed around the Knob page's scale when arriving from another section.

## [1.1.1] - 2026-12-11

### Fixed
- The keyboard's screen flashed black during every section change: the flying copy of the drawing started with an empty screen until the next repaint.

## [1.1.0] - 2026-12-11

### Changed
- The keyboard drawing on every section (Home, Lighting and the section-change animation) now shows what is on the keyboard's screen: the GIF plays with the range, framing and speed it was sent with, a still image shows the image, and slots sent outside the app show "?". Before, it always showed a placeholder animation.

## [1.0.1] - 2026-12-10

### Changed
- The repository is now `P0sseid0n/k86-studio` (it was `k86-keyboard`). The update notice checks the new name and still opens release pages under the old one, so 1.0.0 links keep working.
- Dependency updates: serde_json 1.0.157, windows-sys 0.101, svelte 5.60.2, Inter 5.3.1. Smaller icons and images (lossless).

## [1.0.0] - 2026-12-10

First public release.

### Added
- **Home**: live drawing of the keyboard (lights, screen, knob, pressed keys), profiles 1–4, Win key lock, WASD as arrows, all lights off, and a key lock that blocks every key on the PC until unlocked with the mouse.
- **Lighting**: the 24 main light effects and 6 side strip modes with color, speed, brightness and direction; music mode with the PC's real sound; three per-key color drawings and a per-key animation (up to 16 frames) with a paint editor; side strip sync with the keys.
- **Screen**: gallery for GIFs and images, framing, zoom, frame range and speed; sends to the GIF slot or 5 still image slots about 14× faster than the official app; wipe and resend.
- **Knob**: per-profile turn and press actions, both the keyboard's own (volume, mute, media, scroll, zoom, light effect) and app actions (per-app volume, linked outputs, microphone mute, output switching).
- **Backup**: full backup and partial restore, automatic backup before each restore, export and import, factory reset detection.
- Cable, 2.4G receiver and Bluetooth support, with battery level and firmware version.
- Tray icon with a quick panel, close to tray, start with Windows, single instance.
- Update notice: checks the latest GitHub release once per launch (can be turned off).
- Per-user NSIS installer that downloads WebView2 when needed.

[Unreleased]: https://github.com/P0sseid0n/k86-studio/compare/v1.2.3...HEAD
[1.2.3]: https://github.com/P0sseid0n/k86-studio/compare/v1.2.2...v1.2.3
[1.2.2]: https://github.com/P0sseid0n/k86-studio/compare/v1.2.1...v1.2.2
[1.2.1]: https://github.com/P0sseid0n/k86-studio/compare/v1.2.0...v1.2.1
[1.2.0]: https://github.com/P0sseid0n/k86-studio/compare/v1.1.1...v1.2.0
[1.1.1]: https://github.com/P0sseid0n/k86-studio/compare/v1.1.0...v1.1.1
[1.1.0]: https://github.com/P0sseid0n/k86-studio/compare/v1.0.1...v1.1.0
[1.0.1]: https://github.com/P0sseid0n/k86-studio/compare/v1.0.0...v1.0.1
[1.0.0]: https://github.com/P0sseid0n/k86-studio/releases/tag/v1.0.0
