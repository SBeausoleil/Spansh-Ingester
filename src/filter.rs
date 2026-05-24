use spansh_ingester::model::station::Station;
use spansh_ingester::model::system::StarSystem;

/// Filtering function that filters out unwanted systems.
///
/// This function filters out systems that are more than 750 light years away from the origin (0, 0, 0).
pub fn filter(system: &StarSystem) -> bool {
    (system.coords.x.powi(2) + system.coords.y.powi(2) + system.coords.z.powi(2)).sqrt() <= 750.0
}