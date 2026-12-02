use phigpu::graphics::{Color, Error, Format, Layout, Point, Rect, Surface, MAX_BYTES};

const RED: Color = Color {
    r: 255,
    g: 0,
    b: 0,
    a: 128,
};
const BLUE: Color = Color {
    r: 0,
    g: 0,
    b: 255,
    a: 255,
};

fn layout(format: Format) -> Layout {
    Layout {
        width: 2,
        height: 2,
        stride: 12,
        format,
    }
}

fn rect(x: usize, y: usize, width: usize, height: usize) -> Rect {
    Rect {
        x,
        y,
        width,
        height,
    }
}

#[test]
fn rejects_zero_dimensions_and_invalid_stride() {
    let mut bytes = [0; 24];
    let base = layout(Format::Rgba8);
    for invalid in [
        Layout { width: 0, ..base },
        Layout { height: 0, ..base },
        Layout { stride: 4, ..base },
        Layout { stride: 9, ..base },
    ] {
        assert!(matches!(
            Surface::new(invalid, &mut bytes),
            Err(Error::InvalidLayout)
        ));
    }
}

#[test]
fn exact_buffer_length_required() {
    let mut short = [0; 23];
    let mut long = [0; 25];
    let l = layout(Format::Rgba8);
    assert!(matches!(
        Surface::new(l, &mut short),
        Err(Error::BufferLength)
    ));
    assert!(matches!(
        Surface::new(l, &mut long),
        Err(Error::BufferLength)
    ));
}

#[test]
fn layout_overflow_and_budget_rejected() {
    let mut bytes = [];
    let base = layout(Format::Rgba8);
    for invalid in [
        Layout {
            width: usize::MAX,
            ..base
        },
        Layout {
            height: usize::MAX,
            ..base
        },
        Layout {
            stride: MAX_BYTES + 4,
            ..base
        },
    ] {
        assert!(matches!(
            Surface::new(invalid, &mut bytes),
            Err(Error::WorkLimit)
        ));
    }
}

#[test]
fn rgba_clear_preserves_padding() {
    let mut bytes = [0x5a; 24];
    let l = layout(Format::Rgba8);
    let mut s = Surface::new(l, &mut bytes).unwrap();
    assert_eq!(s.layout(), l);
    s.clear(RED).unwrap();
    let expected = [255, 0, 0, 128, 255, 0, 0, 128, 90, 90, 90, 90];
    assert_eq!(&s.bytes()[..12], &expected);
    assert_eq!(&s.bytes()[12..], &expected);
}

#[test]
fn bgra_encoding_and_decoding() {
    let mut bytes = [0; 24];
    let mut s = Surface::new(layout(Format::Bgra8), &mut bytes).unwrap();
    s.fill(rect(1, 0, 1, 1), RED).unwrap();
    assert_eq!(&s.bytes()[4..8], &[0, 0, 255, 128]);
    assert_eq!(s.pixel(Point { x: 1, y: 0 }), Ok(RED));
    assert_eq!(&s.bytes()[..4], &[0; 4]);
}

#[test]
fn rectangle_preserves_other_pixels() {
    let mut bytes = [0; 24];
    let mut s = Surface::new(layout(Format::Rgba8), &mut bytes).unwrap();
    s.clear(BLUE).unwrap();
    s.fill(rect(1, 1, 1, 1), RED).unwrap();
    assert_eq!(s.pixel(Point { x: 1, y: 1 }), Ok(RED));
    for (x, y) in [(0, 0), (0, 1), (1, 0)] {
        assert_eq!(s.pixel(Point { x, y }), Ok(BLUE));
    }
}

#[test]
fn invalid_rectangles_leave_bytes_unchanged() {
    let mut bytes = [7; 24];
    let mut s = Surface::new(layout(Format::Rgba8), &mut bytes).unwrap();
    for invalid in [
        rect(0, 0, 0, 1),
        rect(0, 0, 1, 0),
        rect(1, 0, 2, 1),
        rect(0, 1, 1, 2),
        rect(usize::MAX, 0, 1, 1),
        rect(0, usize::MAX, 1, 1),
    ] {
        assert_eq!(s.fill(invalid, RED), Err(Error::OutOfBounds));
    }
    assert_eq!(s.bytes(), &[7; 24]);
    assert_eq!(s.pixel(Point { x: 2, y: 0 }), Err(Error::OutOfBounds));
}

#[test]
fn cross_format_copy_preserves_color_and_padding() {
    let mut a = [0; 24];
    let mut b = [9; 24];
    let mut src = Surface::new(layout(Format::Rgba8), &mut a).unwrap();
    let mut dst = Surface::new(layout(Format::Bgra8), &mut b).unwrap();
    src.clear(BLUE).unwrap();
    src.fill(rect(0, 1, 1, 1), RED).unwrap();
    dst.copy_from(&src, rect(0, 1, 2, 1), Point { x: 0, y: 0 })
        .unwrap();
    assert_eq!(dst.pixel(Point { x: 0, y: 0 }), Ok(RED));
    assert_eq!(dst.pixel(Point { x: 1, y: 0 }), Ok(BLUE));
    assert_eq!(&dst.bytes()[..8], &[0, 0, 255, 128, 255, 0, 0, 255]);
    assert_eq!(&dst.bytes()[8..], &[9; 16]);
}

#[test]
fn invalid_copy_is_atomic() {
    let mut a = [0; 24];
    let mut b = [9; 24];
    let src = Surface::new(layout(Format::Rgba8), &mut a).unwrap();
    let mut dst = Surface::new(layout(Format::Rgba8), &mut b).unwrap();
    for (region, point) in [
        (rect(1, 1, 2, 1), Point { x: 0, y: 0 }),
        (rect(0, 0, 2, 2), Point { x: 1, y: 0 }),
        (
            rect(0, 0, 1, 1),
            Point {
                x: usize::MAX,
                y: 0,
            },
        ),
    ] {
        assert_eq!(dst.copy_from(&src, region, point), Err(Error::OutOfBounds));
    }
    assert_eq!(dst.bytes(), &[9; 24]);
    assert_eq!(src.bytes(), &[0; 24]);
}

fn render(bytes: &mut [u8]) {
    let mut s = Surface::new(layout(Format::Rgba8), bytes).unwrap();
    s.clear(BLUE).unwrap();
    s.fill(rect(0, 0, 1, 2), RED).unwrap();
}

#[test]
fn deterministic_render_replay() {
    let mut a = [0; 24];
    let mut b = [0; 24];
    render(&mut a);
    render(&mut b);
    assert_eq!(a, b);
    let row = [255, 0, 0, 128, 0, 0, 255, 255, 0, 0, 0, 0];
    assert_eq!(&a[..12], &row);
    assert_eq!(&a[12..], &row);
}

#[test]
fn maximum_size_surface_admitted() {
    let mut bytes = vec![0; MAX_BYTES];
    let l = Layout {
        width: 2048,
        height: 2048,
        stride: 8192,
        format: Format::Rgba8,
    };
    let mut s = Surface::new(l, &mut bytes).unwrap();
    s.fill(rect(2047, 2047, 1, 1), RED).unwrap();
    assert_eq!(&s.bytes()[MAX_BYTES - 4..], &[255, 0, 0, 128]);
}
