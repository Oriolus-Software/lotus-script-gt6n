use lotus_extra::bb_system::{AcTractionInput, ElectricTractionInput};
use lotus_script::var::{get_var, set_var};

use crate::cockpit::drive_command;
use crate::traction::{VMAX_BACK_MPS, VMAX_MPS, WHEEL_FORCE_N};
use crate::{Backbone, Modules};

#[derive(Default)]
pub struct Gt6nTractionInterface;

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

        let mut command = direction as f32 * demand;
        if demand > 0.0 && speed_in_dir > vmax {
            command = 0.0;
        }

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

        let force = command * WHEEL_FORCE_N;
        set_var("M_Axle_N_0_1", force);
        set_var("M_Axle_N_1_1", force);
        set_var("M_Axle_N_2_0", force);
        set_var("Snd_Traction_A", force);
        set_var("Snd_Traction_C", force);
        set_var("Snd_Traction_B", force);
        set_var(
            "Snd_BrakeFlirr",
            if command * speed < 0.0 {
                command.abs()
            } else {
                0.0
            },
        );

        let fastest = get_var::<f32>("v_Axle_mps_0_1")
            .abs()
            .max(get_var::<f32>("v_Axle_mps_1_1").abs())
            .max(get_var::<f32>("v_Axle_mps_2_0").abs());
        let pulling = command.abs() > 0.02 && command * direction as f32 > 0.0;
        let low_whine = (pulling && fastest > 4.17) || fastest > 5.56;
        let high_whine = if pulling {
            1.0
        } else {
            (fastest / 3.6).min(1.0)
        };
        set_var("Snd_Fiep_hoch", high_whine);
        set_var("Snd_Fiep_tief", if low_whine { 1.0 } else { 0.0 });
        set_var("Snd_Fiep_acc", command.abs());
    }
}
