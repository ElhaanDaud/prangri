//! Headless `WebSurfaceHost` uniting `WebGpuFailoverMachine`, `Canvas2dBackend`, DOM, and security.

use core::fmt;

use pg_core::{
    Rect, RenderBackend, RenderError, RingTelemetrySink, SrxDisplayList, WebRenderBackend,
};
use pg_render::WebGpuFailoverMachine;

use crate::canvas2d::Canvas2dBackend;
use crate::dom::WebDomBridge;
use crate::security::{BrowserCapabilities, CameraGuard, WebErrorCode, validate_origin_isolation};
use crate::wgsl::{encode_instance_bytes, pack_glyph_instances};

const DEFAULT_ATLAS_COLS: u32 = 16;
const DEFAULT_ATLAS_ROWS: u32 = 16;

/// Session identity preserved across `GPUDevice.lost` recovery and `Canvas2D` failover.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WebSessionState {
    pub auth_token_hash: u64,
    pub manifest_id: u64,
    pub tv_mode: bool,
}

/// Frame output produced by [`WebSurfaceHost::submit_display_list`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WebFrameOutput {
    pub backend: WebRenderBackend,
    pub instance_bytes: Vec<u8>,
    pub canvas_ops_emitted: usize,
}

/// Error returned by [`WebSurfaceHost::init`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WebHostError {
    Security(WebErrorCode),
    Render(RenderError),
}

impl From<WebErrorCode> for WebHostError {
    fn from(err: WebErrorCode) -> Self {
        Self::Security(err)
    }
}

impl From<RenderError> for WebHostError {
    fn from(err: RenderError) -> Self {
        Self::Render(err)
    }
}

impl fmt::Display for WebHostError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Security(err) => err.fmt(f),
            Self::Render(err) => err.fmt(f),
        }
    }
}

impl core::error::Error for WebHostError {}

/// Integrated zero-`wgpu` web surface host.
#[derive(Clone, Debug)]
pub struct WebSurfaceHost {
    failover: WebGpuFailoverMachine,
    canvas: Canvas2dBackend,
    dom: WebDomBridge,
    camera: CameraGuard,
    telemetry: RingTelemetrySink,
    session: WebSessionState,
    atlas_cols: u32,
    atlas_rows: u32,
}

impl WebSurfaceHost {
    /// Initializes a web surface host after checking `COOP`/`COEP` and `WebCrypto` isolation.
    pub fn init(
        caps: &BrowserCapabilities,
        width: u32,
        height: u32,
        session: WebSessionState,
        now_ms: u64,
    ) -> Result<Self, WebHostError> {
        validate_origin_isolation(caps)?;
        let canvas = Canvas2dBackend::new(width, height)?;
        let mut failover = WebGpuFailoverMachine::new();
        let mut telemetry = RingTelemetrySink::default();
        if !caps.has_navigator_gpu {
            failover.on_no_navigator_gpu(now_ms, &mut telemetry);
        }
        Ok(Self {
            failover,
            canvas,
            dom: WebDomBridge::new(),
            camera: CameraGuard::new(),
            telemetry,
            session,
            atlas_cols: DEFAULT_ATLAS_COLS,
            atlas_rows: DEFAULT_ATLAS_ROWS,
        })
    }

    /// Injects a `GPUDevice.lost` event (`window.__srxInjectGpuLoss`) while preserving session state.
    pub fn inject_gpu_loss(&mut self, now_ms: u64, recovery_ms: u64) -> WebRenderBackend {
        self.failover
            .on_device_lost(now_ms, recovery_ms, &mut self.telemetry)
    }

    /// Submits a finalized display list to either the WGSL `GlyphGrid` packer or `Canvas2dBackend`.
    pub fn submit_display_list(
        &mut self,
        list: &SrxDisplayList,
        damage: &[Rect],
    ) -> Result<WebFrameOutput, RenderError> {
        list.finalize()?;
        match self.failover.backend() {
            WebRenderBackend::WebGpu => {
                let instances = pack_glyph_instances(list, self.atlas_cols, self.atlas_rows);
                Ok(WebFrameOutput {
                    backend: WebRenderBackend::WebGpu,
                    instance_bytes: encode_instance_bytes(&instances),
                    canvas_ops_emitted: 0,
                })
            }
            WebRenderBackend::Canvas2dFallback => {
                self.canvas.submit_frame(list, damage)?;
                Ok(WebFrameOutput {
                    backend: WebRenderBackend::Canvas2dFallback,
                    instance_bytes: Vec::new(),
                    canvas_ops_emitted: self.canvas.ops().len(),
                })
            }
        }
    }

    /// Borrows the preserved web session state.
    #[must_use]
    pub const fn session(&self) -> &WebSessionState {
        &self.session
    }

    /// Borrows the `WebGPU`-to-`Canvas2D` failover state machine.
    #[must_use]
    pub const fn failover(&self) -> &WebGpuFailoverMachine {
        &self.failover
    }

    /// Borrows the `Canvas2D` fallback command backend.
    #[must_use]
    pub const fn canvas(&self) -> &Canvas2dBackend {
        &self.canvas
    }

    /// Borrows the DOM IME/ARIA bridge.
    #[must_use]
    pub const fn dom(&self) -> &WebDomBridge {
        &self.dom
    }

    /// Mutably borrows the DOM IME/ARIA bridge.
    pub fn dom_mut(&mut self) -> &mut WebDomBridge {
        &mut self.dom
    }

    /// Borrows the QR camera teardown guard.
    #[must_use]
    pub const fn camera(&self) -> &CameraGuard {
        &self.camera
    }

    /// Mutably borrows the QR camera teardown guard.
    pub fn camera_mut(&mut self) -> &mut CameraGuard {
        &mut self.camera
    }

    /// Borrows the scrubbed telemetry sink.
    #[must_use]
    pub const fn telemetry(&self) -> &RingTelemetrySink {
        &self.telemetry
    }
}
