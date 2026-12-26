import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import QtQuick.Dialogs
import com.sharedrop.app 1.0

ApplicationWindow {
    id: root
    width: 820
    height: 640
    minimumWidth: 480
    minimumHeight: 400
    visible: true
    title: qsTr("ShareDrop")
    color: palette.window

    readonly property Controller controller: Controller {}
    readonly property var expiryModel: ["never", "1h", "6h", "1d", "3d", "7d", "14d", "30d"]
    property bool dropActive: false

    FileDialog {
        id: fileDialog
        title: qsTr("Choose a file to upload")
        nameFilters: [qsTr("All files (*)")]
        onAccepted: controller.setSourceUrl(selectedFile)
    }

    function providerId(index) { return index === 1 ? "proton" : "filen" }
    function providerIndex(id) { return id === "proton" ? 1 : 0 }
    function providerDisplayName() {
        return controller.provider === "proton" ? qsTr("Proton Drive") : qsTr("Filen.io")
    }
    function categoryId(index) { return ["image", "video", "other"][index] }
    function categoryIndex(id) { return id === "image" ? 0 : (id === "video" ? 1 : 2) }
    function manualCategoryId(comboIndex) { return ["image", "video", "other"][comboIndex - 1] }
    function effectiveCategory() {
        return controller.category_auto ? controller.detected_category : controller.category
    }
    function categoryDisplayName(id) {
        if (id === "image") return qsTr("Image")
        if (id === "video") return qsTr("Video")
        if (id === "other") return qsTr("Other")
        return ""
    }
    function categoryComboIndex() {
        if (controller.category_auto) return 0
        return categoryIndex(controller.category) + 1
    }
    function folderFor(provider, category) {
        if (provider === "proton") {
            if (category === "image") return controller.proton_image_folder
            if (category === "video") return controller.proton_video_folder
            return controller.proton_other_folder
        }
        if (category === "image") return controller.filen_image_folder
        if (category === "video") return controller.filen_video_folder
        return controller.filen_other_folder
    }
    function destinationPreview() {
        var folder = folderFor(controller.provider, root.effectiveCategory())
        var name = controller.remote_name
        if (folder === "" || name === "") return ""
        return folder.replace(/\/+$/, "") + "/" + name
    }

    Component.onCompleted: {
        controller.initialize()
        providerCombo.currentIndex = providerIndex(controller.provider)
        categoryCombo.currentIndex = root.categoryComboIndex()
        expiryCombo.currentIndex = Math.max(0, expiryModel.indexOf(controller.expires))
        downloadableBox.checked = controller.downloadable
        handleSelftest()
    }

    // Headless self-tests, enabled only by an explicit command-line argument.
    // They never touch the real configuration (run with SHAREDROP_CONFIG
    // pointing at a temporary file) and never invoke a real provider CLI
    // (the CLI is /bin/true, which ignores its arguments and exits 0).
    function handleSelftest() {
        var args = Qt.application.arguments
        if (args.indexOf("--selftest-validation") >= 0) {
            controller.provider = "filen"
            controller.filen_cli = "/bin/true"
            controller.category_auto = false
            controller.category = "other"
            controller.expires = "7d"
            controller.remote_name = "selftest.txt"
            controller.source_path = "/nonexistent/sharedrop-selftest.txt"
            controller.startUpload()
            console.log("SELFTEST-VALIDATION status: " + controller.status_text)
            Qt.exit(controller.status_text.indexOf("Not a readable file") >= 0 ? 0 : 1)
        } else if (args.indexOf("--selftest-worker") >= 0) {
            controller.provider = "filen"
            controller.filen_cli = "/bin/true"
            controller.category_auto = false
            controller.category = "other"
            controller.expires = "7d"
            controller.remote_name = "selftest.txt"
            controller.source_path = "/tmp/sharedrop-selftest-file.txt"
            controller.startUpload()
            selftestPoll.start()
            selftestTimeout.start()
        } else if (args.indexOf("--selftest-settings") >= 0) {
            controller.provider = "proton"
            controller.filen_cli = "/bin/true"
            controller.saveSettings()
            console.log("SELFTEST-SETTINGS status: " + controller.status_text)
            Qt.exit(controller.status_text === "Settings saved." ? 0 : 1)
        } else if (args.indexOf("--selftest-load") >= 0) {
            var ok = controller.provider === "proton" && controller.filen_cli === "/bin/true"
            console.log("SELFTEST-LOAD provider: " + controller.provider + " cli: " + controller.filen_cli)
            Qt.exit(ok ? 0 : 1)
        }
    }

    Timer {
        id: selftestPoll
        interval: 100
        repeat: true
        onTriggered: {
            if (!controller.running) {
                stop()
                var ok = controller.status_text.indexOf("did not return a public URL") >= 0
                console.log("SELFTEST-WORKER status: " + controller.status_text)
                Qt.exit(ok ? 0 : 1)
            }
        }
    }
    Timer {
        id: selftestTimeout
        interval: 10000
        onTriggered: {
            console.log("SELFTEST-WORKER timeout; status: " + controller.status_text)
            Qt.exit(2)
        }
    }

    Dialog {
        id: confirmDialog
        title: qsTr("Confirm upload and public link")
        modal: true
        standardButtons: Dialog.Yes | Dialog.No
        anchors.centerIn: parent
        width: 560
        Label {
            anchors.left: parent.left
            anchors.right: parent.right
            wrapMode: Text.WordWrap
            text: qsTr("Upload the selected file to %1?\n\nRemote destination: %2\nLink expiry: %3\n\nThe upload runs first; the public link is created only after a successful upload.").arg(root.providerDisplayName()).arg(root.destinationPreview()).arg(controller.expires)
        }
        onAccepted: controller.startUpload()
    }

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

            // ---- Share tab (also a drag-and-drop target) ----
            Item {
                Layout.fillWidth: true
                Layout.fillHeight: true

                ScrollView {
                    id: shareScroll
                    anchors.fill: parent
                    clip: true
                    ScrollBar.horizontal.policy: ScrollBar.AlwaysOff
                    ColumnLayout {
                        width: shareScroll.availableWidth
                        spacing: 10

                        Label {
                            Layout.fillWidth: true
                            wrapMode: Text.WordWrap
                            color: palette.text
                            text: qsTr("Drag & drop one file anywhere on this tab, or use Browse... Nothing uploads until you review and confirm.")
                        }

                        Label { text: qsTr("File"); color: palette.text }
                        RowLayout {
                            Layout.fillWidth: true
                            TextField {
                                Layout.fillWidth: true
                                readOnly: true
                                text: controller.source_path
                                placeholderText: qsTr("No file selected")
                            }
                            Button { text: qsTr("Browse..."); onClicked: fileDialog.open() }
                        }

                        Label { text: qsTr("Storage provider"); color: palette.text }
                        ComboBox {
                            id: providerCombo
                            Layout.fillWidth: true
                            model: [qsTr("Filen.io"), qsTr("Proton Drive")]
                            onActivated: controller.provider = root.providerId(currentIndex)
                        }

                        Label { text: qsTr("File category"); color: palette.text }
                        ComboBox {
                            id: categoryCombo
                            Layout.fillWidth: true
                            model: [qsTr("Automatic (detect)"), qsTr("Image"), qsTr("Video"), qsTr("Other")]
                            onActivated: {
                                if (currentIndex === 0) {
                                    controller.category_auto = true
                                } else {
                                    controller.category_auto = false
                                    controller.category = root.manualCategoryId(currentIndex)
                                }
                            }
                        }
                        Label {
                            Layout.fillWidth: true
                            wrapMode: Text.WordWrap
                            color: palette.text
                            text: {
                                if (controller.source_path === "")
                                    return qsTr("Choose a file to detect its type.")
                                var detected = root.categoryDisplayName(controller.detected_category)
                                if (controller.category_auto)
                                    return qsTr("Detected type: %1.").arg(detected)
                                return qsTr("Detected type: %1; manual type: %2.").arg(detected).arg(root.categoryDisplayName(controller.category))
                            }
                        }

                        Label {
                            Layout.fillWidth: true
                            wrapMode: Text.WordWrap
                            color: palette.text
                            text: qsTr("Remote file name (the edited name applies to the upload only; the local file is never renamed)")
                        }
                        TextField {
                            Layout.fillWidth: true
                            text: controller.remote_name
                            onTextEdited: controller.remote_name = text
                        }

                        Label {
                            Layout.fillWidth: true
                            wrapMode: Text.WordWrap
                            color: palette.text
                            text: qsTr("Destination: %1").arg(root.destinationPreview())
                            visible: root.destinationPreview() !== ""
                        }
                        Label {
                            Layout.fillWidth: true
                            wrapMode: Text.WordWrap
                            color: palette.text
                            visible: controller.provider === "filen"
                            text: qsTr("Note: uploading with a name that already exists replaces the existing file on Filen.io.")
                        }
                        Label {
                            Layout.fillWidth: true
                            wrapMode: Text.WordWrap
                            color: palette.text
                            visible: controller.provider === "proton"
                            text: qsTr("Note: Proton Drive does not replace existing files; uploading the same name creates a new revision (conflict).")
                        }

                        Label { text: qsTr("Link expiry"); color: palette.text }
                        ComboBox {
                            id: expiryCombo
                            Layout.fillWidth: true
                            model: root.expiryModel
                            onActivated: controller.expires = root.expiryModel[currentIndex]
                        }

                        CheckBox {
                            id: downloadableBox
                            text: qsTr("Allow viewers to download the file (Filen.io only)")
                            visible: controller.provider === "filen"
                            onClicked: controller.downloadable = checked
                        }

                        Button {
                            Layout.fillWidth: true
                            text: qsTr("Upload & Share...")
                            enabled: !controller.running && controller.source_path !== ""
                            onClicked: confirmDialog.open()
                        }

                        RowLayout {
                            Layout.fillWidth: true
                            BusyIndicator { running: controller.running; visible: controller.running }
                            Label {
                                Layout.fillWidth: true
                                wrapMode: Text.WordWrap
                                color: palette.text
                                text: controller.status_text
                            }
                        }

                        Label {
                            text: qsTr("Public link")
                            color: palette.text
                            visible: controller.result_url !== ""
                        }
                        RowLayout {
                            Layout.fillWidth: true
                            visible: controller.result_url !== ""
                            TextField {
                                id: linkField
                                Layout.fillWidth: true
                                readOnly: true
                                text: controller.result_url
                            }
                            Button {
                                text: qsTr("Copy link")
                                onClicked: {
                                    linkField.selectAll()
                                    linkField.copy()
                                }
                            }
                            Button { text: qsTr("Open link"); onClicked: Qt.openUrlExternally(controller.result_url) }
                        }
                    }
                }

                Rectangle {
                    anchors.fill: parent
                    visible: root.dropActive
                    color: "transparent"
                    border.color: palette.highlight
                    border.width: 2
                    Label {
                        anchors.centerIn: parent
                        text: qsTr("Drop the file to select it")
                        color: palette.text
                    }
                }

                DropArea {
                    anchors.fill: parent
                    onEntered: { root.dropActive = true }
                    onExited: { root.dropActive = false }
                    onDropped: (drop) => {
                        root.dropActive = false
                        if (drop.hasUrls && drop.urls.length > 0) {
                            // One local file at a time: take the first dropped URL.
                            controller.setSourceUrl(drop.urls[0])
                            drop.acceptProposedAction()
                        }
                    }
                }
            }

            // ---- Settings tab: one clearly separated group per provider,
            //      so future providers can be added as new groups ----
            ScrollView {
                id: settingsScroll
                Layout.fillWidth: true
                Layout.fillHeight: true
                clip: true
                ScrollBar.horizontal.policy: ScrollBar.AlwaysOff
                ColumnLayout {
                    width: settingsScroll.availableWidth
                    spacing: 12

                    Label { text: qsTr("Configuration file"); color: palette.text }
                    Label {
                        Layout.fillWidth: true
                        wrapMode: Text.WordWrap
                        color: palette.text
                        text: controller.config_path
                    }

                    GroupBox {
                        title: qsTr("Filen.io")
                        Layout.fillWidth: true
                        ColumnLayout {
                            anchors.fill: parent
                            spacing: 6
                            Label { text: qsTr("CLI command or absolute path"); color: palette.text }
                            TextField {
                                Layout.fillWidth: true
                                text: controller.filen_cli
                                placeholderText: qsTr("e.g. filen or /usr/bin/filen")
                                onTextEdited: controller.filen_cli = text
                            }
                            Label { text: qsTr("Image folder"); color: palette.text }
                            TextField {
                                Layout.fillWidth: true
                                text: controller.filen_image_folder
                                onTextEdited: controller.filen_image_folder = text
                            }
                            Label { text: qsTr("Video folder"); color: palette.text }
                            TextField {
                                Layout.fillWidth: true
                                text: controller.filen_video_folder
                                onTextEdited: controller.filen_video_folder = text
                            }
                            Label { text: qsTr("Other folder"); color: palette.text }
                            TextField {
                                Layout.fillWidth: true
                                text: controller.filen_other_folder
                                onTextEdited: controller.filen_other_folder = text
                            }
                        }
                    }

                    GroupBox {
                        title: qsTr("Proton Drive")
                        Layout.fillWidth: true
                        ColumnLayout {
                            anchors.fill: parent
                            spacing: 6
                            Label { text: qsTr("CLI command or absolute path"); color: palette.text }
                            TextField {
                                Layout.fillWidth: true
                                text: controller.proton_cli
                                placeholderText: qsTr("e.g. proton-drive or its absolute path")
                                onTextEdited: controller.proton_cli = text
                            }
                            Label { text: qsTr("Image folder"); color: palette.text }
                            TextField {
                                Layout.fillWidth: true
                                text: controller.proton_image_folder
                                onTextEdited: controller.proton_image_folder = text
                            }
                            Label { text: qsTr("Video folder"); color: palette.text }
                            TextField {
                                Layout.fillWidth: true
                                text: controller.proton_video_folder
                                onTextEdited: controller.proton_video_folder = text
                            }
                            Label { text: qsTr("Other folder"); color: palette.text }
                            TextField {
                                Layout.fillWidth: true
                                text: controller.proton_other_folder
                                onTextEdited: controller.proton_other_folder = text
                            }
                        }
                    }

                    Label {
                        Layout.fillWidth: true
                        wrapMode: Text.WordWrap
                        color: palette.text
                        text: qsTr("The link expiry and the download preference are edited on the Share tab and stored together with these settings.")
                    }

                    Button {
                        Layout.fillWidth: true
                        text: qsTr("Save settings")
                        onClicked: controller.saveSettings()
                    }
                }
            }

            // ---- Activity tab ----
            ColumnLayout {
                Layout.fillWidth: true
                Layout.fillHeight: true
                spacing: 8
                TextArea {
                    id: logArea
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    readOnly: true
                    wrapMode: TextArea.Wrap
                    text: controller.activity_log
                    placeholderText: qsTr("Activity log is empty")
                }
                RowLayout {
                    Layout.fillWidth: true
                    Button {
                        text: qsTr("Copy log")
                        onClicked: {
                            logArea.selectAll()
                            logArea.copy()
                        }
                    }
                    Button { text: qsTr("Clear log"); onClicked: controller.activity_log = "" }
                    Item { Layout.fillWidth: true }
                }
            }
        }
    }
}
