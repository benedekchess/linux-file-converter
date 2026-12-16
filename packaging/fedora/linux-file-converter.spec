Name:           linux-file-converter
Version:        0.1.0
Release:        1%{?dist}
Summary:        Convert images, markdown, and text encodings

License:        MIT
URL:            https://github.com/benedekchess/linux-file-converter
Source0:        %{name}-%{version}.tar.gz

BuildRequires:  gcc
BuildRequires:  cargo
BuildRequires:  rust >= 1.70
BuildRequires:  gtk4-devel >= 4.10
BuildRequires:  libadwaita-devel >= 1.4
BuildRequires:  graphene-devel
BuildRequires:  desktop-file-utils

Requires:       gtk4 >= 4.10
Requires:       libadwaita >= 1.4
Requires:       graphene >= 1.10
Requires:       hicolor-icon-theme

%description
Linux File Converter is a versatile tool for converting between various file formats.
It supports images (PNG, JPEG, WEBP, GIF, BMP, TIFF, etc.), Markdown (to HTML/PDF),
and text encodings (UTF-8, ASCII, Latin-1, UTF-16, etc.).

Both a command-line interface (fc) and a graphical interface (fc-gui) are provided.

%prep
%autosetup -p1

%build
export CARGO_HOME=%{_builddir}/%{name}-%{version}/cargo-home
cargo build --release --features gui

%install
mkdir -p %{buildroot}%{_bindir}
install -m 755 target/release/fc %{buildroot}%{_bindir}/fc
install -m 755 target/release/fc-gui %{buildroot}%{_bindir}/fc-gui

mkdir -p %{buildroot}%{_datadir}/applications
cat > %{buildroot}%{_datadir}/applications/org.linux_file_converter.FC.desktop << 'EOF'
[Desktop Entry]
Name=Linux File Converter
Comment=Convert images, markdown, and text encodings
Exec=fc-gui
Icon=linux-file-converter
Terminal=false
Type=Application
Categories=Utility;Graphics;Office;
StartupNotify=true
Keywords=convert;image;markdown;encoding;
EOF

mkdir -p %{buildroot}%{_datadir}/icons/hicolor/scalable/apps
install -m 644 data/icon.svg %{buildroot}%{_datadir}/icons/hicolor/scalable/apps/linux-file-converter.svg

mkdir -p %{buildroot}%{_datadir}/metainfo
cat > %{buildroot}%{_datadir}/metainfo/org.linux_file_converter.FC.metainfo.xml << 'EOF'
<?xml version="1.0" encoding="UTF-8"?>
<component type="desktop-application">
  <id>org.linux_file_converter.FC</id>
  <name>Linux File Converter</name>
  <summary>Convert images, markdown, and text encodings</summary>
  <description>
    <p>Linux File Converter is a versatile tool for converting between various file formats.</p>
    <p>Supported formats:</p>
    <ul>
      <li>Images: PNG, JPEG, WEBP, GIF, BMP, TIFF, ICO, TGA, PNM, QOI</li>
      <li>Markdown: to HTML or PDF</li>
      <li>Text encodings: UTF-8, ASCII, Latin-1, UTF-16, Windows-1252, and more</li>
    </ul>
  </description>
  <project_license>MIT</project_license>
  <url type="homepage">https://github.com/benedekchess/linux-file-converter</url>
  <url type="bugtracker">https://github.com/benedekchess/linux-file-converter/issues</url>
  <screenshots>
    <screenshot type="default">
      <image>https://github.com/benedekchess/linux-file-converter/raw/main/screenshot.png</image>
    </screenshot>
  </screenshots>
  <provides>
    <binary>fc</binary>
    <binary>fc-gui</binary>
  </provides>
</component>
EOF

%check
cargo test --features gui

%files
%license LICENSE
%doc README.md
%{_bindir}/fc
%{_bindir}/fc-gui
%{_datadir}/applications/org.linux_file_converter.FC.desktop
%{_datadir}/icons/hicolor/scalable/apps/linux-file-converter.svg
%{_datadir}/metainfo/org.linux_file_converter.FC.metainfo.xml

%changelog
* Mon Dec 16 2024 Benedek <benedek@example.com> - 0.1.0-1
- Initial release