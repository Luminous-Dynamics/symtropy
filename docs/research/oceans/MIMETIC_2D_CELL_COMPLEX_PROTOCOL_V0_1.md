# 2-D oriented cell-complex conservation kernel v0.1

**Tracking:** Symtropy #8048 / #8047  
**Implementation:** symtropy-oceans::mimetic  
**Status:** T0 topology/metric operator and synthetic tests only.

## State and support

The kernel stores positive finite cell areas (m2), positive finite face lengths (m),
and signed cell-face incidences. A boundary face has one incidence. An interior
face has two distinct incidences with opposite signs. The supplied cell water
state is depth (m); face transport is vertically integrated normal transport per
unit horizontal length (m2/s). Multiplying transport by face length and time
gives exchanged volume (m3).

Incidence sign convention: sign -1 loses positive-oriented flow; sign +1 gains
it. For a one-cell boundary face, the sign declares positive transport as outward
(-1) or inward (+1). For an interior face, the paired incidences must cancel.

## Discrete identity

For face f with normal transport u_f, length L_f and incidence B_cf in {-1,+1},
cell volume changes are:

    ΔV_c = Δt Σ_f B_cf u_f L_f

Summing over all cells cancels every two-cell internal face. The global inventory
change equals only the signed one-cell boundary-face exchange, up to floating
point accumulation residual. Depth is recovered by dividing updated cell volume
by that cell's area.

## Implemented adversarial controls

- Internal-face telescoping and explicit open-boundary exchange.
- Periodic equal-flux cycle preserving a constant state.
- Face orientation reversal with flux sign reversal.
- Face permutation and cell permutation invariance.
- Face length affects integrated volume.
- Non-manifold face, non-cancelling interior incidence, duplicate incidence,
  out-of-range cell, zero area/length and invalid sign rejection.
- Input count/time validation and rejection of negative initial or updated
  water depth. No positivity limiter or silent clipping is present.

## Claim limits and next proof obligations

The constructor validates combinatorial incidence and positive metrics, but
does not validate vertex coordinates, polygon closure, face normals, face
adjacency geometrically, manifold embeddings, or that supplied cell areas and
face lengths belong to one coherent metric space. It cannot yet represent
curvilinear/spherical geometry, C-grid vector momentum, pressure gradients,
Coriolis terms, wetting/drying, partial cells, stratification or turbulence.

Next work under #8048: coordinate-backed Cartesian mesh fixtures; five
manufactured 2-D solutions; gradient/divergence adjointness under declared
inner products; divergence/remap commutation defect; energy/enstrophy tests;
then curvilinear/spherical patch metrics and independently matched reference
solvers. Do not call the current module a full C-grid solver.