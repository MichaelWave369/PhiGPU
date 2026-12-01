//! Validate caller-supplied PCI type-0 BAR snapshots without hardware access.
//! Sizes must come from a trusted resource allocator, never guessed from BAR values.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Space {
    Memory32 { prefetchable: bool },
    Memory64 { prefetchable: bool },
    Io,
}

impl Space {
    fn is_io(self) -> bool {
        matches!(self, Self::Io)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Resource {
    space: Space,
    base: u64,
    size: u64,
}

impl Resource {
    pub const fn space(self) -> Space {
        self.space
    }

    pub const fn base(self) -> u64 {
        self.base
    }

    pub const fn size(self) -> u64 {
        self.size
    }

    /// Return an absolute metadata address, not a mapping or permission.
    pub fn subrange(self, offset: u64, length: u64) -> Option<u64> {
        if length == 0 || offset.checked_add(length)? > self.size {
            return None;
        }
        self.base.checked_add(offset)
    }

    fn last(self) -> u64 {
        self.base + (self.size - 1)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BarError {
    UnsupportedHeader,
    ReservedEncoding(usize),
    MissingSize(usize),
    Unassigned(usize),
    InvalidSize(usize),
    Misaligned(usize),
    AddressOverflow(usize),
    MissingHighWord(usize),
    SizeOnHighWord(usize),
    Overlap(usize, usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Snapshot {
    resources: [Option<Resource>; 6],
}

impl Snapshot {
    /// The upper slot of a 64-bit BAR never contains a second resource.
    pub fn resource(&self, slot: usize) -> Option<Resource> {
        self.resources.get(slot).copied().flatten()
    }
}

/// Validate an already captured type-0 configuration header.
/// Zero DWORD plus no size represents an absent slot. Unassigned resources,
/// legacy below-1MiB memory encodings, and ambiguous snapshots are rejected.
/// This checks local arithmetic only; it cannot prove freshness or ownership.
pub fn validate(
    header_type: u8,
    raw: [u32; 6],
    sizes: [Option<u64>; 6],
) -> Result<Snapshot, BarError> {
    if header_type & 0x7f != 0 {
        return Err(BarError::UnsupportedHeader);
    }

    let mut resources: [Option<Resource>; 6] = [None; 6];
    let mut i = 0;
    while i < raw.len() {
        let word = raw[i];
        if word == 0 && sizes[i].is_none() {
            i += 1;
            continue;
        }
        let (space, base, slots) = if word & 1 != 0 {
            if word & 2 != 0 {
                return Err(BarError::ReservedEncoding(i));
            }
            (Space::Io, u64::from(word & !3), 1)
        } else {
            let prefetchable = word & 8 != 0;
            match (word >> 1) & 3 {
                0 => (Space::Memory32 { prefetchable }, u64::from(word & !15), 1),
                2 => {
                    if i == 5 {
                        return Err(BarError::MissingHighWord(i));
                    }
                    if sizes[i + 1].is_some() {
                        return Err(BarError::SizeOnHighWord(i + 1));
                    }
                    (
                        Space::Memory64 { prefetchable },
                        (u64::from(raw[i + 1]) << 32) | u64::from(word & !15),
                        2,
                    )
                }
                _ => return Err(BarError::ReservedEncoding(i)),
            }
        };
        let size = sizes[i].ok_or(BarError::MissingSize(i))?;
        if base == 0 {
            return Err(BarError::Unassigned(i));
        }
        let minimum = if space.is_io() { 4 } else { 16 };
        if size < minimum || !size.is_power_of_two() {
            return Err(BarError::InvalidSize(i));
        }
        if base & (size - 1) != 0 {
            return Err(BarError::Misaligned(i));
        }
        let last = base
            .checked_add(size - 1)
            .ok_or(BarError::AddressOverflow(i))?;
        if !matches!(space, Space::Memory64 { .. }) && last > u64::from(u32::MAX) {
            return Err(BarError::AddressOverflow(i));
        }
        for (previous, entry) in resources.iter().enumerate().take(i) {
            if let Some(other) = entry {
                if space.is_io() == other.space.is_io()
                    && base <= other.last()
                    && other.base <= last
                {
                    return Err(BarError::Overlap(previous, i));
                }
            }
        }
        resources[i] = Some(Resource { space, base, size });
        i += slots;
    }

    Ok(Snapshot { resources })
}
