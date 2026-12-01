use phigpu::dma::{Access, Controller, Error, Mapping, ModelBackend, Request, State};
use phigpu::memory::{self, Handle, Ledger, Range};
use phigpu::Bdf;
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Default)]
struct Witness {
    calls: Vec<(&'static str, Mapping)>,
    fail_install: bool,
    fail_revoke: bool,
    fail_recover: bool,
}

struct Mock(Rc<RefCell<Witness>>);

impl ModelBackend for Mock {
    type Error = u8;

    fn install(&mut self, mapping: Mapping) -> Result<(), u8> {
        let mut w = self.0.borrow_mut();
        w.calls.push(("install", mapping));
        if w.fail_install {
            Err(1)
        } else {
            Ok(())
        }
    }

    fn revoke(&mut self, mapping: Mapping) -> Result<(), u8> {
        let mut w = self.0.borrow_mut();
        w.calls.push(("revoke", mapping));
        if w.fail_revoke {
            Err(2)
        } else {
            Ok(())
        }
    }

    fn recover(&mut self, mapping: Mapping) -> Result<(), u8> {
        let mut w = self.0.borrow_mut();
        w.calls.push(("recover", mapping));
        if w.fail_recover {
            Err(3)
        } else {
            Ok(())
        }
    }
}

type Device = Controller<Mock, 4>;

fn aperture() -> Range {
    Range {
        offset: 0x10000,
        length: 0x4000,
    }
}

fn requester() -> Bdf {
    Bdf::new(0, 1, 0, 0).unwrap()
}

fn setup() -> (Device, Rc<RefCell<Witness>>, Handle) {
    let witness = Rc::new(RefCell::new(Witness::default()));
    let ledger = Ledger::new(1, 0x8000).unwrap();
    let mut device = Controller::new(Mock(witness.clone()), ledger, requester(), aperture()).unwrap();
    let handle = device.allocate(7, 0x2000, 0x1000).unwrap();
    (device, witness, handle)
}

fn request(allocation: Handle) -> Request {
    Request {
        allocation,
        offset: 0,
        length: 0x1000,
        iova: 0x10000,
        access: Access::DeviceRead,
    }
}

#[test]
fn invalid_apertures_rejected() {
    for (offset, length) in [(1, 4096), (0, 0), (0, 1), (u64::MAX - 4095, 4096)] {
        let backend = Mock(Rc::new(RefCell::new(Witness::default())));
        let ledger = Ledger::<1>::new(1, 4096).unwrap();
        assert!(matches!(
            Controller::new(backend, ledger, requester(), Range { offset, length }),
            Err(Error::InvalidAperture)
        ));
    }
}

#[test]
fn mapping_preserves_requester_range_and_permission() {
    let (mut d, w, h) = setup();
    let mut req = request(h);
    req.offset = 0x1000;
    req.access = Access::DeviceWrite;
    let mapping = d.map(7, req).unwrap();
    assert_eq!(mapping.requester, requester());
    assert_eq!(mapping.logical.offset, 0x1000);
    assert_eq!(mapping.logical.length, 0x1000);
    assert_eq!(mapping.iova, req.iova);
    assert_eq!(mapping.access, Access::DeviceWrite);
    assert_eq!(d.state(), State::Active);
    d.unmap(7).unwrap();
    assert_eq!(d.state(), State::Idle);
    assert_eq!(
        w.borrow().calls,
        vec![("install", mapping), ("revoke", mapping)]
    );
    d.release(7, h).unwrap();
}

#[test]
fn wrong_owner_and_stale_handle_never_reach_backend() {
    let (mut d, w, h) = setup();
    assert_eq!(
        d.map(8, request(h)),
        Err(Error::Memory(memory::Error::WrongOwner))
    );
    d.release(7, h).unwrap();
    assert_eq!(
        d.map(7, request(h)),
        Err(Error::Memory(memory::Error::StaleHandle))
    );
    assert!(w.borrow().calls.is_empty());
}

#[test]
fn unaligned_and_out_of_allocation_denied() {
    let (mut d, w, h) = setup();
    for (offset, length, iova) in [
        (1, 4096, 0x10000),
        (0, 1, 0x10000),
        (0, 4096, 0x10001),
    ] {
        let mut req = request(h);
        req.offset = offset;
        req.length = length;
        req.iova = iova;
        assert_eq!(d.map(7, req), Err(Error::InvalidRange));
    }
    let mut req = request(h);
    req.length = 0x3000;
    assert_eq!(
        d.map(7, req),
        Err(Error::Memory(memory::Error::OutOfBounds))
    );
    assert!(w.borrow().calls.is_empty());
}

#[test]
fn aperture_bounds_and_overflow_denied() {
    let (mut d, w, h) = setup();
    for iova in [0xf000, 0x14000, u64::MAX - 4095] {
        let mut req = request(h);
        req.iova = iova;
        assert_eq!(d.map(7, req), Err(Error::OutsideAperture));
    }
    let mut req = request(h);
    req.iova = 0x13000;
    assert!(d.map(7, req).is_ok());
    assert_eq!(w.borrow().calls.len(), 1);
}

#[test]
fn active_mapping_blocks_release_allocation_and_second_map() {
    let (mut d, w, h) = setup();
    d.map(7, request(h)).unwrap();
    assert_eq!(d.release(7, h), Err(Error::Busy));
    assert_eq!(d.allocate(7, 4096, 4096), Err(Error::Busy));
    assert_eq!(d.map(7, request(h)), Err(Error::Busy));
    assert_eq!(d.unmap(8), Err(Error::WrongOwner));
    assert_eq!(d.recover(), Err(Error::Busy));
    assert_eq!(w.borrow().calls.len(), 1);
}

#[test]
fn failed_install_quarantines_until_recovery() {
    let (mut d, w, h) = setup();
    w.borrow_mut().fail_install = true;
    assert_eq!(d.map(7, request(h)), Err(Error::Backend(1)));
    assert_eq!(d.state(), State::Quarantined);
    assert_eq!(d.release(7, h), Err(Error::Quarantined));
    assert_eq!(d.allocate(7, 4096, 4096), Err(Error::Quarantined));
    assert_eq!(d.map(7, request(h)), Err(Error::Quarantined));
    assert_eq!(d.unmap(7), Err(Error::Quarantined));
    d.recover().unwrap();
    assert_eq!(d.state(), State::Idle);
    let calls = &w.borrow().calls;
    assert_eq!(calls[0].0, "install");
    assert_eq!(calls[1], ("recover", calls[0].1));
    d.release(7, h).unwrap();
}

#[test]
fn revoke_and_recovery_failures_keep_mapping_quarantined() {
    let (mut d, w, h) = setup();
    let mapping = d.map(7, request(h)).unwrap();
    w.borrow_mut().fail_revoke = true;
    assert_eq!(d.unmap(7), Err(Error::Backend(2)));
    assert_eq!(d.state(), State::Quarantined);
    w.borrow_mut().fail_recover = true;
    assert_eq!(d.recover(), Err(Error::Backend(3)));
    assert_eq!(d.release(7, h), Err(Error::Quarantined));
    w.borrow_mut().fail_recover = false;
    d.recover().unwrap();
    assert_eq!(d.state(), State::Idle);
    assert_eq!(
        w.borrow().calls,
        vec![
            ("install", mapping),
            ("revoke", mapping),
            ("recover", mapping),
            ("recover", mapping),
        ]
    );
    d.release(7, h).unwrap();
}

#[test]
fn idle_operations_do_not_call_backend() {
    let (mut d, w, _) = setup();
    assert_eq!(d.unmap(7), Err(Error::Idle));
    assert_eq!(d.recover(), Err(Error::Idle));
    assert!(w.borrow().calls.is_empty());
}
