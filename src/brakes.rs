//! Federspeicher an allen vorhandenen Achsen, hydraulische Haltebremse an den drei
//! Bremsachsen des alten Scripts, Magnetschiene an drei Drehgestellen.

use lotus_extra::bb_system::{
    basic::{BackBoneResetInputOutput, BackBoneResetType, ModuleInit, ModuleTick},
    electromagnetic_rail_brake::{
        BBElectromagneticRailBrake, ElectromagneticRailBrake, ElectromagneticRailBrakeProperties,
    },
    hydraulic_spring_brake::{
        BBHydraulicSpringBrake, HydraulicServiceBrakeProperties, HydraulicSpringBrake,
        HydraulicSpringBrakeProperties,
    },
};
use lotus_script::{
    var::{get_var, set_var},
    vehicle::{Axle, Bogie},
};

pub const RAIL_BRAKE_N: f32 = 128_000.0;
const BLOCK_BRAKE_N: f32 = 16_000.0;
const MG_SOUND: [&str; 3] = ["Snd_Mg_A", "Snd_Mg_C", "Snd_Mg_B"];
const MG_VOL: [&str; 3] = [
    "Snd_Mg_A_Friction_vol",
    "Snd_Mg_C_Friction_vol",
    "Snd_Mg_B_Friction_vol",
];

pub struct Gt6nBrakes {
    spring: HydraulicSpringBrake,
    rail: ElectromagneticRailBrake,
}

impl Default for Gt6nBrakes {
    fn default() -> Self {
        Self {
            spring: HydraulicSpringBrake::new(HydraulicSpringBrakeProperties {
                rate: 3.0,
                fluid_per_full_release: 2.0,
                max_brake_force_n: BLOCK_BRAKE_N,
                rolling_resistance_n: 0.0,
                pump_fill_rate: 0.25,
                pump_lower_limit: 0.7,
                sound_on_threshold: 0.8,
                sound_off_threshold: 0.2,
                anim_threshold: 0.05,
            })
            .with_service_brake(HydraulicServiceBrakeProperties::new(3.0, 2.0)),
            rail: ElectromagneticRailBrake::new(ElectromagneticRailBrakeProperties::new(
                RAIL_BRAKE_N,
                3,
            )),
        }
    }
}

#[derive(Default)]
pub struct BBGt6nBrakes {
    pub spring: BBHydraulicSpringBrake,
    pub rail: BBElectromagneticRailBrake,
}

impl ModuleInit<BBGt6nBrakes> for Gt6nBrakes {
    fn init(&self, backbone: &mut BBGt6nBrakes) {
        self.spring.init(&mut backbone.spring);
        self.rail.init(&mut backbone.rail);
    }
}

impl ModuleTick<BBGt6nBrakes> for Gt6nBrakes {
    fn tick(&self, backbone: &mut BBGt6nBrakes) {
        self.spring.tick(&mut backbone.spring);
        self.rail.tick(&mut backbone.rail);
        apply_spring(&backbone.spring);
        apply_rail(&backbone.rail);
    }
}

impl BackBoneResetInputOutput for BBGt6nBrakes {
    fn reset(&mut self, reset_type: BackBoneResetType) {
        self.spring.reset(reset_type);
        self.rail.reset(reset_type);
    }
}

fn apply_spring(spring: &BBHydraulicSpringBrake) {
    let combined = spring.brake_force_n();
    let spring_force = spring.release_level() * BLOCK_BRAKE_N;
    for bogie in 0..3 {
        for axle_index in 0..2 {
            if let Ok(axle) = Axle::get(bogie, axle_index) {
                // Pascal schreibt die Haltebremse auf die Achsen 0/1, 1/1 und 2/1.
                let hydraulic = matches!((bogie, axle_index), (0, 1) | (1, 1) | (2, 1));
                axle.set_brake_force_newton(if hydraulic { combined } else { spring_force });
            }
        }
    }
    set_var("MBrake_Axle_N_0_1", combined);
    set_var("MBrake_Axle_N_1_1", combined);
    set_var("MBrake_Axle_N_2_1", combined);
}

fn apply_rail(rail: &BBElectromagneticRailBrake) {
    let pitch = 0.8 + get_var::<f32>("v_ground").abs() * 0.05;
    set_var("Snd_Mg_Friction_pitch", pitch);

    for bogie in 0..3 {
        let output = rail.bogie_output(bogie);
        if let Ok(bogie_ref) = Bogie::get(bogie) {
            bogie_ref.set_rail_brake_force_newton(output.normal_force_n);
        }
        set_var(
            &format!("F_RailBrake_Bogie_N_{bogie}"),
            output.normal_force_n,
        );
        if output.just_engaged {
            set_var(MG_SOUND[bogie], 1);
        }
        let volume = if output.engaged { 1.0 } else { -0.5 };
        set_var(MG_VOL[bogie], volume);
    }
}
