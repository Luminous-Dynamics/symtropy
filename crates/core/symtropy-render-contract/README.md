# symtropy-render-contract

Engine-neutral render intent, quality budgets and backend capability negotiation.

This crate intentionally does not depend on Bevy or wgpu. It can describe the same profile for Bevy, a future engine adapter or a specialized renderer.

    use symtropy_render_contract::{BackendCapabilities, BackendIdentity, GraphicsApi, RenderFeature, RenderProfile, TargetPlatform};

    let profile = RenderProfile::desktop_balanced();
    let backend = BackendCapabilities {
        schema: symtropy_render_contract::BACKEND_CAPABILITIES_SCHEMA_V1.to_owned(),
        identity: BackendIdentity {
            backend_id: "desktop-vulkan-gpu-001".to_owned(),
            renderer_name: "bevy-wgpu".to_owned(),
            renderer_version: "0.20.1".to_owned(),
            graphics_api: GraphicsApi::Vulkan,
            device_id: "gpu-device-001".to_owned(),
            driver_version: Some("driver-version-from-adapter".to_owned()),
        },
        target: TargetPlatform::Desktop,
        supported_features: [
            RenderFeature::RasterPbr,
            RenderFeature::GpuTimestampQueries,
            RenderFeature::ComputeShaders,
        ].into_iter().collect(),
        max_texture_dimension: Some(16_384),
        gpu_memory_budget_bytes: Some(8 * 1024 * 1024 * 1024),
    };
    let plan = profile.plan(&backend)?;

    assert_ne!(plan.status, symtropy_render_contract::RenderPlanStatus::Blocked);

The backend identity is part of every plan. A missing driver version produces a degraded reproducibility state rather than an invented value. Offline profiles specify output cadence and leave realtime p95/p99 frame budgets unset. A plan is capability negotiation only: execution remains NotRun and performance qualification remains NotMeasured until a renderer adapter executes and independently qualifies it.
