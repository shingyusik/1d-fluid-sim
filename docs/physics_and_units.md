# Physics and Units Convention

## Purpose

This document fixes the physical conventions for the MVP 1D fluid simulator.

These conventions are binding for:

- JSON case format
- component equations
- solver residuals
- test expectations
- JSON result interpretation
- future balancing and optimization features

If code and this document disagree, treat this document as the design source of truth and update code or tests accordingly.

## MVP Physical Scope

The MVP solves steady-state hydraulic flow in building HVAC chilled/hot water networks.

Assumptions:

- fluid is incompressible water
- flow is one-dimensional along components
- solution is steady-state
- no thermal calculation yet
- no transient inertia/storage yet
- no control loop dynamics yet
- no cavitation or two-phase flow yet

## Unit System

The MVP uses SI units only.

### Base quantities

- length: `m`
- mass: `kg`
- time: `s`

### Hydraulic quantities

- pressure: `Pa`
- pressure difference: `Pa`
- volumetric flow rate: `m3/s`
- density: `kg/m3`
- dynamic viscosity: `Pa*s`
- roughness: `m`
- velocity: `m/s`
- area: `m2`
- pump pressure gain: `Pa`
- valve Kv: `m3/h at 1 bar pressure drop`

### JSON naming convention

Use unit suffixes in JSON fields.

Examples:

```json
{
  "pressure_pa": 100000.0,
  "flow_m3_s": 0.01,
  "length_m": 50.0,
  "diameter_m": 0.05,
  "roughness_m": 0.000045
}
```

Do not introduce un-suffixed physical fields such as `pressure`, `flow`, or `length`.

## Fluid Properties

MVP hard-coded water properties:

```text
rho = 997.0 kg/m3
mu  = 0.00089 Pa*s
```

Meaning:

- `rho`: water density near room temperature
- `mu`: dynamic viscosity near room temperature

Future direction:

- move fluid properties into case-level JSON
- allow named fluids later
- allow temperature-dependent properties when thermal model exists

## Graph Direction Convention

Every component has an explicit direction.

```text
from -> to
```

The direction is a reference direction, not a guarantee that real flow will follow it.

Flow sign:

```text
Q > 0: flow from `from` to `to`
Q < 0: reverse flow from `to` to `from`
Q = 0: no flow
```

This applies to all components: pipes, pumps, valves, and future components.

## Pressure Delta Convention

For every component:

```text
pressure_delta_pa = P_from - P_to
```

Interpretation:

```text
pressure_delta_pa > 0: pressure drop from `from` to `to`
pressure_delta_pa < 0: pressure rise from `from` to `to`
pressure_delta_pa = 0: equal endpoint pressures
```

This exact value is reported in JSON results.

Do not report pump head as `pressure_delta_pa`. Pump head/gain is a component-specific value. The universal result field remains `P_from - P_to`.

## Passive Loss Convention

Passive components consume pressure in the direction of positive flow.

For passive loss components:

```text
loss(Q) = sign(Q) * positive_loss(abs(Q))
```

Residual:

```text
R = (P_from - P_to) - loss(Q)
```

At solution:

```text
P_from - P_to = loss(Q)
```

Therefore:

- positive flow normally gives positive pressure delta
- reverse flow normally gives negative pressure delta

MVP passive loss components:

- pipe
- valve

## Pump Gain Convention

A pump raises pressure in the direction of positive flow.

For a pump declared as:

```text
inlet -> outlet
```

Positive operating flow means:

```text
P_outlet > P_inlet
```

Universal pressure delta is still:

```text
P_from - P_to = P_inlet - P_outlet
```

So normal pump operation has:

```text
pressure_delta_pa < 0
```

Pump residual:

```text
R = (P_from - P_to) + gain(Q)
```

At solution:

```text
P_from - P_to = -gain(Q)
```

Do not flip the pump endpoint convention to make pressure delta positive. Pump `from` should remain inlet and pump `to` should remain outlet.

## Node Mass Balance Convention

For a component with reference direction:

```text
from -> to
```

and flow `Q`:

```text
mass[from] -= Q
mass[to]   += Q
```

For every internal node:

```text
sum(Q_in) - sum(Q_out) = 0
```

Pressure boundary nodes do not receive mass balance equations in MVP. They act as ideal sources/sinks.

## Pressure Boundary Convention

A pressure boundary fixes pressure at a node.

Example:

