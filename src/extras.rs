//! Gelenkstellung und Tachonadel. Die Modulphysik schreibt A und B, hier läuft C hinterher.

use lotus_extra::bb_system::TickExtra;
use lotus_script::var::{get_var, set_var};

#[derive(Default)]
pub struct Gt6nExtras {
    z_c: f32,
    was_rolling: bool,
}

impl TickExtra for Gt6nExtras {
    fn tick_extra(&mut self) {
        let target = get_var::<f32>("ZStellung_A") + get_var::<f32>("ZStellung_B");
        self.z_c += 0.1 * (target - self.z_c);
        set_var("ZStellung_C", self.z_c);

        let speed = get_var::<f32>("v_ground");
        // Skala 0…1 = 0…80 km/h, auch bei Stillstand, damit die Nadel nicht in der Bindpose bleibt.
        set_var(
            "A_CP_Tachonadel",
            (speed.abs() * 3.6 / 80.0).clamp(0.0, 1.0),
        );

        let rolling = speed.abs() > 0.001;
        if self.was_rolling && !rolling {
            set_var("Snd_Halteruck", 1);
        }
        self.was_rolling = rolling;
    }
}
