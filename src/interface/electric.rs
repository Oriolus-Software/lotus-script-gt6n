//! Stromabnehmer-Auftrag, Hauptschalter und Lasten am Bordnetz.
//!
//! Der Bügel selbst ist ein [`ElectricPositionDrive`](lotus_extra::bb_system::ElectricPositionDrive):
//! der Drehtaster gibt nur den Sollwert, der Motor läuft bis zum Anschlag.
//! Die Batteriespannung geht als `Batteryvoltage` an die Module im eigenen Wagen.

use lotus_extra::bb_system::{DomainInterface, basic::BackBone};
use lotus_extra::messages::std::BatteryvoltageSender;
use lotus_script::var::{get_var, set_var};

use crate::cockpit::Momentary;
use crate::electric::{self, NOMINAL_TRACTION_V};
use crate::{Backbone, Modules};

const PANTO_HV: f32 = 0.9;

#[derive(Default)]
pub struct Gt6nPowerInterface {
    hs_cmd: bool,
    hs_closed: bool,
    battery_voltage: BatteryvoltageSender,
}

impl Gt6nPowerInterface {
    pub fn prepare_start(&mut self) {
        self.hs_cmd = true;
        self.hs_closed = true;
    }

    pub fn traction_connected(&self) -> bool {
        self.hs_closed
    }
}

impl DomainInterface<Modules, Backbone> for Gt6nPowerInterface {
    fn wire(&mut self, modules: &Modules, backbone: &mut Backbone) {
        self.command_pantograph(modules, backbone);
        self.step_main_switch(backbone);

        let electric = &modules.electric;
        let idx = *electric.indices();
        let voltage_24 = electric.unit_voltage_normalized(&backbone.electric, idx.bus_24);
        let power_24 = voltage_24 > electric::POWER_AVAILABLE;
        let pump = backbone.brakes.spring.pump_active();
        let rail_brake_on = [
            backbone.brakes.rail.bogie_active(0),
            backbone.brakes.rail.bogie_active(1),
            backbone.brakes.rail.bogie_active(2),
        ];
        let traction_g = backbone.traction.conductance_s;
        let panto_moving = backbone.pantograph.moving();
        let panto_up = backbone.pantograph.position() > PANTO_HV;
        let overhead = panto_has_wire();

        let bb = &mut backbone.electric;
        bb.set_pantograph_voltage_v(if panto_up && overhead {
            NOMINAL_TRACTION_V
        } else {
            0.0
        });

        let battery_connected = true;
        bb.set_battery_disconnect(battery_connected);
        bb.set_converter_disconnect(true);
        bb.set_converter_relay(panto_up && overhead);
        bb.set_control_circuit(0, true);
        bb.set_circuit_breaker(idx.bus_24, true);
        bb.set_overcurrent_breaker(0, self.hs_closed);

        bb.add_load_conductance(
            idx.bus_24,
            idx.pump,
            electric::pump_load().conductance(pump && power_24),
        );
        for (rail_brake_idx, rail_brake_on) in idx.rail_brake.iter().zip(rail_brake_on) {
            bb.add_load_conductance(
                idx.bus_24,
                *rail_brake_idx,
                electric::rail_brake_load().conductance(rail_brake_on),
            );
        }
        bb.add_load_conductance(
            idx.bus_24,
            idx.panto_drive,
            electric::panto_drive_load().conductance(panto_moving),
        );
        electric.add_load_conductance_traction(bb, idx.traction_load, traction_g);

        // `Off` heißt Batterie abgetrennt. Der Trennschalter bleibt zu, die Spannung
        // ist auf 24 V bezogen (über 1, wenn der Umrichter lädt).
        self.battery_voltage.send(
            battery_connected,
            electric.unit_voltage_normalized_battery(&backbone.electric, idx.bus_24),
        );
    }
}

impl Gt6nPowerInterface {
    fn command_pantograph(&mut self, modules: &Modules, backbone: &mut Backbone) {
        let switch = match backbone.cockpit.pantograph.state().get_state() {
            Momentary::Up => Some(1.0),
            Momentary::Down => Some(0.0),
            Momentary::Center => None,
        };
        let toggle = backbone.cockpit.panto_toggle.get_state();
        if toggle {
            backbone.cockpit.panto_toggle.set(false);
        }
        let command = if switch.is_some() {
            switch
        } else if toggle {
            let target = if modules.pantograph.is_raised(&backbone.pantograph) {
                0.0
            } else {
                1.0
            };
            Some(target)
        } else {
            None
        };

        let idx = *modules.electric.indices();
        let voltage = modules
            .electric
            .unit_voltage_normalized(&backbone.electric, idx.bus_24);
        backbone.pantograph.set_voltage(voltage);
        backbone.pantograph.set_command(command);
    }

    fn step_main_switch(&mut self, backbone: &mut Backbone) {
        if backbone.cockpit.hs_toggle.get_state() {
            backbone.cockpit.hs_toggle.set(false);
            self.hs_cmd = !self.hs_cmd;
        }
        match backbone.cockpit.hauptschalter.state().get_state() {
            Momentary::Up => self.hs_cmd = true,
            Momentary::Down => self.hs_cmd = false,
            Momentary::Center => {}
        }

        let hv = backbone.pantograph.position() > PANTO_HV && panto_has_wire();
        // Geflogen bleibt geflogen. Erst ein neuer Einschaltbefehl schließt wieder.
        if !hv {
            self.hs_cmd = false;
        }
        let blocked = backbone.cockpit.ks_block.state().get_state();
        let closed = self.hs_cmd && hv && !blocked;
        if closed != self.hs_closed {
            set_var(
                if closed {
                    "Snd_Hauptschalter_On"
                } else {
                    "Snd_Hauptschalter_Off"
                },
                true,
            );
            self.hs_closed = closed;
        }
    }
}

fn panto_has_wire() -> bool {
    get_var::<bool>("panto_voltage_0") || !get_var::<bool>("RealisticElecSupply")
}
