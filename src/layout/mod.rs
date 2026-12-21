mod lizard;
mod nintendo;
mod xbox;

use std::ops::Neg;

use crate::devices::{
    DeviceButton, DeviceCommand, DeviceOutput, DeviceProperties, HapticEvent, HapticValues,
};
use crate::virtual_controller::ControllerInput;
use lizard::LizardLayout;
use nintendo::NintendoLayout;
use xbox::XboxLayout;

/// Trackpad as mouse speed multiplier
const TRACKPAD_MOUSE_SPEED: f32 = 256.0;
/// Mouse movement threshold to trigger trackpad haptics
const TRACKPAD_MOUSE_FEEDBACK_MAX: f32 = TRACKPAD_MOUSE_SPEED / 4.0;
/// Trackpad as wheel speed multiplier
const TRACKPAD_WHEEL_SPEED: f32 = 16.0;
/// Joystick as mouse speed multiplier
const STICK_MOUSE_SPEED: f32 = 8.0;
/// Joystick as mouse deadzone
const STICK_MOUSE_DEADZONE: f32 = 0.025;
/// Joystick as wheel speed multiplier
const STICK_WHEEL_SPEED: f32 = 0.5;
/// Joystick as wheel deadzone
const STICK_WHEEL_DEADZONE: f32 = STICK_MOUSE_DEADZONE;
/// Haptic event for mouse move
const HAPTIC_MOUSE: HapticValues = HapticValues {
    duration: 0x0100,
    interval: 0x0001,
    count: 0x0002,
    gain: 0x00,
};
/// Haptic event for mouse click
const HAPTIC_CLICK: HapticValues = HapticValues {
    duration: 0x0100,
    interval: 0x0200,
    count: 0x0002,
    gain: 0x00,
};
/// Haptic event for wheel move
const HAPTIC_WHEEL: HapticValues = HapticValues {
    duration: 0x0100,
    interval: 0x0100,
    count: 0x0002,
    gain: 0x00,
};

#[cfg(target_os = "windows")]
pub const LAYOUTS: [Layout; 2] = [Layout::Xbox, Layout::Nintendo];
#[cfg(not(target_os = "windows"))]
pub const LAYOUTS: [Layout; 3] = [Layout::Xbox, Layout::Nintendo, Layout::Lizard];

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
/// Events for or from the device
pub enum Layout {
    Xbox,
    Nintendo,
    Lizard,
}

pub enum MappedOutput {
    Device(DeviceCommand),
    Controller(ControllerInput),
}

#[derive(Debug, Clone)]
pub struct MouseHandler {
    trackpad_prev: Option<(f32, f32, f32)>,
    error: (f32, f32),
    distance: f32,
}

impl MouseHandler {
    pub fn new() -> MouseHandler {
        MouseHandler {
            trackpad_prev: None,
            error: (0.0, 0.0),
            distance: 0.0,
        }
    }

    pub fn trackpad(&mut self, (x, y, z): (f32, f32, f32)) -> Option<(i32, i32, bool)> {
        let prev = self.trackpad_prev;
        self.trackpad_prev = Some((x, y, z));
        prev.map(|(prev_x, prev_y, _prev_z)| {
            let x = (x - prev_x) * TRACKPAD_MOUSE_SPEED;
            let y = (y - prev_y) * TRACKPAD_MOUSE_SPEED;

            let x = x + self.error.0;
            let x_out = x as i32;
            self.error.0 = x - (x_out as f32);

            let y = y + self.error.1;
            let y_out = y as i32;
            self.error.1 = y - (y_out as f32);

            self.distance += ((x_out as f32 * x_out as f32) + (y_out as f32 * y_out as f32)).sqrt();

            if self.distance >= TRACKPAD_MOUSE_FEEDBACK_MAX {
                self.distance %= TRACKPAD_MOUSE_FEEDBACK_MAX;
                (x_out, y_out, true)
            } else {
                (x_out, y_out, false)
            }
        })
    }

    pub fn trackpad_events(&mut self, xyz: (f32, f32, f32)) -> Vec<MappedOutput> {
        self.trackpad(xyz).map_or_else(Vec::new, |(x, y, h)| {
            let mut result = Vec::new();
            if x != 0 || y != 0 {
                result.push(MappedOutput::Controller(ControllerInput::Mouse(x, y)));
            }
            if h {
                result.push(MappedOutput::Device(DeviceCommand::Haptic(
                    HapticEvent::Right(HAPTIC_MOUSE),
                )));
            }
            result
        })
    }

