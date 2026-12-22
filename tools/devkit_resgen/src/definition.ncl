# Calls a definition with what is bundled, and checks what it returns. See
# docs/resources.md.
let Positive = std.contract.from_predicate (fun n => std.is_number n && n > 0 && n <= 65535 && std.number.is_integer n) in
let Bpp = std.contract.from_predicate (fun n => std.array.elem n [1, 2, 4]) in

let TextFont = {
  file | String,
  glyph | Array String | optional,
  variation | { _ | Number } | optional,
  size | Positive,
  bpp | Bpp | optional,
  compress | Bool | optional,
  embed | Bool | optional,
}
in
let IconFont = {
  icon | { _ | String },
  size | Positive,
  bpp | Bpp | optional,
  compress | Bool | optional,
  embed | Bool | optional,
}
in
let Font =
  std.contract.custom (fun label value =>
    let has = fun field => std.is_record value && std.record.has_field field value in
    if has "file" && has "icon" then
      'Error { message = "a font has `file` or `icon`, not both" }
    else if has "file" then
      std.contract.check TextFont label value
    else if has "icon" then
      std.contract.check IconFont label value
    else
      'Error { message = "a font needs `file` or `icon`" })
in
let Image = {
  file | String,
  format | [| 'RGB565, 'BGR888, 'ARGB8888, 'A8, 'L8 |],
  width | Positive | optional,
  height | Positive | optional,
  embed | Bool | optional,
}
in
let Resources = {
  font | { _ | Font } | optional,
  image | { _ | Image } | optional,
  theme | { _ | Dyn } | optional,
}
in

fun dir jp_glyphs definition =>
  let bundled = {
    fonts = {
      montserrat = "%{dir}/montserrat.ttf",
      noto_sans_jp = "%{dir}/noto-sans-jp.ttf",
    },
    glyphs = {
      ascii = " !\"#$%&'()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\]^_`abcdefghijklmnopqrstuvwxyz{|}~",
      japanese =
        std.string.split "\n" jp_glyphs
        |> std.array.filter (fun line => !(std.string.is_match "^#" line))
        |> std.string.join "",
    },
  }
  in
  (definition bundled) | Resources
