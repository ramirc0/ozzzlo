# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Clock tab in the terminal interface that shows the time in large digits with the date and the next alarm. `[` and `]` shrink and grow the digits, and `f` shows the clock alone on the whole terminal.

## [0.3.0] - 2026-12-01

### Added

- `s` snoozes a ringing alarm in the terminal interface for 9 minutes. The alarm popup turns yellow and stays until `S` cancels the snooze or the alarm is stopped.

### Changed

- `S` stops a ringing alarm in the terminal interface. `s` stopped it before.

## [0.2.0] - 2026-11-27

### Added

- `sleep-data` command that downloads the sleep and sensor logs from the case and buds without erasing them, and splits them into CSV records. `--offline` rebuilds the CSV from saved logs.
- `sound check` command that prints the checksum each bud computes over a stored masking or alarm sound.
- `sound add`, `sound replace` and `sound remove` commands that store a sound on the buds from LC3 files, overwrite one in place, and delete one.
- Log tab in the terminal interface that shows the log since startup and follows new lines, with line and page scrolling.
- Alarm sounds in the Sounds tab, under the soundscapes. Enter plays the selected one in the buds as a preview and `s` stops it.
- A red popup in the terminal interface while an alarm rings. `s` stops the alarm.
- `--name` on `sound add` and `sound replace`, and a `sound name` command. The buds store no names, so ozzzlo keeps them in `~/.config/ozzzlo/sound-names` and shows them wherever it names a sound.
- Digits type an exact hour, minute or volume in the alarm dialog.
- `A` key in the terminal interface that connects the computer to the buds for audio, which keeps the control link up.
- Pairing guide in `docs/pairing.md`.

### Fixed

- The marker beside the selected soundscape now shows playing, paused or stopped, as the header does. It was a play symbol in every state.
- Soundscapes and alarm sounds from the full catalog now show their names. Newer ones such as Avenel and Aurora appeared as `M66` and `A11`.
- `pair` no longer tells the user to hold the case button when the case is already in pairing mode or has not been reached yet. It reports each situation as it finds it.
- `pair` no longer fails with "Not connected" when the link drops as the case enters pairing mode. It keeps retrying for two minutes.
- A command no longer waits 20 seconds when the phone app holds the case. It gives up after 8 seconds, says the phone app may be connected, and cancels the pending connection.
- Connecting no longer hangs for two minutes when BlueZ reports the LE link up but has lost the case's services.
- The terminal interface no longer reconnects two seconds after the case announces it is going idle, which kept waking the case in a loop. It waits 30 seconds.
- The terminal interface no longer shows "reason 172" when the case goes idle. It read the disconnect reason from the wrong byte.
- The terminal interface no longer asks for the battery level each time the case reports its charging state, which was every 30 seconds.

## [0.1.0] - 2026-11-27

### Added

- Control of Ozlo Sleepbuds 2 through the charging case over Bluetooth LE.
- `status`, `battery` and `sounds` commands that read the case's state.
- `play`, `pause`, `stop` and `volume` commands for the sounds stored on the buds.
- `timer`, `auto-start` and `bluetooth` commands for the case's settings.
- `alarm` command that lists, adds, edits, toggles and deletes alarms, and sets the case clock before each change.
- `pair` command that bonds the computer with a case in pairing mode.
- Terminal interface with Sounds, Alarms, Settings and Device tabs, live updates and automatic reconnection.
- `dump` and `raw` commands for inspecting the protocol.
- Log file with every frame exchanged, and backtraces on crashes.
- Refusal to send firmware-update, factory-reset and manufacturing commands.

[Unreleased]: https://github.com/ramirc0/ozzzlo/compare/v0.3.0...HEAD
[0.3.0]: https://github.com/ramirc0/ozzzlo/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/ramirc0/ozzzlo/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/ramirc0/ozzzlo/releases/tag/v0.1.0
