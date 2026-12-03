//! The AR view, switched off: it draws with the VR view's stereo, joint and view-target pieces,
//! which come with the `xr-vr` branch and are not on `scan-gaps` yet. Build with
//! `--features ar` once they are; until then the AR button says why it does nothing.

use solidcraft_ui_egui::SolveApp;

const OFF: &str = "AR is off in this build: it needs the VR view's pieces, which aren't on this version yet";

/// The fields the app sets on the AR view, kept so its test steps still parse.
#[derive(Default)]
pub struct State {
    pub on: bool,
    pub test_tap: Option<(f32, f32)>,
    pub test_pick: Option<(f32, f32)>,
    pub test_section: bool,
    pub test_measure: bool,
    pub test_explode: bool,
    pub test_joints: bool,
    pub test_check: bool,
    pub test_sweep: bool,
    pub test_record: Option<bool>,
    pub test_pull: Option<[f32; 4]>,
    pub test_pull_hold: bool,
    pub test_tool: Option<String>,
    pub sizes: bool,
    pub scales_open: bool,
    pub pencil_hover: Option<egui::Pos2>,
    pub double_taps: usize,
    pub squeeze: Option<egui::Pos2>,
    pub take_photo: bool,
}

impl State {
    /// Turning AR on is refused, with the reason.
    pub fn set_on(&mut self, _app: &mut SolveApp, on: bool) -> Result<(), String> {
        if on { Err(OFF.to_owned()) } else { Ok(()) }
    }

    /// Nothing to draw.
    pub fn show(&mut self, _ctx: &egui::Context, _frame: &eframe::Frame, _app: &mut SolveApp) {}
}

/// The Simulator's made-up room has nothing to move while AR is off.
#[cfg(any(target_abi = "sim", test))]
pub(crate) mod sim {
    pub(crate) fn move_camera(_by: [f64; 3]) {}
    pub(crate) fn turn_camera(_yaw: f64, _pitch: f64) {}
}
