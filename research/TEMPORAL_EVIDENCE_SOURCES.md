# Temporal reconstruction sources and competitive register

Checked 2026-12-18. Release numbers and vendor paths are version-sensitive; benchmark receipts must record the effective runtime and hardware path.

## Current vendor baselines

- NVIDIA DLSS 4.5 Super Resolution: NVIDIA describes its second-generation transformer model and distinguishes Super Resolution from Ray Reconstruction and Frame Generation. https://developer.nvidia.com/blog/nvidia-dlss-4-5-delivers-super-resolution-upgrades-and-new-dynamic-multi-frame-generation/
- NVIDIA Streamline release listing: https://github.com/NVIDIA-RTX/Streamline/releases
- AMD FSR SDK 2.4 / FSR Upscaling 4.1.2: SDK and integration docs, including supported API paths, driver-provided effect upgrades and fallback behavior. https://gpuopen.com/amd-fsr-sdk/ and https://gpuopen.com/amd-fsr-upscaling/
- Intel XeSS SDK release listing and developer input conventions: https://github.com/intel/xess/releases and https://www.intel.com/content/www/us/en/developer/articles/guide/xe-super-sampling-developer-guide.html

## Temporal reconstruction prior art

- Tsopouridis et al., STAR-NT, *Spatiotemporal Acceleration of Real-Time Neural Transparency Rendering*, CGI 2026. Adaptive quadtree subdivision and temporal depth reprojection already exist for neural transparency; generic temporal transparency reprojection is not a new Symtropy claim. https://arxiv.org/abs/2606.16747
- Schied et al., *Pixel History Linear Models for Real-Time Temporal Filtering*, Pacific Graphics 2016. Per-pixel history prediction and recursive least-squares temporal filtering are prior art. https://studios.disneyresearch.com/2016/10/11/pixel-history-linear-models-for-real-time-temporal-filtering/
- *A Survey of Temporal Antialiasing Techniques*, Computer Graphics Forum 2020. https://onlinelibrary.wiley.com/doi/full/10.1111/cgf.14018

## Novelty boundary

The candidate contribution is not temporal accumulation, covariance weighting, history clamping, or conformal prediction in isolation. The testable Symtropy combination is:

- canonical-point residual mean and full covariance;
- radiance-gradient and selectively estimated Hessian propagation;
- explicit current/history observation-noise cross-covariance;
- separate fit, score-calibration and evaluation cohorts;
- per-contributor evidence and explicit semantic false-acceptance measurements;
- quality/resource receipts in the existing render-evidence contract.

A novelty claim requires matched-cost evaluation against strong temporal models, STAR-NT where applicable, and effective DLSS/FSR/XeSS runtime paths.


## Linux/Vulkan integration correction — 2026-12-18

- NVIDIA DLSS is integrated through NGX. The DLSS programming guide documents Linux and Vulkan support, including the Linux NGX library path. This is distinct from Streamline.
- Streamline 2.14.16's programming guide currently specifies a Windows host environment. Do not treat Streamline as the Linux integration route without updated official support documentation.
- On an RTX 2070 Linux target, investigate direct NGX DLSS Super Resolution support and query the actual driver/runtime feature support. Use Super Resolution only; do not include DLSS Frame Generation/Multi Frame Generation in the RTX 2070 comparison.
- Intel XeSS-SR documents a cross-vendor HLSL path for GPUs supporting Shader Model 6.4; benchmark only the runtime-selected path and verify support at run time.
- AMD FSR SDK 2.4 includes ML FSR Upscaling 4.1.2 for supported AMD Radeon/Ryzen hardware. On unsupported GPUs the API selects analytical FSR 3.1.6. An RTX 2070 cannot be used to claim ML FSR 4.1.2 quality.

Official documents:
- NVIDIA DLSS SDK: https://github.com/NVIDIA/DLSS
- NVIDIA Streamline programming guide: https://github.com/NVIDIA-RTX/Streamline/blob/main/docs/ProgrammingGuide.md
- NVIDIA Vulkan on Linux: https://developer.nvidia.com/Vulkan
- Intel XeSS-SR guide: https://www.intel.com/content/www/us/en/developer/articles/technical/xess-sr-developer-guide.html
- AMD FSR Upscaling: https://gpuopen.com/amd-fsr-upscaling/
