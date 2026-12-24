POTAHTIFY - OFFLINE EDITION
Potahtify v0.6.1 - Windows x64 test build

1. Extract the downloaded Windows artifact ZIP.
2. Open Potahtify.exe from the extracted folder.
3. Import your own local MP3, WAV, OGG or FLAC files, or select a folder.
4. To use Discord Rich Presence, run the Discord desktop app.

This is an unsigned beta. Verify the EXE came from your trusted developer.
SHA256SUMS.txt records the SHA-256 checksum from the build. In PowerShell:
  Get-FileHash .\Potahtify.exe -Algorithm SHA256
Compare the result against the trusted build's checksum. If Windows blocks
the executable or reports a missing DLL, contact the developer; do not
disable antivirus or other security protections.

Your library, song information and favourites are normally stored at
%LOCALAPPDATA%\potahtify independently of the executable. Imported music
is referenced in place rather than copied. Keep your source music files.

Playback is local and does not require an account, API key or internet.
Discord Rich Presence optionally exposes the current track title and artist
to Discord while the Discord desktop client is running.
For private playback, disable activity sharing in Discord.

This is the initial Windows test version. Auto-update is not yet implemented.
Close the app before manually replacing its executable with a newer verified
build. Keep a backup of the previous executable and data directory.

User interface built with Slint. See About in the app.
https://slint.dev/
