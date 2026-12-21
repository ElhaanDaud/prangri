//! `1080p`-capped pure-Rust double-buffered software blitter governed by [`FrameSwapState`].

use core::fmt;

use crate::abi::{
    DamageRect, FrameSwapState, PlaneCaps, SWAP_SLOT_NONE, SbcFormat, SwapchainSpec,
    sbc_blitter_within_1080p_cap, sbc_compute_swapchain, sbc_swap_acquire_back,
    sbc_swap_can_write_slot, sbc_swap_init, sbc_swap_present, sbc_swap_release,
};

/// Fixed monochrome glyph width in pixels.
pub const GLYPH_WIDTH: usize = 8;

/// Fixed monochrome glyph height in pixels.
pub const GLYPH_HEIGHT: usize = 16;

/// Typed pixel value matching the active framebuffer format.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PixelColor {
    /// `8-bit` palette index for `C8` surfaces.
    Indexed(u8),
    /// Little-endian `16-bit` pixel for `RGB565` surfaces.
    Rgb565(u16),
}

/// Errors returned by [`SbcFramebuffer`] operations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlitError {
    /// Dimensions exceed the `G13` `1920 x 1080` cap or are zero.
    Exceeds1080pCap { width: u32, height: u32 },
    /// Target slot is busy or currently scanned out as front.
    SlotBusyOrFront { slot: u8 },
    /// Slot index is outside `0..=1`.
    InvalidSlot { slot: u8 },
    /// Both swapchain slots are busy.
    NoBackSlotAvailable,
    /// Coordinates or span exceed framebuffer bounds.
    OutOfBounds,
    /// Pixel color variant does not match the framebuffer format.
    FormatMismatch,
    /// Swapchain byte size exceeds platform `usize`.
    SizeOverflow,
}

impl fmt::Display for BlitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Exceeds1080pCap { width, height } => {
                write!(f, "dimensions {width}x{height} exceed the 1080p cap")
            }
            Self::SlotBusyOrFront { slot } => {
                write!(f, "swapchain slot {slot} is busy or front")
            }
            Self::InvalidSlot { slot } => write!(f, "invalid swapchain slot {slot}"),
            Self::NoBackSlotAvailable => f.write_str("no free back swapchain slot"),
            Self::OutOfBounds => f.write_str("blit operation is out of bounds"),
            Self::FormatMismatch => f.write_str("pixel color does not match framebuffer format"),
            Self::SizeOverflow => f.write_str("framebuffer size exceeds addressable memory"),
        }
    }
}

impl core::error::Error for BlitError {}

/// Double-buffered `C8` or `RGB565` software framebuffer capped at `1920 x 1080`.
#[derive(Clone, Debug)]
pub struct SbcFramebuffer {
    spec: SwapchainSpec,
    format: SbcFormat,
    bpp: usize,
    slots: [Vec<u8>; 2],
    swap: FrameSwapState,
}

impl SbcFramebuffer {
    /// Allocates a zero-initialized double-buffered framebuffer within the `1080p` cap.
    pub fn new(width: u32, height: u32, caps: PlaneCaps) -> Result<Self, BlitError> {
        if !sbc_blitter_within_1080p_cap(width, height) {
            return Err(BlitError::Exceeds1080pCap { width, height });
        }
        let spec = sbc_compute_swapchain(width, height, caps);
        let (format, bpp) = if spec.format == SbcFormat::C8 as u32 {
            (SbcFormat::C8, 1usize)
        } else {
            (SbcFormat::Rgb565, 2usize)
        };
        let buf_len = usize::try_from(spec.buffer_bytes).map_err(|_| BlitError::SizeOverflow)?;
        Ok(Self {
            spec,
            format,
            bpp,
            slots: [vec![0u8; buf_len], vec![0u8; buf_len]],
            swap: sbc_swap_init(),
        })
    }

    /// Returns the immutable swapchain geometry.
    #[must_use]
    pub const fn spec(&self) -> SwapchainSpec {
        self.spec
    }

    /// Returns the active pixel format.
    #[must_use]
    pub const fn format(&self) -> SbcFormat {
        self.format
    }

    /// Returns the current swapchain ownership state.
    #[must_use]
    pub const fn swap_state(&self) -> FrameSwapState {
        self.swap
    }

    /// Borrows the currently scanned-out front buffer bytes.
    #[must_use]
    pub fn front_bytes(&self) -> &[u8] {
        let idx = usize::from(self.swap.front_slot & 1);
        &self.slots[idx]
    }

    /// Borrows the backing bytes of `slot` (`0` or `1`).
    pub fn slot_bytes(&self, slot: u8) -> Result<&[u8], BlitError> {
        if slot > 1 {
            return Err(BlitError::InvalidSlot { slot });
        }
        Ok(&self.slots[usize::from(slot)])
    }

