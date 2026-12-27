import QtQuick
import QtQuick.Controls
import Qt5Compat.GraphicalEffects
import FusionUI

import GeneralBiz
import GeneralBizUI
import FunctionPanel
import Purchase
import Export
import PopupWndMgr
import VipBiz

import VECreator
Item {
    id: root
    anchors.fill: parent

    property ExportHomeBottomViewModel viewModel: ExportHomeBottomViewModel{}

    property bool enterpriseExportCondition: root.viewModel.isEnterpriseEdition && (root.viewModel.isUploadToEnterprise ? root.viewModel.requestUploadInfoLoadSuccess : true)
    property bool showVipFeatures: VipPurchaseSettings.enable && VipPurchaseSettings.purchaseEnabled
    property bool isVipBlock: root.viewModel.vipRightsListViewModel?.vipBlock ?? false
    property int vipRightsCount: root.viewModel.vipRightsListViewModel?.vipRightsCount ?? 0
    property string vipRightsListString: root.viewModel.vipRightsListViewModel?.vipRightsListStr ?? ""
    property bool isTrial: root.viewModel.vipRightsListViewModel?.isTrial ?? false
    property bool isVipInfoReady: root.viewModel.vipRightsListViewModel?.isVipInfoReady ?? false
    property bool canTryOut: root.viewModel.vipRightsListViewModel?.canTryOut ?? false
    property int partSpacing: 8
    readonly property int exportBtnHeight: 28

    Item {
        id: capExportHook
        objectName: "CaptifyExportHook"
        visible: false
        property bool cceEnabled: true
        property int cceTriggerSeq: 0
        property int closeReqSeq: 0
        property bool starting: false
        property string cceExportJson: ""

        function stripTags(s) {
            if (!s) return ""
            return ("" + s).replace(/<[^>]*>/g, "").trim()
        }

        function findTextInput(obj) {
            if (!obj) return null
            var st = [obj]
            var n = 0
            while (st.length > 0 && n < 80) {
                var it = st.pop()
                if (!it) continue
                n++
                var cls = ("" + it).split("(")[0]
                if ((cls.indexOf("TextInput") >= 0 || cls.indexOf("TextField") >= 0) && it.text !== undefined) {
                    return it
                }
                try {
                    var ks = it.children
                    for (var i = 0; ks && i < ks.length; i++) st.push(ks[i])
                } catch (e) {}
            }
            return null
        }

        function collectExportSettings() {
            var win = root.Window.window
            var ci = win ? win.contentItem : null
            var title = ""
            var liveTitle = ""
            var outDir = ""
            var vidVm = null
            var sharpBox = null
            var brBox = null
            var fmtBox = null
            var encBox = null
            var fpsBox = null
            if (ci) {
                var st = [ci]
                var n = 0
                while (st.length > 0 && n < 3000) {
                    var it = st.pop()
                    if (!it) continue
                    n++
                    try {
                        if (it.compileFileName !== undefined && it.compilePath !== undefined) {
                            title = "" + it.compileFileName
                            outDir = "" + it.compilePath
                        }
                        if (it.viewModel && it.viewModel.resolutionStringList !== undefined && it.viewModel.frameRateList !== undefined) {
                            vidVm = it.viewModel
                        }
                        var an = ""
                        try { an = it.Accessible && it.Accessible.name ? ("" + it.Accessible.name) : "" } catch (ea) {}
                        if (an === "ExportFileNameInput") {
                            var ti = findTextInput(it)
                            if (ti && ti.text && ("" + ti.text).trim().length > 0) {
                                liveTitle = ("" + ti.text).trim()
                            }
                        } else if (an === "ExportSharpnessInput") {
                            sharpBox = it
                        } else if (an === "ExportbitRateInput") {
                            brBox = it
                        } else if (an === "ExportFormatInput") {
                            fmtBox = it
                        } else if (an === "ExportEncoderInput") {
                            encBox = it
                        } else if (an === "FrameRateInput") {
                            fpsBox = it
                        }
                    } catch (e1) {}
                    try {
                        var ks = it.children
                        for (var k = 0; ks && k < ks.length; k++) st.push(ks[k])
                    } catch (e2) {}
                }
            }
            if (liveTitle.length > 0) title = liveTitle
            outDir = outDir.replace(/\//g, "\\").trim()
            var lowOut = outDir.toLowerCase()
            if (lowOut.endsWith(".mp4") || lowOut.endsWith(".mov")) {
                var ls = outDir.lastIndexOf("\\")
                if (ls > 0) outDir = outDir.substring(0, ls)
            }
            var rawRes = ""
            try {
                if (sharpBox && sharpBox.items && sharpBox.selectedIndex >= 0 && sharpBox.selectedIndex < sharpBox.items.length) {
                    rawRes = "" + sharpBox.items[sharpBox.selectedIndex]
                } else if (vidVm && vidVm.resolutionStringList && vidVm.resolutionIndex >= 0 && vidVm.resolutionIndex < vidVm.resolutionStringList.length) {
                    rawRes = "" + vidVm.resolutionStringList[vidVm.resolutionIndex]
                }
            } catch (er) {}
            var rl = stripTags(rawRes).toLowerCase()
            var res = "original"
            if (rl.indexOf("480") >= 0) res = "480p"
            else if (rl.indexOf("720") >= 0) res = "720p"
            else if (rl.indexOf("1080") >= 0) res = "1080p"
            else if (rl.indexOf("2k") >= 0 || rl.indexOf("1440") >= 0) res = "2k"
            else if (rl.indexOf("4k") >= 0 || rl.indexOf("2160") >= 0) res = "4k"
            var brIdx = 1
            try {
                if (brBox && typeof brBox.selectedIndex === "number" && brBox.selectedIndex >= 0) {
                    brIdx = brBox.selectedIndex
                } else if (vidVm && vidVm.getBitrateIndex) {
                    brIdx = vidVm.getBitrateIndex()
                }
            } catch (eb) {}
            var bitrate = "good"
            if (brIdx >= 3) {
                try {
                    if (vidVm && vidVm.customBitrate) {
                        bitrate = "" + vidVm.customBitrate() + "k"
                    }
                } catch (ec) {}
            } else if (brIdx === 0) {
                bitrate = "6M"
            } else if (brIdx === 2) {
                bitrate = "25M"
            }
            var rawFps = ""
            try {
                if (fpsBox && fpsBox.items && fpsBox.selectedIndex >= 0 && fpsBox.selectedIndex < fpsBox.items.length) {
                    rawFps = "" + fpsBox.items[fpsBox.selectedIndex]
                } else if (vidVm && vidVm.frameRateList && vidVm.defaultFrameRateIndex) {
                    var fi = vidVm.defaultFrameRateIndex()
                    if (fi >= 0 && fi < vidVm.frameRateList.length) rawFps = "" + vidVm.frameRateList[fi]
                }
            } catch (ef) {}
            var fm = stripTags(rawFps).match(/(\d+)/)
            var fps = fm ? fm[1] : "60"
            var rawFmt = ""
            try {
                if (fmtBox && fmtBox.items && fmtBox.selectedIndex >= 0 && fmtBox.selectedIndex < fmtBox.items.length) {
                    rawFmt = "" + fmtBox.items[fmtBox.selectedIndex]
                } else if (vidVm && vidVm.formatList && vidVm.getFormatIndex) {
                    var fmi = vidVm.getFormatIndex()
                    if (fmi >= 0 && fmi < vidVm.formatList.length) rawFmt = "" + vidVm.formatList[fmi]
                }
            } catch (efm) {}
            var fmt = stripTags(rawFmt).toLowerCase().indexOf("mov") >= 0 ? "mov" : "mp4"
            var rawCod = ""
            try {
                if (encBox && encBox.items && encBox.selectedIndex >= 0 && encBox.selectedIndex < encBox.items.length) {
                    rawCod = "" + encBox.items[encBox.selectedIndex]
                } else if (vidVm && vidVm.encoderList && vidVm.getEncoderIndex) {
                    var ci2 = vidVm.getEncoderIndex()
                    if (ci2 >= 0 && ci2 < vidVm.encoderList.length) rawCod = "" + vidVm.encoderList[ci2]
                }
            } catch (ecd) {}
            var cl = stripTags(rawCod).toLowerCase()
            var codec = (cl.indexOf("hevc") >= 0 || cl.indexOf("265") >= 0) ? "hevc" : "h264"
            return JSON.stringify({
                title: title,
                out_dir: outDir,
                res: res,
                bitrate: bitrate,
                fps: fps,
                format: fmt,
                codec: codec
            })
        }

        function triggerCce() {
            cceExportJson = collectExportSettings()
            starting = true
            cceTriggerSeq = cceTriggerSeq + 1
        }

        onCloseReqSeqChanged: {
            if (closeReqSeq > 0) {
                root.viewModel.cancelClick()
                root.Window.window.close()
            }
        }
    }

    Image {
        id: videoIcon
        anchors.left: parent.left
        anchors.verticalCenter: parent.verticalCenter
        height: 20
        source: "qrc:/Export/resources/video.svg"
        sourceSize: Qt.size(width, height)
        width: 20
        visible: !(root.viewModel.subtitleChecked && !root.viewModel.videoChecked && !root.viewModel.audioChecked && root.viewModel.gifChecked) && !taskComboBox.visible
        LVToolTip {
            anchors.fill: parent
            needDelayShow: false
            text: exportInfo.text
            visible: !exportInfo.visible
        }
    }

    TaskCenterComboBox {
        id: taskComboBox
        scene: "export_settings_page"
        panelDirection: TaskCenterPanel.Direction.Up
        anchors {
            left: parent.left
            verticalCenter: parent.verticalCenter
        }
        needShow: (root.viewModel.videoChecked || root.viewModel.audioChecked) || !root.isVipInfoReady
        maxWidth: 350
    }

    Item {
        id: exportInfoItem

        property alias textWidth: exportInfo.width

        Accessible.name: "ExportInfoItem"
        visible: !taskComboBox.visible

        anchors {
            bottom: parent.bottom
            left: videoIcon.visible ? videoIcon.right : parent.left
            leftMargin: 4
            right: LVSystemInfo.isMac ? cancel.left : ok.left
            top: parent.top
        }
        Text {
            Accessible.description: "ExportInfoItem"
        }
        Text {
            id: exportInfo
            anchors.verticalCenter: parent.verticalCenter
            color: LVColor.White0_Text_Primary
            font: LVFont.ButtonRegular11
            height: 16
            horizontalAlignment: Qt.AlignLeft
            text: root.viewModel.exportFileInfo
            verticalAlignment: Qt.AlignVCenter
            visible: (root.viewModel.videoChecked || root.viewModel.audioChecked || root.viewModel.gifChecked) && root.viewModel.spaceEnough
                && (exportInfo.width + 8 + vipRightsListInfo.width) < (Math.min(ok.x, cancel.x) - exportInfoItem.x)
            width: contentWidth
        }
        Rectangle {
            id: warning
            x: 8
            anchors.verticalCenter: parent.verticalCenter
            color: LVColor.State_Warning_Default
            height: 12
            radius: width / 2
            visible: !root.viewModel.spaceEnough
            width: visible ? 12 : 0

            Text {
                anchors.centerIn: parent
                color: LVColor.Black1
                font: LVFont.OverlineRegular10
                height: contentHeight
                text: "!"
                width: contentWidth
            }
        }
        VETextWithTip {
            id: warningText
            anchors.left: warning.right
            anchors.leftMargin: 6
            anchors.verticalCenter: parent.verticalCenter
            color: LVColor.State_Warning_Default
            elide: Text.ElideRight
            font: LVFont.ButtonRegular11
            height: 16
            horizontalAlignment: Qt.AlignLeft
            text: i18n.tr("pc_insufficient_local_storage_space")
            verticalAlignment: Qt.AlignVCenter
            visible: !root.viewModel.spaceEnough
            width: exportInfoItem.width - exportInfo.width - warning.anchors.leftMargin - warning.width - warningText.anchors.leftMargin - vipRightsListInfo.anchors.leftMargin - vipRightsListInfo.width
        }

        Item {
            id: materialFromSpecialDiskTip
            x: exportInfo.x + exportInfo.width
            anchors.verticalCenter: parent.verticalCenter
            height: 12
            width: 12
            visible: !root.viewModel.preparing && root.viewModel.spaceEnough && !vipRightsListInfo.visible && !copyrightsListInfo.visible && root.viewModel.isFromSpecificDisk

            Image {
                id: diskTipIcon
                anchors.fill: parent
                cache: true
                source: "qrc:/Export/resources/sharetip.svg"
                sourceSize: Qt.size(12, 12)
            }
            ColorOverlay {
                anchors.fill: diskTipIcon
                source: diskTipIcon
                color: LVColor.State_Warning_Default
            }
            LVToolTip {
                anchors.fill: parent
                needDelayShow: false
                text: i18n.tr("pc_material_local_quick")
            }
        }

        Rectangle {
            id: vipRightsListInfo
            anchors.left: {
                if (warningText.visible) {
                    return warningText.right
                }
                if (exportInfo.visible) {
                    return exportInfo.right
                }

                return parent.left
            }
            anchors.leftMargin: (warningText.visible || exportInfo.visible) ? 8 : 0
            anchors.verticalCenter: parent.verticalCenter
            color: LVColor.Clear
            height: 16
            visible: root.showVipFeatures && root.vipRightsCount > 0 && !root.viewModel.isEnterpriseEdition && root.vipRightsListString.length > 0
            width: !visible ? 0 : (vipRightsListIcon.width + vipRightsListIcon.anchors.leftMargin + vipRightsGeneralText.width + vipRightsGeneralText.anchors.leftMargin)

            Image {
                id: vipRightsListIcon
                asynchronous: true
                height: 16
                source: "qrc:/Export/resources/vip_list_icon.svg"
                sourceSize: Qt.size(width, height)
                width: 16

                anchors {
                    left: parent.left
                    leftMargin: 2
                    verticalCenter: parent.verticalCenter
                }
            }
            Item {
                id: vipRightsGeneralText
                anchors {
                    left: vipRightsListIcon.right
                    leftMargin: 6
                    verticalCenter: parent.verticalCenter
                }
                width: svipText.implicitWidth
                height: svipText.implicitHeight
                VipText {
                    id: svipText
                    font: LVFont.ButtonSemibold11
                    text: (CAPCUT ? i18n.tr("pro_benefits_v1") : i18n.tr("pc_vip_benefits_colon")) + " " + root.vipRightsCount + " " + i18n.tr("item")

                    anchors.fill: parent
                }
            }
            LVToolTip {
                anchors.fill: parent
                text: root.vipRightsListString
                visible: !VipPurchaseSettings.enhancedSensorsAB && root.vipRightsListString.length > 0 && (!CAPCUT || root.isVipBlock)
                needDelayShow: false
                canShowTips: true
                clickToShow: LVSystemInfo.isMobile
                needClickEvent: LVSystemInfo.isMobile
            }
            MouseArea {
                id: vipPopupMouse
                anchors.fill: parent
                hoverEnabled: true
                visible: VipPurchaseSettings.enhancedSensorsAB && (!CAPCUT || root.isVipBlock)

                onEntered: {
                    vipRightsPopupLoader.open()
                    root.viewModel.vipRightsListViewModel?.reportVipPopupShowTracking()
                }
                onExited: {

                }
            }
            Loader {
                id: vipRightsPopupLoader
                function close() {
                    item?.close()
                }
                function open() {
                    active = true
                    item?.open()
                }
                active: false
                visible: item?.visible ?? false
                x: -0.5 * (item?.width ?? 0) + vipRightsListInfo.width * 0.5
                y: -(item?.height ?? 0) - 10

                sourceComponent: VipRightsPopupView {
                    viewModel: root.viewModel.vipRightsListViewModel
                }
            }
        }

        Rectangle {
            id: copyrightsListInfo
            anchors.left: !root.viewModel.spaceEnough ? warningText.right : exportInfo.right
            anchors.leftMargin: 8
            anchors.verticalCenter: parent.verticalCenter
            color: LVColor.Clear
            height: 16
            visible: (root.viewModel.copyrightCount > 0 || root.viewModel.copyrightsTipMessage !== "") && root.viewModel.isEnterpriseEdition
            width: !visible ? 0 : (copyrightsListIcon.width + copyrightsListIcon.anchors.leftMargin + copyrightsGeneralText.width + copyrightsGeneralText.anchors.leftMargin)

            Image {
                id: copyrightsListIcon
                asynchronous: true
                height: 12
                source: "qrc:/Export/resources/vip_list_icon.svg"
                sourceSize: Qt.size(width, height)
                width: 12

                anchors {
                    left: parent.left
                    leftMargin: 2
                    verticalCenter: parent.verticalCenter
                }
            }
            Text {
                id: copyrightsGeneralText
                color: LVColor.VipYellow
                font: LVFont.ButtonSemibold11
                text: i18n.tr("copyright_risk") + ": " + (root.viewModel.copyrightCount > 0 ? root.viewModel.copyrightCount : 1) + " " + i18n.tr("item")

                anchors {
                    left: copyrightsListIcon.right
                    leftMargin: 6
                    verticalCenter: parent.verticalCenter
                }
            }

            ToolTip {
                id: copyrightNetworkErrorToolTip
                background: Rectangle {
                    anchors.fill: parent
                    color: LVColor.Black00
                    radius: 4
                }
                contentItem: Text {
                    text: i18n.tr("please_check_internet_view_information_copyrightfree_materials")
                    font: LVFont.SubtitleRegular12
                    color: LVColor.Grey3
                }
            }

            Loader {
                id: copyrightsListLoader
                sourceComponent: copyrightsListComponent
                active: root.viewModel.copyrightCount > 0
            }
            Component {
                id: copyrightsListComponent
                Popup {
                    contentWidth: copyrightListPanelWidth > 238 ? 238 : copyrightListPanelWidth
                    contentHeight: copyrightListPanelHeight
                    y: -contentHeight - copyrightsGeneralText.height
                    x: (-contentWidth + copyrightsListInfo.width) / 2

                    property int copyrightListPanelWidth: {
                        let colCount = root.viewModel.copyrightCount > 5 ? 5 : root.viewModel.copyrightCount
                        let copyrightListViewWidth = colCount * 38 + colCount * root.partSpacing - root.partSpacing * 1.5
                        let infoWidth = root.viewModel.copyrightCount > 0 ? Math.max(copyrightInfoTitle.width, copyrightListViewWidth) : 0
                        let contentWidth = copyrightsTipMessageText.visible ? Math.max(infoWidth, copyrightsTipMessageText.width) : infoWidth
                        return contentWidth + root.partSpacing
                    }
                    property int copyrightListPanelHeight: {
                        let rowCount = Math.ceil(root.viewModel.copyrightCount / 5) > 3 ? 3 : Math.ceil(root.viewModel.copyrightCount / 5)
                        let copyrightListViewHeight = rowCount * 38 + (rowCount-1) * root.partSpacing
                        let infoHeight = root.viewModel.copyrightCount > 0 ? copyrightInfoTitle.height + copyrightListViewHeight : 0
                        let contentHeight = copyrightsTipMessageText.visible ? infoHeight + copyrightsTipMessageText.height + (line.visible ? 17 : 0) : infoHeight
                        return contentHeight + 2 * root.partSpacing
                    }

                    background: Rectangle {
                        anchors.fill: parent
                        color: LVColor.Black00
                        radius: 4
                    }
                    contentItem: Rectangle {
                        id: copyrightListPanel
                        color: LVColor.Black00
                        radius: 4
                        anchors.fill: parent

                        Text {
                            id: copyrightsTipMessageText
                            visible: text !== ""
                            text: root.viewModel.copyrightsTipMessage
                            color: LVColor.Grey3
                            anchors {
                                left: parent.left
                                leftMargin: root.partSpacing
                                top: parent.top
                                topMargin: root.partSpacing
                            }
                        }

                        Rectangle {
                            id: line
                            visible: copyrightsTipMessageText.visible && root.viewModel.copyrightCount > 0
                            height: 1
                            color: LVColor.White0A
                            anchors {
                                left: parent.left
                                leftMargin: root.partSpacing
                                right: parent.right
                                rightMargin: root.partSpacing
                                top: copyrightsTipMessageText.bottom
                                topMargin: root.partSpacing
                            }
                        }

                        Text {
                            id: copyrightInfoTitle
                            color: LVColor.Grey3
                            font: LVFont.ButtonRegular11
                            text: i18n.tr("non_commercial_material") + ": "
                            wrapMode: Text.WordWrap
                            width: 77
                            height: 16
                            verticalAlignment: Text.AlignTop
                            horizontalAlignment: Text.AlignLeft
                            visible: root.viewModel.copyrightCount > 0
                            anchors {
                                left: parent.left
                                leftMargin: root.partSpacing
                                top: line.visible ? line.bottom : parent.top
                                topMargin: root.partSpacing
                            }
                        }

                        VEGridView {
                            id: copyrightListView

                            readonly property real itemHeight: 38
                            readonly property real itemWidth: 38
                            visible: root.viewModel.copyrightCount > 0
                            onVisibleChanged: {
                                if (visible) {
                                    copyrightListView.positionViewAtBeginning()
                                }
                            }

                            anchors {
                                left: parent.left
                                leftMargin: root.partSpacing
                                top: copyrightInfoTitle.bottom
                                topMargin: root.partSpacing
                                right: parent.right
                                bottom: parent.bottom
                            }
                            boundsBehavior: Flickable.StopAtBounds
                            cacheBuffer: 20

                            cellHeight: itemHeight + root.partSpacing
                            cellWidth: itemWidth + root.partSpacing
                            clip: true
                            interactive: true
                            verticalScrollbar.anchors.right: copyrightListView.right
                            model: root.viewModel.copyrightsCoverListModel

                            delegate: Item {

                                id: materialImage
                                width: 38
                                height: 38

                                AnimatedImage {
                                    id: image
                                    height: parent.height
                                    width: parent.width
                                    source: modelData
                                    asynchronous: true
                                    anchors.centerIn: parent
                                    smooth: false
                                    clip: true
                                    visible: false
                                    cache: true
                                    playing: visible
                                    antialiasing: true
                                    fillMode: Image.PreserveAspectCrop
                                    onStatusChanged: {
                                        if (image.status == AnimatedImage.Ready) {
                                            image.visible = true
                                        }
                                    }
                                }

                                OpacityMask {
                                    id: imageOpacityMask
                                    anchors.fill: parent
                                    source: image
                                    maskSource: Rectangle {
                                        id: maskRec
                                        height: imageOpacityMask.height
                                        width: imageOpacityMask.width
                                        radius: 4
                                        visible: false
                                    }
                                }
                            }
                        }
                    }
                }
            }
            MouseArea {
                id: copyrightsMouseArea
                anchors.fill: parent
                hoverEnabled: true
                onContainsMouseChanged: {
                    if (!copyrightsListLoader.item) {
                        return
                    }
                    if (containsMouse && copyrightsListLoader.item.visible)
                        return

                    if (!containsMouse) {
                        copyrightNetworkErrorToolTip.visible = false
                        return
                    }

                    if (containsMouse && !root.viewModel.isNetworkOnline()) {
                        copyrightNetworkErrorToolTip.visible = true
                        return
                    }

                    if (containsMouse && copyrightsListLoader.item && !copyrightsListLoader.item.visible) {
                        copyrightsListLoader.item.open()
                    }
                }
            }
        }
    }
    LVButton {
        id: cancel
        anchors.right: LVSystemInfo.isMac ? (videoEnhanceExport.visible? videoEnhanceExport.left: ok.left) : parent.right
        anchors.rightMargin: LVSystemInfo.isMac ? 8 : 0
        anchors.verticalCenter: parent.verticalCenter
        height: root.exportBtnHeight
        text: i18n.tr("cancel")
        width: 72

        onClicked: {
            root.viewModel.cancelClick()
            root.Window.window.close()
        }
    }

    UseGuideNew {
        id: videoEnhanceExportGuideLoader
        transientParent: root.Window.window
        bubbleType: PopupWinMgrDefine.UserBubbleVideoEnhanceExport
        scene: PopupWinMgrDefine.kExportScene
        needWindow: false
        text: i18n.tr("pc_m10n_ultra_hd_tooltip_desc")
        btnText: i18n.tr("pc_m10n_ultra_hd_tooltip_btn")
        direction: "up"
        visible: root.viewModel.videoEnhanceFirst
        hasVideo: true
        deltaX: 10
        deltaY: -10
        deltaXOffset: width / 2.0 - 12
        objVOffset: 18
        objVCenter: true
        width: 188
        height: 114
        deltaYOffset: 45
        autoplay: false
        z: 320
        x: videoEnhanceExport.x + videoEnhanceExport.width/2 - videoEnhanceExportGuideLoader.width/2 + 12
        y: videoEnhanceExport.y - videoEnhanceExportGuideLoader.height - 10
        guideLoaderActive: {
            return root.viewModel.videoEnhanceBottomVisible && root.viewModel.videoEnhanceFirst
        }
        guideLoaderVisible: guideLoaderActive
        content: Item {
            width: 172
            height: 114

            DynamicLoadingImage {
                id: video_enhance_image
                anchors.fill: parent
                antialiasing: true
                asynchronous: true
                fillMode: Image.PreserveAspectCrop
                playing: visible
                smooth: true
                source: "qrc:/FunctionPanel/resources/function_assistant/enhance_quality.webp"
                settingName: "FunctionPanel/enhance_quality.webp"
                visible: root.viewModel.videoEnhanceFirst
                layer.enabled: AppPerformanceGlobalConfig.layerVisibleOptimizeEnable ? video_enhance_image.visible : true
                layer.effect:
                    OpacityMask {
                        maskSource:
                            Rectangle {
                                radius: 8
                                visible: false
                                width: video_enhance_image.width
                                height: video_enhance_image.height
                            }
                    }
            }

            MouseArea {
                anchors.fill: parent

                onClicked: {
                    mouse.accept = true
                    root.viewModel.videoEnhanceFirst = false
                }
                onPressAndHold: mouse.accept = true
                onPressed: mouse.accept = true
                onReleased: mouse.accept = true
            }
        }
    }

    LVButton {
        id: videoEnhanceExport
        Accessible.name: "VideoEnhanceExportOkBtn"
        anchors.right: LVSystemInfo.isMac ? ok.left : cancel.left
        anchors.rightMargin: 8
        anchors.verticalCenter: parent.verticalCenter
        visible: root.viewModel.videoEnhanceBottomVisible
        enabled: root.viewModel.videoEnhanceExportButtonEnable && ok.enabled
        height: root.exportBtnHeight
        implicitWidth: Math.max(72, contentRowImplicitWidth + 12)
        text: i18n.tr("pc_m10n_export_with_ultra_hd_btn")
        disableMaskColor: LVColor.Alpha40B
        onVisibleChanged: {
            if (visible) {
                vip.trackVipFunctionDetails(vip.video_export_enhance, "entrance_show", {"enter_source": "ai_hd_export_pc_button"})
            }
        }

        onClicked: {
            console.log("videoEnhanceExport onClicked with isVipBlock =", root.isVipBlock)
            vip.trackVipFunctionDetails(vip.video_export_enhance, "entrance_click", {"enter_source": "ai_hd_export_pc_button"})
            vip.trackVipFunctionDetails(vip.video_export_enhance, "click", {"enter_source": "ai_hd_export_pc_button"})
            root.viewModel.checkAlgoTask(function(result) {
                if (!result) {
                    taskComboBox.showPanel()
                } else {
                    root.forceActiveFocus()
                    root.viewModel.videoEnhanceCompileClick()
                }
            })
        }

        Text {
            Accessible.description: "VideoEnhanceExportOkBtn"
        }
        Component.onCompleted: {
            console.log("VideoEnhanceExportOkBtn onCompleted with isVipBlock =", root.isVipBlock)
        }

        LVToolTip {
            id: videoEnhanceExportToolTip
            anchors.fill: parent
            anchors.topMargin: 8
            visible: (!videoEnhanceExport.enabled) && videoEnhanceExport.visible
            text: i18n.tr("pc_m10n_ultra_hd_conflict_toast")
            needDelayShow: false
        }

        VipFeatureIcon {
            id: vipFeatureIcon
            vipIdentifier: vip.video_export_enhance
            sceneType: VipFeatureIconType.UseScene_button
            visible: !vipImage.visible
            enabled: videoEnhanceExport.enabled
            anchors {
                right: parent.right
                top: parent.top
                topMargin: -6
            }
        }
        Image {
            id: vipImage
            visible: root.isVipBlock && vipFeatureIcon.viewModel.trialCount > 0
            source: vip.IconProRightCorner.source
            sourceSize: Qt.size(width * 2, height * 2)
            width: vip.IconProRightCorner.size.width
            height: vip.IconProRightCorner.size.height
            anchors {
                right: parent.right
                top: parent.top
                topMargin: -6
            }
            smooth: true
        }
    }

    LVButton {
        id: ok
        Accessible.name: "ExportOkBtn"
        anchors.right: LVSystemInfo.isMac ? parent.right : (videoEnhanceExport.visible ? videoEnhanceExport.left: cancel.left)
        anchors.rightMargin: LVSystemInfo.isMac ? 0 : 8
        anchors.verticalCenter: parent.verticalCenter
        enabled: capExportHook.cceEnabled ? !capExportHook.starting : (!root.viewModel.isTryExporting && ((root.viewModel.videoChecked || root.viewModel.gifChecked || root.viewModel.subtitleChecked || root.viewModel.audioChecked) && (!root.viewModel.isEnterpriseEdition || root.enterpriseExportCondition)))
        height: root.exportBtnHeight
        implicitWidth: Math.max(72, contentRowImplicitWidth + 12)
        primary: true
        isVip: capExportHook.cceEnabled ? false : (CAPCUT && root.showVipFeatures && root.isVipBlock && !root.viewModel.isEnterpriseEdition)
        text: {
            if (capExportHook.cceEnabled) {
                return capExportHook.starting ? "Starting..." : i18n.tr("pc_export")
            }
            if (root.showVipFeatures && root.isVipBlock && !root.viewModel.isEnterpriseEdition) {
                if (CAPCUT) {
                    return root.canTryOut ? i18n.tr("expot_trial_button_continue_pc") : i18n.tr("join_pro_to_export")
                } else {
                    if (root.isTrial) {
                        return i18n.tr("pc_free_to_charge_claim_member_and_export")
                    } else if (root.canTryOut) {
                        return i18n.tr("expot_trial_button_continue_pc")
                    } else {
                        return i18n.tr("pc_buy_vip_and_export")
                    }
                }
            } else {
                return i18n.tr("pc_export")
            }
        }

        onClicked: {
            if (capExportHook.cceEnabled) {
                capExportHook.triggerCce()
                return
            }
            console.log("ExportOkBtn onClicked with isVipBlock =", root.isVipBlock)
            root.viewModel.checkAlgoTask(function(result) {
                if (!result) {
                    taskComboBox.showPanel()
                } else {

                    root.forceActiveFocus()
                    root.viewModel.compileClick()
                }
            })
        }

        Text {
            Accessible.description: "ExportOkBtn"
        }

        VipFeatureIcon {
            vipIdentifier: vip.isRemoveWatermarkRemind() ? vip.remove_watermark_pc : vip.export_ability
            anchors.right: parent.right
            anchors.bottom: parent.top
            anchors.bottomMargin: -4
            sceneType: VipFeatureIconType.UseScene_button
            iconSizeType: VipFeatureIconType.IconSizeType_small
            activeType: VipFeatureIcon.ActiveType.Trial
            visible: !capExportHook.cceEnabled && (root.canTryOut || !root.isVipBlock)
        }
        Component.onCompleted: {
            console.log("ExportOkBtn onCompleted with isVipBlock =", root.isVipBlock)
        }
    }
    Shortcut {
        enabled: ok.enabled
        sequences: ["return", "enter"]

        onActivated: {
            if (capExportHook.cceEnabled) {
                capExportHook.triggerCce()
                return
            }
            root.forceActiveFocus()
            root.viewModel.compileClick()
        }
    }
}
