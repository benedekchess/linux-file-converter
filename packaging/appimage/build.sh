#!/bin/bash
# AppImage build script for linux-file-converter
# Requires: linuxdeploy, linuxdeploy-plugin-gtk, appimagetool

set -e

APP_NAME="linux-file-converter"
VERSION="0.1.0"
ARCH=$(uname -m)

# Build the project
echo "Building project..."
cargo build --release --features gui

# Create AppDir structure
APPDIR="AppDir"
rm -rf "$APPDIR"
mkdir -p "$APPDIR/usr/bin"
mkdir -p "$APPDIR/usr/share/applications"
mkdir -p "$APPDIR/usr/share/icons/hicolor/scalable/apps"
mkdir -p "$APPDIR/usr/share/metainfo"

# Copy binaries
cp "target/release/fc" "$APPDIR/usr/bin/"
cp "target/release/fc-gui" "$APPDIR/usr/bin/"

# Create desktop file
cat > "$APPDIR/usr/share/applications/org.linux_file_converter.FC.desktop" << 'EOF'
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

# Create metainfo file
cat > "$APPDIR/usr/share/metainfo/org.linux_file_converter.FC.metainfo.xml" << 'EOF'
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
  <provides>
    <binary>fc</binary>
    <binary>fc-gui</binary>
  </provides>
</component>
EOF

# Create AppRun
cat > "$APPDIR/AppRun" << 'EOF'
#!/bin/bash
SELF_DIR="$(dirname "$(readlink -f "$0")")"
export LD_LIBRARY_PATH="$SELF_DIR/usr/lib:$LD_LIBRARY_PATH"
export GTK_PATH="$SELF_DIR/usr/lib/gtk-4.0"
export GIO_MODULES="$SELF_DIR/usr/lib/gio/modules"
export XDG_DATA_DIRS="$SELF_DIR/usr/share:$XDG_DATA_DIRS"

exec "$SELF_DIR/usr/bin/fc-gui" "$@"
EOF
chmod +x "$APPDIR/AppRun"

# Copy icon (placeholder - you should add a real icon)
# cp data/icon.svg "$APPDIR/usr/share/icons/hicolor/scalable/apps/linux-file-converter.svg"

# Download linuxdeploy and plugins if not present
LINUXDEPLOY="linuxdeploy-${ARCH}.AppImage"
LINUXDEPLOY_PLUGIN_GTK="linuxdeploy-plugin-gtk-${ARCH}.AppImage"
APPIMAGETOOL="appimagetool-${ARCH}.AppImage"

for tool in "$LINUXDEPLOY" "$LINUXDEPLOY_PLUGIN_GTK" "$APPIMAGETOOL"; do
    if [ ! -f "$tool" ]; then
        echo "Downloading $tool..."
        wget -q "https://github.com/linuxdeploy/linuxdeploy/releases/download/continuous/$tool" || {
            echo "Failed to download $tool"
            exit 1
        }
        chmod +x "$tool"
    fi
done

# Run linuxdeploy
echo "Running linuxdeploy..."
./"$LINUXDEPLOY" --appdir "$APPDIR" --plugin gtk --output appimage

echo "AppImage created successfully!"
ls -la *.AppImage