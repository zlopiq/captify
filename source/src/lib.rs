mod caption_tpl;
mod cce;
mod updater;

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::env;
use std::ffi::{c_char, c_void, CStr};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

#[link_section = ".qtmetad"]
#[used]
static QT_PLUGIN_META: [u8; 112] = [
    81, 84, 77, 69, 84, 65, 68, 65, 84, 65, 32, 33, 0, 6, 2, 0, 191, 2, 120, 48, 111, 114, 103,
    46, 113, 116, 45, 112, 114, 111, 106, 101, 99, 116, 46, 81, 116, 46, 81, 71, 101, 110, 101,
    114, 105, 99, 80, 108, 117, 103, 105, 110, 70, 97, 99, 116, 111, 114, 121, 73, 110, 116, 101,
    114, 102, 97, 99, 101, 3, 109, 67, 97, 112, 116, 105, 102, 121, 80, 108, 117, 103, 105, 110, 4,
    161, 100, 75, 101, 121, 115, 129, 103, 99, 97, 112, 116, 105, 102, 121, 255, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0,
];

const NATIVE_BAR_QML_FULL: &str = r##"
import QtQuick
import GeneralBiz

Item {
    id: captifyRoot
    objectName: "CaptifyNativeBar"
    x: 147
    y: 7
    width: rowBar.implicitWidth
    height: 22
    z: 99999

    property int captifyClicks: 0
    property int cceClicks: 0
    property int updateClicks: 0
    property string updateVer: ""
    property string accentHex: "#a855f7"
    property string btnLabel: "Captify"
    property string cceLabel: "P4F Export"
    property bool cceBusy: false
    property bool showMainBtn: true
    property bool showCceBtn: true
    property bool p4fVisuals: true
    property bool captionTplEnabled: false
    property int pendingCmdSeq: 0
    property string pendingCmdName: ""
    property string lastCmdResult: ""

    function matchCmd(it, low) {
        if (!it) return false
        var fn = (it.functionName ? ("" + it.functionName) : "").toLowerCase()
        var tx = (it.text ? ("" + it.text) : "").toLowerCase()
        var ds = (it.desc ? ("" + it.desc) : "").toLowerCase()
        if (low === "selectall") {
            return fn === "selectall" || fn.indexOf("selectall") >= 0 || tx === "select all"
        } else if (low === "compound") {
            return fn === "segmentcombination" || tx.indexOf("create compound") >= 0
        } else if (low === "preprocess") {
            return fn === "precompilecombination" || fn.indexOf("precompile") >= 0 || tx.indexOf("pre-process") >= 0 || ds.indexOf("pre-process") >= 0
        } else if (low === "uncompound") {
            return fn === "segmentremovecombination" || tx.indexOf("undo compound") >= 0 || tx.indexOf("ungroup compound") >= 0
        } else if (low === "settings") {
            return fn.indexOf("setting") >= 0 || tx === "settings"
        }
        return false
    }

    function triggerCmdItem(it) {
        try {
            CommandMgr.onShortCut(it.type)
        } catch (e) {
            try { it.clickItem() } catch (e2) {}
        }
        lastCmdResult = "ok:" + it.functionName + ":" + it.text + ":" + it.type
        return true
    }

    function scanList(list, low) {
        if (!list) return false
        for (var i = 0; i < list.length; i++) {
            var it = list[i]
            if (!it) continue
            if (matchCmd(it, low)) {
                return triggerCmdItem(it)
            }
            if (it.subItems && it.subItems.length > 0) {
                if (scanList(it.subItems, low)) return true
            }
        }
        return false
    }

    function runCapCutCmd(targetName) {
        var low = targetName.toLowerCase()
        try {
            if (scanList(CommandMgr.editorShortCutList, low)) return true
            if (scanList(CommandMgr.playerShortCutList, low)) return true
            for (var t = 0; t < 400; t++) {
                var obj = CommandMgr.findCmdForQml(t)
                if (obj && matchCmd(obj, low)) {
                    return triggerCmdItem(obj)
                }
            }
        } catch (e) {
            lastCmdResult = "err:" + e
            return false
        }
        lastCmdResult = "not_found:" + targetName
        return false
    }

    onPendingCmdSeqChanged: {
        if (pendingCmdName.length > 0) {
            runCapCutCmd(pendingCmdName)
        }
    }

    property bool themeEnabled: false
    property string themeBg: "#0a0a0f"
    property string themeSurface: "#121218"
    property string themeCard: "#1b1b24"
    property string themeAccent: "#a855f7"
    property int themeRev: 0
    property var savedEdCols: []

    function safeHex(s) {
        if (!s || typeof s !== "string") return "#1e1e2e"
        var h = s.trim()
        if (h.charAt(0) !== "#") return "#1e1e2e"
        h = h.substring(1)
        if (h.length === 8) h = h.substring(2)
        if (h.length !== 6) return "#1e1e2e"
        var r = parseInt(h.substring(0, 2), 16)
        var g = parseInt(h.substring(2, 4), 16)
        var b = parseInt(h.substring(4, 6), 16)
        if (r <= 2 && g <= 2 && b <= 2) return "#08080b"
        var p = function(n) { var x = n.toString(16); return x.length < 2 ? "0" + x : x }
        return "#" + p(r) + p(g) + p(b)
    }

    function findSavedEd(arr, obj) {
        for (var i = 0; i < arr.length; i++) {
            if (arr[i].obj === obj) return arr[i]
        }
        return null
    }

    function applyEditorTheme() {
        var root = captifyRoot.parent
        if (!root) return
        var list = savedEdCols.slice()
        if (!themeEnabled) {
            for (var r = 0; r < list.length; r++) {
                try { list[r].obj.color = list[r].val } catch (er) {}
            }
            savedEdCols = list
            return
        }
        var sSf = safeHex(themeSurface)
        var sBg = safeHex(themeBg)
        var st = [root]
        var n = 0
        while (st.length > 0 && n < 14000) {
            var it = st.pop()
            if (!it || it === captifyRoot || it.objectName === "CaptifyNativeBar") continue
            n++
            try {
                if (it.visible && it.color !== undefined && !it.gradient) {
                    var c = it.color
                    var nm = ("" + it).split("(")[0]
                    var isColView = nm.indexOf("VECollectionView") >= 0
                    var isColItem = nm.indexOf("QUICollectionViewItemView") >= 0
                    var isTree = nm.indexOf("NewVETree") >= 0
                    var isPanelRect = false
                    var isLogoBox = false
                    var hasBorder = false
                    try { hasBorder = !!(it.border && it.border.width > 0) } catch (eb) {}
                    if (!isColView && !isColItem && !isTree && !hasBorder && (nm.indexOf("QQuickRectangle") >= 0 || nm.indexOf("QUIShapeRectangle") >= 0)) {
                        var pw = Math.round(it.width || 0)
                        var ph = Math.round(it.height || 0)
                        if (pw >= 30 && pw <= 140 && ph >= 16 && ph <= 40 && it.z <= 0) {
                            var lpt = it.mapToItem ? it.mapToItem(root, 0, 0) : { x: it.x, y: it.y }
                            var lpx = Math.round(lpt.x)
                            var lpy = Math.round(lpt.y)
                            if (lpx >= 0 && lpx <= 95 && lpy >= 0 && lpy <= 40 && c && typeof c.r === "number") {
                                var lr = Math.round(c.r * 255), lg = Math.round(c.g * 255), lb = Math.round(c.b * 255)
                                if (c.a <= 0.01 || (lr <= 12 && lg <= 12 && lb <= 12)) {
                                    isLogoBox = true
                                }
                            }
                        }
                        if (!isLogoBox && pw >= 80 && ph >= 50 && it.z <= 0 && c && typeof c.a === "number" && c.a <= 0.01) {
                            var pt = it.mapToItem ? it.mapToItem(root, 0, 0) : { x: it.x, y: it.y }
                            var px = Math.round(pt.x)
                            var py = Math.round(pt.y)
                            var parNm = it.parent ? ("" + it.parent).split("(")[0] : ""
                            if (pw >= 90 && ph >= 220 && px < 560 && py >= 60 && py <= 260 && pw <= 620) {
                                isPanelRect = true
                            } else if (parNm.indexOf("VECollectionView") >= 0 || parNm.indexOf("NewVETree") >= 0 || parNm.indexOf("QUICollectionViewItemView") >= 0) {
                                isPanelRect = true
                            }
                        }
                    }
                    if (isLogoBox) {
                        var lrec = findSavedEd(list, it)
                        if (!lrec) {
                            lrec = { obj: it, val: Qt.rgba(c.r, c.g, c.b, c.a) }
                            list.push(lrec)
                        }
                        it.color = sBg
                    } else if (isColView || isColItem || isTree || isPanelRect) {
                        var rec = findSavedEd(list, it)
                        if (!rec) {
                            if (c && typeof c.r === "number" && c.a <= 0.01) {
                                rec = { obj: it, val: Qt.rgba(c.r, c.g, c.b, c.a) }
                                list.push(rec)
                            }
                        }
                        if (rec) {
                            it.color = sSf
                        }
                    } else if (c && typeof c.r === "number" && c.a >= 0.99) {
                        var rr = Math.round(c.r * 255), gg = Math.round(c.g * 255), bb = Math.round(c.b * 255)
                        if (rr === 0 && gg === 0 && bb === 0 && it.width >= 90 && it.height >= 90) {
                            var rec2 = findSavedEd(list, it)
                            if (!rec2) {
                                rec2 = { obj: it, val: Qt.rgba(c.r, c.g, c.b, c.a) }
                                list.push(rec2)
                            }
                            it.color = sBg
                        }
                    }
                }
            } catch (e) {}
            try {
                var ks = it.children
                for (var k = 0; ks && k < ks.length; k++) st.push(ks[k])
            } catch (e2) {}
        }
        savedEdCols = list
    }

    onThemeRevChanged: edThemeDelay.restart()
    Timer {
        id: edThemeDelay
        interval: 250
        repeat: false
        onTriggered: captifyRoot.applyEditorTheme()
    }
    Timer {
        interval: 1500
        repeat: true
        running: true
        onTriggered: captifyRoot.applyEditorTheme()
    }
    Row {
        id: rowBar
        visible: false
        spacing: 6
        Rectangle {
            visible: captifyRoot.showMainBtn
            width: Math.max(46, lblCap.implicitWidth + 10)
            height: 22
            radius: 4
            border.width: 0
            color: maCap.pressed ? "#26ffffff" : (maCap.containsMouse ? "#14ffffff" : "transparent")
            Text {
                id: lblCap
                anchors.centerIn: parent
                text: captifyRoot.btnLabel
                color: maCap.containsMouse ? "#ffffff" : "#b8b8c4"
                font.pixelSize: 12
                font.weight: Font.Medium
            }
            MouseArea {
                id: maCap
                anchors.fill: parent
                hoverEnabled: true
                cursorShape: Qt.PointingHandCursor
                onClicked: captifyRoot.captifyClicks = captifyRoot.captifyClicks + 1
            }
        }
        Rectangle {
            visible: captifyRoot.showCceBtn
            width: Math.max(76, rowCce.implicitWidth + 16)
            height: 22
            radius: 4
            border.width: 0
            color: captifyRoot.cceBusy
                ? captifyRoot.accentHex
                : (maCce.pressed ? "#38ffffff" : (maCce.containsMouse ? "#28ffffff" : "#18ffffff"))
            Row {
                id: rowCce
                anchors.centerIn: parent
                spacing: 5
                Rectangle {
                    width: 6
                    height: 6
                    radius: 3
                    anchors.verticalCenter: parent.verticalCenter
                    color: captifyRoot.cceBusy ? "#0c0c0e" : captifyRoot.accentHex
                }
                Text {
                    id: lblCce
                    anchors.verticalCenter: parent.verticalCenter
                    text: captifyRoot.cceLabel
                    color: captifyRoot.cceBusy ? "#0c0c0e" : "#e4e4e7"
                    font.pixelSize: 12
                    font.weight: captifyRoot.cceBusy ? Font.DemiBold : Font.Medium
                }
            }
            MouseArea {
                id: maCce
                anchors.fill: parent
                hoverEnabled: true
                cursorShape: Qt.PointingHandCursor
                onClicked: captifyRoot.cceClicks = captifyRoot.cceClicks + 1
            }
        }
    }
}
"##;

const NATIVE_BAR_QML_HOME: &str = r##"
import QtQuick

Item {
    id: captifyRoot
    objectName: "CaptifyNativeBar"
    x: 74
    y: 18
    width: rowBar.implicitWidth
    height: 22
    z: 99999

    property int captifyClicks: 0
    property int cceClicks: 0
    property int updateClicks: 0
    property string updateVer: ""
    property string accentHex: "#a855f7"
    property string btnLabel: "Captify"
    property string cceLabel: "P4F Export"
    property bool cceBusy: false
    property bool showMainBtn: true
    property bool showCceBtn: false
    property bool p4fVisuals: true
    property bool captionTplEnabled: false
    property int pendingCmdSeq: 0
    property string pendingCmdName: ""
    property string lastCmdResult: "home"
    property int pluginExecSeq: 0
    property string pluginExecCode: ""
    property string pluginExecResult: ""
    property int pluginLoadSeq: 0
    property string pluginLoadBundle: "[]"
    property var loadedPlugins: ({})
    property string pluginCtxJson: "{}"
    property int pluginBridgeSeq: 0
    property int pluginBridgeAck: 0
    property string pluginBridgeJson: "[]"
    property var bridgeQueue: []

    property bool themeEnabled: false
    property string themeBg: "#0a0a0f"
    property string themeSurface: "#121218"
    property string themeCard: "#1b1b24"
    property string themeAccent: "#a855f7"
    property string themeText: "#f1f1f4"
    property int themeRev: 0
    property var bannerOverlays: []
    property var savedGrads: []
    property var savedCols: []
    property var forcedBgItems: []
    property var proBadges: []
    property var p4fHidden: []
    property var bgRect: null
    property int bannerCheckDone: 0
    property string homeThemeStatus: "init"

    function hexRgb(s) {
        if (!s || typeof s !== "string") return null
        var h = s.trim()
        if (h.charAt(0) !== "#") return null
        h = h.substring(1)
        var a = 1.0
        if (h.length === 8) {
            a = parseInt(h.substring(0, 2), 16) / 255.0
            if (a <= 0.01) return null
            h = h.substring(2)
        }
        if (h.length !== 6) return null
        return {
            r: parseInt(h.substring(0, 2), 16),
            g: parseInt(h.substring(2, 4), 16),
            b: parseInt(h.substring(4, 6), 16),
            a: a
        }
    }

    function safeHex(s) {
        var c = hexRgb(s)
        if (!c) return "#0b0b0e"
        if (c.r <= 2 && c.g <= 2 && c.b <= 2) return "#08080b"
        var p = function(n) { var x = n.toString(16); return x.length < 2 ? "0" + x : x }
        return "#" + p(c.r) + p(c.g) + p(c.b)
    }

    function blendHex(h1, h2, t) {
        var c1 = hexRgb(h1), c2 = hexRgb(h2)
        if (!c1 || !c2) return safeHex(h2)
        var r = Math.round(c1.r * (1 - t) + c2.r * t)
        var g = Math.round(c1.g * (1 - t) + c2.g * t)
        var b = Math.round(c1.b * (1 - t) + c2.b * t)
        if (r <= 2 && g <= 2 && b <= 2) return "#08080b"
        var p = function(n) { var x = n.toString(16); return x.length < 2 ? "0" + x : x }
        return "#" + p(r) + p(g) + p(b)
    }

    function ensureSolidBg() {
        var root = captifyRoot.parent
        if (!root) return
        var colHex = themeEnabled ? safeHex(themeBg) : "#0c0f12"
        if (bgRect) {
            bgRect.color = colHex
            bgRect.opacity = 1.0
            bgRect.visible = true
            bgRect.width = Math.max(root.width, 3840)
            bgRect.height = Math.max(root.height, 2400)
            return
        }
        try {
            var qml = "import QtQuick\nRectangle { objectName: \"CaptifyNativeBar\"; x: 0; y: 0; width: 3840; height: 2400; z: -999999; opacity: 1.0; color: \"" + colHex + "\" }"
            var r = Qt.createQmlObject(qml, root, "captifyHomeSolidBg")
            if (r) bgRect = r
        } catch (err) {}
    }

    function mapCol(c) {
        if (!c) return null
        var a = (typeof c.a === "number") ? c.a : 1.0
        if (a <= 0.01) return null
        var r = Math.round(c.r * 255)
        var g = Math.round(c.g * 255)
        var b = Math.round(c.b * 255)
        var mx = Math.max(r, g, b)
        var mn = Math.min(r, g, b)
        var diff = mx - mn
        var p = function(n) { var x = n.toString(16); return x.length < 2 ? "0" + x : x }
        var curHex = "#" + p(r) + p(g) + p(b)
        var sBg = safeHex(themeBg)
        var sSf = safeHex(themeSurface)
        var sCd = safeHex(themeCard)
        if (curHex === sBg || curHex === sSf || curHex === sCd || curHex === themeAccent.toLowerCase()) {
            return null
        }
        var target = null
        if (g >= 120 && b >= 130 && (g - r) >= 40 && (b - r) >= 50) {
            target = themeAccent
        } else if (r > 175 && g > 230 && b > 215 && (g - r) >= 15) {
            target = themeAccent
        } else if (mx <= 34 && diff <= 32) {
            target = sBg
        } else if (r < 80 && mx <= 135 && (g - r) >= 10 && (b - r) >= 12 && Math.abs(g - b) <= 45) {
            target = blendHex(sSf, themeAccent, 0.25)
        } else if (diff <= 22 && mx <= 48) {
            target = sSf
        } else if (diff <= 22 && mx <= 90) {
            target = sCd
        }
        if (!target) return null
        var tc = hexRgb(target)
        if (!tc) return null
        return Qt.rgba(tc.r / 255.0, tc.g / 255.0, tc.b / 255.0, a)
    }

    function isBadEffect(obj) {
        if (!obj) return true
        var s = ("" + obj)
        return s.indexOf("ShaderEffect") >= 0
            || s.indexOf("ColorOverlay") >= 0
            || s.indexOf("DropShadow") >= 0
            || s.indexOf("FastGlow") >= 0
            || s.indexOf("FastBlur") >= 0
            || s.indexOf("GaussianBlur") >= 0
            || s.indexOf("OpacityMask") >= 0
    }

    function ensureBannerOverlay(imgItem) {
        var par = imgItem.parent
        if (!par) return
        for (var i = 0; i < bannerOverlays.length; i++) {
            var e = bannerOverlays[i]
            if (e.img === imgItem) {
                e.ov.visible = themeEnabled
                e.ov.c1 = themeAccent
                e.ov.c2 = blendHex(safeHex(themeBg), themeAccent, 0.42)
                e.ov.c3 = blendHex(safeHex(themeBg), themeAccent, 0.72)
                imgItem.visible = !themeEnabled
                return
            }
        }
        if (!themeEnabled) return
        var c2 = blendHex(safeHex(themeBg), themeAccent, 0.42)
        var c3 = blendHex(safeHex(themeBg), themeAccent, 0.72)
        var qml = "import QtQuick\nRectangle {\n objectName: \"CaptifyNativeBar\"\n property string c1: \"#a855f7\"\n property string c2: \"#4b2373\"\n property string c3: \"#7c3aed\"\n anchors.fill: parent\n radius: 8\n border.width: 0\n z: -1\n gradient: Gradient {\n  orientation: Gradient.Horizontal\n  GradientStop { position: 0.0; color: c1 }\n  GradientStop { position: 0.55; color: c3 }\n  GradientStop { position: 1.0; color: c2 }\n }\n}"
        try {
            var ov = Qt.createQmlObject(qml, par, "captifyHomeBanner")
            if (ov) {
                ov.c1 = themeAccent
                ov.c2 = c2
                ov.c3 = c3
                ov.z = Math.min(imgItem.z - 1, -1)
                ov.visible = themeEnabled
                imgItem.visible = !themeEnabled
                var arr = bannerOverlays.slice()
                arr.push({ img: imgItem, ov: ov })
                bannerOverlays = arr
            }
        } catch (err) {
            homeThemeStatus = "banner_err:" + err
        }
    }

    function findSaved(arr, obj) {
        for (var i = 0; i < arr.length; i++) {
            if (arr[i].obj === obj) return arr[i]
        }
        return null
    }

    function alignToLogo(logoImg, logoTxt) {
        var root = captifyRoot.parent
        if (!root) return
        var ref = (logoTxt && logoTxt.visible) ? logoTxt : logoImg
        if (!ref || !ref.mapToItem) return
        try {
            var pt = ref.mapToItem(root, 0, 0)
            var rw = (logoTxt && logoTxt.visible && logoTxt.implicitWidth > 0) ? logoTxt.implicitWidth : ref.width
            var rh = (logoTxt && logoTxt.visible && logoTxt.height > 0) ? logoTxt.height : ref.height
            if (pt && rw > 10 && pt.x >= 0 && pt.x < 200 && pt.y >= 0 && pt.y < 100) {
                captifyRoot.x = Math.round(pt.x + rw + 6)
                captifyRoot.y = Math.round(pt.y + (rh - captifyRoot.height) / 2)
            }
        } catch (ea) {}
    }

    function applyHomeP4f(card) {
        if (!card) return
        var hList = p4fHidden.slice()
        var bList = proBadges.slice()
        var cardRec = findSaved(hList, card)
        if (!cardRec) {
            cardRec = { obj: card, hasShowVip: (card.showVipFeatures !== undefined), origShowVip: Boolean(card.showVipFeatures) }
            hList.push(cardRec)
        }
        if (cardRec.hasShowVip) {
            try { card.showVipFeatures = captifyRoot.p4fVisuals ? false : cardRec.origShowVip } catch (es) {}
        }
        var bRec = findSaved(bList, card)
        var avatar = null
        var q = [card]
        var seen = 0
        while (q.length > 0 && seen < 120) {
            var c = q.pop()
            if (!c || c === captifyRoot) continue
            if (c.objectName === "CaptifyProBadge" || c.objectName === "CaptifyNativeBar") continue
            seen++
            var cn = ("" + c).split("(")[0]
            if (cn.indexOf("HomeUserSubscribeView") >= 0 || cn.indexOf("HomeCCVipInfo") >= 0) {
                try { c.visible = !captifyRoot.p4fVisuals } catch (ev) {}
            } else if (!bRec && !avatar && cn.indexOf("QQuickRectangle") >= 0) {
                try {
                    var cw = Math.round(c.width || 0)
                    var ch = Math.round(c.height || 0)
                    if (cw >= 28 && cw <= 40 && ch >= 28 && ch <= 40) {
                        var rel = c.mapToItem ? c.mapToItem(card, 0, 0) : { x: 99, y: 99 }
                        if (rel && rel.x >= 0 && rel.x <= 20 && rel.y >= 0 && rel.y <= 20) {
                            avatar = c
                        }
                    }
                } catch (ea) {}
            }
            try {
                var ck = c.children
                for (var ci = 0; ck && ci < ck.length; ci++) q.push(ck[ci])
            } catch (ec) {}
        }
        if (!bRec && avatar) {
            try {
                var bqml = "import QtQuick\nItem { objectName: \"CaptifyProBadge\"; anchors.fill: parent; z: 30; Image { anchors.fill: parent; source: \"qrc:/HomeScene/resources/pro_avatar_border.png\"; smooth: true } Rectangle { anchors.horizontalCenter: parent.horizontalCenter; anchors.bottom: parent.bottom; anchors.bottomMargin: -4; width: 34; height: 12; radius: 3; color: \"#1e1f24\"; Image { anchors.fill: parent; source: \"qrc:/VipBiz/core/component/resources/cc/personalpage/user_svip_tag.svg\"; sourceSize: Qt.size(90, 32); fillMode: Image.PreserveAspectFit; smooth: true } } }"
                var badge = Qt.createQmlObject(bqml, avatar, "captifyHomeProBadge")
                if (badge) {
                    bRec = { obj: card, badge: badge }
                    bList.push(bRec)
                }
            } catch (eb) {}
        }
        if (bRec && bRec.badge) {
            bRec.badge.visible = captifyRoot.p4fVisuals
        }
        p4fHidden = hList
        proBadges = bList
    }

    function applyHomeTheme() {
        ensureSolidBg()
        var root = captifyRoot.parent
        if (!root) return
        var stack = [root]
        var seenCount = 0
        var gradHits = 0
        var colHits = 0
        var banHits = 0
        var gList = savedGrads.slice()
        var cList = savedCols.slice()
        var fList = forcedBgItems.slice()
        var errMsg = ""
        while (stack.length > 0 && seenCount < 6500) {
            var it = stack.pop()
            if (!it || it === captifyRoot || it.objectName === "CaptifyNativeBar" || it.objectName === "CaptifyProBadge") continue
            seenCount++
            var itStrAll = ("" + it).split("(")[0]
            if (itStrAll.indexOf("HomeCCUserInfo") >= 0 || itStrAll.indexOf("HomeUserInfo") >= 0) {
                applyHomeP4f(it)
            }
            if (it.source !== undefined) {
                var src = "" + it.source
                if (src.indexOf("start_project_background") >= 0) {
                    ensureBannerOverlay(it)
                    banHits++
                } else if (src.indexOf("homepage_logo") >= 0 && it.parent) {
                    var logoOv = null
                    for (var li = 0; li < bannerOverlays.length; li++) {
                        if (bannerOverlays[li].img === it) {
                            logoOv = bannerOverlays[li].ov
                            logoOv.visible = themeEnabled
                            logoOv.color = "#f4f4f5"
                            it.visible = !themeEnabled
                            break
                        }
                    }
                    if (!logoOv && themeEnabled) {
                        try {
                            var lqml = "import QtQuick\nText { objectName: \"CaptifyNativeBar\"; anchors.verticalCenter: parent.verticalCenter; anchors.left: parent.left; text: \"CapCut\"; color: \"#f4f4f5\"; font.pixelSize: 14; font.weight: Font.Bold; z: 99 }"
                            var lov = Qt.createQmlObject(lqml, it.parent, "captifyLogoTint")
                            if (lov) {
                                logoOv = lov
                                it.visible = false
                                var la = bannerOverlays.slice()
                                la.push({ img: it, ov: lov })
                                bannerOverlays = la
                            }
                        } catch (el) {}
                    }
                    alignToLogo(it, logoOv)
                }
            }
            if (!isBadEffect(it) && themeEnabled) {
                try {
                    var pxyB = it.mapToItem ? it.mapToItem(root, 0, 0) : { x: it.x, y: it.y }
                    var bx = Math.round(pxyB.x), by = Math.round(pxyB.y)
                    var bw = Math.round(it.width), bh = Math.round(it.height)
                    var itStr = ("" + it).split("(")[0]
                    var isBgShape = (
                        itStr.indexOf("QUIShapeRectangle") >= 0
                        || itStr.indexOf("QPaintedUIShapeRectangle") >= 0
                        || itStr.indexOf("QQuickRectangle") >= 0
                        || itStr.indexOf("HomePageTabItemX") >= 0
                        || itStr.indexOf("HomePageTabViewX") >= 0
                        || itStr.indexOf("HomePageCCTabViewX") >= 0
                    )
                    var sBgForce = safeHex(themeBg)
                    var sSfForce = safeHex(themeSurface)
                    var sCdForce = safeHex(themeCard)
                    if (isBgShape && it.color !== undefined && !it.gradient) {
                        var fRec = findSaved(fList, it)
                        if (!fRec) {
                            var kind = ""
                            if (bw >= 900 && bh >= 600 && it.z <= 0) {
                                kind = "bg"
                            } else if (bx <= 24 && bw >= 160 && bw <= 220 && bh >= 28 && it.z <= 0) {
                                if (by <= 10 && bh >= 600) {
                                    kind = "bg"
                                } else if (by >= 140 && by <= 830 && bh <= 650) {
                                    if (it.color.a <= 0.01 && bh <= 48 && by >= 770) {
                                        kind = "sf"
                                    } else if (it.color.a <= 0.01) {
                                        kind = "bg"
                                    } else if (itStr.indexOf("HomePageTabItemX") >= 0 && it.color.a < 0.25) {
                                        kind = "cd"
                                    }
                                }
                            } else if (bx >= 10 && bx <= 40 && by >= 8 && by <= 30 && bw <= 100 && bh <= 36) {
                                kind = "bg"
                            }
                            if (kind) {
                                var origC = it.color
                                fRec = { obj: it, kind: kind, val: Qt.rgba(origC.r, origC.g, origC.b, origC.a) }
                                fList.push(fRec)
                            }
                        }
                        if (fRec) {
                            it.color = fRec.kind === "cd" ? sCdForce : (fRec.kind === "sf" ? sSfForce : sBgForce)
                            colHits++
                        }
                    }
                } catch (eb) {}
            }
            if (!isBadEffect(it)) {
                try {
                    if (it.gradient && it.gradient.stops) {
                        var gr = it.gradient
                        var stops = gr.stops
                        var gRec = findSaved(gList, gr)
                        if (!gRec) {
                            var orig = []
                            for (var si = 0; si < stops.length; si++) {
                                var sc = stops[si].color
                                orig.push(Qt.rgba(sc.r, sc.g, sc.b, sc.a))
                            }
                            gRec = { obj: gr, vals: orig }
                            gList.push(gRec)
                        }
                        for (var sj = 0; sj < stops.length; sj++) {
                            if (!themeEnabled) {
                                stops[sj].color = gRec.vals[sj]
                            } else {
                                var mc = mapCol(gRec.vals[sj])
                                if (mc) {
                                    stops[sj].color = mc
                                    gradHits++
                                }
                            }
                        }
                    }
                } catch (e1) { if (!errMsg) errMsg = "g:" + e1 }
                try {
                    if (it.color !== undefined && !it.gradient) {
                        var cRec = findSaved(cList, it)
                        if (!cRec) {
                            var cc = it.color
                            if (cc && typeof cc.r === "number" && cc.a > 0.01) {
                                cRec = { obj: it, val: Qt.rgba(cc.r, cc.g, cc.b, cc.a) }
                                cList.push(cRec)
                            }
                        }
                        if (cRec) {
                            if (!themeEnabled) {
                                it.color = cRec.val
                            } else {
                                var mc2 = mapCol(cRec.val)
                                if (mc2) {
                                    it.color = mc2
                                    colHits++
                                }
                            }
                        }
                    }
                } catch (e2) { if (!errMsg) errMsg = "c:" + e2 }
            }
            try {
                var kids = it.children
                if (kids && kids.length > 0) {
                    for (var k = 0; k < kids.length; k++) {
                        stack.push(kids[k])
                    }
                }
            } catch (e3) {}
        }
        if (!themeEnabled) {
            for (var fi = 0; fi < fList.length; fi++) {
                try { fList[fi].obj.color = fList[fi].val } catch (ef) {}
            }
        }
        savedGrads = gList
        savedCols = cList
        forcedBgItems = fList
        homeThemeStatus = "ok:n=" + seenCount + ",g=" + gradHits + ",c=" + colHits + ",b=" + banHits + (errMsg ? ",err=" + errMsg : "")
    }

    Component.onCompleted: {
        ensureSolidBg()
        themeDelay.restart()
        themeLate.restart()
    }

    Component.onDestruction: {
        themeDelay.stop()
        themeLate.stop()
        savedGrads = []
        savedCols = []
        forcedBgItems = []
        proBadges = []
        p4fHidden = []
    }

    Timer {
        id: themeDelay
        interval: 50
        repeat: false
        onTriggered: captifyRoot.applyHomeTheme()
    }

    Timer {
        id: themeLate
        interval: 2200
        repeat: false
        onTriggered: captifyRoot.applyHomeTheme()
    }

    onP4fVisualsChanged: themeDelay.restart()

    onThemeRevChanged: {
        themeDelay.restart()
        if (bannerCheckDone < 2) {
            bannerCheckDone = bannerCheckDone + 1
            themeLate.restart()
        }
    }

    function pushBridge(opObj) {
        var q = bridgeQueue.slice()
        q.push(opObj)
        bridgeQueue = q
        pluginBridgeJson = JSON.stringify(q)
        pluginBridgeSeq = pluginBridgeSeq + 1
    }

    onPluginBridgeAckChanged: {
        if (pluginBridgeAck >= pluginBridgeSeq) {
            bridgeQueue = []
            pluginBridgeJson = "[]"
        }
    }

    function findItems(matcher) {
        var hits = []
        var root = captifyRoot.parent
        if (!root) return hits
        var st = [root]
        var n = 0
        var isFn = typeof matcher === "function"
        var needle = isFn ? "" : ("" + matcher).toLowerCase()
        var byId = !isFn && needle.length > 0 && needle.charAt(0) === "#"
        var idName = byId ? needle.substring(1) : ""
        while (st.length > 0 && n < 12000) {
            var it = st.pop()
            if (!it) continue
            n++
            try {
                if (isFn) {
                    if (matcher(it)) hits.push(it)
                } else if (needle.length > 0) {
                    var onm = (it.objectName ? ("" + it.objectName) : "").toLowerCase()
                    if (byId) {
                        if (onm === idName) hits.push(it)
                    } else {
                        var nm = ("" + it).toLowerCase()
                        if (nm.indexOf(needle) >= 0 || onm.indexOf(needle) >= 0) {
                            hits.push(it)
                        }
                    }
                }
            } catch (e) {}
            try {
                var ks = it.children
                for (var k = 0; ks && k < ks.length; k++) st.push(ks[k])
            } catch (e2) {}
        }
        return hits
    }

    function makePluginApi() {
        var ctx = {}
        try { ctx = JSON.parse(pluginCtxJson || "{}") || {} } catch (ec) {}
        return {
            root: captifyRoot.parent,
            window: null,
            paths: ctx.paths || {},
            project: ctx.project || {},
            cmd: function(n) { return "" },
            find: function(m) { return captifyRoot.findItems(m) },
            openExportDialog: function() {},
            log: function(m) {
                captifyRoot.pluginExecResult = "ok:" + m
                captifyRoot.pushBridge({ op: "log", msg: "" + m })
            },
            hideClass: function(cls) {
                captifyRoot.pushBridge({ op: "hide_class", cls: "" + cls })
            },
            mapColor: function(from, to) {
                captifyRoot.pushBridge({ op: "map_color", from: "" + from, to: "" + to })
            },
            mapColors: function(obj) {
                captifyRoot.pushBridge({ op: "map_colors", map: obj || {} })
            },
            openFolder: function(p) {
                captifyRoot.pushBridge({ op: "open_folder", path: "" + p })
            },
            mkdir: function(p) {
                captifyRoot.pushBridge({ op: "mkdir", path: "" + p })
            },
            exec: function(prog, args) {
                captifyRoot.pushBridge({ op: "exec", prog: "" + prog, args: args || [] })
            },
            triggerCce: function(opts) {
                captifyRoot.pushBridge({ op: "trigger_cce", opts: opts || {} })
            },
            setExportInterceptor: function(enabled) {
                captifyRoot.pushBridge({ op: "set_cce_enabled", enabled: !!enabled })
            },
            setP4fVisuals: function(enabled) {
                captifyRoot.pushBridge({ op: "set_p4f_visuals", enabled: !!enabled })
            },
            setCaptionTemplates: function(enabled) {
                captifyRoot.pushBridge({ op: "set_caption_tpl_enabled", enabled: !!enabled })
            }
        }
    }

    onPluginExecSeqChanged: {
        if (pluginExecSeq <= 0 || !pluginExecCode) return
        pluginExecResult = ""
        try {
            var api = makePluginApi()
            var fn = new Function("api", pluginExecCode + "\nif (typeof plugin !== 'undefined' && typeof plugin.onRun === 'function') { return plugin.onRun(api); }")
            var r = fn(api)
            if (!pluginExecResult) {
                pluginExecResult = r !== undefined ? ("ok:" + r) : "ok:done"
            }
        } catch (e) {
            pluginExecResult = "err:" + e
            captifyRoot.pushBridge({ op: "log", msg: "JS error: " + e })
        }
    }

    onPluginLoadSeqChanged: {
        if (pluginLoadSeq <= 0) return
        try {
            var list = JSON.parse(pluginLoadBundle || "[]") || []
            var api = makePluginApi()
            var nextMap = {}
            for (var ni = 0; ni < list.length; ni++) {
                var np = list[ni]
                if (np && np.id && np.code) nextMap[np.id] = np
            }
            var anyRemovedOrChanged = false
            for (var oldId in loadedPlugins) {
                if (!loadedPlugins.hasOwnProperty(oldId)) continue
                var oldRec = loadedPlugins[oldId]
                var curRec = nextMap[oldId]
                if (!curRec || curRec.sig !== oldRec.sig) {
                    anyRemovedOrChanged = true
                    try {
                        var ufn = new Function("api", oldRec.code + "\nif (typeof plugin !== 'undefined' && typeof plugin.onUnload === 'function') { return plugin.onUnload(api); }")
                        ufn(api)
                    } catch (eu) {
                        captifyRoot.pushBridge({ op: "log", msg: "JS unload error (" + oldId + "): " + eu })
                    }
                }
            }
            if (anyRemovedOrChanged) {
                captifyRoot.pushBridge({ op: "reset_js_effects" })
                var fresh = {}
                for (var ri = 0; ri < list.length; ri++) {
                    var rp = list[ri]
                    if (!rp || !rp.id || !rp.code) continue
                    fresh[rp.id] = { sig: rp.sig || 0, code: rp.code }
                    try {
                        var rfn = new Function("api", rp.code + "\nif (typeof plugin !== 'undefined' && typeof plugin.onLoad === 'function') { return plugin.onLoad(api); }")
                        rfn(api)
                    } catch (er) {
                        captifyRoot.pushBridge({ op: "log", msg: "JS load error (" + rp.id + "): " + er })
                    }
                }
                loadedPlugins = fresh
            } else {
                var merged = {}
                for (var mk in loadedPlugins) {
                    if (loadedPlugins.hasOwnProperty(mk)) merged[mk] = loadedPlugins[mk]
                }
                for (var i = 0; i < list.length; i++) {
                    var p = list[i]
                    if (!p || !p.id || !p.code || merged[p.id]) continue
                    merged[p.id] = { sig: p.sig || 0, code: p.code }
                    try {
                        var fn = new Function("api", p.code + "\nif (typeof plugin !== 'undefined' && typeof plugin.onLoad === 'function') { return plugin.onLoad(api); }")
                        fn(api)
                    } catch (e1) {
                        captifyRoot.pushBridge({ op: "log", msg: "JS load error (" + p.id + "): " + e1 })
                    }
                }
                loadedPlugins = merged
            }
        } catch (e) {
            captifyRoot.pushBridge({ op: "log", msg: "JS bundle error: " + e })
        }
    }

    Row {
        id: rowBar
        spacing: 6
        Rectangle {
            visible: captifyRoot.showMainBtn
            width: Math.max(46, lblCap.implicitWidth + 10)
            height: 22
            radius: 4
            border.width: 0
            color: maCap.pressed ? "#26ffffff" : (maCap.containsMouse ? "#14ffffff" : "transparent")
            Text {
                id: lblCap
                anchors.centerIn: parent
                text: captifyRoot.btnLabel
                color: maCap.containsMouse ? "#ffffff" : "#b8b8c4"
                font.pixelSize: 12
                font.weight: Font.Medium
            }
            MouseArea {
                id: maCap
                anchors.fill: parent
                hoverEnabled: true
                cursorShape: Qt.PointingHandCursor
                onClicked: captifyRoot.captifyClicks = captifyRoot.captifyClicks + 1
            }
        }
        Rectangle {
            visible: captifyRoot.updateVer.length > 0
            width: Math.max(70, lblUpd.implicitWidth + 14)
            height: 20
            anchors.verticalCenter: parent.verticalCenter
            radius: 4
            border.width: 0
            color: maUpd.pressed ? Qt.darker(captifyRoot.accentHex, 1.15) : (maUpd.containsMouse ? Qt.lighter(captifyRoot.accentHex, 1.08) : captifyRoot.accentHex)
            Text {
                id: lblUpd
                anchors.centerIn: parent
                text: "Update " + captifyRoot.updateVer
                color: "#0b1213"
                font.pixelSize: 11
                font.weight: Font.DemiBold
            }
            MouseArea {
                id: maUpd
                anchors.fill: parent
                hoverEnabled: true
                cursorShape: Qt.PointingHandCursor
                onClicked: captifyRoot.updateClicks = captifyRoot.updateClicks + 1
            }
        }
    }
}
"##;

