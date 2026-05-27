use engine::{
    io::case_from_json_str, run_valve_opening_sweep, summarize_valve_opening_sweep,
    ValveOpeningSweepSpec,
};

#[test]
fn compact_summary_extracts_best_opening_and_scenario_scores() {
    let case = case_from_json_str(include_str!("../../../examples/hvac_two_branch.json"))
        .expect("case parses");
    let sweep = run_valve_opening_sweep(
        &case,
        ValveOpeningSweepSpec {
            component: "valve_b".to_string(),
            start: 0.3,
            end: 1.0,
            step: 0.1,
        },
    )
    .expect("sweep runs");

    let summary = summarize_valve_opening_sweep(&sweep);

    assert_eq!(summary.component, "valve_b");
    assert_eq!(summary.scenario_count, 8);
    assert_eq!(
        summary.best_opening,
        sweep.scenarios[sweep.best_index].opening
    );
    assert_eq!(summary.scenarios.len(), sweep.scenarios.len());

    let best = &summary.scenarios[summary.best_index];
    assert_eq!(best.opening, summary.best_opening);
    assert_eq!(best.rank, 1);
    assert_eq!(summary.best_rms_error_fraction, best.rms_error_fraction);
    assert_eq!(
        summary.best_max_abs_error_fraction,
        best.max_abs_error_fraction
    );

    for scenario in &summary.scenarios {
        assert!(scenario.rms_error_percent.is_some());
        assert!(scenario.max_abs_error_percent.is_some());
        assert!(scenario.rank >= 1);
    }
}
