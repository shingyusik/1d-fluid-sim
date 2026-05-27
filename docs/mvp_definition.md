# MVP Definition

## Purpose

This document fixes the MVP boundary for the 1D fluid simulation project.

The MVP must stay narrow. New ideas discovered during development are not automatically part of the MVP. If a feature is not listed in the MVP acceptance criteria below, it is Post-MVP unless this document is explicitly updated.

## MVP Product Statement

The MVP is a Rust-only command-line backend that solves a small steady-state HVAC chilled/hot water piping network and reports whether branch flow targets are balanced.

In one sentence:

> Given a JSON model of a small HVAC hydronic network, compute steady-state pipe/valve/pump flows and pressures, compare selected component flows against target flows, and report imbalance.

## Primary User Scenario

An engineer has a simple HVAC water piping network with:

- one or more pressure boundary nodes
- pipes
- pump
- balancing/control valves
- target branch flow rates

The engineer wants to answer:

1. What are the solved component flow rates and node pressures?
2. Are target branch flows met?
3. Which target components are under/over target?
4. For one selected valve, how does changing opening affect imbalance?

## MVP Acceptance Criteria

MVP is complete when all criteria below pass.

### 1. Input/Output

- Accept JSON case input from CLI.
- Emit JSON output from CLI.
- Use SI units only.
- JSON fields with physical quantities include unit suffixes where practical, e.g. `pressure_pa`, `flow_m3_s`, `length_m`.

### 2. Network Model

- Represent a graph of nodes and components.
- Validate:
  - unique node IDs
  - unique component IDs
  - component endpoints exist
  - at least one pressure boundary node exists
  - target component IDs exist

### 3. Physics Scope

- Steady-state only.
- Incompressible liquid hydraulics only.
- No thermal calculation.
- No transient calculation.
- Pressure-flow sign convention is fixed by `docs/physics_and_units.md`.

### 4. Components

MVP includes only:

- pressure boundary node
- pipe: Darcy-Weisbach pressure drop
- pump: quadratic pressure gain curve
- valve: simplified Kv pressure drop with opening

No dynamic plugin system is required for MVP.

### 5. Solver

- Rust-only solver.
- Mixed pressure + component-flow formulation.
- Newton-Raphson iteration is acceptable.
- Numerical Jacobian is acceptable.
- Dense linear solve is acceptable.
- Must converge on included example cases.

### 6. Flow Balancing

- Optional `targets` section in JSON input.
- For each target component, output:
  - target flow
  - actual flow
  - error
  - error percent
- Output aggregate imbalance:
  - RMS error fraction
  - max absolute error fraction

### 7. Scenario Execution

MVP includes only one scenario tool:

- single-valve opening sweep

Required sweep outputs:

- full JSON sweep result
- compact summary output
- rule-based diagnosis output

### 8. Examples

MVP includes at least:

- simple loop example
- two-branch HVAC balancing example with targets

### 9. Tests

MVP must pass:

```bash
cargo fmt
cargo test
cargo run -p oracle-1d -- examples/hvac_simple_loop.json
cargo run -p oracle-1d -- examples/hvac_two_branch.json
cargo run -p oracle-1d -- sweep-valve examples/hvac_two_branch.json valve_b 0.3 1.0 0.1 --summary
cargo run -p oracle-1d -- sweep-valve examples/hvac_two_branch.json valve_b 0.3 1.0 0.1 --diagnose
```

### 10. Documentation

MVP documentation must include:

- `docs/mvp_definition.md`
- `docs/architecture.md`
- `docs/case_format.md`
- `docs/physics_and_units.md`
- `docs/component_model.md`
- `docs/solver_design.md`
- `docs/flow_balancing.md`
- `docs/valve_opening_sweep.md`

## Explicitly Out of MVP

The following are Post-MVP and must not be required for MVP completion:

- GUI or web UI
- Python scripts/notebooks
- C++ backend or FFI
- thermal load/temperature model
- transient simulation
- BMS integration
- automatic pipe sizing
- automatic pump sizing
- multi-valve optimization
- pump speed/head sweep
- CSV export
- report generation
- database/project file management
- dynamic plugin loading
- sparse matrix solver
- analytic Jacobian
- large network performance optimization
- calibration against measured field data

## MVP Completion Status

Current status: MVP complete against the acceptance criteria in this document.

Completed:

- Rust workspace and CLI
- JSON case input/output
- graph validation
- pipe/pump/valve component equations
- steady-state mixed pressure + flow solver
- simple loop example
- two-branch HVAC example with targets
- target-flow imbalance scoring
- single-valve opening sweep
- compact sweep summary
- rule-based sweep diagnosis
- tests for validation, physics invariants, balancing, sweep, summary, diagnosis
- README points to this document as the scope authority

No additional feature work is required for MVP completion.

Any future feature request outside the acceptance criteria above is Post-MVP unless this document is explicitly updated.

## Scope Control Rule

If a new idea appears, classify it before implementing:

- **MVP fix**: needed to satisfy acceptance criteria above.
- **MVP polish**: improves clarity/usability without changing scope.
- **Post-MVP**: useful, but not required for MVP completion.

Only MVP fixes and small MVP polish should be done before declaring MVP complete.
