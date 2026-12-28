const plugin = {
  id: "p4f",
  name: "P4F",
  version: "1.0.0",
  author: "zlopiq",
  description: "Export Pro projects for free and hide Pro badges.",
  onLoad: function(api) {
    api.setExportInterceptor(true)
    api.setP4fVisuals(true)
  },
  onUnload: function(api) {
    api.setExportInterceptor(false)
    api.setP4fVisuals(false)
  },
  onRun: function(api) {
    if (!api.project || !api.project.name) {
      api.log("Open a project first")
      return
    }
    api.triggerCce()
    api.log("Started P4F export for " + api.project.name)
  }
}
