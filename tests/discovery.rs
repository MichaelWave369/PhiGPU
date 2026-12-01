use phigpu::{probe, Bdf, ConfigRead, ProbeError, Vendor};

struct Mock {
    id: Result<u32, u8>,
    class: Result<u32, u8>,
    reads: Vec<(Bdf, u16)>,
}

impl ConfigRead for Mock {
    type Error = u8;

    fn read32(&mut self, address: Bdf, offset: u16) -> Result<u32, u8> {
        self.reads.push((address, offset));
        match offset {
            0 => self.id,
            8 => self.class,
            _ => panic!("unexpected offset"),
        }
    }
}

fn address() -> Bdf {
    Bdf::new(0, 1, 0, 0).unwrap()
}

fn mock(vendor: u16, class: u32) -> Mock {
    Mock {
        id: Ok(0x1234_0000 | u32::from(vendor)),
        class: Ok(class),
        reads: Vec::new(),
    }
}

#[test]
fn known_vendor_candidates() {
    for (id, expected) in [
        (0x10de, Vendor::Nvidia),
        (0x1002, Vendor::Amd),
        (0x8086, Vendor::Intel),
    ] {
        let mut m = mock(id, 0x0300_0001);
        let c = probe(&mut m, address()).unwrap().unwrap();
        assert_eq!(c.vendor, expected);
        assert_eq!(c.device_id, 0x1234);
        assert_eq!(m.reads, vec![(address(), 0), (address(), 8)]);
    }
}

#[test]
fn unknown_display_vendor_retained_as_candidate() {
    let mut m = mock(0x1234, 0x0302_0107);
    let c = probe(&mut m, address()).unwrap().unwrap();
    assert_eq!(c.vendor, Vendor::Other(0x1234));
    assert_eq!((c.subclass, c.programming_interface, c.revision), (2, 1, 7));
    assert_eq!(c.address, address());
}

#[test]
fn audio_function_is_not_gpu_candidate() {
    let mut m = mock(0x10de, 0x0403_0000);
    assert_eq!(probe(&mut m, address()), Ok(None));
}

#[test]
fn absent_device_stops_after_first_read() {
    let mut m = mock(0xffff, 0xffff_ffff);
    assert_eq!(probe(&mut m, address()), Ok(None));
    assert_eq!(m.reads, vec![(address(), 0)]);
}

#[test]
fn malformed_identity_rejected() {
    let mut m = mock(0, 0x0300_0000);
    assert_eq!(probe(&mut m, address()), Err(ProbeError::InvalidIdentity));
    m.id = Ok(0xffff_10de);
    assert_eq!(probe(&mut m, address()), Err(ProbeError::InvalidIdentity));
    assert_eq!(m.reads, vec![(address(), 0), (address(), 0)]);
}

#[test]
fn first_read_error_propagated_without_retry() {
    let mut m = mock(0x10de, 0x0300_0000);
    m.id = Err(3);
    assert_eq!(probe(&mut m, address()), Err(ProbeError::Transport(3)));
    assert_eq!(m.reads.len(), 1);
}

#[test]
fn second_read_error_propagated() {
    let mut m = mock(0x10de, 0x0300_0000);
    m.class = Err(7);
    assert_eq!(probe(&mut m, address()), Err(ProbeError::Transport(7)));
    assert_eq!(m.reads.len(), 2);
}

#[test]
fn unavailable_class_rejected() {
    let mut m = mock(0x10de, u32::MAX);
    assert_eq!(probe(&mut m, address()), Err(ProbeError::InvalidClass));
}

#[test]
fn bdf_bounds_and_segment_preserved() {
    assert!(Bdf::new(0, 0, 32, 0).is_none());
    assert!(Bdf::new(0, 0, 0, 8).is_none());
    assert_eq!(
        Bdf::new(65535, 255, 31, 7).unwrap().parts(),
        (65535, 255, 31, 7)
    );
}
