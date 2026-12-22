use std::{io, ops::Neg, time::Instant};

use crate::debug_println;
use crate::virtual_controller::{
    AbstractVirtualController, ControllerInput, ControllerOutput, EmulatedDevice,
};
use evdev::uinput::VirtualDevice;
use evdev::{
    AbsInfo, AbsoluteAxisCode, AttributeSet, BusType, EventType, InputEvent, InputId, KeyCode,
    RelativeAxisCode, UinputAbsSetup,
};

const VENDOR_ID_MICROSOFT: u16 = 0x045e;
const PRODUCT_ID_XBOX_360: u16 = 0x028e;
const PRODUCT_ID_XBOX_ONE_ELITE: u16 = 0x02e3;
const PRODUCT_NAME_XBOX_360: &str = "Xbox 360 Controller";
const PRODUCT_NAME_XBOX_ONE_ELITE: &str = "Xbox One Elite Controller";

const VENDOR_ID_SONY: u16 = 0x054c;
const PRODUCT_ID_DUALSHOCK_4: u16 = 0x09cc;
const PRODUCT_ID_DUALSENSE_EDGE: u16 = 0x0df2;
const PRODUCT_NAME_DUALSHOCK_4: &str = "PS4 Controller";
const PRODUCT_NAME_DUALSENSE_EDGE: &str = "DualSense Edge Controller";

fn emulated_device_info(device: EmulatedDevice) -> (InputId, &'static str) {
    match device {
        EmulatedDevice::Xbox360 => (
            InputId::new(
                BusType::BUS_USB,
                VENDOR_ID_MICROSOFT,
                PRODUCT_ID_XBOX_360,
                0x0001,
            ),
            PRODUCT_NAME_XBOX_360,
        ),
        EmulatedDevice::XboxElite => (
            InputId::new(
                BusType::BUS_USB,
                VENDOR_ID_MICROSOFT,
                PRODUCT_ID_XBOX_ONE_ELITE,
                0x0001,
            ),
            PRODUCT_NAME_XBOX_ONE_ELITE,
        ),
        EmulatedDevice::DualShock4 => (
            InputId::new(
                BusType::BUS_USB,
                VENDOR_ID_SONY,
                PRODUCT_ID_DUALSHOCK_4,
                0x8111,
            ),
            PRODUCT_NAME_DUALSHOCK_4,
        ),
        EmulatedDevice::DualSenseEdge => (
            InputId::new(
                BusType::BUS_USB,
                VENDOR_ID_SONY,
                PRODUCT_ID_DUALSENSE_EDGE,
                0x0001,
            ),
            PRODUCT_NAME_DUALSENSE_EDGE,
        ),
    }
}

/// Name of the virtual mouse
const MOUSE_NAME: &str = "Steam Controller virtual mouse";

/// Stick all the way in one direction
const STICK_MIN: i32 = -32768;
/// Stick all the way in the other direction
const STICK_MAX: i32 = 32767;

fn map_stick(val: f32) -> i32 {
    if val.is_sign_positive() {
        (val * (STICK_MAX as f32)) as i32
    } else {
        (val.neg() * (STICK_MIN as f32)) as i32
    }
}

/// Trigger pressed down
const TRIGGER_MAX: i32 = 255;

fn map_trigger(force: f32) -> i32 {
    if force.is_sign_positive() {
        (force * (TRIGGER_MAX as f32)) as i32
    } else {
        0i32
    }
}

/// When using REL_(H)WHEEL_HI_RES, 120 is a complete line
const SMOOTH_WHEEL_MULTIPLIER: i32 = 120;

const HAT_NONE: i32 = 0;
const HAT_LEFT: i32 = -1;
const HAT_RIGHT: i32 = 1;
const HAT_UP: i32 = -1;
const HAT_DOWN: i32 = 1;

