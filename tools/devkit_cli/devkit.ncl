# The library that every devkit.ncl receives as `devkit`, and the evaluation
# of a build from those files. See docs/configuration.md.
let FIXED = "devkit:fixed" in
let REPLACE = "devkit:replace" in
let OPTION = "devkit:option" in
let VIEW = "devkit:view" in
let LAYER = "devkit:layer" in

let has = fun key value => std.is_record value && std.record.has_field key value in
let get_or = fun key fallback record => if std.record.has_field key record then record."%{key}" else fallback in
let join = fun path => std.string.join "." path in

# Fields of a file that describe the crate rather than being merged.
let META = ["name", "extends", "targets", "test_targets", "default_target"] in
# Fields of a file that belong to its own crate.
let OWN = ["kind", "options", "dependencies", "rustc"] in
let RESERVED = ["arch", "soc", "board"] in
let ALIASES = ["self", "arch", "soc", "board"] in

let unwrap = fun value =>
  if has FIXED value then value."%{FIXED}" else if has REPLACE value then value."%{REPLACE}" else value
in

let rec strip = fun value =>
  if has FIXED value || has REPLACE value then
    strip (unwrap value)
  else if std.is_record value then
    std.record.map (fun _k v => strip v) value
  else if std.is_array value then
    std.array.map strip value
  else
    value
in

let plain_record = fun value => std.is_record value && !(has FIXED value) && !(has REPLACE value) in

# Two layers of the same priority: records combine, arrays concatenate, and
# anything else has to be the same.
let rec merge_same = fun path a b =>
  if plain_record a && plain_record b then
    std.record.fields b
    |> std.array.fold_left
      (fun acc k =>
        if std.record.has_field k acc then
          std.record.update k (merge_same (path @ [k]) acc."%{k}" b."%{k}") acc
        else
          std.record.insert k b."%{k}" acc)
      a
  else if std.is_array a && std.is_array b then
    a @ b
  else if a == b then
    a
  else
    std.fail_with "`%{join path}` is set to different values by layers of the same priority"
in

# `hi`, of a higher priority, over `lo`. A fixed value only takes a different
# one from a negative priority, and stays fixed.
let rec override = fun path positive lo_marked hi =>
  let lo = if has REPLACE lo_marked then lo_marked."%{REPLACE}" else lo_marked in
  if has FIXED lo then
    let value = strip hi in
    if value == strip lo then
      lo
    else if positive then
      std.fail_with "`%{join path}` is fixed to a value that cannot be changed here"
    else
      { "%{FIXED}" = value }
  else if has REPLACE hi then
    hi
  else if plain_record lo && plain_record hi then
    std.record.fields hi
    |> std.array.fold_left
      (fun acc k =>
        if std.record.has_field k acc then
          std.record.update k (override (path @ [k]) positive acc."%{k}" hi."%{k}") acc
        else
          std.record.insert k hi."%{k}" acc)
      lo
  else if std.is_array (unwrap lo) && std.is_array hi then
    unwrap lo @ hi
  else
    hi
in

let pick = fun keys record =>
  std.record.fields record
  |> std.array.filter (fun k => std.array.elem k keys)
  |> std.array.fold_left (fun acc k => std.record.insert k record."%{k}" acc) {}
in
let drop = fun keys record =>
  std.record.fields record
  |> std.array.filter (fun k => !(std.array.elem k keys))
  |> std.array.fold_left (fun acc k => std.record.insert k record."%{k}" acc) {}
in

let option_kind = fun decl => if has OPTION decl then decl."%{OPTION}" else std.fail_with "an option has to be made by devkit.bool, devkit.int or devkit.choice" in

let library = {
  crate = fun b => { "%{LAYER}" = "crate", body = b },
  soc = fun b => { "%{LAYER}" = "soc", body = b },
  board = fun b => { "%{LAYER}" = "board", body = b },
  app = fun b => { "%{LAYER}" = "app", body = b },

  bool = fun s => { "%{OPTION}" = "bool", spec = s },
  int = fun s => { "%{OPTION}" = "int", spec = s },
  choice = fun vs s => { "%{OPTION}" = "choice", values = vs, spec = s },

  fixed = fun value => { "%{FIXED}" = value },
  replace = fun value => { "%{REPLACE}" = value },
}
in

