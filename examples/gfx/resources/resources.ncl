fun { fonts, glyphs, .. } =>
let text = fun px weight => { size = px, file = fonts.montserrat, variation.wght = weight, glyph = [glyphs.ascii] } in
{
  font = {
    title_40 = text 40 600 & { embed = true },
    body_24 = text 24 400,
    jp_24 = {
      size = 24,
      file = fonts.noto_sans_jp,
      variation.wght = 400,
      bpp = 2,
      glyph = [glyphs.japanese],
    },
    icon_40 = {
      size = 40,
      icon = {
        wifi = "icons/wifi.svg",
        folder = "icons/folder-filled.svg",
        battery = "icons/battery-3.svg",
      },
    },
  },
  image.disc = { file = "disc.png", format = 'ARGB8888 },
}
