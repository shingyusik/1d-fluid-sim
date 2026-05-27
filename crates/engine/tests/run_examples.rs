use engine::{io::case_from_json_str, run_case};

#[test]
fn runs_simple_loop_fixture() {
    let input = include_str!("../../../examples/hvac_simple_loop.json");
    let case = case_from_json_str(input).expect("case parses");
    let result = run_case(&case).expect("case runs");
    assert_eq!(result.case_version, "0.1");
    assert!(result.solver.components.contains_key("pump_1"));
    assert!(result.solver.components.contains_key("pipe_supply"));
}
