use phigpu::bar::{validate, BarError, Space};

fn single(word: u32, size: Option<u64>) -> Result<phigpu::bar::Snapshot, BarError> {
    validate(
        0,
        [word, 0, 0, 0, 0, 0],
        [size, None, None, None, None, None],
    )
}

#[test]
fn empty_multifunction_header() {
    let snapshot = validate(0x80, [0; 6], [None; 6]).unwrap();
    for slot in 0..=6 {
        assert_eq!(snapshot.resource(slot), None);
    }
}

#[test]
fn rejects_non_endpoint_header() {
    assert_eq!(
        validate(1, [0; 6], [None; 6]),
        Err(BarError::UnsupportedHeader)
    );
}

#[test]
fn decodes_memory32_and_bounds_subranges() {
    let r = single(0x8000_0008, Some(0x1000))
        .unwrap()
        .resource(0)
        .unwrap();
    assert_eq!(r.space(), Space::Memory32 { prefetchable: true });
    assert_eq!((r.base(), r.size()), (0x8000_0000, 0x1000));
    assert_eq!(r.subrange(0xfff, 1), Some(0x8000_0fff));
    assert_eq!(r.subrange(0xfff, 2), None);
    assert_eq!(r.subrange(0, 0), None);
    assert_eq!(r.subrange(u64::MAX, 2), None);
}

#[test]
fn decodes_64_bit_pair_and_skips_upper_slot() {
    let snapshot = validate(
        0,
        [0x0000_000c, 2, 0x8000_0000, 0, 0, 0],
        [Some(0x1000), None, Some(0x1000), None, None, None],
    )
    .unwrap();
    let r = snapshot.resource(0).unwrap();
    assert_eq!(r.space(), Space::Memory64 { prefetchable: true });
    assert_eq!(r.base(), 0x2_0000_0000);
    assert_eq!(snapshot.resource(1), None);
    assert!(snapshot.resource(2).is_some());
}

#[test]
fn rejects_truncated_64_bit_pair() {
    assert_eq!(
        validate(0, [0, 0, 0, 0, 0, 4], [None; 6]),
        Err(BarError::MissingHighWord(5))
    );
}

#[test]
fn rejects_size_on_high_word() {
    assert_eq!(
        validate(
            0,
            [4, 1, 0, 0, 0, 0],
            [Some(4096), Some(4096), None, None, None, None],
        ),
        Err(BarError::SizeOnHighWord(1))
    );
}

#[test]
fn rejects_reserved_encodings() {
    for raw in [0x1002, 0x1006, 0x1003] {
        assert_eq!(single(raw, Some(16)), Err(BarError::ReservedEncoding(0)));
    }
}

#[test]
fn rejects_missing_size_and_unassigned_base() {
    assert_eq!(single(0x1000, None), Err(BarError::MissingSize(0)));
    assert_eq!(single(0, Some(4096)), Err(BarError::Unassigned(0)));
}

#[test]
fn rejects_invalid_size_and_alignment() {
    for size in [0, 8, 24] {
        assert_eq!(single(0x1000, Some(size)), Err(BarError::InvalidSize(0)));
    }
    assert_eq!(single(0x1010, Some(4096)), Err(BarError::Misaligned(0)));
}

#[test]
fn rejects_overlapping_memory_resources() {
    assert_eq!(
        validate(
            0,
            [0x8000_0000, 0x8000_0800, 0, 0, 0, 0],
            [Some(4096), Some(2048), None, None, None, None],
        ),
        Err(BarError::Overlap(0, 1))
    );
}

#[test]
fn adjacent_and_separate_address_spaces_are_allowed() {
    let snapshot = validate(
        0,
        [0x1000, 0x2000, 0x1001, 0, 0, 0],
        [Some(4096), Some(4096), Some(4), None, None, None],
    )
    .unwrap();
    assert_eq!(snapshot.resource(2).unwrap().space(), Space::Io);
}

#[test]
fn top_of_32_bit_space_is_valid() {
    let r = single(0xffff_f000, Some(4096))
        .unwrap()
        .resource(0)
        .unwrap();
    assert_eq!(r.subrange(4095, 1), Some(u64::from(u32::MAX)));
}

#[test]
fn top_of_64_bit_space_is_valid() {
    let snapshot = validate(
        0,
        [0xffff_f004, u32::MAX, 0, 0, 0, 0],
        [Some(4096), None, None, None, None, None],
    )
    .unwrap();
    assert_eq!(
        snapshot.resource(0).unwrap().subrange(4095, 1),
        Some(u64::MAX)
    );
}
