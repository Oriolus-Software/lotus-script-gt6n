use lotus_extra::bb_system::{
    DomainInterface, basic::BackBone, cockpit_enhanced::IndicatorSwitchState,
    lights::IndicatorState,
};
use lotus_extra::messages::std::LightSender;
use lotus_script::{message::MessageTarget, var::set_var};

use crate::cockpit::{Aussenlicht, drive_command, front_keyed, rear_keyed};
use crate::electric::POWER_AVAILABLE;
use crate::{Backbone, Modules};

pub struct Gt6nLightsInterface {
    sender: LightSender,
}

impl Default for Gt6nLightsInterface {
    fn default() -> Self {
        Self {
            sender: LightSender::new([MessageTarget::Broadcast {
                across_couplings: false,
                include_self: true,
            }]),
        }
    }
}

impl Gt6nLightsInterface {
    pub fn wire(&mut self, modules: &Modules, backbone: &mut Backbone, _traction_connected: bool) {
        let cockpit = &backbone.cockpit;
        let idx = *modules.electric.indices();
        let voltage = modules
            .electric
            .unit_voltage_normalized(&backbone.electric, idx.bus_24);
        let powered = voltage > POWER_AVAILABLE;
        let test = cockpit.lamp_test.state().get_state();

        let indicator = indicator_state(cockpit);
        modules
            .lights
            .tick_relay(&mut backbone.lights, indicator, voltage);
        let relay = backbone.lights.indicators.relay_state();

        if test {
            set_var("A_LM_BlinkerLinks", 1.0);
            set_var("A_LM_BlinkerRechts", 1.0);
            set_var("A_LM_Warnblinken", 1.0);
        } else {
            let warn = indicator == IndicatorState::Warning && relay && powered;
            set_var("A_LM_Warnblinken", if warn { 1.0 } else { 0.0 });
        }

        let lights = cockpit.aussenlicht.state().get_state();
        let stand = lights != Aussenlicht::Off;
        let abblend = matches!(lights, Aussenlicht::Abblend | Aussenlicht::Fern);
        let fern = lights == Aussenlicht::Fern;
        let (direction, demand) = drive_command(cockpit);
        let braking = demand < -0.02
            || backbone.brakes.spring.release_level() > 0.2
            || backbone.brakes.rail.bogie_active(0);
        let reverse = direction < 0;

        let lamps = idx.lamps;
        let electric = &modules.electric;
        let bb = &mut backbone.electric;
        let on = |lit: bool| powered && (lit || test);

        electric.set_lamp_input_bool(bb, lamps.stand, on(stand));
        electric.set_lamp_input_bool(bb, lamps.abblend, on(abblend && front_keyed(cockpit)));
        electric.set_lamp_input_bool(bb, lamps.fern, on(fern && front_keyed(cockpit)));
        electric.set_lamp_input_bool(bb, lamps.rueck, on(stand));
        electric.set_lamp_input_bool(bb, lamps.rueckfahr, on(reverse));
        electric.set_lamp_input_bool(bb, lamps.brems, on(braking));
        electric.set_lamp_input_bool(
            bb,
            lamps.blinker_l,
            on(relay && matches!(indicator, IndicatorState::Left | IndicatorState::Warning)),
        );
        electric.set_lamp_input_bool(
            bb,
            lamps.blinker_r,
            on(relay && matches!(indicator, IndicatorState::Right | IndicatorState::Warning)),
        );
        electric.set_lamp_input_bool(bb, lamps.innen, on(cockpit.innenlicht.state().get_state()));

        let cab = cockpit.fstbel.state().get_state();
        electric.set_lamp_input_bool(bb, lamps.fst_begleiter, on(cab >= 1));
        electric.set_lamp_input_bool(bb, lamps.fst_main, on(cab >= 2));
        electric.set_lamp_input_bool(bb, lamps.instrument, on(stand || cab >= 1));

        electric.set_lamp_input_bool(bb, lamps.lm_fern, on(fern || test));
        electric.set_lamp_input_bool(bb, lamps.lm_hs, on(_traction_connected || test));
        electric.set_lamp_input_bool(
            bb,
            lamps.lm_mg,
            on(backbone.brakes.rail.bogie_active(0) || test),
        );
        electric.set_lamp_input_bool(
            bb,
            lamps.lm_fsp,
            on(backbone.brakes.spring.release_level() > 0.2 || test),
        );

        let stand_level = if on(stand) { voltage } else { 0.0 };
        self.sender.send(stand_level);
    }
}

impl DomainInterface<Modules, Backbone> for Gt6nLightsInterface {
    fn wire(&mut self, modules: &Modules, backbone: &mut Backbone) {
        Gt6nLightsInterface::wire(self, modules, backbone, false);
    }
}

fn indicator_state(cockpit: &crate::cockpit::BBCockpit) -> IndicatorState {
    if cockpit.warnblinker.value().get_state() {
        return IndicatorState::Warning;
    }
    let switch = if rear_keyed(cockpit) && !front_keyed(cockpit) {
        // Heckpult sitzt entgegen der Wagenrichtung.
        match cockpit.blinker_rear.state().get_state() {
            IndicatorSwitchState::Left => IndicatorSwitchState::Right,
            IndicatorSwitchState::Right => IndicatorSwitchState::Left,
            IndicatorSwitchState::Off => IndicatorSwitchState::Off,
        }
    } else {
        cockpit.blinker.state().get_state()
    };
    switch.into()
}