/// Map generic controller input to the uinput specific events.
/// Returns the controller input event and a bool specifying whether the input is pressed or
/// released.
fn map_digital_controller_input(
    device: EmulatedDevice,
    input: ControllerInput,
) -> Option<(KeyCode, bool)> {
    Some(match device {
        EmulatedDevice::Xbox360 => match input {
            ControllerInput::A(pressed) => (KeyCode::BTN_SOUTH, pressed),
            ControllerInput::B(pressed) => (KeyCode::BTN_EAST, pressed),
            ControllerInput::X(pressed) => (KeyCode::BTN_NORTH, pressed),
            ControllerInput::Y(pressed) => (KeyCode::BTN_WEST, pressed),

            ControllerInput::Start(pressed) => (KeyCode::BTN_START, pressed),
            ControllerInput::Select(pressed) => (KeyCode::BTN_SELECT, pressed),

            ControllerInput::LeftBumper(pressed) => (KeyCode::BTN_TL, pressed),
            ControllerInput::LeftThumb(pressed) => (KeyCode::BTN_THUMBL, pressed),

            ControllerInput::RightBumper(pressed) => (KeyCode::BTN_TR, pressed),
            ControllerInput::RightThumb(pressed) => (KeyCode::BTN_THUMBR, pressed),

            _ => return None,
        },

        EmulatedDevice::XboxElite => match input {
            ControllerInput::A(pressed) => (KeyCode::BTN_SOUTH, pressed),
            ControllerInput::B(pressed) => (KeyCode::BTN_EAST, pressed),
            ControllerInput::X(pressed) => (KeyCode::BTN_NORTH, pressed),
            ControllerInput::Y(pressed) => (KeyCode::BTN_WEST, pressed),

            ControllerInput::Up(pressed) => (KeyCode::BTN_DPAD_UP, pressed),
            ControllerInput::Down(pressed) => (KeyCode::BTN_DPAD_DOWN, pressed),
            ControllerInput::Left(pressed) => (KeyCode::BTN_DPAD_LEFT, pressed),
            ControllerInput::Right(pressed) => (KeyCode::BTN_DPAD_RIGHT, pressed),

            ControllerInput::Start(pressed) => (KeyCode::BTN_START, pressed),
            ControllerInput::Select(pressed) => (KeyCode::BTN_SELECT, pressed),
            ControllerInput::Mode(pressed) => (KeyCode::BTN_MODE, pressed),

            ControllerInput::LeftBumper(pressed) => (KeyCode::BTN_TL, pressed),
            ControllerInput::LeftTriggerClick(pressed) => (KeyCode::BTN_TL2, pressed),
            ControllerInput::LeftThumb(pressed) => (KeyCode::BTN_THUMBL, pressed),

            ControllerInput::RightBumper(pressed) => (KeyCode::BTN_TR, pressed),
            ControllerInput::RightTriggerClick(pressed) => (KeyCode::BTN_TR2, pressed),
            ControllerInput::RightThumb(pressed) => (KeyCode::BTN_THUMBR, pressed),

            ControllerInput::LeftGrip1(pressed) => (KeyCode::BTN_GRIPL, pressed),
            ControllerInput::LeftGrip2(pressed) => (KeyCode::BTN_GRIPL2, pressed),
            ControllerInput::RightGrip1(pressed) => (KeyCode::BTN_GRIPR, pressed),
            ControllerInput::RightGrip2(pressed) => (KeyCode::BTN_GRIPR2, pressed),

            _ => return None,
        },

        EmulatedDevice::DualShock4 => match input {
            ControllerInput::A(pressed) => (KeyCode::BTN_SOUTH, pressed),
            ControllerInput::B(pressed) => (KeyCode::BTN_EAST, pressed),
            ControllerInput::X(pressed) => (KeyCode::BTN_WEST, pressed),
            ControllerInput::Y(pressed) => (KeyCode::BTN_NORTH, pressed),

            ControllerInput::Up(pressed) => (KeyCode::BTN_DPAD_UP, pressed),
            ControllerInput::Down(pressed) => (KeyCode::BTN_DPAD_DOWN, pressed),
            ControllerInput::Left(pressed) => (KeyCode::BTN_DPAD_LEFT, pressed),
            ControllerInput::Right(pressed) => (KeyCode::BTN_DPAD_RIGHT, pressed),

            ControllerInput::Start(pressed) => (KeyCode::BTN_START, pressed),
            ControllerInput::Select(pressed) => (KeyCode::BTN_SELECT, pressed),
            ControllerInput::Mode(pressed) => (KeyCode::BTN_MODE, pressed),

            ControllerInput::LeftBumper(pressed) => (KeyCode::BTN_TL, pressed),
            ControllerInput::LeftTriggerClick(pressed) => (KeyCode::BTN_TL2, pressed),
            ControllerInput::LeftThumb(pressed) => (KeyCode::BTN_THUMBL, pressed),

            ControllerInput::RightBumper(pressed) => (KeyCode::BTN_TR, pressed),
            ControllerInput::RightTriggerClick(pressed) => (KeyCode::BTN_TR2, pressed),
            ControllerInput::RightThumb(pressed) => (KeyCode::BTN_THUMBR, pressed),

            _ => return None,
        },

        EmulatedDevice::DualSenseEdge => match input {
            ControllerInput::A(pressed) => (KeyCode::BTN_SOUTH, pressed),
            ControllerInput::B(pressed) => (KeyCode::BTN_EAST, pressed),
            ControllerInput::X(pressed) => (KeyCode::BTN_WEST, pressed),
            ControllerInput::Y(pressed) => (KeyCode::BTN_NORTH, pressed),

            ControllerInput::Up(pressed) => (KeyCode::BTN_DPAD_UP, pressed),
            ControllerInput::Down(pressed) => (KeyCode::BTN_DPAD_DOWN, pressed),
            ControllerInput::Left(pressed) => (KeyCode::BTN_DPAD_LEFT, pressed),
            ControllerInput::Right(pressed) => (KeyCode::BTN_DPAD_RIGHT, pressed),

            ControllerInput::Start(pressed) => (KeyCode::BTN_START, pressed),
            ControllerInput::Select(pressed) => (KeyCode::BTN_SELECT, pressed),
            ControllerInput::Mode(pressed) => (KeyCode::BTN_MODE, pressed),

            ControllerInput::LeftBumper(pressed) => (KeyCode::BTN_TL, pressed),
            ControllerInput::LeftTriggerClick(pressed) => (KeyCode::BTN_TL2, pressed),
            ControllerInput::LeftThumb(pressed) => (KeyCode::BTN_THUMBL, pressed),

            ControllerInput::RightBumper(pressed) => (KeyCode::BTN_TR, pressed),
            ControllerInput::RightTriggerClick(pressed) => (KeyCode::BTN_TR2, pressed),
            ControllerInput::RightThumb(pressed) => (KeyCode::BTN_THUMBR, pressed),

            ControllerInput::LeftGrip1(pressed) => (KeyCode::BTN_GRIPL, pressed),
            ControllerInput::LeftGrip2(pressed) => (KeyCode::BTN_GRIPL2, pressed),
            ControllerInput::RightGrip1(pressed) => (KeyCode::BTN_GRIPR, pressed),
            ControllerInput::RightGrip2(pressed) => (KeyCode::BTN_GRIPR2, pressed),

            _ => return None,
        },
    })
}

