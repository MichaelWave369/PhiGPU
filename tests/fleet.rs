use phigpu::fleet::{DeviceSpec, Error, Fleet, Kind};
use phigpu::queue::{self, Outcome, Status};
use phigpu::Bdf;

fn spec(device: u8, domain: u64) -> DeviceSpec {
    DeviceSpec {
        requester: Bdf::new(0, 1, device, 0).unwrap(),
        domain,
        compute: true,
        graphics: true,
        max_work: 8,
    }
}

fn fleet() -> Fleet<2, 2> {
    Fleet::new([spec(0, 1), spec(1, 2)]).unwrap()
}

#[test]
fn invalid_configs_denied() {
    assert!(Fleet::<0, 1>::new([]).is_err());
    assert!(Fleet::<1, 0>::new([spec(0, 1)]).is_err());
    assert!(Fleet::<2, 1>::new([spec(0, 1), spec(0, 2)]).is_err());
    assert!(Fleet::<2, 1>::new([spec(0, 1), spec(1, 1)]).is_err());
    assert!(Fleet::<1, 1>::new([spec(0, 0)]).is_err());
    let mut s = spec(0, 1);
    s.max_work = 0;
    assert!(Fleet::<1, 1>::new([s]).is_err());
    s.max_work = 1;
    s.compute = false;
    s.graphics = false;
    assert!(Fleet::<1, 1>::new([s]).is_err());
}

#[test]
fn capability_and_work_limit_filtering() {
    let mut a = spec(0, 1);
    a.graphics = false;
    a.max_work = 2;
    let mut b = spec(1, 2);
    b.compute = false;
    let mut f = Fleet::<2, 2>::new([a, b]).unwrap();
    let t = f.submit(1, Kind::Graphics, 8, 10).unwrap();
    assert_eq!(t.device(), 1);
    assert_eq!(
        f.submit(1, Kind::Compute, 3, 10),
        Err(Error::NoEligibleDevice)
    );
    assert_eq!(f.submit(1, Kind::Compute, 2, 10).unwrap().device(), 0);
}

#[test]
fn deterministic_least_load_and_ties() {
    let mut f = fleet();
    for expected in [0, 1, 0, 1] {
        let t = f.submit(1, Kind::Compute, 1, 10).unwrap();
        assert_eq!(t.device(), expected);
    }
    assert_eq!(f.accounting(0).unwrap().outstanding, 2);
    assert_eq!(f.accounting(1).unwrap().outstanding, 2);
    assert_eq!(
        f.submit(1, Kind::Compute, 1, 10),
        Err(Error::NoEligibleDevice)
    );
}

#[test]
fn finished_records_count_until_owner_reaps() {
    let mut f = Fleet::<1, 1>::new([spec(0, 1)]).unwrap();
    let t = f.submit(7, Kind::Compute, 1, 10).unwrap();
    let job = f.dispatch(0).unwrap().unwrap();
    assert_eq!(job.requester, spec(0, 1).requester);
    assert_eq!(job.owner, 7);
    assert_eq!(job.ticket, t);
    f.finish(0, t, true).unwrap();
    assert_eq!(f.accounting(0).unwrap().outstanding, 1);
    assert_eq!(f.accounting(0).unwrap().capacity, 1);
    assert_eq!(
        f.submit(7, Kind::Compute, 1, 10),
        Err(Error::NoEligibleDevice)
    );
    assert_eq!(f.reap(8, t), Err(Error::Queue(queue::Error::WrongOwner)));
    assert_eq!(f.reap(7, t), Ok(Outcome::Complete));
    assert_eq!(f.accounting(0).unwrap().outstanding, 0);
}

#[test]
fn wrong_device_completion_cannot_mutate_either_queue() {
    let mut f = fleet();
    let a = f.submit(1, Kind::Compute, 1, 10).unwrap();
    let b = f.submit(2, Kind::Compute, 1, 10).unwrap();
    f.dispatch(0).unwrap();
    f.dispatch(1).unwrap();
    assert_eq!(f.finish(1, a, true), Err(Error::UnknownDevice));
    assert_eq!(f.status(1, a), Ok(Status::Running));
    assert_eq!(f.status(2, b), Ok(Status::Running));
    f.finish(0, a, true).unwrap();
    f.finish(1, b, true).unwrap();
}

