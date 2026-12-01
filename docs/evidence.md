# Evidence policy

Use the following explicit labels: PLANNED, HOST_TESTED, TARGET_COMPILED, EMULATION_VERIFIED, HARDWARE_VERIFIED. A label applies only to the exact revision, environment and behavior witnessed; none implies the others.

Record commit, toolchain, command, result, and environment. Hardware evidence additionally requires device and revision, firmware, clock state, correctness oracle, fault handling and recovery. Benchmark only after correctness passes; compare like-for-like clocks and workload settings. No physical hardware claims are made in R0.1.

A failing or missing test is not green. No merge or release assertion is based only on workflow scheduling.
