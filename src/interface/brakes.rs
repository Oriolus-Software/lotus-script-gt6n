use lotus_extra::bb_system::{DomainInterface, basic::BackBone};
use lotus_script::time::delta;

use crate::cockpit::spring_brake_applied;
use crate::electric::POWER_AVAILABLE;
use crate::{Backbone, Modules};

const MG_DELAY_S: f32 = 0.14;

#[derive(Default)]
pub struct Gt6nBrakesInterface {
    mg_timer: f32,
}

impl DomainInterface<Modules, Backbone> for Gt6nBrakesInterface {
    fn wire(&mut self, modules: &Modules, backbone: &mut Backbone) {
        let idx = *modules.electric.indices();
        let power_24 = modules
            .electric
            .unit_voltage_normalized(&backbone.electric, idx.bus_24)
            > POWER_AVAILABLE;

        let applied = spring_brake_applied(&backbone.cockpit);
        backbone
            .brakes
            .spring
            .target_applied
            .set_if_different(applied);
        backbone
            .brakes
            .spring
            .power_available
            .set_if_different(power_24);
        backbone
            .brakes
            .spring
            .pump_enable
            .set_if_different(power_24);

        let request = backbone.cockpit.mg_brake.state().get_state() && power_24;
        if request {
            self.mg_timer += delta();
        } else {
            self.mg_timer = 0.0;
        }
        let mg_on = self.mg_timer >= MG_DELAY_S;
        for bogie in 0..3 {
            backbone.brakes.rail.set_bogie_active(bogie, mg_on);
        }
        backbone
            .brakes
            .rail
            .power_available
            .set_if_different(power_24);
    }
}
