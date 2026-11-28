use crate::errors::SGP4Error;
use crate::tle::TLE;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PropagationState {
    pub sat_name: String,
    pub time_minutes: f64,
    pub position: [f64; 3],
    pub velocity: [f64; 3],
}

pub struct SGP4Propagator {
    pub tle: TLE,
    constants: sgp4_core::Constants,
}

impl SGP4Propagator {
    pub fn new(tle: &TLE) -> Result<Self, SGP4Error> {
        let elements = sgp4_core::Elements::from_tle(
            Some(tle.name.clone()),
            tle.line1.as_bytes(),
            tle.line2.as_bytes(),
        )
        .map_err(|e| SGP4Error::InvalidTLE(e.to_string()))?;

        let constants = sgp4_core::Constants::from_elements_afspc_compatibility_mode(&elements)
            .map_err(|e| SGP4Error::InvalidTLE(e.to_string()))?;

        Ok(Self {
            tle: tle.clone(),
            constants,
        })
    }

    pub fn propagate(&self, tsince: f64) -> Result<PropagationState, SGP4Error> {
        let prediction = self
            .constants
            .propagate(sgp4_core::MinutesSinceEpoch(tsince))
            .map_err(|e| SGP4Error::PropagationError(e.to_string()))?;

        Ok(PropagationState {
            sat_name: self.tle.name.clone(),
            time_minutes: tsince,
            position: prediction.position,
            velocity: prediction.velocity,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TLE_NAME: &str = "VANGUARD 1";
    const LINE1: &str = "1 00005U 58002B   00179.78495062  .00000023  00000-0  28098-4 0  4753";
    const LINE2: &str = "2 00005  34.2682 348.7242 1859667 331.7664  19.3264 10.82419157413667";

    #[test]
    fn propagates_reference_state_at_epoch() {
        let tle =
            TLE::from_lines(TLE_NAME, LINE1, LINE2).expect("le TLE de référence doit être accepté");

        let propagator = SGP4Propagator::new(&tle).expect("l'initialisation SGP4 doit réussir");

        let state = propagator
            .propagate(0.0)
            .expect("la propagation à l'époque doit réussir");

        assert!(state.position.iter().all(|value| value.is_finite()));
        assert!(state.velocity.iter().all(|value| value.is_finite()));

        let expected_position = [7022.465293, -1400.082968, 0.039952];
        let expected_velocity = [1.893841, 6.405894, 4.534807];

        for i in 0..3 {
            assert!(
                (state.position[i] - expected_position[i]).abs() < 1e-3,
                "position[{i}]: obtenu {}, attendu {} km",
                state.position[i],
                expected_position[i]
            );
            assert!(
                (state.velocity[i] - expected_velocity[i]).abs() < 1e-6,
                "velocity[{i}]: obtenu {}, attendu {} km/s",
                state.velocity[i],
                expected_velocity[i]
            );
        }
    }

    #[test]
    fn rejects_malformed_tle() {
        let result = TLE::from_lines("TLE invalide", "ligne trop courte", "ligne trop courte");
        assert!(result.is_err());
    }
}
