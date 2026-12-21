<img src="assets/wineverk.svg" width="78" alt="WineVerk icon">

# WineVerk

**Run Windows applications on Linux with Wine or Proton.** Save the executable, prefix, runner, launch arguments and GameMode setting together in a profile. The next time you play a game or open an application, load its profile and select **Launch**.

[Download RPMs](#download-rpms) · [Nynorsk](README.nn.md) · [Build from source](#build-from-source) · [Linux Desktop Tools](https://linuxdesktoptools.rf.gd/)

![WineVerk launcher in Norwegian Nynorsk on KDE Plasma](docs/launcher.png)

## Download RPMs

**0.1.0-beta.3** is a test release. Choose your distribution and architecture in the [Open Build Service package listing](https://build.opensuse.org/package/show/home:bjarte_k/wineverk). The links below open the community repository for each distribution. Choose your architecture and look for the package beginning with `wineverk-`.

| Distribution | Packages |
| --- | --- |
| openSUSE | [Tumbleweed](https://download.opensuse.org/repositories/home:/bjarte_k/openSUSE_Tumbleweed/) · [Slowroll](https://download.opensuse.org/repositories/home:/bjarte_k/openSUSE_Slowroll/) |
| openSUSE Leap | [16.0](https://download.opensuse.org/repositories/home:/bjarte_k/16.0/) · [16.1](https://download.opensuse.org/repositories/home:/bjarte_k/16.1/) |
| Fedora | [44](https://download.opensuse.org/repositories/home:/bjarte_k/Fedora_44/) · [45](https://download.opensuse.org/repositories/home:/bjarte_k/Fedora_45/) |

Packages appear after a successful build and publication. If the RPM is missing, check [build status](https://build.opensuse.org/package/show/home:bjarte_k/wineverk) or build from source.

With the matching Linux Desktop Tools repository already enabled, use `sudo zypper install wineverk` on openSUSE or `sudo dnf install wineverk` on Fedora.

## First launch

1. Open **Prefixes** and create a new prefix with **System Wine**. A prefix is a folder containing the Windows files and settings for one or more applications.
2. In **Launcher**, select a trusted Windows executable. Use **Save as** to keep the profile, then select **Launch**.
3. For Proton, install `umu-run`, choose a Proton installation under **Runners** and enter a new, separate prefix path. Proton can modify an existing prefix. Keep your usual Wine and Steam prefixes separate.

## Manage your setup

- **Prefixes** finds Wine and Steam prefixes, including those referenced by saved profiles. Stop applications before backing up. Restore trusted archives into a new folder.
- **Runners** looks for Wine and Proton installations from Steam, Lutris, Heroic, Bottles and UMU. You can also add a runner manually.
- **Utilities** opens Wine configuration, Task Manager, Registry Editor, Control Panel, Uninstaller and optional Winetricks. Select a Wine runner to use these tools.
- **Settings** switches between English and Norwegian Nynorsk and offers four colour themes.

![WineVerk utilities in the Midnight Black theme](docs/utilities.png)

**Stop Wine** affects all applications sharing the selected Wine prefix. Save your work first. Server detection depends on access to Linux process information. Close Proton applications from within the application.

## Build from source

Install a current Rust toolchain (1.96 or newer), a C/C++ toolchain, pkg-config and development files for Fontconfig, xkbcommon and Wayland. WineVerk uses Rust and Slint. Runtime dependencies include Wine, KDialog, GNU tar and gzip. GameMode support requires `gamemoderun`.

```sh
git clone https://github.com/kvitskjegg/wineverk.git
cd wineverk
cargo test --locked
cargo build --release --locked
./target/release/wineverk
```

For the Fedora 44 Rust 1.94 toolchain, use a fresh checkout and copy `packaging/Cargo.fedora44.lock` to `Cargo.lock` before building. See [RPM packaging](packaging/README.md).

## Upgrading from Wine Tools

WineVerk reuses `~/.local/share/wine-tools` if it exists and `~/.local/share/wineverk` does not. If both exist, WineVerk uses the latter. Keep the old directory until you have verified your profiles and backups. WineQgui profiles can also be opened.

## Licence

[GPL-3.0-or-later](LICENSE). WineVerk brings together WineQgui and WineKill as part of [Linux Desktop Tools](https://linuxdesktoptools.rf.gd/).
