import QtQuick
import GeneralBiz
import FusionUI
import MaterialPanel
import FunctionPanel

import VECreator
import QtQuick.Controls
import GeneralBizUI

import account_service
/*
 * The third-level tab used in text templates, this type is the experimental group, and the control group is the TemplateSelectSubView
 */

QUIShapeRectangle {
    id: root
    anchors.fill: parent

    property TemplateThirdTabViewModel baseViewModel
    property TemplateThirdTabCategoryInfoViewModel categoryViewModel: baseViewModel ? baseViewModel.category : null
    property real selectCategoryLabelIndex: -1
    // Is the third level tab already expanded?
    property bool isExpanded: false
    property NewTextTemplateSearchPanelViewModel newTTSearchPanelViewModel: NewTextTemplateSearchPanelViewModel {
        fromMaterialPanel: false
        isCaptionTemplateEntry: !root.categoryViewModel.isTextTemplateSeg
        isTextTemplateEntry: root.categoryViewModel.isTextTemplateSeg
        Component.onCompleted: {
            searchResultPanel.baseViewModel.panel = "heycan_function_panel_text_search"
            searchResultPanel.baseViewModel.title = "heycan_function_panel_text_search"
            searchResultPanel.baseViewModel.initSearch()
            searchResultPanel.baseViewModel.setTemplateThirdTabCategoryViewModel(categoryViewModel)
        }
    }
    property NewTextTemplateSearchPanelViewModel searchPanelViewModel: CAPCUT ? newTTSearchPanelViewModel : null

    property bool showSearchEntry: baseViewModel ? baseViewModel.showSearchEntry : false

    property bool showMyTemplates: false
    readonly property bool capTplEnabled: (typeof captifyState !== "undefined" && captifyState) ? !!captifyState.captionTplEnabled : ((typeof captifyHook !== "undefined" && captifyHook) ? !!captifyHook.captionTplEnabled : false)
    onCapTplEnabledChanged: ensureMyTemplatesCategory()
    property string selectedTplId: ""
    property string selectedTplName: ""
    property var myTemplates: []
    property string myTplStatus: ""
    property var captifyHookRef: null
    property int lastSyncedTplRev: 0
    property bool captifyDestroying: false
    property color captifyAccent: "#00c1cd"
    property bool applyWithAnim: false

    function findCaptifyHook() {
        if (captifyDestroying) return null
        try {
            if (typeof captifyHook !== "undefined" && captifyHook) {
                captifyHookRef = captifyHook
                return captifyHook
            }
        } catch (eg) {}
        if (captifyHookRef) {
            try {
                if (captifyHookRef.objectName === "CaptifyTitleHook") return captifyHookRef
            } catch (e0) {}
            captifyHookRef = null
        }
        var win = null
        try { win = root.Window.window } catch (ew) { return null }
        var start = win && win.contentItem ? win.contentItem : root
        var st = [start]
        var n = 0
        while (st.length > 0 && n < 20000) {
            var it = st.pop()
            if (!it) continue
            n++
            try {
                if (it.objectName === "CaptifyTitleHook") {
                    captifyHookRef = it
                    return it
                }
            } catch (eo) { continue }
            try {
                var ks = it.children
                for (var k = 0; ks && k < ks.length; k++) st.push(ks[k])
            } catch (e) {}
            try {
                var ds = it.data
                for (var d = 0; ds && d < ds.length; d++) {
                    if (ds[d] && ds[d].objectName === "CaptifyTitleHook") {
                        captifyHookRef = ds[d]
                        return ds[d]
                    }
                }
            } catch (e2) {}
        }
        return null
    }

    function sendTplReq(obj) {
        if (captifyDestroying) return
        var h = findCaptifyHook()
        if (!h) {
            myTplStatus = "Captify hook unavailable"
            return
        }
        try {
            h.tplReqJson = JSON.stringify(obj)
            h.tplReqSeq = h.tplReqSeq + 1
        } catch (e) {
            captifyHookRef = null
            myTplStatus = "Captify hook unavailable"
        }
    }

    function syncMyTemplates() {
        if (captifyDestroying) return
        var h = findCaptifyHook()
        if (!h) return
        try {
            if (h.accentHex && typeof h.accentHex === "string" && h.accentHex.charAt(0) === "#") {
                captifyAccent = h.accentHex
            }
            if (h.tplListRev !== lastSyncedTplRev || myTemplates.length === 0) {
                var prevIds = {}
                for (var pi = 0; pi < myTemplates.length; pi++) {
                    if (myTemplates[pi] && myTemplates[pi].id) prevIds[myTemplates[pi].id] = true
                }
                lastSyncedTplRev = h.tplListRev
                var nextList = []
                try {
                    nextList = JSON.parse(h.tplListJson || "[]") || []
                } catch (e) {
                    nextList = []
                }
                myTemplates = nextList
                if (myTemplates.length > 0) {
                    var foundSel = false
                    var newestAdded = null
                    for (var ni = 0; ni < myTemplates.length; ni++) {
                        var row = myTemplates[ni]
                        if (row && row.id === root.selectedTplId) foundSel = true
                        if (row && row.id && !prevIds[row.id]) newestAdded = row
                    }
                    if (newestAdded && Object.keys(prevIds).length > 0) {
                        root.selectedTplId = newestAdded.id
                        root.selectedTplName = newestAdded.name || newestAdded.id
                    } else if (!foundSel) {
                        root.selectedTplId = myTemplates[0].id
                        root.selectedTplName = myTemplates[0].name || myTemplates[0].id
                    }
                }
            }
            if (h.tplStatus !== undefined && h.tplStatus.length > 0) {
                myTplStatus = h.tplStatus
            }
        } catch (eh) {
            captifyHookRef = null
        }
    }

    function ensureMyTemplatesCategory() {
        if (!root.capTplEnabled) {
            for (var j = categoryModel.count - 1; j >= 0; j--) {
                if (categoryModel.get(j).categoryKey === "__captify_my_templates__") {
                    categoryModel.remove(j, 1)
                }
            }
            if (root.showMyTemplates) root.showMyTemplates = false
            return
        }
        for (var i = 0; i < categoryModel.count; i++) {
            if (categoryModel.get(i).categoryKey === "__captify_my_templates__") return
        }
        var at = categoryModel.count >= 1 ? 1 : 0
        categoryModel.insert(at, {
            "favorites": false,
            "categoryName": "My templates",
            "categoryKey": "__captify_my_templates__",
            "indexChecked": root.showMyTemplates
        })
    }

    Timer {
        id: captifyTplTimer
        interval: 250
        repeat: true
        running: root.visible && !root.captifyDestroying
        onTriggered: {
            if (root.captifyDestroying) return
            root.ensureMyTemplatesCategory()
            root.syncMyTemplates()
        }
    }

    Component.onCompleted: {
        ensureMyTemplatesCategory()
        syncMyTemplates()
    }

    Component.onDestruction: {
        captifyDestroying = true
        captifyTplTimer.stop()
        captifyHookRef = null
    }


    function exitSearch(){
        if (searchResultPanel.visible){
            searchItem.exitSearch()
        }
    }

    Connections {
        target: baseViewModel

        function onExitSearchSignal() {
            root.exitSearch()
        }
    }


    // Hit search optimization commercial switch
    CommercialFilterButton {
        id: businessSwitchBtnNew
        viewModel: categoryViewModel
        searchViewModel: searchResultPanel.baseViewModel

        visible: false//root.showSearchEntry

        anchors {
            top: searchItem.top
            right: root.right
            rightMargin: 12
        }

        canShow: !loadingImage.visible
    }

    // Search Edit Item
    MaterialCompositeSearchEdit {
        id: searchItem
        
        visible: root.showSearchEntry

        height: 26

        anchors {
            top: root.top
            left: parent.left
            right: businessSwitchBtnNew.visible ? businessSwitchBtnNew.left : parent.right
            topMargin: 12
            rightMargin: 12
        }
        showMoreMaterialOnHeycan: false
        defaultShowText: i18n.tr("pc_search_text_name/element")
        property string etSubCategory: root.categoryViewModel.isTextTemplateSeg ? "text_template" : "caption_template"
        attachPanelViewModel: MaterialSearchAttachPanelItemViewModel {
            Component.onCompleted: {
                searchItem.attachPanelViewModel.panelId = "text-template2"
                searchItem.attachPanelViewModel.setETBasicInfo("text", etSubCategory)
                searchItem.attachPanelViewModel.initSearchHistory()
            }
        }

        onSignalNotifyClickHeycanUrl: {
            attachPanelViewModel.clickHeycanUrl("text",etSubCategory,"click_search")
        }
        onSignalNotifyClickToInput: {
            attachPanelViewModel.clickToInput("text",etSubCategory, "function")
        }
        onSignalRawQueryInputChange: {
            searchResultPanel.baseViewModel.setRawQueryInput(rawInput)
        }
        Component.onCompleted: {
            attachPanelViewModel.setBelongPanelId("text-template2") // TODO panelID
            attachPanelViewModel.enableSuggestion = searchPanelViewModel.enableSuggestion()
        }
    }
    Connections {
        target: searchItem
        function onSignalExitSearch(){
            if(searchResultPanel.visible){
                searchResultPanel.baseViewModel.isVisible = false
                searchResultPanel.visible = false
                //tabControlViewModel.exitSearch() [[[TODO]]]
                searchResultPanel.baseViewModel.exitSearch()
                businessSwitchBtn.setSearchMode(false)
                businessSwitchBtnNew.setSearchMode(false)
            }
        }
        function onSignalSearch(strKeyword,source){
            businessSwitchBtn.setSearchMode(true)
            businessSwitchBtnNew.setSearchMode(true)
            //searchResultPanel.searchKeyword = searchResultPanel.baseViewModel.getAdjustSearchWord(strKeyword)
            searchResultPanel.visible = true
            searchResultPanel.baseViewModel.setSearchBuriedInfo("text", searchItem.etSubCategory,strKeyword,source)
            searchResultPanel.baseViewModel.search(strKeyword,false)
            searchItem.attachPanelViewModel.sendSureSearchActionMsg("text", searchItem.etSubCategory,strKeyword,source)
            //tabControlViewModel.enterSearch() [[[TODO]]]
            searchResultPanel.baseViewModel.isVisible = true
        }
    }

    // Search Result Item
    Item {
        id: resultItem

        anchors {
            left: parent.left
            right: parent.right
            top: searchItem.visible ? searchItem.bottom : parent.top
            bottom: parent.bottom
        }

        CommercialFilterButton {
            id: searchBusinessSwitchBtn
            viewModel: categoryViewModel
            visible: searchResultPanel.visible
            anchors {
                top: parent.top
                right: parent.right
                rightMargin: 12
                topMargin: 12
            }
            width: 24
            height: 24
            onlyShowIcon: true

            canShow: !loadingImage.visible
            textVisible: false
            defaultBGColor: LVColor.White1A
            model: [i18n.tr("pc_all"), i18n.tr("pc_commercial_icon_ok")]
            modelImageSource: ["qrc:/HomeScene/resources/menu_filter.svg", "qrc:/HomeScene/resources/menu_filter_blue.svg"]
        }

        // Results panel
        MaterialSearchResultPanel {
            id: searchResultPanel
            anchors {
                top: searchBusinessSwitchBtn.bottom
                right: parent.right
                left: parent.left
                bottom: parent.bottom
            }
            visible: false
            itemWidth: 62
            itemHeight: 62
            itemRowSpacing: 16
            contentBottomMargin: 16
            showHeaderWhenNoData: false
            defaultNoDataIconPath : "qrc:/MaterialPanel/resource/Base/searchnodata_text.svg"
            panelID: "heycan_function_panel_text_search"
            baseViewModel: searchPanelViewModel
            onSignalNotifyClickHeycanUrl: {
                searchItem.attachPanelViewModel.clickHeycanUrl("text","","search_no_result")
            }

            footerHeight: 22

            footer: FeedFlowLoadMoreItem {
                viewModel: searchResultPanel.baseViewModel.loadMorelModel()
                visible: categoryViewModel.loadStatus !== LoadMoreItemViewModel.Initial
            }
        }

        // Normal content panel
        Item {
            id: normalContentItem
            visible: !searchResultPanel.visible
            anchors.fill: resultItem

            // Category tab
            ScrollView {
                id: categoryScrollView
                visible: true

                ScrollBar.horizontal.policy: ScrollBar.AlwaysOff
                ScrollBar.vertical.policy: ScrollBar.AlwaysOff
                height: {
                    if (root.isExpanded) {
                        console.log("categoryScrollView height: " + categoryFlow.implicitHeight + categoryFlow.height + "：" + root.height)
                        if (root.height >= 347) {
                            return Math.min(130, categoryFlow.implicitHeight)
                        } else {
                            if (root.height * 130 / 347 >= 60) {
                                return root.height * 130 / 347
                            } else {
                                return 60
                            }
                        }
                    } else {
                        return 36
                    }

                }
                anchors {
                    left: parent.left
                    right: categoryFilterAndExpandButton.left
                    rightMargin: 16
                    top: parent.top
                    topMargin: 12
                }
                Flow {
                    id: categoryFlow
                    spacing: 10
                    width: root.isExpanded ?  categoryScrollView.width :undefined
                    height: root.isExpanded ? undefined : 24
                    ListModel {
                        id: categoryModel
                    }
                    anchors.left: parent.left
                    anchors.top: parent.top
                    // anchors.right: categoryFilterAndExpandButton.left - 16
                    // anchors.topMargin: 6

                    Repeater {
                        model: categoryModel

                        delegate: QUIButton {
                            checkable: true
                            hoverEnabled: LVColor.Enable_New_Color_Table ? true : false
                            hoveredMaskColor: LVColor.Fill_Button_Level3
                            defaultColor: indexChecked ? LVColor.Fill_Button_Level3 : LVColor.Fill_Button_Level2
                            defaultBorder.color: LVColor.Brand_Primary_Line
                            defaultBorder.width: indexChecked ? 1 : 0
                            height: 24
                            radius: 21
                            titleFont: LVFont.SubtitleSemibold11
                            textDefaultColor: indexChecked ? LVColor.White0_Text_Primary : LVColor.Grey5_Text_Tertiary
                            textActivedColor: LVColor.White0_Text_Primary
                            title: favorites ? "" : categoryName
                            textLeftMargin: favorites? 0 : 12
                            textRightMargin: favorites? 0 : 12
                            imageLeftMargin: favorites? 9 : 0
                            imageRightMargin: favorites? 9 : 0

                            iconWidth: favorites? 16 : 0
                            iconHeight: favorites? 16 : 0


                            isTextWrap: false
                            defaultIconSource: favorites ? "qrc:/MaterialPanel/resource/Text/templateStar.svg" : ""

                            onClicked: {
                                if (!indexChecked) {
                                    console.log("on click template:" + selectCategoryLabelIndex + ":" + index + ":" + indexChecked)
                                    if (index >= 0 && index < categoryModel.count)
                                        categoryModel.setProperty(index, 'indexChecked', true);
                                    if (root.selectCategoryLabelIndex !== index && root.selectCategoryLabelIndex >= 0 && root.selectCategoryLabelIndex < categoryModel.count) {
                                        categoryModel.setProperty(root.selectCategoryLabelIndex, 'indexChecked', false);
                                    }
                                    root.selectCategoryLabelIndex = index;
                                    if (categoryKey === "__captify_my_templates__") {
                                        root.showMyTemplates = true
                                        root.syncMyTemplates()
                                    } else {
                                        root.showMyTemplates = false
                                        root.categoryViewModel.clickTemplateCategory(categoryKey)
                                    }
                                    scrollToCategoryButtonShow(index)
                                }
                            }
                            Component.onCompleted: {
                                if (index === 0) {
                                    categoryModel.setProperty(index, 'indexChecked', true);
                                    root.selectCategoryLabelIndex = index;
                                }
                            }
                        }

                    }
                    Component.onCompleted: {
                        console.log("categoryScrollView height on completed: " + categoryFlow.implicitHeight + categoryFlow.height)
                    }
                }

                onWidthChanged : {
                    if (root.isExpanded) {
                        categoryFlow.width = categoryScrollView.width
                    }
                }
            }

            Rectangle {
                id: leftGradient
                anchors {
                    left: parent.left
                    top: parent.top
                    topMargin: 12
                }
                width: 12
                height: 24
                visible: {
                    if (root.isExpanded) {
                        return false
                    } else {
                        return categoryScrollView.visible && (categoryScrollView.ScrollBar.horizontal.position > 0)
                    }
                }
                gradient: Gradient {
                    GradientStop {
                        position: 0.5; color: LVColor.Enable_New_Color_Table ? Qt.rgba(38 / 255, 38 / 255, 38 / 255, 1) : Qt.rgba(27 / 255, 27 / 255, 28 / 255, 1)
                    }
                    GradientStop {
                        position: 1.0; color: LVColor.Enable_New_Color_Table ? Qt.rgba(38 / 255, 38 / 255, 38 / 255, 0) : Qt.rgba(27 / 255, 27 / 255, 28 / 255, 0)
                    }
                    orientation:Gradient.Horizontal
                }
            }

            Rectangle {
                id: rightGradient
                anchors {
                    right: categoryFilterAndExpandButton.left
                    top: parent.top
                    topMargin: 12
                    rightMargin: 16
                }
                width: 12
                height: 24
                visible: {
                    if (root.isExpanded) {
                        return false
                    } else {
                        return categoryScrollView.visible && (categoryScrollView.ScrollBar.horizontal.position < 1 - categoryScrollView.ScrollBar.horizontal.size)
                    }
                }
                gradient: Gradient {
                    GradientStop {
                        position: 0.5; color: LVColor.Enable_New_Color_Table ? Qt.rgba(38 / 255, 38 / 255, 38 / 255, 0) : Qt.rgba(27 / 255, 27 / 255, 28 / 255, 0)
                    }
                    GradientStop {
                        position: 1.0; color: LVColor.Enable_New_Color_Table ? Qt.rgba(38 / 255, 38 / 255, 38 / 255, 1) : Qt.rgba(27 / 255, 27 / 255, 28 / 255, 1)
                    }
                    orientation:Gradient.Horizontal
                }
            }

            // Filter button group
            Row {
                visible: true
                id: categoryFilterAndExpandButton
                spacing: 8
                anchors {
                    top: parent.top
                    right: parent.right
                    rightMargin: 12
                    topMargin: 12
                }

                // Commercial switches
                CommercialFilterButton {
                    id: businessSwitchBtn
                    viewModel: categoryViewModel
                    visible: !businessSwitchBtnNew.visible

                    width: 24
                    height: 24
                    onlyShowIcon: true

                    canShow: !loadingImage.visible
                    textVisible: false
                    defaultBGColor: LVColor.White1A
                    model: [i18n.tr("pc_all"), i18n.tr("pc_commercial_icon_ok")]
                    modelImageSource: ["qrc:/HomeScene/resources/menu_filter.svg", "qrc:/HomeScene/resources/menu_filter_blue.svg"]
                }

                QUIButton {
                    id: categoryExpandButton
                    defaultIconSource: root.isExpanded ? "qrc:/MaterialPanel/resource/Text/templateUpArrow.svg" : "qrc:/MaterialPanel/resource/Text/templateDownArrow.svg"
                    antialiasing: true
                    width: 24
                    height: 24
                    iconHeight: 24
                    iconWidth: 24
                    radius: 2
                    defaultColor: LVColor.Clear //LVColor.White1A
                    visible: root.isExpanded ? true : categoryFlow.width >= categoryScrollView.width

                    onClicked: {
                        root.isExpanded = !root.isExpanded
                        if (root.isExpanded) {
                            categoryFlow.height = undefined
                            categoryFlow.width = categoryScrollView.width
                        } else {
                            categoryFlow.width = undefined
                            categoryFlow.height = 24
                        }
                    }
                }
            }

            Rectangle {
                id: splitLine
                height: 2

                color: LVColor.White0A
                visible : categoryScrollView.visible && root.isExpanded
                anchors {
                    left: parent.left
                    top: categoryScrollView.bottom
                    right: parent.right
                    // leftMargin: 12
                    rightMargin: 12
                    topMargin: 12
                }
            }

            // Text template list
            VECollectionView {
                id: collectionClipView
                visible: !root.showMyTemplates
                baseViewModel: root.categoryViewModel
                defaultNoDataIconPath : "qrc:/MaterialPanel/resource/Base/searchnodata_text.svg"   // The empty state diagram displayed when there is no material

                anchors.left: parent.left
                anchors.right: parent.right
                anchors.bottom: parent.bottom
                anchors.top: {
                    if (categoryScrollView.visible) {
                        return root.isExpanded ? splitLine.bottom : categoryScrollView.bottom
                    }
                    return root.top
                }


                color: LVColor.Fill_Background_Level3
                clip: true
                itemWidth: 62
                itemHeight: 62
                itemColSpacing: 16
                itemRowSpacing: 16
                topMargin: 6
                rightMargin: 12
                bottomMargin: 16
                contentTopMargin: 8
                contentBottomMargin: 16

                onBaseViewModelChanged: {
                    if (baseViewModel) {
                        baseViewModel.collectionView = collectionClipView.collectionView
                        baseViewModel.viewDidLoad()
                    }
                }

                onVisibleChanged: {
                    if (visible) {
                        categoryViewModel.movingSelectedItemToVisualArea()
                    }
                }
            }

            
            Item {
                id: myTemplatesPanel
                visible: root.showMyTemplates
                anchors.left: parent.left
                anchors.right: parent.right
                anchors.bottom: parent.bottom
                anchors.top: root.isExpanded ? splitLine.bottom : categoryScrollView.bottom
                anchors.topMargin: 8
                anchors.rightMargin: 12
                anchors.bottomMargin: 8

                GridView {
                    id: myTplGrid
                    anchors.top: parent.top
                    anchors.left: parent.left
                    anchors.right: parent.right
                    anchors.bottom: myTplFooter.top
                    anchors.bottomMargin: 8
                    clip: true
                    cellWidth: Math.max(76, Math.floor(width / Math.max(2, Math.floor(width / 82))))
                    cellHeight: 86
                    model: root.myTemplates

                    delegate: Item {
                        width: myTplGrid.cellWidth
                        height: myTplGrid.cellHeight
                        property bool isSel: root.selectedTplId === modelData.id

                        Rectangle {
                            anchors.fill: parent
                            anchors.margins: 4
                            radius: 6
                            color: maCard.containsMouse ? "#282c36" : "#1c1f26"
                            border.width: isSel ? 1.5 : 1
                            border.color: isSel ? root.captifyAccent : Qt.rgba(1, 1, 1, 0.08)

                            Rectangle {
                                id: previewBox
                                anchors.top: parent.top
                                anchors.left: parent.left
                                anchors.right: parent.right
                                anchors.margins: 4
                                height: 50
                                radius: 4
                                color: "#121216"

                                Text {
                                    anchors.centerIn: parent
                                    text: "Aa"
                                    color: modelData.text_color || "#ffffff"
                                    font.pixelSize: 22
                                    font.bold: !!modelData.bold
                                    font.italic: !!modelData.italic
                                    style: (modelData.stroke_width || 0) > 0 ? Text.Outline : Text.Normal
                                    styleColor: modelData.stroke_color || "#000000"
                                }

                                Rectangle {
                                    visible: !!modelData.has_anim
                                    anchors.left: parent.left
                                    anchors.top: parent.top
                                    anchors.margins: 3
                                    width: 28
                                    height: 12
                                    radius: 3
                                    color: root.captifyAccent
                                    Text {
                                        anchors.centerIn: parent
                                        text: "Anim"
                                        color: "#0b1213"
                                        font.pixelSize: 8
                                        font.weight: Font.DemiBold
                                    }
                                }

                                Rectangle {
                                    visible: !!modelData.is_capcut_preset && !modelData.has_anim
                                    anchors.left: parent.left
                                    anchors.top: parent.top
                                    anchors.margins: 3
                                    width: 34
                                    height: 12
                                    radius: 3
                                    color: "#2f3542"
                                    Text {
                                        anchors.centerIn: parent
                                        text: "Preset"
                                        color: "#e2e8f0"
                                        font.pixelSize: 8
                                        font.weight: Font.DemiBold
                                    }
                                }

                                Rectangle {
                                    visible: !modelData.is_capcut_preset && (maCard.containsMouse || maDel.containsMouse)
                                    anchors.right: parent.right
                                    anchors.top: parent.top
                                    anchors.margins: 3
                                    width: 15
                                    height: 15
                                    radius: 7.5
                                    color: maDel.containsMouse ? "#dc2626" : Qt.rgba(0, 0, 0, 0.7)
                                    Text {
                                        anchors.centerIn: parent
                                        text: "×"
                                        color: "#ffffff"
                                        font.pixelSize: 10
                                    }
                                    MouseArea {
                                        id: maDel
                                        anchors.fill: parent
                                        hoverEnabled: true
                                        cursorShape: Qt.PointingHandCursor
                                        onClicked: {
                                            if (root.selectedTplId === modelData.id) {
                                                root.selectedTplId = ""
                                                root.selectedTplName = ""
                                            }
                                            root.sendTplReq({ op: "delete", id: modelData.id })
                                        }
                                    }
                                }
                            }

                            Text {
                                anchors.top: previewBox.bottom
                                anchors.topMargin: 3
                                anchors.left: parent.left
                                anchors.right: parent.right
                                anchors.leftMargin: 5
                                anchors.rightMargin: 5
                                horizontalAlignment: Text.AlignHCenter
                                elide: Text.ElideRight
                                text: modelData.name || modelData.id
                                color: LVColor.White0_Text_Primary
                                font.pixelSize: 10
                            }

                            MouseArea {
                                id: maCard
                                anchors.fill: parent
                                z: -1
                                hoverEnabled: true
                                cursorShape: Qt.PointingHandCursor
                                onClicked: {
                                    root.selectedTplId = modelData.id
                                    root.selectedTplName = modelData.name || modelData.id
                                }
                                onDoubleClicked: {
                                    root.selectedTplId = modelData.id
                                    root.selectedTplName = modelData.name || modelData.id
                                    root.sendTplReq({ op: "apply", id: modelData.id, restart: true, include_anim: root.applyWithAnim })
                                }
                            }
                        }
                    }
                }

                Text {
                    anchors.centerIn: myTplGrid
                    width: parent.width - 24
                    horizontalAlignment: Text.AlignHCenter
                    wrapMode: Text.WordWrap
                    visible: root.myTemplates.length === 0
                    text: "No saved templates yet.\nSave via CapCut's 'Save as preset', '+ Save', or right-click a caption."
                    color: LVColor.Grey5_Text_Tertiary
                    font.pixelSize: 11
                }

                Column {
                    id: myTplFooter
                    anchors.left: parent.left
                    anchors.right: parent.right
                    anchors.bottom: parent.bottom
                    spacing: 6

                    Text {
                        visible: root.myTplStatus.length > 0
                        width: parent.width
                        elide: Text.ElideRight
                        text: root.myTplStatus
                        color: LVColor.White0_Text_Primary
                        font.pixelSize: 10
                    }

                    Row {
                        width: parent.width
                        spacing: 6
                        Rectangle {
                            width: 15
                            height: 15
                            radius: 3
                            color: root.applyWithAnim ? root.captifyAccent : "#2a2e38"
                            border.width: 1
                            border.color: root.applyWithAnim ? root.captifyAccent : Qt.rgba(1, 1, 1, 0.22)
                            Text {
                                anchors.centerIn: parent
                                visible: root.applyWithAnim
                                text: "✓"
                                color: "#0b1213"
                                font.pixelSize: 9
                                font.bold: true
                            }
                            MouseArea {
                                anchors.fill: parent
                                cursorShape: Qt.PointingHandCursor
                                onClicked: root.applyWithAnim = !root.applyWithAnim
                            }
                        }
                        Text {
                            anchors.verticalCenter: parent.verticalCenter
                            text: "Include animation (off = clean style)"
                            color: LVColor.Grey5_Text_Tertiary
                            font.pixelSize: 10
                            MouseArea {
                                anchors.fill: parent
                                cursorShape: Qt.PointingHandCursor
                                onClicked: root.applyWithAnim = !root.applyWithAnim
                            }
                        }
                    }

                    Row {
                        width: parent.width
                        spacing: 6

                        Rectangle {
                            width: Math.max(80, parent.width - 104)
                            height: 26
                            radius: 5
                            color: root.selectedTplId.length > 0
                                ? (maApplyTpl.containsMouse ? Qt.lighter(root.captifyAccent, 1.12) : root.captifyAccent)
                                : "#2a2e38"
                            border.width: 1
                            border.color: root.selectedTplId.length > 0 ? Qt.rgba(1, 1, 1, 0.18) : Qt.rgba(1, 1, 1, 0.10)
                            Text {
                                anchors.centerIn: parent
                                text: root.selectedTplId.length > 0 ? "Apply & Reload" : "Select template"
                                color: root.selectedTplId.length > 0 ? "#0b1213" : "#9aa0aa"
                                font.pixelSize: 11
                                font.weight: Font.DemiBold
                            }
                            MouseArea {
                                id: maApplyTpl
                                anchors.fill: parent
                                hoverEnabled: true
                                enabled: root.selectedTplId.length > 0
                                cursorShape: Qt.PointingHandCursor
                                onClicked: root.sendTplReq({ op: "apply", id: root.selectedTplId, restart: true, include_anim: root.applyWithAnim })
                            }
                        }

                        Rectangle {
                            width: 66
                            height: 26
                            radius: 5
                            color: maSaveCur.containsMouse ? "#383d49" : "#2a2e38"
                            border.width: 1
                            border.color: Qt.rgba(1, 1, 1, 0.10)
                            Text {
                                anchors.centerIn: parent
                                text: "+ Save"
                                color: "#f1f1f4"
                                font.pixelSize: 11
                            }
                            MouseArea {
                                id: maSaveCur
                                anchors.fill: parent
                                hoverEnabled: true
                                cursorShape: Qt.PointingHandCursor
                                onClicked: {
                                    var h = root.findCaptifyHook()
                                    if (h) h.openSaveTplSeq = h.openSaveTplSeq + 1
                                }
                            }
                        }

                        Rectangle {
                            width: 26
                            height: 26
                            radius: 5
                            color: maTplDir.containsMouse ? "#383d49" : "#2a2e38"
                            border.width: 1
                            border.color: Qt.rgba(1, 1, 1, 0.10)
                            Text {
                                anchors.centerIn: parent
                                text: "..."
                                color: "#f1f1f4"
                                font.pixelSize: 11
                            }
                            MouseArea {
                                id: maTplDir
                                anchors.fill: parent
                                hoverEnabled: true
                                cursorShape: Qt.PointingHandCursor
                                onClicked: root.sendTplReq({ op: "open_folder" })
                            }
                        }
                    }
                }
            }

            LoadTipPanel {
                id: loadingImage
                anchors.fill: parent
                visible: !root.showMyTemplates && categoryViewModel && (categoryViewModel.loadStatus === VEEffectCollectionViewModel.Loading || categoryViewModel.loadStatus === VEEffectCollectionViewModel.LoadError)
                isLoading: categoryViewModel && categoryViewModel.loadStatus === VEEffectCollectionViewModel.Loading
                anchors.centerIn: parent
                onSignalRetry: {
                    init()
                }
            }
        }
    }

    Connections {
        // Add classification in level 3 tab
        function onSignalAddCategory(favorites, categoryKey, categoryName) {
            if (!AccountQmlContext.isLogin && favorites)
                return
                
            var insertAt = categoryModel.count
            if (categoryModel.count >= 2 && categoryModel.get(1).categoryKey === "__captify_my_templates__") {
                insertAt = categoryModel.count
            }
            categoryModel.insert(insertAt, {
                    "favorites": favorites,
                    "categoryName": categoryName,
                    "categoryKey": categoryKey,
                    "indexChecked": false
            });
            root.ensureMyTemplatesCategory()
        }

        function onClearCategoryModel() {
            categoryModel.clear()
            root.ensureMyTemplatesCategory()
        }

        // Notify the current category when scrolling
        function onScrollToCategory(categoryKey) {
            var index = -1
            for (var i = 0; i < categoryModel.count; i++)  {
                if (categoryKey === categoryModel.get(i).categoryKey) {
                    index = i
                    break
                }
            }
            if (index === -1) {
                return
            }

            if (!categoryModel.get(index).indexChecked) {
                console.log("on click template scroll:" + selectCategoryLabelIndex + ":" + index + ":" + categoryModel.get(index).indexChecked)
                if (index >= 0 && index < categoryModel.count)
                    categoryModel.setProperty(index, 'indexChecked', true);
                if (root.selectCategoryLabelIndex !== index && root.selectCategoryLabelIndex >= 0 && root.selectCategoryLabelIndex < categoryModel.count) {
                    categoryModel.setProperty(root.selectCategoryLabelIndex, 'indexChecked', false);
                }
                root.selectCategoryLabelIndex = index;
                scrollToCategoryButtonShow(index)
            }
        }

        function onShowFuncAssisUseGuide() {
            recommendGuide.guideLoaderActive = categoryViewModel.needShowFuncAssisUseGuide
        }

        target: categoryViewModel
    }

    onCategoryViewModelChanged: {
        init()
    }

    function init() {
        if(visible && categoryViewModel) {
            categoryViewModel.getData()
        }
    }

    // Level 3 tab: If the clicked button does not display, you need to scroll to display it
    function scrollToCategoryButtonShow(index) {
        if (root.isExpanded) {
            // The range that can be displayed currently
            var scrollBarSize = categoryScrollView.ScrollBar.vertical.size

            var visibleAreaStart = categoryScrollView.ScrollBar.vertical.position *
                                    (categoryScrollView.contentHeight - categoryScrollView.height) / (1 - scrollBarSize)
            var visibleAreaEnd = visibleAreaStart + categoryScrollView.height
            // Plus spacing
            var startHeight = categoryFlow.children[index].y
            var endHeight = categoryFlow.children[index].y + categoryFlow.children[index].height

            console.log("visibleAreaStart : " + visibleAreaStart + " : " + startHeight + " : " + visibleAreaEnd + " : " + endHeight)
            if ((startHeight >= visibleAreaStart && endHeight <= visibleAreaEnd) ||
                (startHeight <= visibleAreaStart && endHeight >= visibleAreaEnd)) {
                return
            }
            // Close to the left
            if ((startHeight + endHeight) / 2 < (visibleAreaStart + visibleAreaEnd) / 2) {
                categoryScrollView.ScrollBar.vertical.position = (startHeight) * (1 - scrollBarSize) / (categoryScrollView.contentHeight - categoryScrollView.height)
            } else {
                categoryScrollView.ScrollBar.vertical.position = (endHeight - categoryScrollView.height) * (1 - scrollBarSize) / (categoryScrollView.contentHeight - categoryScrollView.height)
            }
        } else {
            // The range that can be displayed currently
            var scrollBarSize = categoryScrollView.ScrollBar.horizontal.size

            var visibleAreaStart = categoryScrollView.ScrollBar.horizontal.position *
                                    (categoryScrollView.contentWidth - categoryScrollView.width) / (1 - scrollBarSize)
            var visibleAreaEnd = visibleAreaStart + categoryScrollView.width
            // Plus spacing
            var startWidth = categoryFlow.children[index].x
            var endWidth = categoryFlow.children[index].x + categoryFlow.children[index].width

            console.log("visibleAreaStart : " + visibleAreaStart + " : " + startWidth + " : " + visibleAreaEnd + " : " + endWidth)
            if ((startWidth >= visibleAreaStart && endWidth <= visibleAreaEnd) ||
                (startWidth <= visibleAreaStart && endWidth >= visibleAreaEnd)) {
                return
            }
            // Close to the left
            if ((startWidth + endWidth) / 2 < (visibleAreaStart + visibleAreaEnd) / 2) {
                categoryScrollView.ScrollBar.horizontal.position = (startWidth) * (1 - scrollBarSize) / (categoryScrollView.contentWidth - categoryScrollView.width)
            } else {
                categoryScrollView.ScrollBar.horizontal.position = (endWidth - categoryScrollView.width) * (1 - scrollBarSize) / (categoryScrollView.contentWidth - categoryScrollView.width)
            }
        }
    }

    UseGuideNew {
        id: recommendGuide
        transientParent: root.Window.window
        bubbleType: PopupWinMgrDefine.UserBubbleAIGroup
        scene: PopupWinMgrDefine.kEditorScene
        needWindow: true
        text: i18n.tr("pc_recommend_change_captions_style_tip")
        btnText: i18n.tr("pc_organizer_onboarding_btn")
        direction: "left"
        visible: guideLoaderActive
        hasVideo: false
        deltaYOffset: height / 2 - 12
        objHOffset: 0
        objHCenter: false
        width: 176+12
        autoplay: false
        enableAutoClose: true
        z: 320
        guideLoaderVisible: guideLoaderActive

        Connections{
            target: root.Window.window

            function onXChanged() {
                if (recommendGuide.visible) {
                    recommendGuide.showWindow();
                }
            }
            function onYChanged() {
                if (recommendGuide.visible) {
                    recommendGuide.showWindow();
                }
            }
            function onHeightChanged() {
                if (recommendGuide.visible) {
                    recommendGuide.showWindow();
                }
            }
            function onWidthChanged() {
                if (recommendGuide.visible) {
                    recommendGuide.showWindow();
                }
            }
        }

        function closeWindow() {
            if (recommendGuide.visible) {
                recommendGuide.closeUseGuidePanel()
            }
        }
        
        function moveWindow() {
            if (recommendGuide.visible) {
                recommendGuide.showWindow()
            }
        }
        
        function showWindow() {
            console.log("template show use guide")
            x = collectionClipView.mapToGlobal(0, 0).x - recommendGuide.width
            y = collectionClipView.mapToGlobal(0, 0).y - recommendGuide.deltaYOffset
            console.log("use guide pos:", x, y)
            recommendGuide.showUseGuidePanel(x, y)

            if (root.viewModel) {
                root.viewModel.userGuideViewed()
            }
        }
    }
}
