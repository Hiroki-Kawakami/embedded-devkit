# devkit_macros

Procedural macros, which need a crate of their own. `devkit` exports them, so
other crates do not depend on this one. Besides `#[code]`, it has the helpers of
`devkit::reg_fields!` and of the [log macros](../devkit/README.md#logging), which
are not used directly.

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
