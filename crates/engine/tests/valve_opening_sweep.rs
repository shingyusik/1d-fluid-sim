use engine::{io::case_from_json_str, run_valve_opening_sweep, ValveOpeningSweepSpec};

#[test]
fn valve_opening_sweep_returns_ranked_scenarios_and_best_result() {
    let case = case_from_json_str(include_str!("../../../examples/hvac_two_branch.json"))
        .expect("case parses");

    let result = run_valve_opening_sweep(
        &case,
        ValveOpeningSweepSpec {
            component: "valve_b".to_string(),
            start: 0.3,
            end: 1.0,
            step: 0.1,
        },
    )
    .expect("sweep runs");

    assert_eq!(result.component, "valve_b");
    assert_eq!(result.scenarios.len(), 8);
    assert!(result.best_index < result.scenarios.len());

    let best = &result.scenarios[result.best_index];
    for scenario in &result.scenarios {
        assert!(scenario.opening >= 0.3 - 1e-12);
        assert!(scenario.opening <= 1.0 + 1e-12);
        assert!(scenario.converged);
        assert!(scenario.rms_error_fraction.is_some());
        assert!(
            best.rms_error_fraction.unwrap() <= scenario.rms_error_fraction.unwrap() + 1e-12,
            "best scenario should have the lowest RMS imbalance"
        );
    }
}

#[test]
fn valve_opening_sweep_rejects_non_valve_component() {
    let case = case_from_json_str(include_str!("../../../examples/hvac_two_branch.json"))
        .expect("case parses");

    let err = run_valve_opening_sweep(
        &case,
        ValveOpeningSweepSpec {
            component: "pipe_b_supply".to_string(),
            start: 0.3,
            end: 1.0,
            step: 0.1,
        },
    )
    .expect_err("non-valve sweep should fail");

    assert!(
        err.to_string()
            .contains("component is not a valve: pipe_b_supply"),
        "unexpected error: {err}"
    );
}

#[test]
fn valve_opening_sweep_rejects_invalid_range() {
    let case = case_from_json_str(include_str!("../../../examples/hvac_two_branch.json"))
        .expect("case parses");

    let err = run_valve_opening_sweep(
        &case,
        ValveOpeningSweepSpec {
            component: "valve_b".to_string(),
            start: 1.0,
            end: 0.3,
            step: 0.1,
        },
    )
    .expect_err("invalid range should fail");

    assert!(
        err.to_string().contains("sweep start must be <= end"),
        "unexpected error: {err}"
    );
}
