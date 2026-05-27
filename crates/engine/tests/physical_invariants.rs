use engine::{
    components::{pipe_pressure_drop_pa, pump_pressure_gain_pa, valve_pressure_drop_pa},
    io::case_from_json_str,
    model::Component,
    run_case,
};

const FLOW_TOL: f64 = 1e-8;
const PRESSURE_TOL_PA: f64 = 1e-3;

fn component<'a>(case: &'a engine::model::Case, id: &str) -> &'a Component {
    case.components
        .iter()
        .find(|component| component.id() == id)
        .unwrap_or_else(|| panic!("missing component {id}"))
}

#[test]
fn simple_loop_satisfies_series_flow_and_pressure_relations() {
    let case = case_from_json_str(include_str!("../../../examples/hvac_simple_loop.json"))
        .expect("case parses");
    let result = run_case(&case).expect("case runs").solver;
    assert!(result.converged, "solver should converge: {result:?}");

    let pump = result.components.get("pump_1").expect("pump result");
    let pipe = result.components.get("pipe_supply").expect("pipe result");

    assert_close(pump.flow_m3_s, pipe.flow_m3_s, FLOW_TOL);
    assert!(
        pump.flow_m3_s > 0.0,
        "pump flow should follow inlet->outlet direction"
    );
    assert!(pipe.pressure_delta_pa > 0.0, "pipe should consume pressure");
    assert!(pump.pressure_delta_pa < 0.0, "pump should raise pressure");

    let Component::Pipe {
        length_m,
        diameter_m,
        roughness_m,
        minor_loss_k,
        ..
    } = component(&case, "pipe_supply")
    else {
        panic!("pipe_supply should be a pipe");
    };
    let pipe_loss = pipe_pressure_drop_pa(
        pipe.flow_m3_s,
        *length_m,
        *diameter_m,
        *roughness_m,
        *minor_loss_k,
    );
    assert_close(pipe.pressure_delta_pa, pipe_loss, PRESSURE_TOL_PA);

    let Component::Pump { curve, .. } = component(&case, "pump_1") else {
        panic!("pump_1 should be a pump");
    };
    let pump_gain = pump_pressure_gain_pa(pump.flow_m3_s, curve);
    assert_close(pump.pressure_delta_pa, -pump_gain, PRESSURE_TOL_PA);
}

#[test]
fn two_branch_network_satisfies_mass_balance_and_component_relations() {
    let case = case_from_json_str(include_str!("../../../examples/hvac_two_branch.json"))
        .expect("case parses");
    let result = run_case(&case).expect("case runs").solver;
    assert!(result.converged, "solver should converge: {result:?}");

    let pump = result.components.get("pump_1").expect("pump result");
    let pipe_a = result
        .components
        .get("pipe_a_supply")
        .expect("pipe a result");
    let valve_a = result.components.get("valve_a").expect("valve a result");
    let pipe_b = result
        .components
        .get("pipe_b_supply")
        .expect("pipe b result");
    let valve_b = result.components.get("valve_b").expect("valve b result");

    assert_close(
        pump.flow_m3_s,
        pipe_a.flow_m3_s + pipe_b.flow_m3_s,
        FLOW_TOL,
    );
    assert_close(pipe_a.flow_m3_s, valve_a.flow_m3_s, FLOW_TOL);
    assert_close(pipe_b.flow_m3_s, valve_b.flow_m3_s, FLOW_TOL);

    assert!(pump.pressure_delta_pa < 0.0, "pump should raise pressure");
    for id in ["pipe_a_supply", "pipe_b_supply", "valve_a", "valve_b"] {
        let result = result.components.get(id).expect("component result");
        assert!(
            result.pressure_delta_pa > 0.0,
            "{id} should consume pressure: {result:?}"
        );
    }

    assert_component_relation(&case, &result, "pipe_a_supply");
    assert_component_relation(&case, &result, "pipe_b_supply");
    assert_component_relation(&case, &result, "valve_a");
    assert_component_relation(&case, &result, "valve_b");
    assert_component_relation(&case, &result, "pump_1");
}

fn assert_component_relation(
    case: &engine::model::Case,
    result: &engine::solver::SolverResult,
    id: &str,
) {
    let component_result = result.components.get(id).expect("component result");
    let expected_delta = match component(case, id) {
        Component::Pipe {
            length_m,
            diameter_m,
            roughness_m,
            minor_loss_k,
            ..
        } => pipe_pressure_drop_pa(
            component_result.flow_m3_s,
            *length_m,
            *diameter_m,
            *roughness_m,
            *minor_loss_k,
        ),
        Component::Valve { kv, opening, .. } => {
            valve_pressure_drop_pa(component_result.flow_m3_s, *kv, *opening)
        }
        Component::Pump { curve, .. } => -pump_pressure_gain_pa(component_result.flow_m3_s, curve),
    };
    assert_close(
        component_result.pressure_delta_pa,
        expected_delta,
        PRESSURE_TOL_PA,
    );
}

fn assert_close(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "actual {actual} != expected {expected} within tolerance {tolerance}"
    );
}
