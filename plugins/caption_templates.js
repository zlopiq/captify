const plugin = {
  id: "caption_templates",
  name: "My Captions",
  version: "1.0.0",
  author: "zlopiq",
  description: "Save and reuse caption styles in My templates tab if  u click on a caption.",
  onLoad: function (api) {
    api.setCaptionTemplates(true)
  },
  onUnload: function (api) {
    api.setCaptionTemplates(false)
  }
}
