//! Hardware bit-shift `RGB565` packing and bounded `C8` indexed palette table.

use core::fmt;

/// Maximum number of entries in a `C8` indexed hardware palette.
pub const MAX_PALETTE_ENTRIES: usize = 256;

/// Reserved palette index for the canvas background color.
pub const BG_CANVAS_SLOT: u8 = 0;

/// Error returned when a `C8` palette cannot accept another entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaletteError {
    /// Palette already holds `256` entries.
    Full,
}

impl fmt::Display for PaletteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Full => f.write_str("C8 palette is full at 256 entries"),
        }
    }
}

impl core::error::Error for PaletteError {}

/// Packs 8-bit `(r, g, b)` channels into `RGB565` with hardware bit shifts.
#[must_use]
pub const fn pack_rgb565(r: u8, g: u8, b: u8) -> u16 {
    let r5 = (r as u16) >> 3;
    let g6 = (g as u16) >> 2;
    let b5 = (b as u16) >> 3;
    (r5 << 11) | (g6 << 5) | b5
}

/// Unpacks an `RGB565` pixel into 8-bit `(r, g, b)` channels via bit replication.
#[must_use]
pub const fn unpack_rgb565(pixel: u16) -> (u8, u8, u8) {
    let r5 = ((pixel >> 11) & 0x1F) as u8;
    let g6 = ((pixel >> 5) & 0x3F) as u8;
    let b5 = (pixel & 0x1F) as u8;
    let r = (r5 << 3) | (r5 >> 2);
    let g = (g6 << 2) | (g6 >> 4);
    let b = (b5 << 3) | (b5 >> 2);
    (r, g, b)
}

/// Bounded `C8` palette (`<= 256` `0xAARRGGBB` entries) with slot `0` reserved for `bg_canvas`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct C8Palette {
    entries: [u32; MAX_PALETTE_ENTRIES],
    len: usize,
}

impl C8Palette {
    /// Creates a palette with slot `0` reserved for `bg_canvas_argb`.
    #[must_use]
    pub const fn new(bg_canvas_argb: u32) -> Self {
        let mut entries = [0u32; MAX_PALETTE_ENTRIES];
        entries[BG_CANVAS_SLOT as usize] = bg_canvas_argb;
        Self { entries, len: 1 }
    }

    /// Returns the number of populated palette slots (`1..=256`).
    #[must_use]
    pub const fn len(&self) -> usize {
        self.len
    }

    /// Reports whether the palette has zero entries (always `false`).
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Returns the active slice of `0xAARRGGBB` palette entries.
    #[must_use]
    pub fn entries(&self) -> &[u32] {
        &self.entries[..self.len]
    }

    /// Reads the `0xAARRGGBB` color stored at `index` if populated.
    #[must_use]
    pub fn get(&self, index: u8) -> Option<u32> {
        let idx = usize::from(index);
        if idx < self.len {
            Some(self.entries[idx])
        } else {
            None
        }
    }

    /// Appends a new `0xAARRGGBB` color, failing closed past `256` entries.
    pub fn push(&mut self, argb: u32) -> Result<u8, PaletteError> {
        if self.len >= MAX_PALETTE_ENTRIES {
            return Err(PaletteError::Full);
        }
        let idx = self.len;
        let slot = u8::try_from(idx).map_err(|_| PaletteError::Full)?;
        self.entries[idx] = argb;
        self.len += 1;
        Ok(slot)
    }

    /// Finds the lowest populated slot matching `argb` exactly.
    #[must_use]
    pub fn find_exact(&self, argb: u32) -> Option<u8> {
        for (idx, &entry) in self.entries[..self.len].iter().enumerate() {
            if entry == argb {
                return u8::try_from(idx).ok();
            }
        }
        None
    }

    /// Returns the existing exact slot for `argb`, or inserts it if space remains.
    pub fn find_or_insert(&mut self, argb: u32) -> Result<u8, PaletteError> {
        if let Some(existing) = self.find_exact(argb) {
            return Ok(existing);
        }
        self.push(argb)
    }

    /// Returns the lowest populated slot nearest to `argb` in RGB squared distance.
    #[must_use]
    pub fn find_nearest(&self, argb: u32) -> u8 {
        let (tr, tg, tb) = rgb_channels(argb);
        let mut best_idx = BG_CANVAS_SLOT;
        let mut best_dist = u32::MAX;
        for (idx, &entry) in self.entries[..self.len].iter().enumerate() {
            let (er, eg, eb) = rgb_channels(entry);
            let dr = i32::from(tr) - i32::from(er);
            let dg = i32::from(tg) - i32::from(eg);
            let db = i32::from(tb) - i32::from(eb);
            let dist = (dr * dr + dg * dg + db * db) as u32;
            if dist < best_dist {
                best_dist = dist;
                if let Ok(slot) = u8::try_from(idx) {
                    best_idx = slot;
                }
            }
        }
        best_idx
    }
}

const fn rgb_channels(argb: u32) -> (u8, u8, u8) {
    (
        ((argb >> 16) & 0xFF) as u8,
        ((argb >> 8) & 0xFF) as u8,
        (argb & 0xFF) as u8,
    )
}
