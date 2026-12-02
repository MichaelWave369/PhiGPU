//! Bounded synthetic command scheduler. No GPU instructions or hardware access.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ticket {
    domain: u64,
    sequence: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Complete,
    Fault,
    TimedOut,
    Cancelled,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Queued,
    Running,
    Finished(Outcome),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Entry {
    ticket: Ticket,
    owner: u64,
    work: u32,
    deadline: u64,
    status: Status,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dispatch {
    pub ticket: Ticket,
    pub owner: u64,
    pub work: u32,
    pub deadline: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    InvalidConfig,
    InvalidRequest,
    Full,
    Exhausted,
    ClockRegression,
    UnknownTicket,
    WrongOwner,
    Busy,
    Quarantined,
    NotRunning,
    NotFinished,
    NotQuarantined,
}

/// Trusted host supplies unique lifetime domains, owners and monotonic ticks.
/// Work is an opaque synthetic identifier, never a native command buffer.
pub struct Queue<const N: usize> {
    domain: u64,
    sequence: u64,
    clock: u64,
    max_work: u32,
    entries: [Option<Entry>; N],
    running: Option<usize>,
    quarantined: bool,
}

impl<const N: usize> Queue<N> {
    pub fn new(domain: u64, max_work: u32) -> Result<Self, Error> {
        if N == 0 || domain == 0 || max_work == 0 {
            return Err(Error::InvalidConfig);
        }
        Ok(Self {
            domain,
            sequence: 0,
            clock: 0,
            max_work,
            entries: [None; N],
            running: None,
            quarantined: false,
        })
    }

    /// Deadlines are absolute ticks and include time spent waiting in queue.
    pub fn submit(&mut self, owner: u64, work: u32, deadline: u64) -> Result<Ticket, Error> {
        if self.quarantined {
            return Err(Error::Quarantined);
        }
        if owner == 0 || work == 0 || work > self.max_work || deadline <= self.clock {
            return Err(Error::InvalidRequest);
        }
        let slot = self
            .entries
            .iter()
            .position(Option::is_none)
            .ok_or(Error::Full)?;
        let sequence = self.sequence.checked_add(1).ok_or(Error::Exhausted)?;
        let ticket = Ticket {
            domain: self.domain,
            sequence,
        };
        self.entries[slot] = Some(Entry {
            ticket,
            owner,
            work,
            deadline,
            status: Status::Queued,
        });
        self.sequence = sequence;
        Ok(ticket)
    }

    fn slot(&self, ticket: Ticket) -> Result<usize, Error> {
        self.entries
            .iter()
            .position(|entry| entry.is_some_and(|e| e.ticket == ticket))
            .ok_or(Error::UnknownTicket)
    }

    pub fn status(&self, owner: u64, ticket: Ticket) -> Result<Status, Error> {
        let entry = self.entries[self.slot(ticket)?].ok_or(Error::UnknownTicket)?;
        if entry.owner != owner {
            return Err(Error::WrongOwner);
        }
        Ok(entry.status)
    }

    /// Expire queued work without execution; running timeout quarantines.
    pub fn advance(&mut self, now: u64) -> Result<(), Error> {
        if now < self.clock {
            return Err(Error::ClockRegression);
        }
        self.clock = now;
        for entry in self.entries.iter_mut().flatten() {
            if entry.deadline <= now {
                match entry.status {
                    Status::Queued => entry.status = Status::Finished(Outcome::TimedOut),
                    Status::Running => {
                        entry.status = Status::Finished(Outcome::TimedOut);
                        self.running = None;
                        self.quarantined = true;
                    }
                    Status::Finished(_) => {}
                }
            }
        }
        Ok(())
    }

    /// Select the earliest submitted surviving command, irrespective of slot.
    pub fn dispatch(&mut self) -> Result<Option<Dispatch>, Error> {
        if self.quarantined {
            return Err(Error::Quarantined);
        }
        if self.running.is_some() {
            return Err(Error::Busy);
        }
        let next = self
            .entries
            .iter()
            .enumerate()
            .filter_map(|(i, entry)| entry.map(|e| (i, e)))
            .filter(|(_, entry)| entry.status == Status::Queued)
            .min_by_key(|(_, entry)| entry.ticket.sequence);
        let Some((slot, mut entry)) = next else {
            return Ok(None);
        };
        entry.status = Status::Running;
        self.entries[slot] = Some(entry);
        self.running = Some(slot);
        Ok(Some(Dispatch {
            ticket: entry.ticket,
            owner: entry.owner,
            work: entry.work,
            deadline: entry.deadline,
        }))
    }

    /// Trusted synthetic executor reports completion, never an untrusted client.
    pub fn finish(&mut self, ticket: Ticket, success: bool) -> Result<(), Error> {
        if self.quarantined {
            return Err(Error::Quarantined);
        }
        let slot = self.slot(ticket)?;
        if self.running != Some(slot) {
            return Err(Error::NotRunning);
        }
        let entry = self.entries[slot].as_mut().ok_or(Error::UnknownTicket)?;
        let outcome = if success {
            Outcome::Complete
        } else {
            self.quarantined = true;
            Outcome::Fault
        };
        entry.status = Status::Finished(outcome);
        self.running = None;
        Ok(())
    }

    pub fn reap(&mut self, owner: u64, ticket: Ticket) -> Result<Outcome, Error> {
        if self.quarantined {
            return Err(Error::Quarantined);
        }
        let Status::Finished(outcome) = self.status(owner, ticket)? else {
            return Err(Error::NotFinished);
        };
        let slot = self.slot(ticket)?;
        self.entries[slot] = None;
        Ok(outcome)
    }

    /// Includes queued, running and uncollected finished records.
    pub fn outstanding(&self) -> usize {
        self.entries.iter().flatten().count()
    }

    pub fn is_quarantined(&self) -> bool {
        self.quarantined
    }

    /// Trusted model reset acknowledgement. Cancel all surviving queued work.
    /// No actual reset, quiescence, or hardware isolation is established.
    pub fn recover(&mut self) -> Result<(), Error> {
        if !self.quarantined {
            return Err(Error::NotQuarantined);
        }
        for entry in self.entries.iter_mut().flatten() {
            if entry.status == Status::Queued {
                entry.status = Status::Finished(Outcome::Cancelled);
            }
        }
        self.quarantined = false;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sequence_never_wraps() {
        let mut queue = Queue::<1>::new(1, 4).unwrap();
        queue.sequence = u64::MAX;
        assert_eq!(queue.submit(1, 1, 10), Err(Error::Exhausted));
        assert!(queue.dispatch().unwrap().is_none());
    }
}
