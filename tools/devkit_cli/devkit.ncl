# The library that every devkit.ncl receives as `devkit`, and the evaluation
# of a build from those files. See docs/configuration.md.
let FIXED = "devkit:fixed" in
let REPLACE = "devkit:replace" in
let OPTION = "devkit:option" in
let VIEW = "devkit:view" in
let LAYER = "devkit:layer" in
let SET_BY = "devkit:set_by" in

let has = fun key value => std.is_record value && std.record.has_field key value in
let get_or = fun key fallback record => if std.record.has_field key record then record."%{key}" else fallback in
let join = fun path => std.string.join "." path in

# Fields of a file that describe the crate rather than being merged.
let META = ["name", "extends", "targets", "test_targets", "default_target", "external_crates"] in
# Fields of a file that belong to its own crate.
let OWN = ["kind", "options", "dependencies", "resources", "rustc"] in
# What a project, which is no crate, does not have.
let CRATE_ONLY = OWN @ ["name", "extends", "test_targets"] in
let RESERVED = ["arch", "soc", "board"] in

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

let option_kind = fun decl => if has OPTION decl then decl."%{OPTION}" else std.fail_with "an option has to be made by devkit.bool, devkit.int, devkit.choice or devkit.thread" in

let library = {
  crate = fun b => { "%{LAYER}" = "crate", body = b },
  soc = fun b => { "%{LAYER}" = "soc", body = b },
  board = fun b => { "%{LAYER}" = "board", body = b },
  project = fun b => { "%{LAYER}" = "project", body = b },
  app = fun b => { "%{LAYER}" = "app", body = b },

  bool = fun s => { "%{OPTION}" = "bool", spec = s },
  int = fun s => { "%{OPTION}" = "int", spec = s },
  choice = fun vs s => { "%{OPTION}" = "choice", values = vs, spec = s },
  thread = fun s => {
    "%{OPTION}" = "thread",
    spec.default = if std.record.has_field "core" s then s else std.record.insert "core" "any" s,
  },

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
  else if layer == "app" || layer == "project" then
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

# `body` of `crate`, where the partitions say who set them, as the merge does
# not keep it.
let mark_partitions = fun crate body =>
  let mark = fun entry => if std.is_record entry then entry & { "%{SET_BY}" = crate } else entry in
  let rec mark_all = fun value =>
    if has FIXED value then
      { "%{FIXED}" = mark_all value."%{FIXED}" }
    else if has REPLACE value then
      { "%{REPLACE}" = mark_all value."%{REPLACE}" }
    else if std.is_array value then
      std.array.map mark value
    else
      value
  in
  if std.record.has_field "partitions" body then
    std.record.update "partitions" (mark_all body.partitions) body
  else
    body
in

# `body`, of a project or of one of its targets.
let check_project = fun body =>
  let found = std.record.fields body |> std.array.filter (fun k => std.array.elem k CRATE_ONLY) in
  if found == [] then
    body
  else
    std.fail_with "`%{std.array.first found}` is for a crate, which a devkit.project is not"
in

let functions = library in
{
  library = functions,

  # What a file says about its crate, without evaluating the rest.
  describe = fun file =>
    let made = file (functions & { config = {}, options = {}, target = {} }) in
    {
      name = if made."%{LAYER}" == "project" then std.seq (check_project made.body) null else made.body.name,
      layer = made."%{LAYER}",
      targets = std.record.fields (get_or "targets" {} made.body),
      default_target = get_or "default_target" null made.body,
      test_targets = std.record.fields (get_or "test_targets" {} made.body),
      external_crates = get_or "external_crates" [] made.body,
    },

  # `files`: the devkit.ncl of each crate of the build, by name, and that of the
  # project. `root`: the one whose `targets` (or `test_targets`, by `kind`) has
  # `target`, or null for none. `program`: the one of the target's `programs`
  # to evaluate with its own `arch` and `config`, or null for all those that
  # have neither.
  evaluate = fun { files, root, target, kind, program ? null } =>
    let rec result =
      let view_options =
        std.record.map
          (fun space items =>
            std.record.map
              (fun k declared =>
                {
                  "%{VIEW}" = true,
                  kind = option_kind declared.decl,
                  values = get_or "values" null declared.decl,
                  value = result.config."%{space}"."%{k}",
                })
              items)
          result.declarations
      in
      let loaded =
        std.record.map
          (fun name file =>
            let made = file (functions & { config = result.config, options = view_options, target = result.target }) in
            if !(has LAYER made) then
              std.fail_with "crate `%{name}`: devkit.ncl has to return devkit.crate, devkit.soc, devkit.board, devkit.project or devkit.app"
            else if made."%{LAYER}" != "project" && made.body.name != name then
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
        else if name == root then
          0
        else
          50
      in

      let contribution = fun crate given implicit =>
        let body = if loaded."%{crate}".layer == "project" then check_project given else given in
        let options = get_or "options" {} body in
        let defaults =
          std.record.fields options
          |> std.array.filter (fun space => std.is_record options."%{space}" && !(has OPTION options."%{space}"))
          |> std.array.fold_left
            (fun acc space =>
              let items = options."%{space}" in
              let values =
                std.record.fields items
                |> std.array.filter (fun k => has OPTION items."%{k}" && std.record.has_field "default" items."%{k}".spec)
                |> std.array.fold_left (fun a k => std.record.insert k items."%{k}".spec.default a) {}
              in
              if values == {} then acc else std.record.insert space values acc)
            {}
        in
        let config_set = merge_same ["config"] defaults (get_or "config" {} body) in
        let own = pick OWN body in
        let deps =
          (if implicit then implicit_dependencies loaded."%{crate}".layer body else [])
          @ get_or "dependencies" [] own
        in
        {
          config = config_set,
          target = mark_partitions crate (drop ((if implicit then META else []) @ OWN @ ["config"]) body),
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
      let shared =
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
      let merged =
        if program == null then
          shared
        else
          # Missing until the crate that has it is one of `files`.
          let own = strip (get_or program {} (get_or "programs" {} shared.target)) in
          {
            # It may be for a core that differs in what the soc fixes.
            config = override ["config"] false shared.config (get_or "config" {} own),
            target = if std.record.has_field "arch" own then std.record.update "arch" own.arch shared.target else shared.target,
            crates = shared.crates,
          }
      in
      let stripped = strip merged in
      let settings =
        std.record.to_array stripped.crates
        |> std.array.fold_left
          (fun acc { field = owner, value = own } =>
            let options = get_or "options" {} own in
            std.record.fields options
            |> std.array.fold_left
              (fun acc space =>
                let items = options."%{space}" in
                if !(std.is_record items) || has OPTION items then
                  std.fail_with "crate `%{owner}`: options.%{space} has to be in a namespace, as options.<namespace>.%{space}"
                else
                  std.record.fields items
                  |> std.array.fold_left
                    (fun acc k =>
                      let here = get_or space {} acc in
                      if std.record.has_field k here then
                        std.fail_with "config `%{space}.%{k}` is declared by both crate `%{here."%{k}".crate}` and crate `%{owner}`"
                      else
                        let entry = std.record.insert k { crate = owner, decl = items."%{k}" } here in
                        if std.record.has_field space acc then std.record.update space entry acc else std.record.insert space entry acc)
                    acc)
              acc)
          {}
      in
      {
        declarations = settings,
        config = stripped.config,
        target = stripped.target,
        crates = stripped.crates,
        layers = std.record.map (fun name info => { layer = info.layer, rank = rank_of name info }) loaded,
      }
    in
    {
      # Just what decides which crates the build has.
      closure = {
        programs =
          std.record.to_array (get_or "programs" {} result.target)
          |> std.array.filter
            (fun { field = name, value } =>
              has "crate" value && (if program == null then !(has "arch" value || has "config" value) else name == program))
          |> std.array.map (fun p => p.value.crate),
        dependencies =
          std.record.map
            (fun name own => std.array.map (fun d => d.crate) (resolve_dependencies result.target (get_or "dependencies" [] own)))
            result.crates,
      },
      target = result.target,
      config = result.config,
      declared = std.record.map (fun _space items => std.record.map (fun _k d => d.crate) items) result.declarations,
      layers = result.layers,
      crates =
        std.record.map
          (fun name own =>
            let rustc_own = get_or "rustc" {} own in
            {
              kind = get_or "kind" (default_kind result.layers."%{name}".layer) own,
              dependencies = resolve_dependencies result.target (get_or "dependencies" [] own),
              resources = get_or "resources" null own,
              options =
                std.record.map
                  (fun _space items =>
                    std.record.map
                      (fun k decl =>
                        { kind = option_kind decl }
                        & (if std.record.has_field "values" decl then { values = decl.values } else {})
                        & (if std.record.has_field "range" decl.spec then { range = decl.spec.range } else {})
                        & (if std.record.has_field "default" decl.spec then { default = decl.spec.default } else {}))
                      items)
                  (get_or "options" {} own),
              rustc =
                drop ["cfg"] rustc_own
                & { cfg = std.record.map (fun k v => cfg_value k v) (get_or "cfg" {} rustc_own) },
            })
          result.crates,
    },
}
