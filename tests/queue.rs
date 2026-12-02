use phigpu::queue::{Error, Outcome, Queue, Status};

#[test]
fn rejects_invalid_configuration() {
    assert!(Queue::<0>::new(1, 1).is_err());
    assert!(Queue::<1>::new(0, 1).is_err());
    assert!(Queue::<1>::new(1, 0).is_err());
}

#[test]
fn rejects_invalid_requests() {
    let mut q = Queue::<2>::new(1, 8).unwrap();
    q.advance(3).unwrap();
    for (owner, work, deadline) in [(0, 1, 4), (1, 0, 4), (1, 9, 4), (1, 1, 3)] {
        assert_eq!(q.submit(owner, work, deadline), Err(Error::InvalidRequest));
    }
    assert!(q.dispatch().unwrap().is_none());
}

#[test]
fn fifo_survives_slot_reuse() {
    let mut q = Queue::<2>::new(1, 8).unwrap();
    let a = q.submit(1, 1, 10).unwrap();
    let b = q.submit(2, 2, 10).unwrap();
    assert_eq!(q.dispatch().unwrap().unwrap().ticket, a);
    q.finish(a, true).unwrap();
    assert_eq!(q.reap(1, a), Ok(Outcome::Complete));
    let c = q.submit(1, 3, 10).unwrap();
    assert_eq!(q.dispatch().unwrap().unwrap().ticket, b);
    q.finish(b, true).unwrap();
    assert_eq!(q.dispatch().unwrap().unwrap().ticket, c);
}

#[test]
fn capacity_retains_uncollected_completion() {
    let mut q = Queue::<1>::new(1, 8).unwrap();
    let a = q.submit(1, 1, 10).unwrap();
    assert_eq!(q.submit(1, 1, 10), Err(Error::Full));
    q.dispatch().unwrap();
    q.finish(a, true).unwrap();
    assert_eq!(q.submit(1, 1, 10), Err(Error::Full));
    q.reap(1, a).unwrap();
    assert!(q.submit(1, 1, 10).is_ok());
}

#[test]
fn owners_and_domains_are_checked() {
    let mut a = Queue::<1>::new(1, 8).unwrap();
    let mut b = Queue::<1>::new(2, 8).unwrap();
    let t = a.submit(1, 1, 10).unwrap();
    b.submit(1, 1, 10).unwrap();
    assert_eq!(b.status(1, t), Err(Error::UnknownTicket));
    assert_eq!(a.status(2, t), Err(Error::WrongOwner));
    a.dispatch().unwrap();
    a.finish(t, true).unwrap();
    assert_eq!(a.reap(2, t), Err(Error::WrongOwner));
    assert_eq!(a.reap(1, t), Ok(Outcome::Complete));
    assert_eq!(a.status(1, t), Err(Error::UnknownTicket));
}

#[test]
fn rejects_out_of_order_and_duplicate_completion() {
    let mut q = Queue::<2>::new(1, 8).unwrap();
    let a = q.submit(1, 1, 10).unwrap();
    let b = q.submit(1, 2, 10).unwrap();
    assert_eq!(q.finish(a, true), Err(Error::NotRunning));
    q.dispatch().unwrap();
    assert_eq!(q.dispatch(), Err(Error::Busy));
    assert_eq!(q.finish(b, true), Err(Error::NotRunning));
    assert_eq!(q.reap(1, a), Err(Error::NotFinished));
    q.finish(a, true).unwrap();
    assert_eq!(q.finish(a, true), Err(Error::NotRunning));
}

#[test]
fn queued_deadline_expires_without_quarantine() {
    let mut q = Queue::<2>::new(1, 8).unwrap();
    let a = q.submit(1, 1, 3).unwrap();
    let b = q.submit(1, 2, 4).unwrap();
    q.advance(3).unwrap();
    assert!(!q.is_quarantined());
    assert_eq!(q.reap(1, a), Ok(Outcome::TimedOut));
    assert_eq!(q.dispatch().unwrap().unwrap().ticket, b);
}

#[test]
fn running_timeout_quarantines_and_retains_records() {
    let mut q = Queue::<2>::new(1, 8).unwrap();
    let a = q.submit(1, 1, 3).unwrap();
    let b = q.submit(1, 2, 8).unwrap();
    q.dispatch().unwrap();
    q.advance(3).unwrap();
    assert!(q.is_quarantined());
    assert_eq!(q.finish(a, true), Err(Error::Quarantined));
    assert_eq!(q.dispatch(), Err(Error::Quarantined));
    assert_eq!(q.submit(1, 1, 9), Err(Error::Quarantined));
    assert_eq!(q.reap(1, a), Err(Error::Quarantined));
    q.recover().unwrap();
    assert_eq!(q.reap(1, a), Ok(Outcome::TimedOut));
    assert_eq!(q.reap(1, b), Ok(Outcome::Cancelled));
    assert!(q.dispatch().unwrap().is_none());
}

#[test]
fn fault_requires_recovery_and_cancels_queued_work() {
    let mut q = Queue::<2>::new(1, 8).unwrap();
    let a = q.submit(1, 1, 10).unwrap();
    let b = q.submit(2, 2, 10).unwrap();
    q.dispatch().unwrap();
    q.finish(a, false).unwrap();
    assert_eq!(q.status(1, a), Ok(Status::Finished(Outcome::Fault)));
    assert_eq!(q.dispatch(), Err(Error::Quarantined));
    q.recover().unwrap();
    assert_eq!(q.reap(1, a), Ok(Outcome::Fault));
    assert_eq!(q.reap(2, b), Ok(Outcome::Cancelled));
    assert_eq!(q.recover(), Err(Error::NotQuarantined));
    assert!(q.submit(1, 1, 10).is_ok());
}

#[test]
fn monotonic_clock_cannot_be_rewound() {
    let mut q = Queue::<1>::new(1, 8).unwrap();
    q.advance(5).unwrap();
    assert_eq!(q.advance(4), Err(Error::ClockRegression));
    assert_eq!(q.submit(1, 1, 5), Err(Error::InvalidRequest));
    assert!(q.submit(1, 1, 6).is_ok());
}
