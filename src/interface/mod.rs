mod brakes;
mod electric;
mod lights;
mod traction;

use lotus_extra::bb_system::{DomainInterface, VehicleInterface};
use lotus_extra::messages::std::{PowerSignalCabin, PowerSignalSender};
use lotus_script::vehicle::Pantograph;
use lotus_script::{log, message::Message, var::get_var};

use crate::cockpit::{Richtungswender, ibis_supply};
use crate::{Backbone, Modules};

#[derive(Default)]
pub struct Gt6nInterface {
    power: electric::Gt6nPowerInterface,
    brakes: brakes::Gt6nBrakesInterface,
    traction: traction::Gt6nTractionInterface,
    lights: lights::Gt6nLightsInterface,
    ibis_power: PowerSignalSender,
}

impl VehicleInterface<Modules, Backbone> for Gt6nInterface {
    fn after_init(&mut self, modules: &Modules, backbone: &mut Backbone) {
        let ready = get_var::<i32>("InitReadyForMovement");
        self.power.prepare_start();
        if let Ok(pantograph) = Pantograph::get(0) {
            backbone.pantograph.set_measured(pantograph.height());
        }
        modules
            .pantograph
            .set_position(&mut backbone.pantograph, 1.0);
        let reverser = match ready {
            0 => Richtungswender::O,
            2 => Richtungswender::V,
            _ => Richtungswender::I,
        };
        if reverser != Richtungswender::I {
            modules
                .cockpit
                .set_reverser(&mut backbone.cockpit, reverser);
        }
        if ready != 0 && ibis_supply(&backbone.cockpit) {
            self.ibis_power.quickstart(true, PowerSignalCabin::A);
        } else {
            self.ibis_power
                .send(ibis_supply(&backbone.cockpit), PowerSignalCabin::A);
        }
        log::info!("GT6N Interface");
    }

    fn tick_interface(&mut self, modules: &Modules, backbone: &mut Backbone) {
        self.power.wire(modules, backbone);
        backbone.cockpit.traction_voltage = self.power.traction_connected();
        self.brakes.wire(modules, backbone);
        self.traction
            .wire(modules, backbone, self.power.traction_connected());
        self.lights
            .wire(modules, backbone, self.power.traction_connected());
        self.ibis_power
            .send(ibis_supply(&backbone.cockpit), PowerSignalCabin::A);
    }

    fn interface_on_message(
        &mut self,
        _modules: &Modules,
        _backbone: &mut Backbone,
        _msg: &Message,
    ) {
    }
}
