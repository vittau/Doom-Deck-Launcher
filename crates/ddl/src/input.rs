//! gilrs boundary and deterministic input mapping. Tuning is proposed, needs Deck validation.
use gilrs::{Axis, Button, EventType, Gilrs};
use std::{collections::BTreeMap, time::Duration};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Up,
    Down,
    Left,
    Right,
    Confirm,
    Back,
    X,
    Y,
    PreviousTab,
    NextTab,
    /// L2/R2 on Discover: previous/next category (spec 015, R4).
    PreviousCategory,
    NextCategory,
    Menu,
    ToggleView,
    Tab(usize),
}
impl Action {
    pub fn from_code(code: i32) -> Option<Self> {
        Some(match code {
            0 => Self::Up,
            1 => Self::Down,
            2 => Self::Left,
            3 => Self::Right,
            4 => Self::Confirm,
            5 => Self::Back,
            6 => Self::X,
            7 => Self::Y,
            8 => Self::PreviousTab,
            9 => Self::NextTab,
            10 => Self::Menu,
            11 => Self::PreviousCategory,
            12 => Self::NextCategory,
            13 => Self::ToggleView,
            20..=23 => Self::Tab((code - 20) as usize),
            _ => return None,
        })
    }
}
/// Coordinator-approved starting values, all Needs Deck Validation.
#[derive(Clone, Copy)]
pub struct InputConfig {
    pub deadzone: f32,
    pub delay: Duration,
    pub rate: Duration,
    pub poll: Duration,
}
pub const CONFIG: InputConfig = InputConfig {
    deadzone: 0.35,
    delay: Duration::from_millis(350),
    rate: Duration::from_millis(100),
    poll: Duration::from_millis(16),
};
#[derive(Clone, Copy)]
pub enum Signal {
    Axis(Axis, f32),
    Button(Button, bool),
    Connected,
    Disconnected,
    Ignore,
}
impl From<EventType> for Signal {
    fn from(event: EventType) -> Self {
        match event {
            EventType::AxisChanged(a, v, _) => Self::Axis(a, v),
            EventType::ButtonPressed(b, _) => Self::Button(b, true),
            EventType::ButtonReleased(b, _) => Self::Button(b, false),
            EventType::Connected => Self::Connected,
            EventType::Disconnected => Self::Disconnected,
            _ => Self::Ignore,
        }
    }
}
#[derive(Default)]
struct Pad {
    x: f32,
    y: f32,
    scroll_x: f32,
    scroll_y: f32,
    dpad: [bool; 4],
    held: Option<Action>,
    next: Duration,
    blocked: bool,
    /// Copying (or competing with) the owning pad; ignored until neutral.
    shadowed: bool,
    buttons: Vec<Button>,
}
impl Pad {
    fn neutral(&self) -> bool {
        self.direction().is_none()
            && self.scroll_x.abs().max(self.scroll_y.abs()) < CONFIG.deadzone
            && self.buttons.is_empty()
    }
    fn direction(&self) -> Option<Action> {
        for (i, held) in self.dpad.iter().enumerate() {
            if *held {
                return Some([Action::Up, Action::Down, Action::Left, Action::Right][i]);
            }
        }
        if self.x.abs().max(self.y.abs()) < CONFIG.deadzone {
            return None;
        }
        Some(if self.x.abs() > self.y.abs() {
            if self.x > 0. {
                Action::Right
            } else {
                Action::Left
            }
        } else if self.y > 0. {
            Action::Up
        } else {
            Action::Down
        })
    }
    fn sample(&mut self, now: Duration) -> Option<Action> {
        let direction = if self.buttons.contains(&Button::LeftTrigger2) {
            Some(Action::PreviousCategory)
        } else if self.buttons.contains(&Button::RightTrigger2) {
            Some(Action::NextCategory)
        } else {
            self.direction()
        };
        if self.blocked {
            return None;
        }
        if direction != self.held {
            self.held = direction;
            self.next = now
                + if matches!(
                    direction,
                    Some(Action::PreviousCategory | Action::NextCategory)
                ) {
                    Duration::from_millis(500)
                } else {
                    CONFIG.delay
                };
            return direction;
        }
        if direction.is_some() && now >= self.next {
            self.next = now + CONFIG.rate;
            return direction;
        }
        None
    }
}
/// The buttons DDL acts on. Any other one (stick clicks, the DualShock's digital
/// trigger bits, which gilrs reports as `Unknown`) must not claim ownership.
const USED: [Button; 14] = [
    Button::South,
    Button::East,
    Button::West,
    Button::North,
    Button::LeftTrigger,
    Button::RightTrigger,
    Button::LeftTrigger2,
    Button::RightTrigger2,
    Button::Start,
    Button::Select,
    Button::DPadUp,
    Button::DPadDown,
    Button::DPadLeft,
    Button::DPadRight,
];
/// How long after a gesture ends its copy on another pad may still start.
/// Proposed; needs Deck validation.
const MIRROR: Duration = Duration::from_millis(60);
/// Beyond this the event clock was adjusted and cannot pair two gestures.
const CLOCK_JUMP: Duration = Duration::from_secs(2);