    /// Returns a writable back slot index, or [`BlitError::NoBackSlotAvailable`].
    pub fn acquire_back(&self) -> Result<u8, BlitError> {
        let slot = sbc_swap_acquire_back(self.swap);
        if slot == SWAP_SLOT_NONE {
            Err(BlitError::NoBackSlotAvailable)
        } else {
            Ok(slot)
        }
    }

    /// Presents `slot` as the new front buffer, failing closed when busy or invalid.
    pub fn present_back(&mut self, slot: u8) -> Result<FrameSwapState, BlitError> {
        if slot > 1 {
            self.swap = sbc_swap_present(self.swap, slot);
            return Err(BlitError::InvalidSlot { slot });
        }
        if slot == self.swap.front_slot || !sbc_swap_can_write_slot(self.swap, slot) {
            self.swap = sbc_swap_present(self.swap, slot);
            return Err(BlitError::SlotBusyOrFront { slot });
        }
        self.swap = sbc_swap_present(self.swap, slot);
        Ok(self.swap)
    }

    /// Releases a non-front scanout slot so CPU writes can reuse it.
    pub fn release_slot(&mut self, slot: u8) -> Result<FrameSwapState, BlitError> {
        if slot > 1 {
            return Err(BlitError::InvalidSlot { slot });
        }
        if slot == self.swap.front_slot {
            self.swap.busy_write_rejects = self.swap.busy_write_rejects.saturating_add(1);
            return Err(BlitError::SlotBusyOrFront { slot });
        }
        self.swap = sbc_swap_release(self.swap, slot);
        Ok(self.swap)
    }

    /// Fills a solid axis-aligned rectangle inside a writable back slot.
    pub fn fill_rect(
        &mut self,
        slot: u8,
        x: u32,
        y: u32,
        width: u32,
        height: u32,
        color: PixelColor,
    ) -> Result<DamageRect, BlitError> {
        let slot_idx = self.check_writable_slot(slot)?;
        let encoded = self.encode_pixel(color)?;
        let x_end = x.checked_add(width).ok_or(BlitError::OutOfBounds)?;
        let y_end = y.checked_add(height).ok_or(BlitError::OutOfBounds)?;
        if x_end > self.spec.width || y_end > self.spec.height {
            return Err(BlitError::OutOfBounds);
        }
        if width == 0 || height == 0 {
            return Ok(DamageRect::empty());
        }

        let stride =
            usize::try_from(self.spec.stride_bytes).map_err(|_| BlitError::SizeOverflow)?;
        let bpp = self.bpp;
        let x_start_byte = usize::try_from(x)
            .map_err(|_| BlitError::OutOfBounds)?
            .checked_mul(bpp)
            .ok_or(BlitError::SizeOverflow)?;
        let w_bytes = usize::try_from(width)
            .map_err(|_| BlitError::OutOfBounds)?
            .checked_mul(bpp)
            .ok_or(BlitError::SizeOverflow)?;
        let buf = &mut self.slots[slot_idx];

        for row in y..y_end {
            let row_off = usize::try_from(row)
                .map_err(|_| BlitError::OutOfBounds)?
                .checked_mul(stride)
                .ok_or(BlitError::SizeOverflow)?;
            let start = row_off
                .checked_add(x_start_byte)
                .ok_or(BlitError::SizeOverflow)?;
            let end = start.checked_add(w_bytes).ok_or(BlitError::SizeOverflow)?;
            let dst = buf.get_mut(start..end).ok_or(BlitError::OutOfBounds)?;
            write_encoded_span(dst, encoded, bpp);
        }

        Ok(DamageRect {
            x,
            y,
            width,
            height,
        })
    }

