# CR-012 — 1+1D exceptional finite-window control

**Status:** executed Python reference control; 500 independent realizations per outer regulator.  
**Baseline:** Boguñá and Krioukov, “Sampling biases in sprinkled causal sets,” arXiv:2610.03247 (2026-10-02), especially its separate d=1 discussion.

## Why this is a control

The finite-cone effect is dimension-dependent. In d=1, hyperbolic rapidity space \(\mathbb H^1\) is a line; the normalized constant-time-cone root-link profile converges slowly to the invariant intensity profile. In d≥2, the studied normalized cone profile approaches a distinct regulator-specific law. This makes d=1 a positive control: an implementation that reports the same persistent discrepancy in every dimension would be suspect.

## Analytic profiles

For \(1+1\)D Minkowski, \(V_2(\tau)=\tau^2/2\), \(s=\tau\sqrt{\rho/2}\), and the H1 ball has length \(2\chi\). The finite-cone profile is proportional to
\[
p_{\hat T}(s)\propto 2s e^{-s^2}\operatorname{arcosh}(\hat T/s).
\]
After normalization, it converges slowly to
\[
q(s)=2s e^{-s^2}.
\]
The event-centred product-window profile is \(2s e^{-s^2}/(1-e^{-s_c^2})\) for \(0<s<s_c\).

## Executed local campaign

- 500 independent Poisson realizations at each \(\hat T=3,5,8,10\) (2,000 finite-cone runs).
- Product windows at \(\hat T=5,8,10\), 500 realizations per outer size.
- 197,970 generated events; unit density.
- Candidate cutoff \(s\le6\); expected omitted-link upper bound \(4.64\times10^{-14}\).
- 5,000 realization-level bootstrap draws.

| \(\hat T\) | Finite-cone links | Observed vs exact finite-cone TV | Exact finite-cone vs invariant TV |
|---:|---:|---:|---:|
| 3 | 2,088 | 0.02192 | 0.12486 |
| 5 | 2,516 | 0.01579 | 0.09652 |
| 8 | 2,950 | 0.02124 | 0.08080 |
| 10 | 3,299 | 0.02172 | 0.07513 |

The analytic discrepancy falls monotonically over these tested outer sizes, as predicted. This finite-size trend does not prove the asymptotic limit. Product-window link totals were 990, 969 and 1,004 at outer sizes 5, 8 and 10; their empirical-to-analytic profile TV was 0.03646, 0.03388 and 0.04463.

## Claim boundary

This is a controlled flat 1+1D Minkowski Poisson/Palm reproduction. Embedding coordinates are used for generation and exact scoring; it is not intrinsic reconstruction. No field-operator, curved-spacetime, GR, quantum-gravity or physical-measurement claim is made.
