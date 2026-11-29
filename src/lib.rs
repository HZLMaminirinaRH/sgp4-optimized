mod errors;
mod sgp4;
mod tle;

pub use errors::SGP4Error;
pub use sgp4::{PropagationState, SGP4Propagator};
pub use tle::TLE;

/// Parse un fichier TLE composé de blocs de trois lignes : nom, ligne 1, ligne 2.
pub fn parse_tle_file(content: &str) -> Result<Vec<TLE>, SGP4Error> {
    let lines: Vec<&str> = content.lines().collect();
    if lines.len() % 3 != 0 {
        return Err(SGP4Error::ParseError(
            "Le fichier TLE se termine par un bloc incomplet".into(),
        ));
    }

    let mut tles = Vec::new();
    let mut i = 0;

    while i + 2 < lines.len() {
        tles.push(TLE::from_lines(
            lines[i].trim(),
            lines[i + 1],
            lines[i + 2],
        )?);
        i += 3;
    }

    Ok(tles)
}

/// Propage chaque satellite aux offsets demandés, en parallélisant les instants.
pub fn propagate_batch(
    propagators: &[SGP4Propagator],
    start_minutes: f64,
    end_minutes: f64,
    step_minutes: f64,
) -> Result<Vec<PropagationState>, SGP4Error> {
    use rayon::prelude::*;

    if !start_minutes.is_finite()
        || !end_minutes.is_finite()
        || !step_minutes.is_finite()
        || step_minutes <= 0.0
        || end_minutes < start_minutes
    {
        return Err(SGP4Error::ParseError(
            "Offsets invalides : ils doivent être finis, avec un pas positif et une fin >= début"
                .into(),
        ));
    }

    if propagators.is_empty() {
        return Ok(Vec::new());
    }

    let raw_steps = (end_minutes - start_minutes) / step_minutes;
    if !raw_steps.is_finite() || raw_steps >= usize::MAX as f64 {
        return Err(SGP4Error::ParseError(
            "Nombre d’instants demandé non représentable".into(),
        ));
    }

    let steps = raw_steps as usize;
    let requested_states = steps
        .checked_mul(propagators.len())
        .ok_or_else(|| SGP4Error::ParseError("Nombre d’états demandé non représentable".into()))?;

    let mut times = Vec::new();
    times
        .try_reserve_exact(steps)
        .map_err(|e| SGP4Error::ParseError(format!("Allocation des instants impossible : {e}")))?;
    times.extend((0..steps).map(|i| start_minutes + i as f64 * step_minutes));

    let mut all_states = Vec::new();
    all_states
        .try_reserve_exact(requested_states)
        .map_err(|e| SGP4Error::ParseError(format!("Allocation des états impossible : {e}")))?;

    for propagator in propagators {
        let mut states: Vec<Result<PropagationState, SGP4Error>> = Vec::new();
        states.try_reserve_exact(steps).map_err(|e| {
            SGP4Error::ParseError(format!(
                "Allocation des résultats temporaires impossible : {e}"
            ))
        })?;

        times
            .par_iter()
            .map(|&t| propagator.propagate(t))
            .collect_into_vec(&mut states);

        for state in states {
            all_states.push(state?);
        }
    }

    Ok(all_states)
}
