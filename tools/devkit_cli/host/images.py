# The types of partitions that every target has. See docs/partitions.md.
from ..image import HEADER_SIZE, Image, boot_image
from ..partitions import APP_KIND, check_params
from ..target import APP


def app_image(scope, builder, partition):
    """A program for devkit_boot."""
    check_params(partition, ["program"])
    elf = builder.program(partition.get("program", APP), offset=HEADER_SIZE)
    return Image(kind=APP_KIND, make=lambda place: boot_image(elf.read(), place, scope.target))


def file_image(kind, scope, partition):
    check_params(partition, ["image"])
    if "image" not in partition:
        return Image(kind)
    path = scope.path(partition["image"])
    return Image(kind, make=lambda place: path.read_bytes())


def data_image(scope, builder, partition):
    return file_image(1, scope, partition)


def nvs_image(scope, builder, partition):
    return file_image(2, scope, partition)


def resources_image(scope, builder, partition):
    check_params(partition)
    return Image(kind=3, make=builder.resources())
