use engine::{
    diagnose_valve_opening_sweep, io::case_from_json_str, run_valve_opening_sweep,
    ValveOpeningSweepSpec,
};

#[test]
fn diagnoses_valve_sweep_when_best_opening_still_under_target() {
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

    let diagnosis = diagnose_valve_opening_sweep(&sweep);

    assert_eq!(diagnosis.component, "valve_b");
    assert_eq!(diagnosis.best_opening, 1.0);
    assert_eq!(diagnosis.status, "under_target_at_full_open");
    assert!(
        diagnosis
            .message
            .contains("valve_b remains below target even at full opening"),
        "unexpected message: {}",
        diagnosis.message
    );
    assert!(
        diagnosis
            .recommendations
            .iter()
            .any(|item| item.contains("increase pump head")),
        "recommendation should mention pump head: {:?}",
        diagnosis.recommendations
    );
    assert!(
        diagnosis
            .recommendations
            .iter()
            .any(|item| item.contains("reduce branch resistance")),
        "recommendation should mention branch resistance: {:?}",
        diagnosis.recommendations
    );
}
