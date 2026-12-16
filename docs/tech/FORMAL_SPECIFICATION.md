# State-Coupled Consciousness-Physics Model: Formal Specification

## Abstract

This document specifies a configurable simulation model in which an integrated-information variable (Φ), harmony activations, energy reserves, and prediction-error state modulate rigid-body dynamics through five coupling channels. The equations define model behavior; they do not establish Φ as a physical force, a thermodynamic state variable, or a measure of subjective experience. Likewise, the present energy-reserve and ledger implementation is model-level bookkeeping, not a complete first-law system-boundary audit or empirical validation of thermodynamic closure. Claims about cooperation, governance, or energy efficiency are hypotheses about this parameterized model and require independently specified experiments and comparison baselines.

## 1. Definitions

### 1.1 State Space

An agent `i` at time `t` has state:
```
S_i(t) = (x_i, v_i, ω_i, Φ_i, E_i, h_i, σ_i, π_i)
```

where:
- `x_i ∈ ℝ^D` — position (D-dimensional)
- `v_i ∈ ℝ^D` — linear velocity
- `ω_i ∈ Λ²(ℝ^D)` — angular velocity (bivector, element of so(D))
- `Φ_i ∈ [0, 1]` — integrated information (consciousness level)
- `E_i ∈ [0, E_max]` — energy reservoir (Joules)
- `h_i ∈ [0, 1]^8` — harmony activation vector (Eight Harmonies)
- `σ_i ∈ [0, ∞)` — prediction error (from unexpected collisions)
- `π_i ∈ [0, 1]` — motor precision (inverse of 1 + σ_i)

### 1.2 Safety Tiers

Motor gain `g(Φ)` is a piecewise function (NRC-inspired):
```
g(Φ) = { 1.0   if Φ > 0.6    (Green)
        { 0.6   if Φ > 0.3    (Yellow)
        { 0.3   if Φ > 0.1    (Orange)
        { 0.0   if Φ ≤ 0.1    (Red)
```

Effective motor gain: `G_i = g(Φ_i) × π_i`

## 2. Five Coupling Channels

### 2.1 Force Modulation (Φ → Force)

Applied force is scaled by effective motor gain:
```
F_effective = G_i × F_intended
```

When `E_i = 0` (collapsed), `g(Φ_i) = 0`, so `F_effective = 0`. No movement possible.

### 2.2 Energy Budget (Φ → Energy)

Energy depletes through three mechanisms:

**Movement cost:**
```
dE_move/dt = -c_move × |v_i| × κ_sprint
```
where `c_move = 0.005 J/unit` and `κ_sprint ∈ {1.0, 2.5}`.

**Consciousness maintenance:**
```
dE_maint/dt = -c_maint × (1 + 0.5 × Φ_i)
```
where `c_maint = 0.08 J/tick`. Higher model Φ incurs a larger configured maintenance cost. This is a simulation rule, not a derived thermodynamic necessity or evidence that Φ is a physical state variable.

**Collision drain:**
```
ΔE_collision = -c_collision × |J_n|
```
where `c_collision = 0.05` and `J_n` is the normal impulse magnitude.

### 2.3 Sanctuary Zones (Harmony → Impulse)

When Sacred Stillness `h_i[7] > 0.6` and `Σ h_i > 2.0` and `Φ_i > 0.3`:

A sanctuary zone of radius `r_s` forms. Collision impulses within the zone are dampened:
```
J_dampened = J × (1 - δ × (1 - d/r_s))
```
where `δ = 0.9 × h_i[7] × min(Φ_i, 1.0)` and `d` is distance from zone center.

Maximum dampening: 90% at zone center.

### 2.4 Harmony Fields (Harmony → Friction)

Each agent emits a harmony field with 1/r² falloff:
```
H(x) = Σ_i (strength_i / max(|x - x_i|, 1)²) × h_i
```

Friction coefficient modulation:
```
μ_effective = μ_base × (1 - 0.5 × R(H(x), h_agent))
```

where `R(a, b) = (a · b) / (|a| × |b|)` is the harmony resonance (cosine similarity).

- `R = 1.0` → friction halved (resonance → cooperation flows)
- `R = 0.0` → friction unchanged
- `R = -1.0` → friction doubled (dissonance → conflict resists)

### 2.5 Prediction Error Feedback (Collision → Consciousness)

On collision with impulse magnitude `|J|`:
```
Δσ_i = min(0.01 × |J|, 2.0)     (prediction error spike)
π_i = 1 / (1 + σ_i)               (motor precision update)
```

Habituation (decay per tick):
```
σ_i(t+1) = σ_i(t) × (1 - λ)
```
where `λ = 0.05` (recovery in ~20 ticks).

## 3. Energy Regeneration

### 3.1 Ambient Regeneration
```
dE_ambient/dt = c_ambient × R_collective
```
where `c_ambient = 0.02 J/tick` and `R_collective = 0.5 + 1.5 × Φ_collective`.

Too slow for solo survival (~260 seconds).

### 3.2 Energy Wells
Spatial sources with finite capacity `W_remaining`:
```
dE_well/dt = c_well    if |x_i - x_well| < r_well and W_remaining > 0
```
where `c_well = 0.25 J/tick`.

### 3.3 Harmony Resonance Transfer
For agents `i, j` within range `r_harmony`:
```
R_ij = R(h_i, h_j)
dE_reson/dt = c_reson × max(R_ij - 0.5, 0) × 2     if R_ij > 0.5
```
where `c_reson = 0.15 J/tick`.

