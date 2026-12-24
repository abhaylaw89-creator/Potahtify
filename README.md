# Potahtify — Offline Edition

A lightweight native Rust local-music player with the Lavender Aurora theme.
This clean cross-platform source snapshot is based on the working Linux v0.6.1.
Windows x64 support is prepared, but the first Windows compile and run test
are still pending.

## First Windows build (GitHub Actions)

1. Create an empty private GitHub repository.
2. Commit this directory's contents, including the hidden `.github` folder.
   Do not add your previous online player, keys, build cache or music.
3. Push the commit to the repository's default branch.
4. In GitHub, open Actions → Windows build → Run workflow.
5. Once the build succeeds, download the `Potahtify-windows-x64` artifact
   from the workflow run. Extract it and share the executable, checksum,
   and README with your Windows x64 tester.
6. Download the separate `cargo-lockfile` artifact and commit its Cargo.lock
   for more reproducible future builds.

The workflow is manually triggered to avoid unnecessary CI usage.
GitHub Actions usage may be subject to your account's included minutes
and storage limits. Keep payment limits configured appropriately.

## Local developer build

With Rust/Cargo and platform-specific native dependencies installed:

    cargo build --release --bin potahtify

The existing Kubuntu project is not replaced by this snapshot.
For Windows, the workflow targets x86_64-pc-windows-msvc and embeds the
Potahtify icon into the executable.

## User data

Linux: `$XDG_DATA_HOME/potahtify` (or `~/.local/share/potahtify`).
Windows: `%LOCALAPPDATA%\potahtify` (with user-profile fallbacks).

Library paths, favourites and song-info overrides are stored here.
Imported local audio stays in its original location. Song-info edits
do not modify the audio file.

## Windows acceptance checklist

- Launch with sound device available.
- Import local audio and a folder; verify all supported formats available.
- Search, playback, play/pause, seek, next/previous, volume.
- Check artwork, edit/reset song info, favourites, shuffle and repeat.
- Restart and verify library/favourites/song-info persistence.
- Check Discord Rich Presence with desktop Discord running, then with
  it closed; confirm playback remains available without Discord.
- Check About badge, executable/window icon, Task Manager memory, CPU,
  and startup time. Windows and Linux memory usage may differ.
- Check missing or moved tracks, non-ASCII filenames and long paths.

## Future releases

Use this repository as the common source for Linux and Windows once the
Windows test passes. Keep the working Kubuntu binary and backups untouched
until then. A future update feature should check the release version and
download a cryptographically verified platform-specific package, with user
approval and rollback. The private repository is for development/testing;
a public release channel or authenticated update service must be chosen
before shipping an updater to other users. No updater is included now.

## Third-party attribution

The user interface uses Slint under its applicable license terms.
The in-app About popup includes Slint's AboutSlint widget.
See https://slint.dev/legal/royalty-free/2.0/ and
https://github.com/slint-ui/slint/blob/master/LICENSE.md.
Other Rust dependencies retain their own licenses. Review all resolved
dependency licenses and supply any required notices before wider distribution.
No license for the Potahtify project itself is chosen by this package.
Do not include copyrighted music files in the repository or distribution.