    pub fn reset_trackpad(&mut self) {
        self.trackpad_prev = None;
        self.error = (0.0, 0.0);
        self.distance = 0.0;
    }

    pub fn joystick(&mut self, (x, y): (f32, f32)) -> Option<(i32, i32)> {
        let xy = (x * x) + (y * y);
        if xy < STICK_MOUSE_DEADZONE {
            return None;
        }
        let xy = xy.sqrt();

        let x = xy * x * STICK_MOUSE_SPEED;
        let y = xy * y * STICK_MOUSE_SPEED;

        let x = x + self.error.0;
        let x_out = x as i32;
        self.error.0 = x - (x_out as f32);

        let y = y + self.error.1;
        let y_out = y as i32;
        self.error.1 = y - (y_out as f32);

        Some((x_out, y_out))
    }

    pub fn joystick_events(&mut self, xy: (f32, f32)) -> Vec<MappedOutput> {
        self.joystick(xy).map_or_else(Vec::new, |(x, y)| {
            if x != 0 || y != 0 {
                vec![MappedOutput::Controller(ControllerInput::Mouse(x, y))]
            } else {
                Vec::new()
            }
        })
    }
}

impl Default for MouseHandler {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone)]
pub struct WheelHandler {
    trackpad_prev: Option<(f32, f32, f32)>,
    error: (f32, f32),
}

impl WheelHandler {
    pub fn new() -> WheelHandler {
        WheelHandler {
            trackpad_prev: None,
            error: (0.0, 0.0),
        }
    }

    pub fn smooth_trackpad(&mut self, (x, y, z): (f32, f32, f32)) -> Option<(f32, f32)> {
        let prev = self.trackpad_prev;
        self.trackpad_prev = Some((x, y, z));
        prev.map(|(prev_x, prev_y, _prev_z)| {
            (
                (x - prev_x) * -TRACKPAD_WHEEL_SPEED,
                (y - prev_y) * -TRACKPAD_WHEEL_SPEED,
            )
        })
    }

    pub fn smooth_trackpad_events(&mut self, xyz: (f32, f32, f32)) -> Vec<MappedOutput> {
        self.smooth_trackpad(xyz).map_or_else(Vec::new, |(x, y)| {
            if x != 0.0 || y != 0.0 {
                vec![MappedOutput::Controller(ControllerInput::SmoothWheel(x, y))]
            } else {
                Vec::new()
            }
        })
    }

    pub fn notched_trackpad(&mut self, (x, y, z): (f32, f32, f32)) -> Option<(i32, i32, bool)> {
        let prev = self.trackpad_prev;
        self.trackpad_prev = Some((x, y, z));
        prev.map(|(prev_x, prev_y, _prev_z)| {
            let x = (x - prev_x) * -TRACKPAD_WHEEL_SPEED;
            let y = (y - prev_y) * -TRACKPAD_WHEEL_SPEED;

            let x = x + self.error.0;
            let x_out = x as i32;
            self.error.0 = x - (x_out as f32);

            let y = y + self.error.1;
            let y_out = y as i32;
            self.error.1 = y - (y_out as f32);

            (x_out, y_out, x_out != 0 || y_out != 0)
        })
    }

    pub fn notched_trackpad_events(&mut self, xyz: (f32, f32, f32)) -> Vec<MappedOutput> {
        self.notched_trackpad(xyz)
            .map_or_else(Vec::new, |(x, y, h)| {
                let mut result = Vec::new();
                if x != 0 || y != 0 {
                    result.push(MappedOutput::Controller(ControllerInput::Wheel(x, y)));
                }
                if h {
                    result.push(MappedOutput::Device(DeviceCommand::Haptic(
                        HapticEvent::Left(HAPTIC_WHEEL),
                    )));
                }
                result
            })
    }

    pub fn reset_trackpad(&mut self) {
        self.trackpad_prev = None;
        self.error = (0.0, 0.0);
    }

    pub fn joystick(&self, (x, y): (f32, f32)) -> Option<(f32, f32)> {
        let x2 = x * x;
        let y2 = y * y;
        if (x2 + y2) < STICK_WHEEL_DEADZONE {
            return None;
        }

        let x = x2 * x * STICK_WHEEL_SPEED;
        let y = y2 * y * STICK_WHEEL_SPEED;

        Some((x, y))
    }

