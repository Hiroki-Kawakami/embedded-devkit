fun { fonts, glyphs, themes, .. } =>
let text = fun px => { size = px, file = fonts.montserrat, variation.wght = 400, glyph = [glyphs.ascii, "…›°"] } in
let japanese = fun px => {
  size = px,
  file = fonts.noto_sans_jp,
  variation.wght = 400,
  bpp = 2,
  glyph = [glyphs.japanese],
}
in
{
  font = {
    caption_20 = text 20,
    body_24 = text 24,
    jp_20 = japanese 20,
    jp_24 = japanese 24,
    title_28 = text 28,
    jp_28 = japanese 28,
    icon_28 = {
      size = 28,
      icon = { wifi = "icons/wifi.svg", battery = "icons/battery-3.svg" },
    },
    icon_40 = {
      size = 40,
      icon = {
        wifi = "icons/wifi.svg",
        folder = "icons/folder-filled.svg",
        file = "icons/file.svg",
        photo = "icons/photo.svg",
        movie = "icons/movie.svg",
        music = "icons/music.svg",
      },
    },
  },
  theme.touch = themes.touch {
    fonts = {
      title = ["title_28", "jp_28"],
      body = ["body_24", "jp_24"],
      caption = ["caption_20", "jp_20"],
    },
  },
}
