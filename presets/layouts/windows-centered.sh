#!/bin/bash
# Ghost KDE - Windows-Centered Panel Layout
# Bottom panel with centered taskbar, start button on left, system tray on right

# Remove existing panels
qdbus org.kde.plasmashell /PlasmaShell org.kde.PlasmaShell.evaluateScript "
    var panels = panels();
    for (var i = 0; i < panels.length; i++) {
        panels[i].remove();
    }
"

# Create bottom panel
qdbus org.kde.plasmashell /PlasmaShell org.kde.PlasmaShell.evaluateScript "
    var panel = new Panel;
    panel.location = 'bottom';
    panel.height = 44;
    panel.alignment = 'center';

    // Left section - Start menu
    var kickoff = panel.addWidget('org.kde.plasma.kickoff');
    kickoff.currentConfigGroup = ['Shortcuts'];
    kickoff.writeConfig('global', 'Alt+F1');

    // Spacer before taskbar
    panel.addWidget('org.kde.plasma.marginsseparator');

    // Center - Task Manager (Icons Only)
    var taskman = panel.addWidget('org.kde.plasma.icontasks');
    taskman.currentConfigGroup = ['General'];
    taskman.writeConfig('launchers', [
        'applications:org.kde.dolphin.desktop',
        'applications:org.kde.konsole.desktop',
        'preferred://browser'
    ]);

    // Spacer after taskbar
    panel.addWidget('org.kde.plasma.marginsseparator');

    // Right section - System tray
    panel.addWidget('org.kde.plasma.systemtray');

    // Digital clock
    var clock = panel.addWidget('org.kde.plasma.digitalclock');
    clock.currentConfigGroup = ['Appearance'];
    clock.writeConfig('showDate', true);
    clock.writeConfig('dateFormat', 'shortDate');

    // Show desktop button
    panel.addWidget('org.kde.plasma.showdesktop');
"

echo "Windows-centered layout applied!"
echo "You may need to log out and back in for all changes to take effect."
