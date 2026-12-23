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

# `base` with what `changes` has, going into records. Not a merge, which fails
# where both have a value.
let rec change = fun base changes =>
  if std.is_record base && std.is_record changes then
    (std.record.filter (fun name _ => !(std.record.has_field name changes)) base)
    & (std.record.map (fun name value => if std.record.has_field name base then change base."%{name}" value else value) changes)
  else
    changes
in
# A theme from one that takes itself, as it is with the changes of the
# definition, which can take it too.
let theme = fun make changes =>
  let rec self = change (make self) (if std.is_function changes then changes self else changes) in
  std.record.filter (fun name _ => name != "vars") self
  & {
    keyboards | force = std.record.filter (fun name _ => name != "keys") self.keyboards,
  }
in

fun dir jp_glyphs touch definition =>
  let fonts = {
    montserrat = "%{dir}/fonts/montserrat.ttf",
    noto_sans_jp = "%{dir}/fonts/noto-sans-jp.ttf",
  }
  in
  let glyphs = {
    ascii = " !\"#$%&'()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\]^_`abcdefghijklmnopqrstuvwxyz{|}~",
    japanese =
      std.string.split "\n" jp_glyphs
      |> std.array.filter (fun line => !(std.string.is_match "^#" line))
      |> std.string.join "",
  }
  in
  let parts = { include [fonts, glyphs], tabler = "%{dir}/themes/tabler", extend = std.array.reduce_left change } in
  let bundled = {
    include [fonts, glyphs],
    themes.touch = theme (touch parts),
  }
  in
  (definition bundled) | Resources