#[repr(C)]
struct QListRaw {
    d: *mut c_void,
    ptr: *mut *mut c_void,
    size: isize,
}

#[repr(C)]
struct QStringRaw {
    d: *mut c_void,
    ptr: *const u16,
    size: isize,
}

#[repr(C)]
struct QByteArrayRaw {
    d: *mut c_void,
    ptr: *const c_char,
    size: isize,
}

#[repr(C)]
struct QUrlRaw {
    d: *mut c_void,
}

#[repr(C)]
struct QVariantRaw {
    data: [u8; 32],
}

#[repr(C)]
#[derive(Copy, Clone)]
struct QColorRaw {
    spec: i32,
    pad: [u16; 5],
}

#[repr(C)]
struct QMetaPropertyRaw {
    data: [u8; 64],
}

#[repr(C)]
struct QQmlCompRaw {
    data: [u8; 128],
}

#[repr(C)]
struct MARGINS {
    cx_left: i32,
    cx_right: i32,
    cy_top: i32,
    cy_bottom: i32,
}

#[repr(C)]
struct UrlInterceptorVtbl {
    dtor: unsafe extern "C" fn(*mut c_void, u32) -> *mut c_void,
    intercept: unsafe extern "C" fn(*mut c_void, *mut QUrlRaw, *const QUrlRaw, i32) -> *mut QUrlRaw,
}

#[repr(C)]
struct UrlInterceptorObj {
    vtbl: *const UrlInterceptorVtbl,
}

struct InterceptorCtx {
    base_dir: PathBuf,
    fn_qurl_tostr: unsafe extern "C" fn(*const QUrlRaw, *mut QStringRaw, u32) -> *mut QStringRaw,
    fn_qurl_local: unsafe extern "C" fn(*mut QUrlRaw, *const QStringRaw) -> *mut QUrlRaw,
    fn_qurl_copy: unsafe extern "C" fn(*mut QUrlRaw, *const QUrlRaw) -> *mut QUrlRaw,
    fn_qstr: unsafe extern "C" fn(*mut QStringRaw, *const c_char, isize) -> *mut QStringRaw,
    fn_qstr_drop: unsafe extern "C" fn(*mut QStringRaw),
    logged: Mutex<HashSet<String>>,
}

unsafe impl Send for InterceptorCtx {}
unsafe impl Sync for InterceptorCtx {}

static INTERCEPT_CTX: OnceLock<InterceptorCtx> = OnceLock::new();
static URL_VTBL: UrlInterceptorVtbl = UrlInterceptorVtbl {
    dtor: url_interceptor_dtor,
    intercept: url_interceptor_intercept,
};
static mut URL_INTERCEPTOR: UrlInterceptorObj = UrlInterceptorObj {
    vtbl: &URL_VTBL,
};

unsafe extern "C" fn url_interceptor_dtor(this: *mut c_void, _flags: u32) -> *mut c_void {
    this
}

unsafe extern "C" fn url_interceptor_intercept(
    _this: *mut c_void,
    out: *mut QUrlRaw,
    path: *const QUrlRaw,
    _data_type: i32,
) -> *mut QUrlRaw {
    if let Some(ctx) = INTERCEPT_CTX.get() {
        let mut qs = QStringRaw { d: null_mut(), ptr: null(), size: 0 };
        (ctx.fn_qurl_tostr)(path, &mut qs, 0);
        let url_s = if !qs.ptr.is_null() && qs.size > 0 && qs.size <= 4096 {
            String::from_utf16_lossy(std::slice::from_raw_parts(qs.ptr, qs.size as usize))
        } else {
            String::new()
        };
        (ctx.fn_qstr_drop)(&mut qs);

        if let Some(rel) = url_s.strip_prefix("qrc:/") {
            let clean = rel.split('?').next().unwrap_or(rel).split('#').next().unwrap_or(rel);
            if clean.ends_with(".qml") {
                if let Ok(mut set) = ctx.logged.try_lock() {
                    if set.len() < 4000 && set.insert(clean.to_string()) {
                        let lp = ctx.base_dir.join("runtime").join("qml_intercept.txt");
                        if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(lp) {
                            let _ = writeln!(f, "{}", clean);
                        }
                    }
                }
            }
            let cand = ctx.base_dir.join("overrides").join(clean.replace('/', "\\"));
            if cand.is_file() {
                let fwd = cand.to_string_lossy().replace('\\', "/");
                let mut lqs = QStringRaw { d: null_mut(), ptr: null(), size: 0 };
                (ctx.fn_qstr)(&mut lqs, fwd.as_ptr() as *const c_char, fwd.len() as isize);
                (ctx.fn_qurl_local)(out, &lqs);
                (ctx.fn_qstr_drop)(&mut lqs);
                let lp = ctx.base_dir.join("runtime").join("cce_log.txt");
                if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(lp) {
                    let _ = writeln!(f, "[override] qrc:/{} -> {}", clean, fwd);
                }
                return out;
            }
        }
        (ctx.fn_qurl_copy)(out, path);
        return out;
    }
    out
}

#[repr(C)]
struct DWM_BLURBEHIND {
    dw_flags: u32,
    f_enable: i32,
    h_rgn_blur: isize,
    f_transition_on_maximized: i32,
}

#[link(name = "dwmapi")]
extern "system" {
    fn DwmExtendFrameIntoClientArea(hwnd: isize, m: *const MARGINS) -> i32;
    fn DwmEnableBlurBehindWindow(hwnd: isize, bb: *const DWM_BLURBEHIND) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleA(nm: *const c_char) -> *mut c_void;
    fn GetProcAddress(h: *mut c_void, nm: *const c_char) -> *mut c_void;
    fn GetModuleFileNameW(h: *mut c_void, buf: *mut u16, sz: u32) -> u32;
}

#[link(name = "user32")]
extern "system" {
    fn CreateWindowExW(
        ex: u32,
        cls: *const u16,
        title: *const u16,
        st: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        par: isize,
        menu: isize,
        inst: isize,
        p: *mut c_void,
    ) -> isize;
    fn SetTimer(
        hwnd: isize,
        id: usize,
        ms: u32,
        cb: Option<unsafe extern "system" fn(isize, u32, usize, u32)>,
    ) -> usize;
    fn KillTimer(hwnd: isize, id: usize) -> i32;
    fn keybd_event(vk: u8, scan: u8, flags: u32, extra: usize);
    fn GetWindowLongW(hwnd: isize, idx: i32) -> i32;
    fn GetClientRect(hwnd: isize, r: *mut [i32; 4]) -> i32;
    fn SetLayeredWindowAttributes(hwnd: isize, cr_key: u32, alpha: u8, flags: u32) -> i32;
    fn PostMessageW(hwnd: isize, msg: u32, wp: usize, lp: isize) -> i32;
    fn SetForegroundWindow(hwnd: isize) -> i32;
    fn ShowWindow(hwnd: isize, cmd: i32) -> i32;
}

#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
struct CaptifyCfg {
    active_theme: String,
    accent_override: String,
    window_opacity: i32,
    show_titlebar_button: bool,
    attach_settings_button: bool,
    button_label: String,
    recolor_text: bool,
    scan_interval_ms: u32,
    hide_update_popup: bool,
    hide_splash: bool,
    shortcut_profile: String,
    captify_hotkey: String,
    decrypt_default_fps: String,
    decrypt_default_res: String,
    decrypt_default_bitrate: String,
    decrypt_default_format: String,
    decrypt_default_codec: String,
    decrypt_default_colorspace: String,
    decrypt_out_dir: String,
    decrypt_open_explorer: bool,
    cce_auto_uncompound: bool,
    enabled_plugins: HashMap<String, bool>,
}

#[derive(Clone, Default)]
struct CssRule {
    is_id: bool,
    target: String,
    bg: Option<String>,
    color: Option<String>,
    display_none: bool,
    opacity: Option<f64>,
}

#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
struct ThemeData {
    id: String,
    name: String,
    author: String,
    bg: String,
    surface: String,
    card: String,
    accent: String,
    text: String,
    #[serde(skip)]
    css_rules: Vec<CssRule>,
    #[serde(skip)]
    css_color_map: HashMap<String, String>,
    #[serde(skip)]
    css_hide_classes: Vec<String>,
    #[serde(skip)]
    css_opacity: Option<i32>,
}

