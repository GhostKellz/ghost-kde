#!/bin/bash
# Ghost KDE - GNOME/macOS Panel Layout
# Top bar with app menu, bottom dock (requires Latte Dock or Plasma dock)

# Remove existing panels
qdbus org.kde.plasmashell /PlasmaShell org.kde.PlasmaShell.evaluateScript "
    var panels = panels();
    for (var i = 0; i < panels.length; i++) {
        panels[i].remove();
    }
"

# Create top panel
qdbus org.kde.plasmashell /PlasmaShell org.kde.PlasmaShell.evaluateScript "
    var panel = new Panel;
    panel.location = 'top';
    panel.height = 32;
    panel.alignment = 'fill';

    // Left - Application Menu
    var appmenu = panel.addWidget('org.kde.plasma.appmenu');

    // Left - Global Menu
    panel.addWidget('org.kde.plasma.marginsseparator');

    // Center spacer
    panel.addWidget('org.kde.plasma.panelspacer');

    // Center - Window Title (optional)
    // panel.addWidget('org.kde.windowtitle');

    // Right spacer
    panel.addWidget('org.kde.plasma.panelspacer');

    // Right - System tray
    panel.addWidget('org.kde.plasma.systemtray');

    // Digital clock
    var clock = panel.addWidget('org.kde.plasma.digitalclock');
    clock.currentConfigGroup = ['Appearance'];
    clock.writeConfig('showDate', true);
    clock.writeConfig('dateFormat', 'shortDate');
"

# Create bottom dock panel
qdbus org.kde.plasmashell /PlasmaShell org.kde.PlasmaShell.evaluateScript "
    var dock = new Panel;
    dock.location = 'bottom';
    dock.height = 56;
    dock.alignment = 'center';
    dock.panelVisibility = 'dodgewindows';
    dock.floating = true;

    // Icon-only Task Manager as dock
    var taskman = dock.addWidget('org.kde.plasma.icontasks');
    taskman.currentConfigGroup = ['General'];
    taskman.writeConfig('launchers', [
        'applications:org.kde.dolphin.desktop',
        'applications:org.kde.konsole.desktop',
        'applications:org.kde.kate.desktop',
        'preferred://browser',
        'applications:systemsettings.desktop'
    ]);
    taskman.writeConfig('iconSpacing', 1);
"

echo "GNOME/macOS layout applied!"
echo "For a better dock experience, consider installing Latte Dock:"
echo "  yay -S latte-dock"
echo ""
echo "You may need to log out and back in for all changes to take effect."
