//! Integrated pure-Rust Prangri workbench shell and 16-gate verification suite.

#![forbid(unsafe_code)]

pub mod gates;
pub mod workbench;

pub use gates::{GateResult, GateSuiteReport, run_all_gates};
pub use workbench::{PrangriWorkbench, WorkbenchError, WorkbenchFrameReport};
