//! GT6N auf dem Backbone.
//!
//! Drin: Führerstand, 24-V-/600-V-Netz, Drehstromantrieb, Federspeicher, Magnetschiene, Licht,
//! IBIS-Versorgung am Richtungswender, Batteriespannung an die Module und die Weitergabe der Weichenanforderung an Streckentrigger.
//! Noch nicht: Türen, Zugbildung. Die Haltebremse hängt als hydraulischer Anteil am Federspeicherkreis.

mod brakes;
mod cockpit;
mod coupling;
mod electric;
mod extras;
mod interface;
mod lights;
mod traction;

use lotus_extra::bb_system::{
    BBElectricPositionDrive, BBElectricPowerRail, BBElectricTraction, BBTriggerCom, BBVehicle,
    CappedCurve, CommandMemory, ElectricPositionDrive, ElectricPowerRail, TriggerCom,
};
use lotus_extra::math::PiecewiseLinearFunction;
use lotus_script::{prelude::*, script};

use crate::brakes::{BBGt6nBrakes, Gt6nBrakes};
use crate::cockpit::{BBCockpit, Cockpit};
use crate::coupling::{BBGt6nCouplings, Gt6nCouplings};
use crate::electric::{Gt6nElectricIndices, build_electric};
use crate::extras::Gt6nExtras;
use crate::interface::Gt6nInterface;
use crate::lights::{BBGt6nLights, Gt6nLights};
use crate::traction::Gt6nTraction;

type Gt6nScript = BBVehicle<Modules, Backbone, Gt6nExtras, Gt6nInterface>;

script!(Gt6nScript);

pub struct Modules {
    pub cockpit: Cockpit,
    pub electric: ElectricPowerRail<Gt6nElectricIndices>,
    pub traction: Gt6nTraction,
    pub brakes: Gt6nBrakes,
    pub lights: Gt6nLights,
    pub pantograph: ElectricPositionDrive,
    pub switch_trigger: TriggerCom,
    pub couplings: Gt6nCouplings,
}

impl Default for Modules {
    fn default() -> Self {
        log::info!("GT6N Backbone");
        Self {
            cockpit: Cockpit::default(),
            electric: build_electric(),
            traction: Gt6nTraction::default(),
            brakes: Gt6nBrakes::default(),
            lights: Gt6nLights::default(),
            pantograph: ElectricPositionDrive::new(
                1.0 / 4.56,
                1.0 / 5.60,
                CommandMemory::Relay {
                    run_voltage: 0.1,
                    hold_voltage: 0.1,
                },
            )
            .with_sounds("Snd_Panto_Up", "Snd_Panto_Dn")
            .with_capped_curve(CappedCurve::new(
                "panto_0",
                "Pantograph_Pos",
                PiecewiseLinearFunction::new(vec![
                    (3.4, 0.0),
                    (4.0, 0.264),
                    (4.5, 0.489),
                    (5.0, 0.725),
                    (5.5, 0.982),
                ]),
            )),
            switch_trigger: TriggerCom,
            couplings: Gt6nCouplings,
        }
    }
}

#[derive(Default)]
pub struct Backbone {
    pub cockpit: BBCockpit,
    pub electric: BBElectricPowerRail,
    pub traction: BBElectricTraction,
    pub brakes: BBGt6nBrakes,
    pub lights: BBGt6nLights,
    pub pantograph: BBElectricPositionDrive,
    pub switch_trigger: BBTriggerCom,
    pub couplings: BBGt6nCouplings,
}

lotus_extra::bb_modules! {
    Modules => Backbone {
        tick {
            cockpit => cockpit;
            brakes => brakes;
            traction => traction;
            electric => electric;
            pantograph => pantograph;
            couplings => couplings;
        }
        init {
            cockpit => cockpit;
            electric => electric;
            traction => traction;
            brakes => brakes;
            lights => lights;
            pantograph => pantograph;
            switch_trigger => switch_trigger;
            couplings => couplings;
        }
        on_action {
            cockpit => cockpit;
            couplings => couplings;
        }
        on_message {
            switch_trigger => switch_trigger;
        }
        reset {
            cockpit, electric, traction, brakes, lights, pantograph, switch_trigger, couplings
        }
    }
}
