//! 24-V-Batterie, statischer Umrichter und 600-V-Fahrleitung mit einem Hauptschalter vor dem Antrieb.

use lotus_extra::bb_system::{
    ElectricBatteryModel, ElectricConverter, ElectricPowerRail, PwmStaticProperties,
    ResistiveConsumer, charging_voltage_from_nominal,
};

pub const NOMINAL_BATTERY_V: f32 = 24.0;
pub const NOMINAL_TRACTION_V: f32 = 600.0;
pub const NOMINAL_24_V: f32 = charging_voltage_from_nominal(NOMINAL_BATTERY_V);
pub const LAMP_FADE: f32 = 8.0;
/// Leuchtmelder: kleinere Zeitkonstante als die Außenlampen (20 ≈ 50 ms).
pub const LM_FADE: f32 = 20.0;
pub const POWER_AVAILABLE: f32 = 0.5;

const RAIL_BRAKE_OHM: f32 = 2.0;
const PUMP_OHM: f32 = 4.0;
const PANTO_DRIVE_OHM: f32 = 6.0;

#[derive(Clone, Copy, Debug, Default)]
pub struct Gt6nLampIndices {
    pub stand: usize,
    pub abblend: usize,
    pub fern: usize,
    pub rueck: usize,
    pub rueckfahr: usize,
    pub brems: usize,
    pub blinker_l: usize,
    pub blinker_r: usize,
    pub innen: usize,
    pub fst_main: usize,
    pub fst_begleiter: usize,
    pub instrument: usize,
    pub lm_fern: usize,
    pub lm_hs: usize,
    pub lm_mg: usize,
    pub lm_fsp: usize,
    pub lm_blinker_l: usize,
    pub lm_blinker_r: usize,
    pub lm_warn: usize,
    pub lm_doors: usize,
    pub lm_haltewunsch: usize,
    pub lm_kinderwagen: usize,
    pub lm_rollstuhl: usize,
    pub lm_sifa: usize,
    pub lm_sprechstelle: usize,
    pub lm_notstart: usize,
    pub lm_notablegen: usize,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Gt6nElectricIndices {
    pub traction_load: usize,
    pub bus_24: usize,
    pub pump: usize,
    pub rail_brake: [usize; 3],
    pub panto_drive: usize,
    pub lamps: Gt6nLampIndices,
}

pub fn build_electric() -> ElectricPowerRail<Gt6nElectricIndices> {
    let converter = ElectricConverter::static_pwm_unbound(PwmStaticProperties {
        voltage_ratio: NOMINAL_24_V / NOMINAL_TRACTION_V,
        max_output_power_w: 8_000.0,
        startup_tau_s: 0.4,
        sound: None,
    });

    let mut electric = ElectricPowerRail::new(
        NOMINAL_BATTERY_V,
        NOMINAL_TRACTION_V,
        &[0.0],
        converter,
        &[0.0],
    )
    .with_battery(ElectricBatteryModel::new(NOMINAL_BATTERY_V).with_capacity_ah(80.0));

    let traction_bus = electric.traction_bus_index();
    let bus_24 = electric.add_circuit_breaker_get_index(0);
    let traction_load = electric.add_load_get_index(traction_bus);
    let pump = electric.add_load_get_index(bus_24);
    let rail_brake = [
        electric.add_load_get_index(bus_24),
        electric.add_load_get_index(bus_24),
        electric.add_load_get_index(bus_24),
    ];
    let panto_drive = electric.add_load_get_index(bus_24);

    let lamps = register_lamps(&mut electric, bus_24);
    electric.set_indices(Gt6nElectricIndices {
        traction_load,
        bus_24,
        pump,
        rail_brake,
        panto_drive,
        lamps,
    });
    electric
}

fn register_lamps(
    electric: &mut ElectricPowerRail<Gt6nElectricIndices>,
    bus: usize,
) -> Gt6nLampIndices {
    let lamp = |electric: &mut ElectricPowerRail<Gt6nElectricIndices>,
                watts: f32,
                fade: f32,
                var: &str| {
        let index = electric.add_lamp_get_index(
            bus,
            NOMINAL_24_V * NOMINAL_24_V / watts,
            fade,
            fade,
            NOMINAL_24_V,
        );
        electric.set_appliance_variable(index, var);
        index
    };
    let exterior = |electric: &mut ElectricPowerRail<Gt6nElectricIndices>,
                    watts: f32,
                    var: &str| { lamp(electric, watts, LAMP_FADE, var) };
    let indicator = |electric: &mut ElectricPowerRail<Gt6nElectricIndices>, var: &str| {
        lamp(electric, 2.0, LM_FADE, var)
    };

    Gt6nLampIndices {
        stand: exterior(electric, 10.0, "Standlicht"),
        abblend: exterior(electric, 40.0, "Abblendlicht"),
        fern: exterior(electric, 40.0, "Fernlicht"),
        rueck: exterior(electric, 10.0, "Ruecklicht"),
        rueckfahr: exterior(electric, 21.0, "Rueckfahrlicht"),
        brems: exterior(electric, 21.0, "Bremslicht"),
        blinker_l: exterior(electric, 21.0, "BlinkerLeft"),
        blinker_r: exterior(electric, 21.0, "BlinkerRight"),
        innen: exterior(electric, 80.0, "Fahrgastraumbeleuchtung"),
        fst_main: exterior(electric, 10.0, "A_CP_FstBelMain"),
        fst_begleiter: exterior(electric, 10.0, "A_CP_FstBelBegleiter"),
        instrument: exterior(electric, 5.0, "A_CP_InstrBel"),
        lm_fern: indicator(electric, "A_LM_Fernlicht"),
        lm_hs: indicator(electric, "A_LM_Hauptschalter"),
        lm_mg: indicator(electric, "A_LM_Schienenbremse"),
        lm_fsp: indicator(electric, "A_LM_FSp"),
        lm_blinker_l: indicator(electric, "A_LM_BlinkerLinks"),
        lm_blinker_r: indicator(electric, "A_LM_BlinkerRechts"),
        lm_warn: indicator(electric, "A_LM_Warnblinken"),
        lm_doors: indicator(electric, "A_LM_DoorsClosed"),
        lm_haltewunsch: indicator(electric, "A_LM_Haltewunsch"),
        lm_kinderwagen: indicator(electric, "A_LM_Kinderwagen"),
        lm_rollstuhl: indicator(electric, "A_LM_Rollstuhl"),
        lm_sifa: indicator(electric, "A_LM_Sifa"),
        lm_sprechstelle: indicator(electric, "A_LM_Sprechstelle"),
        lm_notstart: indicator(electric, "A_LM_Notstart"),
        lm_notablegen: indicator(electric, "A_LM_Notablegen"),
    }
}

pub fn rail_brake_load() -> ResistiveConsumer {
    ResistiveConsumer::new(RAIL_BRAKE_OHM)
}

pub fn pump_load() -> ResistiveConsumer {
    ResistiveConsumer::new(PUMP_OHM)
}

pub fn panto_drive_load() -> ResistiveConsumer {
    ResistiveConsumer::new(PANTO_DRIVE_OHM)
}
