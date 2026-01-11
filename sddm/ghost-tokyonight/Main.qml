import QtQuick 2.15
import QtQuick.Layouts 1.15
import QtQuick.Controls 2.15
import QtGraphicalEffects 1.15
import SddmComponents 2.0

Rectangle {
    id: root
    width: 1920
    height: 1080

    property color backgroundColor: "#1a1b26"
    property color foregroundColor: "#c0caf5"
    property color accentColor: "#7aa2f7"
    property color dimColor: "#565f89"
    property color inputBg: "#16161e"
    property color inputBorder: "#292e42"
    property color errorColor: "#f7768e"
    property color successColor: "#9ece6a"

    color: backgroundColor

    // Wallpaper background
    Image {
        id: wallpaper
        anchors.fill: parent
        source: "backgrounds/default.jpg"
        fillMode: Image.PreserveAspectCrop
        smooth: true
        mipmap: true
    }

    // Blur effect over wallpaper
    FastBlur {
        anchors.fill: wallpaper
        source: wallpaper
        radius: 32
    }

    // Dark overlay for contrast
    Rectangle {
        anchors.fill: parent
        color: backgroundColor
        opacity: 0.65
    }

    // Ghost logo
    Image {
        id: logo
        anchors.top: parent.top
        anchors.topMargin: 40
        anchors.horizontalCenter: parent.horizontalCenter
        source: "ghost-logo.png"
        width: 80
        height: 80
        fillMode: Image.PreserveAspectFit
        smooth: true
        mipmap: true
        opacity: 0.9
    }

    // Clock
    Column {
        anchors.top: logo.bottom
        anchors.topMargin: 20
        anchors.horizontalCenter: parent.horizontalCenter
        spacing: 8

        Text {
            id: timeText
            anchors.horizontalCenter: parent.horizontalCenter
            font.pixelSize: 72
            font.weight: Font.Light
            color: foregroundColor
            text: Qt.formatTime(new Date(), "hh:mm")

            layer.enabled: true
            layer.effect: DropShadow {
                verticalOffset: 2
                color: "#80000000"
                radius: 8
                samples: 17
            }
        }

        Text {
            id: dateText
            anchors.horizontalCenter: parent.horizontalCenter
            font.pixelSize: 18
            color: dimColor
            text: Qt.formatDate(new Date(), "dddd, MMMM d")
        }
    }

    Timer {
        interval: 1000
        running: true
        repeat: true
        onTriggered: {
            timeText.text = Qt.formatTime(new Date(), "hh:mm")
            dateText.text = Qt.formatDate(new Date(), "dddd, MMMM d")
        }
    }

    // Login container
    Rectangle {
        id: loginContainer
        anchors.centerIn: parent
        width: 380
        height: 360
        color: Qt.rgba(22/255, 22/255, 30/255, 0.85)
        radius: 16
        border.color: inputBorder
        border.width: 1

        layer.enabled: true
        layer.effect: DropShadow {
            verticalOffset: 4
            horizontalOffset: 0
            color: "#60000000"
            radius: 16
            samples: 33
        }

        Column {
            anchors.centerIn: parent
            spacing: 24

            // User avatar with ghost
            Rectangle {
                anchors.horizontalCenter: parent.horizontalCenter
                width: 80
                height: 80
                radius: 40
                color: Qt.rgba(41/255, 46/255, 66/255, 0.8)
                border.color: accentColor
                border.width: 2

                Image {
                    anchors.centerIn: parent
                    source: "ghost-logo.png"
                    width: 48
                    height: 48
                    fillMode: Image.PreserveAspectFit
                    smooth: true
                    mipmap: true
                }
            }

            // Username field
            Rectangle {
                width: 300
                height: 48
                radius: 8
                color: inputBg
                border.color: userField.activeFocus ? accentColor : inputBorder
                border.width: userField.activeFocus ? 2 : 1

                TextInput {
                    id: userField
                    anchors.fill: parent
                    anchors.margins: 12
                    verticalAlignment: TextInput.AlignVCenter
                    color: foregroundColor
                    font.pixelSize: 14
                    selectByMouse: true
                    text: userModel.lastUser

                    Text {
                        anchors.fill: parent
                        anchors.leftMargin: 0
                        verticalAlignment: Text.AlignVCenter
                        text: "Username"
                        color: dimColor
                        font.pixelSize: 14
                        visible: !parent.text && !parent.activeFocus
                    }
                }
            }

            // Password field
            Rectangle {
                width: 300
                height: 48
                radius: 8
                color: inputBg
                border.color: passwordField.activeFocus ? accentColor : inputBorder
                border.width: passwordField.activeFocus ? 2 : 1

                TextInput {
                    id: passwordField
                    anchors.fill: parent
                    anchors.margins: 12
                    verticalAlignment: TextInput.AlignVCenter
                    color: foregroundColor
                    font.pixelSize: 14
                    echoMode: TextInput.Password
                    selectByMouse: true
                    onAccepted: sddm.login(userField.text, passwordField.text, sessionModel.lastIndex)

                    Text {
                        anchors.fill: parent
                        anchors.leftMargin: 0
                        verticalAlignment: Text.AlignVCenter
                        text: "Password"
                        color: dimColor
                        font.pixelSize: 14
                        visible: !parent.text && !parent.activeFocus
                    }
                }
            }

            // Login button
            Rectangle {
                width: 300
                height: 48
                radius: 8
                color: loginButton.pressed ? Qt.darker(accentColor, 1.2) :
                       loginButton.hovered ? Qt.lighter(accentColor, 1.1) : accentColor

                MouseArea {
                    id: loginButton
                    anchors.fill: parent
                    hoverEnabled: true
                    cursorShape: Qt.PointingHandCursor
                    onClicked: sddm.login(userField.text, passwordField.text, sessionModel.lastIndex)
                }

                Text {
                    anchors.centerIn: parent
                    text: "Login"
                    color: backgroundColor
                    font.pixelSize: 14
                    font.weight: Font.Medium
                }
            }

            // Error message
            Text {
                id: errorMessage
                anchors.horizontalCenter: parent.horizontalCenter
                color: errorColor
                font.pixelSize: 12
                text: ""
                visible: text !== ""
            }
        }
    }

    // Session selector
    Row {
        anchors.bottom: parent.bottom
        anchors.bottomMargin: 30
        anchors.left: parent.left
        anchors.leftMargin: 30
        spacing: 16

        ComboBox {
            id: sessionBox
            width: 200
            height: 36
            model: sessionModel
            currentIndex: sessionModel.lastIndex
            textRole: "name"

            background: Rectangle {
                color: Qt.rgba(22/255, 22/255, 30/255, 0.85)
                radius: 6
                border.color: sessionBox.pressed ? accentColor : inputBorder
            }

            contentItem: Text {
                leftPadding: 12
                text: sessionBox.displayText
                color: foregroundColor
                font.pixelSize: 12
                verticalAlignment: Text.AlignVCenter
            }
        }
    }

    // Power buttons
    Row {
        anchors.bottom: parent.bottom
        anchors.bottomMargin: 30
        anchors.right: parent.right
        anchors.rightMargin: 30
        spacing: 16

        // Suspend
        Rectangle {
            width: 36
            height: 36
            radius: 6
            color: suspendButton.pressed ? inputBorder : Qt.rgba(22/255, 22/255, 30/255, 0.7)
            border.color: suspendButton.containsMouse ? accentColor : inputBorder

            MouseArea {
                id: suspendButton
                anchors.fill: parent
                hoverEnabled: true
                cursorShape: Qt.PointingHandCursor
                onClicked: sddm.suspend()
            }

            Text {
                anchors.centerIn: parent
                text: "⏾"
                color: suspendButton.containsMouse ? accentColor : dimColor
                font.pixelSize: 16
            }
        }

        // Reboot
        Rectangle {
            width: 36
            height: 36
            radius: 6
            color: rebootButton.pressed ? inputBorder : Qt.rgba(22/255, 22/255, 30/255, 0.7)
            border.color: rebootButton.containsMouse ? accentColor : inputBorder

            MouseArea {
                id: rebootButton
                anchors.fill: parent
                hoverEnabled: true
                cursorShape: Qt.PointingHandCursor
                onClicked: sddm.reboot()
            }

            Text {
                anchors.centerIn: parent
                text: "⟳"
                color: rebootButton.containsMouse ? accentColor : dimColor
                font.pixelSize: 18
            }
        }

        // Shutdown
        Rectangle {
            width: 36
            height: 36
            radius: 6
            color: powerButton.pressed ? inputBorder : Qt.rgba(22/255, 22/255, 30/255, 0.7)
            border.color: powerButton.containsMouse ? errorColor : inputBorder

            MouseArea {
                id: powerButton
                anchors.fill: parent
                hoverEnabled: true
                cursorShape: Qt.PointingHandCursor
                onClicked: sddm.powerOff()
            }

            Text {
                anchors.centerIn: parent
                text: "⏻"
                color: powerButton.containsMouse ? errorColor : dimColor
                font.pixelSize: 16
            }
        }
    }

    // Hostname and branding
    Column {
        anchors.bottom: parent.bottom
        anchors.bottomMargin: 25
        anchors.horizontalCenter: parent.horizontalCenter
        spacing: 4

        Text {
            anchors.horizontalCenter: parent.horizontalCenter
            text: sddm.hostName
            color: dimColor
            font.pixelSize: 11
        }

        Text {
            anchors.horizontalCenter: parent.horizontalCenter
            text: "Ghost KDE • Tokyo Night"
            color: Qt.rgba(86/255, 95/255, 137/255, 0.6)
            font.pixelSize: 10
        }
    }

    Connections {
        target: sddm
        function onLoginFailed() {
            errorMessage.text = "Login failed. Please try again."
            passwordField.text = ""
            passwordField.focus = true
        }
        function onLoginSucceeded() {
            errorMessage.text = ""
        }
    }

    Component.onCompleted: {
        if (userField.text === "") {
            userField.focus = true
        } else {
            passwordField.focus = true
        }
    }
}
