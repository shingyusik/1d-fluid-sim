use engine::{graph::validate_and_build, io::case_from_json_str};

fn assert_invalid_case(input: &str, expected_message: &str) {
    let case = case_from_json_str(input).expect("case JSON should parse");
    let err = validate_and_build(&case).expect_err("case should be invalid");
    let message = err.to_string();
    assert!(
        message.contains(expected_message),
        "expected error containing {expected_message:?}, got {message:?}"
    );
}

#[test]
fn rejects_non_positive_pipe_diameter() {
    assert_invalid_case(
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
              "id": "bad_pipe",
              "type": "pipe",
              "from": "a",
              "to": "b",
              "length_m": 10.0,
              "diameter_m": 0.0,
              "roughness_m": 0.000045
            }
          ]
        }
        "#,
        "pipe bad_pipe diameter_m must be > 0",
    );
}

#[test]
fn rejects_negative_pipe_roughness() {
    assert_invalid_case(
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
              "id": "bad_pipe",
              "type": "pipe",
              "from": "a",
              "to": "b",
              "length_m": 10.0,
              "diameter_m": 0.05,
              "roughness_m": -0.1
            }
          ]
        }
        "#,
        "pipe bad_pipe roughness_m must be >= 0",
    );
}

#[test]
fn rejects_non_positive_valve_kv() {
    assert_invalid_case(
        r#"
        {
          "version": "0.1",
          "units": "si",
          "nodes": [
            { "id": "a", "boundary": { "type": "pressure", "pressure_pa": 0.0 } },
            { "id": "b" }
          ],
          "components": [
            { "id": "bad_valve", "type": "valve", "from": "a", "to": "b", "kv": 0.0, "opening": 0.5 }
          ]
        }
        "#,
        "valve bad_valve kv must be > 0",
    );
}

#[test]
fn rejects_valve_opening_outside_unit_interval() {
    assert_invalid_case(
        r#"
        {
          "version": "0.1",
          "units": "si",
          "nodes": [
            { "id": "a", "boundary": { "type": "pressure", "pressure_pa": 0.0 } },
            { "id": "b" }
          ],
          "components": [
            { "id": "bad_valve", "type": "valve", "from": "a", "to": "b", "kv": 10.0, "opening": 1.2 }
          ]
        }
        "#,
        "valve bad_valve opening must be between 0 and 1",
    );
}

#[test]
fn rejects_non_positive_pump_curve_values() {
    assert_invalid_case(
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
              "id": "bad_pump",
              "type": "pump",
              "from": "a",
              "to": "b",
              "curve": { "type": "quadratic", "shutoff_head_pa": 0.0, "max_flow_m3_s": 0.05 }
            }
          ]
        }
        "#,
        "pump bad_pump shutoff_head_pa must be > 0",
    );
}
