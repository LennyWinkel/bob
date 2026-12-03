//! Kalibrierungs- und Konfigurationskonstanten des ESC-Treibers.

use super::speed::Speed;

pub(crate) const NEUTRAL_US: u32 = 1_500;

pub(crate) const FORWARD_MIN_US: u32 = 1_530;

pub(crate) const FORWARD_MAX_US: u32 = 1_800;

pub(crate) const REVERSE_MIN_US: u32 = 1_470;

pub(crate) const REVERSE_MAX_US: u32 = 1_400;

pub(crate) const BRAKE_US: u32 = 1_300;

pub(crate) const DEADBAND_PERMILLE: i16 = 50;

pub(crate) const ARMING_MS: u64 = 3_000;

pub(crate) const BRAKE_HOLD_MS: u64 = 300;

pub(crate) const NEUTRAL_HOLD_MS: u64 = 300;

pub(crate) const BRAKE_NEUTRAL_TIMEOUT_MS: u64 = 1_500;

pub(crate) const COMMAND_TIMEOUT_MS: u64 = 200;

// Negatives Deadband verhindern
const _: () = assert!(DEADBAND_PERMILLE >= 0 && DEADBAND_PERMILLE < Speed::MAX);