/// Merges every pad into one controller (spec 125, R1). Steam exposes a physical
/// controller and a virtual copy of it, so one press can arrive from two pads.
#[derive(Default)]
pub struct Mapper {
    pads: BTreeMap<usize, Pad>,
    /// The pad whose gesture is in progress.
    owner: Option<usize>,
    /// The last owner and the event time at which it became neutral.
    released: Option<(usize, Duration)>,
}
impl Mapper {
    /// Drops a pad and everything it held.
    pub fn forget(&mut self, id: usize) {
        self.pads.remove(&id);
        if self.owner == Some(id) {
            self.owner = None;
        }
        if self.released.is_some_and(|(pad, _)| pad == id) {
            self.released = None;
        }
    }
    /// Whether `id` may act on an event emitted at `at`, taking ownership if free.
    fn owns(&mut self, id: usize, at: Duration) -> bool {
        let Some(pad) = self.pads.get_mut(&id) else {
            return false;
        };
        if pad.blocked {
            return false;
        }
        let neutral = pad.neutral();
        if self.owner == Some(id) {
            if neutral {
                self.owner = None;
                self.released = Some((id, at));
            }
            return true;
        }
        if neutral {
            pad.shadowed = false;
            pad.held = None;
            return false;
        }
        let copies_last = self.released.is_some_and(|(pad, end)| {
            pad != id && at <= end + MIRROR && end.saturating_sub(at) < CLOCK_JUMP
        });
        if pad.shadowed || self.owner.is_some() || copies_last {
            pad.shadowed = true;
            return false;
        }
        self.owner = Some(id);
        true
    }
    #[cfg(test)]
    pub(crate) fn event(&mut self, id: usize, event: Signal, now: Duration) -> Option<Action> {
        self.event_at(id, event, now, now)
    }
    /// `at` is when the device emitted the event, `now` when DDL reads it. They
    /// use different clocks: `at` only pairs pads, `now` only drives repeats.
    pub fn event_at(
        &mut self,
        id: usize,
        event: Signal,
        at: Duration,
        now: Duration,
    ) -> Option<Action> {
        if matches!(event, Signal::Disconnected | Signal::Connected) {
            self.forget(id);
            if matches!(event, Signal::Connected) {
                self.pads.insert(
                    id,
                    Pad {
                        blocked: true,
                        ..Default::default()
                    },
                );
            }
            return None;
        }
        let pad = self.pads.entry(id).or_default();
        let mut pressed = None;
        match event {
            Signal::Axis(Axis::LeftStickX, value) => {
                pad.x = if value.is_finite() { value } else { 0. }
            }
            Signal::Axis(Axis::LeftStickY, value) => {
                pad.y = if value.is_finite() { value } else { 0. }
            }
            Signal::Axis(Axis::RightStickX, value) => {
                pad.scroll_x = if value.is_finite() {
                    value.clamp(-1., 1.)
                } else {
                    0.
                };
            }
            Signal::Axis(Axis::RightStickY, value) => {
                pad.scroll_y = if value.is_finite() {
                    -value.clamp(-1., 1.)
                } else {
                    0.
                };
            }
            Signal::Button(button, _) if !USED.contains(&button) => return None,
            Signal::Button(button, down) => {
                let was_down = pad.buttons.contains(&button);
                if down {
                    if !was_down {
                        pad.buttons.push(button);
                    }
                } else {
                    pad.buttons.retain(|b| *b != button);
                }
                if let Some(i) = [
                    Button::DPadUp,
                    Button::DPadDown,
                    Button::DPadLeft,
                    Button::DPadRight,
                ]
                .iter()
                .position(|b| *b == button)
                {
                    pad.dpad[i] = down;
                } else if !matches!(button, Button::LeftTrigger2 | Button::RightTrigger2)
                    && down
                    && !was_down
                {
                    pressed = match button {
                        Button::South => Some(Action::Confirm),
                        Button::East => Some(Action::Back),
                        Button::West => Some(Action::X),
                        Button::North => Some(Action::Y),
                        Button::LeftTrigger => Some(Action::PreviousTab),
                        Button::RightTrigger => Some(Action::NextTab),
                        Button::Start => Some(Action::Menu),
                        Button::Select => Some(Action::ToggleView),
                        _ => None,
                    };
                }
            }
            // gilrs repeats are deliberately ignored: our timer is the sole repeat source.
            _ => return None,
        }
        if pad.blocked && pad.neutral() {
            pad.blocked = false;
        }
        if !self.owns(id, at) {
            return None;
        }
        if pressed.is_some() {
            return pressed;
        }
        let pad = self.pads.get_mut(&id)?;
        if matches!(
            event,
            Signal::Axis(Axis::RightStickX | Axis::RightStickY, _)
        ) {
            None
        } else {
            pad.sample(now)
        }
    }
    /// Continuous wheel movement in logical pixels; never a navigation action.
    /// Proposed maximum speed: 720 px/s, pending physical Deck validation.
    pub fn scroll(&self, elapsed: Duration) -> (f32, f32) {
        let speed = |axis: f32| {
            axis.signum()
                * ((axis.abs() - CONFIG.deadzone) / (1. - CONFIG.deadzone)).max(0.)
                * 720.
                * elapsed.as_secs_f32().min(0.05)
        };
        self.owner
            .and_then(|id| self.pads.get(&id))
            .map_or((0., 0.), |p| (speed(p.scroll_x), speed(p.scroll_y)))
    }
    pub fn suspend(&mut self) {
        self.owner = None;
        self.released = None;
        for pad in self.pads.values_mut() {
            pad.held = None;
            pad.shadowed = false;
            // Only what is held now must be released first; an idle pad keeps
            // its next press.
            pad.blocked |= !pad.neutral();
        }
    }
    pub fn repeat(&mut self, now: Duration) -> Option<Action> {
        self.pads.get_mut(&self.owner?)?.sample(now)
    }
}
/// Time since the Unix epoch. gilrs stamps the events it rebuilds after a kernel
/// buffer overflow with the epoch itself; those count as emitted `now`.
fn event_time(time: std::time::SystemTime, now: std::time::SystemTime) -> Duration {
    let since = |t: std::time::SystemTime| t.duration_since(std::time::UNIX_EPOCH).ok();
    since(time)
        .filter(|at| !at.is_zero())
        .or_else(|| since(now))
        .unwrap_or_default()
}
/// USB vendor and product.
type DeviceId = (u16, u16);
/// The pad Steam Input creates for each controller it manages.
const STEAM_VIRTUAL_PAD: DeviceId = (0x28de, 0x11ff);

