//! Bounded software framebuffer reference. No scanout or GPU access.

pub const MAX_BYTES: usize = 16 * 1024 * 1024;
pub const BYTES_PER_PIXEL: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Rgba8,
    Bgra8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Format {
    fn encode(self, color: Color) -> [u8; 4] {
        match self {
            Self::Rgba8 => [color.r, color.g, color.b, color.a],
            Self::Bgra8 => [color.b, color.g, color.r, color.a],
        }
    }

    fn decode(self, pixel: &[u8]) -> Color {
        match self {
            Self::Rgba8 => Color {
                r: pixel[0],
                g: pixel[1],
                b: pixel[2],
                a: pixel[3],
            },
            Self::Bgra8 => Color {
                r: pixel[2],
                g: pixel[1],
                b: pixel[0],
                a: pixel[3],
            },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout {
    pub width: usize,
    pub height: usize,
    pub stride: usize,
    pub format: Format,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Point {
    pub x: usize,
    pub y: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub x: usize,
    pub y: usize,
    pub width: usize,
    pub height: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    InvalidLayout,
    BufferLength,
    WorkLimit,
    OutOfBounds,
}

/// Caller-owned CPU bytes. Construction validates the entire layout.
pub struct Surface<'a> {
    layout: Layout,
    bytes: &'a mut [u8],
}

impl<'a> Surface<'a> {
    pub fn new(layout: Layout, bytes: &'a mut [u8]) -> Result<Self, Error> {
        if layout.width == 0 || layout.height == 0 {
            return Err(Error::InvalidLayout);
        }
        let row = layout
            .width
            .checked_mul(BYTES_PER_PIXEL)
            .ok_or(Error::WorkLimit)?;
        if layout.stride < row || layout.stride % BYTES_PER_PIXEL != 0 {
            return Err(Error::InvalidLayout);
        }
        let total = layout
            .stride
            .checked_mul(layout.height)
            .ok_or(Error::WorkLimit)?;
        if total > MAX_BYTES {
            return Err(Error::WorkLimit);
        }
        if total != bytes.len() {
            return Err(Error::BufferLength);
        }
        Ok(Self { layout, bytes })
    }

    pub fn layout(&self) -> Layout {
        self.layout
    }

    pub fn bytes(&self) -> &[u8] {
        self.bytes
    }

    fn validate(&self, rect: Rect) -> Result<(), Error> {
        let right = rect.x.checked_add(rect.width).ok_or(Error::OutOfBounds)?;
        let bottom = rect.y.checked_add(rect.height).ok_or(Error::OutOfBounds)?;
        if rect.width == 0
            || rect.height == 0
            || right > self.layout.width
            || bottom > self.layout.height
        {
            return Err(Error::OutOfBounds);
        }
        Ok(())
    }

    fn index(&self, x: usize, y: usize) -> usize {
        y * self.layout.stride + x * BYTES_PER_PIXEL
    }

    fn read_valid(&self, x: usize, y: usize) -> Color {
        let i = self.index(x, y);
        self.layout
            .format
            .decode(&self.bytes[i..i + BYTES_PER_PIXEL])
    }

    fn write_valid(&mut self, x: usize, y: usize, color: Color) {
        let i = self.index(x, y);
        let encoded = self.layout.format.encode(color);
        self.bytes[i..i + BYTES_PER_PIXEL].copy_from_slice(&encoded);
    }

    pub fn pixel(&self, point: Point) -> Result<Color, Error> {
        self.validate(Rect {
            x: point.x,
            y: point.y,
            width: 1,
            height: 1,
        })?;
        Ok(self.read_valid(point.x, point.y))
    }

    /// Exact overwrite, not alpha blending. Never writes row padding.
    pub fn fill(&mut self, rect: Rect, color: Color) -> Result<(), Error> {
        self.validate(rect)?;
        for y in rect.y..rect.y + rect.height {
            for x in rect.x..rect.x + rect.width {
                self.write_valid(x, y, color);
            }
        }
        Ok(())
    }

    pub fn clear(&mut self, color: Color) -> Result<(), Error> {
        self.fill(
            Rect {
                x: 0,
                y: 0,
                width: self.layout.width,
                height: self.layout.height,
            },
            color,
        )
    }

    /// Copy between disjoint CPU surfaces, converting channel order if needed.
    /// Both rectangles are validated before any destination write.
    pub fn copy_from(
        &mut self,
        source: &Surface<'_>,
        rect: Rect,
        destination: Point,
    ) -> Result<(), Error> {
        source.validate(rect)?;
        self.validate(Rect {
            x: destination.x,
            y: destination.y,
            width: rect.width,
            height: rect.height,
        })?;
        for y in 0..rect.height {
            for x in 0..rect.width {
                let color = source.read_valid(rect.x + x, rect.y + y);
                self.write_valid(destination.x + x, destination.y + y, color);
            }
        }
        Ok(())
    }
}
