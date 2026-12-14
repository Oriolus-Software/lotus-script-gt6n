//! 24-V-Batterie, statischer Umrichter und 600-V-Fahrleitung mit einem Hauptschalter vor dem Antrieb.

use lotus_extra::bb_system::{
    ElectricBatteryModel, ElectricConverter, ElectricPowerRail, PwmStaticProperties,
    ResistiveConsumer, charging_voltage_from_nominal,
};

pub const NOMINAL_BATTERY_V: f32 = 24.0;
pub const NOMINAL_TRACTION_V: f32 = 600.0;
pub const NOMINAL_24_V: f32 = charging_voltage_from_nominal(NOMINAL_BATTERY_V);
pub const LAMP_FADE: f32 = 8.0;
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
    let lamp = |electric: &mut ElectricPowerRail<Gt6nElectricIndices>, watts: f32, var: &str| {
        let index = electric.add_lamp_get_index(
            bus,
            NOMINAL_24_V * NOMINAL_24_V / watts,
            LAMP_FADE,
            LAMP_FADE,
            NOMINAL_24_V,
        );
        electric.set_appliance_variable(index, var);
        index
    };

    Gt6nLampIndices {
        stand: lamp(electric, 10.0, "Standlicht"),
        abblend: lamp(electric, 40.0, "Abblendlicht"),
        fern: lamp(electric, 40.0, "Fernlicht"),
        rueck: lamp(electric, 10.0, "Ruecklicht"),
        rueckfahr: lamp(electric, 21.0, "Rueckfahrlicht"),
        brems: lamp(electric, 21.0, "Bremslicht"),
        blinker_l: lamp(electric, 21.0, "BlinkerLeft"),
        blinker_r: lamp(electric, 21.0, "BlinkerRight"),
        innen: lamp(electric, 80.0, "Fahrgastraumbeleuchtung"),
        fst_main: lamp(electric, 10.0, "A_CP_FstBelMain"),
        fst_begleiter: lamp(electric, 10.0, "A_CP_FstBelBegleiter"),
        instrument: lamp(electric, 5.0, "A_CP_InstrBel"),
        lm_fern: lamp(electric, 2.0, "A_LM_Fernlicht"),
        lm_hs: lamp(electric, 2.0, "A_LM_Hauptschalter"),
        lm_mg: lamp(electric, 2.0, "A_LM_Schienenbremse"),
        lm_fsp: lamp(electric, 2.0, "A_LM_FSp"),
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
