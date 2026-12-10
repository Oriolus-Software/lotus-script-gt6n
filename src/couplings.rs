use lotus_script::{log, message::Coupling, var::set_var};

pub fn init_couplings() {
    let coupled_front = Coupling::is_coupled(&Coupling::Front);
    let coupled_rear = Coupling::is_coupled(&Coupling::Rear);

    log::info!("is_coupled: {}", coupled_front);
    log::info!("is_coupled: {}", coupled_rear);

    set_var("Coupling_A_vis", true);
    set_var("Coupling_B_vis", true);

    set_var("Coupling_A_casecap", !coupled_front);
    set_var("Coupling_B_casecap", !coupled_rear);
}
