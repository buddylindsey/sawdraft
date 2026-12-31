# SawDraft Debian package

Install the downloaded package with APT so its dependencies are installed too:

```sh
sudo apt install ./sawdraft_0.1.0_amd64.deb
```

Use your actual downloaded filename. The package is built on Debian 12
(bookworm), for amd64/x86_64, and requires a compatible Linux desktop with
OpenGL and X11 or Wayland. Ubuntu 24.04 and newer Debian-based systems may also
work; they are not all manually tested. File dialogs use an XDG desktop portal
and its desktop backend. APT installs a recommended backend unless you disable
recommended packages; keep your existing GNOME/KDE/other portal backend.

Launch **SawDraft** from the application menu, or run `sawdraft` in a terminal.
The package registers SawDraft's `.cabinet` and legacy `.cabinet.json` project
extensions with the desktop; generic `.json` is not associated automatically.
Double-click a project, or choose **Open With → SawDraft** if your desktop has
another default. A direct open enters the editor, and **Project → Close project**
returns to Welcome. Accepted changes save automatically. The package preserves
your chosen default apps; use **Project → Save As…** to intentionally choose a
different destination.
Open the sample house with `sawdraft --demo`. Additional examples are installed
in `/usr/share/doc/sawdraft/examples/`; copy a project into your home directory
before editing it. Save your projects in your own folders, not under `/usr`.

```sh
sawdraft --project /usr/share/doc/sawdraft/examples/crown-styles.cabinet.json
sudo apt remove sawdraft
```

Removing the package does not remove projects saved in your home directory.
This download is an installer, not an APT repository or an automatic updater.
Install a newer downloaded `.deb` with APT to upgrade. Manual workflow builds
have `~build.COMMIT` versions that sort before the corresponding release.

Source and help: https://github.com/buddylindsey/sawdraft
User guide: https://github.com/buddylindsey/sawdraft/blob/master/docs/USER_GUIDE.md
Checksums are provided with release downloads. The program is MIT licensed;
`copyright`, `licenses/` and `BUILD-INFO.txt` are installed alongside this file.
