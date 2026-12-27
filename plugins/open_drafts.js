const plugin = {
  id: "open_drafts",
  name: "Quick Drafts Folder",
  version: "1.0.0",
  author: "Captify Community",
  description: "Opens your active CapCut Drafts folder immediately in Windows Explorer.",
  onRun: function(api) {
    if (api.paths && api.paths.drafts) {
      api.openFolder(api.paths.drafts)
      api.log("Opened " + api.paths.drafts)
    } else {
      api.log("CapCut drafts folder not found")
    }
  }
}