    pub fn joystick_events(&self, xy: (f32, f32)) -> Vec<MappedOutput> {
        self.joystick(xy).map_or_else(Vec::new, |(x, y)| {
            if x != 0.0 || y != 0.0 {
                vec![MappedOutput::Controller(ControllerInput::SmoothWheel(x, y))]
            } else {
                Vec::new()
            }
        })
    }
}

impl Default for WheelHandler {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum AnalogHatX {
    Left,
    Right,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum AnalogHatY {
    Up,
    Down,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum AnalogHat4 {
    Up(bool),
    Down(bool),
    Left(bool),
    Right(bool),
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum AnalogHat8 {
    Up(bool),
    Down(bool),
    Left(bool),
    Right(bool),
    UpLeft(bool),
    UpRight(bool),
    DownLeft(bool),
    DownRight(bool),
}

#[derive(Debug, Clone)]
pub struct AnalogHatHandler {
    prev_x: Option<AnalogHatX>,
    prev_y: Option<AnalogHatY>,
}

impl AnalogHatHandler {
    pub fn new() -> Self {
        AnalogHatHandler {
            prev_x: None,
            prev_y: None,
        }
    }

    /// Overlapping 4-way hat:
    /// Up, Up+Right, Right, Down+Right, Down, Down+Left, Left, Up+Left
    pub fn hat4<O, F: Fn(AnalogHat4) -> O>(
        &mut self,
        (x, y): (f32, f32),
        debounce_threshold: f32,
        func: F,
    ) -> Vec<O> {
        let min = 0.5 - debounce_threshold;
        let max = 0.5 + debounce_threshold;

        let up_enter = y > max;
        let up_leave = y < min;
        let down_enter = y.neg() > max;
        let down_leave = y.neg() < min;
        let left_enter = x.neg() > max;
        let left_leave = x.neg() < min;
        let right_enter = x > max;
        let right_leave = x < min;

        let mut result = vec![];

        if let Some(prev_x) = self.prev_x {
            match prev_x {
                AnalogHatX::Left => {
                    if left_leave {
                        result.push(func(AnalogHat4::Left(false)));
                        self.prev_x = None;
                    }
                }
                AnalogHatX::Right => {
                    if right_leave {
                        result.push(func(AnalogHat4::Right(false)));
                        self.prev_x = None;
                    }
                }
            }
        }

        if let Some(prev_y) = self.prev_y {
            match prev_y {
                AnalogHatY::Up => {
                    if up_leave {
                        result.push(func(AnalogHat4::Up(false)));
                        self.prev_y = None;
                    }
                }
                AnalogHatY::Down => {
                    if down_leave {
                        result.push(func(AnalogHat4::Down(false)));
                        self.prev_y = None;
                    }
                }
            }
        }

        if self.prev_x.is_none() {
            if left_enter {
                self.prev_x = Some(AnalogHatX::Left);
                result.push(func(AnalogHat4::Left(true)));
            } else if right_enter {
                self.prev_x = Some(AnalogHatX::Right);
                result.push(func(AnalogHat4::Right(true)));
            }
        }

        if self.prev_y.is_none() {
            if up_enter {
                self.prev_y = Some(AnalogHatY::Up);
                result.push(func(AnalogHat4::Up(true)));
            } else if down_enter {
                self.prev_y = Some(AnalogHatY::Down);
                result.push(func(AnalogHat4::Down(true)));
            }
        }

        result
    }

    /// Exclusive 4-way hat:
    /// Up, Right, Down, Left
    pub fn hat4_exclusive<O, F: Fn(AnalogHat4) -> O>(
        &mut self,
        (x, y): (f32, f32),
        debounce_threshold: f32,
        func: F,
    ) -> Vec<O> {
        let min = 0.5 - debounce_threshold;
        let max = 0.5 + debounce_threshold;

        let up_enter = (y > max) && (y - debounce_threshold) > x.abs();
        let up_leave = (y < min) || (y + debounce_threshold) < x.abs();
        let down_enter = (y.neg() > max) && (y.neg() - debounce_threshold) > x.abs();
        let down_leave = (y.neg() < min) || (y.neg() + debounce_threshold) < x.abs();
        let left_enter = (x.neg() > max) && (x.neg() - debounce_threshold) > y.abs();
        let left_leave = (x.neg() < min) || (x.neg() + debounce_threshold) < y.abs();
        let right_enter = (x > max) && (x - debounce_threshold) > y.abs();
        let right_leave = (x < min) || (x + debounce_threshold) < y.abs();

        let mut result = vec![];

        if let Some(prev_x) = self.prev_x {
            match prev_x {
                AnalogHatX::Left => {
                    if left_leave {
                        result.push(func(AnalogHat4::Left(false)));
                        self.prev_x = None;
                    }
                }
                AnalogHatX::Right => {
                    if right_leave {
                        result.push(func(AnalogHat4::Right(false)));
                        self.prev_x = None;
                    }
                }
            }
        }

        if let Some(prev_y) = self.prev_y {
            match prev_y {
                AnalogHatY::Up => {
                    if up_leave {
                        result.push(func(AnalogHat4::Up(false)));
                        self.prev_y = None;
                    }
                }
                AnalogHatY::Down => {
                    if down_leave {
                        result.push(func(AnalogHat4::Down(false)));
                        self.prev_y = None;
                    }
                }
            }
        }

        if self.prev_x.is_none() {
            if left_enter {
                self.prev_x = Some(AnalogHatX::Left);
                result.push(func(AnalogHat4::Left(true)));
            } else if right_enter {
                self.prev_x = Some(AnalogHatX::Right);
                result.push(func(AnalogHat4::Right(true)));
            }
        }

        if self.prev_y.is_none() {
            if up_enter {
                self.prev_y = Some(AnalogHatY::Up);
                result.push(func(AnalogHat4::Up(true)));
            } else if down_enter {
                self.prev_y = Some(AnalogHatY::Down);
                result.push(func(AnalogHat4::Down(true)));
            }
        }

        result
    }

    /// 8-way hat:
    /// Up, UpRight, Right, DownRight, Down, DownLeft, Left, UpLeft
    pub fn hat8<O, F: Fn(AnalogHat8) -> O>(
        &mut self,
        (x, y): (f32, f32),
        debounce_threshold: f32,
        func: F,
    ) -> Vec<O> {
        let min = 0.5 - debounce_threshold;
        let max = 0.5 + debounce_threshold;

        let up_enter = y > max;
        let up_leave = y < min;
        let down_enter = y.neg() > max;
        let down_leave = y.neg() < min;
        let left_enter = x.neg() > max;
        let left_leave = x.neg() < min;
        let right_enter = x > max;
        let right_leave = x < min;

        let prev = (self.prev_x, self.prev_y);

        let mut press_x: Option<AnalogHatX> = None;
        let mut press_y: Option<AnalogHatY> = None;

        if let Some(prev_x) = self.prev_x {
            match prev_x {
                AnalogHatX::Left => {
                    if left_leave {
                        self.prev_x = None;
                    } else {
                        press_x = Some(prev_x);
                    }
                }
                AnalogHatX::Right => {
                    if right_leave {
                        self.prev_x = None;
                    } else {
                        press_x = Some(prev_x);
                    }
                }
            }
        }

        if let Some(prev_y) = self.prev_y {
            match prev_y {
                AnalogHatY::Up => {
                    if up_leave {
                        self.prev_y = None;
                    } else {
                        press_y = Some(prev_y);
                    }
                }
                AnalogHatY::Down => {
                    if down_leave {
                        self.prev_y = None;
                    } else {
                        press_y = Some(prev_y);
                    }
                }
            }
        }

        if self.prev_x.is_none() {
            if left_enter {
                press_x = Some(AnalogHatX::Left);
            } else if right_enter {
                press_x = Some(AnalogHatX::Right);
            }
        }

        if self.prev_y.is_none() {
            if up_enter {
                press_y = Some(AnalogHatY::Up);
            } else if down_enter {
                press_y = Some(AnalogHatY::Down);
            }
        }

        self.prev_x = press_x;
        self.prev_y = press_y;

        let mut result = vec![];

        if prev != (press_x, press_y) {
            match prev {
                (None, Some(AnalogHatY::Up)) => result.push(func(AnalogHat8::Up(false))),
                (None, Some(AnalogHatY::Down)) => result.push(func(AnalogHat8::Down(false))),
                (Some(AnalogHatX::Left), None) => result.push(func(AnalogHat8::Left(false))),
                (Some(AnalogHatX::Right), None) => result.push(func(AnalogHat8::Right(false))),
                (Some(AnalogHatX::Left), Some(AnalogHatY::Up)) => {
                    result.push(func(AnalogHat8::UpLeft(false)))
                }
                (Some(AnalogHatX::Right), Some(AnalogHatY::Up)) => {
                    result.push(func(AnalogHat8::UpRight(false)))
                }
                (Some(AnalogHatX::Left), Some(AnalogHatY::Down)) => {
                    result.push(func(AnalogHat8::DownLeft(false)))
                }
                (Some(AnalogHatX::Right), Some(AnalogHatY::Down)) => {
                    result.push(func(AnalogHat8::DownRight(false)))
                }
                (None, None) => {}
            }

            match (press_x, press_y) {
                (None, Some(AnalogHatY::Up)) => result.push(func(AnalogHat8::Up(true))),
                (None, Some(AnalogHatY::Down)) => result.push(func(AnalogHat8::Down(true))),
                (Some(AnalogHatX::Left), None) => result.push(func(AnalogHat8::Left(true))),
                (Some(AnalogHatX::Right), None) => result.push(func(AnalogHat8::Right(true))),
                (Some(AnalogHatX::Left), Some(AnalogHatY::Up)) => {
                    result.push(func(AnalogHat8::UpLeft(true)))
                }
                (Some(AnalogHatX::Right), Some(AnalogHatY::Up)) => {
                    result.push(func(AnalogHat8::UpRight(true)))
                }
                (Some(AnalogHatX::Left), Some(AnalogHatY::Down)) => {
                    result.push(func(AnalogHat8::DownLeft(true)))
                }
                (Some(AnalogHatX::Right), Some(AnalogHatY::Down)) => {
                    result.push(func(AnalogHat8::DownRight(true)))
                }
                (None, None) => {}
            }
        }

        result
    }
}

impl Default for AnalogHatHandler {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone)]
pub struct LayoutState {
    pub buttons_prev: DeviceButton,
    pub mouse: MouseHandler,
    pub wheel: WheelHandler,
    pub left_joy_hat: AnalogHatHandler,
    pub right_joy_hat: AnalogHatHandler,
}

impl LayoutState {
    pub fn new() -> LayoutState {
        LayoutState {
            buttons_prev: DeviceButton::from_bits_truncate(0),
            mouse: MouseHandler::new(),
            wheel: WheelHandler::new(),
            left_joy_hat: AnalogHatHandler::new(),
            right_joy_hat: AnalogHatHandler::new(),
        }
    }

    pub fn update_bitmap(&mut self, input: DeviceOutput) {
        match input {
            DeviceOutput::A(p) => self.buttons_prev.set(DeviceButton::A, p),
            DeviceOutput::B(p) => self.buttons_prev.set(DeviceButton::B, p),
            DeviceOutput::X(p) => self.buttons_prev.set(DeviceButton::X, p),
            DeviceOutput::Y(p) => self.buttons_prev.set(DeviceButton::Y, p),

            DeviceOutput::Up(p) => self.buttons_prev.set(DeviceButton::Up, p),
            DeviceOutput::Down(p) => self.buttons_prev.set(DeviceButton::Down, p),
            DeviceOutput::Left(p) => self.buttons_prev.set(DeviceButton::Left, p),
            DeviceOutput::Right(p) => self.buttons_prev.set(DeviceButton::Right, p),

            DeviceOutput::Menu(p) => self.buttons_prev.set(DeviceButton::Menu, p),
            DeviceOutput::View(p) => self.buttons_prev.set(DeviceButton::View, p),
            DeviceOutput::Steam(p) => self.buttons_prev.set(DeviceButton::Steam, p),
            DeviceOutput::QuickAccessMenu(p) => {
                self.buttons_prev.set(DeviceButton::QuickAccessMenu, p)
            }

            DeviceOutput::LeftJoyStick(_, _) => {}
            DeviceOutput::LeftJoyStickTouch(p) => {
                self.buttons_prev.set(DeviceButton::LeftJoyStickTouch, p)
            }

            DeviceOutput::RightJoyStick(_, _) => {}
            DeviceOutput::RightJoyStickTouch(p) => {
                self.buttons_prev.set(DeviceButton::RightJoyStickTouch, p)
            }

            DeviceOutput::L1(p) => self.buttons_prev.set(DeviceButton::L1, p),
            DeviceOutput::L2(p) => self.buttons_prev.set(DeviceButton::L2, p),
            DeviceOutput::L3(p) => self.buttons_prev.set(DeviceButton::L3, p),
            DeviceOutput::L4(p) => self.buttons_prev.set(DeviceButton::L4, p),
            DeviceOutput::L5(p) => self.buttons_prev.set(DeviceButton::L5, p),

            DeviceOutput::LeftTrigger(_) => {}
            DeviceOutput::LeftGripTouch(p) => self.buttons_prev.set(DeviceButton::LeftGripTouch, p),

            DeviceOutput::R1(p) => self.buttons_prev.set(DeviceButton::R1, p),
            DeviceOutput::R2(p) => self.buttons_prev.set(DeviceButton::R2, p),
            DeviceOutput::R3(p) => self.buttons_prev.set(DeviceButton::R3, p),
            DeviceOutput::R4(p) => self.buttons_prev.set(DeviceButton::R4, p),
            DeviceOutput::R5(p) => self.buttons_prev.set(DeviceButton::R5, p),

            DeviceOutput::RightTrigger(_) => {}
            DeviceOutput::RightGripTouch(p) => {
                self.buttons_prev.set(DeviceButton::RightGripTouch, p)
            }

            DeviceOutput::LeftTrackpad(_, _, _) => {}
            DeviceOutput::LeftTrackpadClick(p) => {
                self.buttons_prev.set(DeviceButton::LeftTrackpadClick, p)
            }
            DeviceOutput::LeftTrackpadTouch(p) => {
                self.buttons_prev.set(DeviceButton::LeftTrackpadTouch, p)
            }

            DeviceOutput::RightTrackpad(_, _, _) => {}
            DeviceOutput::RightTrackpadClick(p) => {
                self.buttons_prev.set(DeviceButton::RightTrackpadClick, p)
            }
            DeviceOutput::RightTrackpadTouch(p) => {
                self.buttons_prev.set(DeviceButton::RightTrackpadTouch, p)
            }

            DeviceOutput::Accel(_, _, _) => {}
            DeviceOutput::Gyro(_, _, _) => {}
        }
    }
}

impl Default for LayoutState {
    fn default() -> Self {
        Self::new()
    }
}

pub trait ControllerLayout {
    fn map_device_output(
        state: &mut LayoutState,
        input: DeviceOutput,
        device_properties: &DeviceProperties,
    ) -> Vec<MappedOutput>;
}

fn map_steam_layout(
    state: &LayoutState,
    input: DeviceOutput,
    device_properties: &DeviceProperties,
) -> Option<Vec<MappedOutput>> {
    match input {
        DeviceOutput::Steam(_) => return None,
        _ => {
            if !state.buttons_prev.contains(DeviceButton::Steam) {
                return None;
            }
        }
    };

    match input {
        DeviceOutput::A(true) => Some(vec![MappedOutput::Device(DeviceCommand::SwitchLayout(
            match device_properties.layout {
                Layout::Xbox => Layout::Nintendo,
                Layout::Nintendo => Layout::Xbox,
                Layout::Lizard => device_properties.controller_layout,
            },
        ))]),
        DeviceOutput::A(false) => Some(Vec::new()),

        DeviceOutput::B(true) => Some(vec![MappedOutput::Device(DeviceCommand::SwitchLayout(
            match device_properties.layout {
                Layout::Lizard => device_properties.controller_layout,
                _ => Layout::Lizard,
            },
        ))]),
        DeviceOutput::B(false) => Some(Vec::new()),

        DeviceOutput::Y(true) => Some(vec![MappedOutput::Device(DeviceCommand::TurnOff)]),
        DeviceOutput::Y(false) => Some(Vec::new()),

        _ => None,
    }
}

pub fn map_device_output(
    state: &mut LayoutState,
    input: DeviceOutput,
    device_properties: &DeviceProperties,
) -> Vec<MappedOutput> {
    if let Some(steam_bindings) = map_steam_layout(state, input, device_properties) {
        state.update_bitmap(input);
        return steam_bindings;
    }

    let result = match device_properties.layout {
        Layout::Xbox => XboxLayout::map_device_output(state, input, device_properties),
        Layout::Nintendo => NintendoLayout::map_device_output(state, input, device_properties),
        Layout::Lizard => LizardLayout::map_device_output(state, input, device_properties),
    };
    state.update_bitmap(input);
    result
}
