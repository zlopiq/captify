import QtQml
import QtQuick
import QtQuick.Controls
import QtQuick.Window
import QtQuick.Layouts
import Qt5Compat.GraphicalEffects
import GeneralBiz
import FusionUI
import MaterialPanel

import VECreator
import PersonalPage
import Purchase
import VipBiz
import account_service
Item{
    id: root

    property PersonalUserInfoViewModel viewModel : PersonalUserInfoViewModel{}
    property PersonalBindInfoViewModel bindViewModel : PersonalBindInfoViewModel{}
    property string userAvatarUrl : viewModel.userAvatarUrl
    property string userName : viewModel.userName
    property string userPlatId: viewModel.userPlatId
    property string userSignText : viewModel.userSignText
    property string assetsText : viewModel.assetsText
    property bool isVip : viewModel.isVip
    property bool isUltraVip : AccountQmlContext.isUltraVip
    property bool isExpired : viewModel.isExpired
    property bool isUltraExpired : AccountQmlContext.isUltraExpired
    property bool isStandard : viewModel.isStandard
    readonly property real smallHeight: smallTitleItem.height
    property bool isExpand: true
    property Item fadeOutTarget
    property Item fadeInTarget
    property bool isBindYoutube: false
    property bool needShowBindYoutube: bindViewModel.needShowBindYoutube()
    property bool needShowBindUserName: bindViewModel.needShowBindUserName()
    readonly property bool captifyP4fOn: (typeof captifyState !== "undefined" && captifyState) ? !!captifyState.p4fVisuals : false

    function crossAnimation(isExpand){
        if(isExpand){
            subscribeCard.visible = subscribeCard.cardVisible && !root.captifyP4fOn
            fadeOutTarget = smallTitleItem
            fadeInTarget = expandHeaderItem
        }else{
            subscribeCard.visible = false
            fadeOutTarget = expandHeaderItem
            fadeInTarget = smallTitleItem
        }
        crossFader.restart()
    }

    function setHeaderExpand(expand){
        root.isExpand = expand
        crossAnimation(expand)
    }

    height: isExpand ? expandHeaderItem.height : smallTitleItem.height

    SequentialAnimation {
        id: crossFader

        NumberAnimation {
            target: fadeOutTarget
            property: "opacity"
            to: 0
            duration: 120
        }

        NumberAnimation {
            target: fadeInTarget
            property: "opacity"
            to: 1
            duration: 120
        }
    }

    RowLayout {
        id: expandHeaderItem
        width: parent.width
        height: {
            let a1 = avatar.height + 48
            let a2 = rightArea.height + 48
            let a3 = subscribeCard.visible ? subscribeCard.contentHeight : 0
            let max = a1
            if(a2 > max)
                max = a2
            if(a3 > max)
                max = a3
            return max
        }

        spacing: 16

        Rectangle {
            id: expandHeaderUserItem
            Layout.fillWidth: true
            Layout.fillHeight: true
            color: LVColor.Alpha3W
            radius: 8
            visible: root.isExpand

            Component {
                id: notBindYoutubeItem
                Rectangle {
                    id: bindYoutubeRect
                    width: (bindViewModel.isNeedShowBadge?bindButtonText.width+24+16:bindButtonText.width+24) +
                        (youtubeIcon.visible ? 16-8 : 0)
                    height: 22
                    visible: !LVSystemInfo.isMobile
                    radius: 4
                    color: "#343337"
                    anchors.left: parent.left
                    anchors.verticalCenter: parent.verticalCenter
                    function updateWidth() {
                        // When unbinding, the width is wrong, force update
                        width = (bindViewModel.isNeedShowBadge?bindButtonText.width+24+16:bindButtonText.width+24) +
                        (youtubeIcon.visible ? 16-8 : 0)
                    }
                    QUIButton {
                        id: youtubeIcon
                        width: 12
                        height: 12
                        iconSourceSize: Qt.size(width, height)
                        defaultColor: LVColor.Clear
                        activedMaskColor: LVColor.Clear
                        disabledMaskColor: LVColor.Clear
                        defaultIconSource: "qrc:/GeneralBiz/personal_page/Resources/youtube_new.svg"
                        anchors.verticalCenter: parent.verticalCenter
                        anchors.left: parent.left
                        anchors.leftMargin: 8
                        visible: needShowBindUserName
                    }
                    RowLayout {
                        anchors.left: youtubeIcon.visible ? youtubeIcon.right : parent.left
                        anchors.right: parent.right
                        anchors.verticalCenter: parent.verticalCenter
                        spacing: 2
                        Text {
                            id: bindButtonText
                            Layout.preferredHeight: 16
                            Layout.leftMargin: youtubeIcon.visible ? 4 : 12
                            Layout.topMargin:2
                            Layout.bottomMargin:2
                            text: i18n.tr("pc_link_ytb_entrance")
                            Layout.alignment: Qt.AlignVCenter | Qt.AlignLeft
                            verticalAlignment: Text.AlignVCenter
                            font: LVFont.SubtitleSemibold11
                            color:"#FAFAFA"
                        }
                        Rectangle {
                           id: badgePoint
                           visible: bindViewModel.isNeedShowBadge
                           Layout.preferredWidth: 6
                           Layout.preferredHeight: 6
                           Layout.rightMargin: 12
                           Layout.topMargin:2
                           Layout.bottomMargin:2
                           radius: 6
                           color: LVColor.Brand_Primary_Default
                           Layout.alignment: Qt.AlignVCenter
                        }
                    }
                    MouseArea {
                        anchors.fill: parent
                        hoverEnabled: true
                        enabled: bindYoutubeRect.visible
                        onPressed: { bindYoutubeRect.color = "#202023"}
                        onReleased: { bindYoutubeRect.color = containsMouse?"#505057":"#343337"}
                        onEntered: { bindYoutubeRect.color = "#505057"}
                        onExited: { bindYoutubeRect.color = "#343337"}
                        onClicked: {
                            console.log("bind youtube" +  bindViewModel.isNeedShowBadge)
                            bindViewModel.startBindYoutube()
                        }
                    }
                }
            }
            Component {
                id: bindYoutubeSuccessItem
                Rectangle {
                    id: bindSuccessItem
                    width: needShowBindUserName ? (leftRect.width + rightRect.width) : (bindYoutubeSuccessRectItem.width + 4 + 26)
                    height: needShowBindUserName ? 24 : 22
                    visible: true
                    color : "#222223"
                    anchors.left: parent.left
                    anchors.verticalCenter: parent.verticalCenter

                    RowLayout {
                        anchors.fill : parent
                        anchors.leftMargin: 12
                        visible: !needShowBindUserName
                        spacing: 4
                        Rectangle {
                            id: bindYoutubeSuccessRectItem
                            width: youtubeIconText.width + 8 + 20
                            height: 22
                            radius: 4
                            color:  LVColor.Clear
                            RowLayout {
                                spacing: 4
                                anchors.fill: parent
                                anchors.leftMargin: 4
                                anchors.rightMargin: 4
                                anchors.verticalCenter: parent.verticalCenter
                                QUIButton {
                                    width: 16
                                    height: 16
                                    radius: width/2
                                    iconSourceSize: Qt.size(16, 16)
                                    defaultColor: LVColor.Clear
                                    activedMaskColor: LVColor.Clear
                                    disabledMaskColor: LVColor.Clear
                                    defaultIconSource: "qrc:/GeneralBiz/personal_page/Resources/youtube.svg"
                                    Layout.alignment:  Qt.AlignVCenter
                                }
                                Text {
                                    id: youtubeIconText
                                    text:  i18n.tr("pc_link_ytb_icon")
                                    color: "#B2B2B2"
                                    font: LVFont.OverlineRegular10
                                    Layout.alignment:  Qt.AlignVCenter
                                }
                            }
                            MouseArea {
                                anchors.fill: parent
                                anchors.leftMargin: 4
                                anchors.rightMargin: 4
                                anchors.topMargin: 3
                                anchors.bottomMargin: 3
                                hoverEnabled: true
                                enabled: bindYoutubeSuccessRectItem.visible
                                onPressed: { bindYoutubeSuccessRectItem.color = "#202023"}
                                onReleased: { bindYoutubeSuccessRectItem.color = containsMouse?"#505057":LVColor.Clear}
                                onEntered: { bindYoutubeSuccessRectItem.color = "#505057"}
                                onExited: { bindYoutubeSuccessRectItem.color = LVColor.Clear}
                                onClicked: {
                                    console.log("jump youtube personal page ")
                                    bindViewModel.jumpYoutubePersonalPage()
                                }
                            }
                        }
                        QUIButton {
                            id: unBindButton

                            radius: width/2
                            implicitWidth: 22
                            implicitHeight: 22
                            iconSourceSize: Qt.size(16, 16)
                            iconWidth: 16
                            iconHeight: 16
                            defaultColor: "#343337"
                            activedMaskColor: "#202023"
                            hoveredMaskColor:"#505057"
                            defaultIconSource: "qrc:/GeneralBiz/personal_page/Resources/more-horizontal.svg"
                            onClicked: {
                                console.log("unbind clicked")
                                disconnectMenuLoader.active = false
                                disconnectMenuLoader.active = true
                                if(disconnectMenuLoader.item){
                                    disconnectMenuLoader.item.popupInWindow(unBindButton.x + 8, 8 + unBindButton.y + unBindButton.height );
                                }
                            }
                        }
                    }
                    
                    RowLayout {
                        anchors.fill: parent
                        visible: needShowBindUserName
                        spacing: 1
                        
                        QUIShapeRectangle {
                            id: leftRect
                            width: linkedAccountText.implicitWidth + youtubeIcon.width + 20
                            height: parent.height
                            leftTopRadius: 4
                            leftBottomRadius: 4
                            color: leftRectMouseArea.containsMouse ? LVColor.Line_Level2 : LVColor.Alpha6W
                            QUIButton {
                                id: youtubeIcon
                                width: 12
                                height: 12
                                iconSourceSize: Qt.size(width, height)
                                defaultColor: LVColor.Clear
                                activedMaskColor: LVColor.Clear
                                disabledMaskColor: LVColor.Clear
                                defaultIconSource: "qrc:/GeneralBiz/personal_page/Resources/youtube_new.svg"
                                anchors.verticalCenter: parent.verticalCenter
                                anchors.left: parent.left
                                anchors.leftMargin: 8
                                visible: needShowBindUserName
                            }
                            
                            Text {
                                id: linkedAccountText
                                text:  i18n.tr("pc_post_youtube_account") + " " + bindViewModel.bindUserName()
                                color: LVColor.Text_Secondary
                                font: LVFont.OverlineRegular10
                                anchors.left: youtubeIcon.right
                                anchors.leftMargin: 4
                                anchors.verticalCenter: parent.verticalCenter
                            }
                            MouseArea {
                                id: leftRectMouseArea
                                anchors.fill: parent
                                hoverEnabled: true
                                onClicked: {
                                    console.log("jump youtube personal page ")
                                    bindViewModel.jumpYoutubePersonalPage()
                                }
                            }
                        }
                         
                        QUIShapeRectangle {
                            id: rightRect
                            color: rightRectMouseArea.containsMouse ? LVColor.Line_Level2 : LVColor.Alpha6W
                            width: 24
                            height: 24
                            rightTopRadius: 4
                            rightBottomRadius: 4
                            QUIButton {
                                id: unBindButtonNew

                                implicitWidth: 14
                                implicitHeight: 14
                                iconSourceSize: Qt.size(16, 16)
                                anchors.centerIn: parent
                                iconWidth: 14
                                iconHeight: 14
                                defaultColor: LVColor.Clear
                                defaultIconSource: "qrc:/GeneralBiz/personal_page/Resources/more-horizontal.svg"
                            }
                            MouseArea {
                                id: rightRectMouseArea
                                anchors.fill: parent
                                hoverEnabled: true
                                onClicked: {
                                    console.log("unbind clicked")
                                    disconnectMenuLoader.active = false
                                    disconnectMenuLoader.active = true
                                    if(disconnectMenuLoader.item){
                                        disconnectMenuLoader.item.popupInWindow(unBindButton.x + 8, 8 + unBindButton.y + unBindButton.height );
                                    }
                                }
                            }
                        }
                    }
                    
                    //MenuItem
                    Component {
                        id: disconnectItem
                        LVMenuItem {
                            id: menuItem
                            checkable: false
                            contentItem: Item {
                                implicitWidth: itemText.implicitWidth
                                implicitHeight: menuItem.menuItemHeight
                                Text {
                                    id: itemText
                                    //anchors.verticalCenter: parent.verticalCenter
                                    color: menuItem.enabled ? LVColor.White0 : LVColor.Black5
                                    font: menuItem.textFont
                                    horizontalAlignment: Text.AlignLeft
                                    text: menuItem.text
                                    textFormat: Text.PlainText
                                    verticalAlignment: Text.AlignVCenter
                                }
                            }
                            leftPadding: 8
                            menuItemHeight: 28
                            onTriggered :{
                                unlinkDialogLoader.active = true
                                if (unlinkDialogLoader.sourceComponent == undefined) {
                                    unlinkDialogLoader.sourceComponent = unlinkDialog
                                } else {
                                    unlinkDialogLoader.item.showInCenterOf(root.Window.window)
                                }

                            }
                            Loader {
                                id: unlinkDialogLoader
                                active: false
                                visible: status == Loader.Ready
                                anchors.fill: parent
                                asynchronous: true
                                onLoaded: {
                                    unlinkDialogLoader.item.swapButtonPosition()
                                }
                            }
                           Component {
                                id:  unlinkDialog
                                LVInfoDialog {
                                    id: cloudStorageNotEnoughConfirm
                                    width: 352
                                    height: 112
                                    visible: false
                                    deleteOnClose: false
                                    transientParent: root.Window.window
                                    property bool __external_surface: true
                                    mainText: i18n.tr("")
                                    subText: i18n.tr("pc_unlink_ytb_remind")
                                    confirmBtnText: i18n.tr("pc_unlink_ytb_confirm")
                                    cancelBtnText: i18n.tr("pc_unlink_ytb_cancel")
                                    Component.onCompleted: {
                                        showInCenterOf(root.Window.window)
                                    }
                                    onConfirmBtnClicked: {
                                         console.log("--- confirm unbind")
                                         bindViewModel.disconnectYoutube()
                                         root.Window.window.cancelDarken()
                                    }
                                    onCancelBtnClicked: {
                                        console.log("--- cancel unbind")
                                        root.Window.window.cancelDarken()
                                    }

                                }
                            }
                        }
                    }
                    //Menu
                    Loader {
                        id: disconnectMenuLoader
                        active: false
                        onLoaded: {
                            let unBindItem = disconnectItem.createObject(item, {
                                text: i18n.tr("pc_unlink_ytb_choice"),
                            })
                            item.addItem(unBindItem)
                        }
                        sourceComponent: LVMenu {
                            width: 137
                            height: 40
                        }
                    }
                    //Menu
                }
            }
            EMRoundedImage {
                id: avatar
                width: 72
                height: 72
                radius: width >> 1
                color: LVColor.Clear
                anchors.top: parent.top
                anchors.topMargin: 24
                anchors.left: parent.left
                anchors.leftMargin: 24

                contentImage: Image {
                    source: root.userAvatarUrl
                    sourceSize: AppPerformanceGlobalConfig.qmlImageSourceSizeEnable
                                ? AppPerformanceGlobalConfig.imageSourceSizeForItem(this,
                                      root.userAvatarUrl,
                                      72,
                                      72)
                                : undefined
                    smooth: false
                    asynchronous: true
                }
            }

            ColumnLayout {
                id: rightArea
                anchors.top: parent.top
                anchors.topMargin: 24
                anchors.left: avatar.right
                anchors.leftMargin: 16
                width: parent.width - avatar.width - 16
                //anchors.verticalCenter: parent.verticalCenter
                spacing: 0
                RowLayout {
                    Layout.fillWidth: true
                    Layout.preferredHeight: 22
                    spacing: 0
                    Text {
                        Layout.preferredWidth: implicitWidth
                        Layout.preferredHeight: implicitHeight
                        text: userName
                        textFormat: Text.PlainText
                        Layout.alignment: Qt.AlignVCenter
                        font: LVFont.H5Headline16
                        color: LVColor.White00
                    }

                    Rectangle {
                        Layout.preferredWidth: rowLayout.implicitWidth
                        Layout.preferredHeight: 16
                        Layout.leftMargin: 4
                        color: LVColor.Clear
                        visible: VipPurchaseSettings.enable && !root.captifyP4fOn
                        Rectangle {
                            anchors.fill: parent
                            visible: CAPCUT
                            radius: 4
                            color: "#2F3036"
                        }
                        RowLayout {
                            id: rowLayout
                            anchors.fill: parent
                            spacing: 2
                            Image {
                                sourceSize: vip.IconPersonalUserTag.sourceSize
                                source: vip.IconPersonalUserTag.source
                                Layout.preferredWidth: vip.IconPersonalUserTag.size.width
                                Layout.preferredHeight: vip.IconPersonalUserTag.size.height
                                Layout.leftMargin: 3
                                Layout.alignment: Qt.AlignVCenter
                            }
                            VimoColorText {
                                visible: CAPCUT
                                Layout.preferredWidth: implicitWidth
                                Layout.preferredHeight: 16
                                Layout.rightMargin: 4
                                opacity: root.isExpired ? 0.6 : 1
                                font.pixelSize: 10
                                font.weight: 700
                                vimoTextColor: root.isStandard ? LVColor.Main_Solid_Default : (root.isExpired ? "#FFFFFF" : (root.isUltraVip ? "linear-gradient(99.15deg, #EFAEFF -2.85%, #43E0FF 43.26%, #43E0FF 76.45%, #A7FFA1 111.34%)" : "#A58AFF"))
                                text: root.isStandard ? i18n.tr("cc_standard_tag") : (root.isUltraVip || root.isUltraExpired ? i18n.tr("cc_ultra_tag") : i18n.tr("cc_pro_tag"))
                                verticalAlignment: Text.AlignVCenter
                                wrapMode: Text.NoWrap
                                Layout.alignment: Qt.AlignVCenter | Qt.AlignLeft
                            }
                        }
                    }

                    Rectangle {
                        id: captifyProTag
                        objectName: "CaptifyProBadge"
                        visible: root.captifyP4fOn
                        Layout.preferredWidth: captifyProRow.implicitWidth
                        Layout.preferredHeight: 16
                        Layout.leftMargin: 4
                        Layout.alignment: Qt.AlignVCenter
                        radius: 4
                        color: "#2F3036"
                        RowLayout {
                            id: captifyProRow
                            anchors.fill: parent
                            spacing: 2
                            Image {
                                source: "qrc:/VipBiz/core/component/resources/cc/personalpage/user_svip_tag_icon.svg"
                                sourceSize: Qt.size(24, 24)
                                Layout.preferredWidth: 12
                                Layout.preferredHeight: 12
                                Layout.leftMargin: 3
                                Layout.alignment: Qt.AlignVCenter
                                fillMode: Image.PreserveAspectFit
                                smooth: true
                            }
                            VimoColorText {
                                Layout.preferredWidth: implicitWidth
                                Layout.preferredHeight: 16
                                Layout.rightMargin: 4
                                font.pixelSize: 10
                                font.weight: 700
                                vimoTextColor: "#A58AFF"
                                text: i18n.tr("cc_pro_tag")
                                verticalAlignment: Text.AlignVCenter
                                wrapMode: Text.NoWrap
                                Layout.alignment: Qt.AlignVCenter | Qt.AlignLeft
                            }
                        }
                    }

                    Text {
                        Layout.leftMargin: 4
                        Layout.preferredHeight: implicitHeight
                        Layout.fillWidth: true
                        Layout.alignment: Qt.AlignVCenter
                        font: LVFont.ButtonRegular11
                        color: LVColor.Grey1
                        text: userPlatId
                        elide: Text.ElideMiddle
                    }
                }

                Text {
                    id: descriptionText
                    Layout.topMargin: 8
                    Layout.preferredWidth: subscribeCard.visible ? 608 : 704
                    textFormat: Text.PlainText
                    text: userSignText
                    font: LVFont.SubtitleRegular12
                    color: LVColor.Grey4
                    wrapMode: Text.WrapAnywhere
                    maximumLineCount: 11
                    clip: true
                    elide: Text.ElideRight
                    visible: userSignText.length > 0
                }

                Flow {
                    id:detailData
                    spacing: 12
                    Layout.topMargin: 8
                    Layout.fillWidth: true
                    Layout.preferredHeight: implicitHeight
                    Repeater {
                        id:detailDataItem
                        model: viewModel.detailListModel
                        delegate: RowLayout {
                            spacing: 4
                            Text {
                                font: LVFont.H5Headline16
                                color: LVColor.White00
                                text: model.detailNum
                            }
                            Text {
                                font: LVFont.ButtonRegular11
                                color: LVColor.Grey4
                                text: model.detailDesc
                            }
                            Image {
                                Layout.preferredWidth: 11
                                Layout.preferredHeight: 10
                                Layout.alignment: Qt.AlignVCenter
                                sourceSize: Qt.size(11, 10)
                                source: model.iconUrl
                                visible: model.iconUrl.length > 0
                                LVToolTip {
                                    anchors.fill: parent
                                    text: model.iconTip
                                }
                            }
                        }
                    }
                    Loader {
                        id: bindYoutubeItem
                        height: 22
                        visible: needShowBindYoutube && !needShowBindUserName
                        active:  needShowBindYoutube && !needShowBindUserName
                        sourceComponent:bindViewModel.isBindSuccess?bindYoutubeSuccessItem:notBindYoutubeItem
                        onVisibleChanged: {
                            if(visible) {
                                bindViewModel.accountBindEntranceTrack("show")
                            }
                        }
                    }
                }
                
                Loader {
                    id: bindYoutubeItemNew
                    height: 24
                    Layout.topMargin: 12
                    visible: needShowBindYoutube && needShowBindUserName
                    active:  needShowBindYoutube && needShowBindUserName
                    sourceComponent:bindViewModel.isBindSuccess?bindYoutubeSuccessItem:notBindYoutubeItem
                    onVisibleChanged: {
                        if(visible) {
                            bindViewModel.accountBindEntranceTrack("show")
                        }
                    }
                    
                    Connections {
                        target: bindViewModel
                        
                        function onIsBindSuccessChanged() {
                            bindYoutubeItemNew.item.updateWidth()
                        }
                    }
                }
            }
        }

        SubscribeCardView {
            id: subscribeCard
            Layout.preferredWidth: 216
            Layout.fillHeight: true
            visible: cardVisible && !root.captifyP4fOn
        }
    }



    Item {
        id: smallTitleItem
        width: parent.width
        height: 22
        visible: !root.isExpand
        property real maxTextWidth: smallTitleItem.width - small_avatar.width - small_title.leftMargin - small_vipicon.width - small_vipicon.leftMargin - 16
        EMRoundedImage {
            id: small_avatar
            width: 22
            height: 22
            radius: width >> 1
            color: LVColor.Clear
            anchors.verticalCenter: parent.verticalCenter
            contentImage: Image {
                source: root.userAvatarUrl
                sourceSize: AppPerformanceGlobalConfig.qmlImageSourceSizeEnable
                            ? AppPerformanceGlobalConfig.imageSourceSizeForItem(this,
                                  root.userAvatarUrl,
                                  22,
                                  22)
                            : undefined
                smooth: false
                asynchronous: true
            }
        }

        Text {
            id: small_title
            text: userName
            textFormat: Text.PlainText
            font: LVFont.H5Headline16
            color: LVColor.White00
            width: implicitWidth > smallTitleItem.maxTextWidth ? smallTitleItem.maxTextWidth : implicitWidth
            elide: Text.ElideMiddle
            height: implicitHeight
            anchors.left: small_avatar.right
            anchors.leftMargin: 16
            anchors.verticalCenter: parent.verticalCenter
        }

        Image {
            id: small_vipicon
            visible: !root.captifyP4fOn
            width: vip.IconPersonalUserTag.size.width
            height: vip.IconPersonalUserTag.size.height
            sourceSize: vip.IconPersonalUserTag.sourceSize
            source: vip.IconPersonalUserTag.source
            anchors.topMargin: 7.21
            anchors.left: small_title.right
            anchors.leftMargin: 4
            anchors.verticalCenter: parent.verticalCenter
        }

        Image {
            id: captifySmallProTag
            objectName: "CaptifyProBadge"
            visible: root.captifyP4fOn
            anchors.left: small_title.right
            anchors.leftMargin: 4
            anchors.verticalCenter: parent.verticalCenter
            width: 45
            height: 16
            sourceSize: Qt.size(90, 32)
            source: "qrc:/VipBiz/core/component/resources/cc/personalpage/user_svip_tag.svg"
            fillMode: Image.PreserveAspectFit
            smooth: true
        }

        MouseArea{
            anchors.fill: parent
            propagateComposedEvents: true
            onClicked: {
                root.setHeaderExpand(true)
            }
        }
    }
}