fn map_non_controller_input(input: ControllerInput) -> Option<(KeyCode, bool)> {
    Some(match input {
        ControllerInput::LeftMouse(pressed) => (KeyCode::BTN_LEFT, pressed),
        ControllerInput::MiddleMouse(pressed) => (KeyCode::BTN_MIDDLE, pressed),
        ControllerInput::RightMouse(pressed) => (KeyCode::BTN_RIGHT, pressed),
        ControllerInput::Back(pressed) => (KeyCode::KEY_BACK, pressed),
        ControllerInput::Forward(pressed) => (KeyCode::KEY_FORWARD, pressed),

        ControllerInput::CtrlKey(pressed) => (KeyCode::KEY_LEFTCTRL, pressed),
        ControllerInput::ShiftKey(pressed) => (KeyCode::KEY_LEFTSHIFT, pressed),
        ControllerInput::AltKey(pressed) => (KeyCode::KEY_LEFTALT, pressed),
        ControllerInput::MetaKey(pressed) => (KeyCode::KEY_LEFTMETA, pressed),

        ControllerInput::EnterKey(pressed) => (KeyCode::KEY_ENTER, pressed),
        ControllerInput::BackspaceKey(pressed) => (KeyCode::KEY_BACKSPACE, pressed),
        ControllerInput::EscKey(pressed) => (KeyCode::KEY_ESC, pressed),
        ControllerInput::TabKey(pressed) => (KeyCode::KEY_TAB, pressed),

        ControllerInput::UpKey(pressed) => (KeyCode::KEY_UP, pressed),
        ControllerInput::DownKey(pressed) => (KeyCode::KEY_DOWN, pressed),
        ControllerInput::LeftKey(pressed) => (KeyCode::KEY_LEFT, pressed),
        ControllerInput::RightKey(pressed) => (KeyCode::KEY_RIGHT, pressed),

        ControllerInput::VolumeUp(pressed) => (KeyCode::KEY_VOLUMEUP, pressed),
        ControllerInput::VolumeDown(pressed) => (KeyCode::KEY_VOLUMEDOWN, pressed),
        ControllerInput::MediaNext(pressed) => (KeyCode::KEY_NEXTSONG, pressed),
        ControllerInput::MediaPrev(pressed) => (KeyCode::KEY_PREVIOUSSONG, pressed),
        ControllerInput::PlayPause(pressed) => (KeyCode::KEY_PLAYPAUSE, pressed),

        _ => return None,
    })
}

