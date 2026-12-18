

## Channel aggregation for machine-scale runtime

The raw per-conductor basis is the auditable primitive. For a machine with many conductor rows but relatively few current inputs, the runtime basis should be pre-aggregated by input column. InputChannelPsiBasis performs this compile-time reduction while retaining the ordered geometry rows and row-allocation weights in its cache key.

For the FEC public geometry, the active P-coil source signals on MAST provide ten current channels. A 65×65 Float64 channel basis therefore stores 10×4,225×8 = 338,000 bytes (about 0.32 MiB), versus 27,445,600 bytes (about 26.18 MiB) for 812 separate maps. The expected reduction is about 81.2× in response payload.

The channelized basis uses one current value per input column in first-occurrence source order. Current values are kA or kA-turn according to the convention map; each aggregate response is Wb/rad per kA-channel-unit. It includes no dynamic current sample in its cache key.
