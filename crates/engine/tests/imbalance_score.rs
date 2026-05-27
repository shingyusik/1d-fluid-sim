use engine::{io::case_from_json_str, run_case};

const TOL: f64 = 1e-9;

#[test]
fn computes_branch_flow_imbalance_against_targets() {
    let case = case_from_json_str(
        r#"
        {
          "version": "0.1",
          "units": "si",
          "nodes": [
            { "id": "pump_inlet", "boundary": { "type": "pressure", "pressure_pa": 0.0 } },
            { "id": "supply_header" },
            { "id": "branch_a" },
            { "id": "branch_b" },
            { "id": "return_header", "boundary": { "type": "pressure", "pressure_pa": 0.0 } }
          ],
          "components": [
            {
              "id": "pump_1",
              "type": "pump",
              "from": "pump_inlet",
              "to": "supply_header",
              "curve": { "type": "quadratic", "shutoff_head_pa": 220000.0, "max_flow_m3_s": 0.08 }
            },
            {
              "id": "pipe_a_supply",
              "type": "pipe",
              "from": "supply_header",
              "to": "branch_a",
              "length_m": 50.0,
              "diameter_m": 0.04,
              "roughness_m": 0.000045,
              "minor_loss_k": 1.0
            },
            {
              "id": "valve_a",
              "type": "valve",
              "from": "branch_a",
              "to": "return_header",
              "kv": 12.0,
              "opening": 0.8
            },
            {
              "id": "pipe_b_supply",
              "type": "pipe",
              "from": "supply_header",
              "to": "branch_b",
              "length_m": 90.0,
              "diameter_m": 0.032,
              "roughness_m": 0.000045,
              "minor_loss_k": 1.0
            },
            {
              "id": "valve_b",
              "type": "valve",
              "from": "branch_b",
              "to": "return_header",
              "kv": 8.0,
              "opening": 0.6
            }
          ],
          "targets": [
            { "component": "valve_a", "flow_m3_s": 0.0030 },
            { "component": "valve_b", "flow_m3_s": 0.0030 }
          ]
        }
        "#,
    )
    .expect("case parses");

    let result = run_case(&case).expect("case runs");
    let balancing = result.balancing.expect("balancing result should exist");

    let valve_a = balancing
        .components
        .get("valve_a")
        .expect("valve_a balancing");
    let valve_b = balancing
        .components
        .get("valve_b")
        .expect("valve_b balancing");

    let actual_a = result.solver.components["valve_a"].flow_m3_s;
    let actual_b = result.solver.components["valve_b"].flow_m3_s;

    assert_close(valve_a.target_flow_m3_s, 0.0030, TOL);
    assert_close(valve_a.actual_flow_m3_s, actual_a, TOL);
    assert_close(valve_a.error_m3_s, actual_a - 0.0030, TOL);
    assert_close(valve_a.error_fraction, (actual_a - 0.0030) / 0.0030, TOL);

    assert_close(valve_b.target_flow_m3_s, 0.0030, TOL);
    assert_close(valve_b.actual_flow_m3_s, actual_b, TOL);
    assert_close(valve_b.error_m3_s, actual_b - 0.0030, TOL);
    assert_close(valve_b.error_fraction, (actual_b - 0.0030) / 0.0030, TOL);

    let expected_rms =
        (((valve_a.error_fraction).powi(2) + (valve_b.error_fraction).powi(2)) / 2.0).sqrt();
    assert_close(balancing.rms_error_fraction, expected_rms, TOL);
    assert_close(
        balancing.max_abs_error_fraction,
        valve_a
            .error_fraction
            .abs()
            .max(valve_b.error_fraction.abs()),
        TOL,
    );
}

#[test]
fn rejects_target_for_unknown_component() {
    let case = case_from_json_str(
        r#"
        {
          "version": "0.1",
          "units": "si",
          "nodes": [
            { "id": "a", "boundary": { "type": "pressure", "pressure_pa": 0.0 } },
            { "id": "b" }
          ],
          "components": [
            {
              "id": "pipe_1",
              "type": "pipe",
              "from": "a",
              "to": "b",
              "length_m": 10.0,
              "diameter_m": 0.05,
              "roughness_m": 0.000045
            }
          ],
          "targets": [
            { "component": "missing", "flow_m3_s": 0.0030 }
          ]
        }
        "#,
    )
    .expect("case parses");

    let err = run_case(&case).expect_err("unknown target component should fail");
    assert!(
        err.to_string()
            .contains("target references unknown component: missing"),
        "unexpected error: {err}"
    );
}

fn assert_close(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "actual {actual} != expected {expected} within tolerance {tolerance}"
    );
}
