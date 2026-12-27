# devkit_macros

Procedural macros, which need a crate of their own. `devkit` exports them, so
other crates do not depend on this one. Besides `#[code]` and `#[command]`, it has
the helpers of `devkit::reg_fields!` and of the
[log macros](../devkit/README.md#logging), which are not used directly.

## `#[code(group)]`

Puts a function into a group for [code placement](../../docs/code-placement.md):

```rust
#[devkit::code(my_isr)]
fn handler() {}
```

`#[code(ram)]` is always in RAM. It adds `#[inline(never)]` and a
`link_section` for the function, and leaves the rest as it is. [How it works](../../docs/code-placement.md#how-it-works) explains
the section's name, and [Groups](../../docs/code-placement.md#groups) the names
of groups.

These are compile errors: an invalid group name, anything but a function, an
`async fn`, and a function that already has `inline`. For a method, the attribute
goes on the method, not on its `impl`.

## `#[command]`

Makes an `async fn` a [command of the console](../../docs/console.md#adding-commands),
as `devkit::console::command`. The function stays as it is, without `#[range]` and
`#[choices]`. Beside it, there is an enum of the same name, by which
`console::commands!` finds the command: its name, the code that reads the values of
the arguments and calls the function, and the address of its
[schema](../../docs/console.md#schemas).

`#[command(data = "image/jpeg")]` is for one that answers data of this media type.

The types of the arguments are read as they are written, so an alias of one is a
compile error. So are an argument that has to be given after one that may be left
out, a function that is not `async`, or returns nothing, and one that returns an
`Answer` without `data`, or a `String` with it.