    /// Blits an `8 x 16` monochrome MSB-first glyph bitmap into a writable back slot.
    pub fn blit_glyph_8x16(
        &mut self,
        slot: u8,
        dst_x: u32,
        dst_y: u32,
        bitmap: &[u8; GLYPH_HEIGHT],
        fg: PixelColor,
        bg: Option<PixelColor>,
    ) -> Result<DamageRect, BlitError> {
        let slot_idx = self.check_writable_slot(slot)?;
        let fg_bytes = self.encode_pixel(fg)?;
        let bg_bytes = match bg {
            Some(color) => Some(self.encode_pixel(color)?),
            None => None,
        };
        let gw = u32::try_from(GLYPH_WIDTH).map_err(|_| BlitError::SizeOverflow)?;
        let gh = u32::try_from(GLYPH_HEIGHT).map_err(|_| BlitError::SizeOverflow)?;
        let x_end = dst_x.checked_add(gw).ok_or(BlitError::OutOfBounds)?;
        let y_end = dst_y.checked_add(gh).ok_or(BlitError::OutOfBounds)?;
        if x_end > self.spec.width || y_end > self.spec.height {
            return Err(BlitError::OutOfBounds);
        }

        let stride =
            usize::try_from(self.spec.stride_bytes).map_err(|_| BlitError::SizeOverflow)?;
        let bpp = self.bpp;
        let x_off = usize::try_from(dst_x)
            .map_err(|_| BlitError::OutOfBounds)?
            .checked_mul(bpp)
            .ok_or(BlitError::SizeOverflow)?;
        let base_y = usize::try_from(dst_y).map_err(|_| BlitError::OutOfBounds)?;
        let buf = &mut self.slots[slot_idx];

        for (row_idx, &row_bits) in bitmap.iter().enumerate() {
            let row_off = (base_y + row_idx)
                .checked_mul(stride)
                .ok_or(BlitError::SizeOverflow)?
                .checked_add(x_off)
                .ok_or(BlitError::SizeOverflow)?;
            for col in 0..GLYPH_WIDTH {
                let on = ((row_bits >> (7 - col)) & 1) != 0;
                let maybe_bytes = if on { Some(fg_bytes) } else { bg_bytes };
                if let Some(pixel) = maybe_bytes {
                    let px_off = row_off + col * bpp;
                    let dst = buf
                        .get_mut(px_off..px_off + bpp)
                        .ok_or(BlitError::OutOfBounds)?;
                    dst.copy_from_slice(&pixel[..bpp]);
                }
            }
        }

        Ok(DamageRect {
            x: dst_x,
            y: dst_y,
            width: gw,
            height: gh,
        })
    }

    /// Copies a contiguous band of rows inside a writable back slot (overlap-safe).
    pub fn scroll_copy_rows(
        &mut self,
        slot: u8,
        src_y: u32,
        dst_y: u32,
        row_count: u32,
    ) -> Result<DamageRect, BlitError> {
        let slot_idx = self.check_writable_slot(slot)?;
        let src_end = src_y.checked_add(row_count).ok_or(BlitError::OutOfBounds)?;
        let dst_end = dst_y.checked_add(row_count).ok_or(BlitError::OutOfBounds)?;
        if src_end > self.spec.height || dst_end > self.spec.height {
            return Err(BlitError::OutOfBounds);
        }
        if row_count == 0 || src_y == dst_y {
            return Ok(DamageRect::empty());
        }

        let stride =
            usize::try_from(self.spec.stride_bytes).map_err(|_| BlitError::SizeOverflow)?;
        let src_start_byte = usize::try_from(src_y)
            .map_err(|_| BlitError::OutOfBounds)?
            .checked_mul(stride)
            .ok_or(BlitError::SizeOverflow)?;
        let len_bytes = usize::try_from(row_count)
            .map_err(|_| BlitError::OutOfBounds)?
            .checked_mul(stride)
            .ok_or(BlitError::SizeOverflow)?;
        let src_end_byte = src_start_byte
            .checked_add(len_bytes)
            .ok_or(BlitError::SizeOverflow)?;
        let dst_start_byte = usize::try_from(dst_y)
            .map_err(|_| BlitError::OutOfBounds)?
            .checked_mul(stride)
            .ok_or(BlitError::SizeOverflow)?;
        let dst_end_byte = dst_start_byte
            .checked_add(len_bytes)
            .ok_or(BlitError::SizeOverflow)?;

        let buf = &mut self.slots[slot_idx];
        if src_end_byte > buf.len() || dst_end_byte > buf.len() {
            return Err(BlitError::OutOfBounds);
        }
        buf.copy_within(src_start_byte..src_end_byte, dst_start_byte);

        Ok(DamageRect {
            x: 0,
            y: dst_y,
            width: self.spec.width,
            height: row_count,
        })
    }

    fn check_writable_slot(&mut self, slot: u8) -> Result<usize, BlitError> {
        if slot > 1 {
            self.swap.busy_write_rejects = self.swap.busy_write_rejects.saturating_add(1);
            return Err(BlitError::InvalidSlot { slot });
        }
        if slot == self.swap.front_slot || !sbc_swap_can_write_slot(self.swap, slot) {
            self.swap.busy_write_rejects = self.swap.busy_write_rejects.saturating_add(1);
            return Err(BlitError::SlotBusyOrFront { slot });
        }
        Ok(usize::from(slot))
    }

    fn encode_pixel(&self, color: PixelColor) -> Result<[u8; 2], BlitError> {
        match (self.format, color) {
            (SbcFormat::C8, PixelColor::Indexed(idx)) => Ok([idx, 0]),
            (SbcFormat::Rgb565, PixelColor::Rgb565(rgb)) => Ok(rgb.to_le_bytes()),
            _ => Err(BlitError::FormatMismatch),
        }
    }
}

fn write_encoded_span(dst: &mut [u8], encoded: [u8; 2], bpp: usize) {
    if bpp == 1 {
        dst.fill(encoded[0]);
    } else {
        for chunk in dst.as_chunks_mut::<2>().0 {
            *chunk = encoded;
        }
    }
}
