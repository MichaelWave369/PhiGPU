//! Logical multi-device orchestration. No physical GPU access or execution.

use crate::queue::{self, Outcome, Queue, Status};
use crate::Bdf;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Compute,
    Graphics,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeviceSpec {
    pub requester: Bdf,
    pub domain: u64,
    pub compute: bool,
    pub graphics: bool,
    pub max_work: u32,
}

impl DeviceSpec {
    fn supports(self, kind: Kind) -> bool {
        match kind {
            Kind::Compute => self.compute,
            Kind::Graphics => self.graphics,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ticket {
    device: usize,
    inner: queue::Ticket,
}

impl Ticket {
    pub fn device(self) -> usize {
        self.device
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dispatch {
    pub ticket: Ticket,
    pub requester: Bdf,
    pub owner: u64,
    pub work: u32,
    pub deadline: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Accounting {
    pub requester: Bdf,
    pub outstanding: usize,
    pub capacity: usize,
    pub quarantined: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    InvalidConfig,
    InvalidRequest,
    UnknownDevice,
    NoEligibleDevice,
    ClockRegression,
    Queue(queue::Error),
}

struct Device<const Q: usize> {
    spec: DeviceSpec,
    queue: Queue<Q>,
}

/// Owns independent synthetic queues. Domains must be unique across all
/// lifetimes and fleets; the trusted host authenticates owners and events.
pub struct Fleet<const D: usize, const Q: usize> {
    devices: [Option<Device<Q>>; D],
    clock: u64,
}

impl<const D: usize, const Q: usize> Fleet<D, Q> {
    pub fn new(specs: [DeviceSpec; D]) -> Result<Self, Error> {
        if D == 0 || Q == 0 {
            return Err(Error::InvalidConfig);
        }
        let mut devices = core::array::from_fn(|_| None);
        for (index, spec) in specs.iter().copied().enumerate() {
            if !spec.compute && !spec.graphics {
                return Err(Error::InvalidConfig);
            }
            if specs[..index]
                .iter()
                .any(|s| s.requester == spec.requester || s.domain == spec.domain)
            {
                return Err(Error::InvalidConfig);
            }
            let queue = Queue::new(spec.domain, spec.max_work).map_err(|_| Error::InvalidConfig)?;
            devices[index] = Some(Device { spec, queue });
        }
        Ok(Self { devices, clock: 0 })
    }

    fn device(&self, index: usize) -> Result<&Device<Q>, Error> {
        self.devices
            .get(index)
            .and_then(Option::as_ref)
            .ok_or(Error::UnknownDevice)
    }

    fn device_mut(&mut self, index: usize) -> Result<&mut Device<Q>, Error> {
        self.devices
            .get_mut(index)
            .and_then(Option::as_mut)
            .ok_or(Error::UnknownDevice)
    }

    /// Least outstanding records, then declaration order. No automatic retry
    /// or migration; successful admission is bound to exactly one queue.
    pub fn submit(
        &mut self,
        owner: u64,
        kind: Kind,
        work: u32,
        deadline: u64,
    ) -> Result<Ticket, Error> {
        if owner == 0 || work == 0 || deadline <= self.clock {
            return Err(Error::InvalidRequest);
        }
        let index = self
            .devices
            .iter()
            .enumerate()
            .filter_map(|(i, d)| d.as_ref().map(|d| (i, d)))
            .filter(|(_, d)| {
                d.spec.supports(kind)
                    && work <= d.spec.max_work
                    && !d.queue.is_quarantined()
                    && d.queue.outstanding() < Q
            })
            .min_by_key(|(i, d)| (d.queue.outstanding(), *i))
            .map(|(i, _)| i)
            .ok_or(Error::NoEligibleDevice)?;
        let inner = self
            .device_mut(index)?
            .queue
            .submit(owner, work, deadline)
            .map_err(Error::Queue)?;
        Ok(Ticket {
            device: index,
            inner,
        })
    }

    pub fn advance(&mut self, now: u64) -> Result<(), Error> {
        if now < self.clock {
            return Err(Error::ClockRegression);
        }
        for device in self.devices.iter_mut().flatten() {
            device.queue.advance(now).map_err(Error::Queue)?;
        }
        self.clock = now;
        Ok(())
    }

    pub fn dispatch(&mut self, index: usize) -> Result<Option<Dispatch>, Error> {
        let device = self.device_mut(index)?;
        let result = device.queue.dispatch().map_err(Error::Queue)?;
        Ok(result.map(|job| Dispatch {
            ticket: Ticket {
                device: index,
                inner: job.ticket,
            },
            requester: device.spec.requester,
            owner: job.owner,
            work: job.work,
            deadline: job.deadline,
        }))
    }

    /// Trusted executor reports a completion for its own assigned device.
    pub fn finish(&mut self, index: usize, ticket: Ticket, success: bool) -> Result<(), Error> {
        if index != ticket.device {
            return Err(Error::UnknownDevice);
        }
        self.device_mut(index)?
            .queue
            .finish(ticket.inner, success)
            .map_err(Error::Queue)
    }

    pub fn status(&self, owner: u64, ticket: Ticket) -> Result<Status, Error> {
        self.device(ticket.device)?
            .queue
            .status(owner, ticket.inner)
            .map_err(Error::Queue)
    }

    pub fn reap(&mut self, owner: u64, ticket: Ticket) -> Result<Outcome, Error> {
        self.device_mut(ticket.device)?
            .queue
            .reap(owner, ticket.inner)
            .map_err(Error::Queue)
    }

    /// Synthetic reset acknowledgement for one device only.
    pub fn recover(&mut self, index: usize) -> Result<(), Error> {
        self.device_mut(index)?
            .queue
            .recover()
            .map_err(Error::Queue)
    }

    pub fn accounting(&self, index: usize) -> Result<Accounting, Error> {
        let device = self.device(index)?;
        Ok(Accounting {
            requester: device.spec.requester,
            outstanding: device.queue.outstanding(),
            capacity: Q,
            quarantined: device.queue.is_quarantined(),
        })
    }
}
