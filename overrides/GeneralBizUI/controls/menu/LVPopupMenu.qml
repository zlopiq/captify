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

        vipIdentifier: menuItem.modelData?.vipIdentifier ?? ""
        amount: menuItem.modelData?.vipAmount ?? 1
        onlyShowVipIcon: menuItem.modelData?.menuOnlyShowVipIcon ?? false
        showVipIconForCredits: menuItem.modelData?.menuShowVipIconForCredits ?? false
        isVIP: menuItem.modelData?.showVipIcon ?? false
        isLimitFree: menuItem.modelData?.isLimitFree ?? false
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

    onVisibleChanged: {
        appContext.updatePopupList(this, visible);
    }
    onAboutToShow: {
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
        var win = root.Window.window
        var start = win && win.contentItem ? win.contentItem : null
        if (!start) return null
        var st = [start]
        var n = 0
        while (st.length > 0 && n < 20000) {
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
        return null
    }

    function captifyHasCaptionCtx(list) {
        if (!list) return false
        for (var i = 0; i < list.length; i++) {
            var it = list[i]
            if (!it) continue
            var tx = ""
            try { tx += " " + (it.text || "") } catch (e0) {}
            try { tx += " " + (it.functionName || "") } catch (e1) {}
            try { tx += " " + (it.desc || "") } catch (e2) {}
            tx = tx.toLowerCase()
            if (
                tx.indexOf("caption") >= 0
                || tx.indexOf("subtitle") >= 0
                || tx.indexOf("text to speech") >= 0
                || tx.indexOf("edit text") >= 0
                || tx.indexOf("text template") >= 0
                || tx.indexOf("split text") >= 0
                || tx.indexOf("lyric") >= 0
                || tx.indexOf("speech to text") >= 0
                || tx.indexOf("apply to all") >= 0
                || tx.indexOf("save as preset") >= 0
                || tx.indexOf("text_to_speech") >= 0
                || tx.indexOf("readaloud") >= 0
                || tx.indexOf("recognize") >= 0
            ) {
                return true
            }
        }
        return false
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
                    text: "Save caption template",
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
            saveAct.triggered.connect(function() {
                root.close();
                try {
                    var h = captifyFindHook();
                    if (h) {
                        h.openSaveTplSeq = h.openSaveTplSeq + 1;
                    }
                } catch (e) {}
            });
            container.addItem(saveAct);
            container.itemArray.push(saveAct);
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