#[test]
fn device_fault_is_contained_and_recovery_cancels_only_its_queue() {
    let mut f = fleet();
    let a = f.submit(1, Kind::Compute, 1, 10).unwrap();
    let b = f.submit(2, Kind::Compute, 1, 10).unwrap();
    let c = f.submit(1, Kind::Compute, 2, 10).unwrap();
    f.dispatch(0).unwrap();
    f.dispatch(1).unwrap();
    f.finish(0, a, false).unwrap();
    assert!(f.accounting(0).unwrap().quarantined);
    assert!(!f.accounting(1).unwrap().quarantined);
    assert_eq!(f.dispatch(0), Err(Error::Queue(queue::Error::Quarantined)));
    let d = f.submit(2, Kind::Compute, 2, 10).unwrap();
    assert_eq!(d.device(), 1);
    f.finish(1, b, true).unwrap();
    f.recover(0).unwrap();
    assert_eq!(f.reap(1, a), Ok(Outcome::Fault));
    assert_eq!(f.reap(1, c), Ok(Outcome::Cancelled));
    assert_eq!(f.reap(2, b), Ok(Outcome::Complete));
    assert_eq!(f.dispatch(1).unwrap().unwrap().ticket, d);
}

#[test]
fn running_timeout_does_not_quarantine_other_device() {
    let mut f = fleet();
    let a = f.submit(1, Kind::Compute, 1, 3).unwrap();
    let b = f.submit(2, Kind::Compute, 1, 8).unwrap();
    f.dispatch(0).unwrap();
    f.dispatch(1).unwrap();
    f.advance(3).unwrap();
    assert_eq!(f.status(1, a), Ok(Status::Finished(Outcome::TimedOut)));
    assert_eq!(f.status(2, b), Ok(Status::Running));
    assert!(f.accounting(0).unwrap().quarantined);
    f.finish(1, b, true).unwrap();
    assert_eq!(f.reap(2, b), Ok(Outcome::Complete));
}

#[test]
fn clock_regression_and_invalid_requests_denied() {
    let mut f = fleet();
    f.advance(5).unwrap();
    assert_eq!(f.advance(4), Err(Error::ClockRegression));
    for (owner, work, deadline) in [(0, 1, 6), (1, 0, 6), (1, 1, 5)] {
        assert_eq!(
            f.submit(owner, Kind::Compute, work, deadline),
            Err(Error::InvalidRequest)
        );
    }
    assert_eq!(f.accounting(0).unwrap().outstanding, 0);
    assert_eq!(f.accounting(1).unwrap().outstanding, 0);
}

#[test]
fn foreign_fleet_and_expired_tickets_rejected() {
    let mut a = fleet();
    let mut b = Fleet::<2, 2>::new([spec(0, 3), spec(1, 4)]).unwrap();
    let t = a.submit(1, Kind::Compute, 1, 10).unwrap();
    b.submit(1, Kind::Compute, 1, 10).unwrap();
    assert_eq!(
        b.status(1, t),
        Err(Error::Queue(queue::Error::UnknownTicket))
    );
    a.dispatch(0).unwrap();
    a.finish(0, t, true).unwrap();
    a.reap(1, t).unwrap();
    a.submit(1, Kind::Compute, 1, 10).unwrap();
    assert_eq!(
        a.status(1, t),
        Err(Error::Queue(queue::Error::UnknownTicket))
    );
}

#[test]
fn invalid_device_indices_rejected() {
    let mut f = fleet();
    assert_eq!(f.accounting(2), Err(Error::UnknownDevice));
    assert_eq!(f.dispatch(2), Err(Error::UnknownDevice));
    assert_eq!(f.recover(2), Err(Error::UnknownDevice));
}

#[test]
fn two_device_reference_compute_witness() {
    let mut f = fleet();
    let a = f.submit(1, Kind::Compute, 1, 10).unwrap();
    let b = f.submit(2, Kind::Compute, 2, 10).unwrap();
    let first = f.dispatch(0).unwrap().unwrap();
    let second = f.dispatch(1).unwrap().unwrap();
    assert_eq!(first.ticket, a);
    assert_eq!(second.ticket, b);
    assert_eq!(phigpu::compute::dot(&[3, 6, 9], &[1, 2, 3]), Ok(42));
    let mut out = [0; 2];
    phigpu::compute::add(&[3, 6], &[6, 3], &mut out).unwrap();
    assert_eq!(out, [9, 9]);
    f.finish(1, b, true).unwrap();
    f.finish(0, a, true).unwrap();
    assert_eq!(f.reap(1, a), Ok(Outcome::Complete));
    assert_eq!(f.reap(2, b), Ok(Outcome::Complete));
}