#[derive(Deserialize, Default, Clone)]
#[serde(default)]
struct PluginManifest {
    id: String,
    name: String,
    version: String,
    author: String,
    description: String,
    kind: String,
    command: String,
    #[serde(skip)]
    has_js_run: bool,
    #[serde(skip)]
    has_js_load: bool,
    #[serde(skip)]
    js_code: String,
    #[serde(skip)]
    js_sig: u64,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct ExportReqPayload {
    title: String,
    out_dir: String,
    res: String,
    bitrate: String,
    fps: String,
    format: String,
    codec: String,
    colorspace: String,
    export_video: Option<bool>,
    export_audio: Option<bool>,
    audio_format: String,
    export_gif: Option<bool>,
    gif_res: String,
    auto_uncompound: Option<bool>,
    open_explorer: Option<bool>,
}

#[derive(Serialize)]
struct PluginUiRow {
    id: String,
    name: String,
    version: String,
    author: String,
    description: String,
    command: String,
    enabled: bool,
}

#[derive(Serialize)]
struct ShortcutUiRow {
    action: String,
    keys: String,
}

struct QtApi {
    fn_top: unsafe extern "C" fn(*mut QListRaw) -> *mut QListRaw,
    fn_title: unsafe extern "C" fn(*mut c_void, *mut QStringRaw) -> *mut QStringRaw,
    fn_win_id: unsafe extern "C" fn(*mut c_void) -> usize,
    fn_win_type: unsafe extern "C" fn(*mut c_void) -> u32,
    fn_set_vis: unsafe extern "C" fn(*mut c_void, bool),
    fn_is_vis: unsafe extern "C" fn(*mut c_void) -> bool,
    fn_set_op: unsafe extern "C" fn(*mut c_void, f64),
    fn_qcol_str: unsafe extern "C" fn(*mut QColorRaw, *const QStringRaw) -> *mut QColorRaw,
    fn_qcol_name: unsafe extern "C" fn(*const QColorRaw, *mut QStringRaw, i32) -> *mut QStringRaw,
    fn_qcol_valid: unsafe extern "C" fn(*const QColorRaw) -> bool,
    fn_qcol_alpha: unsafe extern "C" fn(*const QColorRaw) -> i32,
    fn_qcol_tovar: unsafe extern "C" fn(*const QColorRaw, *mut QVariantRaw) -> *mut QVariantRaw,
    fn_meta: unsafe extern "C" fn(*mut c_void) -> *mut c_void,
    fn_cls: unsafe extern "C" fn(*mut c_void) -> *const c_char,
    fn_inh: unsafe extern "C" fn(*mut c_void, *const c_char) -> bool,
    fn_onm: unsafe extern "C" fn(*mut c_void, *mut QStringRaw) -> *mut QStringRaw,
    fn_set_parent: unsafe extern "C" fn(*mut c_void, *mut c_void),
    fn_obj_kids: unsafe extern "C" fn(*mut c_void) -> *const QListRaw,
    fn_prop_cnt: unsafe extern "C" fn(*mut c_void) -> i32,
    fn_meta_prop: unsafe extern "C" fn(*mut c_void, *mut QMetaPropertyRaw, i32) -> *mut QMetaPropertyRaw,
    fn_mp_type: unsafe extern "C" fn(*const QMetaPropertyRaw) -> *const c_char,
    fn_mp_name: unsafe extern "C" fn(*const QMetaPropertyRaw) -> *const c_char,
    fn_mp_writable: unsafe extern "C" fn(*const QMetaPropertyRaw) -> bool,
    fn_mp_read: unsafe extern "C" fn(*const QMetaPropertyRaw, *mut QVariantRaw, *mut c_void) -> *mut QVariantRaw,
    fn_mp_write: unsafe extern "C" fn(*const QMetaPropertyRaw, *mut c_void, *const QVariantRaw) -> bool,
    fn_ci: unsafe extern "C" fn(*mut c_void) -> *mut c_void,
    fn_win_color: unsafe extern "C" fn(*mut c_void, *mut QColorRaw) -> *mut QColorRaw,
    fn_set_wcol: unsafe extern "C" fn(*mut c_void, *const QColorRaw),
    fn_win_update: unsafe extern "C" fn(*mut c_void),
    fn_item_update: unsafe extern "C" fn(*mut c_void),
    fn_kids: unsafe extern "C" fn(*mut c_void, *mut QListRaw) -> *mut QListRaw,
    fn_set_parent_item: unsafe extern "C" fn(*mut c_void, *mut c_void),
    fn_prop: unsafe extern "C" fn(*mut c_void, *mut QVariantRaw, *const c_char) -> *mut QVariantRaw,
    fn_setprop: unsafe extern "C" fn(*mut c_void, *const c_char, *const QVariantRaw) -> bool,
    fn_vstr: unsafe extern "C" fn(*mut QVariantRaw, *mut QStringRaw) -> *mut QStringRaw,
    fn_vint: unsafe extern "C" fn(*const QVariantRaw, *mut bool) -> i32,
    fn_qstr: unsafe extern "C" fn(*mut QStringRaw, *const c_char, isize) -> *mut QStringRaw,
    fn_vfroms: unsafe extern "C" fn(*mut QVariantRaw, *const QStringRaw) -> *mut QVariantRaw,
    fn_vfromi: unsafe extern "C" fn(*mut QVariantRaw, i32) -> *mut QVariantRaw,
    fn_vfromb: unsafe extern "C" fn(*mut QVariantRaw, bool) -> *mut QVariantRaw,
    fn_vfromd: Option<unsafe extern "C" fn(*mut QVariantRaw, f64) -> *mut QVariantRaw>,
    fn_qstr_drop: unsafe extern "C" fn(*mut QStringRaw),
    fn_var_drop: unsafe extern "C" fn(*mut QVariantRaw),
    fn_qba_new: unsafe extern "C" fn(*mut QByteArrayRaw, *const c_char, isize) -> *mut QByteArrayRaw,
    fn_qba_drop: unsafe extern "C" fn(*mut QByteArrayRaw),
    fn_qurl_new: unsafe extern "C" fn(*mut QUrlRaw, *const QStringRaw, i32) -> *mut QUrlRaw,
    fn_qurl_drop: unsafe extern "C" fn(*mut QUrlRaw),
    fn_qurl_tostr: unsafe extern "C" fn(*const QUrlRaw, *mut QStringRaw, u32) -> *mut QStringRaw,
    fn_qurl_local: unsafe extern "C" fn(*mut QUrlRaw, *const QStringRaw) -> *mut QUrlRaw,
    fn_qurl_copy: unsafe extern "C" fn(*mut QUrlRaw, *const QUrlRaw) -> *mut QUrlRaw,
    fn_add_url_int: unsafe extern "C" fn(*mut c_void, *mut c_void),
    fn_dealloc: unsafe extern "C" fn(*mut c_void, isize, isize),
    fn_qver: unsafe extern "C" fn() -> *const c_char,
    fn_qml_engine: unsafe extern "C" fn(*mut c_void) -> *mut c_void,
    fn_qml_ctx: unsafe extern "C" fn(*mut c_void) -> *mut c_void,
    fn_root_ctx: Option<unsafe extern "C" fn(*mut c_void) -> *mut c_void>,
    fn_set_ctx_prop: Option<unsafe extern "C" fn(*mut c_void, *const QStringRaw, *mut c_void)>,
    fn_comp_new: unsafe extern "C" fn(*mut QQmlCompRaw, *mut c_void, *mut c_void) -> *mut QQmlCompRaw,
    fn_comp_drop: unsafe extern "C" fn(*mut QQmlCompRaw),
    fn_comp_setdata: unsafe extern "C" fn(*mut QQmlCompRaw, *const QByteArrayRaw, *const QUrlRaw),
    fn_comp_isready: unsafe extern "C" fn(*const QQmlCompRaw) -> bool,
    fn_comp_err: unsafe extern "C" fn(*const QQmlCompRaw, *mut QStringRaw) -> *mut QStringRaw,
    fn_comp_create: unsafe extern "C" fn(*mut QQmlCompRaw, *mut c_void) -> *mut c_void,
}

unsafe impl Send for QtApi {}

#[derive(Default)]
struct WinThemeCache {
    orig_colors: HashMap<(usize, i32), String>,
    written_props: HashSet<(usize, i32)>,
    applied_sig: HashMap<usize, u64>,
    css_hidden: HashSet<usize>,
    css_opacity: HashSet<usize>,
    p4f_hidden: HashSet<usize>,
}

struct LvColorSlot {
    ptr: usize,
    orig_raw: QColorRaw,
    orig_hex: String,
    is_text: bool,
}

struct InjectedBar {
    item_ptr: usize,
    win_id: usize,
    root_ptr: usize,
    is_settings: bool,
    is_export: bool,
    is_editor: bool,
    last_cap_clicks: i32,
    last_cce_clicks: i32,
    last_update_clicks: i32,
    last_action_seq: i32,
    last_export_seq: i32,
    last_browse_seq: i32,
    cfg_sync_seq: i32,
    last_proj_sig: String,
    close_req_seq: i32,
    last_theme_rev: u64,
    last_data_rev: u64,
    open_req_seq: i32,
    cmd_seq: i32,
    last_bridge_seq: i32,
    last_ctx_sig: String,
    last_tpl_req_seq: i32,
    last_tpl_rev: u64,
}

#[derive(Clone, PartialEq)]
enum CcePhase {
    Idle,
    WaitFocus,
    Compound,
    PreProcess,
    WaitClip,
    Decrypting,
    Uncompound,
    DoneFlash,
}

struct CceJob {
    phase: CcePhase,
    step_at: Instant,
    target_bar_win: usize,
    target_hwnd: usize,
    project_dir: PathBuf,
    project_name: String,
    before_files: HashMap<PathBuf, (u64, u64)>,
    cand_file: Option<(PathBuf, u64, Instant)>,
    worker_done: Arc<Mutex<Option<Result<String, String>>>>,
    label: String,
    did_compound: bool,
    custom_title: String,
    export_format: String,
    export_codec: String,
    export_colorspace: String,
    export_video: bool,
    export_audio: bool,
    audio_format: String,
    export_gif: bool,
    gif_res: String,
}

impl Default for CceJob {
    fn default() -> Self {
        Self {
            phase: CcePhase::Idle,
            step_at: Instant::now(),
            target_bar_win: 0,
            target_hwnd: 0,
            project_dir: PathBuf::new(),
            project_name: String::new(),
            before_files: HashMap::new(),
            cand_file: None,
            worker_done: Arc::new(Mutex::new(None)),
            label: "P4F Export".into(),
            did_compound: false,
            custom_title: String::new(),
            export_format: String::new(),
            export_codec: String::new(),
            export_colorspace: "rec709".into(),
            export_video: true,
            export_audio: false,
            audio_format: String::new(),
            export_gif: false,
            gif_res: String::new(),
        }
    }
}

struct RuntimeState {
    base_dir: PathBuf,
    api: Option<QtApi>,
    lv_inited: bool,
    lv_slots: Vec<LvColorSlot>,
    lv_themed: usize,
    lv_applied_rgb: HashSet<String>,
    theme_rgb_to_orig: HashMap<String, String>,
    cfg_sig: u64,
    cfg: CaptifyCfg,
    theme: ThemeData,
    extra_colors: HashMap<String, String>,
    hide_classes: Vec<String>,
    js_extra_colors: HashMap<String, String>,
    js_hide_classes: Vec<String>,
    js_cce_enabled: Option<bool>,
    js_p4f_visuals: Option<bool>,
    js_caption_tpl_enabled: Option<bool>,
    js_effects_dirty: bool,
    last_plugin_bundle_sig: u64,
    update_available_ver: String,
    update_slot: Arc<Mutex<Option<String>>>,
    update_check_started: bool,
    tpl_list_json: String,
    tpl_status: String,
    tpl_rev: u64,
    bound_hook_ptr: usize,
    bound_hook_engines: HashSet<usize>,
    bound_state_ptr: usize,
    bound_state_engines: HashSet<usize>,
    last_tpl_dir_sig: u64,
    meta_color_props: HashMap<usize, Vec<(i32, bool)>>,
    win_caches: HashMap<usize, WinThemeCache>,
    orig_win_color: HashMap<usize, (QColorRaw, i32)>,
    applied_opacity: HashMap<usize, i32>,
    theme_rev: u64,
    data_rev: u64,
    settings_status: String,
    want_open_captify_tab: bool,
    bg_result: Arc<Mutex<Option<(String, Option<String>)>>>,
    cache_mb_slot: Arc<Mutex<Option<u64>>>,
    cache_mb: u64,
    cache_scan_started: bool,
    total_themed: usize,
    cur_interval: u32,
    ticks: u64,
    last_state_write: u64,
    injected_bars: HashMap<usize, InjectedBar>,
    prev_alive_wins: HashSet<usize>,
    home_dwm_done: HashSet<usize>,
    hooked_engines: HashSet<usize>,
    cce: CceJob,
    last_trigger_sig: u64,
    pending_js_run: Option<(String, String)>,
    pending_js_wait: Option<(usize, String, i32)>,
    plugin_load_seq: i32,
    plugin_load_bundle: String,
}

static RT: OnceLock<Mutex<RuntimeState>> = OnceLock::new();
static mut SELF_MODULE: *mut c_void = null_mut();

fn default_downloads_dir() -> String {
    if Path::new(r"E:\Downloads").is_dir() {
        return r"E:\Downloads".into();
    }
    if let Some(u) = env::var_os("USERPROFILE") {
        return PathBuf::from(u).join("Downloads").to_string_lossy().into_owned();
    }
    r"C:\Downloads".into()
}

fn resolve_decrypt_exe(base: &Path) -> PathBuf {
    let bundled = base.join("runtime").join("decrypt_compound.exe");
    if bundled.is_file() {
        return bundled;
    }
    PathBuf::from(r"E:\decryptcompound\decrypt_compound.exe")
}

fn detect_base_dir() -> PathBuf {
    unsafe {
        if !SELF_MODULE.is_null() {
            let mut buf = [0u16; 520];
            let n = GetModuleFileNameW(SELF_MODULE, buf.as_mut_ptr(), buf.len() as u32);
            if n > 0 {
                let p = PathBuf::from(String::from_utf16_lossy(&buf[..n as usize]));
                let mut cur = p.parent();
                for _ in 0..5 {
                    if let Some(d) = cur {
                        if d.join("config.json").is_file() || d.join("Captify.exe").is_file() {
                            return d.to_path_buf();
                        }
                        cur = d.parent();
                    }
                }
            }
        }
    }
    if let Some(la) = env::var_os("LOCALAPPDATA") {
        let p = PathBuf::from(la).join("Captify");
        if p.join("config.json").is_file() || p.join("Captify.exe").is_file() {
            return p;
        }
    }
    PathBuf::from(r"E:\Captify")
}

fn cce_log(base: &Path, msg: &str) {
    let lp = base.join("runtime").join("cce_log.txt");
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(lp) {
        let ts = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        let _ = writeln!(f, "[{}] {}", ts, msg);
    }
}

unsafe fn load_qt_api() -> Option<QtApi> {
    let hc = GetModuleHandleA(b"Qt6Core.dll\0".as_ptr() as *const c_char);
    let hg = GetModuleHandleA(b"Qt6Gui.dll\0".as_ptr() as *const c_char);
    let hq = GetModuleHandleA(b"Qt6Quick.dll\0".as_ptr() as *const c_char);
    let hm = GetModuleHandleA(b"Qt6Qml.dll\0".as_ptr() as *const c_char);
    if hc.is_null() || hg.is_null() || hq.is_null() || hm.is_null() {
        return None;
    }
    macro_rules! sym {
        ($h:expr, $s:expr) => {{
            let p = GetProcAddress($h, $s.as_ptr() as *const c_char);
            if p.is_null() {
                return None;
            }
            std::mem::transmute(p)
        }};
    }
    Some(QtApi {
        fn_top: sym!(hg, b"?topLevelWindows@QGuiApplication@@SA?AV?$QList@PEAVQWindow@@@@XZ\0"),
        fn_title: sym!(hg, b"?title@QWindow@@QEBA?AVQString@@XZ\0"),
        fn_win_id: sym!(hg, b"?winId@QWindow@@QEBA_KXZ\0"),
        fn_win_type: sym!(hg, b"?type@QWindow@@QEBA?AW4WindowType@Qt@@XZ\0"),
        fn_set_vis: sym!(hg, b"?setVisible@QWindow@@QEAAX_N@Z\0"),
        fn_is_vis: sym!(hg, b"?isVisible@QWindow@@QEBA_NXZ\0"),
        fn_set_op: sym!(hg, b"?setOpacity@QWindow@@QEAAXN@Z\0"),
        fn_qcol_str: sym!(hg, b"??0QColor@@QEAA@AEBVQString@@@Z\0"),
        fn_qcol_name: sym!(hg, b"?name@QColor@@QEBA?AVQString@@W4NameFormat@1@@Z\0"),
        fn_qcol_valid: sym!(hg, b"?isValid@QColor@@QEBA_NXZ\0"),
        fn_qcol_alpha: sym!(hg, b"?alpha@QColor@@QEBAHXZ\0"),
        fn_qcol_tovar: sym!(hg, b"??BQColor@@QEBA?AVQVariant@@XZ\0"),
        fn_meta: sym!(hc, b"?metaObject@QObject@@UEBAPEBUQMetaObject@@XZ\0"),
        fn_cls: sym!(hc, b"?className@QMetaObject@@QEBAPEBDXZ\0"),
        fn_inh: sym!(hc, b"?inherits@QObject@@QEBA_NPEBD@Z\0"),
        fn_onm: sym!(hc, b"?objectName@QObject@@QEBA?AVQString@@XZ\0"),
        fn_set_parent: sym!(hc, b"?setParent@QObject@@QEAAXPEAV1@@Z\0"),
        fn_obj_kids: sym!(hc, b"?children@QObject@@QEBAAEBV?$QList@PEAVQObject@@@@XZ\0"),
        fn_prop_cnt: sym!(hc, b"?propertyCount@QMetaObject@@QEBAHXZ\0"),
        fn_meta_prop: sym!(hc, b"?property@QMetaObject@@QEBA?AVQMetaProperty@@H@Z\0"),
        fn_mp_type: sym!(hc, b"?typeName@QMetaProperty@@QEBAPEBDXZ\0"),
        fn_mp_name: sym!(hc, b"?name@QMetaProperty@@QEBAPEBDXZ\0"),
        fn_mp_writable: sym!(hc, b"?isWritable@QMetaProperty@@QEBA_NXZ\0"),
        fn_mp_read: sym!(hc, b"?read@QMetaProperty@@QEBA?AVQVariant@@PEBVQObject@@@Z\0"),
        fn_mp_write: sym!(hc, b"?write@QMetaProperty@@QEBA_NPEAVQObject@@AEBVQVariant@@@Z\0"),
        fn_ci: sym!(hq, b"?contentItem@QQuickWindow@@QEBAPEAVQQuickItem@@XZ\0"),
        fn_win_color: sym!(hq, b"?color@QQuickWindow@@QEBA?AVQColor@@XZ\0"),
        fn_set_wcol: sym!(hq, b"?setColor@QQuickWindow@@QEAAXAEBVQColor@@@Z\0"),
        fn_win_update: sym!(hq, b"?update@QQuickWindow@@QEAAXXZ\0"),
        fn_item_update: sym!(hq, b"?update@QQuickItem@@QEAAXXZ\0"),
        fn_kids: sym!(hq, b"?childItems@QQuickItem@@QEBA?AV?$QList@PEAVQQuickItem@@@@XZ\0"),
        fn_set_parent_item: sym!(hq, b"?setParentItem@QQuickItem@@QEAAXPEAV1@@Z\0"),
        fn_prop: sym!(hc, b"?property@QObject@@QEBA?AVQVariant@@PEBD@Z\0"),
        fn_setprop: sym!(hc, b"?setProperty@QObject@@QEAA_NPEBDAEBVQVariant@@@Z\0"),
        fn_vstr: sym!(hc, b"?toString@QVariant@@QEBA?AVQString@@XZ\0"),
        fn_vint: sym!(hc, b"?toInt@QVariant@@QEBAHPEA_N@Z\0"),
        fn_qstr: sym!(hc, b"?fromUtf8@QString@@SA?AV1@PEBD_J@Z\0"),
        fn_vfroms: sym!(hc, b"??0QVariant@@QEAA@AEBVQString@@@Z\0"),
        fn_vfromi: sym!(hc, b"??0QVariant@@QEAA@H@Z\0"),
        fn_vfromb: sym!(hc, b"??0QVariant@@QEAA@_N@Z\0"),
        fn_vfromd: {
            let p = GetProcAddress(hc, b"??0QVariant@@QEAA@N@Z\0".as_ptr() as *const c_char);
            if p.is_null() { None } else { Some(std::mem::transmute(p)) }
        },
        fn_qstr_drop: sym!(hc, b"??1QString@@QEAA@XZ\0"),
        fn_var_drop: sym!(hc, b"??1QVariant@@QEAA@XZ\0"),
        fn_qba_new: sym!(hc, b"??0QByteArray@@QEAA@PEBD_J@Z\0"),
        fn_qba_drop: sym!(hc, b"??1QByteArray@@QEAA@XZ\0"),
        fn_qurl_new: sym!(hc, b"??0QUrl@@QEAA@AEBVQString@@W4ParsingMode@0@@Z\0"),
        fn_qurl_drop: sym!(hc, b"??1QUrl@@QEAA@XZ\0"),
        fn_qurl_tostr: sym!(hc, b"?toString@QUrl@@QEBA?AVQString@@V?$QUrlTwoFlags@W4UrlFormattingOption@QUrl@@W4ComponentFormattingOption@2@@@@Z\0"),
        fn_qurl_local: sym!(hc, b"?fromLocalFile@QUrl@@SA?AV1@AEBVQString@@@Z\0"),
        fn_qurl_copy: sym!(hc, b"??0QUrl@@QEAA@AEBV0@@Z\0"),
        fn_add_url_int: sym!(hm, b"?addUrlInterceptor@QQmlEngine@@QEAAXPEAVQQmlAbstractUrlInterceptor@@@Z\0"),
        fn_dealloc: sym!(hc, b"?deallocate@QArrayData@@SAXPEAU1@_J1@Z\0"),
        fn_qver: sym!(hc, b"qVersion\0"),
        fn_qml_engine: sym!(hm, b"?qmlEngine@@YAPEAVQQmlEngine@@PEBVQObject@@@Z\0"),
        fn_qml_ctx: sym!(hm, b"?qmlContext@@YAPEAVQQmlContext@@PEBVQObject@@@Z\0"),
        fn_root_ctx: {
            let p = GetProcAddress(hm, b"?rootContext@QQmlEngine@@QEBAPEAVQQmlContext@@XZ\0".as_ptr() as *const c_char);
            if p.is_null() { None } else { Some(std::mem::transmute(p)) }
        },
        fn_set_ctx_prop: {
            let p = GetProcAddress(hm, b"?setContextProperty@QQmlContext@@QEAAXAEBVQString@@PEAVQObject@@@Z\0".as_ptr() as *const c_char);
            if p.is_null() { None } else { Some(std::mem::transmute(p)) }
        },
        fn_comp_new: sym!(hm, b"??0QQmlComponent@@QEAA@PEAVQQmlEngine@@PEAVQObject@@@Z\0"),
        fn_comp_drop: sym!(hm, b"??1QQmlComponent@@UEAA@XZ\0"),
        fn_comp_setdata: sym!(hm, b"?setData@QQmlComponent@@QEAAXAEBVQByteArray@@AEBVQUrl@@@Z\0"),
        fn_comp_isready: sym!(hm, b"?isReady@QQmlComponent@@QEBA_NXZ\0"),
        fn_comp_err: sym!(hm, b"?errorString@QQmlComponent@@QEBA?AVQString@@XZ\0"),
        fn_comp_create: sym!(hm, b"?create@QQmlComponent@@UEAAPEAVQObject@@PEAVQQmlContext@@@Z\0"),
    })
}

unsafe fn drop_qlist(api: &QtApi, list: &mut QListRaw) {
    if !list.d.is_null() {
        let rc = &*(list.d as *const AtomicI32);
        let cur = rc.load(Ordering::Acquire);
        if cur > 0 && rc.fetch_sub(1, Ordering::AcqRel) == 1 {
            (api.fn_dealloc)(list.d, 8, 8);
        }
        list.d = null_mut();
    }
}

unsafe fn qstr_take(api: &QtApi, q: &mut QStringRaw) -> String {
    let res = if !q.ptr.is_null() && q.size > 0 && q.size <= 65536 {
        String::from_utf16_lossy(std::slice::from_raw_parts(q.ptr, q.size as usize))
    } else {
        String::new()
    };
    (api.fn_qstr_drop)(q);
    res
}

unsafe fn make_qcolor(api: &QtApi, hex: &str) -> QColorRaw {
    let mut qs = QStringRaw { d: null_mut(), ptr: null(), size: 0 };
    (api.fn_qstr)(&mut qs, hex.as_ptr() as *const c_char, hex.len() as isize);
    let mut qcol = QColorRaw { spec: 0, pad: [0; 5] };
    (api.fn_qcol_str)(&mut qcol, &qs);
    (api.fn_qstr_drop)(&mut qs);
    qcol
}

unsafe fn qcolor_to_hex(api: &QtApi, col: *const QColorRaw) -> String {
    if col.is_null() || !(api.fn_qcol_valid)(col) {
        return String::new();
    }
    let mut qs = QStringRaw { d: null_mut(), ptr: null(), size: 0 };
    (api.fn_qcol_name)(col, &mut qs, 1);
    qstr_take(api, &mut qs)
}

unsafe fn set_prop_str(api: &QtApi, obj: *mut c_void, name_nul: &[u8], val: &str) {
    let mut qs = QStringRaw { d: null_mut(), ptr: null(), size: 0 };
    (api.fn_qstr)(&mut qs, val.as_ptr() as *const c_char, val.len() as isize);
    let mut var = QVariantRaw { data: [0u8; 32] };
    (api.fn_vfroms)(&mut var, &qs);
    (api.fn_setprop)(obj, name_nul.as_ptr() as *const c_char, &var);
    (api.fn_var_drop)(&mut var);
    (api.fn_qstr_drop)(&mut qs);
}

unsafe fn set_prop_int(api: &QtApi, obj: *mut c_void, name_nul: &[u8], val: i32) {
    let mut var = QVariantRaw { data: [0u8; 32] };
    (api.fn_vfromi)(&mut var, val);
    (api.fn_setprop)(obj, name_nul.as_ptr() as *const c_char, &var);
    (api.fn_var_drop)(&mut var);
}

unsafe fn set_prop_bool(api: &QtApi, obj: *mut c_void, name_nul: &[u8], val: bool) {
    let mut var = QVariantRaw { data: [0u8; 32] };
    (api.fn_vfromb)(&mut var, val);
    (api.fn_setprop)(obj, name_nul.as_ptr() as *const c_char, &var);
    (api.fn_var_drop)(&mut var);
}

unsafe fn set_prop_f64(api: &QtApi, obj: *mut c_void, name_nul: &[u8], val: f64) {
    if let Some(f) = api.fn_vfromd {
        let mut var = QVariantRaw { data: [0u8; 32] };
        f(&mut var, val);
        (api.fn_setprop)(obj, name_nul.as_ptr() as *const c_char, &var);
        (api.fn_var_drop)(&mut var);
    }
}

unsafe fn get_prop_int(api: &QtApi, obj: *mut c_void, name_nul: &[u8]) -> i32 {
    let mut var = QVariantRaw { data: [0u8; 32] };
    (api.fn_prop)(obj, &mut var, name_nul.as_ptr() as *const c_char);
    let mut ok = false;
    let res = (api.fn_vint)(&var, &mut ok);
    (api.fn_var_drop)(&mut var);
    if ok { res } else { 0 }
}

unsafe fn get_prop_str(api: &QtApi, obj: *mut c_void, name_nul: &[u8]) -> String {
    let mut var = QVariantRaw { data: [0u8; 32] };
    (api.fn_prop)(obj, &mut var, name_nul.as_ptr() as *const c_char);
    let mut qs = QStringRaw { d: null_mut(), ptr: null(), size: 0 };
    (api.fn_vstr)(&mut var, &mut qs);
    let s = qstr_take(api, &mut qs);
    (api.fn_var_drop)(&mut var);
    s
}

unsafe fn set_win_bg_color(api: &QtApi, win: *mut c_void, hex: &str) {
    let qcol = make_qcolor(api, hex);
    (api.fn_set_wcol)(win, &qcol);
}

unsafe fn set_engine_ctx_obj(api: &QtApi, eng: *mut c_void, name: &str, obj: *mut c_void) -> bool {
    let (Some(f_rc), Some(f_sc)) = (api.fn_root_ctx, api.fn_set_ctx_prop) else {
        return false;
    };
    if eng.is_null() {
        return false;
    }
    let ctx = f_rc(eng);
    if ctx.is_null() {
        return false;
    }
    let mut qs = QStringRaw { d: null_mut(), ptr: null(), size: 0 };
    (api.fn_qstr)(&mut qs, name.as_ptr() as *const c_char, name.len() as isize);
    f_sc(ctx, &qs, obj);
    (api.fn_qstr_drop)(&mut qs);
    true
}

fn safe_opaque_hex(hex: &str) -> String {
    if let Some((r, g, b, alpha)) = parse_hex_rgb(hex) {
        if r <= 2 && g <= 2 && b <= 2 {
            return with_alpha("#08080b", &alpha);
        }
    }
    hex.to_string()
}

fn file_sig(p: &Path) -> u64 {
    fs::metadata(p)
        .ok()
        .map(|m| {
            let mt = m
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_millis() as u64)
                .unwrap_or(0);
            mt ^ m.len().wrapping_mul(0x9e3779b97f4a7c15)
        })
        .unwrap_or(0)
}

fn compute_dir_sig(base: &Path) -> u64 {
    let mut h = file_sig(&base.join("config.json"));
    for sub in ["themes", "plugins"] {
        if let Ok(rd) = fs::read_dir(base.join(sub)) {
            for ent in rd.flatten() {
                h = h.wrapping_mul(31).wrapping_add(file_sig(&ent.path()));
            }
        }
    }
    h
}

fn default_cfg() -> CaptifyCfg {
    let mut ep = HashMap::new();
    ep.insert("p4f".into(), true);
    ep.insert("caption_templates".into(), false);
    ep.insert("hide_update_popup".into(), true);
    ep.insert("oled_enhancer".into(), false);
    ep.insert("quick_backup".into(), true);
    ep.insert("open_drafts".into(), true);
    CaptifyCfg {
        active_theme: "midnight_purple".into(),
        window_opacity: 100,
        show_titlebar_button: true,
        attach_settings_button: true,
        button_label: "Captify".into(),
        scan_interval_ms: 400,
        hide_update_popup: true,
        shortcut_profile: "Custom1".into(),
        captify_hotkey: "Ctrl+Shift+F12".into(),
        decrypt_default_fps: "60".into(),
        decrypt_default_res: "original".into(),
        decrypt_default_bitrate: "good".into(),
        decrypt_default_format: "mp4".into(),
        decrypt_default_codec: "h264".into(),
        decrypt_out_dir: default_downloads_dir(),
        decrypt_open_explorer: true,
        cce_auto_uncompound: true,
        enabled_plugins: ep,
        ..Default::default()
    }
}

