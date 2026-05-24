#![allow(dead_code)]

//! Data models for the Spansh Elite: Dangerous galaxy dump.

use std::collections::BTreeMap;

use serde::Deserialize;
use rust_decimal::Decimal;
use time::UtcDateTime;

/// Exact numeric type used for values that map to PostgreSQL `numeric` columns.
pub type Numeric = rust_decimal::Decimal;

pub mod body;
pub mod enums;
pub mod faction;
pub mod station;
pub mod system;

#[cfg(test)]
mod tests;

/// Parses a timestamp string into [`UtcDateTime`], dropping sub-second precision and
/// discarding any timezone offset.
///
/// Accepts space- or `T`-separated ISO-8601-like strings such as:
/// - `"2023-05-10 12:34:56"`
/// - `"2023-05-10T12:34:56Z"`
/// - `"2023-05-10T12:34:56.123456+00:00"`
///
/// The first 19 ASCII characters after normalising the separator are used, which
/// naturally truncates sub-second fractions and strips any trailing timezone.
pub(crate) fn parse_utc_date_time(s: &str) -> Result<UtcDateTime, String> {
    // Normalise the T date/time separator to a space, then take the first 19 chars
    // ("YYYY-MM-DD HH:MM:SS"), which drops any sub-second and timezone suffix.
    let mut buf = [b' '; 19];
    let bytes = s.as_bytes();
    if bytes.len() < 19 {
        return Err(format!("timestamp string too short: {s:?}"));
    }
    buf.copy_from_slice(&bytes[..19]);
    if buf[10] == b'T' {
        buf[10] = b' ';
    }
    let normalized =
        std::str::from_utf8(&buf).map_err(|e| format!("non-UTF-8 timestamp {s:?}: {e}"))?;

    let fmt =
        time::macros::format_description!("[year]-[month]-[day] [hour]:[minute]:[second]");
    let pdt = time::PrimitiveDateTime::parse(normalized, fmt)
        .map_err(|e| format!("failed to parse timestamp {s:?}: {e}"))?;

    Ok(UtcDateTime::new(pdt.date(), pdt.time()))
}

/// Serde deserializer for a required `UtcDateTime` field from a string.
pub(crate) fn deserialize_utc_date_time<'de, D>(d: D) -> Result<UtcDateTime, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let s = String::deserialize(d)?;
    parse_utc_date_time(&s).map_err(serde::de::Error::custom)
}

/// Serde deserializer for an optional `UtcDateTime` field from a string or null.
pub(crate) fn deserialize_opt_utc_date_time<'de, D>(
    d: D,
) -> Result<Option<UtcDateTime>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let opt = Option::<String>::deserialize(d)?;
    match opt {
        None => Ok(None),
        Some(s) => parse_utc_date_time(&s).map(Some).map_err(serde::de::Error::custom),
    }
}

/// Serde deserializer for an optional map of string keys to `UtcDateTime` values.
pub(crate) fn deserialize_opt_utc_date_time_map<'de, D>(
    d: D,
) -> Result<Option<BTreeMap<String, UtcDateTime>>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let opt = Option::<BTreeMap<String, String>>::deserialize(d)?;
    match opt {
        None => Ok(None),
        Some(map) => map
            .into_iter()
            .map(|(k, v)| {
                parse_utc_date_time(&v)
                    .map(|dt| (k, dt))
                    .map_err(serde::de::Error::custom)
            })
            .collect::<Result<BTreeMap<_, _>, _>>()
            .map(Some),
    }
}

/// Serde deserializer for a `u64` count-like field where missing/null means zero.
pub(crate) fn deserialize_u64_or_zero<'de, D>(d: D) -> Result<u64, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let opt = Option::<u64>::deserialize(d)?;
    Ok(opt.unwrap_or(0))
}

/// Serde deserializer for a `u32` count-like field where missing/null means zero.
pub(crate) fn deserialize_u32_or_zero<'de, D>(d: D) -> Result<u32, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let opt = Option::<u32>::deserialize(d)?;
    Ok(opt.unwrap_or(0))
}

/// Serde deserializer for a numeric count-like field where missing/null means zero.
pub(crate) fn deserialize_numeric_or_zero<'de, D>(d: D) -> Result<Numeric, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let opt = Option::<Numeric>::deserialize(d)?;
    Ok(opt.unwrap_or(Decimal::ZERO))
}

