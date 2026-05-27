# Valve Opening Sweep

## Goal

Valve opening sweep runs the same case multiple times while changing one valve's `opening` value.

This is the first scenario-execution feature for HVAC flow balancing.

## CLI

```bash
cargo run -p oracle-1d -- sweep-valve examples/hvac_two_branch.json valve_b 0.3 1.0 0.1
```

Compact summary output:

```bash
cargo run -p oracle-1d -- sweep-valve examples/hvac_two_branch.json valve_b 0.3 1.0 0.1 --summary
```

Diagnosis/recommendation output:

```bash
cargo run -p oracle-1d -- sweep-valve examples/hvac_two_branch.json valve_b 0.3 1.0 0.1 --diagnose
```

Arguments:

```text
case        JSON case file
component   valve component ID
start       start opening, 0..=1
end         end opening, 0..=1
step        opening increment
```

Backward-compatible single-case run still works:

```bash
cargo run -p oracle-1d -- examples/hvac_two_branch.json
```

Explicit run subcommand also works:

```bash
cargo run -p oracle-1d -- run examples/hvac_two_branch.json
```

## Runtime API

```rust
let result = run_valve_opening_sweep(
    &case,
    ValveOpeningSweepSpec {
        component: "valve_b".to_string(),
        start: 0.3,
        end: 1.0,
        step: 0.1,
    },
)?;
```

## Output

The output contains all scenarios and `best_index`.

```json
{
  "component": "valve_b",
  "start": 0.3,
  "end": 1.0,
  "step": 0.1,
  "best_index": 7,
  "scenarios": [
    {
      "opening": 0.3,
      "converged": true,
      "rms_error_fraction": 0.52,
      "max_abs_error_fraction": 0.73,
      "run": { }
    }
  ]
}
```

The compact summary omits nested per-scenario full run payloads.

```json
{
  "component": "valve_b",
  "scenario_count": 8,
  "best_index": 7,
  "best_opening": 1.0,
  "best_rms_error_percent": 30.03,
  "best_max_abs_error_percent": 42.42,
  "scenarios": [
    {
      "opening": 1.0,
      "rank": 1,
      "converged": true,
      "rms_error_percent": 30.03,
      "max_abs_error_percent": 42.42
    }
  ]
}
```

Ranking metric:

```text
lowest rms_error_fraction wins
```

If no balancing targets exist, scenarios still run but no RMS score exists and `best_index` defaults to `0`.

## Diagnosis

Diagnosis output converts the best sweep result into operator-readable recommendations.

```json
{
  "component": "valve_b",
  "status": "under_target_at_full_open",
  "best_opening": 1.0,
  "best_rms_error_percent": 30.03,
  "best_max_abs_error_percent": 42.42,
  "message": "valve_b remains below target even at full opening; valve adjustment alone is insufficient.",
  "recommendations": [
    "increase pump head or pump speed",
    "reduce branch resistance: larger pipe diameter, shorter path, lower minor losses",
    "reduce competing branch flow by throttling over-supplied branches"
  ]
}
```

Possible statuses:

- `under_target_at_full_open`
- `over_target_at_min_open`
- `best_opening_found`

## Validation

The sweep rejects:

- unknown component ID
- non-valve component
- `start > end`
- `step <= 0`
- opening range outside `0..=1`

## MVP Limitations

- Single-valve sweep only.
- Uniform step only.
- No multi-parameter optimization yet.
- No CSV output yet.
- Diagnosis is rule-based and single-valve only.

Next likely extension:

- add CSV export
- add multi-valve coordinate search
- add pump/pipe sizing recommendations
