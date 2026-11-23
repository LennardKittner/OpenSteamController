#[cfg(target_os = "linux")]
pub mod linux;
use std::time::Instant;

#[cfg(target_os = "linux")]
#[allow(unused_imports)]
pub use linux::VirtualController;

#[cfg(target_os = "windows")]
pub mod windows;
#[cfg(target_os = "windows")]
#[allow(unused_imports)]
pub use windows::VirtualController;

use crate::devices::{HapticEvent, RumbleEvent};

use clap::{builder::PossibleValue, ValueEnum};

#[derive(Debug, Clone, Copy, PartialEq)]
/// Backed independent controller inputs
pub enum ControllerInput {
    /// A (Steam, Xbox) / B (Nintendo) / Cross (Sony) / BTN_A/BTN_SOUTH (Linux)
    A(bool),
    /// B (Steam, Xbox) / A (Nintendo) / Circle (Sony) / BTN_B/BTN_EAST (Linux)
    B(bool),
    /// BTN_C (Linux)
    C(bool),
    /// X (Steam, Xbox) / Y (Nintendo) / Square (Sony) / BTN_Y/BTN_WEST (Linux) / BTN_X/BTN_NORTH (Linux-Xbox)
    X(bool),
    /// Y (Steam, Xbox) / X (Nintendo) / Triangle (Sony) / BTN_X/BTN_NORTH (Linux) / BTN_Y/BTN_WEST (Linux-Xbox)
    Y(bool),
    /// BTN_Z (Linux) / Capture (Switch-Linux)
    Z(bool),

    /// D-pad up / Hat 0 Y -1 (XInput)
    Up(bool),
    /// D-pad down / Hat 0 Y +1 (XInput)
    Down(bool),
    /// D-pad left / Hat 0 X -1 (XInput)
    Left(bool),
    /// D-pad right / Hat 0 X +1 (Xinput)
    Right(bool),

    /// Start / Menu (Steam, Xbox) / + (Switch) / Options (Sony)
    Start(bool),
    /// Select / View (Steam, Xbox) / - (Switch) / Share (Sony)
    Select(bool),
    /// Guide (XInput, KDE) / Steam (Steam) / Xbox (Xbox) / Home (Switch) / PS (Sony) / Mode (Linux)
    Mode(bool),
    /// Misc (KDE) / Quick Access Menu (Steam) / Share (Xbox)
    Menu(bool),

    LeftJoyStick(f32, f32),
    RightJoyStick(f32, f32),

    /// L2 (analog) / Abs Z (Linux)
    LeftTrigger(f32),
    /// R2 (analog) / Abs RZ (Linux)
    RightTrigger(f32),

    /// L1 (Steam, Sony) / LB (Xbox) / TL (Linux)
    LeftBumper(bool),
    /// L2 (Steam, Sony) / LT (Xbox) / TL2 (Linux)
    LeftTriggerClick(bool),
    /// L3 (Steam, Sony) / LS (Xbox) / ThumbL (Linux)
    LeftThumb(bool),
    /// L4 (Steam) / P3 (Xbox) / LB (Sony) / GripL (Linux) / TRIGGER_HAPPY3 (Linux-XBE) / TRIGGER_HAPPY3 (Linux-DSE)
    LeftGrip1(bool),
    /// L5 (Steam) / P4 (Xbox) / FN1 (Sony) / GripL2 (Linux) / TRIGGER_HAPPY4 (Linux-XBE) / TRIGGER_HAPPY1 (Linux-DSE)
    LeftGrip2(bool),

    /// R1 (Steam, Sony) / RB (Xbox) / TR (Linux)
    RightBumper(bool),
    /// R2 (Steam, Sony) / RT (Xbox) / TR2 (Linux)
    RightTriggerClick(bool),
    /// R3 (Steam, Sony) / RS (Xbox) / ThumbR (Linux)
    RightThumb(bool),
    /// R4 (Steam) / P1 (Xbox) / RB (Sony) / GripR (Linux) / TRIGGER_HAPPY1 (Linux-XBE) / TRIGGER_HAPPY4 (Linux-DSE)
    RightGrip1(bool),
    /// R5 (Steam) / P2 (Xbox) / FN2 (Sony / GripR2 (Linux) / TRIGGER_HAPPY2 (Linux-XBE) / TRIGGER_HAPPY2 (Linux-DSE)
    RightGrip2(bool),

    /// Right handed pitch (x-right), roll (y-forward), yaw (z-up)
    Gyro(f32, f32, f32),
    /// Right handed sway (x-right), surge (y-forward), heave (z-up)
    Accel(f32, f32, f32),

    // Mouse
    /// Integer line scroll
    Wheel(i32, i32),
    /// Fractional line scroll
    SmoothWheel(f32, f32),
    Mouse(i32, i32),
    LeftMouse(bool),
    MiddleMouse(bool),
    RightMouse(bool),
    Back(bool),
    Forward(bool),

    // Keyboard
    CtrlKey(bool),
    ShiftKey(bool),
    AltKey(bool),
    MetaKey(bool),

    EnterKey(bool),
    BackspaceKey(bool),
    EscKey(bool),
    TabKey(bool),

    UpKey(bool),
    DownKey(bool),
    LeftKey(bool),
    RightKey(bool),

    // Media
    VolumeUp(bool),
    VolumeDown(bool),
    MediaNext(bool),
    MediaPrev(bool),
    PlayPause(bool),

    Ignore,
}

#[derive(Debug, Clone, Copy)]
pub enum ControllerOutput {
    Rumble(RumbleEvent),
    Haptic(HapticEvent),
}

/// Used to implement OS independent virtual controller
pub trait AbstractVirtualController {
    /// Send a virtual controller input
    fn send_input(&mut self, input: ControllerInput, time: Instant) -> anyhow::Result<()>;
    /// Receive virtual controller output
    fn recv_output(&mut self) -> anyhow::Result<Vec<ControllerOutput>>;
}

#[derive(Default, Debug, Clone, Copy, PartialEq)]
pub enum EmulatedDevice {
    #[cfg_attr(target_os = "windows", default)]
    Xbox360,
    #[cfg_attr(target_os = "linux", default)]
    XboxElite,

    DualShock4,
    DualSenseEdge,
}

impl ValueEnum for EmulatedDevice {
    #[cfg(target_os = "windows")]
    fn value_variants<'a>() -> &'a [Self] {
        &[Self::Xbox360]
    }

    #[cfg(target_os = "linux")]
    fn value_variants<'a>() -> &'a [Self] {
        &[
            Self::Xbox360,
            Self::XboxElite,
            Self::DualShock4,
            Self::DualSenseEdge,
        ]
    }

    fn to_possible_value(&self) -> Option<PossibleValue> {
        Some(match self {
            Self::Xbox360 => PossibleValue::new("x360")
                .alias("xbox360")
                .help("Xbox 360 (XInput buttons and axes limits)"),
            Self::XboxElite => PossibleValue::new("xbe")
                .alias("xboxelite")
                .help("Xbox Elite"),
            Self::DualShock4 => PossibleValue::new("ds4")
                .alias("dualshock4")
                .help("DualShock 4"),
            Self::DualSenseEdge => PossibleValue::new("dse")
                .alias("dualsenseedge")
                .help("DualSense Edge"),
        })
    }
}
