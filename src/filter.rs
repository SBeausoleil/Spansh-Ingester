use spansh_ingester::model::station::Station;
use spansh_ingester::model::system::StarSystem;

/// Filtering function that filters out unwanted systems.
///
/// This function filters out systems that are more than 750 light years away from the origin (0, 0, 0).
pub fn filter(system: &StarSystem) -> bool {
    (system.coords.x.powi(2) + system.coords.y.powi(2) + system.coords.z.powi(2)).sqrt() <= 750.0
}

pub fn remove_uninteresting_data(system: &mut StarSystem) {
    system.thargoid_war = None;
    system.stations.iter_mut().for_each(remove_useless_data);
    system.bodies.iter_mut().flat_map(|b| &mut b.stations).for_each(remove_useless_data);
}

fn remove_useless_data(station: &mut Station) {
    station.market = None;
    station.services = vec![];
    station.shipyard = None;
}