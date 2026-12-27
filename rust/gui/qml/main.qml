import QtQuick
import QtQuick.Window
import QtQuick.Controls
import QtQuick.Layouts
import QtQuick.Dialogs
import Qt.labs.platform 1.1 as Labs
import com.sharedrop.app 1.0

ApplicationWindow {
    id: root
    width: 880
    height: 620
    minimumWidth: 660
    minimumHeight: 520
    // --background (autostart) and external file launches (context menu /
    // Open With) start hidden — the file flow shows only the confirmation
    // popup; without an available tray the window stays visible so the app
    // stays reachable.
    visible: (!startBackground && !startWithFile) || !trayIcon.available
    title: qsTr("ShareDrop")
    color: palette.window

    readonly property Controller controller: Controller {}
    readonly property bool startBackground: Qt.application.arguments.indexOf("--background") >= 0
    // Launched with a file argument: first argument that is not a --flag,
    // the same rule as sharedrop_startup_file() in the C++ helper.
    readonly property bool startWithFile: {
        var args = Qt.application.arguments
        for (var i = 1; i < args.length; ++i) {
            if (args[i].indexOf("--") !== 0)
                return true
        }
        return false
    }
    readonly property var expiryModel: [
        { text: qsTr("Never"), value: "never" },
        { text: qsTr("1 hour"), value: "1h" },
        { text: qsTr("6 hours"), value: "6h" },
        { text: qsTr("1 day"), value: "1d" },
        { text: qsTr("3 days"), value: "3d" },
        { text: qsTr("7 days"), value: "7d" },
        { text: qsTr("14 days"), value: "14d" },
        { text: qsTr("30 days"), value: "30d" }
    ]
    property bool dropActive: false

    // Closing hides to the tray when a tray icon is available, so the app
    // keeps running for quick access (Quit lives in the tray menu).
    // Without a tray, closing quits as usual.
    onClosing: (close) => {
        if (trayIcon.available) {
            close.accepted = false
            root.visible = false
        }
    }

    function showWindow() {
        root.visible = true
        root.raise()
        root.requestActivate()
    }

    // External launch with a file (context menu / Open With, or a path
    // forwarded by another instance): load the file and show ONLY the
    // confirmation popup — the main window stays hidden for a seamless
    // share flow. freshLaunch is true when this process was started solely
    // for this file (context menu on a not-yet-running app).
    property bool externalFreshLaunch: false

    function handleExternalFile(path, freshLaunch) {
        if (path === "")
            return
        console.log("EXTERNAL-FILE: " + path)
        controller.setSourcePath(path)
        externalFreshLaunch = freshLaunch === true
        confirmWindow.show()
        confirmWindow.raise()
        confirmWindow.requestActivate()
    }

    // Confirm: hide the popup and upload in the background; progress and the
    // result link are tracked via the tray icon and notifications.
    function confirmExternalUpload() {
        confirmWindow.hide()
        externalFreshLaunch = false
        controller.startUpload()
    }

    // Cancel: hide the popup; when the app was launched solely for this file
    // there is nothing left to do, so quit instead of lingering in the tray.
    function cancelExternalUpload() {
        confirmWindow.hide()
        var quit = externalFreshLaunch
        externalFreshLaunch = false
        if (quit)
            Qt.quit()
    }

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
    function expiryIndex(value) {
        for (var i = 0; i < expiryModel.length; ++i)
            if (expiryModel[i].value === value) return i
        return 5 // "7 days" default
    }
    function expiryDisplay(value) {
        for (var i = 0; i < expiryModel.length; ++i)
            if (expiryModel[i].value === value) return expiryModel[i].text
        return value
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
        expiryCombo.currentIndex = root.expiryIndex(controller.expires)
        downloadableBox.checked = controller.downloadable
        autostartBox.checked = controller.autostart_enabled
        // Launched with a file argument (context menu / Open With): load it
        // and show only the confirmation popup. Self-tests pass only flags,
        // so their startup_file is empty and this is skipped for them.
        if (controller.startup_file !== "")
            handleExternalFile(controller.startup_file, true)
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
        } else if (args.indexOf("--selftest-autostart") >= 0) {
            // Run with SHAREDROP_AUTOSTART_DIR pointing at a temp dir so the
            // real autostart directory is never touched.
            controller.setAutostart(true)
            var enabledOk = controller.autostart_enabled && controller.status_text.indexOf("Autostart enabled") >= 0
            controller.setAutostart(false)
            var disabledOk = !controller.autostart_enabled
            console.log("SELFTEST-AUTOSTART enabled: " + enabledOk + " disabled: " + disabledOk + " status: " + controller.status_text)
            Qt.exit(enabledOk && disabledOk ? 0 : 1)
        } else if (args.indexOf("--selftest-trayclick") >= 0) {
            // Simulate the post-upload tray click state machine (offscreen
            // there is no real tray, so the handler is invoked directly).
            // Also asserts the tray icon color states: orange while running,
            // green when a link is ready to copy, blue again after copying.
            controller.running = true
            var orangeOk = trayIcon.icon.source.toString().indexOf("sharedrop-active.svg") >= 0
            controller.running = false
            // Setting result_url arms the pending copy via the watched property.
            controller.result_url = "https://example.invalid/selftest-link"
            var greenOk = trayIcon.icon.source.toString().indexOf("sharedrop-success.svg") >= 0
            root.visible = false
            root.trayActivated(Labs.SystemTrayIcon.Trigger)
            var iconNormal = trayIcon.icon.source.toString().indexOf("sharedrop-success.svg") < 0
                && trayIcon.icon.source.toString().indexOf("sharedrop-active.svg") < 0
            var copiedOk = !root.linkPendingCopy
                && controller.status_text === "Link copied to clipboard."
                && !root.visible && iconNormal
            root.trayActivated(Labs.SystemTrayIcon.Trigger)
            var openedOk = root.visible && !root.linkPendingCopy
            console.log("SELFTEST-TRAYCLICK orange: " + orangeOk + " green: " + greenOk
                + " copied: " + copiedOk + " opened: " + openedOk
                + " status: " + controller.status_text)
            Qt.exit(orangeOk && greenOk && copiedOk && openedOk ? 0 : 1)
        } else if (args.indexOf("--selftest-external") >= 0) {
            // Simulate an external launch with a file (context-menu flow):
            // the main window starts hidden and ONLY the confirmation popup
            // appears. root.visible is cleared first to simulate the
            // startWithFile initial state (this test passes only flags, so
            // startWithFile is false here).
            root.visible = false
            root.handleExternalFile("/tmp/sharedrop-selftest-file.txt", true)
            var ok = controller.source_path === "/tmp/sharedrop-selftest-file.txt"
                && controller.remote_name === "sharedrop-selftest-file.txt"
                && confirmWindow.visible
                && !root.visible
            console.log("SELFTEST-EXTERNAL ok: " + ok + " name: " + controller.remote_name
                + " popup: " + confirmWindow.visible + " mainWindow: " + root.visible)
            Qt.exit(ok ? 0 : 1)
        } else if (args.indexOf("--selftest-external-quit") >= 0) {
            // Fresh-launch cancel must quit the app: the popup is shown,
            // then the timer fires cancelExternalUpload() once the event
            // loop runs and Qt.quit() exits with code 0. The caller asserts
            // exit 0 (a missing quit would hit the timeout, 124).
            root.visible = false
            root.handleExternalFile("/tmp/sharedrop-selftest-file.txt", true)
            console.log("SELFTEST-EXTERNAL-QUIT popup: " + confirmWindow.visible
                + " mainWindow: " + root.visible)
            externalQuitTimer.start()
        } else if (args.indexOf("--selftest-external-noquit") >= 0) {
            // Forwarded-file cancel must NOT quit a running app: the popup
            // is shown for a forwarded file, the timer fires
            // cancelExternalUpload(), and the app keeps running. The caller
            // asserts the process is still alive, then kills it.
            root.visible = false
            root.handleExternalFile("/tmp/sharedrop-selftest-file.txt", false)
            console.log("SELFTEST-EXTERNAL-NOQUIT popup: " + confirmWindow.visible)
            externalQuitTimer.start()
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

    // Standalone confirmation popup for external launches (context menu /
    // Open With). A separate top-level window so it can appear while the
    // main window stays hidden; follows the Plasma theme like the main window.
    Window {
        id: confirmWindow
        title: qsTr("ShareDrop — confirm upload")
        width: 480
        height: confirmColumn.implicitHeight + 40
        minimumWidth: 480
        maximumWidth: 480
        visible: false
        flags: Qt.Dialog
        modality: Qt.ApplicationModal
        transientParent: root.visible ? root : null
        x: (Screen.width - width) / 2
        y: (Screen.height - height) / 2
        color: root.palette.window
        onClosing: (close) => {
            close.accepted = false
            root.cancelExternalUpload()
        }

        ColumnLayout {
            id: confirmColumn
            anchors.left: parent.left
            anchors.right: parent.right
            anchors.top: parent.top
            anchors.margins: 20
            spacing: 16

            Label {
                Layout.fillWidth: true
                wrapMode: Text.WordWrap
                text: qsTr("Upload the selected file to %1?\n\nRemote destination: %2\nLink expiry: %3\n\nThe upload runs first; the public link is created only after a successful upload.").arg(root.providerDisplayName()).arg(root.destinationPreview()).arg(root.expiryDisplay(controller.expires))
            }

            RowLayout {
                Layout.alignment: Qt.AlignRight
                spacing: 8

                Button {
                    text: qsTr("Cancel")
                    onClicked: root.cancelExternalUpload()
                }
                Button {
                    text: qsTr("Upload")
                    highlighted: true
                    onClicked: root.confirmExternalUpload()
                }
            }
        }
    }

    // Fires the cancel path once the event loop is running (Qt.quit before
    // exec() would be a no-op). Used by the external self-tests below.
    Timer {
        id: externalQuitTimer
        interval: 500
        onTriggered: root.cancelExternalUpload()
    }

    // ---- Tray icon: quick access, upload-state color, notifications ----
    // After a successful upload the FIRST tray click copies the link to the
    // clipboard (like the notification click); later clicks open the window.
    property bool linkPendingCopy: false

    function trayActivated(reason) {
        if (reason === Labs.SystemTrayIcon.Context)
            return // right-click: menu only
        if (linkPendingCopy && controller.result_url !== "") {
            controller.copyToClipboard(controller.result_url)
            linkPendingCopy = false
        } else {
            root.showWindow()
        }
    }

    Labs.SystemTrayIcon {
        id: trayIcon
        visible: true
        tooltip: {
            if (controller.running) return qsTr("ShareDrop — uploading…")
            if (linkPendingCopy && controller.result_url !== "")
                return qsTr("ShareDrop — click to copy the link")
            return qsTr("ShareDrop")
        }
        // Tray icon color states: orange while an upload is ongoing, green
        // when a finished link is ready to copy (first click copies it),
        // normal blue otherwise (also after the link was copied).
        icon.source: {
            if (controller.running) return "qrc:/icons/sharedrop-active.svg"
            if (linkPendingCopy && controller.result_url !== "")
                return "qrc:/icons/sharedrop-success.svg"
            return "qrc:/icons/sharedrop.svg"
        }
        menu: Labs.Menu {
            Labs.MenuItem {
                text: qsTr("Open ShareDrop")
                onTriggered: root.showWindow()
            }
            Labs.MenuItem { separator: true }
            Labs.MenuItem {
                text: qsTr("Quit")
                onTriggered: Qt.quit()
            }
        }
        onActivated: (reason) => { root.trayActivated(reason) }
        // Clicking a notification copies the share link to the clipboard
        // instead of opening the app, and consumes the pending copy so the
        // next tray click opens the window.
        onMessageClicked: {
            if (controller.result_url !== "") {
                controller.copyToClipboard(controller.result_url)
                root.linkPendingCopy = false
            }
        }
    }

    // Watched copies of controller state for notifications. Bound properties
    // are used instead of Connections because the cxx-qt notify signals keep
    // the snake_case property names.
    property string watchedResultUrl: controller.result_url
    onWatchedResultUrlChanged: {
        // A fresh link arms the one-click copy on the tray icon; a cleared
        // link (new upload started) disarms it.
        root.linkPendingCopy = watchedResultUrl !== ""
        if (watchedResultUrl !== "" && trayIcon.available && trayIcon.supportsMessages) {
            trayIcon.showMessage(qsTr("Upload complete"),
                qsTr("Click this notification or the tray icon to copy the link:\n%1").arg(watchedResultUrl))
        }
    }
    property string watchedStatus: controller.status_text
    onWatchedStatusChanged: {
        if (watchedStatus.startsWith("Failed:") && trayIcon.available && trayIcon.supportsMessages) {
            trayIcon.showMessage(qsTr("Upload failed"), watchedStatus)
        }
    }

    // Poll for file paths forwarded by later instances (context-menu launch
    // while the app is already running, possibly hidden in the tray). These
    // are not fresh launches: cancelling must not quit the running app.
    Timer {
        interval: 400
        repeat: true
        running: true
        onTriggered: {
            var path = controller.takePendingFile()
            if (path !== "")
                root.handleExternalFile(path, false)
        }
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

                        RowLayout {
                            Layout.fillWidth: true
                            spacing: 10

                            // Drop zone: one file at a time, first dropped URL wins.
                            Rectangle {
                                id: dropZone
                                Layout.fillWidth: true
                                Layout.preferredWidth: 2
                                Layout.preferredHeight: 240
                                radius: 6
                                color: palette.base
                                border.color: root.dropActive ? palette.highlight : palette.mid
                                border.width: root.dropActive ? 2 : 1
                                ToolTip.text: qsTr("Drop one file anywhere on this tab, or use Browse... below. Nothing uploads until you click Upload & Share.")
                                ToolTip.visible: dropHover.containsMouse
                                ToolTip.delay: 600

                                MouseArea {
                                    id: dropHover
                                    anchors.fill: parent
                                    hoverEnabled: true
                                    acceptedButtons: Qt.NoButton
                                }

                                ColumnLayout {
                                    anchors.centerIn: parent
                                    spacing: 4

                                    Canvas {
                                        id: dropIcon
                                        Layout.alignment: Qt.AlignHCenter
                                        width: 64
                                        height: 64
                                        onPaint: {
                                            var ctx = getContext("2d")
                                            ctx.clearRect(0, 0, width, height)
                                            ctx.strokeStyle = root.palette.text
                                            ctx.lineWidth = 4
                                            ctx.lineCap = "round"
                                            ctx.lineJoin = "round"
                                            ctx.beginPath()
                                            ctx.moveTo(32, 10)
                                            ctx.lineTo(32, 36)
                                            ctx.moveTo(20, 22)
                                            ctx.lineTo(32, 10)
                                            ctx.lineTo(44, 22)
                                            ctx.moveTo(14, 42)
                                            ctx.lineTo(14, 52)
                                            ctx.lineTo(50, 52)
                                            ctx.lineTo(50, 42)
                                            ctx.stroke()
                                        }
                                    }
                                    Label {
                                        Layout.alignment: Qt.AlignHCenter
                                        text: qsTr("Drag and drop to upload")
                                        color: palette.text
                                        font.bold: true
                                    }
                                    Label {
                                        Layout.alignment: Qt.AlignHCenter
                                        text: qsTr("one file at a time")
                                        color: palette.text
                                        opacity: 0.75
                                    }
                                }
                            }

                            // Right column: provider, category, expiry, download.
                            ColumnLayout {
                                Layout.fillWidth: true
                                Layout.preferredWidth: 1
                                Layout.fillHeight: true
                                spacing: 8

                                ComboBox {
                                    id: providerCombo
                                    Layout.fillWidth: true
                                    model: [qsTr("Filen.io"), qsTr("Proton Drive")]
                                    hoverEnabled: true
                                    ToolTip.text: qsTr("Cloud provider for the upload. Each provider's CLI path and folders are edited independently on the Settings tab.")
                                    ToolTip.visible: hovered
                                    ToolTip.delay: 600
                                    onActivated: {
                                        controller.provider = root.providerId(currentIndex)
                                        controller.savePreferences()
                                    }
                                }
                                ComboBox {
                                    id: categoryCombo
                                    Layout.fillWidth: true
                                    model: [qsTr("Automatic (detect)"), qsTr("Image"), qsTr("Video"), qsTr("Other")]
                                    hoverEnabled: true
                                    ToolTip.text: qsTr("File type used to pick the destination folder. Automatic detects the type from the file; choose Image, Video or Other to override it. Defaults to automatic.")
                                    ToolTip.visible: hovered
                                    ToolTip.delay: 600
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
                                    opacity: 0.75
                                    visible: controller.source_path !== ""
                                    text: {
                                        var detected = root.categoryDisplayName(controller.detected_category)
                                        if (controller.category_auto)
                                            return qsTr("Detected: %1").arg(detected)
                                        return qsTr("Detected: %1 · manual: %2").arg(detected).arg(root.categoryDisplayName(controller.category))
                                    }
                                }
                                ComboBox {
                                    id: expiryCombo
                                    Layout.fillWidth: true
                                    textRole: "text"
                                    model: root.expiryModel
                                    hoverEnabled: true
                                    ToolTip.text: qsTr("How long the public link stays valid. Defaults to 7 days; the last used value is remembered.")
                                    ToolTip.visible: hovered
                                    ToolTip.delay: 600
                                    onActivated: {
                                        controller.expires = root.expiryModel[currentIndex].value
                                        controller.savePreferences()
                                    }
                                }
                                CheckBox {
                                    id: downloadableBox
                                    Layout.fillWidth: true
                                    text: qsTr("Allow viewers to download the file?")
                                    visible: controller.provider === "filen"
                                    hoverEnabled: true
                                    ToolTip.text: qsTr("Filen.io only: let people who open the link download the file. Proton Drive links do not offer this option.")
                                    ToolTip.visible: hovered
                                    ToolTip.delay: 600
                                    onClicked: {
                                        controller.downloadable = checked
                                        controller.savePreferences()
                                    }
                                }
                                Item { Layout.fillHeight: true }
                            }
                        }

                        RowLayout {
                            Layout.fillWidth: true
                            TextField {
                                id: pathField
                                Layout.fillWidth: true
                                readOnly: true
                                text: controller.source_path
                                placeholderText: qsTr("Path to file")
                                hoverEnabled: true
                                ToolTip.text: qsTr("The local file to upload. Drop a file on the area above or use Browse... The local file is never modified.")
                                ToolTip.visible: hovered
                                ToolTip.delay: 600
                            }
                            Button {
                                text: qsTr("Browse...")
                                hoverEnabled: true
                                ToolTip.text: qsTr("Choose a local file to upload.")
                                ToolTip.visible: hovered
                                ToolTip.delay: 600
                                onClicked: fileDialog.open()
                            }
                        }

                        TextField {
                            id: remoteNameField
                            Layout.fillWidth: true
                            text: controller.remote_name
                            placeholderText: qsTr("Remote file name (applies to the upload only; the local file is never renamed)")
                            hoverEnabled: true
                            ToolTip.text: qsTr("Name of the file in the cloud. Editing it never renames the local file.")
                            ToolTip.visible: hovered
                            ToolTip.delay: 600
                            onTextEdited: controller.remote_name = text
                        }

                        Label {
                            Layout.fillWidth: true
                            wrapMode: Text.WordWrap
                            color: palette.text
                            visible: controller.provider === "filen"
                            text: qsTr("Remember: uploading with a name that already exists will replace the existing file in cloud!")
                        }
                        Label {
                            Layout.fillWidth: true
                            wrapMode: Text.WordWrap
                            color: palette.text
                            visible: controller.provider === "proton"
                            text: qsTr("Note: Proton Drive does not replace existing files; uploading the same name creates a new revision (conflict).")
                        }
                        Label {
                            Layout.fillWidth: true
                            wrapMode: Text.WordWrap
                            color: palette.text
                            opacity: 0.75
                            visible: root.destinationPreview() !== ""
                            text: qsTr("Destination: %1").arg(root.destinationPreview())
                        }

                        Button {
                            Layout.fillWidth: true
                            Layout.preferredHeight: 60
                            text: qsTr("Upload & Share...")
                            font.bold: true
                            enabled: !controller.running && controller.source_path !== ""
                            hoverEnabled: true
                            ToolTip.text: qsTr("Upload the selected file and create the public link. Review the file, destination and expiry above first.")
                            ToolTip.visible: hovered
                            ToolTip.delay: 600
                            onClicked: controller.startUpload()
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
            //      so future providers can be added as new groups.
            //      Fields carry placeholders + tooltips instead of labels. ----
            ScrollView {
                id: settingsScroll
                Layout.fillWidth: true
                Layout.fillHeight: true
                clip: true
                ScrollBar.horizontal.policy: ScrollBar.AlwaysOff
                ColumnLayout {
                    width: settingsScroll.availableWidth
                    spacing: 12

                    GroupBox {
                        title: qsTr("Filen.io")
                        Layout.fillWidth: true
                        ColumnLayout {
                            anchors.fill: parent
                            spacing: 8
                            TextField {
                                Layout.fillWidth: true
                                text: controller.filen_cli
                                placeholderText: qsTr("CLI command or absolute path (e.g. filen)")
                                hoverEnabled: true
                                ToolTip.text: qsTr("Filen CLI command or absolute path, used for uploads and public links.")
                                ToolTip.visible: hovered
                                ToolTip.delay: 600
                                onTextEdited: controller.filen_cli = text
                            }
                            TextField {
                                Layout.fillWidth: true
                                text: controller.filen_image_folder
                                placeholderText: qsTr("Image folder (e.g. /Sharing/Photos)")
                                hoverEnabled: true
                                ToolTip.text: qsTr("Destination folder on Filen.io for files detected as images.")
                                ToolTip.visible: hovered
                                ToolTip.delay: 600
                                onTextEdited: controller.filen_image_folder = text
                            }
                            TextField {
                                Layout.fillWidth: true
                                text: controller.filen_video_folder
                                placeholderText: qsTr("Video folder (e.g. /Sharing/Clips)")
                                hoverEnabled: true
                                ToolTip.text: qsTr("Destination folder on Filen.io for files detected as videos.")
                                ToolTip.visible: hovered
                                ToolTip.delay: 600
                                onTextEdited: controller.filen_video_folder = text
                            }
                            TextField {
                                Layout.fillWidth: true
                                text: controller.filen_other_folder
                                placeholderText: qsTr("Other folder (e.g. /Sharing/Files)")
                                hoverEnabled: true
                                ToolTip.text: qsTr("Destination folder on Filen.io for all other files.")
                                ToolTip.visible: hovered
                                ToolTip.delay: 600
                                onTextEdited: controller.filen_other_folder = text
                            }
                        }
                    }

                    GroupBox {
                        title: qsTr("Proton Drive")
                        Layout.fillWidth: true
                        ColumnLayout {
                            anchors.fill: parent
                            spacing: 8
                            TextField {
                                Layout.fillWidth: true
                                text: controller.proton_cli
                                placeholderText: qsTr("CLI command or absolute path (e.g. proton-drive)")
                                hoverEnabled: true
                                ToolTip.text: qsTr("Proton Drive CLI command or absolute path, used for uploads and public links.")
                                ToolTip.visible: hovered
                                ToolTip.delay: 600
                                onTextEdited: controller.proton_cli = text
                            }
                            TextField {
                                Layout.fillWidth: true
                                text: controller.proton_image_folder
                                placeholderText: qsTr("Image folder (e.g. /my-files/Photos)")
                                hoverEnabled: true
                                ToolTip.text: qsTr("Destination parent folder on Proton Drive for images. Must already exist and be under /my-files, /devices or /shared-with-me.")
                                ToolTip.visible: hovered
                                ToolTip.delay: 600
                                onTextEdited: controller.proton_image_folder = text
                            }
                            TextField {
                                Layout.fillWidth: true
                                text: controller.proton_video_folder
                                placeholderText: qsTr("Video folder (e.g. /my-files/Clips)")
                                hoverEnabled: true
                                ToolTip.text: qsTr("Destination parent folder on Proton Drive for videos. Must already exist and be under /my-files, /devices or /shared-with-me.")
                                ToolTip.visible: hovered
                                ToolTip.delay: 600
                                onTextEdited: controller.proton_video_folder = text
                            }
                            TextField {
                                Layout.fillWidth: true
                                text: controller.proton_other_folder
                                placeholderText: qsTr("Other folder (e.g. /my-files/Files)")
                                hoverEnabled: true
                                ToolTip.text: qsTr("Destination parent folder on Proton Drive for all other files. Must already exist and be under /my-files, /devices or /shared-with-me.")
                                ToolTip.visible: hovered
                                ToolTip.delay: 600
                                onTextEdited: controller.proton_other_folder = text
                            }
                        }
                    }

                    CheckBox {
                        id: autostartBox
                        Layout.fillWidth: true
                        text: qsTr("Start ShareDrop with the system in the background")
                        hoverEnabled: true
                        ToolTip.text: qsTr("Adds an autostart entry so ShareDrop starts with the desktop session, hidden in the tray. Click the tray icon to open the window; closing the window hides it back to the tray.")
                        ToolTip.visible: hovered
                        ToolTip.delay: 600
                        onClicked: controller.setAutostart(checked)
                    }

                    Label {
                        Layout.fillWidth: true
                        wrapMode: Text.WordWrap
                        color: palette.text
                        opacity: 0.75
                        text: qsTr("Configuration file: %1").arg(controller.config_path)
                    }

                    Button {
                        Layout.fillWidth: true
                        text: qsTr("Save settings")
                        hoverEnabled: true
                        ToolTip.text: qsTr("Save the provider CLI paths and folders above. The provider, link expiry and download preference on the Share tab are saved automatically when changed.")
                        ToolTip.visible: hovered
                        ToolTip.delay: 600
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
