const plugin = {
  id: "compoundclipexporter",
  name: "CompoundClipExporter",
  version: "1.0.0",
  author: "zlopiq",
  description: "Auto-compounds your timeline, pre-processes it, decrypts/exports to your chosen folder, then uncompounds back.",
  onLoad: function(api) {
    api.setExportInterceptor(true)
  },
  onUnload: function(api) {
    api.setExportInterceptor(false)
  },
  onRun: function(api) {
    if (!api.project || !api.project.name) {
      api.log("Open a project in the Editor first")
      return
    }
    api.triggerCce()
    api.log("Started CCE export for " + api.project.name)
  }
}
