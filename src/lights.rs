//! Blinkrelais. Die Außenlampen selbst hängen am Bordnetz, hier nur Takt und Führerstands-Leuchtmelder.

use lotus_extra::bb_system::{
    basic::{BackBoneResetInputOutput, BackBoneResetType, ModuleInit, ModuleTickInput},
    lights::{BBIndicatorLights, Bulb, IndicatorLights, IndicatorState},
};

const ON_S: f32 = 0.32;
const OFF_S: f32 = 0.43;
const FIRST_ON_S: f32 = 0.2;

pub struct Gt6nLights {
    indicators: IndicatorLights,
}

impl Default for Gt6nLights {
    fn default() -> Self {
        Self {
            indicators: IndicatorLights::new(
                vec![Bulb::new("A_LM_BlinkerLinks")],
                vec![Bulb::new("A_LM_BlinkerRechts")],
                ON_S,
                OFF_S,
                FIRST_ON_S,
            )
            .with_sound("Snd_Relais_Blinker_On", "Snd_Relais_Blinker_Off"),
        }
    }
}

#[derive(Default)]
pub struct BBGt6nLights {
    pub indicators: BBIndicatorLights,
}

impl Gt6nLights {
    pub fn tick_relay(
        &self,
        backbone: &mut BBGt6nLights,
        indicator: IndicatorState,
        voltage_normalized: f32,
    ) {
        self.indicators
            .tick(&mut backbone.indicators, (indicator, voltage_normalized));
    }
}

impl ModuleInit<BBGt6nLights> for Gt6nLights {
    fn init(&self, backbone: &mut BBGt6nLights) {
        self.indicators.init(&mut backbone.indicators);
    }
}

impl BackBoneResetInputOutput for BBGt6nLights {
    fn reset(&mut self, reset_type: BackBoneResetType) {
        self.indicators.reset(reset_type);
    }
}
