# devkit_net

An IPv4 network stack: ARP, IPv4 with reassembly, ICMP, UDP, TCP, a DHCP client
and a DNS resolver, behind a std-like socket API. It runs over the
[network interfaces](../../devkit/docs/device.md#network-interfaces) of
`devkit::device`, whatever drives them, and over interfaces that are not
devices. How each protocol behaves is in
[`docs/protocols.md`](docs/protocols.md).

```rust
let wifi = Wifi::first().unwrap();
let iface = Interface::of(&wifi.station().unwrap()).unwrap();
iface.enable()?;
wifi.start().await?;
wifi.connect(&StationConfig::new("ssid", "password")).await?;
let address = iface.wait_ipv4_async().await?.address;

let stream = TcpStream::connect("example.test:80")?;
stream.write_all(b"hello")?;
```

| module | |
|---|---|
| `iface` | `configure`, `interfaces`, `add_link` and `Interface`: enabling, the link, IPv4 mode and address, DNS servers, priority, statistics |
| `dns` | `lookup`: host names to addresses |
| `addr` | `ToSocketAddrs`, what `connect` takes |
| `udp_socket`, `tcp_socket` | `UdpSocket`, `TcpListener`, `TcpStream` and its split halves, with their builders |
| `link` | the `Link` trait of interfaces that are not devices, `LinkRx`, and the adapter of the devices' interfaces |
| `stack` | the sans-IO `Stack` that does all protocol work |
| `net` | the stack's thread, the lock around the `Stack`, the interfaces' state, and the DHCP clients |

## Interfaces

Each network interface of `devkit::device` is an `Interface` from the first
call into the crate on, also those registered later, and goes when its device
is removed: `interfaces()` lists them, `Interface::of(&netif)` finds that of a
device, and `device_id()` tells the device of one. `add_link` adds an interface
that is not a device. An interface is known by its `IfaceId`, which logs show;
calls on one that was removed return `Removed`.

An interface starts disabled, in `Ipv4Mode::Dhcp`, of priority 0. `enable`
opens it, and nothing else can open the device's interface until `disable`,
which returns once it is closed; `enable` returns `InUse` while something else
has it open. Its settings are kept while it is disabled, and may change at any
time:

- `set_ipv4` switches between off, a static address and DHCP. A DHCP client runs
  while the interface is enabled and its link is up. DHCP also gives the DNS
  servers; in `Static` mode `set_dns_servers` sets them, after `set_ipv4`,
  which clears them. `wait_ipv4` returns once an address is configured.
- `set_priority`: of the interfaces that are up, routes go through those of the
  highest priority first, and their DNS servers are asked first.

The link going down clears a leased address, and the lease is checked again
when it comes back, or when it reports that it reconnected, maybe to another
network: a reply of the gateway keeps the lease at once. Disabling sends RELEASE first, so an application that wants the lease
released disables the interface before it leaves the network.

An interface of `lo` holds 127.0.0.1/8. A packet to one of the stack's own
addresses also goes through it.

## Configuration

`configure` takes a `Config`: the default socket buffer sizes and heap caps, and
the hostname sent to DHCP servers, one for all interfaces and none by default.
It may be called at any time. Sockets take from it what they are made with, and
a DHCP client takes the hostname as it starts: once its interface is enabled
and the link is up.

The stack's thread starts with what needs it first: enabling an interface, a
socket or a lookup, which fail with `NoMemory` if it cannot. The setting
`net.thread` is its [stack, priority and core](../../../docs/configuration.md#threads),
by default 8192 bytes and priority 5.

## Sockets

Every call that waits comes in three forms: blocking, `_timeout`, and `_async`,
to which `executor::timeout` applies. The blocking ones park the calling
thread, so on a thread that runs an executor they stall its other futures
meanwhile.

Socket buffers are allocated as data arrives, doubling up to the size the
socket was given (`Config` or the builder's `rx_buffer`/`tx_buffer`), and stay
until the socket closes. The TCP window is advertised from the full size; a
segment that finds no memory is dropped and comes again. A socket that is only
listening or idle holds no buffer.

The builders' `interface` keeps a socket to one interface: it sends through it
only and receives what arrives through it only. Without it, a connection keeps
to the interface of its own address.

`UdpSocket::send_to` hands the datagram to the link before returning, and fails
with `WouldBlock` when the link has no room for it. `send_to_async` waits for
room instead. TCP never reports a full link: output stops at the segment the
link refused and goes on once it has room.

`TcpStream::connect` and `UdpSocket::connect` take what `ToSocketAddrs`
covers, as in std: a `SocketAddr`, `(ip, port)`, `("host", port)`,
`"host:port"` or a slice of addresses. A host is looked up first, inside the
`_timeout` given. TCP tries each address in turn; UDP takes the first IPv4 one.

A `TcpStream` splits into a `TcpReader` and a `TcpWriter` that may live on
different threads. Keepalive is off until `set_keepalive`; Nagle is on until
`set_nodelay(true)`.

## Names

`dns::lookup` (and `_timeout`, `_async`) returns the addresses of a host name.
An address literal comes back as it is and `localhost` is 127.0.0.1; other
names go to the DNS servers of the interfaces that are up, in the order of
routes. Lookups of one name share a query, which runs on the stack's thread and
goes on when its caller gives up, so its answer still lands in the cache. A
blocking lookup on the stack's thread never returns. Errors: `NotFound` for a
name that does not exist or has no address, `NoNameServer`, `TimedOut`, and
`InvalidInput` for a name a query cannot carry (ASCII only).

## Threading

The whole `Stack` sits behind one mutex. The stack's thread takes it for each
received frame and timer; a socket call takes it for its own work, sends what
that produced from the caller's thread, and wakes the stack's thread only when
the call brought a timer forward. Links deliver frames from their own threads
into a queue of 64 that the stack's thread drains, and report the link by flags
that it picks up.

## Writing a link

A `Link` reports its `LinkInfo` (Ethernet or IP medium, MAC, MTU), is opened
with a `LinkRx` as its interface is enabled and closed as it is disabled, and
sends with `transmit`. `open` and `close` are called under the stack's lock, so
they must not call into the stack. Through the `LinkRx` it delivers received
frames and reports the link going up and down and reconnecting, from its own
threads, never from an interrupt.

- `Frame` borrows the link's buffer and calls the link's release function when
  the stack is done with it, so a link can lend its receive buffers without a
  copy.
- `transmit` borrows the frame for the call only. `Busy` means the link has no
  room; a link that can tell when it has room again calls `LinkRx::tx_ready`,
  which is cheap enough to call for every frame sent. Senders waiting on a link
  that never calls it retry every millisecond.

## Testing

The host tests run several `Stack`s against each other over simulated wires
(`src/harness.rs`) that can delay frames, lose them, or have the sending link
refuse them, and check the protocols frame by frame; and the whole stack over a
network interface of `devkit::device`, from listing it to its removal:

```sh
devkit test devkit_net
```

`examples/net` checks the stack on a board against a peer that echoes on port 7
(UDP and TCP), sinks TCP on port 5001 and answers names of `*.test`.
