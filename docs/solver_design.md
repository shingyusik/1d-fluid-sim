# Solver Design

## Goal

The MVP solver computes steady-state hydraulic flow distribution for building HVAC chilled/hot water networks.

The first target problem is flow balancing in a 1D network containing:

- pressure boundary nodes
- pipes
- pumps
- valves

The solver is intentionally Rust-only and does not depend on Python or C++.

For the binding project-wide physics, unit, sign, pressure-delta, and residual conventions, see `docs/physics_and_units.md`. This document focuses on solver formulation under those conventions.

## Scope

Included in MVP:

- incompressible water hydraulics
- steady-state solution
- general graph network topology
- mixed pressure + flow formulation
- JSON case input and JSON result output
- built-in pipe, pump, and valve equations

Excluded from MVP:

- transient simulation
- temperature and heat transfer
- compressible flow
- cavitation/NPSH checks
- control loops
- optimization
- sparse matrix solver
- analytic Jacobian

## Network Model

A case is represented as a directed graph.

```text
node --component--> node
```

Each component has a declared direction from `from` to `to`.
A positive flow means flow in the declared direction.
A negative flow means reverse flow.

Nodes may have a pressure boundary condition. Nodes without a pressure boundary are internal unknown-pressure nodes.

## Unknowns

The solver uses a mixed pressure + flow formulation.

Unknown vector:

```text
x = [P_internal_nodes..., Q_components...]
```

Where:

- `P_i`: pressure at an internal node, Pa
- `Q_e`: flow through component edge `e`, m³/s

Pressure boundary nodes are not unknowns. Their pressure is fixed by the case input.

## Equations

The residual vector contains two groups of equations.

### 1. Component pressure-flow equations

One residual equation per component.

General form:

```text
R_component = pressure relation error
```

For a component from node `a` to node `b`:

```text
ΔP = P_a - P_b
```

Positive `ΔP` means pressure decreases along the declared component direction.

Component residual examples:

```text
Pipe:  R = ΔP - ΔP_pipe(Q)
Valve: R = ΔP - ΔP_valve(Q)
Pump:  R = ΔP + ΔP_pump_gain(Q)
```

Pump uses `+ gain` because a pump increases pressure from inlet to outlet, so for a pump from inlet to outlet:

```text
P_from - P_to = -gain
```

Therefore:

```text
R = (P_from - P_to) + gain(Q)
```

### 2. Node mass conservation equations

One residual equation per internal node.

```text
Σ Q_in - Σ Q_out = 0
```

Implementation convention:

- For component `from -> to` with flow `Q`:
  - mass at `from` decreases by `Q`
  - mass at `to` increases by `Q`

Pressure boundary nodes do not get mass conservation equations in MVP. They can supply or absorb whatever flow the network requires.

## Equation Count

For a connected, well-posed case:

```text
unknown count = internal_node_count + component_count
residual count = component_count + internal_node_count
```

So the nonlinear system is square.

## Residual Scaling

Residuals are scaled before Newton solving.

Current constants:

```text
PRESSURE_SCALE = 100000 Pa
FLOW_SCALE     = 0.01 m³/s
```

Component pressure residuals are divided by `PRESSURE_SCALE`.
Mass balance residuals are divided by `FLOW_SCALE`.

Purpose:

- pressure equations and flow equations have comparable magnitude
- Newton convergence is less sensitive to unit scale

These constants are MVP defaults and may later become solver options.

## Nonlinear Solver

Current solver:

```text
Newton-Raphson
  -> numerical Jacobian
  -> dense Gaussian elimination
  -> damping line search
```

Algorithm:

```text
1. Build initial unknown vector x
2. Evaluate residual r(x)
3. Stop if ||r||∞ < tolerance
4. Build numerical Jacobian J(x)
5. Solve J dx = -r
6. Try damped update x_new = x + α dx
7. Accept update if residual improves
8. Repeat until convergence or max iterations
```

Default options:

```text
max_iterations = 40
tolerance      = 1e-8
damping        = 1.0
```

## Numerical Jacobian

The MVP uses finite differences.

For each unknown column `j`:

```text
J[:, j] = (r(x + h e_j) - r(x)) / h
```

Step size:

```text
h = max(abs(x_j) * 1e-6, 1e-7)
```

Advantages:

- simple implementation
- easy to extend with new components
- good enough for small HVAC networks

Limitations:

- slower than analytic Jacobian
- less accurate near nonsmooth component equations
- not suitable for very large networks

## Linear Solver

The MVP uses dense Gaussian elimination with partial pivoting.

Advantages:

- no external dependency
- easy to inspect and debug
- sufficient for small networks

Limitations:

- O(n³) complexity
- not suitable for large building networks or batch optimization

Future direction:

- analytic Jacobian
- sparse matrix assembly
- sparse linear solver crate evaluation
- optional scenario-level parallelization with Rayon

## Initial Guess

Current initial guess:

```text
internal node pressure = 100000 Pa
component flow         = 0.01 m³/s
```

This is acceptable for early examples, but not robust for all cases.

Future improvements:

- pressure initialization from boundary pressures
- flow initialization from nominal pump/valve values
- topology-based initial guesses
- warm start from previous scenario

## Convergence Output

The solver reports:

- `converged`
- `iterations`
- `residual_norm`
- per-node pressure
- per-component flow
- per-component pressure delta
- diagnostics

`pressure_delta_pa` is always:

```text
P_from - P_to
```

## Known MVP Limitations

- Multiple pressure boundaries can overconstrain or create unintuitive source/sink behavior if not physically intended.
- There is no check yet for disconnected subgraphs.
- Dense solving will not scale to large networks.
- Component equations are simplified.
- Pump operating limits are not enforced beyond the quadratic curve value.
- Valve model is simplified and assumes water-like specific gravity.
- No target-flow balancing metric yet.

## Near-Term Solver Tasks

Recommended next solver work:

1. Add stronger topology validation:
   - disconnected network detection
   - component endpoint checks already exist
   - pressure boundary per connected component
2. Add regression tests for mass balance and pressure-flow residuals.
3. Add solver failure tests for singular/ill-posed cases.
4. Add target flow and imbalance scoring.
5. Add analytic derivative functions per component.
6. Replace dense Jacobian path with sparse assembly when needed.
