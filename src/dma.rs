//! Offline DMA lifecycle model. No physical mappings or bus-master control.

use crate::memory::{self, Handle, Ledger, Range};
use crate::Bdf;

pub const PAGE_SIZE: u64 = 4096;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    DeviceRead,
    DeviceWrite,
    DeviceReadWrite,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Request {
    pub allocation: Handle,
    pub offset: u64,
    pub length: u64,
    pub iova: u64,
    pub access: Access,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mapping {
    pub requester: Bdf,
    pub logical: Range,
    pub iova: u64,
    pub access: Access,
}

/// Synthetic backend seam. Success is a model acknowledgement only.
/// A future real adapter would need independent pinning, requester isolation,
/// permissions, quiescence, IOTLB invalidation and recovery witnesses.
pub trait ModelBackend {
    type Error;
    fn install(&mut self, mapping: Mapping) -> Result<(), Self::Error>;
    fn revoke(&mut self, mapping: Mapping) -> Result<(), Self::Error>;
    fn recover(&mut self, mapping: Mapping) -> Result<(), Self::Error>;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Idle,
    Active,
    Quarantined,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error<E> {
    InvalidAperture,
    InvalidRange,
    OutsideAperture,
    Busy,
    Quarantined,
    Idle,
    WrongOwner,
    Memory(memory::Error),
    Backend(E),
}

#[derive(Clone, Copy)]
struct Pending {
    owner: u64,
    mapping: Mapping,
}

/// Owns its ledger exclusively; only one mapping may be active.
/// This model is not suitable for real device programming.
pub struct Controller<B, const N: usize> {
    backend: B,
    ledger: Ledger<N>,
    requester: Bdf,
    aperture: Range,
    state: State,
    pending: Option<Pending>,
}

impl<B: ModelBackend, const N: usize> Controller<B, N> {
    pub fn new(
        backend: B,
        ledger: Ledger<N>,
        requester: Bdf,
        aperture: Range,
    ) -> Result<Self, Error<B::Error>> {
        if aperture.offset % PAGE_SIZE != 0
            || aperture.length == 0
            || aperture.length % PAGE_SIZE != 0
            || aperture.offset.checked_add(aperture.length).is_none()
        {
            return Err(Error::InvalidAperture);
        }
        Ok(Self {
            backend,
            ledger,
            requester,
            aperture,
            state: State::Idle,
            pending: None,
        })
    }

    pub fn state(&self) -> State {
        self.state
    }

    fn require_idle(&self) -> Result<(), Error<B::Error>> {
        match self.state {
            State::Idle => Ok(()),
            State::Active => Err(Error::Busy),
            State::Quarantined => Err(Error::Quarantined),
        }
    }

    pub fn allocate(
        &mut self,
        owner: u64,
        length: u64,
        alignment: u64,
    ) -> Result<Handle, Error<B::Error>> {
        self.require_idle()?;
        self.ledger
            .allocate(owner, length, alignment)
            .map_err(Error::Memory)
    }

    pub fn release(&mut self, owner: u64, handle: Handle) -> Result<(), Error<B::Error>> {
        self.require_idle()?;
        self.ledger.release(owner, handle).map_err(Error::Memory)
    }

    pub fn map(&mut self, owner: u64, request: Request) -> Result<Mapping, Error<B::Error>> {
        self.require_idle()?;
        let logical = self
            .ledger
            .subrange(owner, request.allocation, request.offset, request.length)
            .map_err(Error::Memory)?;
        if logical.offset % PAGE_SIZE != 0
            || logical.length % PAGE_SIZE != 0
            || request.iova % PAGE_SIZE != 0
        {
            return Err(Error::InvalidRange);
        }
        let end = request
            .iova
            .checked_add(logical.length)
            .ok_or(Error::OutsideAperture)?;
        if request.iova < self.aperture.offset || end > self.aperture.offset + self.aperture.length
        {
            return Err(Error::OutsideAperture);
        }
        let mapping = Mapping {
            requester: self.requester,
            logical,
            iova: request.iova,
            access: request.access,
        };
        // Retain the record before any backend call: a failed operation may
        // have partially succeeded. No memory reuse until recovery succeeds.
        self.pending = Some(Pending { owner, mapping });
        self.state = State::Quarantined;
        self.backend.install(mapping).map_err(Error::Backend)?;
        self.state = State::Active;
        Ok(mapping)
    }

    pub fn unmap(&mut self, owner: u64) -> Result<(), Error<B::Error>> {
        match self.state {
            State::Idle => return Err(Error::Idle),
            State::Quarantined => return Err(Error::Quarantined),
            State::Active => {}
        }
        let pending = self.pending.ok_or(Error::Quarantined)?;
        if pending.owner != owner {
            return Err(Error::WrongOwner);
        }
        self.state = State::Quarantined;
        self.backend
            .revoke(pending.mapping)
            .map_err(Error::Backend)?;
        self.pending = None;
        self.state = State::Idle;
        Ok(())
    }

    /// Trusted model supervisor only; not a user-facing authorization API.
    pub fn recover(&mut self) -> Result<(), Error<B::Error>> {
        match self.state {
            State::Idle => return Err(Error::Idle),
            State::Active => return Err(Error::Busy),
            State::Quarantined => {}
        }
        let pending = self.pending.ok_or(Error::Quarantined)?;
        self.backend
            .recover(pending.mapping)
            .map_err(Error::Backend)?;
        self.pending = None;
        self.state = State::Idle;
        Ok(())
    }
}
