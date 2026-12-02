use phigpu::firmware::{admit, Digest, Error, Pin, Policy, Sha256, Target};
use phigpu::Vendor;

struct Mock {
    calls: usize,
    answer: Result<Digest, u8>,
}

impl Sha256 for Mock {
    type Error = u8;

    fn digest(&mut self, _bytes: &[u8]) -> Result<Digest, u8> {
        self.calls += 1;
        self.answer
    }
}

const TARGET: Target = Target {
    vendor: Vendor::Nvidia,
    device_id: 0x1234,
    revision: 1,
};
const PIN: Pin = Pin {
    target: TARGET,
    version: 3,
    length: 4,
    sha256: [7; 32],
};
const POLICY: Policy = Policy {
    minimum_version: 2,
    maximum_length: 16,
};
const IMAGE: &[u8] = b"test";

fn mock() -> Mock {
    Mock {
        calls: 0,
        answer: Ok(PIN.sha256),
    }
}

#[test]
fn admits_exact_pin_with_mock_digest() {
    let mut h = mock();
    let record = admit(&mut h, POLICY, PIN, TARGET, 3, IMAGE).unwrap();
    assert_eq!(record.bytes(), IMAGE);
    assert_eq!(record.pin(), PIN);
    assert_eq!(h.calls, 1);
}

#[test]
fn rejects_unknown_vendor_before_hashing() {
    let mut h = mock();
    let target = Target {
        vendor: Vendor::Other(1),
        ..TARGET
    };
    let pin = Pin { target, ..PIN };
    let result = admit(&mut h, POLICY, pin, target, 3, IMAGE);
    assert_eq!(result, Err(Error::UnsupportedTarget));
    assert_eq!(h.calls, 0);
}

#[test]
fn rejects_wrong_device_or_revision() {
    let mut h = mock();
    let targets = [
        Target {
            vendor: Vendor::Amd,
            ..TARGET
        },
        Target {
            device_id: 1,
            ..TARGET
        },
        Target {
            revision: 2,
            ..TARGET
        },
    ];
    for target in targets {
        let result = admit(&mut h, POLICY, PIN, target, 3, IMAGE);
        assert_eq!(result, Err(Error::WrongTarget));
    }
    assert_eq!(h.calls, 0);
}

#[test]
fn rejects_rollback_even_if_pin_matches() {
    let mut h = mock();
    let pin = Pin { version: 1, ..PIN };
    let result = admit(&mut h, POLICY, pin, TARGET, 1, IMAGE);
    assert_eq!(result, Err(Error::Rollback));
    let result = admit(&mut h, POLICY, PIN, TARGET, 1, IMAGE);
    assert_eq!(result, Err(Error::Rollback));
    assert_eq!(h.calls, 0);
}

#[test]
fn rejects_unpinned_newer_version() {
    let mut h = mock();
    let result = admit(&mut h, POLICY, PIN, TARGET, 4, IMAGE);
    assert_eq!(result, Err(Error::WrongVersion));
    assert_eq!(h.calls, 0);
}

#[test]
fn rejects_empty_and_wrong_length_images() {
    let mut h = mock();
    for image in [b"".as_slice(), b"tes".as_slice(), b"tests".as_slice()] {
        let result = admit(&mut h, POLICY, PIN, TARGET, 3, image);
        assert_eq!(result, Err(Error::WrongLength));
    }
    assert_eq!(h.calls, 0);
}

#[test]
fn rejects_invalid_policy_and_pin() {
    let mut h = mock();
    let policy = Policy {
        minimum_version: 0,
        ..POLICY
    };
    let result = admit(&mut h, policy, PIN, TARGET, 3, IMAGE);
    assert_eq!(result, Err(Error::InvalidPolicy));
    let policy = Policy {
        maximum_length: 0,
        ..POLICY
    };
    let result = admit(&mut h, policy, PIN, TARGET, 3, IMAGE);
    assert_eq!(result, Err(Error::InvalidPolicy));
    for length in [0, 17] {
        let pin = Pin { length, ..PIN };
        let result = admit(&mut h, POLICY, pin, TARGET, 3, IMAGE);
        assert_eq!(result, Err(Error::InvalidPin));
    }
    let pin = Pin { version: 0, ..PIN };
    let result = admit(&mut h, POLICY, pin, TARGET, 0, IMAGE);
    assert_eq!(result, Err(Error::InvalidPin));
    assert_eq!(h.calls, 0);
}

#[test]
fn rejects_digest_mismatch() {
    let mut h = mock();
    h.answer = Ok([8; 32]);
    let result = admit(&mut h, POLICY, PIN, TARGET, 3, IMAGE);
    assert_eq!(result, Err(Error::DigestMismatch));
    assert_eq!(h.calls, 1);
}

#[test]
fn digest_backend_failure_is_not_admission() {
    let mut h = mock();
    h.answer = Err(9);
    let result = admit(&mut h, POLICY, PIN, TARGET, 3, IMAGE);
    assert_eq!(result, Err(Error::DigestFailure(9)));
    assert_eq!(h.calls, 1);
}
