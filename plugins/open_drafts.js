const plugin = {
  id: "open_drafts",
  name: "Quick Drafts Folder",
  version: "1.0.0",
  author: "zlopiq",
  description: "Opens your CapCut projects folder.",
  onRun: function(api) {
    if (api.paths && api.paths.drafts) {
      api.openFolder(api.paths.drafts)
      api.log("Opened " + api.paths.drafts)
    } else {
      api.log("CapCut drafts folder not found")
    }
  }
}
