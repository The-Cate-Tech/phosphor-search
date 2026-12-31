# SPDX-License-Identifier: GPL-3.0-or-later
# Copyright (C) 2026 Dennis Walter Godowsky
#
# RPM for RHEL 10 / Rocky 10 / AlmaLinux 10. Built offline from the vendored
# tarball, which carries this spec:
#   rpmbuild -ta phosphor-search-0.1.0-vendored.tar.gz
%global debug_package %{nil}
%global app_id io.github.the_cate_tech.PhosphorSearch
# The web engine, WebKitGTK, is not in BaseOS or AppStream on EL10. It comes from EPEL,
# so it can only be recommended (D23): the package installs without it, and the program
# says how to get it. Its libraries are therefore kept out of the automatic Requires.
# The engine is never carried in this package: its security updates must come from
# whoever ships it, with the system's updates.
%global __requires_exclude_from ^%{_libexecdir}/phosphor-search-window$

Name:           phosphor-search
Version:        0.1.0
Release:        1%{?dist}
Summary:        Browse the web and leave no trace
# The programs also contain Rust crates under these licences; see THIRD-PARTY.md.
License:        GPL-3.0-or-later AND MIT AND (MIT OR Apache-2.0) AND (Unlicense OR MIT) AND Unicode-3.0
URL:            https://github.com/The-Cate-Tech/phosphor-search
Source0:        %{url}/releases/download/v%{version}/%{name}-%{version}-vendored.tar.gz

BuildRequires:  rust >= 1.92
BuildRequires:  cargo
BuildRequires:  gcc
BuildRequires:  make
BuildRequires:  pkgconfig(gtk4) >= 4.14
BuildRequires:  pkgconfig(libadwaita-1) >= 1.5
BuildRequires:  pkgconfig(webkitgtk-6.0) >= 2.46
BuildRequires:  bubblewrap
BuildRequires:  desktop-file-utils
BuildRequires:  libappstream-glib

# The box.
Requires:       bubblewrap
# systemd-run, to keep the box out of swap.
Requires:       systemd
Requires:       hicolor-icon-theme
Requires:       gtk4 >= 4.14
Requires:       libadwaita >= 1.5
# GTK stops at start without it and doesn't ask for it.
Requires:       libglvnd-gles
# From EPEL on EL10. See above.
Recommends:     webkitgtk6.0 >= 2.46

%description
A web browser that forgets. It has no bookmarks, no history, no saved passwords
and no downloads, and it runs in a box in which it can't write to the disk: its
home folder, cache and temporary files are in memory, and are gone when it
closes. Kept out of swap where the system allows it. Phosphor Local AI can use
it as a last-resort web search after the user allows that. No telemetry.

Pages are shown with the WebKitGTK engine (package webkitgtk6.0), which on
RHEL and Rocky Linux 10 comes from EPEL.

%prep
%autosetup

%build
make CARGO_FLAGS="--frozen --offline"

%install
%make_install PREFIX=%{_prefix}

%check
cargo test --release --frozen --offline --workspace
%{buildroot}%{_bindir}/phosphor-search --selftest
desktop-file-validate %{buildroot}%{_datadir}/applications/%{app_id}.desktop
appstream-util validate-relax --nonet %{buildroot}%{_metainfodir}/%{app_id}.metainfo.xml

%files
%license LICENSE THIRD-PARTY.md TRADEMARKS.md
%doc docs/CONNECTOR.md README.md CHANGELOG.md DECISIONS.md PRIVACY.md SECURITY.md
%{_bindir}/phosphor-search
%{_libexecdir}/phosphor-search-window
%{_libexecdir}/phosphor-search-notice
%{_datadir}/applications/%{app_id}.desktop
%{_metainfodir}/%{app_id}.metainfo.xml
# Tells Phosphor Local AI that Search is here. The folders are shared by all Phosphor apps.
%dir %{_datadir}/phosphor
%dir %{_datadir}/phosphor/tools
%dir %{_datadir}/phosphor/guides
%{_datadir}/phosphor/tools/phosphor-search.json
%{_datadir}/phosphor/guides/phosphor-search.md
%{_mandir}/man1/phosphor-search.1*
%{_datadir}/icons/hicolor/*/apps/%{app_id}.*

%changelog
* Thu Dec 31 2026 Dennis Walter Godowsky - 0.1.0-1
- First release, a beta
