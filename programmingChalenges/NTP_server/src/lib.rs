use std::net::SocketAddr;
use std::time::{Duration, Instant};
use crate::error::NTPError;

mod error;

pub fn send_request(url: SocketAddr) -> Result <[u8; 48], NTPError> {

}
pub fn decode_response(response: [u8; 48]) -> Result<String, NTPError> {

}

pub fn calculate_offset() -> Result<Duration, NTPError> {

}

pub fn calculate_delta() -> Result<Duration, NTPError> {}

pub fn set_time() -> Result<(),NTPError> {

}