/// SDL's device filter, which Steam uses to hide the controllers it already
/// mirrors (spec 125, R2). gilrs does not read it.
#[derive(Debug, Default, PartialEq, Eq)]
struct IgnoreList {
    ignored: Vec<DeviceId>,
    except: Vec<DeviceId>,
}
impl IgnoreList {
    fn from_env(var: &dyn Fn(&str) -> Option<String>) -> Self {
        let list = |name| var(name).map_or_else(Vec::new, |value| parse_devices(&value));
        Self {
            ignored: list("SDL_GAMECONTROLLER_IGNORE_DEVICES"),
            except: list("SDL_GAMECONTROLLER_IGNORE_DEVICES_EXCEPT"),
        }
    }
    /// As in SDL, a non-empty exception list replaces the ignore list.
    fn hides(&self, device: DeviceId) -> bool {
        device != STEAM_VIRTUAL_PAD
            && if self.except.is_empty() {
                self.ignored.contains(&device)
            } else {
                !self.except.contains(&device)
            }
    }
}
/// Parses `0xAAAA/0xBBBB,0xCCCC/0xDDDD`. SDL's `@file` form is not supported.
fn parse_devices(value: &str) -> Vec<DeviceId> {
    let hex = |s: &str| {
        let s = s.trim();
        let digits = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X"));
        u16::from_str_radix(digits.unwrap_or(s), 16).ok()
    };
    value
        .split(',')
        .filter_map(|pair| {
            let (vendor, product) = pair.split_once('/')?;
            Some((hex(vendor)?, hex(product)?))
        })
        .collect()
}
fn device_id(pad: &gilrs::Gamepad<'_>) -> Option<DeviceId> {
    Some((pad.vendor_id()?, pad.product_id()?))
}
/// Whether another, virtual pad already stands in for this one.
fn replaced(gilrs: &Gilrs, ignore: &IgnoreList, id: gilrs::GamepadId) -> bool {
    device_id(&gilrs.gamepad(id)).is_some_and(|device| ignore.hides(device))
        && gilrs
            .gamepads()
            .any(|(_, pad)| device_id(&pad) == Some(STEAM_VIRTUAL_PAD))
}
/// Retained by the main loop. Failing to open devices leaves keyboard navigation usable.
pub struct Gamepads {
    gilrs: Option<Gilrs>,
    ignore: IgnoreList,
    mapper: Mapper,
    epoch: std::time::Instant,
    last_poll: Duration,
}
impl Gamepads {
    pub fn new() -> Self {
        let gilrs = match gilrs::GilrsBuilder::new()
            .with_force_feedback(false)
            .build()
        {
            Ok(g) => Some(g),
            Err(e) => {
                tracing::warn!(error=%e,"controller backend unavailable");
                None
            }
        };
        let ignore = IgnoreList::from_env(&|name| std::env::var(name).ok());
        if let Some(g) = &gilrs {
            for (id, pad) in g.gamepads() {
                tracing::info!(
                    name = pad.name(),
                    vendor = pad.vendor_id(),
                    product = pad.product_id(),
                    replaced = replaced(g, &ignore, id),
                    "controller found"
                );
            }
        }
        Self {
            gilrs,
            ignore,
            mapper: Mapper::default(),
            epoch: std::time::Instant::now(),
            last_poll: Duration::ZERO,
        }
    }
    pub fn poll(&mut self, active: bool) -> (Vec<Action>, Vec<bool>, (f32, f32)) {
        let now = self.epoch.elapsed();
        if !active {
            self.mapper.suspend();
        }
        let mut actions = vec![];
        let mut connections = vec![];
        if let Some(g) = &mut self.gilrs {
            while let Some(event) = g.next_event() {
                if replaced(g, &self.ignore, event.id) {
                    // Also releases what it held before its virtual copy appeared.
                    self.mapper.forget(event.id.into());
                    continue;
                }
                match event.event {
                    EventType::Connected => connections.push(true),
                    EventType::Disconnected => connections.push(false),
                    _ => {}
                }
                let at = event_time(event.time, std::time::SystemTime::now());
                if let Some(a) = self
                    .mapper
                    .event_at(event.id.into(), event.event.into(), at, now)
                    && active
                {
                    actions.push(a);
                }
            }
        }
        if active {
            actions.extend(self.mapper.repeat(now));
        } else {
            self.mapper.suspend();
        }
        let scroll = if active {
            self.mapper.scroll(now.saturating_sub(self.last_poll))
        } else {
            (0., 0.)
        };
        self.last_poll = now;
        (actions, connections, scroll)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stick_deadzone_direction_repeat_and_neutral() {
        let mut p = Pad {
            x: CONFIG.deadzone - 0.01,
            ..Default::default()
        };
        assert_eq!(p.sample(Duration::ZERO), None);
        p.x = 0.8;
        assert_eq!(p.sample(Duration::ZERO), Some(Action::Right));
        assert_eq!(p.sample(CONFIG.delay - Duration::from_millis(1)), None);
        assert_eq!(p.sample(CONFIG.delay), Some(Action::Right));
        assert_eq!(
            p.sample(CONFIG.delay + CONFIG.rate - Duration::from_millis(1)),
            None
        );
        assert_eq!(p.sample(CONFIG.delay + CONFIG.rate), Some(Action::Right));
        p.x = 0.;
        assert_eq!(p.sample(CONFIG.delay + CONFIG.rate), None);
        p.y = -0.9;
        assert_eq!(p.sample(CONFIG.delay + CONFIG.rate), Some(Action::Down));
    }
    #[test]
    fn mapper_axes_disconnect_and_focus_loss_require_neutral() {
        let mut mapper = Mapper::default();
        assert_eq!(
            mapper.event(7, Signal::Axis(Axis::LeftStickX, 0.1), Duration::ZERO),
            None
        );
        assert_eq!(
            mapper.event(7, Signal::Axis(Axis::LeftStickX, 0.8), Duration::ZERO),
            Some(Action::Right)
        );
        mapper.suspend();
        assert!(mapper.repeat(CONFIG.delay).is_none());
        assert_eq!(
            mapper.event(7, Signal::Button(Button::South, true), CONFIG.delay),
            None
        );
        mapper.event(7, Signal::Axis(Axis::LeftStickX, 0.), CONFIG.delay);
        assert!(mapper.repeat(CONFIG.delay).is_none());
        mapper.event(7, Signal::Button(Button::South, false), CONFIG.delay);
        assert_eq!(
            mapper.event(7, Signal::Button(Button::South, true), CONFIG.delay),
            Some(Action::Confirm)
        );
        mapper.event(7, Signal::Disconnected, CONFIG.delay);
        mapper.event(7, Signal::Connected, CONFIG.delay);
        assert_eq!(
            mapper.event(7, Signal::Axis(Axis::LeftStickY, 1.), CONFIG.delay),
            None
        );
        mapper.event(7, Signal::Axis(Axis::LeftStickY, 0.), CONFIG.delay);
        assert_eq!(
            mapper.event(7, Signal::Axis(Axis::LeftStickY, 1.), CONFIG.delay),
            Some(Action::Up)
        );
        assert_eq!(
            mapper.event(8, Signal::Axis(Axis::RightStickY, 1.), CONFIG.delay),
            None
        );
    }
    #[test]
    fn right_stick_is_continuous_proportional_and_requires_neutral_after_suspend() {
        let mut m = Mapper::default();
        m.event(0, Signal::Axis(Axis::RightStickY, -0.1), Duration::ZERO);
        assert_eq!(m.scroll(CONFIG.poll), (0., 0.));
        assert_eq!(
            m.event(0, Signal::Axis(Axis::RightStickY, -0.6), Duration::ZERO),
            None
        );
        let slow = m.scroll(CONFIG.poll).1;
        m.event(0, Signal::Axis(Axis::RightStickY, -1.), Duration::ZERO);
        let fast = m.scroll(CONFIG.poll).1;
        assert!(slow > 0. && fast > slow);
        assert!(m.repeat(CONFIG.delay).is_none());
        m.event(0, Signal::Axis(Axis::LeftStickX, 1.), Duration::ZERO);
        assert_eq!(
            m.event(0, Signal::Axis(Axis::RightStickY, -1.), CONFIG.delay),
            None
        );
        assert_eq!(m.repeat(CONFIG.delay), Some(Action::Right));
        m.event(0, Signal::Axis(Axis::LeftStickX, 0.), CONFIG.delay);
        m.suspend();
        assert_eq!(m.scroll(CONFIG.poll), (0., 0.));
        m.event(0, Signal::Button(Button::South, false), Duration::ZERO);
        assert_eq!(
            m.scroll(CONFIG.poll),
            (0., 0.),
            "held right stick cannot re-arm on another neutral input"
        );
        m.event(0, Signal::Axis(Axis::RightStickY, 0.), Duration::ZERO);
        m.event(0, Signal::Axis(Axis::RightStickX, 1.), Duration::ZERO);
        assert!(m.scroll(CONFIG.poll).0 > 0.);
        m.event(0, Signal::Disconnected, Duration::ZERO);
        assert_eq!(m.scroll(CONFIG.poll), (0., 0.));
        m.event(0, Signal::Connected, Duration::ZERO);
        m.event(0, Signal::Axis(Axis::RightStickY, 1.), Duration::ZERO);
        assert_eq!(m.scroll(CONFIG.poll), (0., 0.));
        m.event(0, Signal::Axis(Axis::RightStickY, 0.), Duration::ZERO);
        m.event(0, Signal::Axis(Axis::RightStickY, f32::NAN), Duration::ZERO);
        assert_eq!(m.scroll(CONFIG.poll), (0., 0.));
        m.event(0, Signal::Axis(Axis::RightStickY, 1.), Duration::ZERO);
        assert!(m.scroll(CONFIG.poll).1 < 0.);
    }
    #[test]
    fn category_hold_delays_repeats_and_release_or_suspend_stops() {
        for (button, action) in [
            (Button::LeftTrigger2, Action::PreviousCategory),
            (Button::RightTrigger2, Action::NextCategory),
        ] {
            let mut mapper = Mapper::default();
            assert_eq!(
                mapper.event(0, Signal::Button(button, true), Duration::ZERO),
                Some(action)
            );
            assert!(mapper.repeat(Duration::from_millis(499)).is_none());
            assert_eq!(mapper.repeat(Duration::from_millis(500)), Some(action));
            assert!(mapper.repeat(Duration::from_millis(599)).is_none());
            assert_eq!(mapper.repeat(Duration::from_millis(600)), Some(action));
            mapper.event(0, Signal::Button(button, false), Duration::from_millis(650));
            assert!(mapper.repeat(Duration::from_secs(1)).is_none());
            mapper.event(0, Signal::Button(button, true), Duration::from_secs(1));
            mapper.suspend();
            assert!(mapper.repeat(Duration::from_secs(2)).is_none());
        }
    }
    #[test]
    fn missing_gamepad_backend_is_idle() {
        let mut devices = Gamepads {
            gilrs: None,
            ignore: IgnoreList::default(),
            mapper: Mapper::default(),
            epoch: std::time::Instant::now(),
            last_poll: Duration::ZERO,
        };
        assert_eq!(devices.poll(true), (vec![], vec![], (0., 0.)));
        assert_eq!(devices.poll(false), (vec![], vec![], (0., 0.)));
        assert!(matches!(
            Signal::from(EventType::Connected),
            Signal::Connected
        ));
        assert!(matches!(
            Signal::from(EventType::Disconnected),
            Signal::Disconnected
        ));
    }
    #[test]
    fn select_is_edge_triggered_and_never_repeats() {
        let mut mapper = Mapper::default();
        assert_eq!(Action::from_code(13), Some(Action::ToggleView));
        for _ in 0..3 {
            assert_eq!(
                mapper.event(0, Signal::Button(Button::Select, true), Duration::ZERO),
                Some(Action::ToggleView)
            );
            assert_eq!(
                mapper.event(0, Signal::Button(Button::Select, true), CONFIG.delay),
                None
            );
            assert!(mapper.repeat(Duration::from_secs(10)).is_none());
            assert_eq!(mapper.event(0, Signal::Ignore, CONFIG.delay), None);
            assert_eq!(
                mapper.event(0, Signal::Button(Button::Select, false), CONFIG.delay),
                None
            );
        }
        mapper.event(0, Signal::Button(Button::Select, true), CONFIG.delay);
        mapper.suspend();
        assert_eq!(
            mapper.event(0, Signal::Button(Button::Select, true), CONFIG.delay),
            None
        );
        mapper.event(0, Signal::Button(Button::Select, false), CONFIG.delay);
        assert_eq!(
            mapper.event(0, Signal::Button(Button::Select, true), CONFIG.delay),
            Some(Action::ToggleView)
        );
    }
    #[test]
    fn buttons_map_once_and_hotplug_clears_hold() {
        let mut m = Mapper::default();
        for (b, a) in [
            (Button::South, Action::Confirm),
            (Button::East, Action::Back),
            (Button::West, Action::X),
            (Button::North, Action::Y),
            (Button::LeftTrigger, Action::PreviousTab),
            (Button::RightTrigger, Action::NextTab),
            (Button::LeftTrigger2, Action::PreviousCategory),
            (Button::RightTrigger2, Action::NextCategory),
            (Button::Start, Action::Menu),
        ] {
            assert_eq!(m.event(0, Signal::Button(b, true), Duration::ZERO), Some(a));
            assert_eq!(m.event(0, Signal::Button(b, false), Duration::ZERO), None);
            assert_eq!(m.event(0, Signal::Ignore, Duration::ZERO), None);
        }
        assert_eq!(
            m.event(0, Signal::Button(Button::DPadDown, true), Duration::ZERO),
            Some(Action::Down)
        );
        assert_eq!(m.repeat(CONFIG.delay), Some(Action::Down));
        m.event(0, Signal::Disconnected, CONFIG.delay);
        assert!(m.repeat(CONFIG.delay + CONFIG.rate).is_none());
        m.event(0, Signal::Connected, CONFIG.delay + CONFIG.rate);
        assert!(m.repeat(CONFIG.delay + CONFIG.rate).is_none());
    }
    const MS: fn(u64) -> Duration = Duration::from_millis;
    /// One event per entry: pad, button, down, milliseconds.
    fn replay(m: &mut Mapper, events: &[(usize, Button, bool, u64)]) -> Vec<Action> {
        // Event times are wall-clock; the poll that reads them is a single instant.
        let base = Duration::from_secs(1_700_000_000);
        events
            .iter()
            .filter_map(|&(id, b, down, at)| {
                m.event_at(id, Signal::Button(b, down), base + MS(at), MS(at))
            })
            .collect()
    }
    /// Spec 125, R1: the physical pad and its virtual copy act once.
    #[test]
    fn a_mirrored_press_acts_once_whatever_order_it_is_read_in() {
        for (button, action) in [
            (Button::East, Action::Back),
            (Button::RightTrigger, Action::NextTab),
            (Button::DPadRight, Action::Right),
            (Button::RightTrigger2, Action::NextCategory),
        ] {
            let interleaved = [
                (0, button, true, 0),
                (1, button, true, 8),
                (0, button, false, 80),
                (1, button, false, 88),
                (1, button, true, 180),
                (0, button, true, 188),
                (1, button, false, 260),
                (0, button, false, 268),
            ];
            // A slow frame: gilrs drains one device completely, then the other.
            let mut physical_first = interleaved;
            physical_first.sort_by_key(|e| (e.3 / 170, e.0));
            let mut virtual_first = interleaved;
            virtual_first.sort_by_key(|e| (e.3 / 170, 1 - e.0));
            for events in [interleaved, physical_first, virtual_first] {
                assert_eq!(
                    replay(&mut Mapper::default(), &events),
                    vec![action, action],
                    "two presses of {button:?}"
                );
            }
        }
    }
    #[test]
    fn a_batch_of_two_presses_is_not_doubled_by_its_copy() {
        let b = Button::RightTrigger;
        let taps = |id, lag: u64| {
            [(true, 0), (false, 50), (true, 130), (false, 180)]
                .map(|(down, at)| (id, b, down, at + lag))
        };
        let mut m = Mapper::default();
        let mut actions = replay(&mut m, &taps(0, 0));
        actions.extend(replay(&mut m, &taps(1, 8)));
        assert_eq!(actions, vec![Action::NextTab; 2]);
    }
    #[test]
    fn a_mirrored_hold_repeats_and_scrolls_once() {
        let mut m = Mapper::default();
        assert_eq!(
            m.event(0, Signal::Axis(Axis::LeftStickX, 0.8), MS(0)),
            Some(Action::Right)
        );
        assert_eq!(m.event(1, Signal::Axis(Axis::LeftStickX, 0.8), MS(8)), None);
        assert_eq!(m.repeat(CONFIG.delay), Some(Action::Right));
        assert_eq!(m.repeat(CONFIG.delay + MS(8)), None);
        m.event(0, Signal::Axis(Axis::LeftStickX, 0.), MS(400));
        assert_eq!(m.repeat(MS(900)), None, "the late copy never takes over");
        m.event(1, Signal::Axis(Axis::LeftStickX, 0.), MS(901));

        let mut single = Mapper::default();
        single.event(0, Signal::Axis(Axis::RightStickY, -1.), MS(0));
        let mut m = Mapper::default();
        m.event(0, Signal::Axis(Axis::RightStickY, -1.), MS(0));
        m.event(1, Signal::Axis(Axis::RightStickY, -1.), MS(8));
        assert_eq!(m.scroll(CONFIG.poll), single.scroll(CONFIG.poll));
    }
    #[test]
    fn another_controller_takes_over_once_the_first_is_released_or_unplugged() {
        let (a, b) = (Button::South, Button::East);
        let mut m = Mapper::default();
        assert_eq!(
            replay(
                &mut m,
                &[(0, a, true, 0), (0, a, false, 50), (1, b, true, 200)]
            ),
            vec![Action::Confirm, Action::Back]
        );
        // Pad 1 disappears while still holding B.
        m.event(1, Signal::Disconnected, MS(250));
        assert_eq!(replay(&mut m, &[(0, a, true, 260)]), vec![Action::Confirm]);
        // The wall clock moving back an hour cannot lock a pad out.
        let mut m = Mapper::default();
        m.event(0, Signal::Button(a, true), Duration::from_secs(7200));
        m.event(0, Signal::Button(a, false), Duration::from_secs(7200));
        assert_eq!(
            m.event(1, Signal::Button(b, true), Duration::from_secs(3600)),
            Some(Action::Back)
        );
    }
    #[test]
    fn a_held_button_without_an_action_never_locks_out_other_pads() {
        for idle in [Button::Unknown, Button::LeftThumb, Button::Mode] {
            let mut m = Mapper::default();
            assert_eq!(
                replay(
                    &mut m,
                    &[
                        (0, idle, true, 0),
                        (1, Button::East, true, 500),
                        (1, Button::East, false, 550),
                        (0, Button::South, true, 900),
                    ]
                ),
                vec![Action::Back, Action::Confirm],
                "{idle:?} rests on pad 0"
            );
        }
    }
    #[test]
    fn suspending_keeps_the_next_press_of_idle_pads_only() {
        let mut m = Mapper::default();
        replay(
            &mut m,
            &[
                (0, Button::South, true, 0),
                (0, Button::South, false, 50),
                (1, Button::East, true, 200),
            ],
        );
        // Every poll suspends while a game runs.
        m.suspend();
        m.suspend();
        assert_eq!(
            replay(
                &mut m,
                &[(1, Button::South, true, 900), (0, Button::East, true, 1000)]
            ),
            vec![Action::Back],
            "pad 1 still holds B, pad 0 was idle"
        );
    }
    #[test]
    fn events_without_a_timestamp_count_as_current() {
        let epoch = std::time::UNIX_EPOCH;
        let (at, now) = (epoch + MS(5), epoch + MS(9));
        assert_eq!(event_time(at, now), MS(5));
        assert_eq!(event_time(epoch, now), MS(9));
    }
    /// Spec 125, R2: SDL's documented list format and precedence.
    #[test]
    fn sdl_ignore_lists_hide_physical_pads_but_never_the_virtual_one() {
        const DUALSHOCK: DeviceId = (0x054c, 0x09cc);
        const OTHER: DeviceId = (0x2dc8, 0x3106);
        let list = |ignored: Option<&str>, except: Option<&str>| {
            IgnoreList::from_env(&|name| {
                match name {
                    "SDL_GAMECONTROLLER_IGNORE_DEVICES" => ignored,
                    "SDL_GAMECONTROLLER_IGNORE_DEVICES_EXCEPT" => except,
                    _ => None,
                }
                .map(Into::into)
            })
        };
        assert!(!list(None, None).hides(DUALSHOCK));
        let ignored = list(Some("0x054C/0x09cc, junk,0x28de/0x11ff,0x1/zz"), None);
        assert_eq!(ignored.ignored, vec![DUALSHOCK, STEAM_VIRTUAL_PAD]);
        assert!(ignored.hides(DUALSHOCK));
        assert!(!ignored.hides(OTHER));
        assert!(!ignored.hides(STEAM_VIRTUAL_PAD));
        let except = list(Some("0x2dc8/0x3106"), Some("0x2dc8/0x3106"));
        assert!(except.hides(DUALSHOCK));
        assert!(!except.hides(OTHER));
        assert!(!except.hides(STEAM_VIRTUAL_PAD));
    }
}
