//! How a try chooses among the adapters (`fallback::Rung::rules`).

use super::{GraphicsEnv, System};

/// How a try chooses among the adapters (`fallback::Rung::rules`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rules {
    /// Only the adapters that run on the processor (wgpu's fallback adapter: WARP on Windows, llvmpipe or lavapipe on Linux).
    pub software_only: bool,
    /// Whether each adapter must pass the probe ([`probe`](crate::graphics::probe)) before the window draws on it. Without it the first adapter of the order is taken as it is.
    pub probe: bool,
    /// Whether DirectX 12 comes before Vulkan for the same kind of GPU ([`adapter_order`](crate::graphics::adapter_order)): on Windows, unless the person named a back end.
    pub dx12_first: bool,
}

impl Rules {
    /// The rule of the usual try: any adapter, each checked.
    pub const USUAL: Rules = Rules { software_only: false, probe: true, dx12_first: false };
    /// The software adapter, checked.
    pub const SOFTWARE: Rules = Rules { software_only: true, probe: true, dx12_first: false };
    /// Any adapter, not checked: the last try, for a machine where none passed.
    pub const UNTESTED: Rules = Rules { software_only: false, probe: false, dx12_first: false };

    /// These rules, with DirectX 12 first for the same kind of GPU when `on`.
    pub const fn with_dx12_first(self, on: bool) -> Rules {
        Rules { dx12_first: on, ..self }
    }

    /// Whether the order puts DirectX 12 first on `system` when the person's environment is `env`: on Windows, and only when `WGPU_BACKEND` names nothing (a back end the person names is their choice).
    pub fn dx12_first_for(system: System, env: &GraphicsEnv) -> bool {
        system == System::Windows && env.explicit_backend().is_none()
    }
}
