use lotus_extra::bb_system::{
    DomainInterface, basic::BackBone, cockpit_enhanced::IndicatorSwitchState,
    lights::IndicatorState,
};
use lotus_extra::messages::std::LightSender;
use lotus_script::message::MessageTarget;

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
        let light = |lit: bool| powered && lit;
        let lm = |lit: bool| powered && (lit || test);

        electric.set_lamp_input_bool(bb, lamps.stand, light(stand));
        electric.set_lamp_input_bool(bb, lamps.abblend, light(abblend && front_keyed(cockpit)));
        electric.set_lamp_input_bool(bb, lamps.fern, light(fern && front_keyed(cockpit)));
        electric.set_lamp_input_bool(bb, lamps.rueck, light(stand));
        electric.set_lamp_input_bool(bb, lamps.rueckfahr, light(reverse));
        electric.set_lamp_input_bool(bb, lamps.brems, light(braking));
        electric.set_lamp_input_bool(
            bb,
            lamps.blinker_l,
            light(relay && matches!(indicator, IndicatorState::Left | IndicatorState::Warning)),
        );
        electric.set_lamp_input_bool(
            bb,
            lamps.blinker_r,
            light(relay && matches!(indicator, IndicatorState::Right | IndicatorState::Warning)),
        );
        electric.set_lamp_input_bool(
            bb,
            lamps.innen,
            light(cockpit.innenlicht.state().get_state()),
        );

        let cab = cockpit.fstbel.state().get_state();
        electric.set_lamp_input_bool(bb, lamps.fst_begleiter, light(cab >= 1));
        electric.set_lamp_input_bool(bb, lamps.fst_main, light(cab >= 2));
        electric.set_lamp_input_bool(bb, lamps.instrument, light(stand || cab >= 1));

        electric.set_lamp_input_bool(bb, lamps.lm_fern, lm(fern));
        // Pascal: Leuchtmelder an, solange das Schütz offen ist.
        electric.set_lamp_input_bool(bb, lamps.lm_hs, lm(!_traction_connected));
        electric.set_lamp_input_bool(bb, lamps.lm_mg, lm(backbone.brakes.rail.bogie_active(0)));
        electric.set_lamp_input_bool(
            bb,
            lamps.lm_fsp,
            lm(backbone.brakes.spring.release_level() > 0.2),
        );
        electric.set_lamp_input_bool(
            bb,
            lamps.lm_blinker_l,
            lm(relay && matches!(indicator, IndicatorState::Left | IndicatorState::Warning)),
        );
        electric.set_lamp_input_bool(
            bb,
            lamps.lm_blinker_r,
            lm(relay && matches!(indicator, IndicatorState::Right | IndicatorState::Warning)),
        );
        electric.set_lamp_input_bool(
            bb,
            lamps.lm_warn,
            lm(indicator == IndicatorState::Warning && relay),
        );
        for index in [
            lamps.lm_doors,
            lamps.lm_haltewunsch,
            lamps.lm_kinderwagen,
            lamps.lm_rollstuhl,
            lamps.lm_sifa,
            lamps.lm_sprechstelle,
            lamps.lm_notstart,
            lamps.lm_notablegen,
        ] {
            electric.set_lamp_input_bool(bb, index, lm(false));
        }

        let stand_level = if light(stand) { voltage } else { 0.0 };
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