fn save_cfg(base: &Path, cfg: &CaptifyCfg) {
    let p = base.join("config.json");
    if let Ok(s) = serde_json::to_string_pretty(cfg) {
        let _ = fs::write(p, s);
    }
}

fn strip_block_comments(src: &str) -> String {
    let mut out = String::with_capacity(src.len());
    let b = src.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if i + 1 < b.len() && b[i] == b'/' && b[i + 1] == b'*' {
            i += 2;
            while i + 1 < b.len() && !(b[i] == b'*' && b[i + 1] == b'/') {
                i += 1;
            }
            i = (i + 2).min(b.len());
            continue;
        }
        if let Some(ch) = src[i..].chars().next() {
            out.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }
    out
}

fn unquote_val(s: &str) -> String {
    let t = s.trim();
    if t.len() >= 2 && ((t.starts_with('"') && t.ends_with('"')) || (t.starts_with('\'') && t.ends_with('\''))) {
        t[1..t.len() - 1].to_string()
    } else {
        t.to_string()
    }
}

fn hash_bytes(bytes: &[u8]) -> u64 {
    let mut h = 14695981039346656037u64;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(1099511628211);
    }
    h
}

fn resolve_css_val(raw: &str, vars: &HashMap<String, String>) -> String {
    let mut s = raw.trim().to_string();
    if s.len() >= 10 && s[s.len() - 10..].eq_ignore_ascii_case("!important") {
        s = s[..s.len() - 10].trim().to_string();
    }
    for _ in 0..4 {
        let low = s.to_lowercase();
        let Some(pos) = low.find("var(") else {
            break;
        };
        let rest = &s[pos + 4..];
        let Some(end_rel) = rest.find(')') else {
            break;
        };
        let inner = rest[..end_rel].trim();
        let (name_raw, fallback_opt) = match inner.split_once(',') {
            Some((a, b)) => (a.trim(), Some(b.trim())),
            None => (inner, None),
        };
        let key = name_raw.trim_start_matches("--").trim().to_lowercase();
        let repl = vars
            .get(&key)
            .map(|v| v.as_str())
            .or(fallback_opt)
            .unwrap_or("");
        let mut next = String::with_capacity(s.len());
        next.push_str(&s[..pos]);
        next.push_str(repl);
        next.push_str(&rest[end_rel + 1..]);
        s = next.trim().to_string();
    }
    unquote_val(&s)
}

fn parse_css_blocks(src: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let bytes = src.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let Some(open_rel) = src[i..].find('{') else {
            break;
        };
        let open = i + open_rel;
        let sel = src[i..open].trim().to_string();
        let mut depth = 1i32;
        let mut j = open + 1;
        while j < bytes.len() && depth > 0 {
            if bytes[j] == b'{' {
                depth += 1;
            } else if bytes[j] == b'}' {
                depth -= 1;
            }
            j += 1;
        }
        if depth == 0 {
            let body = src[open + 1..j - 1].to_string();
            if !sel.is_empty() {
                out.push((sel, body));
            }
            i = j;
        } else {
            break;
        }
    }
    out
}

fn parse_theme_css(id: &str, txt: &str) -> ThemeData {
    let mut th = ThemeData {
        id: id.to_string(),
        name: id.to_string(),
        ..Default::default()
    };
    let clean = strip_block_comments(txt);
    let blocks = parse_css_blocks(&clean);
    let mut vars: HashMap<String, String> = HashMap::new();

    for (sel, body) in &blocks {
        if sel.to_lowercase().contains(":root") {
            for raw_ln in body.split(|c| c == ';' || c == '\n') {
                let ln = raw_ln.trim();
                if let Some(rest) = ln.strip_prefix("--") {
                    if let Some((k, v)) = rest.split_once(':') {
                        let key = k.trim().to_lowercase();
                        let val = unquote_val(v);
                        vars.insert(key, val);
                    }
                }
            }
        }
    }

    for (k, val) in &vars {
        match k.as_str() {
            "name" => if !val.is_empty() { th.name = val.clone() },
            "author" => th.author = val.clone(),
            "bg" | "background" | "background-primary" => th.bg = val.clone(),
            "surface" | "background-secondary" => th.surface = val.clone(),
            "card" | "background-tertiary" | "background-elevated" => th.card = val.clone(),
            "accent" | "primary" | "brand" => th.accent = val.clone(),
            "text" | "foreground" | "text-primary" => th.text = val.clone(),
            _ => {}
        }
    }

    for (sel_list, body) in &blocks {
        if sel_list.to_lowercase().contains(":root") {
            continue;
        }
        let mut bg: Option<String> = None;
        let mut color: Option<String> = None;
        let mut display_none = false;
        let mut opacity: Option<f64> = None;

        for raw_ln in body.split(|c| c == ';' || c == '\n') {
            let ln = raw_ln.trim();
            if ln.is_empty() {
                continue;
            }
            let Some((k_raw, v_raw)) = ln.split_once(':') else {
                continue;
            };
            let k = k_raw.trim().to_lowercase();
            let v = resolve_css_val(v_raw, &vars);
            match k.as_str() {
                "background-color" | "background" => {
                    if !v.is_empty() {
                        bg = Some(v);
                    }
                }
                "color" => {
                    if !v.is_empty() {
                        color = Some(v);
                    }
                }
                "display" => {
                    if v.eq_ignore_ascii_case("none") {
                        display_none = true;
                    }
                }
                "visibility" => {
                    if v.eq_ignore_ascii_case("hidden") {
                        display_none = true;
                    }
                }
                "opacity" => {
                    if let Ok(op) = v.parse::<f64>() {
                        opacity = Some(op.clamp(0.0, 1.0));
                    }
                }
                _ => {}
            }
        }

        for raw_sel in sel_list.split(',') {
            let sel = raw_sel.trim();
            if sel.is_empty() {
                continue;
            }
            let lsel = sel.to_lowercase();
            match lsel.as_str() {
                "window" | "homepage" | "editor" | "body" | "html" | "*" => {
                    if let Some(ref b) = bg {
                        th.bg = b.clone();
                    }
                    if let Some(ref c) = color {
                        th.text = c.clone();
                    }
                    if let Some(op) = opacity {
                        th.css_opacity = Some((op * 100.0).round() as i32);
                    }
                }
                "panel" | "sidebar" | "timeline" | "header" | "toolbar" => {
                    if let Some(ref b) = bg {
                        th.surface = b.clone();
                    }
                }
                "card" | "input" | "button" | "dropdown" | "combobox" => {
                    if let Some(ref b) = bg {
                        th.card = b.clone();
                    }
                }
                "primarybutton" | "exportbutton" | "accent" | ".accent" | ".primary" => {
                    if let Some(a) = bg.as_ref().or(color.as_ref()) {
                        th.accent = a.clone();
                    }
                }
                _ if lsel.starts_with('[') && lsel.ends_with(']') => {
                    let inner = &sel[1..sel.len() - 1];
                    if let Some((attr, val_raw)) = inner.split_once('=') {
                        let ak = attr.trim().to_lowercase();
                        if matches!(ak.as_str(), "color" | "background" | "background-color") {
                            let from_hex = unquote_val(val_raw).to_lowercase();
                            if from_hex.starts_with('#') {
                                if let Some(to_hex) = bg.as_ref().or(color.as_ref()) {
                                    if to_hex.starts_with('#') {
                                        th.css_color_map.insert(from_hex, to_hex.clone());
                                    }
                                }
                            }
                        }
                    }
                }
                _ if sel.starts_with('#') => {
                    let target = sel[1..].trim().to_lowercase();
                    if !target.is_empty() {
                        th.css_rules.push(CssRule {
                            is_id: true,
                            target,
                            bg: bg.clone(),
                            color: color.clone(),
                            display_none,
                            opacity,
                        });
                    }
                }
                _ => {
                    let target = sel.trim_start_matches('.').trim().to_string();
                    let target_low = target.to_lowercase();
                    if !target_low.is_empty() {
                        if display_none && !th.css_hide_classes.contains(&target) {
                            th.css_hide_classes.push(target);
                        }
                        th.css_rules.push(CssRule {
                            is_id: false,
                            target: target_low,
                            bg: bg.clone(),
                            color: color.clone(),
                            display_none,
                            opacity,
                        });
                    }
                }
            }
        }
    }

    th
}

fn extract_js_str(txt: &str, key: &str) -> Option<String> {
    let bytes = txt.as_bytes();
    let k_bytes = key.as_bytes();
    let mut i = 0;
    while i + k_bytes.len() < bytes.len() {
        if &bytes[i..i + k_bytes.len()] == k_bytes {
            let prev_ok = i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_');
            let mut j = i + k_bytes.len();
            while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                j += 1;
            }
            if prev_ok && j < bytes.len() && bytes[j] == b':' {
                j += 1;
                while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                    j += 1;
                }
                if j < bytes.len() && (bytes[j] == b'"' || bytes[j] == b'\'') {
                    let q = bytes[j];
                    j += 1;
                    let start = j;
                    while j < bytes.len() && bytes[j] != q {
                        if bytes[j] == b'\\' && j + 1 < bytes.len() {
                            j += 2;
                        } else {
                            j += 1;
                        }
                    }
                    if j < bytes.len() {
                        return Some(txt[start..j].replace("\\\"", "\"").replace("\\'", "'"));
                    }
                }
            }
        }
        i += 1;
    }
    None
}

fn parse_plugin_js(id_fallback: &str, txt: &str, sig: u64) -> PluginManifest {
    let mut mf = PluginManifest {
        id: extract_js_str(txt, "id").unwrap_or_else(|| id_fallback.to_string()),
        name: extract_js_str(txt, "name").unwrap_or_else(|| id_fallback.to_string()),
        version: extract_js_str(txt, "version").unwrap_or_else(|| "1.0.0".to_string()),
        author: extract_js_str(txt, "author").unwrap_or_else(|| "Community".to_string()),
        description: extract_js_str(txt, "description").unwrap_or_default(),
        kind: extract_js_str(txt, "kind").unwrap_or_else(|| "js".to_string()),
        command: extract_js_str(txt, "command").unwrap_or_default(),
        has_js_run: txt.contains("onRun"),
        has_js_load: txt.contains("onLoad") || txt.contains("onUnload"),
        js_code: txt.to_string(),
        js_sig: sig,
    };
    if mf.id.is_empty() {
        mf.id = id_fallback.to_string();
    }
    if mf.name.is_empty() {
        mf.name = mf.id.clone();
    }
    if mf.has_js_run && mf.command.is_empty() {
        mf.command = "js:run".into();
    }
    mf
}

fn load_all_themes(base: &Path) -> Vec<ThemeData> {
    let mut map: HashMap<String, ThemeData> = HashMap::new();
    let tdir = base.join("themes");
    if let Ok(rd) = fs::read_dir(&tdir) {
        for ent in rd.flatten() {
            let p = ent.path();
            if p.extension().and_then(|e| e.to_str()) == Some("css") {
                let id = p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                if let Ok(txt) = fs::read_to_string(&p) {
                    map.insert(id.clone(), parse_theme_css(&id, &txt));
                }
            }
        }
    }
    if let Ok(rd) = fs::read_dir(&tdir) {
        for ent in rd.flatten() {
            let p = ent.path();
            if p.extension().and_then(|e| e.to_str()) == Some("json") {
                let id = p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                if map.contains_key(&id) {
                    continue;
                }
                if let Ok(txt) = fs::read_to_string(&p) {
                    if let Ok(mut th) = serde_json::from_str::<ThemeData>(&txt) {
                        if th.id.is_empty() { th.id = id.clone(); }
                        if th.name.is_empty() { th.name = th.id.clone(); }
                        map.insert(id, th);
                    }
                }
            }
        }
    }
    let mut out: Vec<ThemeData> = map.into_values().collect();
    out.sort_by(|a, b| (b.id == "default").cmp(&(a.id == "default")).then(a.name.cmp(&b.name)));
    out
}

fn load_all_plugins(base: &Path) -> Vec<PluginManifest> {
    let mut map: HashMap<String, PluginManifest> = HashMap::new();
    let pdir = base.join("plugins");
    if let Ok(rd) = fs::read_dir(&pdir) {
        for ent in rd.flatten() {
            let p = ent.path();
            if p.extension().and_then(|e| e.to_str()) == Some("js") {
                let id = p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                if let Ok(txt) = fs::read_to_string(&p) {
                    let sig = file_sig(&p) ^ hash_bytes(txt.as_bytes());
                    let mf = parse_plugin_js(&id, &txt, sig);
                    map.insert(mf.id.clone(), mf);
                }
            }
        }
    }
    if let Ok(rd) = fs::read_dir(&pdir) {
        for ent in rd.flatten() {
            let p = ent.path();
            if p.extension().and_then(|e| e.to_str()) == Some("json") {
                let id = p.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                if map.contains_key(&id) {
                    continue;
                }
                if let Ok(txt) = fs::read_to_string(&p) {
                    if let Ok(mut mf) = serde_json::from_str::<PluginManifest>(&txt) {
                        if mf.id.is_empty() { mf.id = id.clone(); }
                        if mf.name.is_empty() { mf.name = mf.id.clone(); }
                        map.insert(mf.id.clone(), mf);
                    }
                }
            }
        }
    }
    let mut out: Vec<PluginManifest> = map.into_values().collect();
    out.sort_by(|a, b| (b.id == "p4f").cmp(&(a.id == "p4f")).then(a.name.cmp(&b.name)));
    out
}

fn rebuild_active_effects(st: &mut RuntimeState) {
    st.extra_colors.clear();
    for (k, v) in &st.theme.css_color_map {
        st.extra_colors.insert(k.to_lowercase(), v.clone());
    }
    for (k, v) in &st.js_extra_colors {
        st.extra_colors.insert(k.to_lowercase(), v.clone());
    }
    st.hide_classes.clear();
    if st.cfg.hide_splash {
        st.hide_classes.push("SplashDialog".into());
    }
    for hc in &st.theme.css_hide_classes {
        if !st.hide_classes.iter().any(|x| x.eq_ignore_ascii_case(hc)) {
            st.hide_classes.push(hc.clone());
        }
    }
    for hc in &st.js_hide_classes {
        if !st.hide_classes.iter().any(|x| x.eq_ignore_ascii_case(hc)) {
            st.hide_classes.push(hc.clone());
        }
    }
}

fn rebuild_plugin_bundle(st: &mut RuntimeState) {
    let mut load_arr = Vec::new();
    for mf in load_all_plugins(&st.base_dir) {
        let enabled = st.cfg.enabled_plugins.get(&mf.id).copied().unwrap_or(mf.id == "p4f");
        if enabled && mf.has_js_load && !mf.js_code.is_empty() {
            load_arr.push(serde_json::json!({ "id": mf.id, "sig": mf.js_sig, "code": mf.js_code }));
        }
    }
    let json = serde_json::to_string(&load_arr).unwrap_or_else(|_| "[]".into());
    let bsig = hash_bytes(json.as_bytes());
    if bsig != st.last_plugin_bundle_sig || st.plugin_load_seq == 0 {
        st.last_plugin_bundle_sig = bsig;
        st.plugin_load_bundle = json;
        st.plugin_load_seq = st.plugin_load_seq.wrapping_add(1);
    }
}

fn reload_config(st: &mut RuntimeState) -> bool {
    let sig = compute_dir_sig(&st.base_dir);
    if sig == st.cfg_sig && st.ticks > 0 {
        return false;
    }
    st.cfg_sig = sig;
    st.theme_rev = st.theme_rev.wrapping_add(1);
    st.data_rev = st.data_rev.wrapping_add(1);
    st.total_themed = 0;

    let cfg_p = st.base_dir.join("config.json");
    st.cfg = fs::read_to_string(&cfg_p)
        .ok()
        .and_then(|s| serde_json::from_str::<CaptifyCfg>(&s).ok())
        .unwrap_or_else(default_cfg);
    if let Some(old_val) = st.cfg.enabled_plugins.remove("compoundclipexporter") {
        st.cfg.enabled_plugins.entry("p4f".into()).or_insert(old_val);
    }
    if !st.cfg.enabled_plugins.contains_key("p4f") {
        st.cfg.enabled_plugins.insert("p4f".into(), true);
    }
    if st.cfg.window_opacity < 50 || st.cfg.window_opacity > 100 {
        st.cfg.window_opacity = 100;
    }
    if st.cfg.button_label.is_empty() {
        st.cfg.button_label = "Captify".into();
    }
    if st.cfg.shortcut_profile.is_empty() {
        st.cfg.shortcut_profile = "Custom1".into();
    }
    if st.cfg.decrypt_out_dir.is_empty() {
        st.cfg.decrypt_out_dir = default_downloads_dir();
    }
    if st.cfg.decrypt_default_format.is_empty() {
        st.cfg.decrypt_default_format = "mp4".into();
    }
    if st.cfg.decrypt_default_codec.is_empty() {
        st.cfg.decrypt_default_codec = "h264".into();
    }

    let tid = if st.cfg.active_theme.is_empty() {
        "default"
    } else {
        st.cfg.active_theme.as_str()
    };
    let all_themes = load_all_themes(&st.base_dir);
    st.theme = all_themes.into_iter().find(|t| t.id == tid).unwrap_or_default();

    rebuild_plugin_bundle(st);
    rebuild_active_effects(st);
    true
}

fn build_themes_json(base: &Path) -> String {
    serde_json::to_string(&load_all_themes(base)).unwrap_or_else(|_| "[]".into())
}

fn build_plugins_json(base: &Path, cfg: &CaptifyCfg) -> String {
    let mut out = Vec::new();
    for mf in load_all_plugins(base) {
        let enabled = cfg.enabled_plugins.get(&mf.id).copied().unwrap_or(mf.id == "p4f");
        out.push(PluginUiRow {
            id: mf.id,
            name: mf.name,
            version: mf.version,
            author: mf.author,
            description: mf.description,
            command: mf.command,
            enabled,
        });
    }
    serde_json::to_string(&out).unwrap_or_else(|_| "[]".into())
}

fn build_shortcuts_json(profile: &str) -> String {
    let mut rows = Vec::new();
    if let Some(la) = env::var_os("LOCALAPPDATA") {
        let p = PathBuf::from(la).join(r"CapCut\User Data\Config\Shortcut").join(format!("{}.json", profile));
        if let Ok(txt) = fs::read_to_string(&p) {
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&txt) {
                if let Some(seq) = val.get("sequence").and_then(|v| v.as_object()) {
                    let prio = [
                        "segmentCombination",
                        "segmentRemoveCombination",
                        "precompileCombination",
                        "exportVideo",
                        "cutoff",
                        "cutLeft",
                        "cutRight",
                        "del",
                        "activeSpeedControl",
                        "addBasicKeyframe",
                    ];
                    let mut tmp: Vec<(usize, String, String)> = seq
                        .iter()
                        .map(|(k, v)| {
                            let keys = v
                                .as_array()
                                .map(|a| a.iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join(" / "))
                                .unwrap_or_default();
                            let pi = prio.iter().position(|&x| x == k).unwrap_or(999);
                            (pi, k.clone(), keys)
                        })
                        .collect();
                    tmp.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
                    for (_, a, k) in tmp {
                        rows.push(ShortcutUiRow { action: a, keys: k });
                    }
                }
            }
        }
    }
    serde_json::to_string(&rows).unwrap_or_else(|_| "[]".into())
}

fn dir_size_mb(dir: &Path, depth: usize) -> u64 {
    fn walk(d: &Path, dep: usize) -> u64 {
        if dep == 0 || !d.is_dir() {
            return 0;
        }
        let mut tot = 0u64;
        if let Ok(rd) = fs::read_dir(d) {
            for ent in rd.flatten() {
                let p = ent.path();
                if p.is_file() {
                    tot += p.metadata().map(|m| m.len()).unwrap_or(0);
                } else if p.is_dir() {
                    tot += walk(&p, dep - 1);
                }
            }
        }
        tot
    }
    walk(dir, depth) / (1024 * 1024)
}

fn build_cfg_json(st: &RuntimeState) -> String {
    let mut v = serde_json::to_value(&st.cfg).unwrap_or_else(|_| serde_json::json!({}));
    if let Some(o) = v.as_object_mut() {
        o.insert("cache_mb".into(), serde_json::Value::from(st.cache_mb));
        o.insert("theme_bg".into(), serde_json::Value::from(st.theme.bg.as_str()));
        o.insert("theme_surface".into(), serde_json::Value::from(st.theme.surface.as_str()));
        o.insert("theme_card".into(), serde_json::Value::from(st.theme.card.as_str()));
        o.insert("theme_accent".into(), serde_json::Value::from(effective_accent(st)));
        o.insert("theme_text".into(), serde_json::Value::from(st.theme.text.as_str()));
        o.insert("captify_version".into(), serde_json::Value::from(updater::CAPTIFY_VERSION));
        o.insert("update_available".into(), serde_json::Value::from(st.update_available_ver.as_str()));
    }
    serde_json::to_string(&v).unwrap_or_else(|_| "{}".into())
}

fn spawn_cache_scan(st: &mut RuntimeState) {
    if st.cache_scan_started {
        return;
    }
    st.cache_scan_started = true;
    let slot = st.cache_mb_slot.clone();
    thread::spawn(move || {
        let cmb = env::var_os("LOCALAPPDATA")
            .map(|la| dir_size_mb(&PathBuf::from(la).join(r"CapCut\User Data\Cache"), 4))
            .unwrap_or(0);
        if let Ok(mut g) = slot.lock() {
            *g = Some(cmb);
        }
    });
}

unsafe fn push_settings_data(api: &QtApi, bar: &mut InjectedBar, st: &RuntimeState) {
    let obj = bar.item_ptr as *mut c_void;
    set_prop_str(api, obj, b"themesJson\0", &build_themes_json(&st.base_dir));
    set_prop_str(api, obj, b"pluginsJson\0", &build_plugins_json(&st.base_dir, &st.cfg));
    set_prop_str(api, obj, b"shortcutsJson\0", &build_shortcuts_json(&st.cfg.shortcut_profile));
    set_prop_str(api, obj, b"cfgJson\0", &build_cfg_json(st));
    set_prop_str(api, obj, b"statusText\0", &st.settings_status);
    bar.last_data_rev = st.data_rev;
}

unsafe fn init_lv_colors(api: &QtApi, st: &mut RuntimeState) {
    if st.lv_inited {
        return;
    }
    let hf = GetModuleHandleA(b"FusionUI.dll\0".as_ptr() as *const c_char);
    if hf.is_null() {
        return;
    }
    st.lv_inited = true;
    let base = hf as *const u8;
    if *(base as *const u16) != 0x5A4D {
        return;
    }
    let pe_off = *(base.add(0x3C) as *const u32) as usize;
    if *(base.add(pe_off) as *const u32) != 0x00004550 {
        return;
    }
    let opt = pe_off + 24;
    let magic = *(base.add(opt) as *const u16);
    let exp_rva = *(base.add(opt + if magic == 0x20b { 112 } else { 96 }) as *const u32) as usize;
    if exp_rva == 0 {
        return;
    }
    let exp_dir = base.add(exp_rva);
    let num_names = *(exp_dir.add(24) as *const u32) as usize;
    let funcs_rva = *(exp_dir.add(28) as *const u32) as usize;
    let names_rva = *(exp_dir.add(32) as *const u32) as usize;
    let ords_rva = *(exp_dir.add(36) as *const u32) as usize;
    let funcs = base.add(funcs_rva) as *const u32;
    let names = base.add(names_rva) as *const u32;
    let ords = base.add(ords_rva) as *const u16;

    for i in 0..num_names {
        let nrva = *names.add(i) as usize;
        if nrva == 0 {
            continue;
        }
        let nm = CStr::from_ptr(base.add(nrva) as *const c_char).to_string_lossy();
        if !nm.ends_with("@LVColor@FusionUI@@SAAEAVQColor@@XZ") || nm.contains("??") || nm.starts_with("?$") {
            continue;
        }
        let ord = *ords.add(i) as usize;
        let frva = *funcs.add(ord) as usize;
        if frva == 0 {
            continue;
        }
        let getter: unsafe extern "C" fn() -> *mut QColorRaw = std::mem::transmute(base.add(frva));
        let ptr = getter();
        if ptr.is_null() {
            continue;
        }
        let hex = qcolor_to_hex(api, ptr);
        if !hex.starts_with('#') {
            continue;
        }
        let low_nm = nm.to_lowercase();
        let is_text = low_nm.contains("text") || low_nm.contains("white");
        st.lv_slots.push(LvColorSlot {
            ptr: ptr as usize,
            orig_raw: *ptr,
            orig_hex: hex,
            is_text,
        });
    }
}

unsafe fn apply_lv_colors(api: &QtApi, st: &mut RuntimeState) {
    let mut themed_cnt = 0usize;
    st.lv_applied_rgb.clear();
    let no_theme = st.theme.bg.is_empty()
        && st.theme.surface.is_empty()
        && st.theme.card.is_empty()
        && st.theme.accent.is_empty()
        && st.cfg.accent_override.is_empty()
        && st.extra_colors.is_empty();

    if !no_theme {
        if !st.theme.bg.is_empty() {
            if let Some((r, g, b, _)) = parse_hex_rgb(&safe_opaque_hex(&st.theme.bg)) {
                st.theme_rgb_to_orig
                    .entry(format!("#{:02x}{:02x}{:02x}", r, g, b))
                    .or_insert_with(|| "#141416".into());
            }
        }
        if !st.theme.surface.is_empty() {
            if let Some((r, g, b, _)) = parse_hex_rgb(&safe_opaque_hex(&st.theme.surface)) {
                st.theme_rgb_to_orig
                    .entry(format!("#{:02x}{:02x}{:02x}", r, g, b))
                    .or_insert_with(|| "#242428".into());
            }
        }
        if !st.theme.card.is_empty() {
            if let Some((r, g, b, _)) = parse_hex_rgb(&safe_opaque_hex(&st.theme.card)) {
                st.theme_rgb_to_orig
                    .entry(format!("#{:02x}{:02x}{:02x}", r, g, b))
                    .or_insert_with(|| "#3a3a40".into());
            }
        }
        let acc = effective_accent(st).to_string();
        if let Some((r, g, b, _)) = parse_hex_rgb(&safe_opaque_hex(&acc)) {
            st.theme_rgb_to_orig
                .entry(format!("#{:02x}{:02x}{:02x}", r, g, b))
                .or_insert_with(|| "#00c1cd".into());
        }
    }

    for i in 0..st.lv_slots.len() {
        let ptr = st.lv_slots[i].ptr as *mut QColorRaw;
        if no_theme {
            *ptr = st.lv_slots[i].orig_raw;
            continue;
        }
        let orig_hex = st.lv_slots[i].orig_hex.clone();
        let is_txt = st.lv_slots[i].is_text;
        if let Some(mapped) = map_item_color(&orig_hex, is_txt, "", st) {
            let safe = safe_opaque_hex(&mapped);
            if let Some((r, g, b, _)) = parse_hex_rgb(&safe) {
                let rgb_k = format!("#{:02x}{:02x}{:02x}", r, g, b);
                st.lv_applied_rgb.insert(rgb_k.clone());
                if let Some((or, og, ob, _)) = parse_hex_rgb(&orig_hex) {
                    let orig_rgb = format!("#{:02x}{:02x}{:02x}", or, og, ob);
                    st.theme_rgb_to_orig.entry(rgb_k).or_insert(orig_rgb);
                }
            }
            *ptr = make_qcolor(api, &safe);
            themed_cnt += 1;
        } else {
            *ptr = st.lv_slots[i].orig_raw;
        }
    }
    st.lv_themed = themed_cnt;
}

