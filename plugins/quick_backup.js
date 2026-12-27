const plugin = {
  id: "quick_backup",
  name: "Quick Project Backup",
  version: "1.0.0",
  author: "Captify Core",
  description: "One-click timestamped backup of your newest CapCut draft into Captify backups.",
  onRun: function(api) {
    if (!api.project || !api.project.dir) {
      api.log("No active CapCut project found")
      return
    }
    var stamp = Math.floor(Date.now() / 1000)
    var dest = api.paths.backups + "\\" + api.project.name + "_" + stamp
    api.mkdir(dest)
    api.exec("robocopy", [api.project.dir, dest, "/E", "/NFL", "/NDL", "/NJH", "/NJS"])
    api.log("Backing up " + api.project.name + " -> " + dest)
  }
}
