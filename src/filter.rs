use spansh_ingester::model::station::Station;
use spansh_ingester::model::system::{Coordinates, StarSystem};

/// Filtering function that accepts or rejects a system based on its distance from the origin.
///
/// This function filters out systems that are more than 400 light years away from the origin (0, 0, 0).
/// **return** true if the system should be written, false if it should be skipped.
pub fn accept(system: &StarSystem) -> bool {
    !check_too_far(&system.coords)
}

#[inline(always)]
fn check_too_far(coords: &Coordinates) -> bool {
    (coords.x.powi(2) + coords.y.powi(2) + coords.z.powi(2)).sqrt() > 400.0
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn given_not_too_far_when_check_too_far_then_false() {
        let coords = Coordinates { x: 1.0, y: 1.0, z: 1.0 };
        assert!(!check_too_far(&coords));
    }

    /// Checks with coordinates barely above (distance = 407 Ly)
    #[test]
    fn given_too_far_when_check_too_far_then_true() {
        let coords = Coordinates { x: 235.0, y: 235.0, z: 235.0 };
        assert!(check_too_far(&coords));
    }

    #[test]
    fn given_too_far_x_when_check_too_far_then_true() {
        let coords = Coordinates { x: 500.0, y: 1.0, z: 1.0 };
        assert!(check_too_far(&coords));
    }

    #[test]
    fn given_too_far_y_when_check_too_far_then_true() {
        let coords = Coordinates { x: 1.0, y: 500.0, z: 1.0 };
        assert!(check_too_far(&coords));
    }

    #[test]
    fn given_too_far_z_when_check_too_far_then_true() {
        let coords = Coordinates { x: 1.0, y: 1.0, z: 500.0 };
        assert!(check_too_far(&coords));
    }
}