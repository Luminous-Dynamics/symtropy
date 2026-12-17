# REVERIE v1.1 — Reference model contract

The Python reference model is a transparent screening/arithmetic oracle, not HVAC design software, CFD, a validated psychrometric package, a medical model or a safety controller.

Functions include:
- CO2 steady-state and first-order transient under perfect-mixing/constant-source/constant-flow assumptions;
- ACH calculation;
- Buck saturation pressure, humidity ratio, moist-air enthalpy and dew point over the declared temperature range;
- signed outdoor-versus-indoor moist-air enthalpy load;
- local surface-to-dew-point margin with declared uncertainty allowance;
- sensible ventilation load;
- bed heat-destination / HVAC-COP screening balance;
- logarithmic equivalent sound level;
- personal thermal band deviation and excursion duration/frequency/intensity;
- timestamp normalization;
- valid temporal coverage by (zone, channel, sensor_id);
- separate command acknowledgement, actuator execution, observation and realization ratios;
- lexicographic control ranking that prioritizes safety, IAQ and worst-occupant comfort before energy.

All inputs require explicit units. Model assumptions are documented in code and tests. Physical accuracy has not been validated. Production Rust implementation must reproduce golden fixtures, use explicit unit types or dimensional wrappers, reject invalid domains, and pass differential tests before any physical or compliance use.