fn effective_accent(st: &RuntimeState) -> &str {
    if !st.cfg.accent_override.is_empty() {
        st.cfg.accent_override.as_str()
    } else if !st.theme.accent.is_empty() {
        st.theme.accent.as_str()
    } else {
        "#00c1cd"
    }
}

fn parse_hex_rgb(hex: &str) -> Option<(u8, u8, u8, Option<String>)> {
    let s = hex.trim();
    if !s.starts_with('#') {
        return None;
    }
    let h = &s[1..];
    if h.len() == 6 {
        let r = u8::from_str_radix(&h[0..2], 16).ok()?;
        let g = u8::from_str_radix(&h[2..4], 16).ok()?;
        let b = u8::from_str_radix(&h[4..6], 16).ok()?;
        Some((r, g, b, None))
    } else if h.len() == 8 {
        let a = h[0..2].to_string();
        if a.eq_ignore_ascii_case("00") {
            return None;
        }
        let r = u8::from_str_radix(&h[2..4], 16).ok()?;
        let g = u8::from_str_radix(&h[4..6], 16).ok()?;
        let b = u8::from_str_radix(&h[6..8], 16).ok()?;
        let a_opt = if a.eq_ignore_ascii_case("ff") { None } else { Some(a) };
        Some((r, g, b, a_opt))
    } else {
        None
    }
}

fn with_alpha(target_hex: &str, alpha: &Option<String>) -> String {
    if let Some(a) = alpha {
        if let Some(rest) = target_hex.strip_prefix('#') {
            if rest.len() == 6 {
                return format!("#{}{}", a, rest);
            }
        }
    }
    target_hex.to_string()
}

fn blend_hex(a_hex: &str, b_hex: &str, t_num: u32, t_den: u32) -> Option<String> {
    let (ar, ag, ab, _) = parse_hex_rgb(a_hex)?;
    let (br, bg, bb, _) = parse_hex_rgb(b_hex)?;
    let inv = t_den.saturating_sub(t_num);
    let r = ((ar as u32 * inv + br as u32 * t_num) / t_den) as u8;
    let g = ((ag as u32 * inv + bg as u32 * t_num) / t_den) as u8;
    let b = ((ab as u32 * inv + bb as u32 * t_num) / t_den) as u8;
    Some(format!("#{:02x}{:02x}{:02x}", r, g, b))
}

fn map_item_color(orig: &str, is_text_prop: bool, cls: &str, st: &RuntimeState) -> Option<String> {
    let low = orig.to_lowercase();
    let (r, g, b, alpha) = parse_hex_rgb(&low)?;
    let rgb_key = format!("#{:02x}{:02x}{:02x}", r, g, b);
    if let Some(ov) = st.extra_colors.get(&low).or_else(|| st.extra_colors.get(&rgb_key)) {
        if !ov.is_empty() {
            return Some(with_alpha(&safe_opaque_hex(ov), &alpha));
        }
    }
    let eff_accent = if !st.cfg.accent_override.is_empty() {
        st.cfg.accent_override.as_str()
    } else {
        st.theme.accent.as_str()
    };

    let max_c = r.max(g).max(b);
    let min_c = r.min(g).min(b);

    if !eff_accent.is_empty() {
        let is_cyan = g >= 130 && b >= 140 && (g as i32 - r as i32) >= 45 && (b as i32 - r as i32) >= 55;
        let is_mint = r > 175 && g > 230 && b > 215 && (g as i32 - r as i32) >= 15;
        if is_cyan || is_mint {
            return Some(with_alpha(eff_accent, &alpha));
        }
        if max_c <= 34 && (max_c - min_c) <= 32 && !st.theme.bg.is_empty() {
            return Some(with_alpha(&safe_opaque_hex(&st.theme.bg), &alpha));
        }
        let is_dark_teal = r < 80 && max_c <= 135 && (g as i32 - r as i32) >= 10 && (b as i32 - r as i32) >= 12 && (g as i32 - b as i32).abs() <= 45;
        if is_dark_teal {
            let base_s = if !st.theme.surface.is_empty() { st.theme.surface.as_str() } else { "#121216" };
            let tinted = blend_hex(base_s, eff_accent, 25, 100).unwrap_or_else(|| eff_accent.to_string());
            return Some(with_alpha(&safe_opaque_hex(&tinted), &alpha));
        }
    }

    let is_text = is_text_prop || cls.contains("Text") || cls.contains("Label");
    if is_text {
        if st.cfg.recolor_text && !st.theme.text.is_empty() && r > 170 && g > 170 && b > 170 {
            return Some(with_alpha(&st.theme.text, &alpha));
        }
        return None;
    }

    let neutral = (max_c - min_c) <= 22;
    if !neutral {
        return None;
    }

    if max_c <= 28 && !st.theme.bg.is_empty() {
        return Some(with_alpha(&safe_opaque_hex(&st.theme.bg), &alpha));
    }
    if (29..=48).contains(&max_c) && !st.theme.surface.is_empty() {
        return Some(with_alpha(&safe_opaque_hex(&st.theme.surface), &alpha));
    }
    if (49..=90).contains(&max_c) && !st.theme.card.is_empty() {
        return Some(with_alpha(&safe_opaque_hex(&st.theme.card), &alpha));
    }
    None
}

fn is_p4f_pro_ui(icls: &str) -> bool {
    const PREFIXES: &[&str] = &[
        "VipIcon",
        "VipFeatureIcon",
        "PanelSettingsGroupVipFeatureIcon",
        "AdVipIconTag",
        "VipExportBanner",
        "VipFeatureBanner",
        "SubscribeCardView",
        "HomeUserSubscribeView",
        "HomeCCVipInfo",
        "MainTitleSubscribeView",
        "CCProButton",
        "VipButton",
    ];
    PREFIXES.iter().any(|p| icls.starts_with(p))
}

fn is_effect_class(cls: &str) -> bool {
    cls.contains("ShaderEffect")
        || cls.contains("ColorOverlay")
        || cls.contains("DropShadow")
        || cls.contains("FastGlow")
        || cls.contains("FastBlur")
        || cls.contains("GaussianBlur")
        || cls.contains("OpacityMask")
        || cls.contains("InnerShadow")
        || cls.contains("Blend")
        || cls.contains("EffectSource")
}

unsafe fn get_color_props_for_meta(
    api: &QtApi,
    mo: *mut c_void,
    cache: &mut HashMap<usize, Vec<(i32, bool)>>,
) -> Vec<(i32, bool)> {
    let key = mo as usize;
    if let Some(v) = cache.get(&key) {
        return v.clone();
    }
    let mut out = Vec::new();
    let cnt = (api.fn_prop_cnt)(mo);
    for idx in 0..cnt {
        let mut mp = QMetaPropertyRaw { data: [0u8; 64] };
        (api.fn_meta_prop)(mo, &mut mp, idx);
        if !(api.fn_mp_writable)(&mp) {
            continue;
        }
        let tp = (api.fn_mp_type)(&mp);
        if tp.is_null() {
            continue;
        }
        let tname = CStr::from_ptr(tp).to_bytes();
        if tname == b"QColor" {
            let np = (api.fn_mp_name)(&mp);
            let is_txt = if !np.is_null() {
                let s = CStr::from_ptr(np).to_string_lossy().to_lowercase();
                s.contains("text")
            } else {
                false
            };
            out.push((idx, is_txt));
        }
    }
    cache.insert(key, out.clone());
    out
}

unsafe fn find_qml_engine_in_tree(api: &QtApi, root: *mut c_void) -> (*mut c_void, *mut c_void) {
    let mut stack = vec![root];
    let mut seen = HashSet::new();
    let mut lim = 0usize;
    while let Some(obj) = stack.pop() {
        if obj.is_null() || lim > 300 || !seen.insert(obj as usize) {
            continue;
        }
        lim += 1;
        let eng = (api.fn_qml_engine)(obj);
        if !eng.is_null() {
            let ctx = (api.fn_qml_ctx)(obj);
            return (eng, ctx);
        }
        if (api.fn_inh)(obj, b"QQuickItem\0".as_ptr() as *const c_char) {
            let mut kl = QListRaw { d: null_mut(), ptr: null_mut(), size: 0 };
            (api.fn_kids)(obj, &mut kl);
            if !kl.ptr.is_null() && kl.size > 0 {
                for &k in std::slice::from_raw_parts(kl.ptr, kl.size as usize) {
                    if !k.is_null() {
                        stack.push(k);
                    }
                }
            }
            drop_qlist(api, &mut kl);
        }
    }
    (null_mut(), null_mut())
}

unsafe fn create_qml_item(api: &QtApi, base_dir: &Path, eng: *mut c_void, ctx: *mut c_void, qml_src: &str) -> *mut c_void {
    let mut comp = QQmlCompRaw { data: [0u8; 128] };
    (api.fn_comp_new)(&mut comp, eng, null_mut());
    let mut qba = QByteArrayRaw { d: null_mut(), ptr: null(), size: 0 };
    (api.fn_qba_new)(&mut qba, qml_src.as_ptr() as *const c_char, qml_src.len() as isize);
    let url_s = "qrc:/captify/NativeBar.qml";
    let mut qurl_str = QStringRaw { d: null_mut(), ptr: null(), size: 0 };
    (api.fn_qstr)(&mut qurl_str, url_s.as_ptr() as *const c_char, url_s.len() as isize);
    let mut qurl = QUrlRaw { d: null_mut() };
    (api.fn_qurl_new)(&mut qurl, &qurl_str, 0);
    (api.fn_comp_setdata)(&mut comp, &qba, &qurl);
    let item = if (api.fn_comp_isready)(&comp) {
        (api.fn_comp_create)(&mut comp, ctx)
    } else {
        let mut es = QStringRaw { d: null_mut(), ptr: null(), size: 0 };
        (api.fn_comp_err)(&comp, &mut es);
        let msg = qstr_take(api, &mut es);
        if !msg.is_empty() {
            cce_log(base_dir, &format!("QML component error: {}", msg.trim()));
        }
        null_mut()
    };
    (api.fn_qurl_drop)(&mut qurl);
    (api.fn_qstr_drop)(&mut qurl_str);
    (api.fn_qba_drop)(&mut qba);
    (api.fn_comp_drop)(&mut comp);
    item
}

unsafe fn find_named_item_in_tree(api: &QtApi, root: *mut c_void, target: &str) -> *mut c_void {
    let mut stack = vec![root];
    let mut seen = HashSet::new();
    let mut lim = 0usize;
    while let Some(obj) = stack.pop() {
        if obj.is_null() || lim > 40000 || !seen.insert(obj as usize) {
            continue;
        }
        lim += 1;
        let mut qs = QStringRaw { d: null_mut(), ptr: null(), size: 0 };
        (api.fn_onm)(obj, &mut qs);
        let nm = qstr_take(api, &mut qs);
        if nm == target {
            return obj;
        }
        if (api.fn_inh)(obj, b"QQuickItem\0".as_ptr() as *const c_char) {
            let mut kl = QListRaw { d: null_mut(), ptr: null_mut(), size: 0 };
            (api.fn_kids)(obj, &mut kl);
            if !kl.ptr.is_null() && kl.size > 0 {
                for &k in std::slice::from_raw_parts(kl.ptr, kl.size as usize) {
                    if !k.is_null() {
                        stack.push(k);
                    }
                }
            }
            drop_qlist(api, &mut kl);
        }
        let okids = (api.fn_obj_kids)(obj);
        if !okids.is_null() {
            let kl = &*okids;
            if !kl.ptr.is_null() && kl.size > 0 && kl.size < 1024 {
                for &k in std::slice::from_raw_parts(kl.ptr, kl.size as usize) {
                    if !k.is_null() {
                        stack.push(k);
                    }
                }
            }
        }
    }
    null_mut()
}

unsafe fn ensure_url_interceptor(api: &QtApi, st: &mut RuntimeState, win: *mut c_void, root: *mut c_void) -> usize {
    let mut eng = (api.fn_qml_engine)(win);
    if eng.is_null() {
        eng = find_qml_engine_in_tree(api, root).0;
    }
    if eng.is_null() {
        return 0;
    }
    let ek = eng as usize;
    if !st.hooked_engines.insert(ek) {
        return ek;
    }
    let _ = INTERCEPT_CTX.set(InterceptorCtx {
        base_dir: st.base_dir.clone(),
        fn_qurl_tostr: api.fn_qurl_tostr,
        fn_qurl_local: api.fn_qurl_local,
        fn_qurl_copy: api.fn_qurl_copy,
        fn_qstr: api.fn_qstr,
        fn_qstr_drop: api.fn_qstr_drop,
        logged: Mutex::new(HashSet::new()),
    });
    let ptr = &raw mut URL_INTERCEPTOR as *mut c_void;
    (api.fn_add_url_int)(eng, ptr);
    cce_log(&st.base_dir, &format!("Installed QQmlAbstractUrlInterceptor on engine {:#x}", ek));
    ek
}

unsafe fn try_inject_native_bar(
    api: &QtApi,
    base_dir: &Path,
    win: *mut c_void,
    root: *mut c_void,
    is_settings: bool,
    is_export: bool,
    is_editor: bool,
) -> Option<InjectedBar> {
    if is_settings {
        let pane = find_named_item_in_tree(api, root, "CaptifySettingsPane");
        if !pane.is_null() {
            return Some(InjectedBar {
                item_ptr: pane as usize,
                win_id: (api.fn_win_id)(win),
                root_ptr: root as usize,
                is_settings: true,
                is_export: false,
                is_editor: false,
                last_cap_clicks: 0,
                last_cce_clicks: 0,
                last_update_clicks: 0,
                last_action_seq: 0,
                last_export_seq: 0,
                last_browse_seq: 0,
                cfg_sync_seq: 0,
                last_proj_sig: String::new(),
                close_req_seq: 0,
                last_theme_rev: 0,
                last_data_rev: 0,
                open_req_seq: 0,
                cmd_seq: 0,
                last_bridge_seq: 0,
                last_ctx_sig: String::new(),
                last_tpl_req_seq: 0,
                last_tpl_rev: 0,
            });
        }
        return None;
    }
    if is_export {
        let hook = find_named_item_in_tree(api, root, "CaptifyExportHook");
        if !hook.is_null() {
            return Some(InjectedBar {
                item_ptr: hook as usize,
                win_id: (api.fn_win_id)(win),
                root_ptr: root as usize,
                is_settings: false,
                is_export: true,
                is_editor: false,
                last_cap_clicks: 0,
                last_cce_clicks: 0,
                last_update_clicks: 0,
                last_action_seq: 0,
                last_export_seq: 0,
                last_browse_seq: 0,
                cfg_sync_seq: 0,
                last_proj_sig: String::new(),
                close_req_seq: 0,
                last_theme_rev: 0,
                last_data_rev: 0,
                open_req_seq: 0,
                cmd_seq: 0,
                last_bridge_seq: 0,
                last_ctx_sig: String::new(),
                last_tpl_req_seq: 0,
                last_tpl_rev: 0,
            });
        }
        return None;
    }
    if is_editor {
        let hook = find_named_item_in_tree(api, root, "CaptifyTitleHook");
        if !hook.is_null() {
            return Some(InjectedBar {
                item_ptr: hook as usize,
                win_id: (api.fn_win_id)(win),
                root_ptr: root as usize,
                is_settings: false,
                is_export: false,
                is_editor: true,
                last_cap_clicks: 0,
                last_cce_clicks: 0,
                last_update_clicks: 0,
                last_action_seq: 0,
                last_export_seq: 0,
                last_browse_seq: 0,
                cfg_sync_seq: 0,
                last_proj_sig: String::new(),
                close_req_seq: 0,
                last_theme_rev: 0,
                last_data_rev: 0,
                open_req_seq: 0,
                cmd_seq: 0,
                last_bridge_seq: 0,
                last_ctx_sig: String::new(),
                last_tpl_req_seq: 0,
                last_tpl_rev: 0,
            });
        }
        if base_dir.join(r"overrides\SceneManager\main_window\MainWindowStyleTitleBar.qml").is_file() {
            return None;
        }
    }
    let (mut eng, mut ctx) = ((api.fn_qml_engine)(win), (api.fn_qml_ctx)(win));
    if eng.is_null() {
        let (e2, c2) = find_qml_engine_in_tree(api, root);
        eng = e2;
        ctx = c2;
    }
    if eng.is_null() {
        return None;
    }
    let item = if is_editor {
        let full = create_qml_item(api, base_dir, eng, ctx, NATIVE_BAR_QML_FULL);
        if !full.is_null() {
            full
        } else {
            create_qml_item(api, base_dir, eng, ctx, NATIVE_BAR_QML_HOME)
        }
    } else {
        create_qml_item(api, base_dir, eng, ctx, NATIVE_BAR_QML_HOME)
    };
    if item.is_null() {
        return None;
    }
    (api.fn_set_parent)(item, root);
    (api.fn_set_parent_item)(item, root);
    Some(InjectedBar {
        item_ptr: item as usize,
        win_id: (api.fn_win_id)(win),
        root_ptr: root as usize,
        is_settings: false,
        is_export: false,
        is_editor,
        last_cap_clicks: 0,
        last_cce_clicks: 0,
        last_update_clicks: 0,
        last_action_seq: 0,
        last_export_seq: 0,
        last_browse_seq: 0,
        cfg_sync_seq: 0,
        last_proj_sig: String::new(),
        close_req_seq: 0,
        last_theme_rev: 0,
        last_data_rev: 0,
        open_req_seq: 0,
        cmd_seq: 0,
        last_bridge_seq: 0,
        last_ctx_sig: String::new(),
        last_tpl_req_seq: 0,
        last_tpl_rev: 0,
    })
}

fn get_capcut_draft_dirs() -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    let mut add_d = |p: PathBuf| {
        if p.is_dir() {
            let k = p.to_string_lossy().to_lowercase();
            if seen.insert(k) {
                out.push(p);
            }
        }
    };
    if let Some(la) = env::var_os("LOCALAPPDATA") {
        let cfg = PathBuf::from(&la).join(r"CapCut\User Data\Config\globalSetting");
        if let Ok(txt) = fs::read_to_string(&cfg) {
            for ln in txt.lines() {
                if let Some(rest) = ln.trim().strip_prefix("currentCustomDraftPath=") {
                    let clean = rest.trim().replace("\\\\", "\\");
                    if !clean.is_empty() {
                        add_d(PathBuf::from(clean));
                    }
                }
            }
        }
        add_d(PathBuf::from(&la).join(r"CapCut\User Data\Projects\com.lveditor.draft"));
    }
    add_d(PathBuf::from(r"E:\Capcut\Projects\CapCut Drafts"));
    out
}

fn detect_active_project_dir(preferred_title: &str) -> Option<(String, PathBuf)> {
    let mut best: Option<(u64, String, PathBuf)> = None;
    let pref_low = preferred_title.trim().to_lowercase();
    for root in get_capcut_draft_dirs() {
        if let Ok(rd) = fs::read_dir(&root) {
            for ent in rd.flatten() {
                let nm = ent.file_name().to_string_lossy().into_owned();
                if nm.starts_with('.') {
                    continue;
                }
                let p = ent.path();
                if !p.is_dir() {
                    continue;
                }
                if !pref_low.is_empty() && pref_low != "capcut" && nm.to_lowercase() == pref_low {
                    return Some((nm, p));
                }
                let dc = p.join("draft_content.json");
                let dm = p.join("draft_meta_info.json");
                let mt = [dc, dm]
                    .iter()
                    .filter_map(|f| fs::metadata(f).ok()?.modified().ok()?.duration_since(UNIX_EPOCH).ok())
                    .map(|d| d.as_secs())
                    .max()
                    .unwrap_or(0);
                if mt > 0 && best.as_ref().map(|b| mt > b.0).unwrap_or(true) {
                    best = Some((mt, nm, p));
                }
            }
        }
    }
    best.map(|(_, nm, p)| (nm, p))
}

fn read_project_preview_info(preferred_title: &str) -> (String, u64) {
    if let Some((_nm, proj_dir)) = detect_active_project_dir(preferred_title) {
        let cov = proj_dir.join("draft_cover.jpg");
        let cover_url = if cov.is_file() {
            format!("file:///{}", cov.to_string_lossy().replace('\\', "/"))
        } else {
            String::new()
        };
        let dur_sec = fs::read_to_string(proj_dir.join("draft_meta_info.json"))
            .ok()
            .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
            .and_then(|v| v.get("tm_duration").and_then(|d| d.as_u64()))
            .map(|us| (us + 500_000) / 1_000_000)
            .unwrap_or(0);
        return (cover_url, dur_sec);
    }
    (String::new(), 0)
}

