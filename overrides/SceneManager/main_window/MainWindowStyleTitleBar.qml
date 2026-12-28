import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import QtQuick.Window
import Qt5Compat.GraphicalEffects
import AboutDialog
import GeneralBiz
import Export
import Feedback
import FusionUI
import HelpDialog
import HomeScene
import SceneManager
import Player
import Purchase
import Update
import UserAccountCancellation

import VECreator
import WebReview
import TemplatePublish
import GeneralBizUI
import account_service
import PopupWndMgr
import FunctionPanel
import VipBiz

Rectangle {
    id: root

    property string buttonTitle: i18n.tr("pc_export")
    property int clickCounts: 0
    required property var helper
    property string infoTitle: viewModel.infoTitle
    property bool initAccountMenu: false
    readonly property int layoutItemX: layoutItem.x
    property string mainTitle: viewModel.mainTitle
    property Window mainWindow: root.Window.window
    property int maxDraftNameCount: 50
    readonly property int messageButtonX: messageButton.parent.mapToItem(root, messageButton.x + messageButton.width * 0.5, messageButton.y).x
    property bool messageGuideVisible: false
    readonly property int minWidth: (width - messageButton.x) * 2 + mainText.width
    property string panelTitle: "CookiCut"
    property bool showVipFeatures: VipPurchaseSettings.enable && viewModel.showVipButton && !capTitleHook.p4fVisuals

    property bool agentHubWindowCanvasMode: false
    property bool agentHubWindowEditorActive: false
    property bool agentHubWindowSingleSessionMode: false
    property bool agentHubWindowHostModeSwitchPending: false
    property bool agentHubWindowWorkspaceNavigationDisabled: false
    property bool agentHubWindowPresentationReady: false
    property bool agentHubWindowNavigationLaunch: false
    property string agentHubWindowWorkspaceSurface: "preview"
    property bool agentHubWindowTimelineOnly: false
    property real agentHubWindowDockWidth: 0

    readonly property bool timelineActionsVisible: !(agentHubWindowEditorActive
                                                      && agentHubWindowCanvasMode)
    readonly property bool agentHubProjectToggleVisible: agentHubWindowEditorActive
                                                         && !agentHubWindowSingleSessionMode
                                                         && agentHubWindowPresentationReady
                                                         && agentHubWindowWorkspaceSurface !== "landing"
    readonly property bool agentHubNavigationVisible: agentHubWindowEditorActive
                                                       && (agentHubWindowPresentationReady
                                                           || agentHubWindowNavigationLaunch)
                                                       && (agentHubWindowTimelineOnly
                                                           || agentHubWindowWorkspaceSurface !== "landing"
                                                           || !agentHubWindowCanvasMode)
    readonly property string agentHubActiveNavigation: !agentHubWindowCanvasMode
                                                        ? "timeline"
                                                        : agentHubWindowWorkspaceSurface === "canvas"
                                                            ? "canvas" : "preview"
    readonly property MainWindowStyleTitleBarViewModel viewModel: MainWindowStyleTitleBarViewModel {}
    property bool vipIconViewed: viewModel.vipIconViewed
    property bool vipRightsShow: false
    property bool agentHubCreditRewardActive: false

    property bool isEnterpriseEdition: viewModel.isEnterpriseEdition

    property int copyrightCount: viewModel.copyrightsCnt

    property TemplatePublishEntranceViewModel publishViewModel : TemplatePublishEntranceViewModel{
        enterFrom: "draft_page"
    }

    signal mousePositionChanged
    signal mousePressedChanged(var pressed)
    signal vipUseGuideViewed
    signal returnBtnClicked

    Item {
        id: capTitleHook
        objectName: "CaptifyTitleHook"
        visible: false

        property int captifyClicks: 0
        property int cceClicks: 0
        property int updateClicks: 0
        property string updateVer: ""
        property string tplListJson: "[]"
        property string tplStatus: ""
        property int tplListRev: 0
        property int tplReqSeq: 0
        property string tplReqJson: ""
        property int openSaveTplSeq: 0
        property string btnLabel: "Captify"
        property string cceLabel: "P4F Export"
        property bool cceBusy: false
        property bool showMainBtn: true
        property bool cceEnabled: true
        property bool p4fVisuals: true
        property bool captionTplEnabled: false
        property bool themeEnabled: false
        property string cceSummary: "60 FPS • 1080p • E:\\Downloads"
        property string cceOutDir: "E:\\Downloads"
        property string cceRes: "1080p"
        property string cceBitrate: "good"
        property string cceFps: "60"
        property string cceFormat: "mp4"
        property string cceCodec: "h264"
        property string cceColorSpace: "rec709"
        property bool cceAutoUncompound: true
        property bool cceOpenExplorer: true
        property string projCoverUrl: ""
        property int projDurationSec: 0
        property int cfgSyncSeq: 0
        property int browseSeq: 0
        property int cceExportSeq: 0
        property string cceExportJson: ""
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
        property string themeBg: "#1e1e2e"
        property string themeSurface: "#26263a"
        property string themeCard: "#313244"
        property string accentHex: "#cba6f7"
        property string themeText: "#cdd6f4"
        property color accCol: accentHex
        property color cardCol: themeCard
        property color txtCol: themeText
        readonly property color accInk: {
            var l = 0.299 * accCol.r + 0.587 * accCol.g + 0.114 * accCol.b
            return l > 0.58 ? "#111116" : "#f8f8fc"
        }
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
            if (low === "settings") {
                try {
                    LVWindowManager.showGlobalSettingsWindow("navigation_bar")
                    lastCmdResult = "ok:settings"
                    return true
                } catch (es) {}
            }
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
                root: root,
                window: root.Window.window,
                paths: ctx.paths || {},
                project: ctx.project || {},
                cmd: function(n) { return capTitleHook.runCapCutCmd(n) },
                find: function(m) { return capTitleHook.findItems(m) },
                openExportDialog: function() { root.openCapExportMenu("plugin") },
                exportCce: function() { root.openCapExportMenu("plugin") },
                log: function(m) {
                    capTitleHook.pluginExecResult = "ok:" + m
                    capTitleHook.pushBridge({ op: "log", msg: "" + m })
                },
                hideClass: function(cls) {
                    capTitleHook.pushBridge({ op: "hide_class", cls: "" + cls })
                },
                mapColor: function(from, to) {
                    capTitleHook.pushBridge({ op: "map_color", from: "" + from, to: "" + to })
                },
                mapColors: function(obj) {
                    capTitleHook.pushBridge({ op: "map_colors", map: obj || {} })
                },
                openFolder: function(p) {
                    capTitleHook.pushBridge({ op: "open_folder", path: "" + p })
                },
                mkdir: function(p) {
                    capTitleHook.pushBridge({ op: "mkdir", path: "" + p })
                },
                exec: function(prog, args) {
                    capTitleHook.pushBridge({ op: "exec", prog: "" + prog, args: args || [] })
                },
                triggerCce: function(opts) {
                    capTitleHook.pushBridge({ op: "trigger_cce", opts: opts || {} })
                },
                setExportInterceptor: function(enabled) {
                    capTitleHook.pushBridge({ op: "set_cce_enabled", enabled: !!enabled })
                },
                setP4fVisuals: function(enabled) {
                    capTitleHook.pushBridge({ op: "set_p4f_visuals", enabled: !!enabled })
                },
                setCaptionTemplates: function(enabled) {
                    capTitleHook.pushBridge({ op: "set_caption_tpl_enabled", enabled: !!enabled })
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
                capTitleHook.pushBridge({ op: "log", msg: "JS error: " + e })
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
                            capTitleHook.pushBridge({ op: "log", msg: "JS unload error (" + oldId + "): " + eu })
                        }
                    }
                }
                if (anyRemovedOrChanged) {
                    capTitleHook.pushBridge({ op: "reset_js_effects" })
                    var fresh = {}
                    for (var ri = 0; ri < list.length; ri++) {
                        var rp = list[ri]
                        if (!rp || !rp.id || !rp.code) continue
                        fresh[rp.id] = { sig: rp.sig || 0, code: rp.code }
                        try {
                            var rfn = new Function("api", rp.code + "\nif (typeof plugin !== 'undefined' && typeof plugin.onLoad === 'function') { return plugin.onLoad(api); }")
                            rfn(api)
                        } catch (er) {
                            capTitleHook.pushBridge({ op: "log", msg: "JS load error (" + rp.id + "): " + er })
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
                            capTitleHook.pushBridge({ op: "log", msg: "JS load error (" + p.id + "): " + e1 })
                        }
                    }
                    loadedPlugins = merged
                }
            } catch (e) {
                capTitleHook.pushBridge({ op: "log", msg: "JS bundle error: " + e })
            }
        }
    }

    property var capExportDlg: null
    property string capExportOpenSrc: "click"

    function openCapExportMenu(src) {
        if (!capTitleHook.cceEnabled) {
            root.viewModel.openExportWindow(src)
            return
        }
        root.capExportOpenSrc = src
        if (!root.capExportDlg) {
            root.capExportDlg = capExportDlgComp.createObject(null)
        }
        if (root.capExportDlg) {
            root.capExportDlg.syncFromHook()
            root.capExportDlg.transientParent = root.Window.window
            root.capExportDlg.showInCenterOf(root.Window.window)
            root.capExportDlg.requestActivate()
        }
    }

    Component {
        id: capExportDlgComp

        LVModalDialog {
            id: capExpDlg
            objectName: "CaptifyExportDialog"
            fixedWidth: 720
            fixedHeight: 612
            interceptClose: false
            title: "Export-" + (root.mainTitle && root.mainTitle.length > 0 ? root.mainTitle : "video")
            defaultColor: capTitleHook.themeBg
            modality: Qt.WindowModal

            property string expTitle: ""
            property string expOutDir: "E:\\Downloads"
            property string expRes: "1080p"
            property string expBitrate: "good"
            property string expCustomKbps: "12000"
            property string expCodec: "h264"
            property string expFormat: "mp4"
            property string expFps: "60"
            property string expColorSpace: "rec709"
            property bool expVideoOn: true
            property bool expAudioOn: false
            property bool audioExpanded: false
            property string expAudioFmt: "mp3"
            property bool expGifOn: false
            property bool gifExpanded: false
            property string expGifRes: "240p"
            property bool expAutoUncompound: true
            property bool expOpenExplorer: true
            property bool videoExpanded: true

            property string ddField: ""
            property var ddOptions: []
            property string ddSelected: ""
            property bool ddOpen: false
            property real ddX: 0
            property real ddY: 0
            property real ddW: 200

            readonly property var resItems: [
                { lbl: "480P", val: "480p" },
                { lbl: "720P", val: "720p" },
                { lbl: "1080P", val: "1080p" },
                { lbl: "2K", val: "2k" },
                { lbl: "4K", val: "4k" },
                { lbl: "8K", val: "8k" },
                { lbl: "Original", val: "original" }
            ]
            readonly property var brItems: [
                { lbl: "Lower", val: "low" },
                { lbl: "Recommended", val: "good" },
                { lbl: "Higher", val: "high" },
                { lbl: "Same as source", val: "same" },
                { lbl: "Customized", val: "custom" }
            ]
            readonly property var codecItems: [
                { lbl: "H.264", val: "h264" },
                { lbl: "HEVC", val: "hevc" },
                { lbl: "AV1", val: "av1" },
                { lbl: "ProRes 422 LT", val: "prores_lt" },
                { lbl: "ProRes 422", val: "prores_422" },
                { lbl: "ProRes 422 HQ", val: "prores_hq" },
                { lbl: "ProRes 4444", val: "prores_4444" },
                { lbl: "VP9", val: "vp9" }
            ]
            readonly property var fmtItems: [
                { lbl: "mp4", val: "mp4" },
                { lbl: "mov", val: "mov" },
                { lbl: "mkv", val: "mkv" },
                { lbl: "webm", val: "webm" }
            ]
            readonly property var fpsItems: [
                { lbl: "24fps", val: "24" },
                { lbl: "25fps", val: "25" },
                { lbl: "30fps", val: "30" },
                { lbl: "50fps", val: "50" },
                { lbl: "60fps", val: "60" },
                { lbl: "120fps", val: "120" },
                { lbl: "Original", val: "0" }
            ]
            readonly property var csItems: [
                { lbl: "Rec. 709 SDR", val: "rec709" },
                { lbl: "Rec. 2020 HLG", val: "hlg" },
                { lbl: "Rec. 2020 PQ", val: "pq" }
            ]
            readonly property var audioFmtItems: [
                { lbl: "MP3", val: "mp3" },
                { lbl: "WAV", val: "wav" },
                { lbl: "AAC", val: "aac" },
                { lbl: "FLAC", val: "flac" }
            ]
            readonly property var gifResItems: [
                { lbl: "240P", val: "240p" },
                { lbl: "320P", val: "320p" },
                { lbl: "480P", val: "480p" },
                { lbl: "640P", val: "640p" }
            ]

            function labelFor(list, val, fallback) {
                for (var i = 0; i < list.length; i++) {
                    if (list[i].val === val) return list[i].lbl
                }
                return fallback
            }

            function formatDuration(s) {
                var sec = Math.max(0, Math.floor(s || 0))
                if (sec < 60) return sec + "s"
                var m = Math.floor(sec / 60)
                var r = sec % 60
                return m + "m " + r + "s"
            }

            function estimateSizeMb(res, br, customKbps, fps, codec, fmt, vidOn, audOn, audFmt, gifOn, gifRes, durSec) {
                var dur = Math.max(1, durSec || 1)
                var totalMb = 0.0
                if (vidOn) {
                    var vMbps = 10.0
                    var aMbps = 0.192
                    if (codec && codec.indexOf("prores") === 0) {
                        var prBase = 147.0
                        if (codec === "prores_lt") prBase = 102.0
                        else if (codec === "prores_hq") prBase = 220.0
                        else if (codec === "prores_4444") prBase = 330.0
                        var areaScale = 1.0
                        if (res === "480p") areaScale = 0.20
                        else if (res === "720p") areaScale = 0.44
                        else if (res === "2k") areaScale = 1.78
                        else if (res === "4k") areaScale = 4.0
                        else if (res === "8k") areaScale = 16.0
                        var fpsNum = (fps === "0") ? 30 : (parseInt(fps, 10) || 30)
                        var fpsScale = fpsNum / 30.0
                        vMbps = prBase * areaScale * fpsScale * 0.95
                        aMbps = 1.411
                    } else {
                        var base = 10.0
                        if (res === "480p") base = 2.2
                        else if (res === "720p") base = 5.0
                        else if (res === "2k") base = 18.0
                        else if (res === "4k") base = 32.0
                        else if (res === "8k") base = 64.0
                        var fNum = (fps === "0") ? 30 : (parseInt(fps, 10) || 30)
                        var fpsM = 1.0
                        if (fNum <= 24) fpsM = 0.88
                        else if (fNum <= 25) fpsM = 0.92
                        else if (fNum <= 30) fpsM = 1.0
                        else if (fNum <= 50) fpsM = 1.28
                        else if (fNum <= 60) fpsM = 1.40
                        else fpsM = 1.95
                        var codecM = 1.0
                        if (codec === "hevc") codecM = 0.72
                        else if (codec === "av1") codecM = 0.58
                        else if (codec === "vp9") codecM = 0.75
                        if (br === "custom") {
                            var kb = parseInt(customKbps, 10)
                            vMbps = ((!isNaN(kb) && kb > 0) ? (kb / 1000.0) : 10.0) * 0.95
                        } else if (br === "same") {
                            var sm = 1.0
                            if (res === "480p") sm = 0.5
                            else if (res === "720p") sm = 0.75
                            else if (res === "2k") sm = 1.5
                            else if (res === "4k") sm = 2.4
                            else if (res === "8k") sm = 4.5
                            vMbps = 6.0 * sm
                        } else if (br === "low" || br === "6M") {
                            vMbps = base * 0.55 * fpsM * codecM * 0.72
                        } else if (br === "high" || br === "25M") {
                            vMbps = base * 1.65 * fpsM * codecM * 0.72
                        } else {
                            vMbps = base * 1.00 * fpsM * codecM * 0.72
                        }
                    }
                    totalMb += (dur * (vMbps + aMbps)) / 8.0
                }
                if (audOn) {
                    var audMbps = 0.256
                    if (audFmt === "wav") audMbps = 1.411
                    else if (audFmt === "flac") audMbps = 0.90
                    else if (audFmt === "aac") audMbps = 0.192
                    totalMb += (dur * audMbps) / 8.0
                }
                if (gifOn) {
                    var gifMbPerSec = 0.11
                    if (gifRes === "640p") gifMbPerSec = 0.55
                    else if (gifRes === "480p") gifMbPerSec = 0.34
                    else if (gifRes === "320p") gifMbPerSec = 0.18
                    totalMb += dur * gifMbPerSec
                }
                if (totalMb < 0.05) return "about 0 MB"
                if (totalMb < 1.0) return "about " + Math.max(10, Math.round(totalMb * 1024)) + " KB"
                if (totalMb < 10.0) return "about " + totalMb.toFixed(1) + " MB"
                if (totalMb >= 1024.0) return "about " + (totalMb / 1024.0).toFixed(2) + " GB"
                return "about " + Math.round(totalMb) + " MB"
            }

            function fullExportPath() {
                var d = (expOutDir || "E:\\Downloads").replace(/\\/g, "/").replace(/\/+$/, "")
                var nm = (expTitle && expTitle.length > 0 ? expTitle : "video")
                var ext = "mp4"
                if (expVideoOn) ext = (expFormat || "mp4")
                else if (expAudioOn) ext = (expAudioFmt || "mp3")
                else if (expGifOn) ext = "gif"
                return d + "/" + nm + "." + ext
            }

            function openDropdown(field, options, currentVal, anchorItem) {
                if (ddOpen && ddField === field) {
                    ddOpen = false
                    return
                }
                ddField = field
                ddOptions = options
                ddSelected = currentVal
                var pt = anchorItem.mapToItem(expRoot, 0, anchorItem.height)
                ddW = anchorItem.width
                ddX = pt.x
                var estH = Math.min(options.length * 28 + 8, 232)
                if (pt.y + estH + 4 > capExpDlg.fixedHeight - 54) {
                    ddY = Math.max(expTitleBar.height + 4, pt.y - anchorItem.height - estH - 4)
                } else {
                    ddY = pt.y + 4
                }
                ddOpen = true
            }

            function selectDropdownValue(val) {
                if (ddField === "res") expRes = val
                else if (ddField === "br") expBitrate = val
                else if (ddField === "codec") {
                    expCodec = val
                    if (val.indexOf("prores") === 0) expFormat = "mov"
                    else if ((val === "h264" || val === "hevc") && expFormat === "webm") expFormat = "mp4"
                    else if (val === "vp9" && expFormat === "mov") expFormat = "webm"
                } else if (ddField === "fmt") {
                    expFormat = val
                    if (val === "webm" && expCodec !== "vp9" && expCodec !== "av1") expCodec = "vp9"
                    else if (val !== "mov" && expCodec.indexOf("prores") === 0) expCodec = "h264"
                } else if (ddField === "fps") expFps = val
                else if (ddField === "cs") expColorSpace = val
                else if (ddField === "audfmt") expAudioFmt = val
                else if (ddField === "gifres") expGifRes = val
                ddOpen = false
            }

            function syncFromHook() {
                ddOpen = false
                expTitle = root.mainTitle && root.mainTitle.length > 0 ? root.mainTitle : "video"
                titleInput.text = expTitle
                expOutDir = capTitleHook.cceOutDir && capTitleHook.cceOutDir.length > 0 ? capTitleHook.cceOutDir : "E:\\Downloads"
                expRes = capTitleHook.cceRes && capTitleHook.cceRes.length > 0 ? capTitleHook.cceRes : "1080p"
                var br = capTitleHook.cceBitrate && capTitleHook.cceBitrate.length > 0 ? capTitleHook.cceBitrate : "good"
                if (br === "6M") expBitrate = "low"
                else if (br === "25M") expBitrate = "high"
                else if (br === "low" || br === "good" || br === "high" || br === "same") expBitrate = br
                else {
                    expBitrate = "custom"
                    var bm = br.match(/(\d+)/)
                    if (bm) expCustomKbps = br.toLowerCase().endsWith("m") ? ("" + (parseInt(bm[1], 10) * 1000)) : bm[1]
                }
                customKbpsInput.text = expCustomKbps
                expFps = capTitleHook.cceFps && capTitleHook.cceFps.length > 0 ? capTitleHook.cceFps : "60"
                expFormat = capTitleHook.cceFormat && capTitleHook.cceFormat.length > 0 ? capTitleHook.cceFormat : "mp4"
                expCodec = capTitleHook.cceCodec && capTitleHook.cceCodec.length > 0 ? capTitleHook.cceCodec : "h264"
                expColorSpace = capTitleHook.cceColorSpace && capTitleHook.cceColorSpace.length > 0 ? capTitleHook.cceColorSpace : "rec709"
                expVideoOn = true
                expAudioOn = false
                audioExpanded = false
                expGifOn = false
                gifExpanded = false
                expAutoUncompound = capTitleHook.cceAutoUncompound
                expOpenExplorer = capTitleHook.cceOpenExplorer
            }

            function runCceExport() {
                if (!expVideoOn && !expAudioOn && !expGifOn) return
                var finalBr = expBitrate
                if (expBitrate === "custom") {
                    var kv = parseInt(expCustomKbps, 10)
                    if (isNaN(kv) || kv < 1000) kv = 1000
                    finalBr = kv + "k"
                }
                var payload = {
                    title: capExpDlg.expTitle,
                    out_dir: capExpDlg.expOutDir,
                    res: capExpDlg.expRes,
                    bitrate: finalBr,
                    fps: capExpDlg.expFps,
                    format: capExpDlg.expFormat,
                    codec: capExpDlg.expCodec,
                    colorspace: capExpDlg.expColorSpace,
                    export_video: capExpDlg.expVideoOn,
                    export_audio: capExpDlg.expAudioOn,
                    audio_format: capExpDlg.expAudioFmt,
                    export_gif: capExpDlg.expGifOn,
                    gif_res: capExpDlg.expGifRes,
                    auto_uncompound: capExpDlg.expAutoUncompound,
                    open_explorer: capExpDlg.expOpenExplorer
                }
                capTitleHook.cceExportJson = JSON.stringify(payload)
                capTitleHook.cceExportSeq = capTitleHook.cceExportSeq + 1
                capExpDlg.close()
            }

            Connections {
                target: capTitleHook
                function onCfgSyncSeqChanged() {
                    if (capTitleHook.cceOutDir && capTitleHook.cceOutDir.length > 0) {
                        capExpDlg.expOutDir = capTitleHook.cceOutDir
                    }
                }
            }

            LVModalDialog.TitleBar {
                id: expTitleBar
            }

            Item {
                id: expRoot
                anchors.fill: parent

                Rectangle {
                    id: expTopLine
                    anchors.left: parent.left
                    anchors.right: parent.right
                    anchors.top: parent.top
                    anchors.topMargin: expTitleBar.height
                    height: 1
                    color: Qt.rgba(1, 1, 1, 0.06)
                }

                Item {
                    id: leftZone
                    anchors.left: parent.left
                    anchors.top: expTopLine.bottom
                    anchors.bottom: expBottomLine.top
                    width: 332

                    Item {
                        id: coverFrame
                        readonly property bool isLandscape: coverImg.status === Image.Ready && coverImg.sourceSize.width > coverImg.sourceSize.height
                        width: isLandscape ? 268 : 178
                        height: isLandscape ? 151 : 316
                        x: Math.round((leftZone.width - width) / 2)
                        y: isLandscape ? Math.round((leftZone.height - height) / 2) - 40 : 24

                        Image {
                            id: coverImg
                            anchors.fill: parent
                            source: capTitleHook.projCoverUrl
                            fillMode: Image.PreserveAspectCrop
                            asynchronous: true
                            cache: false
                            visible: status === Image.Ready
                            layer.enabled: status === Image.Ready
                            layer.effect: OpacityMask {
                                maskSource: Rectangle {
                                    width: coverFrame.width
                                    height: coverFrame.height
                                    radius: 8
                                }
                            }
                        }

                        Rectangle {
                            anchors.fill: parent
                            radius: 8
                            visible: coverImg.status !== Image.Ready
                            color: capTitleHook.themeSurface
                            border.width: 1
                            border.color: Qt.rgba(1, 1, 1, 0.07)

                            Column {
                                anchors.centerIn: parent
                                width: parent.width - 24
                                spacing: 8

                                Image {
                                    anchors.horizontalCenter: parent.horizontalCenter
                                    width: 28
                                    height: 28
                                    source: "qrc:/Export/resources/video.svg"
                                    sourceSize: Qt.size(56, 56)
                                    opacity: 0.72
                                }

                                Text {
                                    width: parent.width
                                    horizontalAlignment: Text.AlignHCenter
                                    text: capExpDlg.expTitle.length > 0 ? capExpDlg.expTitle : (root.mainTitle || "video")
                                    color: Qt.rgba(capTitleHook.txtCol.r, capTitleHook.txtCol.g, capTitleHook.txtCol.b, 0.78)
                                    font.pixelSize: 12
                                    elide: Text.ElideMiddle
                                }
                            }
                        }

                        Rectangle {
                            anchors.left: parent.left
                            anchors.top: parent.top
                            anchors.margins: 8
                            height: 24
                            width: editLbl.implicitWidth + 16
                            radius: 4
                            color: Qt.rgba(0, 0, 0, 0.55)
                            visible: coverImg.status === Image.Ready

                            Text {
                                id: editLbl
                                anchors.centerIn: parent
                                text: "P4F Export"
                                color: "#f4f4f8"
                                font.pixelSize: 11
                            }
                        }
                    }
                }

                Item {
                    id: rightZone
                    anchors.left: leftZone.right
                    anchors.leftMargin: 24
                    anchors.right: parent.right
                    anchors.rightMargin: 16
                    anchors.top: expTopLine.bottom
                    anchors.topMargin: 18
                    anchors.bottom: expBottomLine.top
                    anchors.bottomMargin: 10

                    MouseArea {
                        anchors.fill: parent
                        onPressed: function(mouse) {
                            rightZone.forceActiveFocus()
                            mouse.accepted = false
                        }
                    }

                    Column {
                        id: fileBlock
                        anchors.left: parent.left
                        anchors.right: parent.right
                        anchors.top: parent.top
                        spacing: 14

                        Item {
                            width: parent.width
                            height: 20

                            Text {
                                width: 104
                                anchors.left: parent.left
                                anchors.verticalCenter: parent.verticalCenter
                                text: "Export timeline"
                                color: capTitleHook.themeText
                                font.pixelSize: 12
                            }

                            Text {
                                anchors.left: parent.left
                                anchors.leftMargin: 104
                                anchors.right: parent.right
                                anchors.verticalCenter: parent.verticalCenter
                                text: "Timeline 01"
                                color: Qt.rgba(capTitleHook.txtCol.r, capTitleHook.txtCol.g, capTitleHook.txtCol.b, 0.62)
                                font.pixelSize: 12
                                elide: Text.ElideRight
                            }
                        }

                        Item {
                            width: parent.width
                            height: 28

                            Text {
                                width: 104
                                anchors.left: parent.left
                                anchors.verticalCenter: parent.verticalCenter
                                text: "Name"
                                color: capTitleHook.themeText
                                font.pixelSize: 12
                            }

                            Rectangle {
                                anchors.left: parent.left
                                anchors.leftMargin: 104
                                anchors.right: parent.right
                                height: 28
                                radius: 4
                                color: capTitleHook.themeCard
                                border.width: titleInput.activeFocus ? 1 : 0
                                border.color: capTitleHook.accCol

                                TextInput {
                                    id: titleInput
                                    anchors.fill: parent
                                    anchors.leftMargin: 10
                                    anchors.rightMargin: 10
                                    verticalAlignment: TextInput.AlignVCenter
                                    color: capTitleHook.themeText
                                    font.pixelSize: 12
                                    selectByMouse: true
                                    clip: true
                                    selectionColor: capTitleHook.accCol
                                    selectedTextColor: capTitleHook.accInk
                                    onTextChanged: capExpDlg.expTitle = text
                                }
                            }
                        }

                        Item {
                            width: parent.width
                            height: 28

                            Text {
                                width: 104
                                anchors.left: parent.left
                                anchors.verticalCenter: parent.verticalCenter
                                text: "Export to"
                                color: capTitleHook.themeText
                                font.pixelSize: 12
                            }

                            Rectangle {
                                anchors.left: parent.left
                                anchors.leftMargin: 104
                                anchors.right: folderBtn.left
                                anchors.rightMargin: 8
                                height: 28
                                radius: 4
                                color: maExpPath.containsMouse ? Qt.lighter(capTitleHook.cardCol, 1.08) : capTitleHook.themeCard

                                Text {
                                    anchors.fill: parent
                                    anchors.leftMargin: 10
                                    anchors.rightMargin: 10
                                    verticalAlignment: Text.AlignVCenter
                                    text: capExpDlg.fullExportPath()
                                    color: capTitleHook.themeText
                                    font.pixelSize: 12
                                    elide: Text.ElideMiddle
                                }

                                MouseArea {
                                    id: maExpPath
                                    anchors.fill: parent
                                    hoverEnabled: true
                                    cursorShape: Qt.PointingHandCursor
                                    onClicked: capTitleHook.browseSeq = capTitleHook.browseSeq + 1
                                }
                            }

                            Rectangle {
                                id: folderBtn
                                width: 28
                                height: 28
                                anchors.right: parent.right
                                radius: 4
                                color: maFolder.pressed ? Qt.lighter(capTitleHook.cardCol, 1.2) : (maFolder.containsMouse ? Qt.lighter(capTitleHook.cardCol, 1.1) : capTitleHook.themeCard)

                                Item {
                                    width: 14
                                    height: 11
                                    anchors.centerIn: parent

                                    Rectangle {
                                        x: 0
                                        y: 0
                                        width: 6
                                        height: 3
                                        radius: 1
                                        color: "transparent"
                                        border.width: 1.3
                                        border.color: capTitleHook.themeText
                                    }
                                    Rectangle {
                                        x: 0
                                        y: 2
                                        width: 14
                                        height: 9
                                        radius: 1.5
                                        color: capTitleHook.themeCard
                                        border.width: 1.3
                                        border.color: capTitleHook.themeText
                                    }
                                }

                                MouseArea {
                                    id: maFolder
                                    anchors.fill: parent
                                    hoverEnabled: true
                                    cursorShape: Qt.PointingHandCursor
                                    onClicked: capTitleHook.browseSeq = capTitleHook.browseSeq + 1
                                }
                            }
                        }
                    }

                    Rectangle {
                        id: midSep
                        anchors.left: parent.left
                        anchors.right: parent.right
                        anchors.top: fileBlock.bottom
                        anchors.topMargin: 16
                        height: 1
                        color: Qt.rgba(1, 1, 1, 0.08)
                    }

                    Flickable {
                        id: optsFlick
                        anchors.left: parent.left
                        anchors.right: parent.right
                        anchors.top: midSep.bottom
                        anchors.topMargin: 14
                        anchors.bottom: parent.bottom
                        contentWidth: width
                        contentHeight: optsCol.implicitHeight
                        clip: true
                        boundsBehavior: Flickable.StopAtBounds
                        interactive: contentHeight > height

                        ScrollBar.vertical: ScrollBar {
                            visible: optsFlick.contentHeight > optsFlick.height
                            policy: optsFlick.contentHeight > optsFlick.height ? ScrollBar.AlwaysOn : ScrollBar.AlwaysOff
                            width: 4
                            padding: 0
                            background: null
                            contentItem: Rectangle {
                                implicitWidth: 4
                                radius: 2
                                color: Qt.rgba(1, 1, 1, 0.16)
                            }
                        }

                        Column {
                            id: optsCol
                            width: optsFlick.width - (optsFlick.contentHeight > optsFlick.height ? 12 : 0)
                            spacing: 12

                            Item {
                                width: parent.width
                                height: 22

                                Row {
                                    anchors.left: parent.left
                                    anchors.verticalCenter: parent.verticalCenter
                                    spacing: 8

                                    Rectangle {
                                        width: 14
                                        height: 14
                                        radius: 3
                                        anchors.verticalCenter: parent.verticalCenter
                                        color: capExpDlg.expVideoOn ? capTitleHook.accCol : capTitleHook.themeCard

                                        Text {
                                            anchors.centerIn: parent
                                            visible: capExpDlg.expVideoOn
                                            text: "✓"
                                            color: capTitleHook.accInk
                                            font.pixelSize: 10
                                            font.weight: Font.Bold
                                        }

                                        MouseArea {
                                            anchors.fill: parent
                                            anchors.margins: -3
                                            cursorShape: Qt.PointingHandCursor
                                            onClicked: capExpDlg.expVideoOn = !capExpDlg.expVideoOn
                                        }
                                    }

                                    Text {
                                        anchors.verticalCenter: parent.verticalCenter
                                        text: "Video"
                                        color: capTitleHook.themeText
                                        font.pixelSize: 12
                                        font.weight: Font.Medium
                                    }

                                    Text {
                                        anchors.verticalCenter: parent.verticalCenter
                                        text: capExpDlg.videoExpanded ? "▴" : "▾"
                                        color: Qt.rgba(capTitleHook.txtCol.r, capTitleHook.txtCol.g, capTitleHook.txtCol.b, 0.65)
                                        font.pixelSize: 10
                                    }
                                }

                                MouseArea {
                                    anchors.fill: parent
                                    cursorShape: Qt.PointingHandCursor
                                    onClicked: capExpDlg.videoExpanded = !capExpDlg.videoExpanded
                                }
                            }

                            Column {
                                width: parent.width
                                spacing: 12
                                visible: capExpDlg.videoExpanded

                                Item {
                                    width: parent.width
                                    height: 28

                                    Text {
                                        width: 104
                                        anchors.left: parent.left
                                        anchors.verticalCenter: parent.verticalCenter
                                        text: "Resolution"
                                        color: capTitleHook.themeText
                                        font.pixelSize: 12
                                    }

                                    Rectangle {
                                        id: resCombo
                                        anchors.left: parent.left
                                        anchors.leftMargin: 104
                                        anchors.right: parent.right
                                        height: 28
                                        radius: 4
                                        color: maResDd.containsMouse ? Qt.lighter(capTitleHook.cardCol, 1.08) : capTitleHook.themeCard

                                        Text {
                                            anchors.left: parent.left
                                            anchors.leftMargin: 10
                                            anchors.verticalCenter: parent.verticalCenter
                                            text: capExpDlg.labelFor(capExpDlg.resItems, capExpDlg.expRes, "1080P")
                                            color: capTitleHook.themeText
                                            font.pixelSize: 12
                                        }
                                        Text {
                                            anchors.right: parent.right
                                            anchors.rightMargin: 10
                                            anchors.verticalCenter: parent.verticalCenter
                                            text: "▾"
                                            color: Qt.rgba(capTitleHook.txtCol.r, capTitleHook.txtCol.g, capTitleHook.txtCol.b, 0.72)
                                            font.pixelSize: 11
                                        }
                                        MouseArea {
                                            id: maResDd
                                            anchors.fill: parent
                                            hoverEnabled: true
                                            cursorShape: Qt.PointingHandCursor
                                            onClicked: capExpDlg.openDropdown("res", capExpDlg.resItems, capExpDlg.expRes, resCombo)
                                        }
                                    }
                                }

                                Item {
                                    width: parent.width
                                    height: 28

                                    Text {
                                        width: 104
                                        anchors.left: parent.left
                                        anchors.verticalCenter: parent.verticalCenter
                                        text: "Bit rate"
                                        color: capTitleHook.themeText
                                        font.pixelSize: 12
                                    }

                                    Rectangle {
                                        id: brCombo
                                        anchors.left: parent.left
                                        anchors.leftMargin: 104
                                        anchors.right: parent.right
                                        height: 28
                                        radius: 4
                                        color: maBrDd.containsMouse ? Qt.lighter(capTitleHook.cardCol, 1.08) : capTitleHook.themeCard

                                        Text {
                                            anchors.left: parent.left
                                            anchors.leftMargin: 10
                                            anchors.verticalCenter: parent.verticalCenter
                                            text: capExpDlg.labelFor(capExpDlg.brItems, capExpDlg.expBitrate, "Recommended")
                                            color: capTitleHook.themeText
                                            font.pixelSize: 12
                                        }
                                        Text {
                                            anchors.right: parent.right
                                            anchors.rightMargin: 10
                                            anchors.verticalCenter: parent.verticalCenter
                                            text: "▾"
                                            color: Qt.rgba(capTitleHook.txtCol.r, capTitleHook.txtCol.g, capTitleHook.txtCol.b, 0.72)
                                            font.pixelSize: 11
                                        }
                                        MouseArea {
                                            id: maBrDd
                                            anchors.fill: parent
                                            hoverEnabled: true
                                            cursorShape: Qt.PointingHandCursor
                                            onClicked: capExpDlg.openDropdown("br", capExpDlg.brItems, capExpDlg.expBitrate, brCombo)
                                        }
                                    }
                                }

                                Item {
                                    width: parent.width
                                    height: 28
                                    visible: capExpDlg.expBitrate === "custom"

                                    Rectangle {
                                        anchors.left: parent.left
                                        anchors.leftMargin: 104
                                        width: 120
                                        height: 28
                                        radius: 4
                                        color: capTitleHook.themeCard
                                        border.width: customKbpsInput.activeFocus ? 1 : 0
                                        border.color: capTitleHook.accCol

                                        TextInput {
                                            id: customKbpsInput
                                            anchors.fill: parent
                                            anchors.leftMargin: 10
                                            anchors.rightMargin: 10
                                            verticalAlignment: TextInput.AlignVCenter
                                            color: capTitleHook.themeText
                                            font.pixelSize: 12
                                            selectByMouse: true
                                            maximumLength: 6
                                            onTextEdited: {
                                                var clean = text.replace(/[^0-9]/g, "")
                                                if (clean !== text) text = clean
                                                capExpDlg.expCustomKbps = clean
                                            }
                                        }
                                    }

                                    Text {
                                        anchors.left: parent.left
                                        anchors.leftMargin: 234
                                        anchors.verticalCenter: parent.verticalCenter
                                        text: "Kbps"
                                        color: Qt.rgba(capTitleHook.txtCol.r, capTitleHook.txtCol.g, capTitleHook.txtCol.b, 0.72)
                                        font.pixelSize: 12
                                    }
                                }

                                Item {
                                    width: parent.width
                                    height: 28

                                    Text {
                                        width: 104
                                        anchors.left: parent.left
                                        anchors.verticalCenter: parent.verticalCenter
                                        text: "Codec"
                                        color: capTitleHook.themeText
                                        font.pixelSize: 12
                                    }

                                    Rectangle {
                                        id: codecCombo
                                        anchors.left: parent.left
                                        anchors.leftMargin: 104
                                        anchors.right: parent.right
                                        height: 28
                                        radius: 4
                                        color: maCodecDd.containsMouse ? Qt.lighter(capTitleHook.cardCol, 1.08) : capTitleHook.themeCard

                                        Text {
                                            anchors.left: parent.left
                                            anchors.leftMargin: 10
                                            anchors.verticalCenter: parent.verticalCenter
                                            text: capExpDlg.labelFor(capExpDlg.codecItems, capExpDlg.expCodec, "H.264")
                                            color: capTitleHook.themeText
                                            font.pixelSize: 12
                                        }
                                        Text {
                                            anchors.right: parent.right
                                            anchors.rightMargin: 10
                                            anchors.verticalCenter: parent.verticalCenter
                                            text: "▾"
                                            color: Qt.rgba(capTitleHook.txtCol.r, capTitleHook.txtCol.g, capTitleHook.txtCol.b, 0.72)
                                            font.pixelSize: 11
                                        }
                                        MouseArea {
                                            id: maCodecDd
                                            anchors.fill: parent
                                            hoverEnabled: true
                                            cursorShape: Qt.PointingHandCursor
                                            onClicked: capExpDlg.openDropdown("codec", capExpDlg.codecItems, capExpDlg.expCodec, codecCombo)
                                        }
                                    }
                                }

                                Item {
                                    width: parent.width
                                    height: 28

                                    Text {
                                        width: 104
                                        anchors.left: parent.left
                                        anchors.verticalCenter: parent.verticalCenter
                                        text: "Format"
                                        color: capTitleHook.themeText
                                        font.pixelSize: 12
                                    }

                                    Rectangle {
                                        id: fmtCombo
                                        anchors.left: parent.left
                                        anchors.leftMargin: 104
                                        anchors.right: parent.right
                                        height: 28
                                        radius: 4
                                        color: maFmtDd.containsMouse ? Qt.lighter(capTitleHook.cardCol, 1.08) : capTitleHook.themeCard

                                        Text {
                                            anchors.left: parent.left
                                            anchors.leftMargin: 10
                                            anchors.verticalCenter: parent.verticalCenter
                                            text: capExpDlg.labelFor(capExpDlg.fmtItems, capExpDlg.expFormat, "mp4")
                                            color: capTitleHook.themeText
                                            font.pixelSize: 12
                                        }
                                        Text {
                                            anchors.right: parent.right
                                            anchors.rightMargin: 10
                                            anchors.verticalCenter: parent.verticalCenter
                                            text: "▾"
                                            color: Qt.rgba(capTitleHook.txtCol.r, capTitleHook.txtCol.g, capTitleHook.txtCol.b, 0.72)
                                            font.pixelSize: 11
                                        }
                                        MouseArea {
                                            id: maFmtDd
                                            anchors.fill: parent
                                            hoverEnabled: true
                                            cursorShape: Qt.PointingHandCursor
                                            onClicked: capExpDlg.openDropdown("fmt", capExpDlg.fmtItems, capExpDlg.expFormat, fmtCombo)
                                        }
                                    }
                                }

                                Item {
                                    width: parent.width
                                    height: 28

                                    Text {
                                        width: 104
                                        anchors.left: parent.left
                                        anchors.verticalCenter: parent.verticalCenter
                                        text: "Frame rate"
                                        color: capTitleHook.themeText
                                        font.pixelSize: 12
                                    }

                                    Rectangle {
                                        id: fpsCombo
                                        anchors.left: parent.left
                                        anchors.leftMargin: 104
                                        anchors.right: parent.right
                                        height: 28
                                        radius: 4
                                        color: maFpsDd.containsMouse ? Qt.lighter(capTitleHook.cardCol, 1.08) : capTitleHook.themeCard

                                        Text {
                                            anchors.left: parent.left
                                            anchors.leftMargin: 10
                                            anchors.verticalCenter: parent.verticalCenter
                                            text: capExpDlg.labelFor(capExpDlg.fpsItems, capExpDlg.expFps, "60fps")
                                            color: capTitleHook.themeText
                                            font.pixelSize: 12
                                        }
                                        Text {
                                            anchors.right: parent.right
                                            anchors.rightMargin: 10
                                            anchors.verticalCenter: parent.verticalCenter
                                            text: "▾"
                                            color: Qt.rgba(capTitleHook.txtCol.r, capTitleHook.txtCol.g, capTitleHook.txtCol.b, 0.72)
                                            font.pixelSize: 11
                                        }
                                        MouseArea {
                                            id: maFpsDd
                                            anchors.fill: parent
                                            hoverEnabled: true
                                            cursorShape: Qt.PointingHandCursor
                                            onClicked: capExpDlg.openDropdown("fps", capExpDlg.fpsItems, capExpDlg.expFps, fpsCombo)
                                        }
                                    }
                                }

                                Item {
                                    width: parent.width
                                    height: 28

                                    Text {
                                        width: 104
                                        anchors.left: parent.left
                                        anchors.verticalCenter: parent.verticalCenter
                                        text: "Color space"
                                        color: capTitleHook.themeText
                                        font.pixelSize: 12
                                    }

                                    Rectangle {
                                        id: csCombo
                                        anchors.left: parent.left
                                        anchors.leftMargin: 104
                                        anchors.right: parent.right
                                        height: 28
                                        radius: 4
                                        color: maCsDd.containsMouse ? Qt.lighter(capTitleHook.cardCol, 1.08) : capTitleHook.themeCard

                                        Text {
                                            anchors.left: parent.left
                                            anchors.leftMargin: 10
                                            anchors.verticalCenter: parent.verticalCenter
                                            text: capExpDlg.labelFor(capExpDlg.csItems, capExpDlg.expColorSpace, "Rec. 709 SDR")
                                            color: capTitleHook.themeText
                                            font.pixelSize: 12
                                        }
                                        Text {
                                            anchors.right: parent.right
                                            anchors.rightMargin: 10
                                            anchors.verticalCenter: parent.verticalCenter
                                            text: "▾"
                                            color: Qt.rgba(capTitleHook.txtCol.r, capTitleHook.txtCol.g, capTitleHook.txtCol.b, 0.72)
                                            font.pixelSize: 11
                                        }
                                        MouseArea {
                                            id: maCsDd
                                            anchors.fill: parent
                                            hoverEnabled: true
                                            cursorShape: Qt.PointingHandCursor
                                            onClicked: capExpDlg.openDropdown("cs", capExpDlg.csItems, capExpDlg.expColorSpace, csCombo)
                                        }
                                    }
                                }
                            }

                            Rectangle {
                                width: parent.width
                                height: 1
                                color: Qt.rgba(1, 1, 1, 0.08)
                            }

                            Item {
                                width: parent.width
                                height: 22

                                Row {
                                    anchors.left: parent.left
                                    anchors.verticalCenter: parent.verticalCenter
                                    spacing: 8

                                    Rectangle {
                                        width: 14
                                        height: 14
                                        radius: 3
                                        anchors.verticalCenter: parent.verticalCenter
                                        color: capExpDlg.expAudioOn ? capTitleHook.accCol : capTitleHook.themeCard

                                        Text {
                                            anchors.centerIn: parent
                                            visible: capExpDlg.expAudioOn
                                            text: "✓"
                                            color: capTitleHook.accInk
                                            font.pixelSize: 10
                                            font.weight: Font.Bold
                                        }

                                        MouseArea {
                                            anchors.fill: parent
                                            anchors.margins: -3
                                            cursorShape: Qt.PointingHandCursor
                                            onClicked: capExpDlg.expAudioOn = !capExpDlg.expAudioOn
                                        }
                                    }

                                    Text {
                                        anchors.verticalCenter: parent.verticalCenter
                                        text: "Audio"
                                        color: capTitleHook.themeText
                                        font.pixelSize: 12
                                        font.weight: Font.Medium
                                    }

                                    Text {
                                        anchors.verticalCenter: parent.verticalCenter
                                        text: capExpDlg.audioExpanded ? "▴" : "▾"
                                        color: Qt.rgba(capTitleHook.txtCol.r, capTitleHook.txtCol.g, capTitleHook.txtCol.b, 0.65)
                                        font.pixelSize: 10
                                    }
                                }

                                MouseArea {
                                    anchors.fill: parent
                                    anchors.leftMargin: 22
                                    cursorShape: Qt.PointingHandCursor
                                    onClicked: capExpDlg.audioExpanded = !capExpDlg.audioExpanded
                                }
                            }

                            Item {
                                width: parent.width
                                height: 28
                                visible: capExpDlg.audioExpanded

                                Text {
                                    width: 104
                                    anchors.left: parent.left
                                    anchors.verticalCenter: parent.verticalCenter
                                    text: "Format"
                                    color: capTitleHook.themeText
                                    font.pixelSize: 12
                                }

                                Rectangle {
                                    id: audFmtCombo
                                    anchors.left: parent.left
                                    anchors.leftMargin: 104
                                    anchors.right: parent.right
                                    height: 28
                                    radius: 4
                                    color: maAudFmtDd.containsMouse ? Qt.lighter(capTitleHook.cardCol, 1.08) : capTitleHook.themeCard

                                    Text {
                                        anchors.left: parent.left
                                        anchors.leftMargin: 10
                                        anchors.verticalCenter: parent.verticalCenter
                                        text: capExpDlg.labelFor(capExpDlg.audioFmtItems, capExpDlg.expAudioFmt, "MP3")
                                        color: capTitleHook.themeText
                                        font.pixelSize: 12
                                    }
                                    Text {
                                        anchors.right: parent.right
                                        anchors.rightMargin: 10
                                        anchors.verticalCenter: parent.verticalCenter
                                        text: "▾"
                                        color: Qt.rgba(capTitleHook.txtCol.r, capTitleHook.txtCol.g, capTitleHook.txtCol.b, 0.72)
                                        font.pixelSize: 11
                                    }
                                    MouseArea {
                                        id: maAudFmtDd
                                        anchors.fill: parent
                                        hoverEnabled: true
                                        cursorShape: Qt.PointingHandCursor
                                        onClicked: capExpDlg.openDropdown("audfmt", capExpDlg.audioFmtItems, capExpDlg.expAudioFmt, audFmtCombo)
                                    }
                                }
                            }

                            Rectangle {
                                width: parent.width
                                height: 1
                                color: Qt.rgba(1, 1, 1, 0.08)
                            }

                            Item {
                                width: parent.width
                                height: 22

                                Row {
                                    anchors.left: parent.left
                                    anchors.verticalCenter: parent.verticalCenter
                                    spacing: 8

                                    Rectangle {
                                        width: 14
                                        height: 14
                                        radius: 3
                                        anchors.verticalCenter: parent.verticalCenter
                                        color: capExpDlg.expGifOn ? capTitleHook.accCol : capTitleHook.themeCard

                                        Text {
                                            anchors.centerIn: parent
                                            visible: capExpDlg.expGifOn
                                            text: "✓"
                                            color: capTitleHook.accInk
                                            font.pixelSize: 10
                                            font.weight: Font.Bold
                                        }

                                        MouseArea {
                                            anchors.fill: parent
                                            anchors.margins: -3
                                            cursorShape: Qt.PointingHandCursor
                                            onClicked: capExpDlg.expGifOn = !capExpDlg.expGifOn
                                        }
                                    }

                                    Text {
                                        anchors.verticalCenter: parent.verticalCenter
                                        text: "Export GIF"
                                        color: capTitleHook.themeText
                                        font.pixelSize: 12
                                        font.weight: Font.Medium
                                    }

                                    Text {
                                        anchors.verticalCenter: parent.verticalCenter
                                        text: capExpDlg.gifExpanded ? "▴" : "▾"
                                        color: Qt.rgba(capTitleHook.txtCol.r, capTitleHook.txtCol.g, capTitleHook.txtCol.b, 0.65)
                                        font.pixelSize: 10
                                    }
                                }

                                MouseArea {
                                    anchors.fill: parent
                                    anchors.leftMargin: 22
                                    cursorShape: Qt.PointingHandCursor
                                    onClicked: capExpDlg.gifExpanded = !capExpDlg.gifExpanded
                                }
                            }

                            Item {
                                width: parent.width
                                height: 28
                                visible: capExpDlg.gifExpanded

                                Text {
                                    width: 104
                                    anchors.left: parent.left
                                    anchors.verticalCenter: parent.verticalCenter
                                    text: "Resolution"
                                    color: capTitleHook.themeText
                                    font.pixelSize: 12
                                }

                                Rectangle {
                                    id: gifResCombo
                                    anchors.left: parent.left
                                    anchors.leftMargin: 104
                                    anchors.right: parent.right
                                    height: 28
                                    radius: 4
                                    color: maGifResDd.containsMouse ? Qt.lighter(capTitleHook.cardCol, 1.08) : capTitleHook.themeCard

                                    Text {
                                        anchors.left: parent.left
                                        anchors.leftMargin: 10
                                        anchors.verticalCenter: parent.verticalCenter
                                        text: capExpDlg.labelFor(capExpDlg.gifResItems, capExpDlg.expGifRes, "240P")
                                        color: capTitleHook.themeText
                                        font.pixelSize: 12
                                    }
                                    Text {
                                        anchors.right: parent.right
                                        anchors.rightMargin: 10
                                        anchors.verticalCenter: parent.verticalCenter
                                        text: "▾"
                                        color: Qt.rgba(capTitleHook.txtCol.r, capTitleHook.txtCol.g, capTitleHook.txtCol.b, 0.72)
                                        font.pixelSize: 11
                                    }
                                    MouseArea {
                                        id: maGifResDd
                                        anchors.fill: parent
                                        hoverEnabled: true
                                        cursorShape: Qt.PointingHandCursor
                                        onClicked: capExpDlg.openDropdown("gifres", capExpDlg.gifResItems, capExpDlg.expGifRes, gifResCombo)
                                    }
                                }
                            }

                            Rectangle {
                                width: parent.width
                                height: 1
                                color: Qt.rgba(1, 1, 1, 0.08)
                            }

                            Item {
                                width: parent.width
                                height: 22

                                Text {
                                    anchors.left: parent.left
                                    anchors.verticalCenter: parent.verticalCenter
                                    text: "Auto-uncompound"
                                    color: capTitleHook.themeText
                                    font.pixelSize: 12
                                }

                                Rectangle {
                                    width: 34
                                    height: 18
                                    radius: 9
                                    anchors.right: parent.right
                                    anchors.verticalCenter: parent.verticalCenter
                                    color: capExpDlg.expAutoUncompound ? capTitleHook.accCol : capTitleHook.themeCard
                                    Behavior on color { ColorAnimation { duration: 100 } }

                                    Rectangle {
                                        width: 12
                                        height: 12
                                        radius: 6
                                        anchors.verticalCenter: parent.verticalCenter
                                        x: capExpDlg.expAutoUncompound ? 19 : 3
                                        color: capExpDlg.expAutoUncompound ? capTitleHook.accInk : Qt.rgba(capTitleHook.txtCol.r, capTitleHook.txtCol.g, capTitleHook.txtCol.b, 0.85)
                                        Behavior on x { NumberAnimation { duration: 100; easing.type: Easing.OutCubic } }
                                    }

                                    MouseArea {
                                        anchors.fill: parent
                                        cursorShape: Qt.PointingHandCursor
                                        onClicked: capExpDlg.expAutoUncompound = !capExpDlg.expAutoUncompound
                                    }
                                }
                            }

                            Item {
                                width: parent.width
                                height: 22

                                Text {
                                    anchors.left: parent.left
                                    anchors.verticalCenter: parent.verticalCenter
                                    text: "Open folder after export"
                                    color: capTitleHook.themeText
                                    font.pixelSize: 12
                                }

                                Rectangle {
                                    width: 34
                                    height: 18
                                    radius: 9
                                    anchors.right: parent.right
                                    anchors.verticalCenter: parent.verticalCenter
                                    color: capExpDlg.expOpenExplorer ? capTitleHook.accCol : capTitleHook.themeCard
                                    Behavior on color { ColorAnimation { duration: 100 } }

                                    Rectangle {
                                        width: 12
                                        height: 12
                                        radius: 6
                                        anchors.verticalCenter: parent.verticalCenter
                                        x: capExpDlg.expOpenExplorer ? 19 : 3
                                        color: capExpDlg.expOpenExplorer ? capTitleHook.accInk : Qt.rgba(capTitleHook.txtCol.r, capTitleHook.txtCol.g, capTitleHook.txtCol.b, 0.85)
                                        Behavior on x { NumberAnimation { duration: 100; easing.type: Easing.OutCubic } }
                                    }

                                    MouseArea {
                                        anchors.fill: parent
                                        cursorShape: Qt.PointingHandCursor
                                        onClicked: capExpDlg.expOpenExplorer = !capExpDlg.expOpenExplorer
                                    }
                                }
                            }
                        }
                    }
                }

                Rectangle {
                    id: expBottomLine
                    anchors.left: parent.left
                    anchors.right: parent.right
                    anchors.bottom: parent.bottom
                    anchors.bottomMargin: 54
                    height: 1
                    color: Qt.rgba(1, 1, 1, 0.08)
                }

                Item {
                    id: expBottomBar
                    anchors.left: parent.left
                    anchors.right: parent.right
                    anchors.top: expBottomLine.bottom
                    anchors.bottom: parent.bottom
                    anchors.leftMargin: 16
                    anchors.rightMargin: 16

                    Row {
                        anchors.left: parent.left
                        anchors.verticalCenter: parent.verticalCenter
                        spacing: 6

                        Image {
                            width: 18
                            height: 18
                            anchors.verticalCenter: parent.verticalCenter
                            source: "qrc:/Export/resources/video.svg"
                            sourceSize: Qt.size(36, 36)
                        }

                        Text {
                            anchors.verticalCenter: parent.verticalCenter
                            text: "Duration: " + capExpDlg.formatDuration(capTitleHook.projDurationSec) + " | Size: " + capExpDlg.estimateSizeMb(
                                capExpDlg.expRes,
                                capExpDlg.expBitrate,
                                capExpDlg.expCustomKbps,
                                capExpDlg.expFps,
                                capExpDlg.expCodec,
                                capExpDlg.expFormat,
                                capExpDlg.expVideoOn,
                                capExpDlg.expAudioOn,
                                capExpDlg.expAudioFmt,
                                capExpDlg.expGifOn,
                                capExpDlg.expGifRes,
                                capTitleHook.projDurationSec
                            )
                            color: capTitleHook.themeText
                            font.pixelSize: 11
                        }
                    }

                    Row {
                        anchors.right: parent.right
                        anchors.verticalCenter: parent.verticalCenter
                        spacing: 8

                        Rectangle {
                            width: 82
                            height: 30
                            radius: 4
                            opacity: (capExpDlg.expVideoOn || capExpDlg.expAudioOn || capExpDlg.expGifOn) ? 1.0 : 0.45
                            color: maDoExport.pressed ? Qt.darker(capTitleHook.accCol, 1.1) : (maDoExport.containsMouse ? Qt.lighter(capTitleHook.accCol, 1.08) : capTitleHook.accCol)

                            Text {
                                anchors.centerIn: parent
                                text: i18n.tr("pc_export")
                                color: capTitleHook.accInk
                                font.pixelSize: 12
                                font.weight: Font.DemiBold
                            }

                            MouseArea {
                                id: maDoExport
                                anchors.fill: parent
                                hoverEnabled: true
                                cursorShape: Qt.PointingHandCursor
                                onClicked: capExpDlg.runCceExport()
                            }
                        }

                        Rectangle {
                            width: 78
                            height: 30
                            radius: 4
                            color: maCancelExp.pressed ? Qt.lighter(capTitleHook.cardCol, 1.2) : (maCancelExp.containsMouse ? Qt.lighter(capTitleHook.cardCol, 1.1) : capTitleHook.themeCard)

                            Text {
                                anchors.centerIn: parent
                                text: i18n.tr("cancel")
                                color: capTitleHook.themeText
                                font.pixelSize: 12
                            }

                            MouseArea {
                                id: maCancelExp
                                anchors.fill: parent
                                hoverEnabled: true
                                cursorShape: Qt.PointingHandCursor
                                onClicked: capExpDlg.close()
                            }
                        }
                    }
                }

                MouseArea {
                    id: ddBackdrop
                    anchors.fill: parent
                    z: 9998
                    visible: capExpDlg.ddOpen
                    onClicked: capExpDlg.ddOpen = false
                }

                Rectangle {
                    id: ddPopup
                    x: capExpDlg.ddX
                    y: capExpDlg.ddY
                    width: capExpDlg.ddW
                    z: 9999
                    visible: capExpDlg.ddOpen
                    radius: 6
                    color: capTitleHook.themeSurface
                    border.width: 1
                    border.color: Qt.rgba(1, 1, 1, 0.12)
                    height: Math.min(ddCol.implicitHeight + 8, 232)
                    clip: true

                    Flickable {
                        anchors.fill: parent
                        anchors.margins: 4
                        contentWidth: width
                        contentHeight: ddCol.implicitHeight
                        clip: true
                        boundsBehavior: Flickable.StopAtBounds
                        interactive: contentHeight > height

                        Column {
                            id: ddCol
                            width: parent.width
                            spacing: 2
                            Repeater {
                                model: capExpDlg.ddOptions
                                delegate: Rectangle {
                                    width: ddCol.width
                                    height: 26
                                    radius: 4
                                    property bool isSel: modelData.val === capExpDlg.ddSelected
                                    color: isSel
                                        ? Qt.rgba(capTitleHook.accCol.r, capTitleHook.accCol.g, capTitleHook.accCol.b, 0.22)
                                        : (maDdOpt.containsMouse ? capTitleHook.themeCard : "transparent")

                                    Text {
                                        anchors.left: parent.left
                                        anchors.leftMargin: 10
                                        anchors.verticalCenter: parent.verticalCenter
                                        text: modelData.lbl
                                        color: parent.isSel ? capTitleHook.accCol : capTitleHook.themeText
                                        font.pixelSize: 12
                                        font.weight: parent.isSel ? Font.Medium : Font.Normal
                                    }

                                    MouseArea {
                                        id: maDdOpt
                                        anchors.fill: parent
                                        hoverEnabled: true
                                        cursorShape: Qt.PointingHandCursor
                                        onClicked: capExpDlg.selectDropdownValue(modelData.val)
                                    }
                                }
                            }
                        }
                    }
                }
            }

            Shortcut {
                enabled: capExpDlg.visible && !capExpDlg.ddOpen
                sequences: ["return", "enter"]
                onActivated: capExpDlg.runCceExport()
            }

            Shortcut {
                enabled: capExpDlg.visible
                sequences: ["escape"]
                onActivated: {
                    if (capExpDlg.ddOpen) capExpDlg.ddOpen = false
                    else capExpDlg.close()
                }
            }
        }
    }

    Timer {
        id: saveTplOpenTimer
        interval: 35
        repeat: false
        onTriggered: {
            saveTplNameInput.text = ""
            saveTplDlg.includeAnim = false
            saveTplDlg.show()
            saveTplDlg.raise()
            saveTplDlg.requestActivate()
            saveTplNameInput.forceActiveFocus()
        }
    }

    Connections {
        target: capTitleHook
        function onOpenSaveTplSeqChanged() {
            if (capTitleHook.openSaveTplSeq > 0) {
                saveTplOpenTimer.restart()
            }
        }
    }

    Window {
        id: saveTplDlg
        objectName: "CaptifyExportDialog"
        title: "Save Caption Template"
        width: 360
        height: 192
        property bool includeAnim: false
        flags: Qt.Dialog | Qt.FramelessWindowHint | Qt.WindowStaysOnTopHint
        modality: Qt.ApplicationModal
        color: capTitleHook.themeBg
        x: root.Window.window ? (root.Window.window.x + Math.round((root.Window.window.width - width) / 2)) : 300
        y: root.Window.window ? (root.Window.window.y + Math.round((root.Window.window.height - height) / 2)) : 260

        function submitSave() {
            var nm = saveTplNameInput.text.trim()
            if (nm.length === 0) nm = "My Caption"
            capTitleHook.tplStatus = "Saving \"" + nm + "\"..."
            capTitleHook.tplReqJson = JSON.stringify({ op: "save", name: nm, include_anim: saveTplDlg.includeAnim })
            capTitleHook.tplReqSeq = capTitleHook.tplReqSeq + 1
            saveTplDlg.close()
        }

        Rectangle {
            anchors.fill: parent
            radius: 8
            color: capTitleHook.themeSurface
            border.width: 1
            border.color: Qt.rgba(1, 1, 1, 0.12)

            Text {
                x: 18
                y: 16
                text: "Save caption template"
                color: capTitleHook.themeText
                font.pixelSize: 14
                font.weight: Font.DemiBold
            }

            Text {
                x: 18
                y: 42
                width: parent.width - 36
                text: "Saves font, color, and outline to My templates."
                color: Qt.rgba(capTitleHook.txtCol.r, capTitleHook.txtCol.g, capTitleHook.txtCol.b, 0.65)
                font.pixelSize: 11
                elide: Text.ElideRight
            }

            Rectangle {
                x: 18
                y: 70
                width: parent.width - 36
                height: 32
                radius: 5
                color: capTitleHook.themeCard
                border.width: saveTplNameInput.activeFocus ? 1 : 0
                border.color: capTitleHook.accCol

                TextInput {
                    id: saveTplNameInput
                    anchors.fill: parent
                    anchors.leftMargin: 10
                    anchors.rightMargin: 10
                    verticalAlignment: TextInput.AlignVCenter
                    color: capTitleHook.themeText
                    font.pixelSize: 12
                    selectByMouse: true
                    selectionColor: capTitleHook.accCol
                    selectedTextColor: capTitleHook.accInk
                    onAccepted: saveTplDlg.submitSave()
                }

                Text {
                    anchors.verticalCenter: parent.verticalCenter
                    x: 10
                    visible: saveTplNameInput.text.length === 0
                    text: "Template name (e.g. Red Bold)"
                    color: Qt.rgba(capTitleHook.txtCol.r, capTitleHook.txtCol.g, capTitleHook.txtCol.b, 0.4)
                    font.pixelSize: 12
                }
            }

            Row {
                x: 18
                y: 112
                spacing: 8
                Rectangle {
                    width: 16
                    height: 16
                    radius: 3
                    color: saveTplDlg.includeAnim ? capTitleHook.accCol : capTitleHook.themeCard
                    border.width: 1
                    border.color: saveTplDlg.includeAnim ? capTitleHook.accCol : Qt.rgba(1, 1, 1, 0.22)
                    Text {
                        anchors.centerIn: parent
                        visible: saveTplDlg.includeAnim
                        text: "✓"
                        color: capTitleHook.accInk
                        font.pixelSize: 10
                        font.bold: true
                    }
                    MouseArea {
                        anchors.fill: parent
                        cursorShape: Qt.PointingHandCursor
                        onClicked: saveTplDlg.includeAnim = !saveTplDlg.includeAnim
                    }
                }
                Text {
                    anchors.verticalCenter: parent.verticalCenter
                    text: "Include caption animation (glow/karaoke)"
                    color: Qt.rgba(capTitleHook.txtCol.r, capTitleHook.txtCol.g, capTitleHook.txtCol.b, 0.85)
                    font.pixelSize: 11
                    MouseArea {
                        anchors.fill: parent
                        cursorShape: Qt.PointingHandCursor
                        onClicked: saveTplDlg.includeAnim = !saveTplDlg.includeAnim
                    }
                }
            }

            Row {
                anchors.right: parent.right
                anchors.rightMargin: 18
                anchors.bottom: parent.bottom
                anchors.bottomMargin: 16
                spacing: 8

                Rectangle {
                    width: 72
                    height: 28
                    radius: 4
                    color: maTplCancel.containsMouse ? Qt.lighter(capTitleHook.cardCol, 1.15) : capTitleHook.themeCard
                    Text {
                        anchors.centerIn: parent
                        text: "Cancel"
                        color: capTitleHook.themeText
                        font.pixelSize: 12
                    }
                    MouseArea {
                        id: maTplCancel
                        anchors.fill: parent
                        hoverEnabled: true
                        cursorShape: Qt.PointingHandCursor
                        onClicked: saveTplDlg.close()
                    }
                }

                Rectangle {
                    width: 72
                    height: 28
                    radius: 4
                    color: maTplSave.pressed ? Qt.darker(capTitleHook.accCol, 1.1) : (maTplSave.containsMouse ? Qt.lighter(capTitleHook.accCol, 1.08) : capTitleHook.accCol)
                    Text {
                        anchors.centerIn: parent
                        text: "Save"
                        color: capTitleHook.accInk
                        font.pixelSize: 12
                        font.weight: Font.DemiBold
                    }
                    MouseArea {
                        id: maTplSave
                        anchors.fill: parent
                        hoverEnabled: true
                        cursorShape: Qt.PointingHandCursor
                        onClicked: saveTplDlg.submitSave()
                    }
                }
            }
        }

        Shortcut {
            enabled: saveTplDlg.visible
            sequences: ["escape"]
            onActivated: saveTplDlg.close()
        }
    }

    function checkMouseClick() {
        if (!mainTextMouseArea.containsMouse) {
            mainText.focus = false;
            mainText.editingFinished();
        }
    }
    function syncAgentHubWindowState() {
        if (!mainWindow) {
            agentHubWindowCanvasMode = false
            agentHubWindowEditorActive = false
            agentHubWindowSingleSessionMode = false
            agentHubWindowHostModeSwitchPending = false
            agentHubWindowWorkspaceNavigationDisabled = false
            agentHubWindowPresentationReady = false
            agentHubWindowNavigationLaunch = false
            agentHubWindowWorkspaceSurface = "preview"
            agentHubWindowTimelineOnly = false
            agentHubWindowDockWidth = 0
            agentHubCreditRewardActive = false
            viewModel.setAgentHubCreditRewardActive(false)
            return
        }
        agentHubWindowCanvasMode = typeof mainWindow["agentHubCanvasMode"] !== "undefined"
            && !!mainWindow["agentHubCanvasMode"]
        agentHubWindowEditorActive = typeof mainWindow["agentHubEditorActive"] !== "undefined"
            && !!mainWindow["agentHubEditorActive"]
        agentHubWindowSingleSessionMode =
            typeof mainWindow["agentHubSingleSessionMode"] !== "undefined"
            && !!mainWindow["agentHubSingleSessionMode"]
        agentHubWindowHostModeSwitchPending = typeof mainWindow["agentHubHostModeSwitchPending"] !== "undefined"
            && !!mainWindow["agentHubHostModeSwitchPending"]
        agentHubWindowWorkspaceNavigationDisabled = typeof mainWindow["agentHubWorkspaceNavigationDisabled"] !== "undefined"
            && !!mainWindow["agentHubWorkspaceNavigationDisabled"]
        agentHubWindowPresentationReady = typeof mainWindow["agentHubPresentationReady"] !== "undefined"
            && !!mainWindow["agentHubPresentationReady"]
        agentHubWindowNavigationLaunch = typeof mainWindow["agentHubNavigationLaunch"] !== "undefined"
            && !!mainWindow["agentHubNavigationLaunch"]
        agentHubWindowWorkspaceSurface = !agentHubWindowPresentationReady
                && typeof mainWindow["agentHubWorkspaceSurfaceLaunch"] === "string"
            ? mainWindow["agentHubWorkspaceSurfaceLaunch"]
            : typeof mainWindow["agentHubWorkspaceSurface"] === "string"
                ? mainWindow["agentHubWorkspaceSurface"] : "preview"
        agentHubWindowTimelineOnly = !agentHubWindowPresentationReady
                && typeof mainWindow["agentHubTimelineOnlyLaunch"] !== "undefined"
            ? !!mainWindow["agentHubTimelineOnlyLaunch"]
            : typeof mainWindow["agentHubTimelineOnly"] !== "undefined"
                && !!mainWindow["agentHubTimelineOnly"]
        agentHubWindowDockWidth = typeof mainWindow["agentHubDockWidth"] === "number"
            ? Math.max(0, mainWindow["agentHubDockWidth"]) : 0
        const creditRewardActive = agentHubWindowEditorActive
            && !!mainWindow.agentHubContentExposed
            && mainWindow.visible && mainWindow.visibility !== Window.Minimized
            && !agentHubWindowHostModeSwitchPending
        if (creditRewardActive !== agentHubCreditRewardActive) {
            agentHubCreditRewardActive = creditRewardActive
            viewModel.setAgentHubCreditRewardActive(creditRewardActive)
        }
    }
    function moveVipUseGuide() {
        if (root.showVipFeatures && vipUseGuideItemWindow.visible) {
            showVipUseGuide();
        }
    }
    function setReviewMessageGuideViewed(viewed) {
        WebReviewSetting.reviewMessageGuideViewed = viewed;
    }
    function setVipGuideViewed(viewed) {
        if (root.showVipFeatures) {
            if (!viewed) {
                showVipUseGuide();
            }
        }
    }
    function setVipIconSuperscriptVisible(visible) {
        if (root.showVipFeatures) {
            vipIconSuperscript.visible = visible;
        }
    }
    function setCopyrightsIconSuperscriptVisible(visible) {
        if (root.isEnterpriseEdition) {
            copyrightCountIcon.visible = visible;
        }
    }

    function showVipUseGuide() {
        if (root.showVipFeatures) {

            vipUseGuideItem.visible = true && PopupWindowMgr.EnableShowUseBubble(PopupWinMgrDefine.UserBubbleBuyVipForMaterial);
            vipUseGuideItemWindow.visible = vipUseGuideItem.visible;
            let button = CAPCUT ? (agentHubProButton.visible ? agentHubProButton : ccProButton) : vipButton
            var globalCoordinares = button.mapToGlobal(0, 0);
            var coordinareDiffX = globalCoordinares.x - button.x;
            var coordinareDiffY = globalCoordinares.y - button.y;
            vipUseGuideItemWindow.x = button.x + button.width / 2 - vipUseGuideItemWindow.width / 2 + coordinareDiffX;
            vipUseGuideItemWindow.y = button.y + button.height + coordinareDiffY;
            console.log("show vipUseGuide");
        }
    }
    function setCopyrightMaterialMatchedGuideViewed(viewed) {
        if (root.showCopyrightMaterialMatchedGuideViewed) {
            return
        }

        if (!viewed) {
            showCopyrightMaterialMatchedGuideWindow();
        }
    }
    function moveCopyrightMaterialMatchedGuideWindow() {
        if (copyrightMaterialMatchedGuideWindow.visible) {
            showCopyrightMaterialMatchedGuideWindow()
        }
    }
    function showCopyrightMaterialMatchedGuideWindow() {
        if (viewModel.showCopyrightMaterialMatchedGuideViewed) {
            return
        }

        copyrightMaterialMatchedGuideItem.visible = viewModel.vipRightsNumber > 0 &&
             PopupWindowMgr.EnableShowUseBubble(PopupWinMgrDefine.UserBubbleCopyrightMaterialMatchedGuide);
        copyrightMaterialMatchedGuideWindow.visible = copyrightMaterialMatchedGuideItem.visible;
        let button = CAPCUT ? (agentHubProButton.visible ? agentHubProButton : ccProButton) : vipButton
        var globalCoordinares = button.mapToGlobal(0, 0);
        var coordinareDiffX = globalCoordinares.x - button.x;
        var coordinareDiffY = globalCoordinares.y - button.y;
        copyrightMaterialMatchedGuideWindow.x = button.x + button.width / 2 - copyrightMaterialMatchedGuideWindow.width / 2 + coordinareDiffX;
        copyrightMaterialMatchedGuideWindow.y = button.y + button.height + coordinareDiffY;
    }

    Component.onCompleted: {
        viewModel.setView(root);
        messageGuideVisibleSetTimer.start();
        syncAgentHubWindowState();

    }
    onMainWindowChanged: syncAgentHubWindowState()
    onHelperChanged: {
        if (helper) {
            if (LVSystemInfo.isWin) {
                helper.addTitleBarExcludeItem(pannelButton);
            }
            helper.addTitleBarExcludeItem(mainText);
            helper.addTitleBarExcludeItem(helpCenterButton);
            helper.addTitleBarExcludeItem(layoutItem);
            helper.addTitleBarExcludeItem(exportButton);
            helper.addTitleBarExcludeItem(reviewShareButton);
            helper.addTitleBarExcludeItem(messageButton);
            if (guideButton.visible) {
                helper.addTitleBarExcludeItem(guideButton);
            }
            if (shortcutButton.visible) {
                helper.addTitleBarExcludeItem(shortcutButton);
            }
            helper.addTitleBarExcludeItem(vipButton);
            helper.addTitleBarExcludeItem(copyrightButton);
            helper.addTitleBarExcludeItem(ccProButton);
            helper.addTitleBarExcludeItem(agentHubProButton);
            helper.addTitleBarExcludeItem(agentHubLogExportButton);
            helper.addTitleBarExcludeItem(agentHubCreditsButton);
            helper.addTitleBarExcludeItem(ccReviewShareButton)
            helper.addTitleBarExcludeItem(templatePublishBtn)
            helper.addTitleBarExcludeItem(creditsIconButton)
            helper.addTitleBarExcludeItem(agentHubProjectPanelButton)
            helper.addTitleBarExcludeItem(agentHubPreviewButton)
            helper.addTitleBarExcludeItem(agentHubTimelineButton)
            helper.addTitleBarExcludeItem(agentHubCanvasDebugButton)
        }
    }

    Timer {
        id: messageGuideVisibleSetTimer
        interval: 2000

        onTriggered: {
            messageGuideVisible = Qt.binding(function () {
                    return WebReviewSetting.enable && viewModel.reviewMessageUnread >= 0 && !WebReviewSetting.reviewMessageGuideViewed && !WebReviewSetting.enableQuickEntry;
                });
        }
    }
    Connections {
        function onMainTitleChanged() {
            if (viewModel.mainTitle != mainText.text) {
                mainText.text = viewModel.mainTitle;
            }
        }
        function onSignalAppMousePressed() {
            checkMouseClick();
        }

        function onVipRightsPopupVisibleChanged(visible) {
            vipRightsShow = visible
        }

        function onShowCopyrightMaterialMatchedGuide() {
            showCopyrightMaterialMatchedGuideWindow()
        }

        target: viewModel
    }
    Connections {
        target: root.mainWindow
        ignoreUnknownSignals: true

        function onAgentHubCanvasModeChanged() {
            root.syncAgentHubWindowState()
        }
        function onAgentHubEditorActiveChanged() {
            root.syncAgentHubWindowState()
        }
        function onAgentHubSingleSessionModeChanged() {
            root.syncAgentHubWindowState()
        }
        function onAgentHubHostModeSwitchPendingChanged() {
            root.syncAgentHubWindowState()
        }
        function onAgentHubWorkspaceNavigationDisabledChanged() {
            root.syncAgentHubWindowState()
        }
        function onAgentHubContentExposedChanged() { root.syncAgentHubWindowState() }
        function onVisibleChanged() { root.syncAgentHubWindowState() }
        function onVisibilityChanged() { root.syncAgentHubWindowState() }
        function onAgentHubPresentationReadyChanged() {
            root.syncAgentHubWindowState()
        }
        function onAgentHubNavigationLaunchChanged() {
            root.syncAgentHubWindowState()
        }
        function onAgentHubWorkspaceSurfaceLaunchChanged() {
            root.syncAgentHubWindowState()
        }
        function onAgentHubTimelineOnlyLaunchChanged() {
            root.syncAgentHubWindowState()
        }
        function onAgentHubWorkspaceSurfaceChanged() {
            root.syncAgentHubWindowState()
        }
        function onAgentHubCanvasDebugEnabledChanged() {
            root.syncAgentHubWindowState()
        }
        function onAgentHubTimelineOnlyChanged() {
            root.syncAgentHubWindowState()
        }
        function onAgentHubDockWidthChanged() {
            root.syncAgentHubWindowState()
        }
    }

    RowLayout {
        id: titleBarLayout
        anchors.fill: parent
        spacing: 8

        Item {
            id: leftArea
            Layout.minimumWidth: agentHubNavigation.visible
                ? agentHubNavigation.anchors.leftMargin + agentHubNavigation.width : 0
            Layout.preferredWidth: agentHubNavigation.visible
                ? agentHubNavigation.anchors.leftMargin + agentHubNavigation.width
                    + (saveInfo.visible ? saveInfo.anchors.leftMargin + saveInfo.implicitWidth : 0)
                : pannelButton.width + saveInfo.anchors.leftMargin
                    + (saveInfo.visible ? saveInfo.width : 0)
            Layout.maximumWidth: agentHubNavigation.visible
                ? Layout.preferredWidth : Number.POSITIVE_INFINITY
            Layout.fillWidth: agentHubNavigation.visible
            Layout.fillHeight: true

            Row {
                id: pannelButton
                anchors.left: parent.left
                anchors.leftMargin: LVSystemInfo.isMobile ? 12 : 0
                height: parent.height
                spacing: 6

                Item {
                    visible: LVSystemInfo.isMobile
                    width: 22 + 8
                    height: 22
                    anchors.verticalCenter: parent.verticalCenter
                    Image {
                        width: 22
                        height: 22
                        source: "qrc:/VECreator/resources/windows/btn_return.svg"
                        sourceSize: Qt.size(22*2, 22*2)
                    }
                    MouseArea {
                        anchors.fill: parent
                        onClicked: {
                            console.info("[fullscreen] returnBtnClicked")
                            root.returnBtnClicked();
                        }
                    }
                }

                Rectangle {
                    id: logo
                    visible: LVSystemInfo.isWin || LVSystemInfo.isMobile
                    anchors.verticalCenter: parent.verticalCenter
                    color: capTitleHook.themeBg
                    border.width: 0
                    height: 32
                    width: LVSystemInfo.isWin ? 58 : 56

                    Image {
                        id: slogo
                        anchors.left: parent.left
                        anchors.top: parent.top
                        anchors.verticalCenter: parent.verticalCenter
                        fillMode: Image.PreserveAspectFit
                        height: 36
                        smooth: false
                        source: ResourceUtil.logoWithText()
                        sourceSize: Qt.size(width, height)
                        width: 56
                    }
                    MouseArea {
                        anchors.fill: parent

                        onClicked: {
                            clickCounts++;
                            if (clickCounts == 9) {
                                clickCounts = 0;
                                HomePageViewModel.openDebugDialog();
                            }
                        }
                    }
                }
                Rectangle {
                    id: capTitleBtn
                    visible: capTitleHook.showMainBtn
                    anchors.verticalCenter: parent.verticalCenter
                    height: 22
                    width: Math.max(46, capTitleLbl.implicitWidth + 10)
                    radius: 4
                    border.width: 0
                    color: maCapBtn.pressed ? Qt.rgba(1, 1, 1, 0.14) : (maCapBtn.containsMouse ? Qt.rgba(1, 1, 1, 0.08) : "transparent")

                    Text {
                        id: capTitleLbl
                        anchors.centerIn: parent
                        text: capTitleHook.btnLabel
                        color: maCapBtn.containsMouse ? capTitleHook.themeText : Qt.rgba(capTitleHook.txtCol.r, capTitleHook.txtCol.g, capTitleHook.txtCol.b, 0.78)
                        font.pixelSize: 12
                        font.weight: Font.Medium
                    }

                    MouseArea {
                        id: maCapBtn
                        anchors.fill: parent
                        hoverEnabled: true
                        cursorShape: Qt.PointingHandCursor
                        onClicked: {
                            capTitleHook.captifyClicks = capTitleHook.captifyClicks + 1
                            try { LVWindowManager.showGlobalSettingsWindow("navigation_bar") } catch (e) {}
                        }
                    }
                }
                AbstractButton {
                    id: menuBtn
                    anchors.verticalCenter: parent.verticalCenter
                    focusPolicy: Qt.NoFocus
                    height: 22
                    visible: LVSystemInfo.isWin || LVSystemInfo.isMobile
                    width: Math.max(text.anchors.leftMargin + text.implicitWidth + btnIcon.implicitWidth + btnIcon.anchors.rightMargin + (notifyRect.visible ? 2 + notifyRect.width + notifyRect.anchors.rightMargin : 0), 56)

                    background: Rectangle {
                        color: LVColor.Black5
                        radius: 4

                        Text {
                            id: text
                            anchors.left: parent.left
                            anchors.leftMargin: 8
                            anchors.verticalCenter: parent.verticalCenter
                            color:  LVColor.White0
                            font: LVFont.ButtonSemibold11
                            text: i18n.tr("pc_menu")
                        }
                        Image {
                            id: btnIcon
                            anchors.right: parent.right
                            anchors.rightMargin: 5
                            anchors.verticalCenter: parent.verticalCenter
                            height: 8
                            smooth: false
                            source: (titleBarMenuLoader.item && titleBarMenuLoader.item.visible) ? "qrc:/VECreator/resources/windows/icoRoll-up.svg" : "qrc:/VECreator/resources/windows/icoRoll-down.svg"
                            sourceSize: Qt.size(width, height)
                            width: 13
                        }
                        Rectangle {
                            id: notifyRect
                            color: LVColor.Brand_Primary_Default
                            height: 4
                            radius: 2
                            visible: UpdateController.notify &&
                                        (CAPCUT || (!GlobalSettings.enableAutoUpdate && !UpdateController.isUpdating))
                            width: 4

                            anchors {
                                right: btnIcon.left
                                rightMargin: 2
                                verticalCenter: parent.verticalCenter
                            }
                        }
                    }

                    onClicked: {
                        if (!titleBarMenuLoader.active) {
                            initAccountMenu = true;
                            titleBarMenuLoader.active = true;
                        }
                        if (titleBarMenuLoader.item) {
                            titleBarMenuLoader.item.popupInWindow(0, menuBtn.height);
                        }
                    }

                    Loader {
                        id: reviewSettingsGuideLoader
                        active: menuBtn.visible && WebReviewSetting.reviewGlobalSettingTipsShow && PopupWindowMgr.EnableShowUseBubble(PopupWinMgrDefine.UserBubbleSettingAndShareOtherReviewInMainWindow)
                        visible: active

                        sourceComponent: Popup {
                            bottomInset: 0
                            height: reviewSettingsGuide.height
                            leftInset: 0
                            margins: 0
                            rightInset: 0
                            topInset: 0
                            width: reviewSettingsGuide.width
                            x: menuBtn.width * 0.5 - width * 0.5
                            y: menuBtn.height

                            background: Rectangle {
                                color: LVColor.Clear
                            }

                            UseGuide {
                                id: reviewSettingsGuide
                                deltaXOffset: width / 2 - 6
                                direction: "down"
                                text: i18n.tr("setting_add_review_fun,open_can_quick_share")
                                width: 190
                                x: -6
                                y: 0

                                onNotifyViewed: {
                                }
                                onVisibleChanged: {
                                    if (!visible) {
                                        close();
                                    }
                                }
                            }
                        }

                        onLoaded: {
                            reviewSettingsGuideLoader.active = true;
                            WebReviewSetting.markReviewGlobalSettingTipsViewed();
                            item.open();
                        }

                        AutoTestHelper {
                        }
                    }
                    Loader {
                        id: titleBarMenuLoader
                        active: false
                        sourceComponent: titleBarMenuComponent
                    }
                    Connections {
                        target: AccountQmlContext

                        onIsLoginChanged: {
                            titleBarMenuLoader.sourceComponent = undefined;
                            titleBarMenuLoader.sourceComponent = titleBarMenuComponent;
                        }
                    }
                    Component {
                        id: titleBarMenuComponent
                        LVMenu {
                            id: titleBarMenu
                            onVisibleChanged: {
                                if (helper) {
                                    if (visible) {
                                        helper.addTitleBarExcludeItem(root);
                                    } else {
                                        helper.removeTitleBarExcludeItem(root);
                                    }
                                }
                            }

                            delegate: LVMenuItem {
                                id: menuItem
                                indicator: Rectangle {
                                    anchors.right: parent.right
                                    anchors.rightMargin: 30
                                    anchors.verticalCenter: parent.verticalCenter
                                    radius: height / 2
                                    width: height
                                    height : 7
                                    color: "#00C1CD"
                                    visible: menuItem.text === i18n.tr("pc_help") && MessageListViewModel.hasNewMessage
                                }
                            }

                            LVMenu {
                                id: fileMenu
                                title: i18n.tr("pc_document")

                                property Action __newProjectAction : null
                                property Action __addMultiTimelineAction : null
                                property Action __importAction : null
                                property var __importMenu : null
                                property Action __exportVideoAction : null

                                Component {
                                    id: actionComponent
                                    Action {
                                    }
                                }
                                Component {
                                    id: importMenuComponent
                                    LVMenu {
                                        title: i18n.tr("pc_import")
                                        Action {
                                            text: i18n.tr("pc_media_material")
                                            shortcut: VEShortcut.importMedia
                                            onTriggered: {
                                                titleBarMenu.close()
                                                root.viewModel.openImportWindow("menu")
                                            }
                                        }
                                        Action {
                                            text: i18n.tr("pc_timeline")
                                            onTriggered: {
                                                titleBarMenu.close()
                                                root.viewModel.openExternalTimelineImportWindow()
                                            }
                                        }
                                    }
                                }

                                onAboutToShow: {
                                    initNewProjectAction()
                                    addMultiTimelineAction()
                                    initImportAction()
                                    initExportVideoAction()
                                }
                                onClosed: {
                                    if(__newProjectAction){
                                        fileMenu.removeAction(__newProjectAction)
                                    }
                                    if(__addMultiTimelineAction){
                                        fileMenu.removeAction(__addMultiTimelineAction)
                                    }
                                    if(__importAction){
                                        fileMenu.removeAction(__importAction)
                                    }
                                    if(__importMenu){
                                        fileMenu.removeMenu(__importMenu)
                                        __importMenu.destroy()
                                        __importMenu = null
                                    }
                                    if(__exportVideoAction){
                                        fileMenu.removeAction(__exportVideoAction)
                                    }
                                }

                                function initNewProjectAction() {
                                    if(!__newProjectAction) {
                                        __newProjectAction = actionComponent.createObject(fileMenu,
                                        {
                                            text: i18n.tr("new_project"),
                                            enabled: true,
                                            shortcut: VEShortcut.newProject
                                        })
                                        __newProjectAction.triggered.connect(function() {
                                             newProjectShortcut.activated();
                                        });
                                        addAction(__newProjectAction);
                                    }
                                }
                                function addMultiTimelineAction() {
                                    if(!__addMultiTimelineAction && viewModel.enabledMultiTimeline()) {
                                        __addMultiTimelineAction = actionComponent.createObject(fileMenu,
                                        {
                                            text: i18n.tr("timeline_create"),
                                            enabled: true,

                                        })
                                        __addMultiTimelineAction.triggered.connect(function() {
                                                viewModel.addEmptyTimeline();
                                        });
                                        addAction(__addMultiTimelineAction);
                                    }
                                }
                                function initImportAction() {
                                    if (viewModel.externalTimelineMenuEntryEnabled()) {
                                        if (!__importMenu) {
                                            __importMenu = importMenuComponent.createObject(fileMenu)
                                            addMenu(__importMenu)
                                        }
                                        return
                                    }
                                    if(!__importAction) {
                                        __importAction = actionComponent.createObject(fileMenu,
                                        {
                                            text: i18n.tr("pc_import"),
                                            enabled: true,
                                            shortcut: VEShortcut.importMedia
                                        })
                                        __importAction.triggered.connect(function() {
                                              titleBarMenu.close();
                                              root.viewModel.openImportWindow("menu");
                                        });
                                        addAction(__importAction);
                                    }
                                }
                                function initExportVideoAction() {
                                    if(!__exportVideoAction) {
                                        __exportVideoAction = actionComponent.createObject(fileMenu,
                                        {
                                            text: i18n.tr("pc_export"),
                                            enabled: !viewModel.isCommerceTemplateEdit && viewModel.isCheckCommerceTemplate,
                                            shortcut: VEShortcut.exportVideo
                                        })
                                        __exportVideoAction.triggered.connect(function() {
                                              root.openCapExportMenu("menu");
                                        });
                                        addAction(__exportVideoAction);
                                    }
                                }
                            }
                            LVMenu {
                                id: editMenu
                                title: i18n.tr("pc_edit")

                                Action {
                                    enabled: editMenu.visible &&viewModel.undoEnabled
                                    shortcut: editMenu.visible ? VEShortcut.undo : ""
                                    text: i18n.tr("pc_undo")

                                    onTriggered: {
                                        VEBuriedPointParamPool.click_function_action_type = "menu";
                                        viewModel.undoClicked();
                                        titleBarMenu.close();
                                    }
                                }
                                Action {
                                    enabled: editMenu.visible && viewModel.redoEnabled
                                    shortcut: editMenu.visible ? VEShortcut.redo : ""
                                    text: i18n.tr("recovery")

                                    onTriggered: {
                                        VEBuriedPointParamPool.click_function_action_type = "menu";
                                        viewModel.redoClicked();
                                        titleBarMenu.close();
                                    }
                                }
                                Action {
                                    enabled: editMenu.visible && viewModel.copyEnabled
                                    shortcut: editMenu.visible ? VEShortcut.copy : ""
                                    text: i18n.tr("pc_assign")

                                    onTriggered: {
                                        VEBuriedPointParamPool.click_function_action_type = "menu";
                                        viewModel.copySegments();
                                    }
                                }
                                Action {
                                    enabled: editMenu.visible && viewModel.cutEnabled
                                    shortcut: editMenu.visible ? VEShortcut.cut : ""
                                    text: i18n.tr("pc_cut")

                                    onTriggered: {
                                        VEBuriedPointParamPool.click_function_action_type = "menu";
                                        viewModel.cutSegments();
                                    }
                                }
                                Action {
                                    enabled: editMenu.visible && viewModel.pasteEnabled
                                    shortcut: editMenu.visible ? VEShortcut.paste : ""
                                    text: i18n.tr("pc_paste")

                                    onTriggered: {
                                        VEBuriedPointParamPool.click_function_action_type = "menu";
                                        viewModel.pasteSegments(false);
                                    }
                                }
                                Action {
                                    enabled: editMenu.visible && viewModel.deleteEnabled
                                    shortcut: editMenu.visible ? VEShortcut.singleSequence(VEShortcut.del) : ""
                                    text: i18n.tr("pc_delete")

                                    onTriggered: {
                                        VEBuriedPointParamPool.click_function_action_type = "menu";
                                        viewModel.deleteClicked();
                                    }
                                }
                            }
                            LVMenu {
                                id: layoutMenu
                                title: i18n.tr("pc_layout_patterns")

                                Component {
                                    id: separatorLine
                                    LVMenu.LVMenuSeparator {
                                    }
                                }

                                Component {
                                    id: action_component
                                    LVCheckableMenuItem {
                                        checkable: false
                                    }
                                }

                                onVisibleChanged: {
                                    if (visible) {
                                        viewModel.currentLayoutMode();
                                    }
                                }

                                function clearAllAction() {
                                    while (layoutMenu.count > 0) {
                                        layoutMenu.takeItem(0)
                                    }
                                }

                                onAboutToShow: {
                                    clearAllAction()
                                    let menu_list = viewModel.layoutList
                                    for (let index = 0; index < menu_list.length; ++index) {

                                        let action = action_component.createObject(layoutMenu, {
                                            text: menu_list[index],
                                            checked: viewModel.layoutModeIndex === index
                                        })
                                        action.triggered.connect(function() {
                                            viewModel.setLayoutModeIndex(index, true);
                                        });
                                        action.enabled = Qt.binding(function () {
                                            return viewModel.isLayoutActionEnable(index);
                                        });
                                        layoutMenu.insertItem(index, action)
                                    }
                                    if (EditorLayoutMgr.layoutUpgradeEnable) {
                                        let line = separatorLine.createObject();
                                        layoutMenu.insertItem(4, line)
                                    }

                                    if (!EditorLayoutMgr.layoutUpgradeEnable && viewModel.textEditModeEnable()) {

                                        let line = separatorLine.createObject(layoutMenu);
                                        layoutMenu.insertItem(2, line)
                                    }
                                }

                                onAboutToHide: {
                                    clearAllAction()
                                }
                            }
                            LVMenu {
                                id: settingMenu
                                title: i18n.tr("pc_more_actions")

                                Action {
                                    text: appContext.isEnterpriseEdition ? "_hide_" : i18n.tr("user_agree_ment")

                                    onTriggered: {
                                        HomePageViewModel.showUserAgreement();
                                    }
                                }
                                Action {
                                    text: appContext.isEnterpriseEdition ? "_hide_" : i18n.tr("privacy_policy_2")

                                    onTriggered: {
                                        HomePageViewModel.showPrivacyAgreement();
                                    }
                                }
                                Action {
                                    text:  appContext.isEnterpriseEdition ? i18n.tr("material_use_license_agreement") : "_hide_"

                                    onTriggered: {
                                        HomePageViewModel.showEnterpriseMaterialAgreement();
                                    }
                                }
                                Action {
                                    text: appContext.isEnterpriseEdition ? i18n.tr("enterprise_edition_service_agreement") : "_hide_"

                                    onTriggered: {
                                        HomePageViewModel.showEnterpriseUserAgreement();
                                    }
                                }
                                Action {
                                    text: VECContext.copywritingABTest() ? i18n.tr("pc_new_third_party_copyright"):i18n.tr("pc_third_party_copyright_menu")

                                    onTriggered: {
                                        HomePageViewModel.openThirdModuleInfo();
                                    }
                                }
                                Action {
                                    text: (LVSystemInfo.isWin || LVSystemInfo.isMac) ? i18n.tr("pc_use_environment_detection") : "_hide_"

                                    onTriggered: {
                                        viewModel.launchEnvironmentDetector();
                                    }
                                }
                                Action {
                                    text: HomePageViewModel.debugAccessLevel >= HomePageViewModel.DebugAccessLevel_Private ? i18n.tr("pc_debug_window") : "_hide_"

                                    onTriggered: {
                                        HomePageViewModel.openDebugDialog();
                                    }
                                }
                                LVMenuItem {
                                    contentItem: Item {
                                        Text {
                                            anchors.left: parent.left
                                            color: LVColor.Text_Primary
                                            font: LVFont.ButtonRegular11
                                            height: parent.height
                                            horizontalAlignment: Text.AlignLeft
                                            text: i18n.tr("pc_version_number") + viewModel.getAppVersion() + viewModel.getAppGreyVer() + "              "
                                            verticalAlignment: Text.AlignVCenter
                                        }
                                        Rectangle {
                                            color: LVColor.Brand_Primary_Default
                                            height: 8
                                            radius: 4
                                            visible: UpdateController.notify && (CAPCUT || (!GlobalSettings.enableAutoUpdate && !UpdateController.isUpdating))
                                            width: 8

                                            anchors {
                                                right: parent.right
                                                rightMargin: 2
                                                verticalCenter: parent.verticalCenter
                                            }
                                        }
                                    }

                                    onTriggered: {
                                        if (LVSystemInfo.isMobile) {
                                            let win = aboutComponent.createObject(null);
                                            if (win) {
                                                win.transientParent = root.Window.window;
                                                LVWindowManager.hideMaterialStoreWindow();
                                                win.showInCenterOf(win.transientParent);
                                            }
                                        } else {
                                            if (UpdateController.notify) {
                                                UpdateController.notify = false;
                                                UpdateController.showUpdateInfo(CAPCUT);
                                            } else {
                                                UpdateController.showCheckUpdateDialog();
                                            }
                                        }
                                    }
                                    onWidthChanged: {
                                        console.log("width", width);
                                    }
                                }
                            }
                            LVMenu {
                                id: helpMenu
                                title: i18n.tr("pc_help")

                                Component.onCompleted: {

                                    if (!CAPCUT) {
                                        let helpCenter = helpCenterCom.createObject(helpMenu);
                                        helpMenu.insertAction(0, helpCenter);
                                    }
                                    if (viewModel.canShowOOBEQuickGuide()) {
                                        let quickGuide = quickGuideCom.createObject(helpMenu);
                                        helpMenu.insertAction(2, quickGuide);
                                    }
                                }

                                Component {
                                    id: helpCenterCom
                                    Action {
                                        text: i18n.tr("main_help_center")

                                        onTriggered: {
                                            HomePageViewModel.clickHelpCenter("editpage");
                                        }
                                    }
                                }
                                Component {
                                    id: quickGuideCom
                                    Action {
                                        text:  i18n.tr("quick_guide")

                                        onTriggered: {
                                            viewModel.showOOBEQuickGuide()
                                            newProjectShortcut.activated()
                                        }
                                    }
                                }

                                LVMenuItem {
                                    text: i18n.tr("feedback")
                                    indicator: Rectangle {
                                        anchors.right: parent.right
                                        anchors.rightMargin: 7
                                        anchors.verticalCenter: parent.verticalCenter
                                        radius: height / 2
                                        width: height
                                        height : 7
                                        color: "#00C1CD"
                                        visible: MessageListViewModel.hasNewMessage
                                    }

                                    onTriggered: {
                                        MessageListViewModel.enterType = 1
                                        MessageListViewModel.clickFeedbackEntrance()
                                        LVWindowManager.showFeedbackDialog();
                                    }
                                }
                                Action {
                                    text: VECContext.copywritingABTest() ? i18n.tr("pc_new_shortcuts"):i18n.tr("shortcut")

                                    onTriggered: {
                                        LVWindowManager.showHelpDialog();
                                    }
                                }
                                Action {
                                    text: i18n.tr("pc_about")

                                    onTriggered: {
                                        let win = aboutComponent.createObject(null);
                                        if (win) {
                                            win.transientParent = root.Window.window;
                                            LVWindowManager.hideMaterialStoreWindow();
                                            win.showInCenterOf(win.transientParent);
                                        }
                                    }
                                }
                                Component {
                                    id: aboutComponent
                                    AboutDialog {
                                    }
                                }
                            }
                            LVMenu {
                                title: AccountQmlContext.isLogin ? i18n.tr("accoun_t") : "_hide_"

                                Action {
                                    text: i18n.tr("delete_forever")

                                    onTriggered: {
                                        if (CAPCUT) {
                                            HomePageViewModel.getUserAccountCancellationBrowseViewModel().requestCheckUserInfo();
                                            HomePageViewModel.getUserAccountCancellationBrowseViewModel().burriedEnterMethod("edit");
                                        } else {
                                            LVWindowManager.showUserAccountCancellationDialog(true);
                                        }
                                    }
                                }
                            }
                            LVMenuItem {
                                text: i18n.tr("pc_global_settings_menu")

                                onTriggered: {
                                    WebReviewSetting.markReviewGlobalSettingBlueDotShowViewed();
                                    LVWindowManager.showGlobalSettingsWindow("navigation_bar");
                                }

                                Rectangle {
                                    anchors.left: parent.left
                                    anchors.leftMargin: 62
                                    anchors.verticalCenter: parent.verticalCenter
                                    color: LVColor.Brand_Primary_Default
                                    height: 8
                                    radius: 4
                                    visible: WebReviewSetting.reviewGlobalSettingBlueDotShow
                                    width: 8
                                }
                            }
                            Action {
                                text: i18n.tr("pc_back_to_home")

                                onTriggered: {
                                    menuBtn.Window.window.close();
                                }
                            }
                            Component {
                                id: exitAction
                                Action {
                                    text: CAPCUT ? i18n.tr("pc_exit_clip") : i18n.tr("pc_cn_exit_clip")

                                    onTriggered: {
                                        HomePageViewModel.quit();
                                    }
                                }
                            }
                            Component.onCompleted: {
                                    if (!LVSystemInfo.isMobile) {
                                        let exitMenu = exitAction.createObject(titleBarMenu);
                                        titleBarMenu.addAction(exitMenu);
                                    }
                            }
                        }
                    }
                }

                Rectangle {
                    id: capUpdatePill
                    visible: capTitleHook.updateVer.length > 0
                    anchors.verticalCenter: parent.verticalCenter
                    height: 20
                    width: Math.max(70, capUpdLbl.implicitWidth + 14)
                    radius: 4
                    border.width: 0
                    color: maUpdBtn.pressed ? Qt.darker(capTitleHook.accCol, 1.15) : (maUpdBtn.containsMouse ? Qt.lighter(capTitleHook.accCol, 1.08) : capTitleHook.accCol)

                    Text {
                        id: capUpdLbl
                        anchors.centerIn: parent
                        text: "Update " + capTitleHook.updateVer
                        color: capTitleHook.accInk
                        font.pixelSize: 11
                        font.weight: Font.DemiBold
                    }

                    MouseArea {
                        id: maUpdBtn
                        anchors.fill: parent
                        hoverEnabled: true
                        cursorShape: Qt.PointingHandCursor
                        onClicked: capTitleHook.updateClicks = capTitleHook.updateClicks + 1
                    }
                }

                Rectangle {
                    id: capCcePill
                    visible: capTitleHook.cceBusy
                    anchors.verticalCenter: parent.verticalCenter
                    height: 22
                    width: Math.max(82, capCceLbl.implicitWidth + 18)
                    radius: 4
                    border.width: 0
                    color: capTitleHook.accCol

                    Text {
                        id: capCceLbl
                        anchors.centerIn: parent
                        text: capTitleHook.cceLabel
                        color: capTitleHook.accInk
                        font.pixelSize: 11
                        font.weight: Font.DemiBold
                    }

                    MouseArea {
                        anchors.fill: parent
                        cursorShape: Qt.PointingHandCursor
                        onClicked: capTitleHook.cceClicks = capTitleHook.cceClicks + 1
                    }
                }
            }
            Item {
                id: saveInfo
                anchors.left: agentHubNavigation.visible
                    ? agentHubNavigation.right
                    : LVSystemInfo.isMac ? parent.left : pannelButton.right
                anchors.leftMargin: agentHubNavigation.visible
                    ? 8 : LVSystemInfo.isMac ? 60 : 24
                anchors.verticalCenter: parent.verticalCenter
                height: 28
                visible: infoTitle.length > 0
                    && (root.timelineActionsVisible || agentHubNavigation.visible)
                implicitWidth: agentHubNavigation.visible
                    ? Math.min(240, time.implicitWidth
                        + (LVSystemInfo.isMac ? 0 : saveIcon.width + 4))
                    : Math.max(time.implicitWidth, 480)
                width: agentHubNavigation.visible
                    ? Math.max(0, Math.min(implicitWidth, parent.width
                        - agentHubNavigation.anchors.leftMargin - agentHubNavigation.width
                        - anchors.leftMargin))
                    : implicitWidth

                Image {
                    id: saveIcon
                    anchors.left: parent.left
                    anchors.verticalCenter: parent.verticalCenter
                    height: 14
                    smooth: false
                    source: "qrc:/VECreator/resources/windows/savesuccess.svg"
                    sourceSize: Qt.size(width * 2, height * 2)
                    visible: LVSystemInfo.isWin || LVSystemInfo.isMobile
                    width: 14
                }
                Text {
                    id: time
                    anchors.left: LVSystemInfo.isMac ? parent.left : saveIcon.right
                    anchors.leftMargin: LVSystemInfo.isMac
                        ? agentHubNavigation.visible ? 0 : 14 : 4
                    anchors.verticalCenter: parent.verticalCenter
                    color: LVColor.Text_Tertiary
                    font: LVFont.ButtonRegular11
                    horizontalAlignment: Text.AlignLeft
                    text: infoTitle
                    width: Math.max(0, parent.width - (LVSystemInfo.isMac
                        ? agentHubNavigation.visible ? 0 : 14 : saveIcon.width + 4))
                    elide: Text.ElideRight
                }
                MouseArea {
                    anchors.fill: parent
                    acceptedButtons: Qt.NoButton
                    hoverEnabled: true
                    ToolTip.visible: containsMouse && time.truncated
                    ToolTip.text: infoTitle
                }
            }

        Rectangle {
            id: agentHubNavigation
            objectName: "agentHubNavigation"
            visible: root.agentHubNavigationVisible
            anchors.left: parent.left
            anchors.leftMargin: LVSystemInfo.isMac
                ? (root.mainWindow && root.mainWindow.visibility === Window.FullScreen ? 0 : 88)
                : pannelButton.width + 8
            anchors.verticalCenter: parent.verticalCenter
            width: agentHubNavigationLayout.implicitWidth + 4
            height: 28
            color: "transparent"
            radius: 14
            border.width: 0.5
            border.color: "#14ffffff"

            Binding {
                target: root.mainWindow
                property: "agentHubWorkspaceNavigationVisible"
                value: agentHubNavigation.visible
            }

            Behavior on anchors.leftMargin {
                enabled: LVSystemInfo.isMac && agentHubNavigation.visible
                NumberAnimation {
                    duration: 200
                    easing.type: Easing.InOutCubic
                }
            }

            RowLayout {
                id: agentHubNavigationLayout
                anchors.centerIn: parent
                spacing: 1

                AgentHubNavigationButton {
                    id: agentHubPreviewButton
                    visible: !root.agentHubWindowTimelineOnly
                    active: root.agentHubActiveNavigation === "preview"
                    accessibleName: labelText
                    iconType: "preview"
                    labelText: i18n.tr("pc_omni_agent_playground")

                    onClicked: {
                        if (root.mainWindow && !root.agentHubWindowHostModeSwitchPending
                                && !active) {
                            root.mainWindow.agentHubPreviewRequested()
                        }
                    }
                }

                AgentHubNavigationButton {
                    id: agentHubCanvasDebugButton
                    visible: !root.agentHubWindowTimelineOnly
                    active: root.agentHubActiveNavigation === "canvas"
                    accessibleName: labelText
                    iconType: "canvas"
                    labelText: i18n.tr("pc_omni_agent_canvas_tab")

                    onClicked: {
                        if (root.mainWindow && !root.agentHubWindowHostModeSwitchPending
                                && !active) {
                            root.mainWindow.agentHubCanvasDebugRequested()
                        }
                    }
                }

                AgentHubNavigationButton {
                    id: agentHubTimelineButton
                    active: root.agentHubWindowTimelineOnly
                        || root.agentHubActiveNavigation === "timeline"
                    accessibleName: labelText
                    iconType: "timeline"
                    labelText: i18n.tr("pc_omni_agent_timeline_tab")

                    onClicked: {
                        if (root.mainWindow && !root.agentHubWindowHostModeSwitchPending
                                && root.agentHubActiveNavigation !== "timeline") {
                            root.mainWindow.agentHubTimelineRequested()
                        }
                    }
                }
            }
        }
        }

        Item {
            id: centerArea
            Layout.fillWidth: true
            Layout.preferredHeight: parent.height
            TextInput {
               id: mainText

                anchors.left: parent.left
                anchors.leftMargin: Math.max(titleBarLayout.width / 2 - centerArea.x - width / 2, 0)
                anchors.verticalCenter: parent.verticalCenter
               clip: true
               color:  LVColor.White0
               font: LVFont.ButtonSemibold11
               selectByMouse: false
               selectedTextColor: LVColor.Indigo0
               selectionColor:  LVColor.White0
               text: mainTitle
               visible: root.timelineActionsVisible
               width: implicitWidth > 160 ? 160 : implicitWidth
               maximumLength: root.maxDraftNameCount
               states: [
                   State {
                       when: mainTextMouseArea.containsMouse || mainText.focus

                       PropertyChanges {
                           color: LVColor.White00
                           target: mainText
                       }
                   }
               ]

               onAccepted: {

                   mainText.focus = false;
               }
               onActiveFocusChanged: {
                   if (mainText.activeFocus) {
                       viewModel.connectToGuiApp();
                       mainText.selectByMouse = true;
                       mainText.selectAll();
                       if (helper) {
                           helper.addTitleBarExcludeItem(root);
                       }
                   } else {
                       viewModel.disconnectToGuiApp();
                       mainText.selectByMouse = false;
                       if (helper) {
                           helper.removeTitleBarExcludeItem(root);
                       }
                   }
               }
               onEditingFinished: {
                   if (mainText.text !== mainTitle) {
                       var msg = HomePageViewModel.checkName(mainText.text);
                       if (msg.length === 0) {
                           mainTitle = mainText.text;
                           if (viewModel) {
                               viewModel.modifyProjectName(mainText.text);
                           }
                       } else {
                           if (viewModel) {
                               viewModel.showAlert(msg);
                           }
                           mainText.text = mainTitle;
                       }
                   }
               }
               onTextChanged: {
                   if (visible) {
                       var emojireg = mainText.text;
                       if (emojireg.startsWith(".")) {
                           emojireg = emojireg.substring(1);
                       }
                       let re = RegExp(/([\\/:*?\"<>|\n])/, 'g');
                       if (emojireg.search(re) !== -1) {
                           emojireg = emojireg.replace(re, '');
                       }

                       mainText.text = emojireg;
                   }
               }
            }
            MouseArea {
                id: mainTextMouseArea
                acceptedButtons: Qt.NoButton
                anchors.fill: mainText
                cursorShape: Qt.IBeamCursor
                hoverEnabled: true
                visible: mainText.visible
            }
        }
       Item {
           id: rightArea
           visible: root.timelineActionsVisible
           Layout.preferredWidth: rightButtons.width
           Layout.alignment: Qt.AlignRight | Qt.AlignVCenter
           Layout.rightMargin: root.agentHubProjectToggleVisible ? 0 : 10

           RowLayout {
               id: rightButtons
               spacing: 8
               anchors.verticalCenter: parent.verticalCenter

               MessageButton {
                   id: messageButton
                   visible: WebReviewSetting.enable && !WebReviewSetting.enableQuickEntry && viewModel.reviewMessageUnread >= 0
               }

               HelpCenterButton {
                   id: helpCenterButton
                   visible: !CAPCUT
               }

               LayoutItem {
                   id: layoutItem
               }

                VEShellButton {
                    id: guideButton
                    visible: LVSystemInfo.isMobile && viewModel.canShowPadQuickGuide()
                    defaultIconSource: "qrc:/VECreator/resources/windows/icon_tutorial.svg"
                    height: 22
                    hoverEnabled: true
                    title: i18n.tr("pc_ipad_guide")
                    type: VECType.VEShellButton_secondary

                    onClicked: {
                        viewModel.showPadQuickGuide();
                    }
                }

               ShortCutButton {
                   id: shortcutButton
                   visible: !vipButton.visible && !isEnterpriseEdition && viewModel.keyboardAttached
               }

                Loader {
                    id: vipButton
                    active: !CAPCUT && !isEnterpriseEdition && root.showVipFeatures
                    visible: vipButton.active
                    Layout.preferredWidth: width
                    sourceComponent: VipButton {
                    }
                }

               CopyrightButton {
                   id: copyrightButton
                   visible: isEnterpriseEdition && (viewModel.copyrightsCnt > 0 || viewModel.copyrightsIsArticleVideoDraft)
               }
                Loader {
                    id: ccProButton
                    active: CAPCUT && root.showVipFeatures
                    sourceComponent: CCProButton {
                    }
               }

                CreditsIconButton {
                    id: creditsIconButton
                }

               ReviewShareButton {
                   id: reviewShareButton
                   visible: WebReviewSetting.enableQuickEntry && WebReviewSetting.enable && !isEnterpriseEdition && !viewModel.isCommerceTemplateEdit
               }

               CCReviewShareButton {
                   id: ccReviewShareButton
                   visible: CCWebReviewProperty.enable && !isEnterpriseEdition && !viewModel.isCommerceTemplateEdit && viewModel.isShowReviewShareButton()
               }

               TemplatePublishButton {
                   id: templatePublishBtn
                   visible: publishViewModel.buttonType !== 0 && viewModel.isShowTemplatePublishButton()
               }

               ExportButton {
                   id: exportButton
                   visible: !viewModel.isCommerceTemplateEdit && viewModel.isCheckCommerceTemplate
               }

               SplitLine {
                   visible: LVSystemInfo.isWin && CAPCUT && ccReviewShareButton.visible && ccProButton.visible
               }
           }
        }

        QUIButton {
            id: agentHubLogExportButton
            visible: CommonAgentLogExporter.available
                && (LVSystemInfo.isMac || LVSystemInfo.isWin) && root.agentHubWindowEditorActive
            enabled: !CommonAgentLogExporter.busy
            activeFocusOnTab: enabled
            mouseCursorShape: Qt.PointingHandCursor
            Layout.preferredWidth: 32
            Layout.preferredHeight: 28
            Layout.alignment: Qt.AlignRight | Qt.AlignVCenter
            defaultColor: LVColor.Clear
            hoveredMaskColor: LVColor.White1A_Btn_Level3
            radius: 6
            iconWidth: 32
            iconHeight: 32
            defaultIconSource: CommonAgentLogExporter.busy ? "" : "qrc:/HomeScene/resources/browe_download.svg"
            toolTips: "Export diagnostic logs (1 hour before and after now). Share internally only."
            Accessible.name: "Export diagnostic logs"
            Accessible.role: Accessible.Button
            Accessible.onPressAction: {
                if (enabled) CommonAgentLogExporter.exportLogs()
            }
            onClicked: CommonAgentLogExporter.exportLogs()

            BusyIndicator {
                anchors.centerIn: parent
                width: 20
                height: 20
                running: CommonAgentLogExporter.busy
                visible: running
            }
        }

        Loader {
            id: agentHubProButton
            active: CAPCUT && root.showVipFeatures
                    && !root.timelineActionsVisible
            visible: active
            Layout.alignment: Qt.AlignRight | Qt.AlignVCenter
            Layout.rightMargin: agentHubCreditsButton.visible || root.agentHubProjectToggleVisible ? 0 : 10
            sourceComponent: CCProButton {}
        }

        CreditsIconButton {
            id: agentHubCreditsButton
            visible: CAPCUT && !root.timelineActionsVisible && contentVisible
            Layout.alignment: Qt.AlignRight | Qt.AlignVCenter
            Layout.rightMargin: root.agentHubProjectToggleVisible ? 0 : 10
        }

        AgentHubProjectPanelButton {
            id: agentHubProjectPanelButton
            visible: root.agentHubProjectToggleVisible
            expanded: false
            Layout.preferredWidth: 32
            Layout.preferredHeight: 32
            Layout.alignment: Qt.AlignRight | Qt.AlignVCenter
            Layout.rightMargin: 10

            onClicked: {
                if (root.mainWindow) {
                    root.mainWindow.agentHubProjectPanelToggleRequested()
                }
            }
        }
    }

    Connections {
        target: CommonAgentLogExporter
        function onExportFinished(success, message) {
            logExportMessage.text = message
            logExportPopup.open()
            logExportDismissTimer.interval = success ? 12000 : 30000
            logExportDismissTimer.restart()
        }
    }

    Popup {
        id: logExportPopup
        width: Math.max(0, Math.min(420, root.width - 24))
        x: root.LayoutMirroring.enabled ? 12 : root.width - width - 12
        y: root.height + 8
        padding: 12
        closePolicy: Popup.CloseOnEscape | Popup.CloseOnPressOutside
        background: Rectangle {
            color: "#303030"
            border.color: "#505050"
            radius: 8
        }
        contentItem: Label {
            id: logExportMessage
            color: "#eeeeee"
            wrapMode: Text.WrapAtWordBoundaryOrAnywhere
            textFormat: Text.PlainText
        }
    }

    Timer {
        id: logExportDismissTimer
        onTriggered: logExportPopup.close()
    }

    Shortcut {
        id: exportShortcut
        autoRepeat: false
        context: Qt.ApplicationShortcut
        enabled: root.visible && root.timelineActionsVisible && !VEMask.maskVisible && !OOBEWindowViewModel.OOBEEnabled && !viewModel.isCommerceTemplateEdit && viewModel.isCheckCommerceTemplate
        sequences: VEShortcut.exportVideo

        onActivated: {
            root.openCapExportMenu("shortkey");
        }
    }
    component AgentHubNavigationButton: Button {
        id: navigationButton

        property bool active: false
        property string accessibleName: ""
        property string iconType: ""
        property string labelText: ""

        enabled: root.agentHubWindowPresentationReady
            && !root.agentHubWindowHostModeSwitchPending && !root.agentHubWindowWorkspaceNavigationDisabled
        Layout.preferredWidth: active
            ? navigationContent.implicitWidth + leftPadding + rightPadding : 32
        Layout.preferredHeight: 24
        Layout.alignment: Qt.AlignVCenter
        leftPadding: 8
        rightPadding: 8
        topPadding: 4
        bottomPadding: 4
        hoverEnabled: true
        focusPolicy: Qt.StrongFocus
        Accessible.name: accessibleName
        Accessible.role: Accessible.Button

        Behavior on Layout.preferredWidth {
            NumberAnimation {
                duration: 160
                easing.type: Easing.OutCubic
            }
        }

        background: Item {
            Rectangle {
                anchors.centerIn: parent
                width: navigationButton.active ? parent.width : 24
                height: 24
                radius: 24
                color: navigationButton.active
                    ? "#14ffffff"
                    : navigationButton.hovered ? "#0dffffff" : "transparent"
                border.width: 0
            }
        }

        contentItem: RowLayout {
            id: navigationContent
            spacing: 4

            Item {
                id: navigationIcon
                Layout.preferredWidth: 16
                Layout.preferredHeight: 16
                Layout.alignment: Qt.AlignVCenter

                Image {
                    id: navigationIconSource
                    anchors.fill: parent
                    source: navigationButton.iconType === "timeline"
                        ? "qrc:/VECreator/resources/windows/agent_hub_timeline.svg"
                        : navigationButton.iconType === "canvas"
                            ? "qrc:/VECreator/resources/windows/agent_hub_canvas.svg"
                            : "qrc:/VECreator/resources/windows/agent_hub_preview.svg"
                    sourceSize: Qt.size(16, 16)
                    visible: false
                }

                ColorOverlay {
                    anchors.fill: navigationIconSource
                    cached: true
                    color: navigationButton.enabled && navigationButton.active
                        ? "#E0E0E0" : "#949494"
                    source: navigationIconSource
                }
            }

            Text {
                visible: navigationButton.active
                Layout.maximumWidth: 120
                Layout.alignment: Qt.AlignVCenter
                color: navigationButton.enabled ? "#ffffff" : "#949494"
                elide: Text.ElideRight
                font.pixelSize: 11
                text: navigationButton.labelText
                verticalAlignment: Text.AlignVCenter
            }
        }
    }

    component MessageButton: QUIButton {
        activedMaskColor: LVColor.Clear
        defaultColor: LVColor.Clear
        defaultIconSource: "qrc:/VECreator/resources/windows/btn_message.svg"
        iconHeight: 32
        iconSourceSize: Qt.size(width * 2, height * 2)
        iconWidth: 32
        imageAsynchronous: true
        mouseCursorShape: Qt.PointingHandCursor
        radius: 6
        toolTips: i18n.tr("pc_view_review_notifications")

        onClicked: {
            root.viewModel.clickReviewMessage();
        }

        Rectangle {
            color: LVColor.Brand_Primary_Default
            height: 4
            radius: 2
            visible: viewModel.reviewMessageUnread > 0
            width: 4

            anchors {
                right: parent.right
                rightMargin: 6
                top: parent.top
                topMargin: 8.4
            }
        }
    }

    component AgentHubProjectPanelButton: Rectangle {
        id: projectPanelButtonRoot
        Accessible.name: "AgentHubProjectPanelToggle"
        Accessible.role: Accessible.Button
        signal clicked
        property bool expanded: true

        width: 32
        height: 32
        radius: 7
        color: agentHubProjectPanelToggleArea.containsMouse ? "#3a3a3a" : "transparent"

        Item {
            width: 16
            height: 16
            anchors.centerIn: parent

            Rectangle {
                anchors.fill: parent
                radius: 2
                color: "transparent"
                border.width: 1
                border.color: "#d0d0d0"
            }

            Rectangle {
                x: projectPanelButtonRoot.expanded ? 5 : 9
                y: 1
                width: 1
                height: 14
                color: "#d0d0d0"
            }
        }

        MouseArea {
            id: agentHubProjectPanelToggleArea
            anchors.fill: parent
            hoverEnabled: true
            cursorShape: Qt.PointingHandCursor
            onClicked: parent.clicked()
        }
    }

    component HelpCenterButton: QUIButton {
        activedMaskColor: LVColor.Clear
        defaultColor: LVColor.Clear
        defaultIconSource: root.showVipFeatures ? "qrc:/VECreator/resources/windows/btn_help.svg" : "qrc:/HomeScene/resources/btn_assist.svg"
        iconHeight: root.showVipFeatures ? 24 : 32
        iconSourceSize: Qt.size(width * 2, height * 2)
        iconWidth: root.showVipFeatures ? 24 : 32
        imageAsynchronous: true
        mouseCursorShape: Qt.PointingHandCursor
        radius: 6
        toolTips: root.showVipFeatures ? (VECContext.copywritingABTest() ? i18n.tr("pc_new_shortcuts"):i18n.tr("shortcut")) : i18n.tr("main_help_center")

        onClicked: {
            if (root.showVipFeatures) {
                LVWindowManager.showHelpDialog();
            } else {
                HomePageViewModel.clickHelpCenter("editpage");
            }
        }

    }

    component LayoutItem: Item {
        id: layoutGroup

        property bool layoutOpt: viewModel.draftRatioOptimizeEnabled
        property bool expanded: layoutSelectLoader.active && layoutSelectLoader.item.visible
        property bool layoutMenuHasOpened: viewModel.layoutMenuHasOpened
        Layout.preferredWidth: layoutOpt ? layoutButton.width + (layoutText.visible ? layoutText.contentWidth + 2 : 0) + arrowIcon.width + 4 : 30
        Layout.preferredHeight: layoutOpt ? 22 : 32

        onExpandedChanged: {
            if (!expanded && !layoutMenuHasOpened) {
                viewModel.layoutMenuHasOpened = true;
            }
        }

        MouseArea {
            id: layoutItemArea
            property bool ignore: false
            property bool isHovered: false

            anchors.fill: layoutGroup
            hoverEnabled: !LVSystemInfo.isMobile
            onClicked: {
                if(!viewModel.isEnablePCLayoutPatterns()){
                    return;
                }
                if (ignore === true) {
                    ignore = false;
                    return;
                }

                ignore = true;
                layoutSelectLoader.show()
                layoutGuideLoader.closeWindow()
            }
            onEntered: {
                ignore = layoutSelectLoader.item?.visible ?? false;
                isHovered = true
            }
            onExited: {
                isHovered = false
            }
        }

        Rectangle {
            visible: layoutOpt
            color: expanded ? LVColor.Transparency_White_010 : (layoutItemArea.isHovered ? LVColor.Alpha6W : "transparent")
            radius: 4
            anchors {
                fill: parent
            }
        }

        QUIButton {
            id: layoutButton
            visible: viewModel.isEnablePCLayoutPatterns()
            anchors {
                left: parent.left
                leftMargin: layoutOpt ? 2 : 0
                verticalCenter: parent.verticalCenter
            }
            iconHeight: 22
            iconWidth: 22
            radius: 4
            defaultColor: LVColor.Clear
            hoveredMaskColor: LVColor.White1A_Btn_Level3
            activedMaskColor: LVColor.Black1
            disabledMaskColor: LVColor.Clear
            defaultIconSource: layoutOpt ? (expanded ? "qrc:/VECreator/resources/windows/layout_entry_click_btn.svg" : "qrc:/VECreator/resources/windows/layout_entry_normal_btn.svg") : "qrc:/VECreator/resources/windows/layout_entry_btn.svg"
            disabledIconSource: defaultIconSource
            onClicked: {
                if(!viewModel.isEnablePCLayoutPatterns()){
                    return;
                }
                layoutSelectLoader.show()
            }
        }
        Text {
            id: layoutText
            visible: layoutButton.visible && layoutOpt && !layoutMenuHasOpened
            color: expanded ? LVColor.Text_Primary : LVColor.Text_Tertiary
            font: LVFont.SubtitleSemibold12
            horizontalAlignment: Text.AlignLeft
            text: i18n.tr("pc_layout_btn")
            verticalAlignment: Text.AlignVCenter
            anchors {
                left: layoutButton.right
                leftMargin: 2
                verticalCenter: parent.verticalCenter
            }
        }

        Image {
            id: arrowIcon
            asynchronous: true
            source: (layoutSelectLoader.active && layoutSelectLoader.item.visible) ? (layoutOpt ? "qrc:/VECreator/resources/windows/layout_entry_arrow_up.svg" : "qrc:/HomeScene/resources/arrow_up.svg") : (layoutOpt ? "qrc:/VECreator/resources/windows/layout_entry_arrow_down.svg" : "qrc:/HomeScene/resources/arrow_down.svg")
            sourceSize: layoutOpt ? Qt.size(16, 16) : Qt.size(12, 7)
            visible: layoutButton.visible

            anchors {
                left: layoutText.visible ? layoutText.right : layoutButton.right
                leftMargin: 2
                verticalCenter: parent.verticalCenter
            }
        }
    }

    Loader {
        id: layoutSelectLoader
        active: false
        anchors.fill: parent
        asynchronous: false

        function show() {
            active = true;
            let y = layoutItem.mapToItem(root, layoutItem.width * 0.5, layoutItem.height).y;
            let x = layoutItem.mapToItem(root, layoutItem.width * 0.5, layoutItem.height).x - item.width * 0.5;
            item.popupInWindow(x, y);
        }

        sourceComponent: Component {
            LVMenu {
                Component {
                    id: separatorLine
                    LVMenu.LVMenuSeparator {
                    }
                }
                Component {
                    id: action_component
                    LVCheckableMenuItem {
                        checkable: false
                    }
                }
                Component {
                    id: action_component_new
                    LVLayoutMenuItem {
                        checkable: false
                    }
                }

                id: layoutMenu
                radius: viewModel.draftRatioOptimizeEnabled ? 4 : 8

                onVisibleChanged: {
                    if (visible) {
                        viewModel.currentLayoutMode();
                    }
                }

                function clearAllAction() {
                    while (layoutMenu.count > 0) {
                        layoutMenu.takeItem(0)
                    }
                }

                onAboutToShow: {
                    clearAllAction()
                    let menu_list = viewModel.layoutList
                    for (let index = 0; index < menu_list.length; ++index) {
                        let ac = viewModel.draftRatioOptimizeEnabled ? action_component_new : action_component
                        let action = ac.createObject(layoutMenu, {
                            text: menu_list[index],
                            itemDesc: viewModel.draftRatioOptimizeEnabled ? viewModel.layoutDescList[index] : "",
                            itemIconUrl: viewModel.draftRatioOptimizeEnabled ? viewModel.layoutIconList[index] : "",
                            checked: viewModel.layoutModeIndex === index
                        })
                        action.triggered.connect(function() {
                            viewModel.setLayoutModeIndex(index, true);
                        });
                        action.enabled = Qt.binding(function () {
                            return viewModel.isLayoutActionEnable(index);
                        });
                        layoutMenu.insertItem(index, action)
                    }
                    if (EditorLayoutMgr.layoutUpgradeEnable) {
                        let line = separatorLine.createObject();
                        layoutMenu.insertItem(4, line)
                    }

                    if (!EditorLayoutMgr.layoutUpgradeEnable && viewModel.textEditModeEnable()) {
                        let line = separatorLine.createObject(layoutMenu);
                        layoutMenu.insertItem(2, line)
                    }
                }
                onAboutToHide: {
                    clearAllAction()
                }
            }
        }
    }

    UseGuideNew {
        id: layoutGuideLoader
        property bool hasBeenClicked: false
        transientParent: root.Window.window
        bubbleType: PopupWinMgrDefine.UserBubbleLayout
        scene: PopupWinMgrDefine.kEditorScene
        needWindow: true
        text: i18n.tr("pc_vertical_layout_tooltip")
        btnText: i18n.tr("pc_vertical_layout_tooltip_btn")
        direction: "down"
        visible: guideLoaderActive
        hasVideo: true
        deltaXOffset: 0.5 * width - 12
        objHOffset: 0
        objHCenter: false
        width:LVFusionConfig.fusionUIComponentV2On ? 184 : 196
        autoplay: hasVideo
        parent: layoutItem
        enableAutoClose: true
        autoCloseMsec: 5000
        z: 320
        guideLoaderActive: {
            return root.viewModel &&
                root.viewModel.layoutUseGuideVisible &&
                root.visible &&
                root.Window.window &&
                root.Window.window.visible &&
                (root.Window.window.visibility != Window.Minimized)
        }
        guideLoaderVisible: guideLoaderActive
        content: AnimatedImage {
            id: player_image
            smooth: true
            visible: true
            playing: visible
            asynchronous: true
            antialiasing: true
            width: 172
            height: 114
            fillMode: Image.PreserveAspectCrop
            source: "qrc:/VECreator/resources/windows/layout_guide.webp"
            layer.enabled: true
            layer.effect:
                OpacityMask {
                    maskSource:
                        Rectangle {
                            radius: 8
                            visible: false
                            width: player_image.width
                            height: player_image.height
                        }
                }
            onStatusChanged: {
                if (player_image.status == AnimatedImage.Ready) {
                    player_image.visible = true
                }
            }
            MouseArea {
                anchors.fill: parent
                onClicked: mouse.accept = true
                onPressed: mouse.accept = true
                onPressAndHold: mouse.accept = true
                onReleased: mouse.accept = true
            }
        }
        Component.onCompleted:{
        }

        onHeightChanged: {
        }

        onNotifyViewed:{
            root.viewModel.layoutUseGuideVisible = false
            if (!hasBeenClicked) {
                root.viewModel.onLayoutUseGuideAutoClose()
            }
        }

        onCloseBtnClicked:{
            hasBeenClicked = true
            root.viewModel.onLayoutUseGuideOK()
        }

        function closeWindow() {
            if (layoutGuideLoader.visible) {
                root.viewModel.layoutUseGuideVisible = false
                layoutGuideLoader.closeUseGuidePanel()
                hasBeenClicked = false
            }
        }

        function moveWindow() {
            if (guideLoaderActive) {
                layoutGuideLoader.showWindow()
            }
        }

        function showWindow() {
            if (root.Window.window.visibility == Window.Minimized || root.Window.window.visibility == Window.Hidden) {
                return
            }
            x = layoutItem.mapToGlobal(layoutItem.width / 2, 0).x - (layoutGuideLoader.width / 2)
            y = layoutItem.mapToGlobal(0, layoutItem.height).y + 2

            if (guideLoaderActive) {
                layoutGuideLoader.showUseGuidePanel(x, y)
            }
        }
    }

    component SplitLine: Rectangle {
        color: LVColor.Black4
        height: 12
        width: 1
    }

   component ShortCutButton: QUIButton {
        id: shortcutImage
        iconHeight: 22
        iconWidth: 22
        radius: 4
        anchors.verticalCenter : parent.verticalCenter
        defaultColor: LVColor.Clear
        hoveredMaskColor: LVColor.White1A_Btn_Level3
        activedMaskColor: LVColor.Black1
        disabledMaskColor: LVColor.Clear
        defaultIconSource:"qrc:/VECreator/resources/windows/btn_help.svg"
        disabledIconSource: defaultIconSource
        onClicked: {
            LVWindowManager.showHelpDialog();
        }
    }

    component VipButton: MainTitleSubscribeView {
        id: vipSubscribeBtn
        property bool isShowVipRightsNumber: root.showVipFeatures && VipPurchaseSettings.enhancedSensorsAB && vipRightsNumber > 0
        property real vipRightsNumber: root.viewModel.vipRightsNumber
        height: 22
        containsMouse: vipSubscribeBtnMouseArea.isMouseIn
        MainTitleSubscribeMouseArea {
            id: vipSubscribeBtnMouseArea
            anchors.fill: parent
            hoverEnabled: true
            getSchemaUrl: function(){
                return vipSubscribeBtn.getBtnSchema()
            }
            onCardShowed: function(){
                root.viewModel.vipIconViewed = true
            }
            onAfterClicked: function(){
                root.viewModel.vipIconViewed = true
                vipSubscribeBtn.viewModel.trackClickEditPageVipEntrance("click")
            }
        }

        Rectangle {
            id: vipIconSuperscript
            color: LVColor.Brand_Primary_Default
            height: 8
            radius: 4
            visible: root.showVipFeatures && !root.viewModel.vipIconViewed
            width: 8

            anchors {
                right: parent.right
                top: parent.top
            }
        }
        Window {
            id: vipUseGuideItemWindow
            color: LVColor.Clear
            flags: isOSX ? (Qt.FramelessWindowHint | Qt.Tool | Qt.WindowDoesNotAcceptFocus) : (Qt.FramelessWindowHint | Qt.Tool)
            visible: false
            width: 176

            Item {
                anchors.fill: parent
                anchors.leftMargin: vipUseGuideItem.width / 2

                UseGuide {
                    id: vipUseGuideItem
                    anchors.left: parent.left
                    anchors.top: parent.top
                    closeBtnFont: Font.Bold
                    contentHeight: 0
                    direction: "down"
                    enableAutoClose: true
                    hasVideo: false
                    objHCenter: true
                    text: i18n.tr("sign_join_pro_use_all")
                    width: 176

                    onNotifyViewed: {
                        vipUseGuideItemWindow.visible = false;
                        vipUseGuideViewed();
                    }

                    AutoTestHelper {
                        targetWindow: vipUseGuideItemWindow
                    }
                }
            }
        }
    }

    component CopyrightButton: VEShellButton {
        leftPadding: 4
        rightPadding: 6
        title: i18n.tr("copyright_alert")
        defaultIconSource: "qrc:/VECreator/resources/windows/copyright_warning_icon_14x14.svg"
        iconSourceSize: Qt.size(14, 14)
        titleAlignment: Text.AlignHCenter
        type: VECType.VEShellButton_secondary
        width: 68
        height: 22
        defaultColor: LVColor.Fill_Button_Level3
        hoveredMaskColor: LVColor.Fill_Button_Level4
        activedMaskColor: LVColor.Alpha20B_Black_020
        disabledMaskColor: LVColor.Alpha4W_White_004

        onClicked: {
            console.log("pppp")
            let point = mapToGlobal(width / 2, height)
            viewModel.showCopyRightsPopupWindow(point.x, point.y)
            copyrightSuperscript.visible = false
        }

        Rectangle {
            id: copyrightSuperscript
            color: LVColor.Brand_Primary_Default
            height: 8
            radius: 4
            visible: copyrightCount > 0
            width: 8

            anchors {
                right: parent.right
                top: parent.top
            }
            Connections {
                target: root.viewModel
                function onCopyrightsCntChanged() {
                    if(viewModel.copyrightsCnt === 0){
                        copyrightSuperscript.visible = false
                    }
                }
                function onCopyrightsIncreasedChanged() {
                    if(viewModel.copyrightsIncreased)
                        copyrightSuperscript.visible = true
                }
            }
        }
    }

    component CCProButton: CCProRightInfoView {
        id: ccProSubscribeBtn
        barBottomPadding: root.height - height - y
        enableResourcePosition: root.viewModel.enableCCProEntranceResourcePosition
        containsMouse: ccProSubscribeBtnMouseArea.isMouseIn
        MainTitleSubscribeMouseArea {
            id: ccProSubscribeBtnMouseArea
            anchors.fill: parent
            hoverEnabled: true
            getSchemaUrl: function(){
                return ccProSubscribeBtn.getBtnSchema()
            }
            onCardShowed: function(){
                root.viewModel.vipIconViewed = true
            }
            onAfterClicked: function(){
                root.viewModel.vipIconViewed = true
                if(ccProSubscribeBtn.enableResourcePosition){
                    ccProSubscribeBtn.viewModel.trackClickEditPageVipEntrance("click")
                } else {
                    root.viewModel.reportVipEntranceTracking()
                }
            }
        }
    }

    component CreditSkeleton: Rectangle {
        id: skeleton
        required property bool loading
        property real sweepProgress: 0
        readonly property color baseColor: LVColor.Fill_Background_Level4
        radius: 4
        gradient: Gradient {
            orientation: Gradient.Horizontal
            GradientStop { position: Math.max(0, skeleton.sweepProgress - 0.3); color: skeleton.baseColor }
            GradientStop {
                position: skeleton.sweepProgress
                color: Qt.lighter(skeleton.baseColor, 1 + 0.3 * Math.sin(Math.PI * skeleton.sweepProgress))
            }
            GradientStop { position: Math.min(1, skeleton.sweepProgress + 0.3); color: skeleton.baseColor }
        }
        NumberAnimation on sweepProgress {
            from: 0
            to: 1
            duration: 1400
            loops: Animation.Infinite
            running: skeleton.loading && skeleton.visible
        }
    }

    component CreditsIconButton: QUIButton {
        id: creditsButton
        readonly property bool canBuyPoints: CAPCUT && AccountQmlContext.isLogin && AccountQmlContext.isUltraVip
        readonly property bool contentVisible: (!CAPCUT || root.viewModel.infinityAgentEnabled)
                                               && vipCreditsAmount.contentVisible
        Accessible.name: i18n.tr("aihub_creditshover_remainingpoints") + ": " + AccountQmlContext.creditAmount
        iconWidth: Math.max(12 + creditEntryContent.implicitWidth, 36)
        iconHeight: 22
        radius: 6
        Layout.alignment: Qt.AlignVCenter
        defaultColor: "transparent"
        activedMaskColor: LVColor.Alpha20B_Black_020
        disabledMaskColor: LVColor.Alpha4W_White_004
        visible: creditsButton.contentVisible
        onVisibleChanged: {
            if (!visible) {
                creditsPopup.hide()
            }
        }
        Rectangle {
            anchors.fill: parent
            radius: parent.radius
            color: vipCreditsAmountMouse.containsMouse ? LVColor.Fill_Button_Level4 : LVColor.Fill_Button_Level3
        }
        RowLayout {
            id: creditEntryContent
            anchors.centerIn: parent
            spacing: 8
            VipCreditsAmount {
                id: vipCreditsAmount
                animateBalanceChanges: CAPCUT && root.viewModel.infinityAgentEnabled
                alwaysShow: CAPCUT && root.viewModel.infinityAgentEnabled
                Layout.preferredWidth: itemWidth
                pageFrom: "editor_top_right_credit_bar"
                creditHeight: 18
                Layout.alignment: Qt.AlignVCenter
                jumpBtnVisible: false
                jumpBtnSpacing: 1
                creditIconSpacing: 2
                creditIconSize: 12
                creditIconSource: vip.IconCreditsWhite.source
                creditLetterSpacing: 0
                creditTextFont: Qt.font({ family: "CapCut Sans Text", pixelSize: 12, weight: Font.Medium })
                creditTextColor: "#FFFFFF"
            }
            Rectangle {
                visible: creditsButton.canBuyPoints
                Layout.preferredWidth: 0.5
                Layout.preferredHeight: 8
                color: Qt.rgba(1, 1, 1, 0.12)
            }
            Text {
                id: buyPointsText
                visible: creditsButton.canBuyPoints
                text: i18n.tr("aihub_purchasecredits")
                font: LVFont.SubtitleSemibold12
                color: "#00B8C8"
            }
        }
        MouseArea {
            id: vipCreditsAmountMouse
            anchors.fill: parent
            hoverEnabled: true
            onEntered: {
                closeCreditsPopup.stop()
                const position = creditsButton.mapToGlobal(creditsButton.width, creditsButton.height)
                const owner = creditsButton.Window.window
                if (!owner) {
                    return
                }
                creditsPopup.x = Math.max(owner.x, position.x - creditsPopup.width)
                creditsPopup.y = position.y + 8
                AccountQmlContext.refreshCreditBalance()
                vipCreditsAmount.sendGeneralAdTrack("show", "popup")
                creditsPopup.show()
            }
            onExited: closeCreditsPopup.restart()
            onClicked: function(mouse) {
                creditsPopup.hide()
                vipCreditsAmount.handleClicked()
            }
        }
        Timer {
            id: closeCreditsPopup
            interval: 200
            onTriggered: {
                if (!vipCreditsAmountMouse.containsMouse && !creditsPopupHover.hovered) {
                    creditsPopup.hide()
                }
            }
        }
        Connections {
            target: creditsButton.Window.window
            function onXChanged() { creditsPopup.hide() }
            function onYChanged() { creditsPopup.hide() }
            function onWidthChanged() { creditsPopup.hide() }
            function onHeightChanged() { creditsPopup.hide() }
            function onVisibleChanged() { creditsPopup.hide() }
        }
        Window {
            id: creditsPopup
            transientParent: creditsButton.Window.window
            flags: Qt.Tool | Qt.FramelessWindowHint | Qt.WindowDoesNotAcceptFocus
            color: "transparent"
            readonly property bool loading: AccountQmlContext.isLogin && AccountQmlContext.creditLoading
            readonly property var records: {
                if (!AccountQmlContext.isLogin) return []
                const breakdown = AccountQmlContext.creditBreakdown
                const rows = [
                    { label: i18n.tr("aihub_creditshover_membership"), amount: breakdown.membership },
                    { label: i18n.tr("aihub_creditshover_purchased"), amount: breakdown.purchased }
                ]
                const promoDetails = (breakdown.promoDetails || []).filter(function(detail) {
                    return Number(detail.residual_credits) > 0
                })
                const detailTotal = promoDetails.reduce(function(total, detail) {
                    return total + Number(detail.residual_credits)
                }, 0)
                if (promoDetails.length > 0 && detailTotal === Number(breakdown.promo)) {
                    promoDetails.forEach(function(detail) {
                        rows.push({ label: i18n.tr("aihub_creditshover_promo"), amount: detail.residual_credits,
                            expiresAt: Number(detail.credits_life_end) })
                    })
                } else {
                    rows.push({ label: i18n.tr("aihub_creditshover_promo"), amount: breakdown.promo })
                }
                return rows.filter(function(record) { return Number(record.amount) > 0 })
                    .sort(function(left, right) {
                        return (left.expiresAt > 0 ? left.expiresAt : Infinity)
                            - (right.expiresAt > 0 ? right.expiresAt : Infinity)
                    })
            }
            width: 306
            height: 160
            visible: false

            Rectangle {
                id: creditsPopupBackground
                anchors.fill: parent
                color: LVColor.Fill_Background_Level4
                radius: 8
                LayoutMirroring.enabled: Qt.application.layoutDirection === Qt.RightToLeft
                LayoutMirroring.childrenInherit: true
                Item {
                    anchors.fill: parent
                    z: 2
                    HoverHandler {
                        id: creditsPopupHover
                        onHoveredChanged: {
                            if (hovered) {
                                closeCreditsPopup.stop()
                            } else {
                                closeCreditsPopup.restart()
                            }
                        }
                    }
                }
                Item {
                    id: creditScrollBarTrack
                    LayoutMirroring.enabled: false
                    x: parent.width - width - 2
                    y: creditCard.y + creditScroll.y
                    width: 4
                    height: creditScroll.height
                }
                ColumnLayout {
                    id: creditCard
                    onImplicitHeightChanged: Qt.callLater(function() {
                        creditsPopup.height = Math.min(360, creditCard.implicitHeight + 32)
                    })
                    anchors.fill: parent
                    anchors.margins: 16
                    spacing: 16
                    Text {
                        Layout.fillWidth: true
                        text: i18n.tr("aihub_creditshover_remainingpoints")
                        color: "#D4D4D4"
                        font: LVFont.SubtitleRegular12
                        wrapMode: Text.Wrap
                    }
                    RowLayout {
                        id: creditAmountRow
                        Layout.topMargin: -4
                        Layout.fillWidth: true
                        spacing: 2
                        CreditSkeleton {
                            visible: creditsPopup.loading
                            loading: creditsPopup.visible && creditsPopup.loading
                            Layout.preferredWidth: 112
                            Layout.preferredHeight: 24
                        }
                        Item {
                            visible: creditsPopup.loading
                            Layout.fillWidth: true
                        }
                        Image {
                            visible: !creditsPopup.loading
                            source: vip.IconCreditsWhite.source
                            sourceSize: Qt.size(width * 2, height * 2)
                            Layout.preferredWidth: 12
                            Layout.preferredHeight: 12
                            Layout.alignment: Qt.AlignVCenter
                        }
                        Text {
                            Layout.fillWidth: true
                            visible: !creditsPopup.loading
                            text: AccountQmlContext.isLogin && AccountQmlContext.creditAmount.length > 0 ? AccountQmlContext.creditAmount : "—"
                            color: "#E0E0E0"
                            font.pixelSize: 28
                            font.weight: Font.Medium
                            elide: Text.ElideRight
                        }
                        LVButton {
                            text: creditsButton.canBuyPoints ? i18n.tr("aihub_purchasecredits") : i18n.tr("aihub_purchasevip")
                            primary: true
                            Layout.maximumWidth: 160
                            Layout.minimumHeight: 28
                            Layout.maximumHeight: 28
                            widthPadding: 24
                            implicitWidth: textItem.implicitWidth + widthPadding
                            implicitHeight: 28
                            textWidth: Math.max(0, width - widthPadding)
                            textHorizontalAlignment: Text.AlignHCenter
                            textElide: Text.ElideRight
                            ToolTip.visible: containsMouse && textTruncated
                            ToolTip.text: text
                            onClicked: {
                                creditsPopup.hide()
                                if (creditsButton.canBuyPoints) {
                                    vipCreditsAmount.handleClicked()
                                } else {
                                    AccountQmlContext.openVipPage(vipCreditsAmount.pageFrom, {}, {
                                        locate_tab: AccountQmlContext.isLogin && AccountQmlContext.isVipOrGroupVip
                                                    && !AccountQmlContext.isStandardVip ? "ultra" : "vip"
                                    })
                                }
                            }
                        }
                    }
                    Rectangle { Layout.fillWidth: true; implicitHeight: 1; color: "#363636" }
                    Text {
                        Layout.fillWidth: true
                        visible: creditsPopup.loading || creditsPopup.records.length > 0
                        text: i18n.tr("aihub_creditshover_detail")
                        color: "#909090"
                        wrapMode: Text.Wrap
                    }
                    ColumnLayout {
                        visible: creditsPopup.loading
                        Layout.fillWidth: true
                        spacing: 4
                        CreditSkeleton {
                            loading: creditsPopup.visible && creditsPopup.loading
                            Layout.preferredWidth: 112
                            Layout.preferredHeight: 14
                        }
                        CreditSkeleton {
                            loading: creditsPopup.visible && creditsPopup.loading
                            Layout.preferredWidth: 236
                            Layout.preferredHeight: 10
                        }
                    }
                    Flickable {
                        id: creditScroll
                        visible: !creditsPopup.loading && creditsPopup.records.length > 0
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        Layout.minimumHeight: 0
                        Layout.bottomMargin: -creditCard.spacing
                        Layout.preferredHeight: creditRecords.implicitHeight + creditCard.spacing
                        contentWidth: width
                        contentHeight: creditRecords.implicitHeight + creditCard.spacing
                        clip: true
                        flickableDirection: Flickable.VerticalFlick
                        boundsBehavior: Flickable.StopAtBounds
                        ScrollBar.vertical: ScrollBar {
                            parent: creditScrollBarTrack
                            LayoutMirroring.enabled: false
                            policy: ScrollBar.AsNeeded
                            visible: creditScroll.visible && creditScroll.contentHeight > creditScroll.height
                            anchors.top: parent.top
                            anchors.right: parent.right
                            height: parent.height
                            padding: 0
                            background: null
                            contentItem: Rectangle {
                                implicitWidth: 4
                                radius: 2
                                color: Qt.rgba(1, 1, 1, 0.08)
                            }
                        }
                        ColumnLayout {
                            id: creditRecords
                            implicitWidth: width
                            width: creditScroll.width - 8
                            spacing: 16
                            Repeater {
                                model: creditsPopup.records
                                ColumnLayout {
                                    required property var modelData
                                    required property int index
                                    Layout.fillWidth: true
                                    spacing: 16
                                    Layout.minimumHeight: implicitHeight
                                    RowLayout {
                                        id: creditRecordRow
                                        Layout.fillWidth: true
                                        spacing: 12
                                        ColumnLayout {
                                            Layout.fillWidth: true
                                            spacing: 4
                                            Text {
                                                Layout.fillWidth: true
                                                text: modelData.label
                                                color: "#E0E0E0"
                                                font: LVFont.SubtitleMedium14
                                                wrapMode: Text.Wrap
                                            }
                                            Text {
                                                Layout.fillWidth: true
                                                visible: modelData.expiresAt > 0 && !isNaN(expiryDate.getTime())
                                                readonly property date expiryDate: new Date(Number(modelData.expiresAt) * 1000)
                                                text: visible ? i18n.tr("aihub_creditshover_expires").arg(Qt.formatDate(expiryDate, "yyyy-MM-dd")) : ""
                                                color: "#949494"
                                                font: LVFont.SubtitleRegular12
                                                wrapMode: Text.Wrap
                                            }
                                        }
                                        Text {
                                            Layout.maximumWidth: creditRecords.width / 2
                                            text: modelData.amount
                                            color: "#E0E0E0"
                                            font: LVFont.SubtitleMedium14
                                            elide: Text.ElideRight
                                        }
                                    }
                                    Rectangle {
                                        visible: index < creditsPopup.records.length - 1
                                        Layout.fillWidth: true
                                        implicitHeight: 1
                                        color: "#363636"
                                    }
                                }
                            }
                        }
                    }
                    Rectangle {
                        Layout.fillWidth: true
                        implicitHeight: 1
                        color: "#363636"
                        visible: creditsPopup.loading || creditsPopup.records.length > 0
                    }
                    Button {
                        Layout.fillWidth: true
                        Layout.leftMargin: -16
                        Layout.rightMargin: -16
                        Layout.topMargin: -16
                        Layout.bottomMargin: -16
                        font: LVFont.SubtitleMedium14
                        implicitHeight: Math.max(16, contentItem.implicitHeight) + topPadding + bottomPadding
                        leftPadding: 16
                        rightPadding: 40
                        topPadding: 16
                        bottomPadding: 16
                        hoverEnabled: true
                        text: i18n.tr("aihub_creditshover_usagedetails")
                        contentItem: Text {
                            text: parent.text
                            color: "#E0E0E0"
                            font: LVFont.SubtitleMedium14
                            wrapMode: Text.Wrap
                            horizontalAlignment: Text.AlignLeft
                            verticalAlignment: Text.AlignVCenter
                        }
                        Image {
                            source: "qrc:/VipBiz/core/component/resources/common/chevron-right-bold.svg"
                            sourceSize: Qt.size(width * 2, height * 2)
                            width: 12
                            height: 12
                            anchors.right: parent.right
                            anchors.rightMargin: 20
                            anchors.verticalCenter: parent.verticalCenter
                        }
                        background: Rectangle { color: parent.hovered ? "#3B3B3B" : "transparent"; radius: 8 }
                        onClicked: {
                            creditsPopup.hide()
                            vipCreditsAmount.sendGeneralAdTrack("click_to_credit_center", "popup")
                            AccountQmlContext.openCreditsCenter(vipCreditsAmount.pageFrom, {}, true)
                        }
                    }
                }
            }
        }
    }

    Window {
        id: copyrightMaterialMatchedGuideWindow
        color: LVColor.Clear
        flags: isOSX ? (Qt.FramelessWindowHint | Qt.Tool | Qt.WindowDoesNotAcceptFocus) : (Qt.FramelessWindowHint | Qt.Tool)
        visible: false
        width: 176

        Item {
            anchors.fill: parent
            anchors.leftMargin: copyrightMaterialMatchedGuideItem.width / 2

            UseGuide {
                id: copyrightMaterialMatchedGuideItem
                anchors.left: parent.left
                anchors.top: parent.top
                closeBtnFont: Font.Bold
                contentHeight: 0
                direction: "down"
                enableAutoClose: true
                hasVideo: false
                objHCenter: true
                text: i18n.tr(LVSystemInfo.isMobile ? "pc_text2video_match_check_pad" : "pc_text2video_match_check").arg(root.viewModel.vipRightsNumber)
                width: 176

                onNotifyViewed: {
                    copyrightMaterialMatchedGuideWindow.visible = false;
                    root.viewModel.showCopyrightMaterialMatchedGuideViewed = true
                }

                AutoTestHelper {
                    targetWindow: copyrightMaterialMatchedGuideWindow
                }
            }
        }
    }

    component ReviewShareButton: VEShellButton {
        id: reviewShareBtn
        property bool ignore: false
        property bool showMenuMode: false

        defaultIconSource: "qrc:/VECreator/resources/windows/icon_review_button.svg"
        height: 22
        hoverEnabled: true
        title: i18n.tr("pc_sharereview_button_share")
        type: VECType.VEShellButton_secondary
        defaultColor: LVColor.Fill_Button_Level3
        hoveredMaskColor: LVColor.Fill_Button_Level4
        activedMaskColor: LVColor.Alpha20B_Black_020
        disabledMaskColor: LVColor.Alpha4W_White_004

        width: showMenuMode ? 64 : 54

        onClicked: {
            if (showMenuMode) {
                if (ignore) {
                    ignore = false;
                    return;
                }
                ignore = true;
                reviewMenu.show();
            } else {
                root.viewModel.openReviewShareWindow();
            }
        }
        onVisibleChanged: {
            reviewMessageGuide.moveWindow()
        }
        Component.onCompleted:{
            reviewMessageGuide.moveWindow()
            if (visible) {
                root.viewModel.trackReviewButtonShow()
            }
        }
        onPositionChanged: {
            reviewMessageGuide.moveWindow()
            return;
        }

        LVSVGImage {
            anchors.right: parent.right
            anchors.rightMargin: 4
            anchors.verticalCenter: parent.verticalCenter
            rotation: reviewMenu.isShowing() ? 180 : 0
            source: "qrc:/VECreator/resources/windows/review_arrow.svg"
            visible: parent.showMenuMode
        }
        Rectangle {
            anchors.right: parent.right
            anchors.top: parent.top
            color: LVColor.Brand_Primary_Default
            height: 8
            radius: 4
            visible: parent.showMenuMode && viewModel.reviewMessageUnread > 0
            width: 8
        }
        Text {
            Accessible.description: "MainWindowTitleBarReviewBtn"
        }
    }

    component CCReviewShareButton: VEShellButton {
        property bool hasTrackVisible: false

        function trackVisible(){
            if(!visible) return
            if(hasTrackVisible) return
            hasTrackVisible = true
            CCWebReviewProperty.trackReviewEditEntry("show")
        }

        defaultIconSource: "qrc:/VECreator/resources/windows/icon_review_button.svg"
        height: 22
        hoverEnabled: true
        title: i18n.tr("pc_sharereview_button_share")
        type: VECType.VEShellButton_secondary
        defaultColor: LVColor.Fill_Button_Level3
        hoveredMaskColor: LVColor.Fill_Button_Level4
        activedMaskColor: LVColor.Alpha20B_Black_020
        disabledMaskColor: LVColor.Alpha4W_White_004

        onClicked: {
            CCWebReviewProperty.trackReviewEditEntry("click")
            root.viewModel.openReviewShareWindow()

        }
        onPositionChanged: {
            return;
        }
        onVisibleChanged:{
            trackVisible()
        }
        Component.onCompleted: {
            trackVisible()
        }
    }

    Loader {
        id: reviewMenu
        function isShowing() {
            return item?.visible ?? false;
        }
        function show() {
            active = true;
            let y = reviewShareButton.mapToItem(root, reviewShareButton.width * 0.5, reviewShareButton.height).y;
            let x = reviewShareButton.mapToItem(root, reviewShareButton.width * 0.5, reviewShareButton.height).x - item.width * 0.5;
            item.popupInWindow(x, y);
        }

        active: false
        visible: active

        sourceComponent: MainWindowReviewMenu {
            unreadCount: viewModel.reviewMessageUnread

            onPublishReviewClick: {
                root.viewModel.openReviewShareWindow();
            }
            onShowReviewClick: {
                root.viewModel.clickReviewMessage();
            }
            onVisibleChanged: {
                if (visible) {
                    viewModel.currentLayoutMode();
                }
            }
        }
    }

    component TemplatePublishButton: VEShellButton {
        defaultIconSource: "qrc:/VECreator/resources/windows/icon_publish_template.svg"
        title: CAPCUT ? i18n.tr("pc_template_release_template") : i18n.tr("pc_post_template")
        hoverEnabled: true
        type: VECType.VEShellButton_secondary
        defaultColor: LVColor.Fill_Button_Level3
        hoveredMaskColor: LVColor.Fill_Button_Level4
        activedMaskColor: LVColor.Alpha20B_Black_020
        disabledMaskColor: LVColor.Alpha4W_White_004
        onClicked: {
            publishViewModel.onClicked()
        }
    }

    Connections {
        target: publishViewModel
        function onButtonMenuShow() {
            publishSelectLoader.show()
        }
    }

    Loader {
        id: publishSelectLoader
        active: false
        anchors.fill: parent
        asynchronous: false

        function show() {
            active = true;
            let y = templatePublishBtn.mapToItem(root, templatePublishBtn.width * 0.5, templatePublishBtn.height).y;
            let x = templatePublishBtn.mapToItem(root, templatePublishBtn.width * 0.5, templatePublishBtn.height).x - item.width * 0.5;
            item.popupInWindow(x, y);
        }
        sourceComponent: Component {
            TemplatePublishMenu {
                id: publishMenu
                publishViewModel: root.publishViewModel
                onItemTriggered: {
                    publishSelectLoader.active = false;
                }
            }
        }
    }

    component ExportButton: VEShellButton {
        Accessible.name: "MainWindowTitleBarExportBtn"
        defaultIconSource: isVip ? "qrc:/VECreator/resources/windows/btn_export_black.svg" : "qrc:/VECreator/resources/windows/btn_export.svg"
        hoverEnabled: true
        title: i18n.tr("pc_export")
        type: VECType.VEShellButton_primary

        Component.onCompleted: {
            OOBEWindowViewModel.addHighlightItem(OOBEWindowViewModel.SCENE_EXPORT, this);
            OOBEWindowViewModel.setGuideItem(OOBEWindowViewModel.GUIDE_ITEM_EXPORT, this);
        }

        height: 22
        onClicked: {
            root.openCapExportMenu("click");
        }
        onPositionChanged: {
            return;
        }

        onEntered: {
        }
        onExited: {
        }

        Text {
            Accessible.description: "MainWindowTitleBarExportBtn"
        }
        property VipProperty vipProperty: VipProperty { identifier: vip.export_ability }
        isVip: CAPCUT && vipProperty.isVip
        textDefaultColor: isVip ? "#090C14" : LVColor.White00
        VipFeatureIcon {
            vipIdentifier: vip.export_ability
            anchors.right: parent.right
            anchors.bottom: parent.top
            anchors.bottomMargin: -4
            sceneType: VipFeatureIconType.UseScene_button
            iconSizeType: VipFeatureIconType.IconSizeType_small
            activeType: VipFeatureIcon.ActiveType.Pro
        }
    }

    Connections {
         target: root.Window.window

         onXChanged: {
             reviewMessageGuide.moveWindow();
             moveCopyrightMaterialMatchedGuideWindow()
         }
         onYChanged: {
             reviewMessageGuide.moveWindow();
             moveCopyrightMaterialMatchedGuideWindow()
         }
         onWidthChanged: {
             reviewMessageGuide.moveWindow();
             moveCopyrightMaterialMatchedGuideWindow()
         }
         onHeightChanged: {
             reviewMessageGuide.moveWindow();
             moveCopyrightMaterialMatchedGuideWindow()
         }
    }

    UseGuideNew {
        id: reviewMessageGuide
        needWindow: true
        transientParent: root.Window.window
        bubbleType: PopupWinMgrDefine.UserBubbleClickShareOtherReview
        scene: PopupWinMgrDefine.kEditorScene
        text: i18n.tr("click_share_other_review")
        direction: "down"
        visible: CAPCUT ? false : guideLoaderActive
        hasVideo: false
        deltaXOffset: width*0.5 - 12
        objHOffset: 0
        objHCenter: false
        width:176+12
        autoplay: false
        z: 320
        guideLoaderActive: {
            console.log("UserBubbleClickShareOtherReview", reviewShareButton.visible, !WebReviewSetting.enableQuickEntryGuideViewed, PopupWindowMgr.EnableShowUseBubble(PopupWinMgrDefine.UserBubbleClickShareOtherReview))
            return CAPCUT ? false : reviewShareButton.visible && !WebReviewSetting.enableQuickEntryGuideViewed && PopupWindowMgr.EnableShowUseBubble(PopupWinMgrDefine.UserBubbleClickShareOtherReview)
        }
        guideLoaderVisible: guideLoaderActive

        onNotifyViewed:{
            WebReviewSetting.enableQuickEntryGuideViewed = true;
        }

        onCloseBtnClicked:{

        }

        function closeWindow() {
            if (reviewMessageGuide.visible) {
                reviewMessageGuide.closeUseGuidePanel()
            }
        }

        function moveWindow() {
            console.log("reviewMessageGuide: moveWindow");
            if (reviewMessageGuide.visible) {
                reviewMessageGuide.showWindow();
            }
        }

        function showWindow() {
            console.log("reviewMessageGuide: showWindow, start. visible = ", reviewMessageGuide.visible)
            if (root.Window.window.visibility == Window.Minimized || root.Window.window.visibility == Window.Hidden) {
                return
            }
            x = reviewShareButton.mapToGlobal(0, 0).x - reviewMessageGuide.deltaXOffset + reviewShareButton.width/2
            y = reviewShareButton.mapToGlobal(0, reviewShareButton.height).y + 2
            reviewMessageGuide.showUseGuidePanel(x, y)
            console.log("reviewMessageGuide: showWindow, show");
        }
    }

    Loader {
        id: templatePublishGuide
        active: templatePublishBtn.visible && publishViewModel.isShowGuide && PopupWindowMgr.EnableShowUseBubble(PopupWinMgrDefine.UserBubblePublishTemplate)
        visible: active

        sourceComponent: Popup {
            bottomInset: 0
            implicitHeight: guide.height
            implicitWidth: guide.width
            leftInset: 0
            margins: 0
            rightInset: 0
            topInset: 0
            x: templatePublishBtn.x + templatePublishBtn.width * 0.5 - width * 0.5 - 6
            y: templatePublishBtn.y + templatePublishBtn.height

            background: Rectangle {
                color: LVColor.Clear
            }

            UseGuide {
                id: guide
                deltaXOffset: width / 2 - 12
                direction: "down"
                text: i18n.tr("pc_zhonger_text_post_template")
                x: 0
                y: 0
                enablePannelClose: true
                onNotifyViewed: {
                }

                onClosePanelClicked: {
                    publishViewModel.onCloseBtnClicked()
                }

                onCloseBtnClicked: {
                    publishViewModel.onCloseBtnClicked()
                }

                onVisibleChanged: {
                    if (!visible) {
                        close();
                    }
                }
            }
        }

        onLoaded: {
            templatePublishGuide.active = true;
            item.open();
        }

        AutoTestHelper {
        }
    }

    Loader {
        id: teamTemplatePublishGuide
        active: templatePublishBtn.visible && publishViewModel.isShowTeamTemplateGuide && PopupWindowMgr.EnableShowUseBubble(PopupWinMgrDefine.UserBubblePubishTeamTemplate)
        visible: active

        sourceComponent: Popup {
            bottomInset: 0
            implicitHeight: teamTemplateGuide.height
            implicitWidth: teamTemplateGuide.width
            leftInset: 0
            margins: 0
            rightInset: 0
            topInset: 0
            x: templatePublishBtn.x + templatePublishBtn.width * 0.5 - width * 0.5 - 6
            y: templatePublishBtn.y + templatePublishBtn.height

            background: Rectangle {
                color: LVColor.Clear
            }

            UseGuide {
                id: teamTemplateGuide
                deltaXOffset: width / 2 - 12
                direction: "down"
                text: i18n.tr("pc_template_release_share")
                x: 0
                y: 0
                enablePannelClose: true
                onNotifyViewed: {
                }

                onClosePanelClicked: {
                    publishViewModel.onTeamTemplateGuideClosed()
                }

                onCloseBtnClicked: {
                    publishViewModel.onTeamTemplateGuideClosed()
                }

                onVisibleChanged: {
                    if (!visible) {
                        close();
                    }
                }
            }
        }

        onLoaded: {
            if (templatePublishGuide.item == null) {
                item.open();
            }
        }

        AutoTestHelper {
        }
    }

    Connections {
        target: MainWindowDeepLinkAssistant

        function onMainWindowLayoutChanged(mode) {
            root.viewModel.setLayoutModeIndex(mode)
        }
    }
}
