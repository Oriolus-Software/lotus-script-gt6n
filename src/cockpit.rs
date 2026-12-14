//! Führerstand A und Heckfahrschalter. Schlüssel liegt in genau einem der beiden Schlösser.

use lotus_extra::bb_system::{
    BBCombinedController, CombinedController, CombinedControllerMode, StdCombinedProperties,
    basic::{
        BBSimple, BackBone, BackBoneReset, BackBoneResetInputOutput, BackBoneResetType, ModuleInit,
        ModuleOnAction, ModuleTick,
    },
    cockpit::{
        BBButton, BBLatchingPushButton, BBStepSwitch, BBToken, Button, ButtonBehaviour,
        LatchingPushButton, StepSwitch, StepSwitchInputSet, StepSwitchSpringLoaded, StepSwitchStep,
        Token, TokenPosition,
    },
    cockpit_enhanced::IndicatorSwitchState,
};
use lotus_extra::input::{InputEvent, filter_action_event};
use lotus_script::{action::ActionEvent, input::ActionStateKind, var::set_var};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum KeySlot {
    #[default]
    Front,
    Rear,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Richtungswender {
    #[default]
    O,
    I,
    V,
    R,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Momentary {
    Down,
    #[default]
    Center,
    Up,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Aussenlicht {
    #[default]
    Off,
    Stand,
    Abblend,
    Fern,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RearDrive {
    Drive,
    Neutral,
    #[default]
    Brake,
    MaxBrake,
}

pub struct Cockpit {
    key: Token<KeySlot>,
    schloss_front: Button,
    schloss_rear: Button,
    richtungswender: StepSwitch<Richtungswender>,
    sollwertgeber: CombinedController<CombinedControllerMode>,
    rear_drive: StepSwitch<RearDrive>,
    pantograph: StepSwitch<Momentary>,
    hauptschalter: StepSwitch<Momentary>,
    ks_block: Button,
    federspeicher_release: LatchingPushButton,
    mg_brake: Button,
    aussenlicht: StepSwitch<Aussenlicht>,
    blinker: StepSwitch<IndicatorSwitchState>,
    blinker_rear: StepSwitch<IndicatorSwitchState>,
    warnblinker: LatchingPushButton,
    innenlicht: Button,
    fstbel: StepSwitch<i8>,
    bell: Button,
    bell_rear: Button,
    lamp_test: Button,
}

impl Default for Cockpit {
    fn default() -> Self {
        Self {
            key: Token::default()
                .add_position(
                    TokenPosition::new(KeySlot::Front)
                        .with_input_activate(InputEvent::new("InsertKey_Reverser", 0))
                        .with_input_deactivate(InputEvent::new("Key_Reverser_R", 0))
                        .with_visibility("Schluessel_A_RW")
                        .with_sound_activate("Snd_CP_A_KeyIn")
                        .with_sound_deactivate("Snd_CP_A_KeyOut"),
                )
                .add_position(
                    TokenPosition::new(KeySlot::Rear)
                        .with_input_activate(InputEvent::new("InsertKey_Reverser", 1))
                        .with_input_deactivate(InputEvent::new("Key_Reverser_R", 1))
                        .with_visibility("Schluessel_H")
                        .with_sound_activate("Snd_CP_B_KeyIn")
                        .with_sound_deactivate("Snd_CP_B_KeyOut"),
                ),
            schloss_front: Button::new(ButtonBehaviour::OnOff)
                .with_position_var(("Schluessel_A_RW_turned", 1.0))
                .with_sound_press("Snd_CP_A_Reverser")
                .with_sound_release("Snd_CP_A_Reverser")
                .with_input_set_on(InputEvent::new("Key_Reverser_L", 0))
                .with_input_set_off(InputEvent::new("Key_Reverser_R", 0)),
            schloss_rear: Button::new(ButtonBehaviour::OnOff)
                .with_position_var(("Schluessel_H_turned", 1.0))
                .with_sound_press("Snd_CP_B_Switch")
                .with_sound_release("Snd_CP_B_Switch")
                .with_input_set_on(InputEvent::new("Key_Reverser_L", 1))
                .with_input_set_off(InputEvent::new("Key_Reverser_R", 1)),
            richtungswender: StepSwitch::default()
                .add_step(notch(
                    Richtungswender::O,
                    "A_CP_Richtungswender",
                    0.0,
                    "Snd_CP_A_Reverser",
                ))
                .add_step(notch(
                    Richtungswender::I,
                    "A_CP_Richtungswender",
                    29.0,
                    "Snd_CP_A_Reverser",
                ))
                .add_step(notch(
                    Richtungswender::V,
                    "A_CP_Richtungswender",
                    58.0,
                    "Snd_CP_A_Reverser",
                ))
                .add_step(notch(
                    Richtungswender::R,
                    "A_CP_Richtungswender",
                    135.0,
                    "Snd_CP_A_Reverser",
                ))
                .with_input_plus(InputEvent::new("ReverserPlus", 0))
                .with_input_minus(InputEvent::new("ReverserMinus", 0))
                .add_input_set(set_step("Reverser0", 0, Richtungswender::O))
                .add_input_set(set_step("ReverserI", 0, Richtungswender::I))
                .add_input_set(set_step("ReverserV", 0, Richtungswender::V))
                .add_input_set(set_step("ReverserR", 0, Richtungswender::R)),
            sollwertgeber: CombinedController::std_combined(
                StdCombinedProperties::gt6n(0)
                    .with_position_var("A_CP_Sollwertgeber")
                    .with_sounds(
                        "Snd_CP_A_SWG_NotchOther",
                        "Snd_CP_A_SWG_End",
                        "Snd_CP_A_SWG_NotchNeutral",
                    ),
            ),
            rear_drive: StepSwitch::default()
                .add_step(notch_spring(
                    RearDrive::Drive,
                    "B_CP_SW_Fahren",
                    1.0,
                    "Snd_CP_B_Switch",
                    StepSwitchSpringLoaded::On(1),
                ))
                .add_step(notch(
                    RearDrive::Neutral,
                    "B_CP_SW_Fahren",
                    0.0,
                    "Snd_CP_B_Switch",
                ))
                .add_step(notch(
                    RearDrive::Brake,
                    "B_CP_SW_Fahren",
                    -1.0,
                    "Snd_CP_B_Switch",
                ))
                .add_step(notch(
                    RearDrive::MaxBrake,
                    "B_CP_SW_Fahren",
                    -2.0,
                    "Snd_CP_B_Switch",
                ))
                .with_input_minus(InputEvent::new("ThrottleLeaverPlus", 1))
                .with_input_plus(InputEvent::new("ThrottleLeaverMinus", 1))
                .add_input_set(set_step("Throttle", 1, RearDrive::Drive))
                .add_input_set(set_step("Neutral", 1, RearDrive::Neutral))
                .add_input_set(set_step("Brake", 1, RearDrive::Brake))
                .add_input_set(set_step("MaxBrake", 1, RearDrive::MaxBrake)),
            pantograph: momentary(
                "A_CP_SW_Pantograph",
                "PantographDn",
                "PantographUp",
                "Snd_CP_A_RotBtnOn",
                "Snd_CP_A_RotBtnOff",
            ),
            hauptschalter: momentary(
                "A_CP_SW_Hauptschalter",
                "HighVoltageMainSwitchOff",
                "HighVoltageMainSwitchOn",
                "Snd_CP_A_RotBtnOn",
                "Snd_CP_A_RotBtnOff",
            ),
            ks_block: Button::new(ButtonBehaviour::OnOff)
                .with_position_var(("A_CP_KS_HS1_Antrieb", 1.0))
                .with_sound_press("Snd_CP_A_Switch")
                .with_sound_release("Snd_CP_A_Switch")
                .with_input(InputEvent::new("KS_HS1_Antrieb_Toggle", 0)),
            federspeicher_release: LatchingPushButton::default()
                .with_position_var("A_CP_TS_Fsp")
                .with_sound_press("Snd_CP_A_BtnDn")
                .with_sound_release("Snd_CP_A_BtnUp")
                .with_input(InputEvent::new("FspDeactiveToggle", 0)),
            mg_brake: Button::new(ButtonBehaviour::SpringLoaded)
                .with_position_var(("A_CP_TS_MgBremse", 1.0))
                .with_sound_press("Snd_CP_A_BtnDn")
                .with_sound_release("Snd_CP_A_BtnUp")
                .with_input(InputEvent::new("RailBrake", 0)),
            aussenlicht: StepSwitch::default()
                .add_step(notch(
                    Aussenlicht::Off,
                    "A_CP_SW_Aussenbel",
                    0.0,
                    "Snd_CP_A_Switch",
                ))
                .add_step(notch(
                    Aussenlicht::Stand,
                    "A_CP_SW_Aussenbel",
                    1.0,
                    "Snd_CP_A_Switch",
                ))
                .add_step(notch(
                    Aussenlicht::Abblend,
                    "A_CP_SW_Aussenbel",
                    2.0,
                    "Snd_CP_A_Switch",
                ))
                .add_step(notch(
                    Aussenlicht::Fern,
                    "A_CP_SW_Aussenbel",
                    3.0,
                    "Snd_CP_A_Switch",
                ))
                .with_input_plus(InputEvent::new("FrontLightPlus", 0))
                .with_input_minus(InputEvent::new("FrontLightMinus", 0))
                .add_input_set(set_step("FrontLightOff", 0, Aussenlicht::Off))
                .add_input_set(set_step("FrontLightPark", 0, Aussenlicht::Stand))
                .add_input_set(set_step("FrontLightDim", 0, Aussenlicht::Abblend))
                .add_input_set(set_step("FrontLightFull", 0, Aussenlicht::Fern)),
            blinker: blinker_switch(0),
            blinker_rear: blinker_switch(1),
            warnblinker: LatchingPushButton::default()
                .with_position_var("A_CP_TS_Warnblinker")
                .with_sound_press("Snd_CP_A_BtnDn")
                .with_sound_release("Snd_CP_A_BtnUp")
                .with_input(InputEvent::new("IndicatorWarn", 0)),
            innenlicht: Button::new(ButtonBehaviour::OnOff)
                .with_position_var(("A_CP_SW_Innenbel", 1.0))
                .with_sound_press("Snd_CP_A_Switch")
                .with_sound_release("Snd_CP_A_Switch")
                .with_input(InputEvent::new("CabinLightToggle", 0)),
            fstbel: StepSwitch::default()
                .add_step(notch(0, "A_CP_SW_Fstbel", 0.0, "Snd_CP_A_Switch"))
                .add_step(notch(1, "A_CP_SW_Fstbel", 1.0, "Snd_CP_A_Switch"))
                .add_step(notch(2, "A_CP_SW_Fstbel", 2.0, "Snd_CP_A_Switch"))
                .with_input_plus(InputEvent::new("CockpitLightPlus", 0))
                .with_input_minus(InputEvent::new("CockpitLightMinus", 0)),
            bell: hold_button(
                "Bell1",
                0,
                "A_CP_TS_Klingel",
                "Snd_CP_A_BtnDn",
                "Snd_CP_A_BtnUp",
            ),
            bell_rear: hold_button(
                "Bell1",
                1,
                "B_CP_TS_Klingel",
                "Snd_CP_B_BtnDn",
                "Snd_CP_B_BtnUp",
            ),
            lamp_test: hold_button(
                "Lightcheck",
                0,
                "A_CP_TS_Lampentest",
                "Snd_CP_A_BtnDn",
                "Snd_CP_A_BtnUp",
            ),
        }
    }
}

fn notch<T>(value: T, var: &str, pos: f32, sound: &str) -> StepSwitchStep<T> {
    notch_spring(value, var, pos, sound, StepSwitchSpringLoaded::Off)
}

fn notch_spring<T>(
    value: T,
    var: &str,
    pos: f32,
    sound: &str,
    spring: StepSwitchSpringLoaded,
) -> StepSwitchStep<T> {
    StepSwitchStep::new(
        value,
        Button::new(ButtonBehaviour::OneWay)
            .with_position_var((var, pos))
            .with_sound_press(sound)
            .with_no_position_reset(),
        spring,
    )
}

fn set_step<T>(input: &str, cockpit: usize, step: T) -> StepSwitchInputSet<T> {
    StepSwitchInputSet {
        input: InputEvent::new(input, cockpit),
        step,
    }
}

fn momentary(
    var: &str,
    down: &str,
    up: &str,
    sound_press: &str,
    sound_release: &str,
) -> StepSwitch<Momentary> {
    StepSwitch::default()
        .add_step(notch_spring(
            Momentary::Down,
            var,
            -1.0,
            sound_press,
            StepSwitchSpringLoaded::On(1),
        ))
        .add_step(StepSwitchStep::new(
            Momentary::Center,
            Button::new(ButtonBehaviour::OneWay)
                .with_position_var((var, 0.0))
                .with_sound_press(sound_release)
                .with_no_position_reset(),
            StepSwitchSpringLoaded::Off,
        ))
        .add_step(notch_spring(
            Momentary::Up,
            var,
            1.0,
            sound_press,
            StepSwitchSpringLoaded::On(-1),
        ))
        .add_input_set(set_step(down, 0, Momentary::Down))
        .add_input_set(set_step(up, 0, Momentary::Up))
}

fn blinker_switch(cockpit: usize) -> StepSwitch<IndicatorSwitchState> {
    StepSwitch::default()
        .add_step(notch(
            IndicatorSwitchState::Left,
            blinker_var(cockpit),
            0.0,
            switch_sound(cockpit),
        ))
        .add_step(notch(
            IndicatorSwitchState::Off,
            blinker_var(cockpit),
            1.0,
            switch_sound(cockpit),
        ))
        .add_step(notch(
            IndicatorSwitchState::Right,
            blinker_var(cockpit),
            2.0,
            switch_sound(cockpit),
        ))
        .with_input_minus(InputEvent::new("IndicatorToLeft", cockpit))
        .with_input_plus(InputEvent::new("IndicatorToRight", cockpit))
        .add_input_set(set_step("IndicatorOff", cockpit, IndicatorSwitchState::Off))
}

fn blinker_var(cockpit: usize) -> &'static str {
    if cockpit == 0 {
        "A_CP_SW_Blinker"
    } else {
        "B_CP_SW_Blinker"
    }
}

fn switch_sound(cockpit: usize) -> &'static str {
    if cockpit == 0 {
        "Snd_CP_A_Switch"
    } else {
        "Snd_CP_B_Switch"
    }
}

fn hold_button(input: &str, cockpit: usize, var: &str, down: &str, up: &str) -> Button {
    Button::new(ButtonBehaviour::SpringLoaded)
        .with_position_var((var, 1.0))
        .with_sound_press(down)
        .with_sound_release(up)
        .with_input(InputEvent::new(input, cockpit))
}

#[derive(Default)]
pub struct BBCockpit {
    pub key: BBToken<KeySlot>,
    pub schloss_front: BBButton,
    pub schloss_rear: BBButton,
    pub richtungswender: BBStepSwitch<Richtungswender>,
    pub sollwertgeber: BBCombinedController<CombinedControllerMode>,
    pub rear_drive: BBStepSwitch<RearDrive>,
    pub pantograph: BBStepSwitch<Momentary>,
    pub hauptschalter: BBStepSwitch<Momentary>,
    pub ks_block: BBButton,
    pub federspeicher_release: BBLatchingPushButton,
    pub mg_brake: BBButton,
    pub aussenlicht: BBStepSwitch<Aussenlicht>,
    pub blinker: BBStepSwitch<IndicatorSwitchState>,
    pub blinker_rear: BBStepSwitch<IndicatorSwitchState>,
    pub warnblinker: BBLatchingPushButton,
    pub innenlicht: BBButton,
    pub fstbel: BBStepSwitch<i8>,
    pub bell: BBButton,
    pub bell_rear: BBButton,
    pub lamp_test: BBButton,
    pub panto_toggle: BBSimple<bool>,
    pub hs_toggle: BBSimple<bool>,
    bell_was_on: bool,
    idle_i: bool,
    idle_vr: bool,
    /// Fahrspannung liegt an (Bügel oben und Hauptschalter zu). Setzt das Interface.
    pub traction_voltage: bool,
}

impl ModuleInit<BBCockpit> for Cockpit {
    fn init(&self, backbone: &mut BBCockpit) {
        self.key.init(&mut backbone.key);
        backbone.key.value = Some(KeySlot::Front);
        set_var("Schluessel_A_RW", true);
        set_var("Schluessel_H", false);

        backbone.schloss_front.set_state(true);
        self.schloss_front.init(&mut backbone.schloss_front);
        self.schloss_rear.init(&mut backbone.schloss_rear);

        self.richtungswender.init(&mut backbone.richtungswender);
        self.sollwertgeber.init(&mut backbone.sollwertgeber);
        self.rear_drive.init(&mut backbone.rear_drive);
        self.pantograph.init(&mut backbone.pantograph);
        self.hauptschalter.init(&mut backbone.hauptschalter);
        self.ks_block.init(&mut backbone.ks_block);
        self.federspeicher_release
            .set_value(&mut backbone.federspeicher_release, true);
        self.federspeicher_release
            .init(&mut backbone.federspeicher_release);
        self.mg_brake.init(&mut backbone.mg_brake);
        self.aussenlicht.init(&mut backbone.aussenlicht);
        self.blinker.init(&mut backbone.blinker);
        self.blinker_rear.init(&mut backbone.blinker_rear);
        self.warnblinker.init(&mut backbone.warnblinker);
        self.innenlicht.init(&mut backbone.innenlicht);
        self.fstbel.init(&mut backbone.fstbel);
        self.bell.init(&mut backbone.bell);
        self.bell_rear.init(&mut backbone.bell_rear);
        self.lamp_test.init(&mut backbone.lamp_test);

        self.update_locks(backbone);
    }
}

impl ModuleTick<BBCockpit> for Cockpit {
    fn tick(&self, backbone: &mut BBCockpit) {
        self.update_locks(backbone);
        self.sollwertgeber.tick(&mut backbone.sollwertgeber);
        self.tick_bell(backbone);
        self.tick_idle(backbone);
    }
}

impl ModuleOnAction<BBCockpit> for Cockpit {
    fn on_action(&self, backbone: &mut BBCockpit, action: &ActionEvent) -> bool {
        self.update_locks(backbone);

        let mut handled = self
            .schloss_front
            .on_action(&mut backbone.schloss_front, action)
            || self
                .schloss_rear
                .on_action(&mut backbone.schloss_rear, action)
            || self.key.on_action(&mut backbone.key, action)
            || self
                .richtungswender
                .on_action(&mut backbone.richtungswender, action)
            || self
                .sollwertgeber
                .on_action(&mut backbone.sollwertgeber, action)
            || self.rear_drive.on_action(&mut backbone.rear_drive, action)
            || self.pantograph.on_action(&mut backbone.pantograph, action)
            || self
                .hauptschalter
                .on_action(&mut backbone.hauptschalter, action)
            || self.ks_block.on_action(&mut backbone.ks_block, action)
            || self
                .federspeicher_release
                .on_action(&mut backbone.federspeicher_release, action)
            || self.mg_brake.on_action(&mut backbone.mg_brake, action)
            || self
                .aussenlicht
                .on_action(&mut backbone.aussenlicht, action)
            || self.blinker.on_action(&mut backbone.blinker, action)
            || self
                .blinker_rear
                .on_action(&mut backbone.blinker_rear, action)
            || self
                .warnblinker
                .on_action(&mut backbone.warnblinker, action)
            || self.innenlicht.on_action(&mut backbone.innenlicht, action)
            || self.fstbel.on_action(&mut backbone.fstbel, action)
            || self.bell.on_action(&mut backbone.bell, action)
            || self.bell_rear.on_action(&mut backbone.bell_rear, action)
            || self.lamp_test.on_action(&mut backbone.lamp_test, action);

        if front_keyed(backbone) && just_pressed("PantographToggle", 0, action) {
            backbone.panto_toggle.set(true);
            handled = true;
        }
        if front_keyed(backbone) && just_pressed("HighVoltageMainSwitchToggle", 0, action) {
            backbone.hs_toggle.set(true);
            handled = true;
        }
        if front_keyed(backbone) && just_pressed("CockpitLightToggle", 0, action) {
            let next = if backbone.fstbel.state().get_state() >= 2 {
                0
            } else {
                2
            };
            self.fstbel.set_step(&mut backbone.fstbel, next);
            set_var("A_CP_SW_Fstbel", next as f32);
            handled = true;
        }

        handled
    }
}

impl BackBoneResetInputOutput for BBCockpit {
    fn reset(&mut self, reset_type: BackBoneResetType) {
        self.schloss_front.reset(reset_type);
        self.schloss_rear.reset(reset_type);
        self.richtungswender.reset(reset_type);
        self.sollwertgeber.reset(reset_type);
        self.rear_drive.reset(reset_type);
        self.pantograph.reset(reset_type);
        self.hauptschalter.reset(reset_type);
        self.ks_block.reset(reset_type);
        self.federspeicher_release.reset(reset_type);
        self.mg_brake.reset(reset_type);
        self.aussenlicht.reset(reset_type);
        self.blinker.reset(reset_type);
        self.blinker_rear.reset(reset_type);
        self.warnblinker.reset(reset_type);
        self.innenlicht.reset(reset_type);
        self.fstbel.reset(reset_type);
        self.bell.reset(reset_type);
        self.bell_rear.reset(reset_type);
        self.lamp_test.reset(reset_type);
        self.panto_toggle.reset();
        self.hs_toggle.reset();
    }
}

impl Cockpit {
    fn update_locks(&self, backbone: &mut BBCockpit) {
        let front_key = backbone.key.value == Some(KeySlot::Front);
        let rear_key = backbone.key.value == Some(KeySlot::Rear);
        let front = front_keyed(backbone);
        let rear = rear_keyed(backbone);
        let reverser = backbone.richtungswender.state().get_state();
        let in_drive = matches!(reverser, Richtungswender::V | Richtungswender::R);

        backbone.schloss_front.locked = !front_key || in_drive;
        backbone.schloss_rear.locked =
            !rear_key || backbone.rear_drive.state().get_state() != RearDrive::Brake;
        backbone.key.locked =
            backbone.schloss_front.state().get_state() || backbone.schloss_rear.state().get_state();

        backbone.richtungswender.locked = !front;
        backbone.sollwertgeber.locked = !(front && in_drive);
        backbone.rear_drive.locked = !rear;

        backbone.pantograph.locked = !front;
        backbone.hauptschalter.locked = !front;
        backbone.ks_block.locked = !front;
        backbone.federspeicher_release.locked = !front;
        backbone.mg_brake.locked = !front;
        backbone.aussenlicht.locked = !front;
        backbone.blinker.locked = !front;
        backbone.blinker_rear.locked = !rear;
        backbone.warnblinker.locked = !front;
        backbone.innenlicht.locked = !front;
        backbone.fstbel.locked = !front;
        backbone.lamp_test.locked = !front;
    }

    fn tick_bell(&self, backbone: &mut BBCockpit) {
        let on = backbone.bell.state().get_state() || backbone.bell_rear.state().get_state();
        if on != backbone.bell_was_on {
            if on {
                set_var("Snd_Klingel_Loop", 1);
            } else {
                set_var("Snd_Klingel_Loop", -1);
                set_var("Snd_Klingel_End", 1);
            }
            backbone.bell_was_on = on;
        }
    }

    fn tick_idle(&self, backbone: &mut BBCockpit) {
        let active = front_keyed(backbone) || rear_keyed(backbone);
        let driving = drive_command(backbone).0 != 0 && backbone.traction_voltage;
        edge_loop(&mut backbone.idle_i, active, "Snd_Cabin_IdleI");
        edge_loop(&mut backbone.idle_vr, driving, "Snd_Cabin_IdleVR");
    }
}

fn edge_loop(prev: &mut bool, current: bool, var: &str) {
    if *prev != current {
        set_var(var, current);
        *prev = current;
    }
}

fn just_pressed(name: &str, cockpit: usize, action: &ActionEvent) -> bool {
    filter_action_event(&InputEvent::new(name, cockpit), action)
        && action.state.kind == ActionStateKind::JustPressed
}

pub fn front_keyed(backbone: &BBCockpit) -> bool {
    backbone.key.value == Some(KeySlot::Front) && backbone.schloss_front.state().get_state()
}

pub fn rear_keyed(backbone: &BBCockpit) -> bool {
    backbone.key.value == Some(KeySlot::Rear) && backbone.schloss_rear.state().get_state()
}

/// IBIS-Versorgung. Im Pascal-Script ist der Führerstand ab Stellung I aktiv (`Richtungswender >= 1`).
pub fn ibis_supply(backbone: &BBCockpit) -> bool {
    backbone.richtungswender.state().get_state() != Richtungswender::O
}

impl Cockpit {
    /// Richtungswender setzen, ohne den Schaltsound. Die Animation schreibt die Positionsvariable direkt.
    pub fn set_reverser(&self, backbone: &mut BBCockpit, value: Richtungswender) {
        let anim = match value {
            Richtungswender::O => 0.0,
            Richtungswender::I => 29.0,
            Richtungswender::V => 58.0,
            Richtungswender::R => 135.0,
        };
        self.richtungswender
            .set_step(&mut backbone.richtungswender, value);
        set_var("A_CP_Richtungswender", anim);
    }
}

/// Richtung (−1 / 0 / +1) und Hebelwunsch (−1 Bremse … +1 Fahrt).
pub fn drive_command(backbone: &BBCockpit) -> (i8, f32) {
    if front_keyed(backbone) {
        let direction = match backbone.richtungswender.state().get_state() {
            Richtungswender::V => 1,
            Richtungswender::R => -1,
            Richtungswender::O | Richtungswender::I => 0,
        };
        let demand = if direction == 0 {
            0.0
        } else {
            backbone.sollwertgeber.position()
        };
        (direction, demand)
    } else if rear_keyed(backbone) {
        let demand = match backbone.rear_drive.state().get_state() {
            RearDrive::Drive => 0.5,
            RearDrive::Neutral => 0.0,
            RearDrive::Brake => -0.6,
            RearDrive::MaxBrake => -1.0,
        };
        (-1, demand)
    } else {
        (0, 0.0)
    }
}

/// Federspeicher liegt an, solange die Richtung 0 ist oder der Taster vorn auf Aus steht.
/// Am Heck löst das eingeschaltete Pult ihn in Fahrt.
pub fn spring_brake_applied(backbone: &BBCockpit) -> bool {
    let (direction, _) = drive_command(backbone);
    if direction == 0 {
        return true;
    }
    if rear_keyed(backbone) && !front_keyed(backbone) {
        return false;
    }
    !backbone.federspeicher_release.value().get_state()
}