# The crate that a reserved name stands for, if the target has the value yet.
let reserved_crate = fun target name =>
  if std.record.has_field name target then "%{name}_%{target."%{name}"}" else null
in

let resolve_dependencies = fun target deps =>
  deps
  |> std.array.map
    (fun d =>
      if std.array.elem d RESERVED then
        let c = reserved_crate target d in
        if c == null then null else { crate = c, name = d }
      else
        { crate = d, name = d })
  |> std.array.filter (fun d => d != null)
in

let implicit_dependencies = fun layer body =>
  if layer == "soc" then
    ["devkit", "arch"]
  else if layer == "board" then
    ["devkit", "soc"] @ (if std.record.has_field "extends" body then ["board_%{body.extends}"] else [])
  else if layer == "app" then
    ["devkit", "soc", "board"]
  else
    []
in

let default_kind = fun layer => if layer == "app" then "bin" else "lib" in

let cfg_value = fun name given =>
  if std.is_bool given then
    { value = given }
  else if has VIEW given then
    if given.kind == "bool" then
      { value = given.value }
    else
      { value = std.to_string given.value }
      & (if given.kind == "choice" then { values = std.array.map std.to_string given.values } else {})
  else if std.is_record given && std.record.has_field "value" given then
    { value = std.to_string given.value }
    & (if std.record.has_field "values" given then { values = std.array.map std.to_string given.values } else {})
  else
    std.fail_with "rustc.cfg.%{name}: expected a bool, an option of devkit.options, or { value, values }"
in

