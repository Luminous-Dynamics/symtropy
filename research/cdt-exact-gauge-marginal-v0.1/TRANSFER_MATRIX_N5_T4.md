# N=5, T=4 exact transfer benchmark

At spatial size N=5 there are M=binomial(10,5)=252 rooted strip words. For T=4 periodic slices, direct enumeration would involve

M^T = 252^4 = 4,032,758,016

rooted-labelled strip tuples. The transfer representation instead uses a 252×252 matrix.

At beta=2, local timings and outputs were:

| Group | log joint partition | Mean coordination variance | Sectors | Runtime |
|---|---:|---:|---:|---:|
| U(1) | 15.632763178619483 | 2.7521084546906964 | 9 | 12.64 s |
| SU(2) | 15.298185980843304 | 2.7313931386343366 | 9 | 12.52 s |

The timing was measured locally in Python and is not a comparison with production lattice-QCD or HPC systems.

## Interpretation

This result demonstrates that the character-integrated fixed-profile partition can be evaluated exactly without materializing billions of strip tuples. It does not imply a comparable speedup for full CDT with (2,4)/(4,2) moves, variable profiles, SU(3), fermions, or 4D triangulations.
