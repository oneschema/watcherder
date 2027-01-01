This is a testing tool for the `--socket` option, which can also be used by third-parties to check compatibility.

## Install

```console
cargo install --git https://github.com/oneschema/watcherder watcherder-test-socketfd
```

## Usage

Print the control env variables and the number of available sockets:

```
watcherder-test-socketfd
```

Validate that one TCP socket and one UDP socket are available, in this order:

```
watcherder-test-socketfd tcp udp
```

The tool also supports `unix-stream`, `unix-datagram`, and `unix-raw` on unix, even if watcherder itself doesn't.
These correspond to the `ListenFd` methods here: https://docs.rs/listenfd/latest/listenfd/struct.ListenFd.html
