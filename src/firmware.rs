//! Offline firmware admission against a trusted, externally authenticated pin.
//! No firmware loading or cryptographic implementation is provided here.

use crate::{Candidate, Vendor};

pub type Digest = [u8; 32];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Target {
    pub vendor: Vendor,
    pub device_id: u16,
    pub revision: u8,
}

impl From<Candidate> for Target {
    fn from(candidate: Candidate) -> Self {
        Self {
            vendor: candidate.vendor,
            device_id: candidate.device_id,
            revision: candidate.revision,
        }
    }
}

/// A record from a trusted host catalog, never from the submitted image.
/// The host authenticates the catalog and enforces its freshness.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pin {
    pub target: Target,
    pub version: u64,
    pub length: usize,
    pub sha256: Digest,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Policy {
    pub minimum_version: u64,
    pub maximum_length: usize,
}

/// Trusted host cryptographic adapter. A test double is not a real hasher.
pub trait Sha256 {
    type Error;
    fn digest(&mut self, bytes: &[u8]) -> Result<Digest, Self::Error>;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error<E> {
    InvalidPolicy,
    UnsupportedTarget,
    WrongTarget,
    InvalidPin,
    Rollback,
    WrongVersion,
    WrongLength,
    DigestFailure(E),
    DigestMismatch,
}

/// A borrowed offline admission record, not a hardware loading capability.
#[derive(Debug, PartialEq, Eq)]
pub struct Admitted<'a> {
    bytes: &'a [u8],
    pin: Pin,
}

impl<'a> Admitted<'a> {
    pub fn bytes(&self) -> &'a [u8] {
        self.bytes
    }

    pub fn pin(&self) -> Pin {
        self.pin
    }
}

/// Check the exact target, version, length and digest against the trusted pin.
/// The caller must independently authenticate the pin and rollback floor.
pub fn admit<'a, H: Sha256>(
    hasher: &mut H,
    policy: Policy,
    pin: Pin,
    target: Target,
    version: u64,
    bytes: &'a [u8],
) -> Result<Admitted<'a>, Error<H::Error>> {
    if policy.minimum_version == 0 || policy.maximum_length == 0 {
        return Err(Error::InvalidPolicy);
    }
    if matches!(target.vendor, Vendor::Other(_)) {
        return Err(Error::UnsupportedTarget);
    }
    if target != pin.target {
        return Err(Error::WrongTarget);
    }
    if pin.version == 0 || pin.length == 0 || pin.length > policy.maximum_length {
        return Err(Error::InvalidPin);
    }
    if version < policy.minimum_version || pin.version < policy.minimum_version {
        return Err(Error::Rollback);
    }
    if version != pin.version {
        return Err(Error::WrongVersion);
    }
    if bytes.len() != pin.length {
        return Err(Error::WrongLength);
    }
    let actual = hasher.digest(bytes).map_err(Error::DigestFailure)?;
    if actual != pin.sha256 {
        return Err(Error::DigestMismatch);
    }
    Ok(Admitted { bytes, pin })
}
