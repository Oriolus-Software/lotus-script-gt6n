use lotus_extra::bb_system::{AcTractionInput, ElectricTractionInput, basic::BackBone};
use lotus_extra::math::exponential_approach;
use lotus_script::{
    time::delta,
    var::{get_var, set_var},
};

use crate::cockpit::drive_command;
use crate::traction::{V_EBRAKE_LIMIT_MPS, VMAX_BACK_MPS, VMAX_MPS, WHEEL_FORCE_N};
use crate::{Backbone, Modules};

/// Wie `ExponentialApproach` der Motorkraft im alten Script.
const TRACTION_APPROACH: f32 = 10.0;
const HOLD_TRACTION_FRACTION: f32 = 0.8;
const STANDSTILL_MPS: f32 = 0.05;

#[derive(Default)]
pub struct Gt6nTractionInterface {
    /// Nachgeführte Motorkraft für das Lösen der Haltebremse ab 80 % des Sollwerts.
    traction_force: f32,
}

impl Gt6nTractionInterface {
    pub fn wire(&mut self, _modules: &Modules, backbone: &mut Backbone, traction_connected: bool) {
        let (direction, demand) = drive_command(&backbone.cockpit);
        let speed = get_var::<f32>("v_Axle_mps_0_1");
        let speed_in_dir = direction as f32 * speed;
        let vmax = if direction < 0 {
            VMAX_BACK_MPS
        } else {
            VMAX_MPS
        };

        let command = if demand < 0.0 {
            let fade = (speed.abs() / V_EBRAKE_LIMIT_MPS).min(1.0);
            let magnitude = demand.abs().min(1.0) * fade;
            if speed < 0.0 { magnitude } else { -magnitude }
        } else {
            let mut drive = direction as f32 * demand;
            if demand > 0.0 && speed_in_dir > vmax {
                drive = 0.0;
            }
            drive
        };

        let target_force = if traction_connected {
            command * WHEEL_FORCE_N
        } else {
            0.0
        };
        if traction_connected {
            self.traction_force = exponential_approach(
                self.traction_force,
                TRACTION_APPROACH,
                target_force,
                delta(),
            );
        } else {
            self.traction_force = 0.0;
        }
        backbone
            .brakes
            .spring
            .service_demand
            .set_if_different(holding_demand(
                demand,
                speed,
                if direction < 0 { -speed } else { speed },
                self.traction_force,
                command * WHEEL_FORCE_N,
            ));

        let energized = traction_connected && direction != 0;
        backbone.traction.input = ElectricTractionInput::Ac(AcTractionInput {
            command,
            energized,
            wheel_speeds_mps: vec![
                get_var::<f32>("v_Axle_mps_0_1"),
                get_var::<f32>("v_Axle_mps_1_1"),
                get_var::<f32>("v_Axle_mps_2_0"),
            ],
        });
        backbone.traction.bus_voltage_v = _modules
            .electric
            .unit_voltage_v_traction(&backbone.electric);

        let force = if traction_connected {
            command * WHEEL_FORCE_N
        } else {
            0.0
        };
        set_var("M_Axle_N_0_1", force);
        set_var("M_Axle_N_1_1", force);
        set_var("M_Axle_N_2_0", force);
        set_var("Snd_Traction_A", force);
        set_var("Snd_Traction_C", force);
        set_var("Snd_Traction_B", force);

        let flirr = if traction_connected && command * speed < 0.0 {
            command.abs()
        } else {
            0.0
        };
        set_var("Snd_BrakeFlirr", flirr);

        let fastest = get_var::<f32>("v_Axle_mps_0_1")
            .abs()
            .max(get_var::<f32>("v_Axle_mps_1_1").abs())
            .max(get_var::<f32>("v_Axle_mps_2_0").abs());
        let pulling =
            traction_connected && command.abs() > 0.02 && command * direction as f32 > 0.0;
        let low_whine = traction_connected && ((pulling && fastest > 4.17) || fastest > 5.56);
        let high_whine = if !traction_connected {
            0.0
        } else if pulling {
            1.0
        } else {
            (fastest / 3.6).min(1.0)
        };
        set_var("Snd_Fiep_hoch", high_whine);
        set_var("Snd_Fiep_tief", if low_whine { 1.0 } else { 0.0 });
        set_var(
            "Snd_Fiep_acc",
            if traction_connected {
                command.abs()
            } else {
                0.0
            },
        );
    }
}

/// Reibungsanteil 0…1 im selben Bremskreis wie der Federspeicher.
fn holding_demand(
    demand: f32,
    speed: f32,
    speed_along: f32,
    traction_force: f32,
    commanded_force: f32,
) -> f32 {
    if demand >= 0.0 {
        let held_for_traction =
            traction_force.abs() < HOLD_TRACTION_FRACTION * commanded_force.abs();
        if speed_along < -STANDSTILL_MPS {
            1.0
        } else if speed_along.abs() <= STANDSTILL_MPS && (demand == 0.0 || held_for_traction) {
            1.0
        } else {
            0.0
        }
    } else if demand * 1.111 <= -1.1 {
        1.0
    } else {
        1.0 - (speed.abs() / V_EBRAKE_LIMIT_MPS).min(1.0)
    }
}
