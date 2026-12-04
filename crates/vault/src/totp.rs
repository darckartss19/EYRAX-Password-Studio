//! Local TOTP calculation for RFC 6238 using the Unix epoch.

use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha1::Sha1;
use sha2::{Sha256, Sha512};
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Zeroize)]
pub enum Algorithm {
    Sha1,
    Sha256,
    Sha512,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Zeroize)]
pub enum Digits {
    Six,
    Eight,
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, Zeroize)]
pub enum Period {
    Seconds15,
    #[default]
    Seconds30,
    Seconds60,
}

impl Period {
    fn seconds(self) -> u64 {
        match self {
            Self::Seconds15 => 15,
            Self::Seconds30 => 30,
            Self::Seconds60 => 60,
        }
    }
}

pub struct Code {
    pub value: Zeroizing<String>,
    pub seconds_remaining: u64,
}

#[derive(Debug, thiserror::Error)]
#[error("la semilla TOTP debe contener entre 16 y 128 bytes")]
pub struct InvalidSeed;

#[derive(Debug, thiserror::Error)]
#[error("usa una semilla Base32 sin relleno que decodifique entre 16 y 128 bytes")]
pub struct InvalidBase32;

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, Zeroize, ZeroizeOnDrop)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    seed: Vec<u8>,
    algorithm: Algorithm,
    digits: Digits,
    #[serde(default)]
    period: Period,
}

impl Settings {
    pub fn from_base32(
        value: &str,
        algorithm: Algorithm,
        digits: Digits,
    ) -> Result<Self, InvalidBase32> {
        if value.len() > 205 {
            return Err(InvalidBase32);
        }
        let normalized = Zeroizing::new(value.to_ascii_uppercase());
        let seed = Zeroizing::new(
            data_encoding::BASE32_NOPAD
                .decode(normalized.as_bytes())
                .map_err(|_| InvalidBase32)?,
        );
        Self::new(&seed, algorithm, digits).map_err(|_| InvalidBase32)
    }
    pub fn new(seed: &[u8], algorithm: Algorithm, digits: Digits) -> Result<Self, InvalidSeed> {
        if !(16..=128).contains(&seed.len()) {
            return Err(InvalidSeed);
        }
        Ok(Self {
            seed: seed.to_vec(),
            algorithm,
            digits,
            period: Period::default(),
        })
    }

    pub fn with_period(mut self, period: Period) -> Self {
        self.period = period;
        self
    }

    pub(crate) fn code(&self, timestamp: u64) -> Result<Code, InvalidSeed> {
        generate_with_period(
            &self.seed,
            timestamp,
            self.algorithm,
            self.digits,
            self.period,
        )
    }
}

pub fn generate(
    seed: &[u8],
    unix_seconds: u64,
    algorithm: Algorithm,
    digits: Digits,
) -> Result<Code, InvalidSeed> {
    generate_with_period(seed, unix_seconds, algorithm, digits, Period::default())
}

fn generate_with_period(
    seed: &[u8],
    unix_seconds: u64,
    algorithm: Algorithm,
    digits: Digits,
    period: Period,
) -> Result<Code, InvalidSeed> {
    if !(16..=128).contains(&seed.len()) {
        return Err(InvalidSeed);
    }
    let period = period.seconds();
    let counter = (unix_seconds / period).to_be_bytes();
    let value = match algorithm {
        Algorithm::Sha1 => truncate(
            Hmac::<Sha1>::new_from_slice(seed).map_err(|_| InvalidSeed)?,
            &counter,
        ),
        Algorithm::Sha256 => truncate(
            Hmac::<Sha256>::new_from_slice(seed).map_err(|_| InvalidSeed)?,
            &counter,
        ),
        Algorithm::Sha512 => truncate(
            Hmac::<Sha512>::new_from_slice(seed).map_err(|_| InvalidSeed)?,
            &counter,
        ),
    };
    let width = match digits {
        Digits::Six => 6,
        Digits::Eight => 8,
    };
    let value = value % 10_u32.pow(width);
    let width = width as usize;
    Ok(Code {
        value: Zeroizing::new(format!("{value:0width$}")),
        seconds_remaining: period - unix_seconds % period,
    })
}

fn truncate(mut mac: impl Mac, counter: &[u8; 8]) -> u32 {
    mac.update(counter);
    let digest = mac.finalize().into_bytes();
    let offset = usize::from(digest[digest.len() - 1] & 15);
    u32::from_be_bytes(
        digest[offset..offset + 4]
            .try_into()
            .expect("supported digests have at least 20 bytes"),
    ) & 0x7fff_ffff
}
