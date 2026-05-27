# Flow Balancing

## Goal

Flow balancing compares solved component flow rates against target flow rates.

This is the first HVAC-specific result layer above the generic hydraulic solver.

## Input

Targets are optional top-level JSON entries.

```json
{
  "targets": [
    { "component": "valve_a", "flow_m3_s": 0.003 },
    { "component": "valve_b", "flow_m3_s": 0.003 }
  ]
}
```

Rules:

- `component` must reference an existing component ID.
- `flow_m3_s` must be positive.
- target flow uses the component reference direction.

## Output

If targets are present, `run_case` returns a `balancing` section.

```json
{
  "balancing": {
    "component_count": 2,
    "rms_error_fraction": 0.37,
    "max_abs_error_fraction": 0.53,
    "components": {
      "valve_a": {
        "target_flow_m3_s": 0.003,
        "actual_flow_m3_s": 0.00307,
        "error_m3_s": 0.00007,
        "error_fraction": 0.023,
        "error_percent": 2.3,
        "abs_error_fraction": 0.023
      }
    }
  }
}
```

## Formula

Per component:

```text
error_m3_s = actual_flow_m3_s - target_flow_m3_s
error_fraction = error_m3_s / target_flow_m3_s
error_percent = error_fraction * 100
abs_error_fraction = abs(error_fraction)
```

Aggregate:

```text
rms_error_fraction = sqrt(mean(error_fraction^2))
max_abs_error_fraction = max(abs_error_fraction)
```

## Interpretation

- `error_fraction > 0`: actual flow is above target.
- `error_fraction < 0`: actual flow is below target.
- `rms_error_fraction`: overall balancing quality.
- `max_abs_error_fraction`: worst branch mismatch.

## MVP Limitations

Current balancing only reports errors. It does not yet recommend valve changes.

Next steps:

1. classify underflow/overflow branches
2. add simple textual diagnostics
3. add valve opening sweep
4. recommend valve opening adjustment
5. add pump energy score
