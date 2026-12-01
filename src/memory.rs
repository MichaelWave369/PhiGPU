//! Fixed-capacity logical GPU memory ledger. No physical mapping or access.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Handle {
    domain: u64,
    slot: usize,
    generation: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Range {
    pub offset: u64,
    pub length: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Entry {
    owner: u64,
    generation: u64,
    range: Range,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    InvalidDomain,
    InvalidCapacity,
    InvalidOwner,
    InvalidRequest,
    NoSlots,
    NoSpace,
    GenerationExhausted,
    StaleHandle,
    WrongOwner,
    OutOfBounds,
}

/// Caller must provide a distinct, nonzero domain for each ledger lifetime.
/// Owner identities must come from the trusted host, not untrusted requests.
/// Handles are bookkeeping identifiers, not security capabilities.
pub struct Ledger<const N: usize> {
    domain: u64,
    capacity: u64,
    generation: u64,
    entries: [Option<Entry>; N],
}

impl<const N: usize> Ledger<N> {
    pub fn new(domain: u64, capacity: u64) -> Result<Self, Error> {
        if domain == 0 {
            return Err(Error::InvalidDomain);
        }
        if capacity == 0 || N == 0 {
            return Err(Error::InvalidCapacity);
        }
        Ok(Self {
            domain,
            capacity,
            generation: 0,
            entries: [None; N],
        })
    }

    pub fn allocate(&mut self, owner: u64, length: u64, alignment: u64) -> Result<Handle, Error> {
        if owner == 0 {
            return Err(Error::InvalidOwner);
        }
        if length == 0 || !alignment.is_power_of_two() {
            return Err(Error::InvalidRequest);
        }
        let slot = self
            .entries
            .iter()
            .position(Option::is_none)
            .ok_or(Error::NoSlots)?;
        let generation = self
            .generation
            .checked_add(1)
            .ok_or(Error::GenerationExhausted)?;

        // First-fit search; every collision advances past at least one entry.
        // All intervals are half-open and bounded by capacity.
        let mut offset = 0_u64;
        let range = loop {
            let end = offset.checked_add(length).ok_or(Error::NoSpace)?;
            if end > self.capacity {
                return Err(Error::NoSpace);
            }
            let mut next = offset;
            for entry in self.entries.iter().flatten() {
                let other = entry.range;
                let other_end = other.offset + other.length;
                if offset < other_end && other.offset < end {
                    next = next.max(other_end);
                }
            }
            if next == offset {
                break Range { offset, length };
            }
            let mask = alignment - 1;
            let padding = (alignment - (next & mask)) & mask;
            offset = next.checked_add(padding).ok_or(Error::NoSpace)?;
        };
        self.entries[slot] = Some(Entry {
            owner,
            generation,
            range,
        });
        self.generation = generation;
        Ok(Handle {
            domain: self.domain,
            slot,
            generation,
        })
    }

    fn entry(&self, owner: u64, handle: Handle) -> Result<&Entry, Error> {
        if handle.domain != self.domain {
            return Err(Error::StaleHandle);
        }
        let entry = self
            .entries
            .get(handle.slot)
            .and_then(Option::as_ref)
            .filter(|entry| entry.generation == handle.generation)
            .ok_or(Error::StaleHandle)?;
        if entry.owner != owner {
            return Err(Error::WrongOwner);
        }
        Ok(entry)
    }

    pub fn range(&self, owner: u64, handle: Handle) -> Result<Range, Error> {
        Ok(self.entry(owner, handle)?.range)
    }

    pub fn subrange(
        &self,
        owner: u64,
        handle: Handle,
        offset: u64,
        length: u64,
    ) -> Result<Range, Error> {
        let parent = self.range(owner, handle)?;
        let end = offset.checked_add(length).ok_or(Error::OutOfBounds)?;
        if length == 0 || end > parent.length {
            return Err(Error::OutOfBounds);
        }
        Ok(Range {
            offset: parent.offset + offset,
            length,
        })
    }

    /// Releases metadata only. Does not erase data or stop device activity.
    pub fn release(&mut self, owner: u64, handle: Handle) -> Result<(), Error> {
        self.entry(owner, handle)?;
        self.entries[handle.slot] = None;
        Ok(())
    }

    pub fn live_count(&self) -> usize {
        self.entries.iter().flatten().count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generation_never_wraps_or_mutates_on_failure() {
        let mut ledger = Ledger::<1>::new(1, 16).unwrap();
        ledger.generation = u64::MAX - 1;
        let handle = ledger.allocate(1, 1, 1).unwrap();
        ledger.release(1, handle).unwrap();
        assert_eq!(ledger.allocate(1, 1, 1), Err(Error::GenerationExhausted));
        assert_eq!(ledger.live_count(), 0);
        assert_eq!(ledger.generation, u64::MAX);
    }
}
