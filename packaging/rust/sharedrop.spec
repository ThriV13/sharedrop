# RPM spec packaging a PREBUILT release binary.
# Build via packaging/rust/build-rpm.sh (passes -D "ver <version>" -D "binary <path>").
# Must run on Fedora (glibc compatibility).
%global debug_package %{nil}

Name:           sharedrop
Version:        %{ver}
Release:        1%{?dist}
Summary:        Upload one file to Filen.io or Proton Drive and create a public link
License:        GPL-3.0-only
URL:            https://github.com/ThriV13/sharedrop
BuildArch:      %{_arch}
Requires:       qt6-qtbase, qt6-qtdeclarative, qt6-qtwayland, qqc2-desktop-style, kf6-purpose

%description
ShareDrop is a small KDE Plasma friendly desktop application. Pick or drop
one local file, review the detected type, provider, destination and sharing
consequences, confirm, and get a public link. Filen.io and Proton Drive are
supported through their command line clients.

%install
mkdir -p %{buildroot}/usr/bin
mkdir -p %{buildroot}/usr/share/applications
mkdir -p %{buildroot}%{_libdir}/qt6/plugins/kf6/purpose
mkdir -p %{buildroot}/usr/share/icons/hicolor/scalable/apps
mkdir -p %{buildroot}/usr/share/licenses/sharedrop
install -m 755 %{binary} %{buildroot}/usr/bin/sharedrop
install -m 644 %{_sourcedir}/sharedrop.desktop %{buildroot}/usr/share/applications/sharedrop.desktop
install -m 755 %{plugin} %{buildroot}%{_libdir}/qt6/plugins/kf6/purpose/sharedropplugin.so
install -m 644 %{_sourcedir}/sharedrop.svg %{buildroot}/usr/share/icons/hicolor/scalable/apps/sharedrop.svg
install -m 644 %{_sourcedir}/LICENSE %{buildroot}/usr/share/licenses/sharedrop/LICENSE

%files
/usr/bin/sharedrop
/usr/share/applications/sharedrop.desktop
%{_libdir}/qt6/plugins/kf6/purpose/sharedropplugin.so
/usr/share/icons/hicolor/scalable/apps/sharedrop.svg
/usr/share/licenses/sharedrop/LICENSE

%changelog
* Sun Dec 27 2026 ShareDrop contributors - %{ver}-1
- Rust GUI release