fn find_newest_compound_project() -> Option<(String, PathBuf)> {
    let mut best: Option<(u64, String, PathBuf)> = None;
    for root in get_capcut_draft_dirs() {
        if let Ok(rd) = fs::read_dir(&root) {
            for ent in rd.flatten() {
                let nm = ent.file_name().to_string_lossy().into_owned();
                if nm.starts_with('.') {
                    continue;
                }
                let p = ent.path();
                for sub in ["combination", "videoAlg"] {
                    if let Ok(srd) = fs::read_dir(p.join("Resources").join(sub)) {
                        for sent in srd.flatten() {
                            let fp = sent.path();
                            let fnm = sent.file_name().to_string_lossy().to_lowercase();
                            if fp.is_file() && fnm.ends_with(".mp4") && !fnm.ends_with(".alpha.mp4") {
                                if let Ok(md) = fp.metadata() {
                                    let mt = md.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0);
                                    if md.len() > 1000 && best.as_ref().map(|b| mt > b.0).unwrap_or(true) {
                                        best = Some((mt, nm.clone(), p.clone()));
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    best.map(|(_, nm, p)| (nm, p))
}

fn snapshot_combination_mp4s(proj_dir: &Path) -> HashMap<PathBuf, (u64, u64)> {
    let mut map = HashMap::new();
    let cdir = proj_dir.join("Resources").join("combination");
    if let Ok(rd) = fs::read_dir(&cdir) {
        for ent in rd.flatten() {
            let fp = ent.path();
            if !fp.is_file() {
                continue;
            }
            let fnm = ent.file_name().to_string_lossy().to_lowercase();
            if fnm.ends_with(".mp4") && !fnm.ends_with(".alpha.mp4") {
                if let Ok(md) = fp.metadata() {
                    let mt = md.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map(|d| d.as_millis() as u64).unwrap_or(0);
                    map.insert(fp, (md.len(), mt));
                }
            }
        }
    }
    map
}

fn has_valid_mp4_or_bdve(fp: &Path) -> bool {
    let mut f = match File::open(fp) {
        Ok(v) => v,
        Err(_) => return false,
    };
    let sz = match f.metadata() {
        Ok(m) => m.len(),
        Err(_) => return false,
    };
    if sz < 2048 {
        return false;
    }
    let mut hd = [0u8; 16];
    if f.read_exact(&mut hd).is_err() {
        return false;
    }
    if &hd[4..8] == b"ftyp" {
        return true;
    }
    let mut ftr = [0u8; 68];
    if f.seek(SeekFrom::Start(sz - 68)).is_ok() && f.read_exact(&mut ftr).is_ok() {
        return ftr.windows(4).any(|w| w == b"bdve")
            && ftr.windows(4).any(|w| w == b"crpt")
            && ftr.ends_with(b"size\x00\x00\x00\x44");
    }
    false
}

unsafe fn send_combo_keys(ctrl: bool, alt: bool, shift: bool, vk: u8) {
    if ctrl { keybd_event(0x11, 0, 0, 0); }
    if alt { keybd_event(0x12, 0, 0, 0); }
    if shift { keybd_event(0x10, 0, 0, 0); }
    keybd_event(vk, 0, 0, 0);
    keybd_event(vk, 0, 2, 0);
    if shift { keybd_event(0x10, 0, 2, 0); }
    if alt { keybd_event(0x12, 0, 2, 0); }
    if ctrl { keybd_event(0x11, 0, 2, 0); }
}

unsafe fn invoke_qml_cmd(api: &QtApi, bar: &mut InjectedBar, cmd_name: &str) -> String {
    let obj = bar.item_ptr as *mut c_void;
    set_prop_str(api, obj, b"pendingCmdName\0", cmd_name);
    bar.cmd_seq += 1;
    set_prop_int(api, obj, b"pendingCmdSeq\0", bar.cmd_seq);
    get_prop_str(api, obj, b"lastCmdResult\0")
}

#[repr(C)]
#[derive(Copy, Clone)]
struct ComGuid {
    d1: u32,
    d2: u16,
    d3: u16,
    d4: [u8; 8],
}

const CLSID_FILE_OPEN_DIALOG: ComGuid = ComGuid {
    d1: 0xDC1C5A9C,
    d2: 0xE88A,
    d3: 0x4DDE,
    d4: [0xA5, 0xA1, 0x60, 0xF8, 0x2A, 0x20, 0xAE, 0xF7],
};
const IID_IFILE_OPEN_DIALOG: ComGuid = ComGuid {
    d1: 0xD57C7288,
    d2: 0xD4AD,
    d3: 0x4768,
    d4: [0xBE, 0x02, 0x9D, 0x96, 0x95, 0x32, 0xD9, 0x60],
};
const IID_ISHELL_ITEM: ComGuid = ComGuid {
    d1: 0x43826D1E,
    d2: 0xE718,
    d3: 0x42EE,
    d4: [0xBC, 0x55, 0xA1, 0xE2, 0x61, 0xC3, 0x7B, 0xFE],
};

#[link(name = "ole32")]
extern "system" {
    fn CoInitializeEx(pv_reserved: *mut c_void, dw_coinit: u32) -> i32;
    fn CoUninitialize();
    fn CoCreateInstance(
        rclsid: *const ComGuid,
        punk_outer: *mut c_void,
        cls_ctx: u32,
        riid: *const ComGuid,
        ppv: *mut *mut c_void,
    ) -> i32;
    fn CoTaskMemFree(pv: *mut c_void);
}

#[link(name = "shell32")]
extern "system" {
    fn SHCreateItemFromParsingName(
        psz_path: *const u16,
        pbc: *mut c_void,
        riid: *const ComGuid,
        ppv: *mut *mut c_void,
    ) -> i32;
}

static BROWSE_OPEN: AtomicBool = AtomicBool::new(false);

unsafe fn com_release_ptr(p: *mut c_void) {
    if !p.is_null() {
        let vt = *(p as *const *const usize);
        let rel: extern "system" fn(*mut c_void) -> u32 = std::mem::transmute(*vt.add(2));
        rel(p);
    }
}

fn spawn_folder_browser(cur: String, slot: Arc<Mutex<Option<(String, Option<String>)>>>, owner_hwnd: isize) {
    if BROWSE_OPEN.swap(true, Ordering::SeqCst) {
        return;
    }
    thread::spawn(move || {
        let picked = unsafe {
            let hr_init = CoInitializeEx(null_mut(), 2);
            let mut result_path: Option<String> = None;
            let mut dlg: *mut c_void = null_mut();
            if CoCreateInstance(
                &CLSID_FILE_OPEN_DIALOG,
                null_mut(),
                1,
                &IID_IFILE_OPEN_DIALOG,
                &mut dlg,
            ) >= 0
                && !dlg.is_null()
            {
                let vt = *(dlg as *const *const usize);
                let show_fn: extern "system" fn(*mut c_void, isize) -> i32 = std::mem::transmute(*vt.add(3));
                let set_opts: extern "system" fn(*mut c_void, u32) -> i32 = std::mem::transmute(*vt.add(9));
                let get_opts: extern "system" fn(*mut c_void, *mut u32) -> i32 = std::mem::transmute(*vt.add(10));
                let set_folder: extern "system" fn(*mut c_void, *mut c_void) -> i32 = std::mem::transmute(*vt.add(12));
                let set_title: extern "system" fn(*mut c_void, *const u16) -> i32 = std::mem::transmute(*vt.add(17));
                let get_result: extern "system" fn(*mut c_void, *mut *mut c_void) -> i32 = std::mem::transmute(*vt.add(20));

                let mut opts: u32 = 0;
                get_opts(dlg, &mut opts);
                set_opts(dlg, opts | 0x20 | 0x40 | 0x800);

                let title_w: Vec<u16> = "Choose Export Folder\0".encode_utf16().collect();
                set_title(dlg, title_w.as_ptr());

                if !cur.trim().is_empty() && Path::new(cur.trim()).is_dir() {
                    let mut p_w: Vec<u16> = cur.trim().encode_utf16().collect();
                    p_w.push(0);
                    let mut folder_item: *mut c_void = null_mut();
                    if SHCreateItemFromParsingName(p_w.as_ptr(), null_mut(), &IID_ISHELL_ITEM, &mut folder_item) >= 0
                        && !folder_item.is_null()
                    {
                        set_folder(dlg, folder_item);
                        com_release_ptr(folder_item);
                    }
                }

                if show_fn(dlg, owner_hwnd) >= 0 {
                    let mut item: *mut c_void = null_mut();
                    if get_result(dlg, &mut item) >= 0 && !item.is_null() {
                        let ivt = *(item as *const *const usize);
                        let get_name: extern "system" fn(*mut c_void, u32, *mut *mut u16) -> i32 =
                            std::mem::transmute(*ivt.add(5));
                        let mut psz: *mut u16 = null_mut();
                        if get_name(item, 0x80058000, &mut psz) >= 0 && !psz.is_null() {
                            let mut len = 0usize;
                            while *psz.add(len) != 0 {
                                len += 1;
                            }
                            let s = String::from_utf16_lossy(std::slice::from_raw_parts(psz, len));
                            if !s.trim().is_empty() {
                                result_path = Some(s.trim().to_string());
                            }
                            CoTaskMemFree(psz as *mut c_void);
                        }
                        com_release_ptr(item);
                    }
                }
                com_release_ptr(dlg);
            }
            if hr_init >= 0 {
                CoUninitialize();
            }
            result_path
        };
        BROWSE_OPEN.store(false, Ordering::SeqCst);
        if let Ok(mut g) = slot.lock() {
            if let Some(d) = picked {
                *g = Some((format!("Export folder: {}", d), Some(d)));
            } else {
                *g = Some(("Folder selection cancelled".into(), None));
            }
        }
    });
}

fn build_plugin_ctx_json(st: &RuntimeState, preferred_title: &str) -> String {
    let drafts = get_capcut_draft_dirs()
        .into_iter()
        .next()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default();
    let (proj_name, proj_dir) = detect_active_project_dir(preferred_title)
        .map(|(n, p)| (n, p.to_string_lossy().into_owned()))
        .unwrap_or_default();
    let (_, dur_sec) = if proj_name.is_empty() {
        (String::new(), 0)
    } else {
        read_project_preview_info(&proj_name)
    };
    let v = serde_json::json!({
        "paths": {
            "base": st.base_dir.to_string_lossy().into_owned(),
            "drafts": drafts,
            "exports": st.cfg.decrypt_out_dir,
            "backups": st.base_dir.join("backups").to_string_lossy().into_owned(),
            "themes": st.base_dir.join("themes").to_string_lossy().into_owned(),
            "plugins": st.base_dir.join("plugins").to_string_lossy().into_owned(),
            "decryptExe": resolve_decrypt_exe(&st.base_dir).to_string_lossy().into_owned()
        },
        "project": {
            "name": proj_name,
            "dir": proj_dir,
            "durationSec": dur_sec
        }
    });
    serde_json::to_string(&v).unwrap_or_else(|_| "{}".into())
}

fn exec_js_bridge_ops(st: &mut RuntimeState, json_s: &str) {
    let Ok(val) = serde_json::from_str::<serde_json::Value>(json_s) else {
        return;
    };
    let Some(arr) = val.as_array() else {
        return;
    };
    for item in arr {
        let Some(op) = item.get("op").and_then(|v| v.as_str()) else {
            continue;
        };
        match op {
            "reset_js_effects" => {
                st.js_extra_colors.clear();
                st.js_hide_classes.clear();
                st.js_cce_enabled = Some(false);
                st.js_p4f_visuals = Some(false);
                st.js_caption_tpl_enabled = Some(false);
                st.js_effects_dirty = true;
            }
            "log" => {
                if let Some(msg) = item.get("msg").and_then(|v| v.as_str()) {
                    cce_log(&st.base_dir, &format!("JS: {}", msg));
                    st.settings_status = msg.to_string();
                    st.data_rev = st.data_rev.wrapping_add(1);
                }
            }
            "hide_class" => {
                if let Some(cls) = item.get("cls").and_then(|v| v.as_str()) {
                    if !cls.is_empty() && !st.js_hide_classes.iter().any(|x| x.eq_ignore_ascii_case(cls)) {
                        st.js_hide_classes.push(cls.to_string());
                        st.js_effects_dirty = true;
                    }
                }
            }
            "map_color" => {
                if let (Some(from), Some(to)) = (
                    item.get("from").and_then(|v| v.as_str()),
                    item.get("to").and_then(|v| v.as_str()),
                ) {
                    if from.starts_with('#') && to.starts_with('#') {
                        st.js_extra_colors.insert(from.to_lowercase(), to.to_string());
                        st.js_effects_dirty = true;
                    }
                }
            }
            "map_colors" => {
                if let Some(map) = item.get("map").and_then(|v| v.as_object()) {
                    let mut any = false;
                    for (k, v) in map {
                        if let Some(to) = v.as_str() {
                            if k.starts_with('#') && to.starts_with('#') {
                                st.js_extra_colors.insert(k.to_lowercase(), to.to_string());
                                any = true;
                            }
                        }
                    }
                    if any {
                        st.js_effects_dirty = true;
                    }
                }
            }
            "set_cce_enabled" => {
                if let Some(en) = item.get("enabled").and_then(|v| v.as_bool()) {
                    st.js_cce_enabled = Some(en);
                    st.data_rev = st.data_rev.wrapping_add(1);
                    cce_log(&st.base_dir, &format!("JS: set_cce_enabled={}", en));
                }
            }
            "set_p4f_visuals" => {
                if let Some(en) = item.get("enabled").and_then(|v| v.as_bool()) {
                    st.js_p4f_visuals = Some(en);
                    st.theme_rev = st.theme_rev.wrapping_add(1);
                    st.data_rev = st.data_rev.wrapping_add(1);
                    cce_log(&st.base_dir, &format!("JS: set_p4f_visuals={}", en));
                }
            }
            "set_caption_tpl_enabled" => {
                if let Some(en) = item.get("enabled").and_then(|v| v.as_bool()) {
                    st.js_caption_tpl_enabled = Some(en);
                    st.data_rev = st.data_rev.wrapping_add(1);
                    cce_log(&st.base_dir, &format!("JS: set_caption_tpl_enabled={}", en));
                }
            }
            "open_folder" => {
                if let Some(p) = item.get("path").and_then(|v| v.as_str()) {
                    if !p.trim().is_empty() {
                        let _ = fs::create_dir_all(p);
                        let _ = Command::new("explorer.exe").arg(p).spawn();
                    }
                }
            }
            "mkdir" => {
                if let Some(p) = item.get("path").and_then(|v| v.as_str()) {
                    if !p.trim().is_empty() {
                        let _ = fs::create_dir_all(p);
                    }
                }
            }
            "exec" => {
                if let Some(prog) = item.get("prog").and_then(|v| v.as_str()) {
                    if !prog.trim().is_empty() {
                        let mut cmd = Command::new(prog);
                        if let Some(args) = item.get("args").and_then(|v| v.as_array()) {
                            for a in args {
                                if let Some(s) = a.as_str() {
                                    cmd.arg(s);
                                }
                            }
                        }
                        let _ = cmd.creation_flags(0x08000000).spawn();
                    }
                }
            }
            "trigger_cce" => {
                let _ = fs::write(st.base_dir.join("runtime").join("cce_trigger.txt"), "1");
            }
            _ => {}
        }
    }
}

fn handle_caption_tpl_req(st: &mut RuntimeState, proj_title: &str, req_s: &str) {
    let Ok(val) = serde_json::from_str::<serde_json::Value>(req_s) else {
        cce_log(&st.base_dir, &format!("Caption template bad req json: {}", req_s));
        return;
    };
    let op = val.get("op").and_then(|v| v.as_str()).unwrap_or("");
    let base = st.base_dir.clone();
    match op {
        "list" => {
            st.last_tpl_dir_sig = caption_tpl::templates_dir_sig(&base);
            st.tpl_list_json = caption_tpl::list_templates_json(&base);
            st.tpl_rev = st.tpl_rev.wrapping_add(1);
        }
        "save" => {
            let name = val.get("name").and_then(|v| v.as_str()).unwrap_or("").trim();
            let include_anim = val.get("include_anim").and_then(|v| v.as_bool()).unwrap_or(false);
            if let Some((pn, pd)) = detect_active_project_dir(proj_title) {
                match caption_tpl::save_template_from_project(&base, name, &pn, &pd, include_anim) {
                    Ok((_id, dname)) => {
                        st.last_tpl_dir_sig = caption_tpl::templates_dir_sig(&base);
                        st.tpl_list_json = caption_tpl::list_templates_json(&base);
                        st.tpl_status = format!("Saved \"{}\"", dname);
                        cce_log(&base, &format!("Caption template saved: {} (from {}, anim={})", dname, pn, include_anim));
                    }
                    Err(e) => {
                        st.tpl_status = e.clone();
                        cce_log(&base, &format!("Caption template save err ({}): {}", pn, e));
                    }
                }
            } else {
                st.tpl_status = "No active project found".into();
                cce_log(&base, &format!("Caption template save err: no active project for title={}", proj_title));
            }
            st.tpl_rev = st.tpl_rev.wrapping_add(1);
        }
        "delete" => {
            let id = val.get("id").and_then(|v| v.as_str()).unwrap_or("");
            if let Err(e) = caption_tpl::delete_template(&base, id) {
                st.tpl_status = e;
            } else {
                st.last_tpl_dir_sig = caption_tpl::templates_dir_sig(&base);
                st.tpl_list_json = caption_tpl::list_templates_json(&base);
                st.tpl_status = "Deleted template".into();
            }
            st.tpl_rev = st.tpl_rev.wrapping_add(1);
        }
        "apply" => {
            let id = val.get("id").and_then(|v| v.as_str()).unwrap_or("");
            let restart = val.get("restart").and_then(|v| v.as_bool()).unwrap_or(false);
            let include_anim = val.get("include_anim").and_then(|v| v.as_bool()).unwrap_or(false);
            if let Some((pn, pd)) = detect_active_project_dir(proj_title) {
                let dc_path = pd.join("draft_content.json");
                let pending_path = pd.join("draft_content.json.captify_pending");
                let dst_opt = if restart { Some(pending_path.as_path()) } else { None };
                match caption_tpl::apply_template_to_file(&base, id, &pd, dst_opt, include_anim) {
                    Ok(cnt) => {
                        if restart {
                            let exe = base.join("Captify.exe");
                            let p_str = pending_path.to_string_lossy().into_owned();
                            let d_str = dc_path.to_string_lossy().into_owned();
                            let mut spawned = Command::new(&exe)
                                .args(["--apply-draft-and-restart", &p_str, &d_str])
                                .creation_flags(0x0000_0008 | 0x0000_0200 | 0x0100_0000 | 0x0800_0000)
                                .spawn();
                            if spawned.is_err() {
                                spawned = Command::new(&exe)
                                    .args(["--apply-draft-and-restart", &p_str, &d_str])
                                    .creation_flags(0x0000_0008 | 0x0000_0200 | 0x0800_0000)
                                    .spawn();
                            }
                            match spawned {
                                Ok(ch) => {
                                    st.tpl_status = format!("Applying to {} caption(s), restarting CapCut...", cnt);
                                    cce_log(&base, &format!("Caption template {} apply+restart pid={} ({} captions in {})", id, ch.id(), cnt, pn));
                                }
                                Err(e) => {
                                    st.tpl_status = format!("Restart failed: {}", e);
                                    cce_log(&base, &format!("Caption template {} restart spawn err: {}", id, e));
                                }
                            }
                        } else {
                            st.tpl_status = format!("Applied to {} caption(s) (reopen project)", cnt);
                            cce_log(&base, &format!("Caption template {} applied ({} captions in {})", id, cnt, pn));
                        }
                    }
                    Err(e) => {
                        st.tpl_status = e.clone();
                        cce_log(&base, &format!("Caption template apply err: {}", e));
                    }
                }
            } else {
                st.tpl_status = "No active project found".into();
            }
            st.tpl_rev = st.tpl_rev.wrapping_add(1);
        }
        "unlock_local_captions" => {
            let restart = val.get("restart").and_then(|v| v.as_bool()).unwrap_or(true);
            if let Some((pn, pd)) = detect_active_project_dir(proj_title) {
                let dc_path = pd.join("draft_content.json");
                let pending_path = pd.join("draft_content.json.captify_pending");
                let dst_opt = if restart { Some(pending_path.as_path()) } else { None };
                match caption_tpl::unlock_local_captions_in_file(&pd, dst_opt) {
                    Ok(cnt) => {
                        if restart {
                            let exe = base.join("Captify.exe");
                            let p_str = pending_path.to_string_lossy().into_owned();
                            let d_str = dc_path.to_string_lossy().into_owned();
                            let mut spawned = Command::new(&exe)
                                .args(["--apply-draft-and-restart", &p_str, &d_str])
                                .creation_flags(0x0000_0008 | 0x0000_0200 | 0x0100_0000 | 0x0800_0000)
                                .spawn();
                            if spawned.is_err() {
                                spawned = Command::new(&exe)
                                    .args(["--apply-draft-and-restart", &p_str, &d_str])
                                    .creation_flags(0x0000_0008 | 0x0000_0200 | 0x0800_0000)
                                    .spawn();
                            }
                            match spawned {
                                Ok(ch) => {
                                    st.tpl_status = format!("Unlocked {} local caption(s), restarting...", cnt);
                                    cce_log(&base, &format!("Unlock local captions pid={} ({} captions in {})", ch.id(), cnt, pn));
                                }
                                Err(e) => {
                                    st.tpl_status = format!("Restart failed: {}", e);
                                    cce_log(&base, &format!("Unlock local captions restart spawn err: {}", e));
                                }
                            }
                        } else {
                            st.tpl_status = format!("Unlocked {} local caption(s) (reopen project)", cnt);
                            cce_log(&base, &format!("Unlock local captions ({} captions in {})", cnt, pn));
                        }
                    }
                    Err(e) => {
                        st.tpl_status = e.clone();
                        cce_log(&base, &format!("Unlock local captions err ({}): {}", pn, e));
                    }
                }
            } else {
                st.tpl_status = "No active project found".into();
            }
            st.tpl_rev = st.tpl_rev.wrapping_add(1);
        }
        "open_folder" => {
            let d = caption_tpl::templates_dir(&base);
            let _ = fs::create_dir_all(&d);
            let _ = Command::new("explorer.exe").arg(&d).spawn();
        }
        _ => {}
    }
}

fn handle_settings_action(st: &mut RuntimeState, action: &str) {
    let base = st.base_dir.clone();
    if let Some(tid) = action.strip_prefix("apply_theme:") {
        st.cfg.active_theme = tid.to_string();
        save_cfg(&base, &st.cfg);
        st.cfg_sig = 0;
        st.settings_status = format!("Applied theme: {}", tid);
    } else if let Some(pid) = action.strip_prefix("toggle_plugin:") {
        let def_on = pid == "p4f";
        let cur = st.cfg.enabled_plugins.get(pid).copied().unwrap_or(def_on);
        let next_on = !cur;
        st.cfg.enabled_plugins.insert(pid.to_string(), next_on);
        if pid == "p4f" {
            st.js_cce_enabled = Some(next_on);
            st.js_p4f_visuals = Some(next_on);
            st.theme_rev = st.theme_rev.wrapping_add(1);
        } else if pid == "caption_templates" {
            st.js_caption_tpl_enabled = Some(next_on);
        }
        save_cfg(&base, &st.cfg);
        st.cfg_sig = compute_dir_sig(&base);
        rebuild_plugin_bundle(st);
        st.settings_status = format!("{} {}", pid, if next_on { "enabled" } else { "disabled" });
    } else if let Some(pid) = action.strip_prefix("run_plugin:") {
        if let Some(mf) = load_all_plugins(&base).into_iter().find(|p| p.id == pid) {
            if mf.has_js_run && !mf.js_code.is_empty() {
                st.pending_js_run = Some((mf.id.clone(), mf.js_code.clone()));
                st.settings_status = format!("Running {}.js...", mf.id);
            } else if !mf.command.is_empty() && mf.command != "js:run" {
                let _ = Command::new(&mf.command).spawn();
                st.settings_status = format!("Launched {}", mf.name);
            } else {
                st.settings_status = format!("{}.js has no onRun()", mf.id);
            }
        } else {
            st.settings_status = format!("Plugin not found: {}", pid);
        }
    } else if let Some(kind) = action.strip_prefix("open_folder:") {
        let target = match kind {
            "themes" => Some(base.join("themes")),
            "plugins" => Some(base.join("plugins")),
            "exports" => Some(PathBuf::from(&st.cfg.decrypt_out_dir)),
            "drafts" => get_capcut_draft_dirs().into_iter().next(),
            "shortcuts" => env::var_os("LOCALAPPDATA").map(|la| PathBuf::from(la).join(r"CapCut\User Data\Config\Shortcut")),
            _ => Some(base.clone()),
        };
        if let Some(t) = target {
            let _ = fs::create_dir_all(&t);
            let _ = Command::new("explorer.exe").arg(&t).spawn();
            st.settings_status = format!("Opened {}", t.display());
        }
    } else if action == "reload_all" {
        st.cfg_sig = 0;
        st.settings_status = "Reloaded themes & plugins".into();
    } else if action == "update_captify" {
        let exe = base.join("Captify.exe");
        if exe.is_file() {
            let _ = Command::new(&exe).arg("--update-gui").spawn();
            st.settings_status = "Opening Captify updater...".into();
        } else {
            st.settings_status = "Captify.exe not found".into();
        }
    } else if action == "browse_export_dir" {
        let cur = st.cfg.decrypt_out_dir.clone();
        let slot = st.bg_result.clone();
        st.settings_status = "Choose export folder...".into();
        spawn_folder_browser(cur, slot, 0);
    } else if action == "cce_auto_export" {
        let _ = fs::write(base.join("runtime").join("cce_trigger.txt"), "1");
        st.settings_status = "Triggered P4F inside Editor".into();
    } else if action == "decrypt_existing" {
        if let Some((p_name, p_dir)) = find_newest_compound_project() {
            let fps_num = st.cfg.decrypt_default_fps.parse::<u32>().unwrap_or(60);
            let res_s = st.cfg.decrypt_default_res.clone();
            let br_s = st.cfg.decrypt_default_bitrate.clone();
            let out_d = PathBuf::from(&st.cfg.decrypt_out_dir);
            let fmt_s = st.cfg.decrypt_default_format.clone();
            let codec_s = st.cfg.decrypt_default_codec.clone();
            let cs_s = if st.cfg.decrypt_default_colorspace.is_empty() { "rec709".into() } else { st.cfg.decrypt_default_colorspace.clone() };
            let open_exp = st.cfg.decrypt_open_explorer;
            let slot = st.bg_result.clone();
            st.settings_status = format!("Decrypting {}...", p_name);
            thread::spawn(move || {
                let res = cce::run_export(cce::CceExportArgs {
                    project_dir: p_dir,
                    project_name: p_name.clone(),
                    clip_path: None,
                    out_dir: out_d.clone(),
                    fps: fps_num,
                    res: res_s,
                    bitrate: br_s,
                    custom_title: String::new(),
                    format: fmt_s,
                    codec: codec_s,
                    colorspace: cs_s,
                    export_video: true,
                    export_audio: false,
                    audio_format: String::new(),
                    export_gif: false,
                    gif_res: String::new(),
                    open_explorer: open_exp,
                });
                let msg = match res {
                    Ok(_) => format!("Exported {} to {}", p_name, out_d.display()),
                    Err(e) => format!("Export error: {}", e),
                };
                if let Ok(mut g) = slot.lock() {
                    *g = Some((msg, None));
                }
            });
        } else {
            st.settings_status = "No pre-processed compound clips found".into();
        }
    } else if action == "clear_cache" {
        if let Some(la) = env::var_os("LOCALAPPDATA") {
            let cd = PathBuf::from(la).join(r"CapCut\User Data\Cache");
            if let Ok(rd) = fs::read_dir(&cd) {
                for ent in rd.flatten() {
                    let p = ent.path();
                    if p.is_dir() {
                        let _ = fs::remove_dir_all(&p);
                    } else {
                        let _ = fs::remove_file(&p);
                    }
                }
            }
            st.settings_status = "Cleared CapCut cache".into();
            st.cache_mb = 0;
            st.cache_scan_started = false;
            st.data_rev = st.data_rev.wrapping_add(1);
        }
    } else if let Some(rest) = action.strip_prefix("set_cfg:") {
        if let Some((k, v)) = rest.split_once(':') {
            match k {
                "fps" => st.cfg.decrypt_default_fps = v.to_string(),
                "bitrate" => st.cfg.decrypt_default_bitrate = v.to_string(),
                "res" => st.cfg.decrypt_default_res = v.to_string(),
                "auto_uncompound" => st.cfg.cce_auto_uncompound = !st.cfg.cce_auto_uncompound,
                "open_explorer" => st.cfg.decrypt_open_explorer = !st.cfg.decrypt_open_explorer,
                "profile" => st.cfg.shortcut_profile = v.to_string(),
                "accent" => st.cfg.accent_override = v.to_string(),
                "opacity" => st.cfg.window_opacity = v.parse().unwrap_or(100),
                "show_header" => st.cfg.show_titlebar_button = !st.cfg.show_titlebar_button,
                "recolor_text" => st.cfg.recolor_text = !st.cfg.recolor_text,
                "hide_update" => {
                    let nv = !st.cfg.hide_update_popup;
                    st.cfg.hide_update_popup = nv;
                    st.cfg.enabled_plugins.insert("hide_update_popup".into(), nv);
                }
                "hide_splash" => st.cfg.hide_splash = !st.cfg.hide_splash,
                "label" => {
                    st.cfg.button_label = match st.cfg.button_label.as_str() {
                        "Captify" => "Mods".into(),
                        "Mods" => "CCE".into(),
                        _ => "Captify".into(),
                    };
                }
                _ => {}
            }
            let visual_change = matches!(k, "accent" | "recolor_text" | "opacity");
            save_cfg(&base, &st.cfg);
            if visual_change {
                st.cfg_sig = 0;
            } else {
                st.cfg_sig = compute_dir_sig(&base);
            }
            st.settings_status = format!("Updated {}", k);
        }
    }
    st.data_rev = st.data_rev.wrapping_add(1);
}

unsafe fn step_cce_machine(api: &QtApi, st: &mut RuntimeState) {
    let base = st.base_dir.clone();
    let phase = st.cce.phase.clone();
    if phase == CcePhase::Idle {
        return;
    }

    match phase {
        CcePhase::WaitFocus => {
            if st.cce.step_at.elapsed().as_millis() < 450 {
                return;
            }
            if st.cce.target_hwnd != 0 {
                ShowWindow(st.cce.target_hwnd as isize, 5);
                SetForegroundWindow(st.cce.target_hwnd as isize);
            }
            let win_k = st.cce.target_bar_win;
            let res = if let Some(bar) = st.injected_bars.get_mut(&win_k) {
                invoke_qml_cmd(api, bar, "selectall")
            } else {
                String::new()
            };
            if !res.starts_with("ok:") {
                send_combo_keys(true, false, false, b'A');
            }
            st.cce.phase = CcePhase::Compound;
            st.cce.step_at = Instant::now();
            st.cce.label = "Compounding...".into();
        }
        CcePhase::Compound => {
            if st.cce.step_at.elapsed().as_millis() < 350 {
                return;
            }
            let win_k = st.cce.target_bar_win;
            let res = if let Some(bar) = st.injected_bars.get_mut(&win_k) {
                invoke_qml_cmd(api, bar, "compound")
            } else {
                String::new()
            };
            cce_log(&base, &format!("CCE compound cmd result: {}", res));
            if !res.starts_with("ok:") {
                send_combo_keys(false, true, false, b'G');
            }
            st.cce.did_compound = true;
            st.cce.phase = CcePhase::PreProcess;
            st.cce.step_at = Instant::now();
            st.cce.label = "Pre-processing...".into();
        }
        CcePhase::PreProcess => {
            if st.cce.step_at.elapsed().as_millis() < 850 {
                return;
            }
            let win_k = st.cce.target_bar_win;
            let res = if let Some(bar) = st.injected_bars.get_mut(&win_k) {
                invoke_qml_cmd(api, bar, "preprocess")
            } else {
                String::new()
            };
            cce_log(&base, &format!("CCE preprocess cmd result: {}", res));
            st.cce.phase = CcePhase::WaitClip;
            st.cce.step_at = Instant::now();
            st.cce.cand_file = None;
            st.cce.label = "Pre-proc 0s...".into();
        }
        CcePhase::WaitClip => {
            let secs = st.cce.step_at.elapsed().as_secs();
            st.cce.label = format!("Pre-proc {}s...", secs);
            if secs > 240 {
                cce_log(&base, "CCE timeout waiting for pre-processed compound clip");
                st.cce.phase = CcePhase::DoneFlash;
                st.cce.step_at = Instant::now();
                st.cce.label = "P4F Timeout".into();
                return;
            }
            let cur_map = snapshot_combination_mp4s(&st.cce.project_dir);
            let mut newest: Option<(PathBuf, u64, u64)> = None;
            for (fp, (sz, mt)) in cur_map {
                let changed = match st.cce.before_files.get(&fp) {
                    None => sz > 1000,
                    Some(&(old_sz, old_mt)) => sz > 1000 && (mt > old_mt || sz != old_sz),
                };
                if changed && newest.as_ref().map(|n| mt > n.2).unwrap_or(true) {
                    newest = Some((fp, sz, mt));
                }
            }
            if let Some((fp, sz, _)) = newest {
                let ready = match &st.cce.cand_file {
                    Some((cf, csz, ct)) if *cf == fp && *csz == sz => {
                        ct.elapsed().as_millis() >= 1500 && has_valid_mp4_or_bdve(&fp)
                    }
                    _ => {
                        st.cce.cand_file = Some((fp.clone(), sz, Instant::now()));
                        false
                    }
                };
                if ready {
                    cce_log(&base, &format!("CCE ready clip: {} ({} bytes)", fp.display(), sz));
                    st.cce.phase = CcePhase::Decrypting;
                    st.cce.step_at = Instant::now();
                    st.cce.label = "Exporting...".into();
                    let done_slot = Arc::new(Mutex::new(None));
                    st.cce.worker_done = done_slot.clone();

                    let p_name = st.cce.project_name.clone();
                    let p_dir = st.cce.project_dir.clone();
                    let clip_p = fp.clone();
                    let fps_num = if st.cfg.decrypt_default_fps.is_empty() {
                        60
                    } else {
                        st.cfg.decrypt_default_fps.parse::<u32>().unwrap_or(60)
                    };
                    let res_s = if st.cfg.decrypt_default_res.is_empty() { "original".into() } else { st.cfg.decrypt_default_res.clone() };
                    let br_s = if st.cfg.decrypt_default_bitrate.is_empty() { "good".into() } else { st.cfg.decrypt_default_bitrate.clone() };
                    let out_d = PathBuf::from(if st.cfg.decrypt_out_dir.is_empty() { default_downloads_dir() } else { st.cfg.decrypt_out_dir.clone() });
                    let open_exp = st.cfg.decrypt_open_explorer;
                    let custom_t = st.cce.custom_title.clone();
                    let exp_fmt = if st.cce.export_format.trim().is_empty() {
                        st.cfg.decrypt_default_format.clone()
                    } else {
                        st.cce.export_format.clone()
                    };
                    let exp_codec = if st.cce.export_codec.trim().is_empty() {
                        st.cfg.decrypt_default_codec.clone()
                    } else {
                        st.cce.export_codec.clone()
                    };
                    let exp_cs = if st.cce.export_colorspace.is_empty() {
                        if st.cfg.decrypt_default_colorspace.is_empty() { "rec709".into() } else { st.cfg.decrypt_default_colorspace.clone() }
                    } else {
                        st.cce.export_colorspace.clone()
                    };
                    let exp_vid = st.cce.export_video;
                    let exp_aud = st.cce.export_audio;
                    let aud_fmt = st.cce.audio_format.clone();
                    let exp_gif = st.cce.export_gif;
                    let gif_res = st.cce.gif_res.clone();

                    thread::spawn(move || {
                        let out_res = cce::run_export(cce::CceExportArgs {
                            project_dir: p_dir,
                            project_name: p_name,
                            clip_path: Some(clip_p),
                            out_dir: out_d,
                            fps: fps_num,
                            res: res_s,
                            bitrate: br_s,
                            custom_title: custom_t,
                            format: exp_fmt,
                            codec: exp_codec,
                            colorspace: exp_cs,
                            export_video: exp_vid,
                            export_audio: exp_aud,
                            audio_format: aud_fmt,
                            export_gif: exp_gif,
                            gif_res,
                            open_explorer: open_exp,
                        });
                        if let Ok(mut g) = done_slot.lock() {
                            *g = Some(out_res);
                        }
                    });
                }
            }
        }
        CcePhase::Decrypting => {
            let finished = st.cce.worker_done.lock().ok().and_then(|mut g| g.take());
            if let Some(res) = finished {
                match res {
                    Ok(txt) => {
                        cce_log(&base, &format!("CCE export OK: {}", txt.trim()));
                        if st.cfg.cce_auto_uncompound && st.cce.did_compound {
                            st.cce.phase = CcePhase::Uncompound;
                            st.cce.step_at = Instant::now();
                            st.cce.label = "Uncompounding...".into();
                        } else {
                            st.cce.phase = CcePhase::DoneFlash;
                            st.cce.step_at = Instant::now();
                            st.cce.label = "Exported!".into();
                        }
                    }
                    Err(e) => {
                        cce_log(&base, &format!("CCE export ERR: {}", e));
                        st.cce.phase = CcePhase::DoneFlash;
                        st.cce.step_at = Instant::now();
                        st.cce.label = "P4F Error".into();
                    }
                }
            }
        }
        CcePhase::Uncompound => {
            let win_k = st.cce.target_bar_win;
            let res = if let Some(bar) = st.injected_bars.get_mut(&win_k) {
                invoke_qml_cmd(api, bar, "uncompound")
            } else {
                String::new()
            };
            cce_log(&base, &format!("CCE uncompound cmd result: {}", res));
            if !res.starts_with("ok:") {
                send_combo_keys(false, true, true, b'G');
            }
            st.cce.phase = CcePhase::DoneFlash;
            st.cce.step_at = Instant::now();
            st.cce.label = "Exported!".into();
        }
        CcePhase::DoneFlash => {
            if st.cce.step_at.elapsed().as_secs() >= 4 {
                st.cce.phase = CcePhase::Idle;
                st.cce.label = "P4F Export".into();
            }
        }
        CcePhase::Idle => {}
    }
}

struct CceStartOpts {
    delay_focus: bool,
    custom_title: String,
    export_format: String,
    export_codec: String,
    export_colorspace: String,
    export_video: bool,
    export_audio: bool,
    audio_format: String,
    export_gif: bool,
    gif_res: String,
}

impl Default for CceStartOpts {
    fn default() -> Self {
        Self {
            delay_focus: true,
            custom_title: String::new(),
            export_format: String::new(),
            export_codec: String::new(),
            export_colorspace: "rec709".into(),
            export_video: true,
            export_audio: false,
            audio_format: String::new(),
            export_gif: false,
            gif_res: String::new(),
        }
    }
}

unsafe fn start_cce_pipeline(
    api: &QtApi,
    st: &mut RuntimeState,
    win_k: usize,
    ed_hwnd: usize,
    title: &str,
    opts: CceStartOpts,
) {
    if st.cce.phase != CcePhase::Idle {
        st.cce.phase = CcePhase::Idle;
        st.cce.label = "P4F Export".into();
        return;
    }
    let proj = match detect_active_project_dir(title) {
        Some(v) => v,
        None => {
            st.cce.phase = CcePhase::DoneFlash;
            st.cce.step_at = Instant::now();
            st.cce.label = "No Project".into();
            return;
        }
    };
    let snap = snapshot_combination_mp4s(&proj.1);
    if opts.delay_focus {
        st.cce = CceJob {
            phase: CcePhase::WaitFocus,
            step_at: Instant::now(),
            target_bar_win: win_k,
            target_hwnd: ed_hwnd,
            project_dir: proj.1,
            project_name: proj.0,
            before_files: snap,
            cand_file: None,
            worker_done: Arc::new(Mutex::new(None)),
            label: "Starting P4F...".into(),
            did_compound: false,
            custom_title: opts.custom_title,
            export_format: opts.export_format,
            export_codec: opts.export_codec,
            export_colorspace: opts.export_colorspace,
            export_video: opts.export_video,
            export_audio: opts.export_audio,
            audio_format: opts.audio_format,
            export_gif: opts.export_gif,
            gif_res: opts.gif_res,
        };
        return;
    }
    let res = if let Some(bar) = st.injected_bars.get_mut(&win_k) {
        invoke_qml_cmd(api, bar, "selectall")
    } else {
        String::new()
    };
    if !res.starts_with("ok:") {
        send_combo_keys(true, false, false, b'A');
    }
    st.cce = CceJob {
        phase: CcePhase::Compound,
        step_at: Instant::now(),
        target_bar_win: win_k,
        target_hwnd: ed_hwnd,
        project_dir: proj.1,
        project_name: proj.0,
        before_files: snap,
        cand_file: None,
        worker_done: Arc::new(Mutex::new(None)),
        label: "Compounding...".into(),
        did_compound: false,
        custom_title: opts.custom_title,
        export_format: opts.export_format,
        export_codec: opts.export_codec,
        export_colorspace: opts.export_colorspace,
        export_video: opts.export_video,
        export_audio: opts.export_audio,
        audio_format: opts.audio_format,
        export_gif: opts.export_gif,
        gif_res: opts.gif_res,
    };
}

unsafe extern "system" fn on_tick(hwnd: isize, _msg: u32, id: usize, _time: u32) {
    let mut st = match RT.get() {
        Some(m) => match m.lock() {
            Ok(g) => g,
            Err(_) => return,
        },
        None => return,
    };
    st.ticks += 1;
    if st.api.is_none() {
        st.api = load_qt_api();
        if st.api.is_none() {
            return;
        }
    }

    let bg_done = st.bg_result.lock().ok().and_then(|mut g| g.take());
    if let Some((msg, new_dir)) = bg_done {
        if let Some(d) = new_dir {
            st.cfg.decrypt_out_dir = d;
            save_cfg(&st.base_dir, &st.cfg);
            st.cfg_sig = compute_dir_sig(&st.base_dir);
        }
        st.settings_status = msg;
        st.data_rev = st.data_rev.wrapping_add(1);
    }
    let cache_done = st.cache_mb_slot.lock().ok().and_then(|mut g| g.take());
    if let Some(mb) = cache_done {
        st.cache_mb = mb;
        st.data_rev = st.data_rev.wrapping_add(1);
    }
    if !st.update_check_started && st.ticks >= 4 {
        st.update_check_started = true;
        let slot = st.update_slot.clone();
        thread::spawn(move || {
            if let Ok(rel) = updater::fetch_latest_release() {
                if updater::is_newer_version(&rel.tag, updater::CAPTIFY_VERSION) {
                    if let Ok(mut g) = slot.lock() {
                        *g = Some(rel.tag);
                    }
                }
            }
        });
    }
    let upd_done = st.update_slot.lock().ok().and_then(|mut g| g.take());
    if let Some(tag) = upd_done {
        cce_log(&st.base_dir, &format!("Update available: {}", tag));
        st.update_available_ver = tag.clone();
        st.settings_status = format!("Captify {} is available", tag);
        st.data_rev = st.data_rev.wrapping_add(1);
    }

    let api_ptr: *const QtApi = st.api.as_ref().unwrap();
    let api = &*api_ptr;

    let lv_was_inited = st.lv_inited;
    init_lv_colors(api, &mut st);
    let lv_just_inited = !lv_was_inited && st.lv_inited;
    if lv_just_inited {
        st.theme_rev = st.theme_rev.wrapping_add(1);
    }
    let cfg_changed = reload_config(&mut st);
    let need_lv_apply = cfg_changed || lv_just_inited;
    if need_lv_apply {
        apply_lv_colors(api, &mut st);
    }

    let mut has_export_win = st.injected_bars.values().any(|b| b.is_export);
    let mut has_settings_win = st.injected_bars.values().any(|b| b.is_settings);
    let want_ms = if st.cce.phase != CcePhase::Idle || has_export_win || has_settings_win {
        60
    } else {
        st.cfg.scan_interval_ms.clamp(250, 2000)
    };
    if want_ms != st.cur_interval {
        st.cur_interval = want_ms;
        KillTimer(hwnd, id);
        SetTimer(hwnd, id, want_ms, Some(on_tick));
    }

    let mut wlist = QListRaw { d: null_mut(), ptr: null_mut(), size: 0 };
    (api.fn_top)(&mut wlist);

    let mut main_hwnd: usize = 0;
    let mut settings_hwnd: usize = 0;
    let mut scanned_cnt: usize = 0;
    let mut alive_wins = HashSet::new();
    let mut live_engines = HashSet::new();
    let mut editor_win_info: Option<(usize, usize, String)> = None;
    let mut clicked_captify: Option<(usize, usize, bool)> = None;
    let mut clicked_cce: Option<(usize, usize, String, CceStartOpts)> = None;
    let mut export_win_payload: Option<String> = None;
    let mut pending_editor_export: Option<(usize, usize, String, String)> = None;
    let mut triggered_from_export = false;
    let mut pending_set_actions = Vec::new();
    let mut pending_tpl_reqs: Vec<(String, String)> = Vec::new();
    let mut home_status = String::new();

    let cur_rev = st.theme_rev;
    let want_op_pct = if st.cfg.window_opacity != 100 {
        st.cfg.window_opacity
    } else if let Some(co) = st.theme.css_opacity {
        co.clamp(50, 100)
    } else {
        100
    };
    let bg_hex = if st.theme.bg.is_empty() {
        None
    } else {
        Some(safe_opaque_hex(&st.theme.bg))
    };
    let th_enabled = !st.theme.bg.is_empty() || !st.theme.surface.is_empty() || !st.theme.card.is_empty() || !st.cfg.accent_override.is_empty();
    let th_bg = safe_opaque_hex(if st.theme.bg.is_empty() { "#0a0a0f" } else { &st.theme.bg });
    let th_surf = safe_opaque_hex(if st.theme.surface.is_empty() { "#121218" } else { &st.theme.surface });
    let th_card = safe_opaque_hex(if st.theme.card.is_empty() { "#1b1b24" } else { &st.theme.card });
    let eff_acc = effective_accent(&st).to_string();
    let cce_enabled = st
        .js_cce_enabled
        .unwrap_or_else(|| {
            st.cfg
                .enabled_plugins
                .get("p4f")
                .or_else(|| st.cfg.enabled_plugins.get("compoundclipexporter"))
                .copied()
                .unwrap_or(true)
        });
    let p4f_visuals = st
        .js_p4f_visuals
        .unwrap_or_else(|| {
            st.cfg
                .enabled_plugins
                .get("p4f")
                .or_else(|| st.cfg.enabled_plugins.get("compoundclipexporter"))
                .copied()
                .unwrap_or(true)
        });
    let caption_tpl_enabled = st
        .js_caption_tpl_enabled
        .unwrap_or_else(|| st.cfg.enabled_plugins.get("caption_templates").copied().unwrap_or(false));
    let cce_busy = st.cce.phase != CcePhase::Idle;
    let show_main_btn = st.cfg.show_titlebar_button;
    let attach_set_btn = st.cfg.attach_settings_button;
    let btn_lbl = st.cfg.button_label.clone();
    let cce_lbl = st.cce.label.clone();
    let base_dir_c = st.base_dir.clone();

    if !wlist.ptr.is_null() && wlist.size > 0 {
        let wins = std::slice::from_raw_parts(wlist.ptr, wlist.size as usize);
        let mut visited = HashSet::with_capacity(4096);

        for &w in wins {
            if w.is_null() || !(api.fn_inh)(w, b"QQuickWindow\0".as_ptr() as *const c_char) {
                continue;
            }
            let wkey = w as usize;
            let mo = (api.fn_meta)(w);
            let cname = if !mo.is_null() {
                CStr::from_ptr((api.fn_cls)(mo)).to_string_lossy().into_owned()
            } else {
                String::new()
            };
            let mut qs_t = QStringRaw { d: null_mut(), ptr: null(), size: 0 };
            (api.fn_title)(w, &mut qs_t);
            let title = qstr_take(api, &mut qs_t);

            let should_hide = st.hide_classes.iter().any(|hc| !hc.is_empty() && cname.contains(hc.as_str()));
            if should_hide && (api.fn_is_vis)(w) {
                (api.fn_set_vis)(w, false);
                continue;
            }
            if !(api.fn_is_vis)(w) {
                continue;
            }

            alive_wins.insert(wkey);
            let wid = (api.fn_win_id)(w);
            let exstyle = GetWindowLongW(wid as isize, -20) as u32;
            let wtype = (api.fn_win_type)(w) & 0xFF;
            let (orig_wc, orig_alpha) = *st.orig_win_color.entry(wkey).or_insert_with(|| {
                let mut wc = QColorRaw { spec: 0, pad: [0; 5] };
                (api.fn_win_color)(w, &mut wc);
                let a = (api.fn_qcol_alpha)(&wc);
                (wc, a)
            });

            let is_home = cname.contains("HomePage");
            let is_personal = cname.contains("PersonalPage") || title.eq_ignore_ascii_case("Creator Center");
            let is_settings = cname.contains("Setting") || title.eq_ignore_ascii_case("Settings");
            let is_export = cname.contains("ExportWindow")
                || title.eq_ignore_ascii_case("Export")
                || title.starts_with("Export-")
                || title.starts_with("Export ");
            let is_popup_like = orig_alpha < 255
                || (exstyle & 0x0800_0080) != 0
                || wtype == 0x09
                || wtype == 0x0B
                || wtype == 0x0D
                || wtype == 0x0F
                || title == "Save Caption Template"
                || cname.contains("CaptifyExportDialog")
                || cname.contains("Splash")
                || cname.contains("Update")
                || cname.contains("Tooltip")
                || cname.contains("Toast")
                || cname.contains("Menu")
                || cname.contains("Popup")
                || cname.contains("Tip")
                || cname.contains("Drop")
                || cname.contains("Combo")
                || cname.contains("Overlay");
            let is_editor = !is_settings && !is_home && !is_personal && !is_export && !is_popup_like && !title.is_empty();

            if is_export {
                has_export_win = true;
            }
            if is_settings {
                has_settings_win = true;
                settings_hwnd = wid;
            } else if main_hwnd == 0 && (is_editor || is_home) {
                main_hwnd = wid;
            }
            if is_editor {
                editor_win_info = Some((wkey, wid, title.clone()));
            }

            if is_home {
                let first_dwm = st.home_dwm_done.insert(wkey);
                if first_dwm {
                    let bb = DWM_BLURBEHIND {
                        dw_flags: 1,
                        f_enable: 0,
                        h_rgn_blur: 0,
                        f_transition_on_maximized: 0,
                    };
                    DwmEnableBlurBehindWindow(wid as isize, &bb);
                    let m = MARGINS { cx_left: 0, cx_right: 0, cy_top: 0, cy_bottom: 0 };
                    DwmExtendFrameIntoClientArea(wid as isize, &m);
                    if (exstyle & 0x0008_0000) != 0 {
                        SetLayeredWindowAttributes(wid as isize, 0, 255, 2);
                    }
                }
                if first_dwm || cfg_changed {
                    let hbg = bg_hex.as_deref().unwrap_or("#0c0f12");
                    set_win_bg_color(api, w, hbg);
                }
            } else if !is_popup_like {
                let prev_op = st.applied_opacity.get(&wkey).copied().unwrap_or(100);
                if want_op_pct != prev_op {
                    (api.fn_set_op)(w, (want_op_pct as f64 / 100.0).clamp(0.5, 1.0));
                    st.applied_opacity.insert(wkey, want_op_pct);
                }
                if orig_alpha == 255 {
                    if let Some(ref bg) = bg_hex {
                        set_win_bg_color(api, w, bg);
                    } else if cfg_changed {
                        (api.fn_set_wcol)(w, &orig_wc);
                    }
                }
            }

            let root = (api.fn_ci)(w);
            if root.is_null() {
                continue;
            }
            if is_home || is_editor || is_settings || is_export || is_personal {
                let ek = ensure_url_interceptor(api, &mut st, w, root);
                if ek != 0 {
                    live_engines.insert(ek);
                }
            }

            let mut newly_injected = false;
            let want_inject = (is_settings && attach_set_btn) || is_export || is_editor || is_home;
            let root_addr = root as usize;
            let stale_bar = st.injected_bars.get(&wkey).map(|b| {
                !want_inject
                    || b.win_id != wid
                    || b.root_ptr != root_addr
                    || b.is_settings != is_settings
                    || b.is_export != is_export
                    || b.is_editor != is_editor
            }).unwrap_or(false);
            if stale_bar {
                st.injected_bars.remove(&wkey);
                st.win_caches.remove(&wkey);
                if st.pending_js_wait.as_ref().map(|(tk, _, _)| *tk == wkey).unwrap_or(false) {
                    st.pending_js_wait = None;
                }
            }
            if want_inject && !st.injected_bars.contains_key(&wkey) {
                if let Some(bar) = try_inject_native_bar(api, &base_dir_c, w, root, is_settings, is_export, is_editor) {
                    st.injected_bars.insert(wkey, bar);
                    newly_injected = true;
                }
            }

            if let Some(mut bar) = st.injected_bars.remove(&wkey) {
                let b_obj = bar.item_ptr as *mut c_void;
                if bar.is_settings {
                    spawn_cache_scan(&mut st);
                    if bar.last_data_rev != st.data_rev || cfg_changed {
                        push_settings_data(api, &mut bar, &st);
                    }
                    if st.want_open_captify_tab {
                        st.want_open_captify_tab = false;
                        bar.open_req_seq += 1;
                        set_prop_int(api, b_obj, b"openReqSeq\0", bar.open_req_seq);
                    }
                    let aseq = get_prop_int(api, b_obj, b"actionSeq\0");
                    if aseq > bar.last_action_seq {
                        bar.last_action_seq = aseq;
                        let act = get_prop_str(api, b_obj, b"pendingAction\0");
                        if !act.is_empty() {
                            pending_set_actions.push(act);
                        }
                    }
                } else if bar.is_export {
                    set_prop_bool(api, b_obj, b"cceEnabled\0", cce_enabled);
                    let eseq = get_prop_int(api, b_obj, b"cceTriggerSeq\0");
                    if eseq > bar.last_export_seq {
                        bar.last_export_seq = eseq;
                        let json_s = get_prop_str(api, b_obj, b"cceExportJson\0");
                        bar.close_req_seq += 1;
                        set_prop_int(api, b_obj, b"closeReqSeq\0", bar.close_req_seq);
                        export_win_payload = Some(json_s);
                        triggered_from_export = true;
                    }
                } else {
                    set_prop_str(api, b_obj, b"accentHex\0", &eff_acc);
                    set_prop_str(api, b_obj, b"btnLabel\0", &btn_lbl);
                    set_prop_str(api, b_obj, b"cceLabel\0", &cce_lbl);
                    set_prop_str(api, b_obj, b"updateVer\0", &st.update_available_ver);
                    set_prop_bool(api, b_obj, b"cceBusy\0", cce_busy);
                    set_prop_bool(api, b_obj, b"showMainBtn\0", show_main_btn);
                    set_prop_bool(api, b_obj, b"showCceBtn\0", cce_enabled && bar.is_editor && cce_busy);
                    set_prop_bool(api, b_obj, b"p4fVisuals\0", p4f_visuals);
                    set_prop_bool(api, b_obj, b"captionTplEnabled\0", caption_tpl_enabled);
                    set_prop_bool(api, b_obj, b"themeEnabled\0", th_enabled);
                    if bar.is_editor {
                        set_prop_bool(api, b_obj, b"cceEnabled\0", cce_enabled);
                        set_prop_str(api, b_obj, b"themeBg\0", &th_bg);
                        set_prop_str(api, b_obj, b"themeSurface\0", &th_surf);
                        set_prop_str(api, b_obj, b"themeCard\0", &th_card);
                        set_prop_str(api, b_obj, b"themeText\0", if st.theme.text.is_empty() { "#f1f1f4" } else { st.theme.text.as_str() });
                        let cce_summary = format!(
                            "{} FPS • {} • {}",
                            if st.cfg.decrypt_default_fps == "0" { "Native" } else { st.cfg.decrypt_default_fps.as_str() },
                            st.cfg.decrypt_default_res,
                            st.cfg.decrypt_out_dir
                        );
                        set_prop_str(api, b_obj, b"cceSummary\0", &cce_summary);
                        if bar.last_data_rev != st.data_rev || cfg_changed {
                            set_prop_str(api, b_obj, b"cceOutDir\0", &st.cfg.decrypt_out_dir);
                            set_prop_str(api, b_obj, b"cceRes\0", &st.cfg.decrypt_default_res);
                            set_prop_str(api, b_obj, b"cceBitrate\0", &st.cfg.decrypt_default_bitrate);
                            set_prop_str(api, b_obj, b"cceFps\0", &st.cfg.decrypt_default_fps);
                            set_prop_str(api, b_obj, b"cceFormat\0", &st.cfg.decrypt_default_format);
                            set_prop_str(api, b_obj, b"cceCodec\0", &st.cfg.decrypt_default_codec);
                            set_prop_str(api, b_obj, b"cceColorSpace\0", if st.cfg.decrypt_default_colorspace.is_empty() { "rec709" } else { st.cfg.decrypt_default_colorspace.as_str() });
                            set_prop_bool(api, b_obj, b"cceAutoUncompound\0", st.cfg.cce_auto_uncompound);
                            set_prop_bool(api, b_obj, b"cceOpenExplorer\0", st.cfg.decrypt_open_explorer);
                            bar.cfg_sync_seq += 1;
                            set_prop_int(api, b_obj, b"cfgSyncSeq\0", bar.cfg_sync_seq);
                            bar.last_data_rev = st.data_rev;
                        }
                        if bar.last_proj_sig != title || bar.cfg_sync_seq <= 1 {
                            let (cov_url, dur_s) = read_project_preview_info(&title);
                            set_prop_str(api, b_obj, b"projCoverUrl\0", &cov_url);
                            set_prop_int(api, b_obj, b"projDurationSec\0", dur_s as i32);
                            bar.last_proj_sig = title.clone();
                        }
                        let bseq = get_prop_int(api, b_obj, b"browseSeq\0");
                        if bseq > bar.last_browse_seq {
                            bar.last_browse_seq = bseq;
                            spawn_folder_browser(st.cfg.decrypt_out_dir.clone(), st.bg_result.clone(), wid as isize);
                        }
                        let eseq = get_prop_int(api, b_obj, b"cceExportSeq\0");
                        if eseq > bar.last_export_seq {
                            bar.last_export_seq = eseq;
                            let json_s = get_prop_str(api, b_obj, b"cceExportJson\0");
                            if !json_s.is_empty() {
                                pending_editor_export = Some((wkey, wid, title.clone(), json_s));
                            }
                        }
                        if bar.last_tpl_rev != st.tpl_rev {
                            set_prop_str(api, b_obj, b"tplListJson\0", &st.tpl_list_json);
                            set_prop_str(api, b_obj, b"tplStatus\0", &st.tpl_status);
                            set_prop_int(api, b_obj, b"tplListRev\0", st.tpl_rev as i32);
                            bar.last_tpl_rev = st.tpl_rev;
                        }
                        let tseq = get_prop_int(api, b_obj, b"tplReqSeq\0");
                        if tseq > bar.last_tpl_req_seq {
                            bar.last_tpl_req_seq = tseq;
                            let tjson = get_prop_str(api, b_obj, b"tplReqJson\0");
                            if !tjson.is_empty() {
                                pending_tpl_reqs.push((title.clone(), tjson));
                            }
                        }
                    } else if bar.last_theme_rev != cur_rev || need_lv_apply {
                        bar.last_theme_rev = cur_rev;
                        set_prop_str(api, b_obj, b"themeBg\0", &th_bg);
                        set_prop_str(api, b_obj, b"themeSurface\0", &th_surf);
                        set_prop_str(api, b_obj, b"themeCard\0", &th_card);
                        set_prop_str(api, b_obj, b"themeAccent\0", &eff_acc);
                        set_prop_str(api, b_obj, b"themeText\0", if st.theme.text.is_empty() { "#f1f1f4" } else { st.theme.text.as_str() });
                        set_prop_int(api, b_obj, b"themeRev\0", cur_rev as i32);
                    }
                    if !bar.is_editor {
                        home_status = get_prop_str(api, b_obj, b"homeThemeStatus\0");
                    }
                    let cc = get_prop_int(api, b_obj, b"captifyClicks\0");
                    if cc > bar.last_cap_clicks {
                        bar.last_cap_clicks = cc;
                        clicked_captify = Some((wkey, wid, bar.is_editor));
                    }
                    let ec = get_prop_int(api, b_obj, b"cceClicks\0");
                    if ec > bar.last_cce_clicks {
                        bar.last_cce_clicks = ec;
                        clicked_cce = Some((wkey, wid, title.clone(), CceStartOpts::default()));
                    }
                    let uc = get_prop_int(api, b_obj, b"updateClicks\0");
                    if uc > bar.last_update_clicks {
                        bar.last_update_clicks = uc;
                        pending_set_actions.push("update_captify".into());
                    }
                }
                st.injected_bars.insert(wkey, bar);
            }

            let is_new_win = !st.prev_alive_wins.contains(&wkey);
            let do_tree_walk = need_lv_apply
                || newly_injected
                || is_new_win
                || is_popup_like
                || (!has_settings_win && !has_export_win && st.ticks % 2 == 0)
                || (st.ticks % 10 == 0);
            if !do_tree_walk {
                continue;
            }

            let mut wcache = st.win_caches.remove(&wkey).unwrap_or_default();
            let mut wrote_any_in_win = false;
            let mut stack = vec![root];
            while let Some(obj) = stack.pop() {
                if scanned_cnt >= 35000 {
                    break;
                }
                let ptr_key = obj as usize;
                if !visited.insert(ptr_key) {
                    continue;
                }

                let mut onm_q = QStringRaw { d: null_mut(), ptr: null(), size: 0 };
                (api.fn_onm)(obj, &mut onm_q);
                let onm_s = qstr_take(api, &mut onm_q);
                if onm_s.starts_with("Captify") {
                    continue;
                }

                scanned_cnt += 1;
                let is_quick_item = (api.fn_inh)(obj, b"QQuickItem\0".as_ptr() as *const c_char);
                let imo = (api.fn_meta)(obj);
                let icls = if !imo.is_null() {
                    CStr::from_ptr((api.fn_cls)(imo)).to_string_lossy().into_owned()
                } else {
                    String::new()
                };
                if is_quick_item {
                    if p4f_visuals && is_p4f_pro_ui(&icls) {
                        set_prop_bool(api, obj, b"visible\0", false);
                        wcache.p4f_hidden.insert(ptr_key);
                    } else if !p4f_visuals && wcache.p4f_hidden.remove(&ptr_key) {
                        set_prop_bool(api, obj, b"visible\0", true);
                    }
                }
                let icls_low = icls.to_lowercase();
                let onm_low = onm_s.to_lowercase();
                let mut rule_bg: Option<String> = None;
                let mut rule_col: Option<String> = None;
                let mut rule_hide = false;
                let mut rule_op: Option<f64> = None;
                if !st.theme.css_rules.is_empty() {
                    for r in &st.theme.css_rules {
                        let hit = if r.is_id {
                            !onm_low.is_empty() && onm_low == r.target
                        } else {
                            !icls_low.is_empty() && icls_low.contains(&r.target)
                        };
                        if hit {
                            if r.bg.is_some() { rule_bg = r.bg.clone(); }
                            if r.color.is_some() { rule_col = r.color.clone(); }
                            if r.display_none { rule_hide = true; }
                            if r.opacity.is_some() { rule_op = r.opacity; }
                        }
                    }
                }
                let skip_color_write = is_effect_class(&icls);
                let rev_stale = wcache.applied_sig.get(&ptr_key).copied() != Some(cur_rev);
                let needs_apply = !skip_color_write && rev_stale;
                if is_quick_item {
                    if rule_hide {
                        set_prop_bool(api, obj, b"visible\0", false);
                        wcache.css_hidden.insert(ptr_key);
                    } else if rev_stale && wcache.css_hidden.remove(&ptr_key) {
                        set_prop_bool(api, obj, b"visible\0", true);
                    }
                    if let Some(op) = rule_op {
                        set_prop_f64(api, obj, b"opacity\0", op);
                        wcache.css_opacity.insert(ptr_key);
                    } else if rev_stale && wcache.css_opacity.remove(&ptr_key) {
                        set_prop_f64(api, obj, b"opacity\0", 1.0);
                    }
                }
                if needs_apply && !imo.is_null() {
                    let mut wrote_prop = false;
                    let cprops = get_color_props_for_meta(api, imo, &mut st.meta_color_props);
                    for (pidx, is_txt) in cprops {
                        let key = (ptr_key, pidx);
                        let mut mp = QMetaPropertyRaw { data: [0u8; 64] };
                        (api.fn_meta_prop)(imo, &mut mp, pidx);
                        let orig_col = if let Some(saved) = wcache.orig_colors.get(&key) {
                            saved.clone()
                        } else {
                            let mut vcol = QVariantRaw { data: [0u8; 32] };
                            (api.fn_mp_read)(&mp, &mut vcol, obj);
                            let mut cstr = QStringRaw { d: null_mut(), ptr: null(), size: 0 };
                            (api.fn_vstr)(&mut vcol, &mut cstr);
                            let s = qstr_take(api, &mut cstr);
                            (api.fn_var_drop)(&mut vcol);
                            if !s.starts_with('#') {
                                continue;
                            }
                            let stored = if let Some((r, g, b, alpha)) = parse_hex_rgb(&s) {
                                let rgb_k = format!("#{:02x}{:02x}{:02x}", r, g, b);
                                if let Some(canon) = st.theme_rgb_to_orig.get(&rgb_k) {
                                    with_alpha(canon, &alpha)
                                } else {
                                    s
                                }
                            } else {
                                continue;
                            };
                            wcache.orig_colors.insert(key, stored.clone());
                            stored
                        };
                        let rule_override = if is_txt {
                            rule_col.as_ref().or(rule_bg.as_ref())
                        } else {
                            rule_bg.as_ref().or(rule_col.as_ref())
                        };
                        let target_opt = if let Some(ov) = rule_override {
                            Some(safe_opaque_hex(ov))
                        } else {
                            map_item_color(&orig_col, is_txt, &icls, &st)
                        };
                        let write_hex = match target_opt {
                            Some(ref mapped) => {
                                st.total_themed += 1;
                                wcache.written_props.insert(key);
                                Some(mapped.as_str())
                            }
                            None if wcache.written_props.remove(&key) => Some(orig_col.as_str()),
                            None => None,
                        };
                        if let Some(hx) = write_hex {
                            let qcol = make_qcolor(api, hx);
                            if (api.fn_qcol_valid)(&qcol) {
                                let mut var = QVariantRaw { data: [0u8; 32] };
                                (api.fn_qcol_tovar)(&qcol, &mut var);
                                (api.fn_mp_write)(&mp, obj, &var);
                                (api.fn_var_drop)(&mut var);
                                wrote_prop = true;
                                wrote_any_in_win = true;
                            }
                        }
                    }
                    if is_quick_item && (wrote_prop || need_lv_apply) {
                        (api.fn_item_update)(obj);
                    }
                    wcache.applied_sig.insert(ptr_key, cur_rev);
                }

                if is_quick_item {
                    let mut klist = QListRaw { d: null_mut(), ptr: null_mut(), size: 0 };
                    (api.fn_kids)(obj, &mut klist);
                    if !klist.ptr.is_null() && klist.size > 0 {
                        for &k in std::slice::from_raw_parts(klist.ptr, klist.size as usize) {
                            if !k.is_null() {
                                stack.push(k);
                            }
                        }
                    }
                    drop_qlist(api, &mut klist);
                }

                let okids = (api.fn_obj_kids)(obj);
                if !okids.is_null() {
                    let kl = &*okids;
                    if !kl.ptr.is_null() && kl.size > 0 && kl.size < 4096 {
                        for &k in std::slice::from_raw_parts(kl.ptr, kl.size as usize) {
                            if !k.is_null() {
                                stack.push(k);
                            }
                        }
                    }
                }
            }

            if wcache.orig_colors.len() > 60000 {
                wcache.orig_colors.clear();
                wcache.written_props.clear();
                wcache.applied_sig.clear();
            }
            st.win_caches.insert(wkey, wcache);

            if need_lv_apply || is_new_win || wrote_any_in_win {
                (api.fn_win_update)(w);
            }
        }
    }
    drop_qlist(api, &mut wlist);

    st.win_caches.retain(|k, _| alive_wins.contains(k));
    st.injected_bars.retain(|k, _| alive_wins.contains(k));
    st.orig_win_color.retain(|k, _| alive_wins.contains(k));
    st.applied_opacity.retain(|k, _| alive_wins.contains(k));
    st.home_dwm_done.retain(|k| alive_wins.contains(k));
    if let Some((tk, _, _)) = &st.pending_js_wait {
        if !alive_wins.contains(tk) {
            st.pending_js_wait = None;
        }
    }
    st.prev_alive_wins = alive_wins;

    st.bound_hook_engines.retain(|e| live_engines.contains(e));
    let ed_hook_ptr = st.injected_bars.values().find(|b| b.is_editor).map(|b| b.item_ptr).unwrap_or(0);
    let need_rebind = ed_hook_ptr != st.bound_hook_ptr
        || (ed_hook_ptr != 0 && live_engines.iter().any(|e| !st.bound_hook_engines.contains(e)));
    if need_rebind && !live_engines.is_empty() {
        let mut bound = HashSet::new();
        for &ek in &live_engines {
            if set_engine_ctx_obj(api, ek as *mut c_void, "captifyHook", ed_hook_ptr as *mut c_void) {
                if ed_hook_ptr != 0 {
                    bound.insert(ek);
                }
            }
        }
        st.bound_hook_ptr = ed_hook_ptr;
        st.bound_hook_engines = bound;
        if ed_hook_ptr != 0 {
            cce_log(&st.base_dir, &format!("Bound captifyHook={:#x} on {} engine(s)", ed_hook_ptr, st.bound_hook_engines.len()));
        }
    } else if ed_hook_ptr == 0 && st.bound_hook_ptr != 0 {
        st.bound_hook_ptr = 0;
        st.bound_hook_engines.clear();
    }

    st.bound_state_engines.retain(|e| live_engines.contains(e));
    let state_ptr = if ed_hook_ptr != 0 {
        ed_hook_ptr
    } else {
        st.injected_bars
            .values()
            .find(|b| !b.is_settings && !b.is_export)
            .map(|b| b.item_ptr)
            .unwrap_or(0)
    };
    let need_state_rebind = state_ptr != st.bound_state_ptr
        || (state_ptr != 0 && live_engines.iter().any(|e| !st.bound_state_engines.contains(e)));
    if need_state_rebind && !live_engines.is_empty() {
        let mut bound = HashSet::new();
        for &ek in &live_engines {
            if set_engine_ctx_obj(api, ek as *mut c_void, "captifyState", state_ptr as *mut c_void) {
                if state_ptr != 0 {
                    bound.insert(ek);
                }
            }
        }
        st.bound_state_ptr = state_ptr;
        st.bound_state_engines = bound;
    } else if state_ptr == 0 && st.bound_state_ptr != 0 {
        st.bound_state_ptr = 0;
        st.bound_state_engines.clear();
    }

    if st.ticks % 10 == 0 {
        let tsig = caption_tpl::templates_dir_sig(&st.base_dir);
        if tsig != st.last_tpl_dir_sig {
            st.last_tpl_dir_sig = tsig;
            st.tpl_list_json = caption_tpl::list_templates_json(&st.base_dir);
            st.tpl_rev = st.tpl_rev.wrapping_add(1);
        }
    }

    if let Some((pid, code)) = st.pending_js_run.take() {
        let target_key = st
            .injected_bars
            .iter()
            .find(|(_, b)| b.is_editor)
            .or_else(|| st.injected_bars.iter().find(|(_, b)| !b.is_settings && !b.is_export))
            .map(|(k, _)| *k);
        if let Some(tk) = target_key {
            if let Some(bar) = st.injected_bars.get_mut(&tk) {
                let b_obj = bar.item_ptr as *mut c_void;
                let cur_seq = get_prop_int(api, b_obj, b"pluginExecSeq\0");
                let next_seq = cur_seq + 1;
                set_prop_str(api, b_obj, b"pluginExecCode\0", &code);
                set_prop_int(api, b_obj, b"pluginExecSeq\0", next_seq);
                st.pending_js_wait = Some((tk, pid.clone(), next_seq));
                st.settings_status = format!("Ran {}.js", pid);
            }
        } else {
            st.settings_status = format!("No window open for {}.js", pid);
        }
    }

    if let Some((tk, pid, _seq)) = st.pending_js_wait.clone() {
        if let Some(bar) = st.injected_bars.get(&tk) {
            let b_obj = bar.item_ptr as *mut c_void;
            let res_s = get_prop_str(api, b_obj, b"pluginExecResult\0");
            if !res_s.is_empty() {
                cce_log(&st.base_dir, &format!("JS plugin {}: {}", pid, res_s));
                st.settings_status = format!("{}.js -> {}", pid, res_s);
                st.data_rev = st.data_rev.wrapping_add(1);
                st.pending_js_wait = None;
            }
        } else {
            st.pending_js_wait = None;
        }
    }

    let load_bundle = st.plugin_load_bundle.clone();
    let load_seq = st.plugin_load_seq;
    let pref_title = editor_win_info.as_ref().map(|(_, _, t)| t.as_str()).unwrap_or("");
    let ctx_json = build_plugin_ctx_json(&st, pref_title);
    let bar_keys: Vec<usize> = st
        .injected_bars
        .iter()
        .filter(|(_, b)| !b.is_settings && !b.is_export)
        .map(|(k, _)| *k)
        .collect();
    let mut bridge_batches = Vec::new();
    for bk in &bar_keys {
        if let Some(bar) = st.injected_bars.get_mut(bk) {
            let b_obj = bar.item_ptr as *mut c_void;
            if bar.last_ctx_sig != ctx_json {
                set_prop_str(api, b_obj, b"pluginCtxJson\0", &ctx_json);
                bar.last_ctx_sig = ctx_json.clone();
            }
            let cur_ls = get_prop_int(api, b_obj, b"pluginLoadSeq\0");
            if cur_ls < load_seq {
                set_prop_str(api, b_obj, b"pluginLoadBundle\0", &load_bundle);
                set_prop_int(api, b_obj, b"pluginLoadSeq\0", load_seq);
            }
            let bseq = get_prop_int(api, b_obj, b"pluginBridgeSeq\0");
            if bseq > bar.last_bridge_seq {
                let bj = get_prop_str(api, b_obj, b"pluginBridgeJson\0");
                bar.last_bridge_seq = bseq;
                set_prop_int(api, b_obj, b"pluginBridgeAck\0", bseq);
                if !bj.is_empty() && bj != "[]" {
                    bridge_batches.push(bj);
                }
            }
        }
    }
    for bj in bridge_batches {
        exec_js_bridge_ops(&mut st, &bj);
    }
    if st.js_effects_dirty {
        st.js_effects_dirty = false;
        rebuild_active_effects(&mut st);
        st.theme_rev = st.theme_rev.wrapping_add(1);
        apply_lv_colors(api, &mut st);
    }

    let had_set_actions = !pending_set_actions.is_empty();
    for act in pending_set_actions {
        handle_settings_action(&mut st, &act);
    }
    for (proj_title, req_s) in pending_tpl_reqs {
        handle_caption_tpl_req(&mut st, &proj_title, &req_s);
    }
    if had_set_actions {
        let s_keys: Vec<usize> = st.injected_bars.iter().filter(|(_, b)| b.is_settings).map(|(k, _)| *k).collect();
        for sk in s_keys {
            if let Some(mut bar) = st.injected_bars.remove(&sk) {
                push_settings_data(api, &mut bar, &st);
                st.injected_bars.insert(sk, bar);
            }
        }
    }

    if let Some((wk, wid, is_ed)) = clicked_captify {
        st.want_open_captify_tab = true;
        if settings_hwnd != 0 {
            ShowWindow(settings_hwnd as isize, 5);
            SetForegroundWindow(settings_hwnd as isize);
        } else if is_ed {
            if let Some(bar) = st.injected_bars.get_mut(&wk) {
                let _ = invoke_qml_cmd(api, bar, "settings");
            }
        } else {
            let mut rc = [0i32; 4];
            GetClientRect(wid as isize, &mut rc);
            let gx = (rc[2] - 145).max(100) as isize;
            let lp = (25isize << 16) | gx;
            PostMessageW(wid as isize, 0x0200, 0, lp);
            PostMessageW(wid as isize, 0x0201, 1, lp);
            PostMessageW(wid as isize, 0x0202, 0, lp);
        }
    }

    let export_req_opt = if let Some((wk, ew, tl, json_s)) = pending_editor_export {
        Some((wk, ew, tl, Some(json_s)))
    } else if triggered_from_export {
        editor_win_info.clone().map(|(wk, ew, tl)| (wk, ew, tl, export_win_payload))
    } else {
        None
    };

    if let Some((wk, ew, tl, json_opt)) = export_req_opt {
        let payload = json_opt
            .as_deref()
            .filter(|s| !s.is_empty())
            .inspect(|s| cce_log(&st.base_dir, &format!("CCE export payload: {}", s)))
            .and_then(|s| serde_json::from_str::<ExportReqPayload>(s).ok())
            .unwrap_or_default();
        if !payload.out_dir.trim().is_empty() {
            st.cfg.decrypt_out_dir = payload.out_dir.trim().to_string();
        }
        if !payload.res.trim().is_empty() {
            st.cfg.decrypt_default_res = payload.res.trim().to_string();
        }
        if !payload.bitrate.trim().is_empty() {
            st.cfg.decrypt_default_bitrate = payload.bitrate.trim().to_string();
        }
        if !payload.fps.trim().is_empty() {
            st.cfg.decrypt_default_fps = payload.fps.trim().to_string();
        }
        if !payload.format.trim().is_empty() {
            st.cfg.decrypt_default_format = payload.format.trim().to_string();
        }
        if !payload.codec.trim().is_empty() {
            st.cfg.decrypt_default_codec = payload.codec.trim().to_string();
        }
        if !payload.colorspace.trim().is_empty() {
            st.cfg.decrypt_default_colorspace = payload.colorspace.trim().to_string();
        }
        if let Some(au) = payload.auto_uncompound {
            st.cfg.cce_auto_uncompound = au;
        }
        if let Some(oe) = payload.open_explorer {
            st.cfg.decrypt_open_explorer = oe;
        }
        save_cfg(&st.base_dir, &st.cfg);
        st.cfg_sig = 0;
        st.data_rev = st.data_rev.wrapping_add(1);
        clicked_cce = Some((
            wk,
            ew,
            tl,
            CceStartOpts {
                delay_focus: true,
                custom_title: payload.title,
                export_format: payload.format,
                export_codec: payload.codec,
                export_colorspace: payload.colorspace,
                export_video: payload.export_video.unwrap_or(true),
                export_audio: payload.export_audio.unwrap_or(false),
                audio_format: payload.audio_format,
                export_gif: payload.export_gif.unwrap_or(false),
                gif_res: payload.gif_res,
            },
        ));
    }

    let trig_p = st.base_dir.join("runtime").join("cce_trigger.txt");
    let t_sig = file_sig(&trig_p);
    if t_sig != 0 && t_sig != st.last_trigger_sig {
        st.last_trigger_sig = t_sig;
        let _ = fs::remove_file(&trig_p);
        if let Some((wk, ew, tl)) = editor_win_info.clone() {
            clicked_cce = Some((wk, ew, tl, CceStartOpts::default()));
        }
    }

    if let Some((wk, ew, tl, opts)) = clicked_cce {
        start_cce_pipeline(api, &mut st, wk, ew, &tl, opts);
    } else {
        step_cce_machine(api, &mut st);
    }

    if has_export_win && st.cur_interval != 120 {
        st.cur_interval = 120;
        KillTimer(hwnd, id);
        SetTimer(hwnd, id, 120, Some(on_tick));
    }

    if main_hwnd != 0 || settings_hwnd != 0 || scanned_cnt > 0 {
        let now_s = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        if now_s != st.last_state_write || cfg_changed {
            st.last_state_write = now_s;
            let qv = CStr::from_ptr((api.fn_qver)()).to_string_lossy().into_owned();
            let state_p = st.base_dir.join("runtime").join("live_state.txt");
            let _ = fs::create_dir_all(st.base_dir.join("runtime"));
            let body = format!(
                "ts={}\npid={}\nqt={}\nmain_hwnd={}\nsettings_hwnd={}\nscanned={}\nthemed={}\nlv_themed={}\ntheme={}\ninjected={}\ncce_status={}\nhome_theme={}\n",
                now_s,
                std::process::id(),
                qv,
                main_hwnd,
                settings_hwnd,
                scanned_cnt,
                st.total_themed,
                st.lv_themed,
                st.cfg.active_theme,
                st.injected_bars.len(),
                st.cce.label,
                home_status
            );
            let _ = fs::write(&state_p, body);
        }
    }
}

#[no_mangle]
pub extern "C" fn qt_plugin_query_metadata() -> *const u8 {
    QT_PLUGIN_META.as_ptr()
}

#[no_mangle]
pub extern "C" fn qt_plugin_instance() -> *mut c_void {
    let base_dir = detect_base_dir();
    let initial_tpls = caption_tpl::list_templates_json(&base_dir);
    let initial_tpl_sig = caption_tpl::templates_dir_sig(&base_dir);
    let _ = RT.set(Mutex::new(RuntimeState {
        base_dir,
        api: None,
        lv_inited: false,
        lv_slots: Vec::new(),
        lv_themed: 0,
        lv_applied_rgb: HashSet::new(),
        theme_rgb_to_orig: HashMap::new(),
        cfg_sig: 0,
        cfg: CaptifyCfg::default(),
        theme: ThemeData::default(),
        extra_colors: HashMap::new(),
        hide_classes: Vec::new(),
        js_extra_colors: HashMap::new(),
        js_hide_classes: Vec::new(),
        js_cce_enabled: None,
        js_p4f_visuals: None,
        js_caption_tpl_enabled: None,
        js_effects_dirty: false,
        last_plugin_bundle_sig: 0,
        update_available_ver: String::new(),
        update_slot: Arc::new(Mutex::new(None)),
        update_check_started: false,
        tpl_list_json: initial_tpls,
        tpl_status: String::new(),
        tpl_rev: 1,
        bound_hook_ptr: 0,
        bound_hook_engines: HashSet::new(),
        bound_state_ptr: 0,
        bound_state_engines: HashSet::new(),
        last_tpl_dir_sig: initial_tpl_sig,
        meta_color_props: HashMap::new(),
        win_caches: HashMap::new(),
        orig_win_color: HashMap::new(),
        applied_opacity: HashMap::new(),
        theme_rev: 1,
        data_rev: 1,
        settings_status: "Ready".into(),
        want_open_captify_tab: false,
        bg_result: Arc::new(Mutex::new(None)),
        cache_mb_slot: Arc::new(Mutex::new(None)),
        cache_mb: 0,
        cache_scan_started: false,
        total_themed: 0,
        cur_interval: 400,
        ticks: 0,
        last_state_write: 0,
        injected_bars: HashMap::new(),
        prev_alive_wins: HashSet::new(),
        home_dwm_done: HashSet::new(),
        hooked_engines: HashSet::new(),
        cce: CceJob::default(),
        last_trigger_sig: 0,
        pending_js_run: None,
        pending_js_wait: None,
        plugin_load_seq: 0,
        plugin_load_bundle: "[]".into(),
    }));
    unsafe {
        let cls: Vec<u16> = "STATIC\0".encode_utf16().collect();
        let hwnd = CreateWindowExW(0, cls.as_ptr(), null(), 0, 0, 0, 0, 0, -3, 0, 0, null_mut());
        SetTimer(hwnd, 77, 400, Some(on_tick));
    }
    null_mut()
}

#[no_mangle]
pub extern "system" fn DllMain(hmod: *mut c_void, reason: u32, _res: *mut c_void) -> i32 {
    if reason == 1 {
        unsafe {
            SELF_MODULE = hmod;
        }
    }
    1
}
