const plugin = {
  id: "oled_enhancer",
  name: "OLED Pure Black Panels",
  version: "1.2.0",
  author: "Captify Community",
  description: "Deepens all CapCut dark panels and backgrounds to true OLED black.",
  onLoad: function(api) {
    api.mapColors({
      "#070709": "#000000",
      "#121212": "#000000",
      "#141414": "#000000",
      "#1b1b1c": "#050507",
      "#1c1c1c": "#050507",
      "#1f1f1f": "#08080a",
      "#202023": "#08080a",
      "#202426": "#08080a",
      "#252528": "#0a0a0d",
      "#262626": "#0a0a0d",
      "#282829": "#0c0c10",
      "#29292d": "#0d0d11",
      "#303030": "#101014",
      "#343337": "#121216",
      "#3a383d": "#141418",
      "#3b3b3b": "#141418"
    })
  },
  onRun: function(api) {
    this.onLoad(api)
    api.log("Applied OLED black panel mapping")
  }
}