```json
{
  "id": "return_header",
  "boundary": {
    "type": "pressure",
    "pressure_pa": 0.0
  }
}
```

Rules:

- pressure boundary pressure is absolute/reference pressure in Pa
- at least one pressure boundary is required
- pressure boundary nodes are excluded from pressure unknowns
- pressure boundary nodes can supply or absorb flow

MVP allows multiple pressure boundaries. Use with care: they define external references/sources/sinks.

## Pipe Equation Convention

Pipe loss uses Darcy-Weisbach.

```text
A = pi * D^2 / 4
v = Q / A
Re = rho * abs(v) * D / mu
loss(Q) = sign(Q) * (f * L/D + K) * rho * v^2 / 2
```

Where:

- `D`: pipe diameter, m
- `L`: pipe length, m
- `K`: minor loss coefficient
- `f`: Darcy friction factor

Friction factor convention:

```text
if Re < 1:
    f = 0
else if Re < 2300:
    f = 64 / Re
else:
    f = 0.25 / [log10(roughness/D/3.7 + 5.74/Re^0.9)]^2
```

Validation target:

- `length_m > 0`
- `diameter_m > 0`
- `roughness_m >= 0`
- `minor_loss_k >= 0`

## Valve Equation Convention

Valve uses simplified Kv equation.

Kv definition:

```text
Kv = m3/h flow at 1 bar pressure drop for water
```

MVP effective Kv:

```text
effective_Kv = kv * max(opening, 0.01)
```

Flow conversion:

```text
Q_m3_h = Q_m3_s * 3600
```

Pressure loss:

```text
loss_bar = (Q_m3_h / effective_Kv)^2
loss_pa  = sign(Q) * loss_bar * 100000
```

Validation target:

- `kv > 0`
- `0 <= opening <= 1`

MVP numerical floor:

```text
opening_floor = 0.01
```

This is numerical regularization, not a physical closed-valve model.

## Pump Equation Convention

MVP pump uses a quadratic pressure-gain curve.

```text
gain(Q) = shutoff_head_pa * (1 - (abs(Q) / max_flow_m3_s)^2)
```

Validation target:

- `shutoff_head_pa > 0`
- `max_flow_m3_s > 0`

Current behavior:

- curve evaluation uses `abs(Q)`
- reverse-flow prevention is not enforced
- gain can become negative above max flow

Future diagnostics:

- warn when `abs(Q) > max_flow_m3_s`
- warn when gain becomes negative
- support speed ratio and affinity laws
- support pump power and efficiency

## Residual Scaling Convention

Solver residuals are dimensionless after scaling.

Current scales:

```text
PRESSURE_SCALE = 100000 Pa
FLOW_SCALE     = 0.01 m3/s
```

Component residual:

```text
R_component_scaled = R_component_pa / PRESSURE_SCALE
```

Mass residual:

```text
R_mass_scaled = R_mass_m3_s / FLOW_SCALE
```

The convergence norm is infinity norm of scaled residuals.

## JSON Result Convention

Result fields must preserve solver conventions.

Node result:

```json
{
  "pressure_pa": 196565.45
}
```

Component result:

```json
{
  "flow_m3_s": 0.00655,
  "pressure_delta_pa": 196565.45
}
```

Meaning:

- `flow_m3_s`: signed by component reference direction
- `pressure_delta_pa`: always `P_from - P_to`

Do not infer component type from pressure sign alone. Pump pressure delta is normally negative under normal operation.

## Test Convention

Tests should assert physical invariants, not only successful execution.

Required invariant categories:

1. Direction and mass balance
   - series components have equal flow
   - branch junction satisfies inflow equals outflow

2. Component residuals
   - pipe: `P_from - P_to ≈ pipe_loss(Q)`
   - valve: `P_from - P_to ≈ valve_loss(Q)`
   - pump: `P_from - P_to ≈ -pump_gain(Q)`

3. Boundary behavior
   - pressure boundary pressure remains fixed
   - internal node pressures are solved values

4. Sign convention
   - passive component with positive flow has positive pressure delta
   - pump with positive flow has negative pressure delta

5. Validation
   - duplicate IDs fail
   - unknown endpoints fail
   - missing pressure boundary fails

## Future Changes Policy

If any convention changes:

1. update this document first
2. update component/solver docs
3. update tests to lock the new convention
4. update JSON examples if field semantics changed
5. then update implementation

Do not silently change unit, sign, or residual conventions in code.
