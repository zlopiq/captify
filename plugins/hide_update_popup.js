const plugin = {
  id: "hide_update_popup",
  name: "Hide Update Popup",
  version: "1.0.0",
  author: "zlopiq",
  description: "Hides the CapCut update popup when you open the app.",
  onLoad: function (api) {
    api.hideClass("UpdateDialogUI")
  },
  onRun: function (api) {
    var hits = api.find("UpdateDialogUI")
    for (var i = 0; i < hits.length; i++) {
      try { hits[i].visible = false } catch (e) { }
    }
    api.hideClass("UpdateDialogUI")
    api.log("Hid " + hits.length + " update popup(s)")
  }
}
