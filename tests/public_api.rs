use sgp4_re_optimised_hzlmaminirinarh::{parse_tle_file, propagate_batch, SGP4Propagator};

#[test]
fn public_api_parses_and_propagates_a_tle() {
    let input = concat!(
        "VANGUARD 1\n",
        "1 00005U 58002B   00179.78495062  .00000023  00000-0  28098-4 0  4753\n",
        "2 00005  34.2682 348.7242 1859667 331.7664  19.3264 10.82419157413667\n",
    );

    let tles = parse_tle_file(input).expect("le TLE valide doit être lu");
    assert_eq!(tles.len(), 1);

    let propagators: Vec<SGP4Propagator> = tles
        .iter()
        .map(SGP4Propagator::new)
        .collect::<Result<_, _>>()
        .expect("le propagateur doit être initialisé");

    let states =
        propagate_batch(&propagators, 0.0, 120.0, 60.0).expect("la propagation doit réussir");

    assert_eq!(states.len(), 2);
    assert_eq!(states[0].sat_name, "VANGUARD 1");
    assert_eq!(states[0].time_minutes, 0.0);
    assert_eq!(states[1].time_minutes, 60.0);
}

#[test]
fn rejects_incomplete_tle_block() {
    let input = concat!(
        "VANGUARD 1\n",
        "1 00005U 58002B   00179.78495062  .00000023  00000-0  28098-4 0  4753\n",
    );

    assert!(
        parse_tle_file(input).is_err(),
        "un bloc TLE incomplet doit renvoyer une erreur"
    );
}

#[test]
fn rejects_invalid_batch_parameters() {
    let input = concat!(
        "VANGUARD 1\n",
        "1 00005U 58002B   00179.78495062  .00000023  00000-0  28098-4 0  4753\n",
        "2 00005  34.2682 348.7242 1859667 331.7664  19.3264 10.82419157413667\n",
    );
    let tle = parse_tle_file(input).unwrap().remove(0);
    let propagator = SGP4Propagator::new(&tle).unwrap();
    let propagators = [propagator];

    assert!(propagate_batch(&propagators, 0.0, 120.0, 0.0).is_err());
    assert!(propagate_batch(&propagators, f64::NAN, 120.0, 60.0).is_err());
    assert!(propagate_batch(&propagators, 120.0, 0.0, 60.0).is_err());
    let states = propagate_batch(&propagators, 0.0, 100_001.0, 1.0).expect(
        "une demande supérieure à 100 000 états ne doit pas être rejetée par un plafond fixe",
    );
    assert_eq!(states.len(), 100_001);
}
