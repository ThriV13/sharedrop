import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import com.sharedrop.app 1.0

ApplicationWindow {
    id: root
    width: 760
    height: 640
    visible: true
    title: qsTr("ShareDrop")
    color: palette.window

    readonly property Controller controller: Controller {}

    ColumnLayout {
        anchors.fill: parent
        anchors.margins: 12
        spacing: 8

        TabBar {
            id: tabBar
            Layout.fillWidth: true

            TabButton { text: qsTr("Share") }
            TabButton { text: qsTr("Settings") }
            TabButton { text: qsTr("Activity") }
        }

        StackLayout {
            currentIndex: tabBar.currentIndex
            Layout.fillWidth: true
            Layout.fillHeight: true

            Item {
                Label {
                    anchors.centerIn: parent
                    text: qsTr("Share tab (foundation)")
                    color: palette.text
                }
            }
            Item {
                Label {
                    anchors.centerIn: parent
                    text: qsTr("Settings tab (foundation)")
                    color: palette.text
                }
            }
            Item {
                Label {
                    anchors.centerIn: parent
                    text: qsTr("Activity tab (foundation)")
                    color: palette.text
                }
            }
        }

        Label {
            Layout.fillWidth: true
            text: qsTr("Status: %1").arg(root.controller.status_text)
            color: palette.text
            wrapMode: Text.WordWrap
        }

        Button {
            text: qsTr("Start upload (stub)")
            enabled: !root.controller.running
            onClicked: root.controller.startUpload()
        }
    }
}
