#!/bin/bash
# Ghost-KDE Tiling Configuration
# Applies Krohnkite and KZones configs with Tokyo Night settings

CONFIG_DIR="${XDG_CONFIG_HOME:-$HOME/.config}"
SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"

echo "Applying Ghost-KDE tiling configuration..."

# Apply Krohnkite config
if [ -f "$SCRIPT_DIR/krohnkiterc" ]; then
    echo "  - Applying Krohnkite settings..."
    # Merge with existing krohnkiterc or create new
    if [ -f "$CONFIG_DIR/krohnkiterc" ]; then
        # Backup existing
        cp "$CONFIG_DIR/krohnkiterc" "$CONFIG_DIR/krohnkiterc.bak"
    fi
    cp "$SCRIPT_DIR/krohnkiterc" "$CONFIG_DIR/krohnkiterc"
fi

# Apply KZones config
if [ -f "$SCRIPT_DIR/kzonesrc" ]; then
    echo "  - Applying KZones settings..."
    if [ -f "$CONFIG_DIR/kzonesrc" ]; then
        cp "$CONFIG_DIR/kzonesrc" "$CONFIG_DIR/kzonesrc.bak"
    fi
    cp "$SCRIPT_DIR/kzonesrc" "$CONFIG_DIR/kzonesrc"
fi

# Enable Krohnkite in KWin
echo "  - Enabling Krohnkite..."
kwriteconfig6 --file kwinrc --group Plugins --key krohnkiteEnabled true 2>/dev/null || \
kwriteconfig5 --file kwinrc --group Plugins --key krohnkiteEnabled true 2>/dev/null

# Reload KWin
echo "  - Reloading KWin..."
qdbus org.kde.KWin /KWin reconfigure 2>/dev/null

echo ""
echo "Tiling configuration applied!"
echo ""
echo "Krohnkite shortcuts (default):"
echo "  Meta+J/K     - Focus down/up"
echo "  Meta+H/L     - Focus left/right"
echo "  Meta+Shift+J/K - Move window down/up"
echo "  Meta+Shift+H/L - Move window left/right"
echo "  Meta+I/D     - Increase/decrease master size"
echo "  Meta+F       - Toggle float"
echo "  Meta+Return  - Swap with master"
echo ""
echo "Configure via: System Settings > Window Management > KWin Scripts"