/// A virtual controller to send button inputs
pub struct VirtualController {
    emulation: EmulatedDevice,
    controller: VirtualDevice,
    mouse: VirtualDevice,
    force_feedback_events: Vec<ControllerOutput>,
    smooth_wheel_error: (f32, f32),
    hi_res_smooth_wheel_error: (f32, f32),
}

impl VirtualController {
    /// create new virtual controller
    pub fn new(emulation: EmulatedDevice) -> io::Result<VirtualController> {
        let (input_id, name) = emulated_device_info(emulation);

        let mut controller_keys = AttributeSet::<KeyCode>::new();
        controller_keys.insert(KeyCode::BTN_NORTH);
        controller_keys.insert(KeyCode::BTN_EAST);
        controller_keys.insert(KeyCode::BTN_SOUTH);
        controller_keys.insert(KeyCode::BTN_WEST);
        controller_keys.insert(KeyCode::BTN_TL);
        controller_keys.insert(KeyCode::BTN_TR);
        controller_keys.insert(KeyCode::BTN_SELECT);
        controller_keys.insert(KeyCode::BTN_START);
        controller_keys.insert(KeyCode::BTN_THUMBL);
        controller_keys.insert(KeyCode::BTN_THUMBR);
        match emulation {
            EmulatedDevice::Xbox360 => {}
            _ => {
                controller_keys.insert(KeyCode::BTN_DPAD_UP);
                controller_keys.insert(KeyCode::BTN_DPAD_DOWN);
                controller_keys.insert(KeyCode::BTN_DPAD_LEFT);
                controller_keys.insert(KeyCode::BTN_DPAD_RIGHT);

                controller_keys.insert(KeyCode::BTN_MODE);

                controller_keys.insert(KeyCode::BTN_TL2);
                controller_keys.insert(KeyCode::BTN_TR2);
            }
        }
        match emulation {
            EmulatedDevice::XboxElite | EmulatedDevice::DualSenseEdge => {
                controller_keys.insert(KeyCode::BTN_GRIPL);
                controller_keys.insert(KeyCode::BTN_GRIPL2);
                controller_keys.insert(KeyCode::BTN_GRIPR);
                controller_keys.insert(KeyCode::BTN_GRIPR2);
            }
            _ => {}
        }
        // let mut cont_ff = AttributeSet::<FFEffectCode>::new();
        // cont_ff.insert(FFEffectCode::FF_RUMBLE);
        // cont_ff.insert(FFEffectCode::FF_GAIN);

        let controller = VirtualDevice::builder()?
            .name(name)
            .input_id(input_id.clone())
            .with_keys(&controller_keys)?
            .with_absolute_axis(&UinputAbsSetup::new(
                AbsoluteAxisCode::ABS_HAT0X,
                AbsInfo::new(0, HAT_LEFT, HAT_RIGHT, 0, 0, 0),
            ))?
            .with_absolute_axis(&UinputAbsSetup::new(
                AbsoluteAxisCode::ABS_HAT0Y,
                AbsInfo::new(0, HAT_UP, HAT_DOWN, 0, 0, 0),
            ))?
            .with_absolute_axis(&UinputAbsSetup::new(
                AbsoluteAxisCode::ABS_X,
                AbsInfo::new(0, STICK_MIN, STICK_MAX, 0, 0, 0),
            ))?
            .with_absolute_axis(&UinputAbsSetup::new(
                AbsoluteAxisCode::ABS_Y,
                AbsInfo::new(0, STICK_MIN, STICK_MAX, 0, 0, 0),
            ))?
            .with_absolute_axis(&UinputAbsSetup::new(
                AbsoluteAxisCode::ABS_RX,
                AbsInfo::new(0, STICK_MIN, STICK_MAX, 0, 0, 0),
            ))?
            .with_absolute_axis(&UinputAbsSetup::new(
                AbsoluteAxisCode::ABS_RY,
                AbsInfo::new(0, STICK_MIN, STICK_MAX, 0, 0, 0),
            ))?
            .with_absolute_axis(&UinputAbsSetup::new(
                AbsoluteAxisCode::ABS_Z,
                AbsInfo::new(0, 0, TRIGGER_MAX, 0, 0, 0),
            ))?
            .with_absolute_axis(&UinputAbsSetup::new(
                AbsoluteAxisCode::ABS_RZ,
                AbsInfo::new(0, 0, TRIGGER_MAX, 0, 0, 0),
            ))?
            // .with_ff(&cont_ff)?
            // .with_ff_effects_max(FORCEFEEDBACK_MAX)
            .build()?;

        let mut non_controller_keys = AttributeSet::<KeyCode>::new();
        non_controller_keys.insert(KeyCode::BTN_LEFT);
        non_controller_keys.insert(KeyCode::BTN_MIDDLE);
        non_controller_keys.insert(KeyCode::BTN_RIGHT);
        non_controller_keys.insert(KeyCode::KEY_BACK);
        non_controller_keys.insert(KeyCode::KEY_FORWARD);

        non_controller_keys.insert(KeyCode::KEY_LEFTCTRL);
        non_controller_keys.insert(KeyCode::KEY_LEFTSHIFT);
        non_controller_keys.insert(KeyCode::KEY_LEFTALT);
        non_controller_keys.insert(KeyCode::KEY_LEFTMETA);

        non_controller_keys.insert(KeyCode::KEY_ENTER);
        non_controller_keys.insert(KeyCode::KEY_BACKSPACE);
        non_controller_keys.insert(KeyCode::KEY_ESC);
        non_controller_keys.insert(KeyCode::KEY_TAB);

        non_controller_keys.insert(KeyCode::KEY_UP);
        non_controller_keys.insert(KeyCode::KEY_DOWN);
        non_controller_keys.insert(KeyCode::KEY_LEFT);
        non_controller_keys.insert(KeyCode::KEY_RIGHT);

        non_controller_keys.insert(KeyCode::KEY_VOLUMEUP);
        non_controller_keys.insert(KeyCode::KEY_VOLUMEDOWN);
        non_controller_keys.insert(KeyCode::KEY_NEXTSONG);
        non_controller_keys.insert(KeyCode::KEY_PREVIOUSSONG);
        non_controller_keys.insert(KeyCode::KEY_PLAYPAUSE);
        let mut mouse_axes = AttributeSet::<RelativeAxisCode>::new();
        mouse_axes.insert(RelativeAxisCode::REL_X);
        mouse_axes.insert(RelativeAxisCode::REL_Y);
        mouse_axes.insert(RelativeAxisCode::REL_HWHEEL);
        mouse_axes.insert(RelativeAxisCode::REL_WHEEL);
        mouse_axes.insert(RelativeAxisCode::REL_HWHEEL_HI_RES);
        mouse_axes.insert(RelativeAxisCode::REL_WHEEL_HI_RES);
        let mouse = VirtualDevice::builder()?
            .name(MOUSE_NAME)
            .with_keys(&non_controller_keys)?
            .with_relative_axes(&mouse_axes)?
            .build()?;

        Ok(Self {
            emulation,
            controller,
            mouse,
            force_feedback_events: vec![],
            smooth_wheel_error: (0.0, 0.0),
            hi_res_smooth_wheel_error: (0.0, 0.0),
        })
    }
}

