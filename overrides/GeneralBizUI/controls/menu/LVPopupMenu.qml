import QtQuick
import QtQuick.Controls
import GeneralBiz
import FusionUI
import TimeLine

import VECreator
import GeneralBizUI
/*
* Long-term maintenance
*/
LVMenu {
    id: root
    
    /*
    * see: CommandItem.h
    * The properties that must be passed in are: checked, itemVisible, separator, subItems
    * The attributes passed in according to delegate (can be customized, default is VEShortcutMenuItem): text, enabled, shortcut
    * Click: Call the clickItem interface
    */
    property var items: []
    /*
    * Two interfaces need to be provided: clickMenuItem onCloseMenu
    */
    property var itemHandler : null
    signal click(var v)
    
    property var actionArray : []
    property var menuArray : []
    property var itemArray : []
    property bool isShowed : false
    property bool newStyle: false

    modal: true
    closePolicy: Popup.CloseOnPressOutside
    menuItemPreferWidth: 170

    delegate: VEShortcutMenuItem {
        id: menuItem
        menuSpacing: root.menuSpacing
        newStyle: root.newStyle

        // modelData: is the incoming parameter of LVPopupMenu createObject
        property var modelData
        text: menuItem.modelData?.text ?? ""
        actionEnabled: menuItem.modelData?.enabled ?? true
        enabled: actionEnabled || (menuItem.modelData?.menuAllowDisabledClick ?? false)
        checked: menuItem.modelData?.checked ?? false

        readonly property bool capP4f: (typeof captifyState !== "undefined" && captifyState) ? !!captifyState.p4fVisuals : false

        vipIdentifier: capP4f ? "" : (menuItem.modelData?.vipIdentifier ?? "")
        amount: menuItem.modelData?.vipAmount ?? 1
        onlyShowVipIcon: capP4f ? false : (menuItem.modelData?.menuOnlyShowVipIcon ?? false)
        showVipIconForCredits: capP4f ? false : (menuItem.modelData?.menuShowVipIconForCredits ?? false)
        isVIP: capP4f ? false : (menuItem.modelData?.showVipIcon ?? false)
        isLimitFree: capP4f ? false : (menuItem.modelData?.isLimitFree ?? false)
        isShowLimitCount: menuItem.modelData?.isShowLimitCount
        remainingCount: menuItem.modelData?.remainingCount
        customTailText: menuItem.modelData?.customTailText
        tip: menuItem.modelData?.tip
        extraImageUrl: menuItem.modelData?.extraImage
        helpTip: menuItem.modelData?.helpTip
        showFeatureDots: menuItem.modelData?.showFeatureDots
        itemHasIcon: menuItem.modelData?.useIconForMenu
        menuIconSize: menuItem.modelData?.menuIconSize ?? 0
        iconImageUrl: menuItem.modelData?.icon
        action: Action { 
            shortcut: menuItem.modelData.shortcut
        }
        Component.onCompleted: {
            if (menuItem.subMenu) {
                menuItem.modelData = menuItem.subMenu.modelData
                menuHasIcon = menuItem.subMenu.menuHasIcon
                menuItemData = menuItem.subMenu.menuItemData
                menuItemHandler = menuItem.subMenu.menuItemHandler
            }
        }
    }

    function captifySyncMenuTheme() {
        try {
            if (visible && typeof captifyState !== "undefined" && captifyState && captifyState.themeEnabled && captifyState.themeSurface && captifyState.themeSurface.length > 0) {
                if (root.background && root.background.color !== undefined) {
                    root.background.color = captifyState.themeSurface
                }
            }
        } catch (e) {}
    }

    onVisibleChanged: {
        appContext.updatePopupList(this, visible);
        if (visible) {
            captifySyncMenuTheme()
        }
    }
    onAboutToShow: {
        captifySyncMenuTheme()
        if (isShowed) {
            return;
        }
        isShowed = true;
        initActions(root, items);
    }

    onClosed: {
        isShowed = false;
        clearActions(root);
        if (itemHandler) {
            itemHandler.onCloseMenu()
        }
    }
    
    function captifyFindHook() {
        try {
            if (typeof captifyHook !== "undefined" && captifyHook) return captifyHook
        } catch (eg) {}
        var starts = []
        try {
            var win = root.Window.window
            if (win && win.transientParent && win.transientParent.contentItem) {
                starts.push(win.transientParent.contentItem)
            }
            if (win && win.contentItem) starts.push(win.contentItem)
        } catch (e0) {}
        try {
            if (root.parent) {
                var p = root.parent
                while (p.parent) p = p.parent
                starts.push(p)
            }
        } catch (e1) {}
        if (starts.length === 0) return null
        for (var s = 0; s < starts.length; s++) {
            var st = [starts[s]]
            var n = 0
            while (st.length > 0 && n < 25000) {
                var it = st.pop()
                if (!it) continue
                n++
                try {
                    if (it.objectName === "CaptifyTitleHook") return it
                } catch (eo) { continue }
                try {
                    var ks = it.children
                    for (var k = 0; ks && k < ks.length; k++) st.push(ks[k])
                } catch (e) {}
                try {
                    var ds = it.data
                    for (var d = 0; ds && d < ds.length; d++) {
                        if (ds[d] && ds[d].objectName === "CaptifyTitleHook") return ds[d]
                    }
                } catch (e2) {}
            }
        }
        return null
    }

    function captifyCollectMenuText(list, out, depth) {
        if (!list || depth > 3) return
        for (var i = 0; i < list.length; i++) {
            var it = list[i]
            if (!it) continue
            var s = ""
            try { s += " " + (it.text || "") } catch (e0) {}
            try { s += " " + (it.functionName || "") } catch (e1) {}
            try { s += " " + (it.desc || "") } catch (e2) {}
            if (s.length > 0) out.push(s.toLowerCase())
            try {
                if (it.subItems && it.subItems.length > 0) {
                    captifyCollectMenuText(it.subItems, out, depth + 1)
                }
            } catch (e3) {}
        }
    }

    function captifyHasCaptionCtx(list) {
        if (!list) return false
        var parts = []
        captifyCollectMenuText(list, parts, 0)
        if (parts.length === 0) return false
        var hasTextHit = false
        var hasCompound = false
        var hasMediaOnly = false
        for (var i = 0; i < parts.length; i++) {
            var tx = parts[i]
            if (
                tx.indexOf("caption") >= 0
                || tx.indexOf("subtitle") >= 0
                || tx.indexOf("text-to-speech") >= 0
                || tx.indexOf("text to speech") >= 0
                || tx.indexOf("speech to text") >= 0
                || tx.indexOf("speech-to-text") >= 0
                || tx.indexOf("edit text") >= 0
                || tx.indexOf("text template") >= 0
                || tx.indexOf("split text") >= 0
                || tx.indexOf("lyric") >= 0
                || tx.indexOf("readaloud") >= 0
                || tx.indexOf("read aloud") >= 0
                || tx.indexOf("text_to_speech") >= 0
                || tx.indexOf("recognize") >= 0
                || tx.indexOf("apply to all") >= 0
                || tx.indexOf("save as preset") >= 0
                || tx.indexOf("save preset") >= 0
                || tx.indexOf("convert to subtitle") >= 0
                || tx.indexOf("convert to caption") >= 0
                || tx.indexOf("export captions") >= 0
                || tx.indexOf("auto-caption") >= 0
            ) {
                hasTextHit = true
            }
            if (tx.indexOf("compound") >= 0 || tx.indexOf("segmentcombination") >= 0) {
                hasCompound = true
            }
            if (
                tx.indexOf("extract audio") >= 0
                || tx.indexOf("separate audio") >= 0
                || tx.indexOf("replace clip") >= 0
                || tx.indexOf("replace video") >= 0
                || tx.indexOf("freeze") >= 0
                || tx.indexOf("reverse") >= 0
                || tx.indexOf("mirror") >= 0
                || tx.indexOf("crop") >= 0
                || tx.indexOf("motion blur") >= 0
                || tx.indexOf("stabilize") >= 0
                || tx.indexOf("optical flow") >= 0
                || tx.indexOf("noise reduction") >= 0
                || tx.indexOf("vocal isolation") >= 0
                || tx.indexOf("extract_audio") >= 0
                || tx.indexOf("beats") >= 0
            ) {
                hasMediaOnly = true
            }
        }
        if (hasTextHit) return true
        return hasCompound && !hasMediaOnly
    }

    function hasChecked(items) {
        for (let i = 0; i < items.length; i++) {
            let itemData = items[i]
            if(itemData?.checked ?? false) {
                return true
            }
        }
        return false
    }

    function hasIcon(items) {
        for (let i = 0; i < items.length; i++) {
            let itemData = items[i]
            if(itemData?.useIconForMenu ?? false) {
                return true
            }
        }
        return false
    }

    function initActions(container, items) {
        let item_checkable = hasChecked(items);
        let menuHasIcon = hasIcon(items);
        for (let i = 0; i < items.length; i++) {
            let itemData = items[i]
            if(!(itemData?.itemVisible ?? true) ) {
                continue;
            }

            if (itemData?.separator ?? false) {
                let separator = separatorComponent.createObject(container);
                container.addItem(separator);
                container.itemArray.push(separator);
            } else if (itemData.subItems.length == 0) {
                let action = root.delegate.createObject(container, {
                    modelData: itemData,
                    checkable: item_checkable,
                    menuItemData: itemData,
                    menuItemHandler: itemHandler,
                    menuHasIcon: menuHasIcon
                })
                action.triggered.connect(function(){
                    VEBuriedPointParamPool.click_function_action_type = "rightclick"
                    root.close();
                    click(itemData)
                    if (itemHandler) {
                        itemHandler.clickMenuItem(itemData)
                    } else {
                        itemData.clickItem();
                    }
                });
    
                container.addItem(action)
                container.itemArray.push(action);
            } else {
                let subMenu = subMenuComponent.createObject(container, {
                    modelData: itemData,
                    menuHasIcon: menuHasIcon,
                    menuItemData: itemData,
                    menuItemHandler: itemHandler
                });
                container.addMenu(subMenu);
                container.menuArray.push(subMenu);
            }
        }
        if (container === root && captifyHasCaptionCtx(items)) {
            let sepCap = separatorComponent.createObject(container);
            container.addItem(sepCap);
            container.itemArray.push(sepCap);
            let saveAct = root.delegate.createObject(container, {
                modelData: {
                    text: "Save as caption template",
                    enabled: true,
                    checked: false,
                    itemVisible: true,
                    separator: false,
                    shortcut: "",
                    subItems: []
                },
                checkable: item_checkable,
                menuHasIcon: menuHasIcon
            });
            let hookAtBuild = captifyFindHook();
            saveAct.triggered.connect(function() {
                var h = null;
                try { h = captifyFindHook() || hookAtBuild; } catch (e0) { h = hookAtBuild; }
                if (h) {
                    try { h.openSaveTplSeq = h.openSaveTplSeq + 1; } catch (e1) {}
                }
                root.close();
            });
            container.addItem(saveAct);
            container.itemArray.push(saveAct);
            let unlockAct = root.delegate.createObject(container, {
                modelData: {
                    text: "Unlock templates for local captions",
                    enabled: true,
                    checked: false,
                    itemVisible: true,
                    separator: false,
                    shortcut: "",
                    subItems: []
                },
                checkable: item_checkable,
                menuHasIcon: menuHasIcon
            });
            unlockAct.triggered.connect(function() {
                var h = null;
                try { h = captifyFindHook() || hookAtBuild; } catch (e0) { h = hookAtBuild; }
                if (h) {
                    try {
                        h.tplReqJson = JSON.stringify({ op: "unlock_local_captions", restart: true });
                        h.tplReqSeq = h.tplReqSeq + 1;
                    } catch (e1) {}
                }
                root.close();
            });
            container.addItem(unlockAct);
            container.itemArray.push(unlockAct);
        }
    }

    function clearActions(container) {
        for (let i = 0; i < container.actionArray.length; i++) {
            container.removeAction(container.actionArray[i])
        }
        container.actionArray = [];
        for (let i = 0; i < container.menuArray.length; i++) {
            container.removeMenu(container.menuArray[i])
        }
        container.menuArray = [];

        for (let i = 0; i < container.itemArray.length; i++) {
            container.removeItem(container.itemArray[i])
        }
        container.itemArray = [];
    }


    Component {
        id: separatorComponent
        LVMenu.LVMenuSeparator {}
    }

    Component {
        id: subMenuComponent
        LVMenu {
            id: sub
            property var modelData
            property bool menuHasIcon: false
            property var menuItemData: null
            property var menuItemHandler: null
            property var items: sub.modelData.subItems

            property bool showVipIcon: sub.modelData.showVipIcon
            property bool isLimitFree: sub.modelData.isLimitFree
            property string vipIdentifier: sub.modelData.vipIdentifier

            property var actionArray : []
            property var menuArray : []
            property var itemArray : []

            title: modelData.text

            onAboutToShow: {
                initActions(sub, items);
                if (modelData) {
                    modelData.showSubMenu()
                }
            }
            onClosed: {
                clearActions(sub);
            }
            delegate: root.delegate
        }
    }
}
