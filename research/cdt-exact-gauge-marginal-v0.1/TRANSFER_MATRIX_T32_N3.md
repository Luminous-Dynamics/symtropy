# N=3, T=32 long-foliation transfer stability benchmark

There are M=binomial(6,3)=20 rooted strip states. At T=32, explicit geometry enumeration would contain

20^32 = 429496729600000000000000000000000000000000

rooted-labelled strip tuples (approximately 4.295e41).

The exact transfer calculation uses a 20x20 matrix and log-rescaled powers. At beta=2:

| Group | log joint partition | Mean coordination variance | Character sectors | Runtime |
|---|---:|---:|---:|---:|
| U(1) | 65.03015885931367 | 2.16139406621086 | 9 | 0.117 s |
| SU(2) | 63.46775255814652 | 2.1471084067975856 | 9 | 0.115 s |

This is a numerical-stability demonstration as the number of foliated slices grows at fixed spatial width. It is not a physical large-volume or continuum-limit result, and it does not change the causal-foliation assumptions of the 2D CDT model.
