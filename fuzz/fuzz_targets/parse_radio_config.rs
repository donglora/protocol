//! `RadioConfig::from_bytes` must never panic on arbitrary input.

#![no_main]

use donglora_protocol::RadioConfig;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let _ = RadioConfig::from_bytes(data);
});
