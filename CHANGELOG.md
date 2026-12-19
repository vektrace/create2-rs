# Changelog

## [1.0.0] - 2026-12-08

### Added

- Initial stable release
- Support for all Create 2 opcodes and sensor packets

## [2.0.0] - 2026-12-19

### Added

- `Create::send_raw` for sending raw bytes to the robot
- `BaudRate::bps` to get the bits per second of a baud rate
- `TryFrom<u8>` implementations for `OperatingMode`, `BaudRate`, `SongBank`, `Buttons`, `Day` and others
- `SensorData` enum
- Documentation is now enforced crate-wide

### Changed

- **Breaking:** `Create::get_sensors` returns `Vec<SensorData>` instead of `Vec<Box<dyn Any>>`
- **Breaking:** `SensorStream` items are `Vec<SensorData>` instead of `Vec<(SensorPacket, Box<dyn Any>)>` (the packet is available via `SensorData::packet`)
- **Breaking:** `SensorResponse` is sealed and can no longer be implemented for external types
- **Breaking:** `Duration` is now `NoteDuration` to avoid confusion with `std::time::Duration`
- `SensorRequest::of` no longer requires `'static`
