#![no_std]
#![forbid(unsafe_code)]

//! GPU candidate discovery and offline resource bookkeeping.
//! The caller owns the PCI transport; discovery grants no hardware authority.

pub mod bar;
pub mod compute;
pub mod dma;
pub mod firmware;
pub mod fleet;
pub mod graphics;
pub mod memory;
pub mod queue;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bdf {
    segment: u16,
    bus: u8,
    device: u8,
    function: u8,
}

impl Bdf {
    pub const fn new(segment: u16, bus: u8, device: u8, function: u8) -> Option<Self> {
        if device >= 32 || function >= 8 {
            return None;
        }
        Some(Self {
            segment,
            bus,
            device,
            function,
        })
    }

    pub const fn parts(self) -> (u16, u8, u8, u8) {
        (self.segment, self.bus, self.device, self.function)
    }
}

/// An aligned PCI configuration DWORD reader.
/// Implementers must serialize access as required and return transport errors.
pub trait ConfigRead {
    type Error;
    fn read32(&mut self, address: Bdf, offset: u16) -> Result<u32, Self::Error>;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Vendor {
    Nvidia,
    Amd,
    Intel,
    Other(u16),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Candidate {
    pub address: Bdf,
    pub vendor: Vendor,
    pub device_id: u16,
    pub subclass: u8,
    pub programming_interface: u8,
    pub revision: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProbeError<E> {
    Transport(E),
    InvalidIdentity,
    InvalidClass,
}

/// Inspect one caller-enumerated function using at most two configuration reads.
/// A returned candidate is display-class metadata, not a driver admission.
pub fn probe<R: ConfigRead>(
    reader: &mut R,
    address: Bdf,
) -> Result<Option<Candidate>, ProbeError<R::Error>> {
    let id = reader.read32(address, 0).map_err(ProbeError::Transport)?;
    let vendor_id = id as u16;
    let device_id = (id >> 16) as u16;
    if vendor_id == 0xffff {
        return Ok(None);
    }
    if vendor_id == 0 || device_id == 0xffff {
        return Err(ProbeError::InvalidIdentity);
    }
    let class = reader.read32(address, 8).map_err(ProbeError::Transport)?;
    if class == u32::MAX {
        return Err(ProbeError::InvalidClass);
    }
    if class >> 24 != 0x03 {
        return Ok(None);
    }
    let vendor = match vendor_id {
        0x10de => Vendor::Nvidia,
        0x1002 => Vendor::Amd,
        0x8086 => Vendor::Intel,
        other => Vendor::Other(other),
    };
    Ok(Some(Candidate {
        address,
        vendor,
        device_id,
        subclass: (class >> 16) as u8,
        programming_interface: (class >> 8) as u8,
        revision: class as u8,
    }))
}