**Model property:** under the current configured rates, a sufficiently strong resonance transfer can exceed the configured maintenance cost. This is a parameter relationship in the simulation, not a general thermodynamic result or proof that cooperation is physically necessary.

## 4. Collapse and Recovery

### 4.1 Collapse
When `E_i ≤ 0`:
- `collapsed_i = true`
- `Φ_i` forced to 0
- `g(Φ_i) = 0` (Red tier, no motor output)
- Entity becomes inert (physics body remains, consciousness ceases)

### 4.2 Recovery
Recovery requires another conscious agent `j` with:
- `|x_j - x_i| < r_harmony`
- `R(h_j, h_i) > 0.5` (harmony resonance threshold)
- `collapsed_j = false` (rescuer must be alive)

On recovery: `E_i = 0.1 × E_max` (enough to regain consciousness, not full charge).

## 5. Model Energy Accounting and Thermodynamic References

### 5.1 Scope of the current ledger

The current `ThermodynamicLedger` records selected model channels:

- `energy_in` accumulates action costs recorded by the coupling layer.
- `energy_out` accumulates signed dissipation/transfer values. Some regeneration paths record negative values to represent modelled inflows.
- `phi_energy_integral` accumulates action cost weighted by the current model Φ value.
- `phi_change_total` accumulates absolute model Φ change.

The legacy report's `conservation_error` field is retained for API compatibility, but now reports a normalized mismatch between these selected channels:

```
channel_imbalance = |energy_in - energy_out| / max(|energy_in|, |energy_out|)
```

It is zero when both recorded channels are zero. It is not a physical conservation error, because the channels do not represent all stored-energy changes, work, heat, and boundary transfers. A value below a chosen tolerance is therefore not evidence of first-law closure.

A valid physical energy audit must define one system boundary and account for the change in stored energy and every relevant energy transfer over the same interval. The new `first_law` module provides arithmetic for an explicitly supplied boundary:

```
ΔE_stored = W_in - W_out + Q_in - Q_out
```

The caller must still establish that the boundary and terms are complete, dimensionally consistent, and physically appropriate. Conservation is necessary but not sufficient for model validity.

### 5.2 Energy-weighted model-Φ diagnostic

The current diagnostic is:

```
model_energy_per_phi_change =
    Σ_i (recorded_action_cost_i × model_phi_i) / Σ_i |Δmodel_phi_i|
```

The API retains the legacy name `joules_per_phi`. It is a path- and parameter-dependent model diagnostic with units of joules per unit of the configured Φ scale. It does not establish a causal energy cost of consciousness, a universal substrate constant, or a physical metabolic quantity. Its value depends on the chosen normalization, model trajectory, sampling interval, and recording policy.

### 5.3 Landauer bit-erasure reference

For logically irreversible erasure of (b) bits at temperature (T), the Landauer reference is:

```
E_min = k_B × T × ln(2) × b
```

Using the exact SI Boltzmann constant, the one-bit reference at 310 K is approximately (2.96668 × 10^{-21}) J; at 300 K it is approximately (2.87098 × 10^{-21}) J.

This reference applies to logically irreversible bit erasure under the assumptions of Landauer's principle. It is not a universal minimum energy for arbitrary computation, movement, collision, maintenance, or every modelled energy expenditure. The compatibility helper uses a fixed 310 K bit-erasure reference; the temperature-aware helper requires an explicit positive temperature. Neither helper establishes that arbitrary model operations erase a declared number of bits.

## 6. Model Hypotheses and Evaluation Requirements

The following are hypotheses about particular parameterized simulation configurations, not established physical predictions:

1. **Cooperation emergence**: Under specified scarcity, movement-cost, regeneration, and interaction rules, cooperative agent configurations may persist longer than isolated configurations. The reported survival times must be remeasured with frozen seeds, parameter sensitivity analysis, and independent baseline policies.

2. **Governance emergence**: As population and resource contention increase, governance mechanisms may improve allocation outcomes under some model assumptions. This requires matched non-governance, centralized, decentralized, and simple heuristic baselines; it is not a thermodynamic necessity.

3. **Spatial integration**: Collective model Φ may correlate with procedural topology under the configured generation rules. Correlation is not evidence that integrated information physically causes spatial connectivity.

4. **Energy-weighted Φ-change stability**: The model diagnostic may converge under selected parameterizations. Convergence alone does not establish a substrate characteristic, a biological metabolic analogue, or a physical constant.

Any reported result should include the exact code revision, configuration, seed set, sample count, baseline, metric definition, uncertainty interval, and failure cases. Physical claims require independent measurements and an explicit validation domain.

## References

- Tononi, G. (2004). An information integration theory of consciousness. BMC Neuroscience, 5(1), 42.
- Friston, K. (2019). A Free Energy Principle for a Particular Physics. arXiv:1906.10184.
- Adams, R.A., Shipp, S., & Friston, K.J. (2013). Predictions not commands: active inference in the motor system. Brain Structure and Function, 218(3), 611-643.
- McFadden, J. (2020). Integrating information in the brain's EM field: the cemi field theory of consciousness. Neuroscience of Consciousness, 2020(1), niaa016.
- Landauer, R. (1961). Irreversibility and Heat Generation in the Computing Process. IBM J. Res. Dev., 5(3), 183-191.
- Lundbak, M., et al. (2023). Phi fluctuates with surprisal. PLOS Computational Biology, 19(10), e1011517.
