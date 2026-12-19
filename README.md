# create2

[![crates.io Version]][crates.io] [![Documentation]][docsrs] [![Build Status]][actions] [![MSRV]][Rust 1.88] [![License]][license]

[crates.io Version]: https://img.shields.io/crates/v/create2-rs.svg
[crates.io]: https://crates.io/crates/create2-rs
[Documentation]: https://img.shields.io/docsrs/create2-rs/latest
[docsrs]: https://docs.rs/create2-rs
[Build Status]: https://img.shields.io/github/actions/workflow/status/vektrace/create2-rs/ci.yml?branch=main&logo=github
[actions]: https://github.com/vektrace/create2-rs/actions
[MSRV]: https://img.shields.io/crates/msrv/create2-rs.svg?logo=rust
[Rust 1.88]: https://blog.rust-lang.org/2025/06/26/Rust-1.88.0/
[License]: https://img.shields.io/github/license/vektrace/create2-rs
[license]: https://github.com/vektrace/create2-rs/blob/main/LICENSE

A Rust library for controlling iRobot Create 2 robots.

## Getting started

You need a serial connection to the Create robot.

```rust,no_run
use create2::{Create, OperatingMode};

fn main() -> anyhow::Result<()> {
    // Since the port is only required to implement Write and Read, any other
    // crate could be used too. The serialport crate is used here.
    let port = serialport::new("/dev/ttyUSB0", 115200).open().expect("Failed to open port");

    let mut create = Create::new(port);

    create.start()?;

    create.set_mode(OperatingMode::Safe)?;

    // Do other operations...

    create.stop()?;

    Ok(())
}
```

There are more examples in the [examples](https://github.com/vektrace/create2-rs/tree/main/examples) directory.

## Hardware compatibility

This crate has been tested with a real iRobot Create 2, driven over a
USB-to-Serial adapter (FTDI FT231X USB UART, USB ID `0403:6015`) at
115200 baud (the Create 2's default) on Arch Linux.

Any other cable should work too, they just haven't been tested yet.
