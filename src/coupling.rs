//! Kupplungsklappen des GT6N. Zwei Scharniere je Wagenende, zu speziell für ein allgemeines Modul.
//!
//! Wegklappen versteckt die Kupplung erst, wenn beide Scharniere am Anschlag sind, und senkt den
//! Kupplungspunkt ab. Ausklappen macht sie sofort sichtbar. Gekuppelt (`CouplingState` 2) steht
//! die Klappe offen; der Taster löst dann nur die Kupplung.

use lotus_extra::bb_system::basic::{
    BackBoneResetInputOutput, BackBoneResetType, ModuleInit, ModuleOnAction, ModuleTick,
};
use lotus_script::{
    action::ActionEvent,
    input::ActionStateKind,
    message::Coupling,
    time::delta,
    var::{get_var, set_var},
};

const SPEED: f32 = 1.0;
const OFFSET_FRONT_STOWED: f32 = -0.59;
const OFFSET_REAR_STOWED: f32 = 0.59;

pub struct Gt6nCouplings;

impl Default for Gt6nCouplings {
    fn default() -> Self {
        Self
    }
}

#[derive(Clone, Copy, Debug)]
struct CouplingEnd {
    stowed: bool,
    hinge_a: f32,
    hinge_b: f32,
}

impl Default for CouplingEnd {
    fn default() -> Self {
        Self {
            stowed: true,
            hinge_a: 0.0,
            hinge_b: 0.0,
        }
    }
}

#[derive(Default)]
pub struct BBGt6nCouplings {
    front: CouplingEnd,
    rear: CouplingEnd,
}

impl ModuleInit<BBGt6nCouplings> for Gt6nCouplings {
    fn init(&self, backbone: &mut BBGt6nCouplings) {
        *backbone = BBGt6nCouplings::default();
        write_stowed("Coupling_A");
        write_stowed("Coupling_B");
        set_var("couplingOffsetY_0", OFFSET_FRONT_STOWED);
        set_var("couplingOffsetY_1", OFFSET_REAR_STOWED);
    }
}

impl ModuleTick<BBGt6nCouplings> for Gt6nCouplings {
    fn tick(&self, backbone: &mut BBGt6nCouplings) {
        let dt = delta();
        step_end(
            &mut backbone.front,
            "Coupling_A",
            "CouplingState_0",
            "couplingOffsetY_0",
            OFFSET_FRONT_STOWED,
            Coupling::is_coupled(&Coupling::Front),
            dt,
        );
        step_end(
            &mut backbone.rear,
            "Coupling_B",
            "CouplingState_1",
            "couplingOffsetY_1",
            OFFSET_REAR_STOWED,
            Coupling::is_coupled(&Coupling::Rear),
            dt,
        );
    }
}

impl ModuleOnAction<BBGt6nCouplings> for Gt6nCouplings {
    fn on_action(&self, backbone: &mut BBGt6nCouplings, action: &ActionEvent) -> bool {
        if action.state.kind != ActionStateKind::JustPressed {
            return false;
        }
        if action.name == "CouplingAVisToggle" {
            toggle(&mut backbone.front, "CouplingState_0");
            true
        } else if action.name == "CouplingBVisToggle" {
            toggle(&mut backbone.rear, "CouplingState_1");
            true
        } else {
            false
        }
    }
}

impl BackBoneResetInputOutput for BBGt6nCouplings {
    fn reset(&mut self, _reset_type: BackBoneResetType) {}
}

fn toggle(end: &mut CouplingEnd, state_var: &str) {
    if get_var::<i32>(state_var) == 2 {
        set_var(state_var, 1);
    } else {
        end.stowed = !end.stowed;
    }
}

fn write_stowed(prefix: &str) {
    set_var(&format!("{prefix}_vis"), false);
    set_var(&format!("{prefix}_casecap"), true);
    set_var(&format!("{prefix}_hingeA"), 0.0);
    set_var(&format!("{prefix}_hingeB"), 0.0);
    set_var(&format!("{prefix}_E_open"), 0.0);
}

fn step_end(
    end: &mut CouplingEnd,
    prefix: &str,
    state_var: &str,
    offset_var: &str,
    offset_stowed: f32,
    coupled: bool,
    dt: f32,
) {
    let mut state = get_var::<i32>(state_var);
    if coupled && state == 2 {
        set_var(&format!("{prefix}_E_open"), 1.0);
        end.stowed = false;
        end.hinge_a = 0.0;
        end.hinge_b = 0.0;
    } else {
        set_var(&format!("{prefix}_E_open"), 0.0);
    }

    if end.stowed {
        state = 0;
        if end.hinge_a < 1.0 {
            end.hinge_a = (end.hinge_a + SPEED * dt).min(1.0);
            end.hinge_b = 0.0;
        } else if end.hinge_b < 1.0 {
            end.hinge_a = 1.0;
            end.hinge_b = (end.hinge_b + SPEED * dt).min(1.0);
        } else {
            end.hinge_a = 1.0;
            end.hinge_b = 1.0;
            set_var(&format!("{prefix}_vis"), false);
            set_var(&format!("{prefix}_casecap"), true);
            set_var(offset_var, offset_stowed);
        }
    } else {
        set_var(&format!("{prefix}_vis"), true);
        set_var(&format!("{prefix}_casecap"), false);
        set_var(offset_var, 0.0);
        if end.hinge_b > 0.0 {
            end.hinge_a = 1.0;
            end.hinge_b = (end.hinge_b - SPEED * dt).max(0.0);
        } else if end.hinge_a > 0.0 {
            end.hinge_a = (end.hinge_a - SPEED * dt).max(0.0);
            end.hinge_b = 0.0;
        } else {
            end.hinge_a = 0.0;
            end.hinge_b = 0.0;
            if state == 0 {
                state = 1;
            }
        }
    }

    set_var(state_var, state);
    set_var(&format!("{prefix}_hingeA"), end.hinge_a);
    set_var(&format!("{prefix}_hingeB"), end.hinge_b);
}