let functions = library in
{
  library = functions,

  # The name, layer and targets of a file, without evaluating the rest.
  describe = fun file =>
    let made = file (functions & { config = {}, options = {}, target = {} }) in
    {
      name = made.body.name,
      layer = made."%{LAYER}",
      targets = std.record.fields (get_or "targets" {} made.body),
      default_target = get_or "default_target" null made.body,
      test_targets = std.record.fields (get_or "test_targets" {} made.body),
    },

  # `files`: the devkit.ncl of each crate of the build, by name. `root`: the
  # crate that is built, whose `targets` (or `test_targets`, by `kind`) has
  # `target`, or null for none.
  evaluate = fun { files, root, target, kind } =>
    let rec result =
      let loaded =
        std.record.map
          (fun name file =>
            let view_config =
              let aliases =
                (if std.record.has_field name result.config then { self = result.config."%{name}" } else { self = {} })
                & (
                  RESERVED
                  |> std.array.filter (fun r => reserved_crate result.target r != null && std.record.has_field (reserved_crate result.target r) result.config)
                  |> std.array.fold_left (fun acc r => std.record.insert r result.config."%{reserved_crate result.target r}" acc) {}
                )
              in
              result.config & aliases
            in
            let view_options =
              let views =
                std.record.map
                  (fun c own =>
                    std.record.map
                      (fun k decl =>
                        {
                          "%{VIEW}" = true,
                          kind = option_kind decl,
                          values = get_or "values" null decl,
                          value = result.config."%{c}"."%{k}",
                        })
                      (get_or "options" {} own))
                  result.crates
              in
              let aliases =
                (if std.record.has_field name views then { self = views."%{name}" } else { self = {} })
                & (
                  RESERVED
                  |> std.array.filter (fun r => reserved_crate result.target r != null && std.record.has_field (reserved_crate result.target r) views)
                  |> std.array.fold_left (fun acc r => std.record.insert r views."%{reserved_crate result.target r}" acc) {}
                )
              in
              views & aliases
            in
            let made = file (functions & { config = view_config, options = view_options, target = result.target }) in
            if !(has LAYER made) then
              std.fail_with "crate `%{name}`: devkit.ncl has to return devkit.crate, devkit.soc, devkit.board or devkit.app"
            else if made.body.name != name then
              std.fail_with "crate `%{name}`: its devkit.ncl has the name `%{made.body.name}`"
            else
              { layer = made."%{LAYER}", body = made.body })
          files
      in

      let rec board_depth = fun name =>
        let body = loaded."%{name}".body in
        if !(std.record.has_field "extends" body) then
          0
        else
          let base = "board_%{body.extends}" in
          if std.record.has_field base loaded then 1 + board_depth base else 1
      in
      let rank_of = fun name info =>
        if info.layer == "crate" then
          -300
        else if info.layer == "soc" then
          -200
        else if info.layer == "board" then
          -100 + board_depth name
        else
          0
      in

      # What a part of a file sets, in the coordinates of the whole build.
      let alias_name = fun crate key =>
        if key == "self" then
          crate
        else if std.array.elem key RESERVED then
          let c = reserved_crate result.target key in
          if c == null then std.fail_with "config.%{key}: the target has no %{key} yet" else c
        else
          key
      in
      let contribution = fun crate body implicit =>
        let options = get_or "options" {} body in
        let defaults =
          std.record.fields options
          |> std.array.filter (fun k => std.record.has_field "default" options."%{k}".spec)
          |> std.array.fold_left (fun acc k => std.record.insert k options."%{k}".spec.default acc) {}
        in
        let set = get_or "config" {} body in
        let config_set =
          std.record.fields set
          |> std.array.fold_left
            (fun acc key =>
              let c = alias_name crate key in
              if std.record.has_field c acc then
                std.record.update c (merge_same ["config", c] acc."%{c}" set."%{key}") acc
              else
                std.record.insert c set."%{key}" acc)
            (if defaults == {} then {} else { "%{crate}" = defaults })
        in
        let own = pick OWN body in
        let deps =
          (if implicit then implicit_dependencies loaded."%{crate}".layer body else [])
          @ get_or "dependencies" [] own
        in
        {
          config = config_set,
          target = drop (META @ OWN @ ["config"]) body,
          crates = { "%{crate}" = drop ["dependencies"] own & { dependencies = deps } },
        }
      in

      let root_targets = get_or kind {} loaded."%{root}".body in
      let parts =
        (
          std.record.to_array loaded
          |> std.array.map (fun { field = n, value = info } => { rank = rank_of n info, value = contribution n info.body true })
        )
        @ (
          if target == null then
            []
          else if !(std.record.has_field target root_targets) then
            std.fail_with "crate `%{root}` has no %{kind} entry `%{target}`"
          else
            [{ rank = 100, value = contribution root root_targets."%{target}" false }]
        )
      in
      let priorities =
        parts
        |> std.array.map (fun p => p.rank)
        |> std.array.fold_left (fun acc p => if std.array.elem p acc then acc else acc @ [p]) []
        |> std.array.sort (fun a b => if a < b then 'Lesser else if a > b then 'Greater else 'Equal)
      in
      let merged =
        priorities
        |> std.array.fold_left
          (fun acc p =>
            let same =
              parts
              |> std.array.filter (fun part => part.rank == p)
              |> std.array.map (fun part => part.value)
              |> std.array.fold_left (fun a b => merge_same [] a b) { config = {}, target = {}, crates = {} }
            in
            override [] (p >= 0) acc same)
          { config = {}, target = {}, crates = {} }
      in
      let stripped = strip merged in
      {
        config = stripped.config,
        target = stripped.target,
        crates = stripped.crates,
        layers = std.record.map (fun name info => { layer = info.layer, rank = rank_of name info }) loaded,
      }
    in
    {
      # Just what decides which crates the build has.
      closure = {
        target =
          pick RESERVED result.target
          & (
            if has "bootloader" result.target && std.record.has_field "crate" result.target.bootloader then
              { bootloader = result.target.bootloader.crate }
            else
              {}
          ),
        dependencies =
          std.record.map
            (fun name own => std.array.map (fun d => d.crate) (resolve_dependencies result.target (get_or "dependencies" [] own)))
            result.crates,
      },
      target = result.target,
      config = result.config,
      layers = result.layers,
      crates =
        std.record.map
          (fun name own =>
            let rustc_own = get_or "rustc" {} own in
            {
              kind = get_or "kind" (default_kind result.layers."%{name}".layer) own,
              dependencies = resolve_dependencies result.target (get_or "dependencies" [] own),
              options =
                std.record.map
                  (fun k decl =>
                    { kind = option_kind decl }
                    & (if std.record.has_field "values" decl then { values = decl.values } else {})
                    & (if std.record.has_field "range" decl.spec then { range = decl.spec.range } else {})
                    & (if std.record.has_field "default" decl.spec then { default = decl.spec.default } else {}))
                  (get_or "options" {} own),
              rustc =
                drop ["cfg"] rustc_own
                & { cfg = std.record.map (fun k v => cfg_value k v) (get_or "cfg" {} rustc_own) },
            })
          result.crates,
    },
}
