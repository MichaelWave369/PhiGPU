use phigpu::memory::{Error, Ledger, Range};

#[test]
fn rejects_invalid_ledger_parameters() {
    assert!(matches!(
        Ledger::<1>::new(0, 16),
        Err(Error::InvalidDomain)
    ));
    assert!(matches!(
        Ledger::<0>::new(1, 16),
        Err(Error::InvalidCapacity)
    ));
    assert!(matches!(
        Ledger::<1>::new(1, 0),
        Err(Error::InvalidCapacity)
    ));
}

#[test]
fn allocation_alignment_and_no_overlap() {
    let mut ledger = Ledger::<4>::new(1, 128).unwrap();
    let a = ledger.allocate(1, 7, 1).unwrap();
    let b = ledger.allocate(2, 16, 16).unwrap();
    let c = ledger.allocate(1, 8, 8).unwrap();
    assert_eq!(ledger.range(1, a).unwrap().offset, 0);
    assert_eq!(ledger.range(2, b).unwrap().offset, 16);
    assert_eq!(ledger.range(1, c).unwrap().offset, 8);
    assert_eq!(ledger.live_count(), 3);
}

#[test]
fn rejects_invalid_requests_without_mutation() {
    let mut ledger = Ledger::<2>::new(1, 16).unwrap();
    assert_eq!(ledger.allocate(0, 1, 1), Err(Error::InvalidOwner));
    for (length, alignment) in [(0, 1), (1, 0), (1, 3)] {
        assert_eq!(
            ledger.allocate(1, length, alignment),
            Err(Error::InvalidRequest)
        );
    }
    assert_eq!(ledger.live_count(), 0);
}

#[test]
fn enforces_owner_on_every_operation() {
    let mut ledger = Ledger::<2>::new(1, 16).unwrap();
    let h = ledger.allocate(9, 8, 1).unwrap();
    assert_eq!(ledger.range(8, h), Err(Error::WrongOwner));
    assert_eq!(ledger.subrange(8, h, 0, 1), Err(Error::WrongOwner));
    assert_eq!(ledger.release(8, h), Err(Error::WrongOwner));
    assert_eq!(ledger.live_count(), 1);
}

#[test]
fn stale_handle_cannot_access_reused_slot() {
    let mut ledger = Ledger::<1>::new(1, 16).unwrap();
    let old = ledger.allocate(1, 8, 1).unwrap();
    ledger.release(1, old).unwrap();
    assert_eq!(ledger.release(1, old), Err(Error::StaleHandle));
    let new = ledger.allocate(1, 8, 1).unwrap();
    assert_ne!(old, new);
    assert_eq!(ledger.range(1, old), Err(Error::StaleHandle));
    assert_eq!(ledger.release(1, old), Err(Error::StaleHandle));
    assert_eq!(ledger.range(1, new).unwrap().offset, 0);
}

#[test]
fn separate_domains_reject_each_others_handles() {
    let mut a = Ledger::<1>::new(1, 16).unwrap();
    let mut b = Ledger::<1>::new(2, 16).unwrap();
    let h = a.allocate(1, 8, 1).unwrap();
    let own = b.allocate(1, 8, 1).unwrap();
    assert_eq!(b.range(1, h), Err(Error::StaleHandle));
    assert_eq!(b.release(1, h), Err(Error::StaleHandle));
    assert!(b.range(1, own).is_ok());
}

#[test]
fn checks_subrange_bounds_and_overflow() {
    let mut ledger = Ledger::<2>::new(1, 32).unwrap();
    ledger.allocate(1, 8, 1).unwrap();
    let h = ledger.allocate(2, 8, 8).unwrap();
    assert_eq!(
        ledger.subrange(2, h, 7, 1),
        Ok(Range {
            offset: 15,
            length: 1
        })
    );
    for (offset, length) in [(8, 1), (7, 2), (0, 0), (u64::MAX, 2)] {
        assert_eq!(
            ledger.subrange(2, h, offset, length),
            Err(Error::OutOfBounds)
        );
    }
}

#[test]
fn slot_exhaustion_preserves_live_allocations() {
    let mut ledger = Ledger::<1>::new(1, 32).unwrap();
    let h = ledger.allocate(1, 1, 1).unwrap();
    assert_eq!(ledger.allocate(1, 1, 1), Err(Error::NoSlots));
    assert_eq!(ledger.live_count(), 1);
    assert_eq!(ledger.range(1, h).unwrap().length, 1);
}

#[test]
fn capacity_exhaustion_and_recovery() {
    let mut ledger = Ledger::<2>::new(1, 16).unwrap();
    let h = ledger.allocate(1, 16, 1).unwrap();
    assert_eq!(ledger.allocate(2, 1, 1), Err(Error::NoSpace));
    assert_eq!(ledger.live_count(), 1);
    ledger.release(1, h).unwrap();
    let new = ledger.allocate(2, 16, 1).unwrap();
    assert_eq!(ledger.range(2, new).unwrap().offset, 0);
}

#[test]
fn fragmentation_requires_contiguous_space() {
    let mut ledger = Ledger::<4>::new(1, 24).unwrap();
    let a = ledger.allocate(1, 8, 1).unwrap();
    let b = ledger.allocate(1, 8, 1).unwrap();
    let c = ledger.allocate(1, 8, 1).unwrap();
    ledger.release(1, a).unwrap();
    ledger.release(1, c).unwrap();
    assert_eq!(ledger.allocate(1, 12, 1), Err(Error::NoSpace));
    ledger.release(1, b).unwrap();
    let h = ledger.allocate(1, 24, 1).unwrap();
    assert_eq!(ledger.range(1, h).unwrap().offset, 0);
}

#[test]
fn extreme_capacity_does_not_wrap() {
    let mut ledger = Ledger::<2>::new(1, u64::MAX).unwrap();
    let h = ledger.allocate(1, u64::MAX, 1).unwrap();
    assert_eq!(ledger.allocate(1, 1, 1), Err(Error::NoSpace));
    assert_eq!(
        ledger.subrange(1, h, u64::MAX - 1, 1).unwrap().offset,
        u64::MAX - 1
    );
    ledger.release(1, h).unwrap();
    ledger.allocate(1, u64::MAX - 1, 1).unwrap();
    assert_eq!(ledger.allocate(1, 1, 8), Err(Error::NoSpace));
}
