# Heap

## Regions

The heap consists of regions, each with `Caps` that tell what it is good for, and
the size of its cache lines. Regions with the same of both form one space, with
one allocator, even if they are not next to each other. Different ones are
separate spaces.

An allocation comes from the first space, in the order they were added, that has
all the `Caps` that are asked for. If there is not enough memory in it, the next
one is tried. `CACHE_ALIGNED` is not a property of a region. It rounds the size and
alignment up to the region's cache lines. For `DEFAULT`, the order in which
regions are added decides what is used first.

If an allocation asks for neither `INTERNAL` nor `EXTERNAL`, its size also
decides, among the spaces that have what it asks for: those that are `EXTERNAL`
come first for `heap::LARGE_SIZE` bytes or more, 16 KB, and last for less. That
keeps small and short-lived allocations in faster memory, and large buffers out of
it. `heap::set_large_size` changes the limit.

The kernel's own data is in `INTERNAL` memory, and so are stacks by default.

`heap::add_region` adds a region for good. The heap's own data about it is stored
at its start if it is `INTERNAL`, and otherwise in memory that is. An internal
region therefore has to come first. Adding a much larger region than the first of
its kind makes another space, as the tables of the first are too small for it.

## Allocator

Each space uses TLSF (Two-Level Segregated Fit). Allocating and freeing take the
same time however many blocks there are. Freed blocks are merged with free
neighbors at once. `largest_free_block` is the exception, and takes longer the
more free blocks of the largest size there are.

A block has a header of one word. Allocations are aligned to two words. The
smallest block has four.

### Sizes

Free blocks are in lists by size. The sizes between two powers of two are
divided evenly among several lists. How many depends on the first region of a
space:

| first region | lists |
|---|---|
| less than 16 KB | 8 |
| less than 256 KB | 16 |
| 256 KB or more | 32 |

More lists waste less memory, but take larger tables. The number does not change
later. The limits themselves belong to the larger number: a region of exactly
that size needs as many levels as the larger ones, up to twice its size, which
would otherwise get too few lists.

**The size of an allocation is rounded up to that of its list**, not just the size
to search for. A freed block is then in the list that the next request of the same
size looks at. If only the search were rounded up, as in some implementations,
most sizes would not find the block they just freed: it would be in the list
below. Threads that come and go would take new memory for their stacks each time,
until there is none.

This wastes less than one step between lists. Lists are chosen by the size
without the header, so powers of two are not rounded up.

An allocation with a larger alignment is searched for with extra space, which is
then cut off. Such a block may not be found again for the same request. This is
why stacks [do not ask for their alignment](thread.md#stacks).

Which lists have blocks is a bitmap with one bit for each list, in 32-bit words
for any number of lists.

## Locking

A single `Mutex` protects the heap, not a critical section: allocating is too long
for one, and priority inheritance applies. This is why only threads can allocate,
with interrupts on. In debug builds, anything else panics.

If a resize has to move the contents, they are copied without the lock.

### Freeing anywhere

Interrupt handlers, idle loops, and code with interrupts off cannot wait for the
lock. What they free is added to a list instead, whose links are in the freed
memory itself. That takes a short critical section. Wakers, for example, can
therefore be dropped in interrupt handlers. The stacks of ended threads are freed
like this, too, in the handler that switches threads.

Later allocations and frees take up to 4 of these from the list. If an allocation
fails, it takes all of them and tries again. Until then, they do not count as
free: `free_size` can be too low.
