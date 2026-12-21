Name:           wineverk
Version:        0.1.0~beta.3
Release:        0
Summary:        Manage Wine prefixes and launch Windows applications
License:        GPL-3.0-or-later
Source0:        wineverk-0.1.0-beta.3.tar.gz
Source1:        vendor.tar.gz
Source2:        wineverk-rust194.tar.gz
BuildRequires:  desktop-file-utils
BuildRequires:  hicolor-icon-theme
BuildRequires:  cargo
BuildRequires:  rust
BuildRequires:  gcc-c++
BuildRequires:  pkgconfig(fontconfig)
BuildRequires:  pkgconfig(xkbcommon)
BuildRequires:  pkgconfig(wayland-client)
Requires:       wine
Requires:       hicolor-icon-theme
Requires:       kdialog
Requires:       tar
Requires:       gzip
Recommends:     winetricks

%description
WineVerk manages Wine prefixes, runners and application profiles.
Proton support requires umu-run.

%prep
%if 0%{?fedora} == 44
%setup -q -n wineverk -a 1 -a 2
%else
%setup -q -n wineverk -a 1
%endif

%build
cargo build --release --frozen -j 2

%check
desktop-file-validate assets/wineverk.desktop
cargo test --release --frozen -j 2

%install
install -Dm755 target/release/wineverk %{buildroot}%{_bindir}/wineverk
install -Dm644 assets/wineverk.desktop %{buildroot}%{_datadir}/applications/wineverk.desktop
install -Dm644 assets/wineverk.svg %{buildroot}%{_datadir}/icons/hicolor/scalable/apps/wineverk.svg

%files
%license LICENSE
%doc README.md
%{_bindir}/wineverk
%{_datadir}/applications/wineverk.desktop
%{_datadir}/icons/hicolor/scalable/apps/wineverk.svg

%changelog
