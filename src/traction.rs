//! Drei Fahrmotoren an den Achsen A, C und B. Dieselbe Radkraft je Achse, eine elektrische Last.

use lotus_extra::bb_system::{
    AcTorqueMap, AcTraction, BBElectricTraction, ElectricTraction, MotorMount,
    TractionSoundProfile,
    basic::{ModuleInit, ModuleTick},
    sounds::DrivingSounds,
};
use lotus_script::vehicle::RailQuality;

pub struct Gt6nTraction {
    inner: ElectricTraction,
}

impl Default for Gt6nTraction {
    fn default() -> Self {
        Self {
            inner: build_traction(),
        }
    }
}

impl ModuleInit<BBElectricTraction> for Gt6nTraction {
    fn init(&self, backbone: &mut BBElectricTraction) {
        self.inner.init(backbone);
    }
}

impl ModuleTick<BBElectricTraction> for Gt6nTraction {
    fn tick(&self, backbone: &mut BBElectricTraction) {
        self.inner.tick(backbone);
    }
}

pub const VMAX_MPS: f32 = 60.0 / 3.6;
pub const VMAX_BACK_MPS: f32 = 15.0 / 3.6;
/// Unter dieser Geschwindigkeit blendet die elektrische Bremse linear auf 0.
pub const V_EBRAKE_LIMIT_MPS: f32 = 5.0 / 3.6;
pub const WHEEL_FORCE_N: f32 = 16_000.0;

pub fn build_traction() -> ElectricTraction {
    let mounts = vec![
        MotorMount {
            bogie: 0,
            axle: 1,
            group: 0,
        },
        MotorMount {
            bogie: 1,
            axle: 1,
            group: 0,
        },
        MotorMount {
            bogie: 2,
            axle: 0,
            group: 0,
        },
    ];

    // 1000 Nm · 5,5 · 0,96 / 0,33 m = 16 kN je Achse, danach Feldschwächung.
    let traction = AcTraction::new(
        mounts,
        AcTorqueMap::typical(1_000.0, 1_400.0, 4_800.0),
        0.33,
        5.5,
    )
    .with_wheel_force_limit_n(WHEEL_FORCE_N);

    ElectricTraction::ac(traction).with_sounds(sound_profile())
}

fn sound_profile() -> TractionSoundProfile {
    let driving = DrivingSounds::new(&[
        (0, 0, Some("v_Axle_mps_0_0_abs")),
        (0, 1, Some("v_Axle_mps_0_1_abs")),
        (2, 0, Some("v_Axle_mps_2_0_abs")),
        (2, 1, Some("v_Axle_mps_2_1_abs")),
    ])
    .with_rumble(
        "Snd_Rumpeln_Weiche1",
        &[
            RailQuality::FroggySmooth,
            RailQuality::FroggyRough,
            RailQuality::FlatGroove,
        ],
    )
    .with_rumble_pitch("Snd_Rumpeln_Pitch", 0.9, 18.0);

    TractionSoundProfile::new().with_driving(driving)
}
