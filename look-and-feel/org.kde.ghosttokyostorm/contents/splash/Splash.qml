/*
 * Ghost KDE - Tokyo Night Storm Splash Screen
 * SPDX-License-Identifier: GPL-2.0-or-later
 */

import QtQuick 2.15
import QtQuick.Window 2.15

Rectangle {
    id: root
    color: "#24283b"

    property int stage

    onStageChanged: {
        if (stage == 2) {
            introAnimation.running = true;
        } else if (stage == 5) {
            introAnimation.target = busyIndicator;
            introAnimation.from = 1;
            introAnimation.to = 0;
            introAnimation.running = true;
        }
    }

    Item {
        id: content
        anchors.fill: parent
        opacity: 0

        TextMetrics {
            id: units
            text: "M"
            property int gridUnit: boundingRect.height
            property int largeSpacing: units.gridUnit
            property int smallSpacing: Math.max(2, gridUnit / 4)
        }

        // Logo
        Image {
            id: logo
            property real size: units.gridUnit * 12
            anchors.centerIn: parent
            anchors.verticalCenterOffset: -units.gridUnit * 4
            source: "images/ghost-logo.svg"
            sourceSize.width: size
            sourceSize.height: size
            fillMode: Image.PreserveAspectFit
        }

        // Fallback text if no logo image
        Text {
            id: logoText
            visible: logo.status !== Image.Ready
            anchors.centerIn: parent
            anchors.verticalCenterOffset: -units.gridUnit * 4
            text: "Ghost"
            color: "#7aa2f7"
            font.pointSize: 48
            font.weight: Font.Bold
        }

        // Progress indicator
        Row {
            id: busyIndicator
            anchors.horizontalCenter: parent.horizontalCenter
            anchors.top: logo.bottom
            anchors.topMargin: units.gridUnit * 4
            spacing: units.smallSpacing * 2

            Repeater {
                model: 5

                Rectangle {
                    id: dot
                    width: units.gridUnit
                    height: units.gridUnit
                    radius: width / 2
                    color: "#7aa2f7"
                    opacity: 0.3

                    SequentialAnimation on opacity {
                        id: animation
                        running: true
                        loops: Animation.Infinite

                        PauseAnimation { duration: index * 150 }
                        NumberAnimation { to: 1; duration: 300; easing.type: Easing.InOutQuad }
                        NumberAnimation { to: 0.3; duration: 300; easing.type: Easing.InOutQuad }
                        PauseAnimation { duration: (4 - index) * 150 }
                    }
                }
            }
        }

        // Subtitle
        Text {
            id: subtitle
            anchors.horizontalCenter: parent.horizontalCenter
            anchors.top: busyIndicator.bottom
            anchors.topMargin: units.gridUnit * 2
            text: "Loading..."
            color: "#c0caf5"
            opacity: 0.7
            font.pointSize: 12
        }
    }

    OpacityAnimator {
        id: introAnimation
        running: false
        target: content
        from: 0
        to: 1
        duration: 500
        easing.type: Easing.InOutQuad
    }
}
