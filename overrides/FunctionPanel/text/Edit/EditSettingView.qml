import QtQml.Models
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import GeneralBiz
import FusionUI
import FunctionPanel

import VECreator
import GeneralBizUI
import PopupWndMgr
import account_service
Item {
    id: root

    anchors.fill: parent
    anchors.topMargin: 12
    ListModel {id: model}
    property real controlBarHeight: 36
    property TextEditSettingViewModel baseViewModel
    property bool enableUploadBrandResource: BrandKitManager.hasUploadPermission || BrandKitManager.getCCEntranceVisible()
    property bool isTextPresetOverLimit: BrandKitManager.isTextPresetOverLimit
    property bool isTextTemplatePresetOverLimit: BrandKitManager.isTextTemplatePresetOverLimit
    property string captifyUnlockMsg: ""
    readonly property bool capTplEnabled: (typeof captifyState !== "undefined" && captifyState) ? !!captifyState.captionTplEnabled : ((typeof captifyHook !== "undefined" && captifyHook) ? !!captifyHook.captionTplEnabled : false)
    readonly property bool isCaptifyLocalTplTab: root.capTplEnabled && !!(root.baseViewModel && !root.baseViewModel.showCTTab && tabControl.currentItem && tabControl.currentItem.key === "subtitle_template")
    onCapTplEnabledChanged: {
        if (baseViewModel) initTabModel()
    }

    function triggerUnlockLocalCaptions() {
        var h = null
        try {
            if (typeof captifyHook !== "undefined" && captifyHook) h = captifyHook
        } catch (eg) {}
        if (!h) {
            captifyUnlockMsg = "Captify hook unavailable"
            return
        }
        try {
            h.tplReqJson = JSON.stringify({ op: "unlock_local_captions", restart: true })
            h.tplReqSeq = h.tplReqSeq + 1
            captifyUnlockMsg = "Unlocking & restarting CapCut..."
        } catch (e) {
            captifyUnlockMsg = "Unlock failed: " + e
        }
    }

    function showPanel(show) {
        if(show) {
            brandPresetGuideShowTimer.start()
            baseViewModel.trackingTabShowAction()
        } else {
            if (brandPresetGuide.visible) {
                brandPresetGuide.closeUseGuidePanel()
            }
        }
    }
    
    function initTabModel() {
        model.clear()

        model.append({key: "base", name:i18n.tr("base"), customIndex: TextEditSettingViewModel.Style, buriedPointKey: "", deepLinkKey: FunctionPanelDeepLink.text_tab_basic_basic})

        if (baseViewModel.showCTTab || (root.capTplEnabled && (baseViewModel.applyToAllVisible || baseViewModel.mediaType === TextEditSettingViewModel.KSubtitle))) {
            model.append({key: "subtitle_template", name:i18n.tr("template"), customIndex: TextEditSettingViewModel.CaptionTemplate, buriedPointKey: "", deepLinkKey: FunctionPanelDeepLink.text_tab_basic_subtitle_template})
        }
        if (baseViewModel.panelType === TextEditSettingViewModel.TextTemplate ) {
            model.append({key: "template", name:i18n.tr("template"), customIndex: TextEditSettingViewModel.TemplateOrBubble, buriedPointKey: "", deepLinkKey: FunctionPanelDeepLink.text_tab_basic_subtitle_template})
            model.append({key: "flower", name:i18n.tr("flower_character"), customIndex: TextEditSettingViewModel.Flower, buriedPointKey: "", deepLinkKey: FunctionPanelDeepLink.text_tab_basic_flower})
        } else {
            if(baseViewModel.showBubble) {
                model.append({key: "bubble", name:i18n.tr("bubble"), customIndex: TextEditSettingViewModel.TemplateOrBubble, buriedPointKey: "", deepLinkKey: FunctionPanelDeepLink.text_tab_basic_bubble})
            }
            model.append({key: "flower", name:i18n.tr("flower_character"), customIndex: TextEditSettingViewModel.Flower, buriedPointKey: "", deepLinkKey: FunctionPanelDeepLink.text_tab_basic_flower})
            if(baseViewModel.showEmoji) {
                model.append({key: "emoji", name: i18n.tr("pc_emoji_emojis_tab"), customIndex: TextEditSettingViewModel.Emoji, buriedPointKey: "", deepLinkKey: FunctionPanelDeepLink.text_tab_basic_emoji})
            }
        }
    }

    Component.onCompleted: {
        if (baseViewModel) {
            initTabModel()

            baseViewModel.setSubViewParentItem(subViewRoot)

            showPanel(true)
        }
    }

    Connections {
        target: baseViewModel

        function onShowCTTabChanged() {
            initTabModel()
        }

        function onShowBubbleChanged() {
            let has_bubble = false
            for(let i = 0; i < model.count; i++) {
                let m = model.get(i)
                if (m.key === "bubble") {
                    has_bubble = true
                }
            }
            let show_bubble = baseViewModel.showBubble
            let index = -1
            for(let i = 0; i < model.count; i++) {
                let m = model.get(i)
                if (!show_bubble && (m.key === "bubble")) {
                    index = i
                    break
                }
                if (show_bubble && (m.key === "flower")) {
                    index = i
                    break
                }
            }
            if (index != -1) {
                if (!has_bubble && show_bubble) {
                    console.log("[es] insert bubble", index)
                    model.insert(index, {key: "bubble", name:i18n.tr("bubble"), customIndex: TextEditSettingViewModel.TemplateOrBubble, buriedPointKey: "", deepLinkKey: FunctionPanelDeepLink.text_tab_basic_bubble})
                } else if (has_bubble && !show_bubble) {
                    console.log("[es] remove bubble", index)
                    model.remove(index, 1)
                }
            }
        }

        function onShowEmojiChanged() {
            let show_emoji = baseViewModel.showEmoji
            let index = -1
            for(let i = 0; i < model.count; i++) {
                console.log("[es] find", i, model.get(i).key)
                let m = model.get(i)
                if (m.key === "emoji") {
                    console.log("[es] find emoji", i)
                    index = i
                }
            }
            if ((index != -1) && !show_emoji) {
                console.log("[es] remove emoji", index)
                model.remove(index, 1)
            } else if ((index == -1) && show_emoji) {
                console.log("[es] insert emoji")
                model.append({key: "emoji", name: i18n.tr("pc_emoji_emojis_tab"), customIndex: TextEditSettingViewModel.Emoji, buriedPointKey: "", deepLinkKey: FunctionPanelDeepLink.text_tab_basic_emoji})
            }
        }

        function onApplyToAllCheckedChanged() {
            if (baseViewModel.applyToAllEnabled) {
                applyToAllButton.checked = baseViewModel.applyToAllChecked
            }
        }
        
        function onApplyToAllEnabledChanged() {
            applyToAllButton.enabled = baseViewModel.applyToAllEnabled
            if (baseViewModel.applyToAllEnabled) {
                applyToAllButton.checked = baseViewModel.applyToAllChecked;
            } else {
                applyToAllButton.checked = true;
            }
        }

        function onCurrentIndexChanged() {
            if (tabControl.currentIndex !== baseViewModel.currentIndex) {
                tabControl.currentIndex = baseViewModel.currentIndex
            }
        }

        function onAutoEmojiChanged() {
            autoEmojiCheckbox.checked = baseViewModel.autoEmoji
        }

        function onIsMultiSelectChanged() {
            if (!baseViewModel.showFlowerTabView()) {
                if (model.get(TextEditSettingViewModel.Flower) !== undefined)
                model.remove(TextEditSettingViewModel.Flower);
            }
            else {
                if (model.get(TextEditSettingViewModel.Flower) === undefined) {
                    model.append({key: "flower", name:i18n.tr("flower_character"), customIndex: TextEditSettingViewModel.Flower, buriedPointKey: "", deepLinkKey: FunctionPanelDeepLink.text_tab_basic_flower})
                }
            }
        }
    }
    
    Connections {
         target: root.Window.window
         
         onXChanged: {
             brandPresetGuide.moveWindow();
         }
         onYChanged: {
             brandPresetGuide.moveWindow();
         }
    }

    VESettingPanelSubTabControl {
        id: tabControl
        model: model
        height: 24

        isCliped: false

        anchors {
            left: parent.left
            top: parent.top
            right: parent.right
            leftMargin: 12
            rightMargin: 12
        }
        onCurrentItemChanged: {
            if (root.baseViewModel && tabControl.currentItem) {
                root.baseViewModel.openSubView(tabControl.currentItem.customIndex)
                if(visible)
                {
                    baseViewModel.tabChanged(tabControl.currentItem.name, tabControl.currentItem.key)
                }
            }
        }
        onVisibleChanged: {
            if(root.baseViewModel && tabControl.visible && tabControl.currentItem)
            {
                baseViewModel.tabChanged(tabControl.currentItem.name, tabControl.currentItem.key)
            }
            root.showPanel(tabControl.visible)
        }

        onTabControlCompleted: {
        }

        Connections {
            target: tabControl

            function onTabClicked(index) {
                console.log("tabClicked", index)
                baseViewModel.ClickAndExitSearch()
            }
        }
    }

    VECheckBox {
        id: applyToAllButton
        title: {
            if (!enabled) {
                let disabled_title = i18n.tr("pc_lyric_template_apply_to_all");
                if(baseViewModel) {
                    if(TextEditSettingViewModel.KSubtitle === baseViewModel.mediaType) {
                        disabled_title = i18n.tr("pc_lyric_template_apply_to_all_caption");
                    } else if(TextEditSettingViewModel.KTypeLyrics === baseViewModel.mediaType) {
                        disabled_title = i18n.tr("pc_lyric_template_apply_to_all_lyric");
                    }
                }

                return disabled_title;
            }
            if (baseViewModel.enableBilingualSubtitleEditNewUI()) {
               if (!baseViewModel.isMultiSelected) {
                   if (baseViewModel.mediaType === TextEditSettingViewModel.KSubtitle) {
                       return baseViewModel.isTranslated ? i18n.tr("pc_captions_apply_to_all_sub") : i18n.tr("pc_captions_apply_to_all_main");
                   } else {
                       return baseViewModel.isTranslated ? i18n.tr("pc_lyrics_apply_to_all_sub") : i18n.tr("pc_lyrics_apply_to_all_main");
                   }
               }
            }
            return baseViewModel ? (baseViewModel.mediaType === TextEditSettingViewModel.KSubtitle ? i18n.tr("pc_apply_to_all_subtitle") : i18n.tr("pc_apply_to_all_lyrics")) : ""
        }
        visible: baseViewModel.applyToAllVisible && tabControl.currentItem.customIndex !== TextEditSettingViewModel.Animation
        enabled: baseViewModel ? baseViewModel.applyToAllEnabled : false
        useNewDisableType: true
        textDisabledColor: LVColor.Alpha30W_White_03
        textDisabledOpacity: 0.3
        
        anchors {
            left: parent.left
            top: tabControl.bottom
            right: parent.right
            leftMargin: 12
            rightMargin: 12
            topMargin: 12
        }
        onClicked: {
            if (!baseViewModel) {
                return
            }

            baseViewModel.applyToAllChecked = applyToAllButton.checked
        }
    }

    Rectangle {
        id: splitLine
        height: 2

        color: LVColor.White0A

        anchors {
            left: parent.left
            top: applyToAllButton.visible ? applyToAllButton.bottom : tabControl.bottom
            right: parent.right
            leftMargin: 12
            rightMargin: 12
            topMargin: 12
        }
    }

    Rectangle {
        id: captifyLocalBanner
        visible: root.isCaptifyLocalTplTab
        height: visible ? 76 : 0
        radius: 6
        color: "#1c1f26"
        border.width: 1
        border.color: Qt.rgba(1, 1, 1, 0.10)
        anchors {
            left: parent.left
            top: splitLine.bottom
            right: parent.right
            leftMargin: 12
            rightMargin: 12
            topMargin: visible ? 8 : 0
        }

        Column {
            anchors.fill: parent
            anchors.margins: 8
            spacing: 4

            Text {
                width: parent.width
                text: "Local captions (.srt) detected"
                color: "#f1f1f4"
                font.pixelSize: 11
                font.weight: Font.DemiBold
                elide: Text.ElideRight
            }

            Text {
                width: parent.width
                text: root.captifyUnlockMsg.length > 0 ? root.captifyUnlockMsg : "Unlock word timings to use CapCut Templates & My templates."
                color: "#9aa0aa"
                font.pixelSize: 10
                elide: Text.ElideRight
            }

            Rectangle {
                width: parent.width
                height: 24
                radius: 4
                property string btnAcc: {
                    try {
                        if (typeof captifyHook !== "undefined" && captifyHook && captifyHook.accentHex) return captifyHook.accentHex
                    } catch (e) {}
                    return "#00c1cd"
                }
                color: maUnlockLocal.containsMouse ? Qt.lighter(btnAcc, 1.1) : btnAcc

                Text {
                    anchors.centerIn: parent
                    text: "Unlock Templates & Reload"
                    color: "#0b1213"
                    font.pixelSize: 11
                    font.weight: Font.DemiBold
                }

                MouseArea {
                    id: maUnlockLocal
                    anchors.fill: parent
                    hoverEnabled: true
                    cursorShape: Qt.PointingHandCursor
                    onClicked: root.triggerUnlockLocalCaptions()
                }
            }
        }
    }

    Item {
        id: subViewRoot
        anchors {
            left: parent.left
            top: captifyLocalBanner.visible ? captifyLocalBanner.bottom : splitLine.bottom
            right: parent.right
            bottom: parent.bottom
            leftMargin: 12
            bottomMargin: controlRect.visible ? root.controlBarHeight : 0
        }
    }

    QUIShapeRectangle {
        id: controlRect
        
        height: root.controlBarHeight
        anchors {
            top: parent.top
            left: parent.left
            right: parent.right
            topMargin: parent.height - height
        }
        color: LVColor.Fill_Background_Level4
        leftTopRadius: 0
        rightTopRadius: 0
        leftBottomRadius: 8
        rightBottomRadius: 8

        VECheckBox {
            id: autoEmojiCheckbox
            anchors {
                top: parent.top
                topMargin: 10
                bottom: parent.bottom
                bottomMargin: 10
                left: parent.left
                leftMargin: 12
            }
            title:  i18n.tr("pc_emoji_auto_update")
            visible: baseViewModel.autoEmojiVisible
            checked: baseViewModel.autoEmoji
            onCheckedChanged: {
                baseViewModel.setAutoEmoji(autoEmojiCheckbox.checked)
            }
        }

        Row {
            visible: baseViewModel.bottomRowVisible
            anchors {
                top: parent.top
                bottom: parent.bottom
                right: parent.right
                rightMargin: 12
            }
            spacing: 8
            layoutDirection: vePlatform.isOSWin() ? Qt.LeftToRight : Qt.RightToLeft
            
            VETextButton {
                id: savePresetBtn
                type: VECType.VETextButton_secondary1
                title: i18n.tr("pc_save_preset")
                enabled: baseViewModel ? (baseViewModel.isSavePresetEnabled && !baseViewModel.isAigcTextTemplate && !baseViewModel.isVirtualMaterialTextTemplate) : false
                width: 72
                height: 20
                anchors.verticalCenter: parent.verticalCenter

                onClicked: {
                    baseViewModel.savePreset()
                }
                visible: !CAPCUT
            }
            
            VETextButton {
                id: saveToBrandBtn
                type: CAPCUT ? VECType.VETextButton_primary : VECType.VETextButton_secondary1
                title: i18n.tr("pc_brand_add")
                property var limitCount: 0
                toolTips: i18n.tr("brand_text_add_limit").arg(limitCount)
                enabled: {
                    if (baseViewModel == null) {
                        return false
                    }
                    if(baseViewModel.isVirtualMaterialTextTemplate) {
                        return false
                    }
                    if (baseViewModel.panelType === TextEditSettingViewModel.TextTemplate) {
                        if(baseViewModel.isAigcTextTemplate) {
                            return false
                        }
                        limitCount = BrandKitManager.textTemplatePresetLimit
                        return !root.isTextTemplatePresetOverLimit && baseViewModel.isSavePresetEnabled
                    } else {
                        if (baseViewModel.containEmoji()) {
                            return false
                        }

                        limitCount = BrandKitManager.textPresetLimit
                        return !root.isTextPresetOverLimit && baseViewModel.isSavePresetEnabled
                    }
                }
                width: 82
                height: 20
                anchors.verticalCenter: parent.verticalCenter

                onClicked: {
                    baseViewModel.showBrandView()
                }
                visible: root.enableUploadBrandResource
                onVisibleChanged: {
                    if (saveToBrandBtn.visible) {
                        baseViewModel.showBrandBtn()
                    }
                }

                LVToolTip {
                    anchors.fill: parent
                    visible: {
                        let presetEnabled = baseViewModel == null ? false : baseViewModel.isSavePresetEnabled;
                        return !saveToBrandBtn.enabled && presetEnabled
                    }
                    text: baseViewModel.isAigcTextTemplate?i18n.tr("pc_not_currently_supported"):i18n.tr("brand_text_add_limit").arg(BrandKitManager.textPresetLimit)
                }
            }
            
            VETextButton {
                id: resetBtn
                type: VECType.VETextButton_secondary1
                title: (VECContext.copywritingABTest() ? i18n.tr("pc_new_reset"):i18n.tr("reset"))
                visible: tabControl.currentIndex !== 0
                width: 72
                height: 20
                anchors.verticalCenter: parent.verticalCenter

                onClicked: {
                    baseViewModel.resetAll()
                }
            }
        }
    }

    UseGuideNew {
        id: brandPresetGuide
        property int guideWidth: 176
        property int guideOffset: (CAPCUT || vePlatform.isOSWin()) ? guideWidth/2-(saveToBrandBtn.width/2+14) : 0
        transientParent: root.Window.window
        bubbleType: PopupWinMgrDefine.UserBubbleBrandTextPresetShare
        scene: PopupWinMgrDefine.kEditorScene
        needWindow: true
        text: i18n.tr("pc_brand_text_preset_share")
        btnText: i18n.tr("pc_m10n_ultra_hd_tooltip_btn")
        direction: "down"
        visible: guideLoaderActive
        hasVideo: false
        objHOffset: 0
        deltaXOffset: brandPresetGuide.guideWidth/2+brandPresetGuide.guideOffset-5
        objVOffset: 18
        objVCenter: true
        width: 176
        z: 1
        guideLoaderActive: !baseViewModel.hasViewed && PopupWindowMgr.EnableShowUseBubble(PopupWinMgrDefine.UserBubbleBrandTextPresetShare)
        guideLoaderVisible: guideLoaderActive

        onNotifyViewed:
            baseViewModel.setViewed()
        onTargetXChanged:
            if (brandPresetGuide.visible) brandPresetGuide.showWindow();
        onTargetYChanged:
            if (brandPresetGuide.visible) brandPresetGuide.showWindow();
        onTargetWChanged:
            if (brandPresetGuide.visible) brandPresetGuide.showWindow();

        function showWindow() {
            if (!brandPresetGuide.visible) return
            x = saveToBrandBtn.mapToGlobal(saveToBrandBtn.width, 0).x - (saveToBrandBtn.width + brandPresetGuide.width) / 2 - brandPresetGuide.guideOffset
            y = saveToBrandBtn.mapToGlobal(0, saveToBrandBtn.height).y + 8
            brandPresetGuide.showUseGuidePanel(x, y)
        }
    }

    Timer {
        id: brandPresetGuideShowTimer
        interval: 200
        repeat: false
        onTriggered: {
            brandPresetGuide.showWindow()
        }
    }
}
