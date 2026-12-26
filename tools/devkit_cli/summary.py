# What a build says at its end.
import os

from .image import Elf
from .target import APP
from .terminal import bar, out, say, seconds, style

# From which part of a memory on its use is marked.
NEARLY_FULL = 0.95
FILLING_UP = 0.8


def title(name, *variant):
    return f"{style(name, 'bold')} ({', '.join(variant)})"


def contents(dir):
    """The files in `dir`, to see whether a build changes them."""
    return {path: path.read_bytes() for path in dir.rglob("*") if path.is_file()}


def kilobytes(size):
    return f"{-(-size // 1024):,}"


def usage(build):
    """What the build takes: (memory, what is in it, used, size, note)."""
    rows = []
    for content in build.contents:
        if content.name in build.resolved.programs:
            place = build.resolved.layout.flash[content.name]
            rows.append(("flash", content.name, len(content.data), place.length, ""))
    elf, size = Elf(build.programs[APP]), build.resolved.data.length
    heap = elf.symbol("_heap_end") - elf.symbol("_heap_start")
    rows.append(("ram", "static", size - heap, size, f", {kilobytes(heap)} KB left for heap"))
    return rows


def table(rows):
    """The lines that show `rows` of `usage`."""
    name_width = max(len(name) for _, name, *_ in rows)
    used_width = max(len(kilobytes(used)) for _, _, used, _, _ in rows)
    size_width = max(len(kilobytes(size)) for _, _, _, size, _ in rows)
    lines, last = [], None
    for memory, name, used, size, note in rows:
        part = used / size
        color = "red" if part >= NEARLY_FULL else "yellow" if part >= FILLING_UP else "green"
        shown = f"{bar(part, color)}  " if out.live else ""
        label = style(f"{memory if memory != last else '':<6}", "bold")
        lines.append(f"    {label} {name:<{name_width}}  {shown}{part:>4.0%}  "
                     f"{kilobytes(used):>{used_width}} / {kilobytes(size):>{size_width}} KB{style(note, 'dim')}")
        last = memory
    return lines


def show(title, build, began, changed):
    """Says that `build` was made since `began`, or that nothing `changed`."""
    if not changed:
        say("Built", f"{title}, nothing changed", "green", stream=out)
        return
    say("Built", f"{title} in {seconds(began)}", "green", stream=out)
    path = os.path.relpath(build.dir)
    path = str(build.dir) if path.startswith("..") else path
    out.write("\n".join([*table(usage(build)), f"    {style('images', 'bold')} {style(path, 'dim')}"]))
