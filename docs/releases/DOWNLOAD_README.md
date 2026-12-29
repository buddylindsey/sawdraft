# SawDraft

Design your space. Build it yourself.

## Start the app

Extract the whole archive before launching. On Windows, open `sawdraft.exe`.
Read `WINDOWS_NOTICE.md` first: Windows downloads are automated, experimental
builds without manual Windows testing.

On Linux, run `./sawdraft` from this folder. Linux builds target x86_64 on
Ubuntu 24.04 and need a compatible desktop with OpenGL and X11 or Wayland.
The archive does not bundle Linux system libraries and is not an AppImage.
Other distributions may need equivalent desktop/runtime packages; see the
online contributor guide for the dependency families.

Use `./sawdraft --demo` on Linux or `sawdraft.exe --demo` from a Windows terminal
to open the sample house. Feature examples are in `examples/`; for instance,
`./sawdraft --project examples/crown-styles.cabinet.json` on Linux.
Projects save as `.cabinet` files; existing `.cabinet.json` projects still open.
On Windows, choose **Open with → Choose another app** for a `.cabinet` file,
select the extracted `sawdraft.exe`, and choose it as the default if desired.
Keep the executable in that location. The portable ZIP does not register itself.
 Example measurements and prices are
illustrative; replace them with your actual measurements and quotes.

## Documentation and help

- User guide: https://github.com/buddylindsey/sawdraft/blob/master/docs/USER_GUIDE.md
- Dependencies: https://github.com/buddylindsey/sawdraft/blob/master/CONTRIBUTING.md
- Report problems: https://github.com/buddylindsey/sawdraft/issues
- Source and releases: https://github.com/buddylindsey/sawdraft

The executable embeds the artwork and fonts. SawDraft is MIT licensed; see
`LICENSE`. Bundled fonts retain the license in `licenses/LiberationSans-LICENSE.txt`.
`BUILD-INFO.txt` records the source commit and build label. Release downloads
include SHA-256 checksums; matching a checksum confirms file integrity, not
Windows compatibility or construction readiness.