impl AbstractVirtualController for VirtualController {
    fn send_input(&mut self, input: ControllerInput, _time: Instant) -> anyhow::Result<()> {
        let mut cevents = Vec::new();
        let mut mevents = Vec::new();
        match input {
            ControllerInput::Ignore => {}

            ControllerInput::Up(pressed) => {
                let hat = if pressed { HAT_UP } else { HAT_NONE };
                cevents.push(InputEvent::new(
                    EventType::ABSOLUTE.0,
                    AbsoluteAxisCode::ABS_HAT0Y.0,
                    hat,
                ));
                if let Some((input, pressed)) = map_digital_controller_input(self.emulation, input)
                {
                    cevents.push(InputEvent::new(EventType::KEY.0, input.0, pressed as i32));
                }
            }
            ControllerInput::Down(pressed) => {
                let hat = if pressed { HAT_DOWN } else { HAT_NONE };
                cevents.push(InputEvent::new(
                    EventType::ABSOLUTE.0,
                    AbsoluteAxisCode::ABS_HAT0Y.0,
                    hat,
                ));
                if let Some((input, pressed)) = map_digital_controller_input(self.emulation, input)
                {
                    cevents.push(InputEvent::new(EventType::KEY.0, input.0, pressed as i32));
                }
            }
            ControllerInput::Left(pressed) => {
                let hat = if pressed { HAT_LEFT } else { HAT_NONE };
                cevents.push(InputEvent::new(
                    EventType::ABSOLUTE.0,
                    AbsoluteAxisCode::ABS_HAT0X.0,
                    hat,
                ));
                if let Some((input, pressed)) = map_digital_controller_input(self.emulation, input)
                {
                    cevents.push(InputEvent::new(EventType::KEY.0, input.0, pressed as i32));
                }
            }
            ControllerInput::Right(pressed) => {
                let hat = if pressed { HAT_RIGHT } else { HAT_NONE };
                cevents.push(InputEvent::new(
                    EventType::ABSOLUTE.0,
                    AbsoluteAxisCode::ABS_HAT0X.0,
                    hat,
                ));
                if let Some((input, pressed)) = map_digital_controller_input(self.emulation, input)
                {
                    cevents.push(InputEvent::new(EventType::KEY.0, input.0, pressed as i32));
                }
            }

            ControllerInput::LeftJoyStick(x, y) => {
                cevents.push(InputEvent::new(
                    EventType::ABSOLUTE.0,
                    AbsoluteAxisCode::ABS_X.0,
                    map_stick(x),
                ));
                cevents.push(InputEvent::new(
                    EventType::ABSOLUTE.0,
                    AbsoluteAxisCode::ABS_Y.0,
                    map_stick(y.neg()),
                ));
            }
            ControllerInput::RightJoyStick(x, y) => {
                cevents.push(InputEvent::new(
                    EventType::ABSOLUTE.0,
                    AbsoluteAxisCode::ABS_RX.0,
                    map_stick(x),
                ));
                cevents.push(InputEvent::new(
                    EventType::ABSOLUTE.0,
                    AbsoluteAxisCode::ABS_RY.0,
                    map_stick(y.neg()),
                ));
            }

            ControllerInput::LeftTrigger(force) => {
                cevents.push(InputEvent::new(
                    EventType::ABSOLUTE.0,
                    AbsoluteAxisCode::ABS_Z.0,
                    map_trigger(force),
                ));
            }
            ControllerInput::RightTrigger(force) => {
                cevents.push(InputEvent::new(
                    EventType::ABSOLUTE.0,
                    AbsoluteAxisCode::ABS_RZ.0,
                    map_trigger(force),
                ));
            }

            ControllerInput::Wheel(x, y) => {
                mevents.push(InputEvent::new(
                    EventType::RELATIVE.0,
                    RelativeAxisCode::REL_HWHEEL_HI_RES.0,
                    x * SMOOTH_WHEEL_MULTIPLIER,
                ));
                mevents.push(InputEvent::new(
                    EventType::RELATIVE.0,
                    RelativeAxisCode::REL_HWHEEL.0,
                    x,
                ));
                mevents.push(InputEvent::new(
                    EventType::RELATIVE.0,
                    RelativeAxisCode::REL_WHEEL_HI_RES.0,
                    y * SMOOTH_WHEEL_MULTIPLIER,
                ));
                mevents.push(InputEvent::new(
                    EventType::RELATIVE.0,
                    RelativeAxisCode::REL_WHEEL.0,
                    y,
                ));
            }
            ControllerInput::SmoothWheel(x, y) => {
                let hi_scale = SMOOTH_WHEEL_MULTIPLIER as f32;

                let hi_x = (x * hi_scale) + self.hi_res_smooth_wheel_error.0;
                let hi_x_out = hi_x as i32;
                self.hi_res_smooth_wheel_error.0 = hi_x - (hi_x_out as f32);

                let lo_x = x + self.smooth_wheel_error.0;
                let lo_x_out = lo_x as i32;
                self.smooth_wheel_error.0 = lo_x - (lo_x_out as f32);

                let hi_y = (y * hi_scale) + self.hi_res_smooth_wheel_error.1;
                let hi_y_out = hi_y as i32;
                self.hi_res_smooth_wheel_error.1 = hi_y - (hi_y_out as f32);

                let lo_y = y + self.smooth_wheel_error.1;
                let lo_y_out = lo_y as i32;
                self.smooth_wheel_error.1 = lo_y - (lo_y_out as f32);

                mevents.push(InputEvent::new(
                    EventType::RELATIVE.0,
                    RelativeAxisCode::REL_HWHEEL_HI_RES.0,
                    hi_x_out,
                ));
                mevents.push(InputEvent::new(
                    EventType::RELATIVE.0,
                    RelativeAxisCode::REL_HWHEEL.0,
                    lo_x_out,
                ));
                mevents.push(InputEvent::new(
                    EventType::RELATIVE.0,
                    RelativeAxisCode::REL_WHEEL_HI_RES.0,
                    hi_y_out,
                ));
                mevents.push(InputEvent::new(
                    EventType::RELATIVE.0,
                    RelativeAxisCode::REL_WHEEL.0,
                    lo_y_out,
                ));
            }
            ControllerInput::Mouse(x, y) => {
                mevents.push(InputEvent::new(
                    EventType::RELATIVE.0,
                    RelativeAxisCode::REL_X.0,
                    x,
                ));
                mevents.push(InputEvent::new(
                    EventType::RELATIVE.0,
                    RelativeAxisCode::REL_Y.0,
                    y.neg(),
                ));
            }

            ControllerInput::Gyro(_, _, _) => {
                // Input: right handed pitch, roll, yaw
                // DS4:   right handed pitch, yaw, roll
            }
            ControllerInput::Accel(_, _, _) => {
                // Input: right handed sway, surge, heave
                // DS4:   right handed sway, heave, surge
            }

            _ => {
                if let Some((input, pressed)) = map_digital_controller_input(self.emulation, input)
                {
                    cevents.push(InputEvent::new(EventType::KEY.0, input.0, pressed as i32));
                } else if let Some((input, pressed)) = map_non_controller_input(input) {
                    mevents.push(InputEvent::new(EventType::KEY.0, input.0, pressed as i32));
                } else {
                    debug_println!("Ignoring input {input:?}");
                };
            }
        }
        self.controller.emit(&cevents)?;
        self.mouse.emit(&mevents)?;
        Ok(())
    }

    fn recv_output(&mut self) -> anyhow::Result<Vec<ControllerOutput>> {
        Ok(std::mem::take(&mut self.force_feedback_events))
    }
}
