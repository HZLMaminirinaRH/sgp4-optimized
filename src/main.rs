use std::fs;
use std::time::Instant;

use sgp4_re_optimised_hzlmaminirinarh::{
    parse_tle_file, propagate_batch, PropagationState, SGP4Error, SGP4Propagator,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let tle_content = fs::read_to_string("satellites.tle")?;
    let tles = parse_tle_file(&tle_content)?;

    println!("Chargement de {} satellites", tles.len());

    let propagators: Vec<SGP4Propagator> = tles
        .iter()
        .map(SGP4Propagator::new)
        .collect::<Result<_, SGP4Error>>()?;

    println!("Propagateurs initialisés: {}", propagators.len());

    let start = Instant::now();
    let results = propagate_batch(&propagators, 0.0, 1440.0, 60.0)?;
    let elapsed = start.elapsed();

    println!(
        "⏱️  Propagation de {} positions en {:.3}s",
        results.len(),
        elapsed.as_secs_f64()
    );

    save_results(&results)?;

    Ok(())
}

fn save_results(states: &[PropagationState]) -> Result<(), Box<dyn std::error::Error>> {
    let json = serde_json::to_string_pretty(states)?;
    fs::write("output.json", json)?;
    println!("Résultats sauvegardés dans output.json");
    Ok(())
}
