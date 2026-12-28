import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import GeneralBiz
import FusionUI
import GlobalSettingDialog
import HomeScene
import VECreator

LVModalDialog {
    id: root

    readonly property bool toolInteral: HomePageViewModel.toolInteral
    property int curTab: 0
    readonly property bool isCaptify: curTab === 4
    property bool confirmedClose: false
    property bool needMoveAgencyFile: false
    property bool needMoveRemuxFile: false
    property int settingTabPage: 0
    property string enterType: ""
    readonly property real panelH: Math.min(settingViewModel.screenSize.height * 0.8 - 160, 560)

    function closeWithoutSave() {
        settingViewModel.postExitEvent(false)
        root.close()
    }
    function doClose() {
        root.close()
        settingViewModel.saveSetting()
    }
    function saveAndClose() {
        confirmedClose = true
        settingViewModel.postExitEvent(true)
        checkPrerenderCacheSize()
        if (root.needMoveAgencyFile) {
            let result = settingViewModel.moveAgencyFiles()
            if (!result) {
                doClose()
                return
            }
            let loadingDialog = moveAgencyLoadingComp.createObject(null)
            loadingDialog.transientParent = Window.window
            loadingDialog.showInCenterOf(Window.window)
            return
        }
        if (root.needMoveRemuxFile) {
            let result = settingViewModel.moveRemuxFiles()
            if (!result) {
                doClose()
                return
            }
            let loadingDialog = moveRemuxLoadingComp.createObject(null)
            loadingDialog.transientParent = Window.window
            loadingDialog.showInCenterOf(Window.window)
            return
        }
        doClose()
    }
    function checkPrerenderCacheSize() {
        let _nNum = Number(settingViewModel.prerenderCacheThreshold)
        if (_nNum < 1) {
            _nNum = 1
        }
        if (_nNum > 999) {
            _nNum = 999
        }
        settingViewModel.prerenderCacheThreshold = _nNum
    }
    function selectTab(idx) {
        root.curTab = idx
        settingTab.currentTabIndex = idx
        if (idx !== 4) {
            settingViewModel.tabClickedBuriedPoint(idx)
        }
    }

    fixedHeight: contentColumn.height + titleBar.height + 32
    fixedWidth: CAPCUT ? (LVFusionConfig.fusionUIComponentV2On ? 512 : 400) : 376
    interceptClose: true
    title: i18n.tr("pc_global_settings_menu")
    defaultColor: capSet.bgBase

    Component.onCompleted: {
        settingViewModel.setup(this, enterType)
        settingViewModel.setContainView(contentColumn)
        if (root.settingTabPage >= 0 && root.settingTabPage <= 4) {
            root.curTab = root.settingTabPage
        }
    }
    onAttemptClose: {
        if (!confirmedClose) {
            closeWithoutSave()
        }
        settingViewModel.realClose()
        confirmedClose = false
    }

    GlobalSettingDialogViewModel {
        id: settingViewModel
    }
    LVModalDialog.TitleBar {
        id: titleBar
    }
    Column {
        id: contentColumn
        spacing: 12

        anchors {
            left: parent.left
            margins: 16
            right: parent.right
            top: titleBar.bottom
            topMargin: 12
        }

        LVSettingTabView {
            id: settingTab
            visible: false
            width: 0
            height: 0
            currentTabIndex: root.curTab

            LVSettingTabItem { text: "Draft" }
            LVSettingTabItem { text: "Edit" }
            LVSettingTabItem { text: "Performance" }
            LVSettingTabItem { text: "General"; visible: CAPCUT }
            LVSettingTabItem { text: "Captify"; visible: CAPCUT }
        }

        Rectangle {
            id: topTabBar
            width: parent.width
            height: 28
            radius: 4
            color: capSet.bgTrack
            border.width: 0

            Row {
                anchors.fill: parent
                anchors.margins: 2
                spacing: 2
                Repeater {
                    model: [
                        VECContext.copywritingABTest() ? i18n.tr("pc_new_draft_new") : i18n.tr("draft"),
                        i18n.tr("edit_clip"),
                        i18n.tr("pc_performance"),
                        i18n.tr("pc_voice_tab_general"),
                        "Captify"
                    ]
                    Rectangle {
                        readonly property bool active: root.curTab === index
                        width: (topTabBar.width - 12) / 5
                        height: topTabBar.height - 4
                        radius: 3
                        border.width: 0
                        color: active ? capSet.bgActive : (maTopTab.containsMouse ? capSet.bgHover : "transparent")
                        Text {
                            anchors.centerIn: parent
                            text: modelData
                            color: active ? capSet.txtPri : capSet.txtSec
                            font.pixelSize: 12
                            font.weight: active ? Font.DemiBold : Font.Normal
                        }
                        MouseArea {
                            id: maTopTab
                            anchors.fill: parent
                            hoverEnabled: true
                            cursorShape: Qt.PointingHandCursor
                            onClicked: root.selectTab(index)
                        }
                    }
                }
            }
        }

        Rectangle {
            id: content
            clip: true
            color: capSet.bgPanel
            height: root.panelH
            radius: 6
            border.width: 0
            width: parent.width

            Flickable {
                id: contentFlickable
                anchors.fill: parent
                visible: !root.isCaptify
                clip: true
                boundsBehavior: Flickable.StopAtBounds
                contentWidth: width
                contentHeight: stackLayout.pageHeight
                ScrollBar.vertical: ScrollBar { }

                Rectangle {
                    id: flickBg
                    z: -1
                    width: contentFlickable.width
                    height: Math.max(contentFlickable.height, stackLayout.pageHeight)
                    color: capSet.bgPanel
                }

                StackLayout {
                    id: stackLayout

                    property real pageHeight: {
                        if (currentIndex === 0) return globalDraftSettingSubView.implicitHeight
                        if (currentIndex === 1) return globalEditSettingSubView.implicitHeight
                        if (currentIndex === 2) return globalPerformanceSettingSubView.implicitHeight
                        if (currentIndex === 3 && CAPCUT) return globalLanguageSettingSubView.implicitHeight
                        return 0
                    }

                    currentIndex: root.curTab < 4 ? root.curTab : 0
                    width: contentFlickable.width

                    GlobalDraftSettingSubView {
                        id: globalDraftSettingSubView
                        globalDraftSettingViewModel: settingViewModel
                        width: contentFlickable.width
                        color: capSet.bgPanel
                    }
                    GlobalEditSettingSubView {
                        id: globalEditSettingSubView
                        globalEditSettingViewModel: settingViewModel
                        width: contentFlickable.width
                        color: capSet.bgPanel
                    }
                    GlobalPerformanceSettingSubView {
                        id: globalPerformanceSettingSubView
                        globalPerformanceSettingViewModel: settingViewModel
                        width: contentFlickable.width
                        color: capSet.bgPanel

                        onNeedMoveAgencyFileChanged: {
                            root.needMoveAgencyFile = globalPerformanceSettingSubView.needMoveAgencyFile
                        }
                        onNeedMoveRemuxFileChanged: {
                            root.needMoveRemuxFile = globalPerformanceSettingSubView.needMoveRemuxFile
                        }
                    }
                    GlobalGeneralSettingSubView {
                        id: globalLanguageSettingSubView
                        globalSettingDialogViewModel: settingViewModel
                        width: contentFlickable.width
                        visible: CAPCUT
                    }
                }
            }

            Item {
                id: capSet
                objectName: "CaptifySettingsPane"
                anchors.fill: parent
                visible: root.isCaptify

                property int subTab: 0
                property int actionSeq: 0
                property string pendingAction: ""
                property string statusText: "Ready"
                property int openReqSeq: 0

                property string themesJson: "[]"
                property string pluginsJson: "[]"
                property string shortcutsJson: "[]"
                property string cfgJson: "{}"

                property var themes: []
                property var plugins: []
                property var shortcuts: []
                property var cfg: ({
                    active_theme: "default",
                    accent_override: "",
                    window_opacity: 100,
                    show_titlebar_button: true,
                    attach_settings_button: true,
                    button_label: "Captify",
                    recolor_text: false,
                    hide_update_popup: true,
                    hide_splash: false,
                    shortcut_profile: "Custom1",
                    decrypt_default_fps: "60",
                    decrypt_default_res: "original",
                    decrypt_default_bitrate: "good",
                    decrypt_out_dir: "E:\\Downloads",
                    decrypt_open_explorer: true,
                    cce_auto_uncompound: true,
                    cache_mb: 0,
                    theme_bg: "",
                    theme_surface: "",
                    theme_card: "",
                    theme_accent: "#00c1cd",
                    update_available: "",
                    captify_version: "1.2.18",
                    theme_text: ""
                })

                function pickCol(v, fb) {
                    return (v && typeof v === "string" && v.charAt(0) === "#") ? v : fb
                }
                function darken(hex, amt) {
                    var s = pickCol(hex, "#1a1a1d").substring(1)
                    if (s.length !== 6) return "#141417"
                    var r = Math.max(0, Math.round(parseInt(s.substring(0, 2), 16) * (1 - amt)))
                    var g = Math.max(0, Math.round(parseInt(s.substring(2, 4), 16) * (1 - amt)))
                    var b = Math.max(0, Math.round(parseInt(s.substring(4, 6), 16) * (1 - amt)))
                    var p = function(n) { var x = n.toString(16); return x.length < 2 ? "0" + x : x }
                    return "#" + p(r) + p(g) + p(b)
                }

                readonly property bool hasTheme: !!(cfg.theme_bg && cfg.theme_bg.length > 0)
                readonly property color bgBase: hasTheme ? pickCol(cfg.theme_bg, "#1e1e2e") : "#1b1b1e"
                readonly property color bgPanel: hasTheme ? pickCol(cfg.theme_surface, "#26263a") : "#232327"
                readonly property color bgTrack: hasTheme ? darken(cfg.theme_bg, 0.22) : "#161619"
                readonly property color bgActive: hasTheme ? pickCol(cfg.theme_card, "#313244") : "#323238"
                readonly property color bgHover: Qt.rgba(1, 1, 1, 0.05)
                readonly property color hairline: Qt.rgba(1, 1, 1, 0.07)
                readonly property color txtPri: pickCol(cfg.theme_text, "#f1f1f4")
                readonly property color txtSec: Qt.rgba(txtPri.r, txtPri.g, txtPri.b, 0.62)
                readonly property color accCol: pickCol(cfg.accent_override, pickCol(cfg.theme_accent, "#00c1cd"))
                readonly property color accInk: {
                    var l = 0.299 * accCol.r + 0.587 * accCol.g + 0.114 * accCol.b
                    return l > 0.58 ? "#111116" : "#f8f8fc"
                }

                function sendAct(cmd) {
                    pendingAction = cmd
                    actionSeq = actionSeq + 1
                }

                function patchCfg(key, val) {
                    var n = Object.assign({}, cfg)
                    n[key] = val
                    cfg = n
                }

                function setCfgNow(cmd, key, val) {
                    patchCfg(key, val)
                    sendAct(cmd)
                }

                function togglePluginNow(pid) {
                    var next = []
                    for (var i = 0; i < plugins.length; i++) {
                        var p = Object.assign({}, plugins[i])
                        if (p.id === pid) p.enabled = !p.enabled
                        next.push(p)
                    }
                    plugins = next
                    sendAct("toggle_plugin:" + pid)
                }

                onThemesJsonChanged: {
                    try { themes = JSON.parse(themesJson) || [] } catch (e) { themes = [] }
                }
                onPluginsJsonChanged: {
                    try { plugins = JSON.parse(pluginsJson) || [] } catch (e) { plugins = [] }
                }
                onShortcutsJsonChanged: {
                    try { shortcuts = JSON.parse(shortcutsJson) || [] } catch (e) { shortcuts = [] }
                }
                onCfgJsonChanged: {
                    try {
                        var c = JSON.parse(cfgJson)
                        if (c) cfg = c
                    } catch (e) {}
                }
                onOpenReqSeqChanged: {
                    if (openReqSeq > 0) {
                        root.selectTab(4)
                    }
                }

                Rectangle {
                    id: subTabBar
                    x: 12
                    y: 12
                    width: parent.width - 24
                    height: 24
                    radius: 4
                    border.width: 0
                    color: capSet.bgTrack

                    Row {
                        anchors.fill: parent
                        anchors.margins: 2
                        spacing: 2
                        Repeater {
                            model: ["Themes", "Plugins"]
                            Rectangle {
                                readonly property bool active: capSet.subTab === index
                                width: (subTabBar.width - 6) / 2
                                height: subTabBar.height - 4
                                radius: 3
                                border.width: 0
                                color: active ? capSet.bgActive : (maSub.containsMouse ? capSet.bgHover : "transparent")
                                Text {
                                    anchors.centerIn: parent
                                    text: modelData
                                    color: active ? capSet.txtPri : capSet.txtSec
                                    font.pixelSize: 11
                                    font.weight: active ? Font.DemiBold : Font.Normal
                                }
                                MouseArea {
                                    id: maSub
                                    anchors.fill: parent
                                    hoverEnabled: true
                                    cursorShape: Qt.PointingHandCursor
                                    onClicked: capSet.subTab = index
                                }
                            }
                        }
                    }
                }

                Rectangle {
                    id: updateBanner
                    visible: !!(capSet.cfg.update_available && capSet.cfg.update_available.length > 0)
                    x: 12
                    y: 42
                    width: parent.width - 24
                    height: 30
                    radius: 4
                    border.width: 0
                    color: capSet.bgActive

                    Text {
                        x: 10
                        anchors.verticalCenter: parent.verticalCenter
                        text: "Captify " + (capSet.cfg.update_available || "") + " is out"
                        color: capSet.txtPri
                        font.pixelSize: 11
                        font.weight: Font.Medium
                    }

                    Rectangle {
                        anchors.right: parent.right
                        anchors.rightMargin: 6
                        anchors.verticalCenter: parent.verticalCenter
                        width: 62
                        height: 20
                        radius: 4
                        border.width: 0
                        color: maUpdNow.containsMouse ? Qt.lighter(capSet.accCol, 1.08) : capSet.accCol
                        Text {
                            anchors.centerIn: parent
                            text: "Update"
                            color: capSet.accInk
                            font.pixelSize: 11
                            font.weight: Font.DemiBold
                        }
                        MouseArea {
                            id: maUpdNow
                            anchors.fill: parent
                            hoverEnabled: true
                            cursorShape: Qt.PointingHandCursor
                            onClicked: capSet.sendAct("update_captify")
                        }
                    }
                }

                Item {
                    x: 12
                    y: updateBanner.visible ? 78 : 44
                    width: parent.width - 24
                    height: parent.height - (updateBanner.visible ? 114 : 80)

                    Item {
                        anchors.fill: parent
                        visible: capSet.subTab === 0

                        ListView {
                            id: themeList
                            anchors.top: parent.top
                            anchors.left: parent.left
                            anchors.right: parent.right
                            anchors.bottom: themeFoot.top
                            anchors.bottomMargin: 8
                            clip: true
                            spacing: 0
                            model: capSet.themes
                            delegate: Item {
                                width: themeList.width
                                height: 48
                                property bool isAct: (capSet.cfg.active_theme || "") === modelData.id

                                Rectangle {
                                    anchors.fill: parent
                                    anchors.topMargin: 1
                                    anchors.bottomMargin: 1
                                    radius: 4
                                    border.width: 0
                                    color: isAct ? capSet.bgActive : (maTh.containsMouse ? capSet.bgHover : "transparent")
                                }

                                Row {
                                    x: 8
                                    anchors.verticalCenter: parent.verticalCenter
                                    spacing: 3
                                    Rectangle { width: 10; height: 18; radius: 2; border.width: 1; border.color: Qt.rgba(1, 1, 1, 0.14); color: modelData.bg || "#18181b" }
                                    Rectangle { width: 10; height: 18; radius: 2; border.width: 1; border.color: Qt.rgba(1, 1, 1, 0.14); color: modelData.surface || "#27272a" }
                                    Rectangle { width: 10; height: 18; radius: 2; border.width: 1; border.color: Qt.rgba(1, 1, 1, 0.14); color: modelData.card || "#3f3f46" }
                                    Rectangle { width: 10; height: 18; radius: 2; border.width: 1; border.color: Qt.rgba(1, 1, 1, 0.14); color: modelData.accent || "#00c1cd" }
                                }

                                Column {
                                    x: 68
                                    anchors.verticalCenter: parent.verticalCenter
                                    width: parent.width - 144
                                    spacing: 1
                                    Text {
                                        width: parent.width
                                        elide: Text.ElideRight
                                        text: modelData.name || modelData.id
                                        color: capSet.txtPri
                                        font.pixelSize: 12
                                        font.weight: isAct ? Font.DemiBold : Font.Normal
                                    }
                                    Text {
                                        width: parent.width
                                        elide: Text.ElideRight
                                        text: (modelData.author || "Community") + "  •  " + modelData.id + ".css"
                                        color: capSet.txtSec
                                        font.pixelSize: 10
                                    }
                                }

                                Rectangle {
                                    anchors.right: parent.right
                                    anchors.rightMargin: 8
                                    anchors.verticalCenter: parent.verticalCenter
                                    width: 58
                                    height: 22
                                    radius: 4
                                    border.width: 0
                                    color: isAct ? capSet.accCol : capSet.bgTrack
                                    Text {
                                        anchors.centerIn: parent
                                        text: isAct ? "Active" : "Apply"
                                        color: isAct ? capSet.accInk : capSet.txtPri
                                        font.pixelSize: 11
                                        font.weight: Font.Medium
                                    }
                                }

                                Rectangle {
                                    anchors.bottom: parent.bottom
                                    anchors.left: parent.left
                                    anchors.right: parent.right
                                    height: 1
                                    visible: index < capSet.themes.length - 1
                                    color: capSet.hairline
                                }

                                MouseArea {
                                    id: maTh
                                    anchors.fill: parent
                                    hoverEnabled: true
                                    cursorShape: Qt.PointingHandCursor
                                    onClicked: capSet.setCfgNow("apply_theme:" + modelData.id, "active_theme", modelData.id)
                                }
                            }
                        }

                        Row {
                            id: themeFoot
                            anchors.bottom: parent.bottom
                            anchors.left: parent.left
                            spacing: 6
                            Rectangle {
                                width: 140; height: 26; radius: 4; border.width: 0
                                color: maOtf.containsMouse ? capSet.bgActive : capSet.bgTrack
                                Text { anchors.centerIn: parent; text: "Open Themes Folder"; color: capSet.txtPri; font.pixelSize: 11 }
                                MouseArea { id: maOtf; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: capSet.sendAct("open_folder:themes") }
                            }
                            Rectangle {
                                width: 72; height: 26; radius: 4; border.width: 0
                                color: maRtf.containsMouse ? capSet.bgActive : capSet.bgTrack
                                Text { anchors.centerIn: parent; text: "Reload"; color: capSet.txtPri; font.pixelSize: 11 }
                                MouseArea { id: maRtf; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: capSet.sendAct("reload_all") }
                            }
                        }
                    }

                    Item {
                        anchors.fill: parent
                        visible: capSet.subTab === 1

                        ListView {
                            id: pluginList
                            anchors.top: parent.top
                            anchors.left: parent.left
                            anchors.right: parent.right
                            anchors.bottom: pluginFoot.top
                            anchors.bottomMargin: 8
                            clip: true
                            spacing: 0
                            model: capSet.plugins
                            delegate: Item {
                                width: pluginList.width
                                height: 58

                                Column {
                                    x: 6
                                    anchors.verticalCenter: parent.verticalCenter
                                    width: parent.width - (modelData.command ? 118 : 66)
                                    spacing: 2
                                    Text {
                                        width: parent.width
                                        elide: Text.ElideRight
                                        text: modelData.name + "  •  by " + (modelData.author || "zlopiq")
                                        color: capSet.txtPri
                                        font.pixelSize: 12
                                        font.weight: Font.Medium
                                    }
                                    Text {
                                        width: parent.width
                                        wrapMode: Text.WordWrap
                                        maximumLineCount: 2
                                        elide: Text.ElideRight
                                        text: modelData.description || (modelData.id + ".js")
                                        color: capSet.txtSec
                                        font.pixelSize: 10
                                    }
                                }

                                Rectangle {
                                    visible: !!modelData.command
                                    anchors.right: togPl.left
                                    anchors.rightMargin: 6
                                    anchors.verticalCenter: parent.verticalCenter
                                    width: 44
                                    height: 22
                                    radius: 4
                                    border.width: 0
                                    color: maRun.containsMouse ? capSet.bgActive : capSet.bgTrack
                                    Text { anchors.centerIn: parent; text: "Run"; color: capSet.txtPri; font.pixelSize: 11 }
                                    MouseArea { id: maRun; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: capSet.sendAct("run_plugin:" + modelData.id) }
                                }

                                Rectangle {
                                    id: togPl
                                    anchors.right: parent.right
                                    anchors.rightMargin: 6
                                    anchors.verticalCenter: parent.verticalCenter
                                    width: 34
                                    height: 18
                                    radius: 9
                                    border.width: 0
                                    color: modelData.enabled ? capSet.accCol : capSet.bgTrack
                                    Behavior on color { ColorAnimation { duration: 100 } }
                                    Rectangle {
                                        width: 14
                                        height: 14
                                        radius: 7
                                        y: 2
                                        x: modelData.enabled ? 18 : 2
                                        color: modelData.enabled ? capSet.accInk : capSet.txtSec
                                        Behavior on x { NumberAnimation { duration: 100; easing.type: Easing.OutCubic } }
                                    }
                                    MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: capSet.togglePluginNow(modelData.id) }
                                }

                                Rectangle {
                                    anchors.bottom: parent.bottom
                                    anchors.left: parent.left
                                    anchors.right: parent.right
                                    height: 1
                                    visible: index < capSet.plugins.length - 1
                                    color: capSet.hairline
                                }
                            }
                        }

                        Row {
                            id: pluginFoot
                            anchors.bottom: parent.bottom
                            anchors.left: parent.left
                            spacing: 6
                            Rectangle {
                                width: 140; height: 26; radius: 4; border.width: 0
                                color: maOpf.containsMouse ? capSet.bgActive : capSet.bgTrack
                                Text { anchors.centerIn: parent; text: "Open Plugins Folder"; color: capSet.txtPri; font.pixelSize: 11 }
                                MouseArea { id: maOpf; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: capSet.sendAct("open_folder:plugins") }
                            }
                            Rectangle {
                                width: 72; height: 26; radius: 4; border.width: 0
                                color: maRpf.containsMouse ? capSet.bgActive : capSet.bgTrack
                                Text { anchors.centerIn: parent; text: "Reload"; color: capSet.txtPri; font.pixelSize: 11 }
                                MouseArea { id: maRpf; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: capSet.sendAct("reload_all") }
                            }
                        }
                    }

                }

                Rectangle {
                    anchors.bottom: parent.bottom
                    anchors.left: parent.left
                    anchors.right: parent.right
                    height: 28
                    color: capSet.bgTrack
                    Rectangle { anchors.top: parent.top; anchors.left: parent.left; anchors.right: parent.right; height: 1; color: capSet.hairline }
                    Text {
                        anchors.fill: parent
                        anchors.leftMargin: 12
                        anchors.rightMargin: 12
                        verticalAlignment: Text.AlignVCenter
                        elide: Text.ElideRight
                        text: capSet.statusText
                        color: capSet.txtSec
                        font.pixelSize: 11
                    }
                }
            }
        }
        Row {
            id: buttonRow
            layoutDirection: LVSystemInfo.isWin ? Qt.LeftToRight : Qt.RightToLeft
            spacing: 8
            width: parent.width

            LVButton {
                anchors.verticalCenter: parent.verticalCenter
                primary: true
                text: i18n.tr("save")
                height: 28
                width: (parent.width - parent.spacing) / 2
                onClicked: {
                    root.saveAndClose()
                }
            }
            LVButton {
                anchors.verticalCenter: parent.verticalCenter
                text: i18n.tr("cancel")
                height: 28
                width: (parent.width - parent.spacing) / 2
                onClicked: {
                    root.close()
                }
            }
        }
    }
    Component {
        id: moveAgencyLoadingComp
        LVLoadingDialog {
            finished: settingViewModel.moveAgencyProgress >= 1.0
            loadingText: i18n.tr("pc_migrating") + Math.round(settingViewModel.moveAgencyProgress * 100) + "%)"
            onAbort: {
                settingViewModel.cancelMoveAgencyFile()
                doClose()
            }
            onFinishedChanged: {
                if (finished) {
                    doClose()
                }
            }
        }
    }

    Component {
        id: moveRemuxLoadingComp
        LVLoadingDialog {
            finished: settingViewModel.moveRemuxProgress >= 1.0
            loadingText: i18n.tr("pc_migrating") + Math.round(settingViewModel.moveRemuxProgress * 100) + "%)"
            onAbort: {
                settingViewModel.cancelMoveRemuxFile()
                doClose()
            }
            onFinishedChanged: {
                if (finished) {
                    doClose()
                }
            }
        }
    }

    Shortcut {
        sequences: ["return", "enter"]

        onActivated: {
            root.saveAndClose()
        }
    }
}
