//! Which graphics adapter draws the window, on macOS and Windows.
//!
//! eframe asks wgpu for the high-performance GPU, and on a tested dual-GPU MacBook Pro that GPU ran no command: Metal ended each command
//! buffer with an error (`e00002bd`) that wgpu counts as finished, and the window stayed black with nothing in the log. So macOS prefers the
//! power-saving GPU (the canvas is drawn on the CPU, and the GPU only composites it), and on macOS and Windows an adapter is tested before
//! the window settles on it: [`probe`] clears a texture to [`PROBE_COLOUR`] and reads it back, and [`pick`] passes over one that fails.
//! Every adapter and the choice are logged, since which GPU draws is the first question of a black window. Linux keeps eframe's choice.
//!
//! [`adapter_order`] and [`Rules`] give the order, [`choose`] a try's pick with what [`Memory`] leaves out, and [`PROBE_GIVE_UP`], [`FAULT_ENV`]
//! and [`marker`] answer a test that never returns. `docs/architecture.md`, "The window's graphics adapter", tells all of it.

mod candidate;
mod memory;
mod rules;
mod system;
mod within;

pub use candidate::Candidate;
pub use memory::Memory;
pub use rules::Rules;
pub use system::System;
pub use within::{Ran, run_within};

use within::{start_work, wait_for};

use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use eframe::egui_wgpu::NativeAdapterSelectorMethod;
use eframe::wgpu::{self, Backend, DeviceType, InstanceFlags, PowerPreference};

use crate::marker;

/// wgpu's variable for choosing an adapter by (part of) its name, any case.
pub const NAME_ENV: &str = "WGPU_ADAPTER_NAME";

/// wgpu's variable for choosing the graphics back ends (`vulkan`, `dx12`, `metal`, `gl`, or a list of them with commas). A back end named there is the person's choice: no try of
/// the start swaps it for another.
pub const BACKEND_ENV: &str = "WGPU_BACKEND";

/// wgpu's variable that turns its check of indirect draw calls on (`1`) or off (`0`).
pub const INDIRECT_ENV: &str = "WGPU_VALIDATION_INDIRECT_CALL";

/// The colour the probe clears its texture to, as 8-bit RGBA. Each channel is a multiple of 51, so it is exact as a fraction
/// of 255 and survives the conversion to and from the GPU's floats.
pub const PROBE_COLOUR: [u8; 4] = [51, 102, 153, 255];

/// The probe texture's width in pixels: one row of 256 bytes, wgpu's alignment for a copy into a buffer.
pub const PROBE_WIDTH: u32 = 64;

/// How long the probe waits for the GPU. A GPU that has not cleared 64 pixels by then is not one to draw a window on.
pub const PROBE_TIMEOUT: Duration = Duration::from_secs(4);

/// How long a start waits for the test of one adapter before it gives up on it, whatever it is doing: the GPU's own wait ([`PROBE_TIMEOUT`]) covers only the commands it was given, and a
/// driver call that blocks (making the device, say) has no timeout of its own. The test runs on a thread of its own, which is left behind when this runs out.
pub const PROBE_GIVE_UP: Duration = Duration::from_secs(12);

/// The diagnostic variable that makes the test of an adapter fail the way a broken driver does, so that the start's defences can be tried on a machine whose drivers work:
/// `<part of the adapter's name>:<abort|hang>` (`DIACRAFT_GPU_PROBE_FAIL=UHD:abort`). See [`fault_for`].
pub const FAULT_ENV: &str = "DIACRAFT_GPU_PROBE_FAIL";

/// The most characters of an adapter's name a [`Key`] keeps: the name is a driver's text, and goes into a file of the settings folder.
const MOST_NAME_CHARS: usize = 160;

/// What [`pick`] chose.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pick {
    /// The index of the adapter the window draws on.
    pub chosen: usize,
    /// The adapters tried before it, and why each was passed over.
    pub passed_over: Vec<(usize, String)>,
    /// No adapter passed: `chosen` is the first of the order, used anyway.
    pub none_passed: bool,
}

/// What a try's [`selector_with`] needs to know.
pub struct Setup {
    /// The try's name in the log (`fallback::Rung::label`).
    pub label: &'static str,
    pub power: PowerPreference,
    /// `WGPU_ADAPTER_NAME`: part of the name of the adapter to try first.
    pub named: Option<String>,
    pub rules: Rules,
    /// Shared by the tries of the start: the adapters that failed or were left out are left out, the adapter chosen is recorded, and a test's marker is written in its store.
    pub memory: Arc<Memory>,
    pub device: DeviceFn,
    /// What `DIACRAFT_GPU_PROBE_FAIL` holds ([`FAULT_ENV`]): the diagnostic that makes the test of an adapter abort or hang.
    pub fault: Option<String>,
    /// How long a test may take before the start gives up on it ([`PROBE_GIVE_UP`]).
    pub give_up: Duration,
}

/// What a test is made to do by [`FAULT_ENV`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    /// End the process on the spot, as a driver that crashes does.
    Abort,
    /// Block for ever, as a driver call that never returns does.
    Hang,
}

/// What the window asks of the environment for its graphics: `WGPU_POWER_PREF`, `WGPU_ADAPTER_NAME`, `WGPU_BACKEND`, `DIACRAFT_GPU_PROBE_FAIL` and whether
/// `WGPU_VALIDATION_INDIRECT_CALL` is set.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GraphicsEnv {
    pub power: Option<PowerPreference>,
    pub named: Option<String>,
    pub indirect_set: bool,
    /// What `WGPU_BACKEND` holds, as it was set.
    pub backend: Option<String>,
    /// What `DIACRAFT_GPU_PROBE_FAIL` holds ([`FAULT_ENV`]), as it was set.
    pub fault: Option<String>,
}

/// An adapter as the [`Memory`] of a start, and the files of [`marker`], name it.
pub type Key = (String, Backend);

/// The window's device descriptor for an adapter: eframe's, the one the probe makes its device with too.
pub type DeviceFn = Arc<dyn Fn(&wgpu::Adapter) -> wgpu::DeviceDescriptor<'static> + Send + Sync>;

/// A probe's answer, or a panic caught while running it.
type ProbeReply = Receiver<Result<Result<(), String>, String>>;

impl GraphicsEnv {
    /// The process's environment.
    pub fn read() -> GraphicsEnv {
        GraphicsEnv {
            power: PowerPreference::from_env(),
            named: std::env::var(NAME_ENV).ok(),
            indirect_set: std::env::var_os(INDIRECT_ENV).is_some(),
            backend: std::env::var(BACKEND_ENV).ok(),
            fault: std::env::var(FAULT_ENV).ok(),
        }
    }

    /// The back ends the person named in `WGPU_BACKEND`, or `None` when it is not set or holds nothing: their choice, which no try swaps for another.
    pub fn explicit_backend(&self) -> Option<&str> {
        self.backend.as_deref().map(str::trim).filter(|b| !b.is_empty())
    }
}

/// The [`Key`] of an adapter called `name` through `backend`: the name with each control character (a line break, a NUL a driver ends it with) made a space, trimmed and cut to
/// `MOST_NAME_CHARS`. Every place that names an adapter builds its key here, so that the same adapter is the same key in the log, in the memory of a start and in a file.
pub fn key_of(name: &str, backend: Backend) -> Key {
    let flat: String = name.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    (flat.trim().chars().take(MOST_NAME_CHARS).collect::<String>().trim_end().to_owned(), backend)
}

/// The power preference when `WGPU_POWER_PREF` sets none: the power-saving GPU on macOS, eframe's high-performance one elsewhere.
pub fn default_power(system: System) -> PowerPreference {
    if system == System::MacOs { PowerPreference::LowPower } else { PowerPreference::HighPerformance }
}

/// The adapters in the order the window tries them, as indexes into `candidates`: those that can't present to the window
/// never; the one whose name contains `named` (any case) first; hardware before software; native back ends before OpenGL; then
/// by `power`; then, when `dx12_first`, DirectX 12 before the other back ends (the same GPU through DirectX 12 before Vulkan: [`Rules::dx12_first`]). The sort is stable, so
/// equals keep wgpu's order.
pub fn adapter_order(candidates: &[Candidate], power: PowerPreference, named: Option<&str>, dx12_first: bool) -> Vec<usize> {
    let named = named.map(str::trim).filter(|n| !n.is_empty()).map(str::to_lowercase);
    let mut order: Vec<(usize, &Candidate)> = candidates.iter().enumerate().filter(|(_, c)| c.presents).collect();
    order.sort_by_key(|(_, c)| {
        let unnamed = named.as_ref().is_some_and(|n| !c.name.to_lowercase().contains(n.as_str()));
        let not_dx12 = dx12_first && c.backend != Backend::Dx12;
        (unnamed, c.device_type == DeviceType::Cpu, c.backend == Backend::Gl, power_rank(c.device_type, power), not_dx12)
    });
    order.into_iter().map(|(i, _)| i).collect()
}

/// wgpu's own ranking for a power preference: the preferred kind of GPU, the other kind, unknown, virtual, software.
fn power_rank(kind: DeviceType, power: PowerPreference) -> u8 {
    match (power, kind) {
        (PowerPreference::None, _) => 0,
        (PowerPreference::LowPower, DeviceType::IntegratedGpu) | (PowerPreference::HighPerformance, DeviceType::DiscreteGpu) => 0,
        (_, DeviceType::IntegratedGpu | DeviceType::DiscreteGpu) => 1,
        (_, DeviceType::Other) => 2,
        (_, DeviceType::VirtualGpu) => 3,
        (_, DeviceType::Cpu) => 4,
    }
}

/// The first adapter of `order` that passes `probe`, each tried once in turn; the first of `order` when none passes. `None`
/// for an empty order.
pub fn pick(order: &[usize], mut probe: impl FnMut(usize) -> Result<(), String>) -> Option<Pick> {
    let first = *order.first()?;
    let mut passed_over = Vec::new();
    for &index in order {
        match probe(index) {
            Ok(()) => return Some(Pick { chosen: index, passed_over, none_passed: false }),
            Err(why) => passed_over.push((index, why)),
        }
    }
    Some(Pick { chosen: first, passed_over, none_passed: true })
}

/// [`adapter_order`] for one try: the adapters `rules` allow (only software ones for [`Rules::SOFTWARE`]) that are not in `failed` (those a window was not made on before, and those left
/// out), in the order [`adapter_order`] gives (with DirectX 12 first when `rules` say so). The indexes are those of `candidates`.
pub fn rung_order(candidates: &[Candidate], power: PowerPreference, named: Option<&str>, rules: Rules, failed: &[Key]) -> Vec<usize> {
    let allowed: Vec<Candidate> = candidates
        .iter()
        .map(|c| Candidate {
            presents: c.presents && !failed.contains(&c.key()) && (!rules.software_only || c.device_type == DeviceType::Cpu),
            ..c.clone()
        })
        .collect();
    adapter_order(&allowed, power, named, rules.dx12_first)
}

/// What one try chooses among `candidates`: the adapter [`rung_order`] puts first that passes `probe` (each tried once, in turn; none is tried when `rules.probe` is off, and
/// the first is taken). `Err` says in words why there is none: no adapter to choose from, or none passed the test (and why each failed).
pub fn choose(
    candidates: &[Candidate],
    power: PowerPreference,
    named: Option<&str>,
    rules: Rules,
    failed: &[Key],
    probe: impl FnMut(usize) -> Result<(), String>,
) -> Result<Pick, String> {
    let order = rung_order(candidates, power, named, rules, failed);
    let picked = if rules.probe { pick(&order, probe) } else { pick(&order, |_| Ok(())) };
    let Some(picked) = picked else {
        return Err(no_adapter(candidates, power, rules, failed));
    };
    if picked.none_passed {
        let reasons: Vec<String> = picked.passed_over.iter().map(|(i, why)| format!("{}: {why}", label_of(candidates, *i))).collect();
        return Err(format!("no graphics adapter passed the test ({})", reasons.join("; ")));
    }
    Ok(picked)
}

/// `Radeon (Vulkan, DiscreteGpu)` for the adapter at `index`, for the log.
fn label_of(candidates: &[Candidate], index: usize) -> String {
    candidates.get(index).map_or_else(|| format!("adapter {index}"), Candidate::label)
}

/// The sentence for a try that has no adapter to choose from, with the numbers that say why.
fn no_adapter(candidates: &[Candidate], power: PowerPreference, rules: Rules, failed: &[Key]) -> String {
    let mut notes = vec![format!("{} listed", candidates.len())];
    let hidden = candidates.iter().filter(|c| !c.presents).count();
    if hidden > 0 {
        notes.push(format!("{hidden} can't show the window"));
    }
    let earlier = candidates.iter().filter(|c| failed.contains(&c.key())).count();
    if earlier > 0 {
        notes.push(format!("{earlier} failed on an earlier try or start"));
    }
    if rules.software_only {
        notes.push("this try wants software adapters only".to_owned());
    }
    format!("no graphics adapter can show the window ({}; power preference {power:?})", notes.join("; "))
}

/// Whether `bytes`, read back from the probe's texture, hold [`PROBE_COLOUR`] in each of its [`PROBE_WIDTH`] pixels (a step
/// of one either way is allowed for a channel). `Err` says what came back instead.
pub fn probe_verdict(bytes: &[u8]) -> Result<(), String> {
    let pixels = usize::try_from(PROBE_WIDTH).unwrap_or(usize::MAX);
    let wanted = pixels.saturating_mul(4);
    if bytes.len() < wanted {
        return Err(format!("it read back {} bytes of the {wanted} it drew", bytes.len()));
    }
    let (read, _) = bytes.as_chunks::<4>();
    let off = read.iter().take(pixels).find(|pixel| pixel.iter().zip(PROBE_COLOUR).any(|(got, want)| got.abs_diff(want) > 1));
    match off {
        None => Ok(()),
        Some(pixel) if pixel.iter().all(|c| *c == 0) => {
            Err(format!("a texture it cleared to {PROBE_COLOUR:?} read back as {pixel:?}: the GPU ran none of the commands"))
        }
        Some(pixel) => Err(format!("a texture it cleared to {PROBE_COLOUR:?} read back as {pixel:?}")),
    }
}

/// Checks that `adapter` runs commands: makes a device with `descriptor`, as the window would, clears a texture of
/// [`PROBE_WIDTH`] by 1 pixels to [`PROBE_COLOUR`], copies it into a buffer and reads it back, waiting at most `timeout` for
/// the GPU. `Err` says why the window should not draw on it. The device is dropped at the end; an error of it is the probe's
/// answer, never a panic.
pub fn probe(adapter: &wgpu::Adapter, descriptor: &wgpu::DeviceDescriptor<'_>, timeout: Duration) -> Result<(), String> {
    let (device, queue) = pollster::block_on(adapter.request_device(descriptor)).map_err(|e| format!("it gave no device: {e}"))?;
    // wgpu's own handler panics on an error no scope catches: this device's errors are logged, and the scope below is the answer.
    device.on_uncaptured_error(Arc::new(|e| log::warn!("graphics probe: {e}")));
    let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
    let outcome = clear_and_read(&device, &queue, timeout);
    if let Some(error) = pollster::block_on(scope.pop()) {
        return Err(format!("wgpu refused the test: {error}"));
    }
    outcome
}

/// The probe's commands, on a device made for it.
fn clear_and_read(device: &wgpu::Device, queue: &wgpu::Queue, timeout: Duration) -> Result<(), String> {
    let size = wgpu::Extent3d { width: PROBE_WIDTH, height: 1, depth_or_array_layers: 1 };
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("diacraft graphics probe"),
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let row = PROBE_WIDTH.saturating_mul(4);
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("diacraft graphics probe"),
        size: u64::from(row),
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("diacraft graphics probe") });
    {
        let [r, g, b, a] = PROBE_COLOUR.map(|c| f64::from(c) / 255.0);
        // A pass that only clears: dropped at once, which ends it.
        let _clear = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("diacraft graphics probe"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color { r, g, b, a }), store: wgpu::StoreOp::Store },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
    }
    encoder.copy_texture_to_buffer(
        texture.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None },
        },
        size,
    );
    let submitted = queue.submit([encoder.finish()]);
    let mapped: Arc<Mutex<Option<Result<(), wgpu::BufferAsyncError>>>> = Arc::default();
    let slot = Arc::clone(&mapped);
    buffer.slice(..).map_async(wgpu::MapMode::Read, move |result| {
        *slot.lock().unwrap_or_else(PoisonError::into_inner) = Some(result);
    });
    device
        .poll(wgpu::PollType::Wait { submission_index: Some(submitted), timeout: Some(timeout) })
        .map_err(|e| format!("the GPU did not finish the test in {} s: {e}", timeout.as_secs()))?;
    match mapped.lock().unwrap_or_else(PoisonError::into_inner).take() {
        Some(Ok(())) => {}
        Some(Err(e)) => return Err(format!("the test's buffer could not be read back: {e}")),
        None => return Err("the test's buffer was not read back in time".to_owned()),
    }
    let verdict = match buffer.slice(..).get_mapped_range() {
        Ok(bytes) => probe_verdict(&bytes),
        Err(e) => Err(format!("the test's buffer could not be read back: {e}")),
    };
    buffer.unmap();
    verdict
}

/// The fault `spec` (`<part of the adapter's name>:<abort|hang>`, [`FAULT_ENV`]) asks of the test of the adapter called `name` through `backend`. The part is looked for, in any case,
/// in the adapter as the log writes it (`Intel(R) UHD Graphics (dx12)`), so `UHD` is every adapter of that name and `UHD Graphics (dx12)` the one through DirectX 12. An empty part
/// matches nothing, and so does a word after the colon that is neither `abort` nor `hang`.
pub fn fault_for(spec: &str, name: &str, backend: Backend) -> Option<Fault> {
    let (part, what) = spec.rsplit_once(':')?;
    let fault = match what.trim().to_lowercase().as_str() {
        "abort" => Fault::Abort,
        "hang" => Fault::Hang,
        _ => return None,
    };
    let part = part.trim().to_lowercase();
    (!part.is_empty() && marker::describe(&key_of(name, backend)).to_lowercase().contains(&part)).then_some(fault)
}

/// Does what `fault` asks, on the thread of the test: it never returns. The line that says so is on the disk first.
fn act_on(fault: Fault, label: &str) -> ! {
    let what = if fault == Fault::Abort { "ends the process" } else { "blocks" };
    log::warn!("{FAULT_ENV} is set: the test of {label} {what} here (a diagnostic; the adapter is not at fault)");
    log::logger().flush();
    match fault {
        Fault::Abort => std::process::abort(),
        Fault::Hang => loop {
            std::thread::sleep(Duration::from_secs(3600));
        },
    }
}

/// Tests the candidate the way that survives a driver that does not answer. The log says which adapter is being tested and is flushed to the disk before
/// the driver is called; the marker of the test is written in the settings folder ([`marker`]) and removed when the test returns; the test runs on a thread of its own
/// ([`start_work`]), and a start that has waited [`Setup::give_up`] for it passes the adapter over: it is left out of every later try of this start and of the next starts
/// ([`Memory::leave_out`]), and the choice goes on to the next adapter.
fn test_adapter(setup: &Setup, candidate: &Candidate, number: usize, start: impl FnOnce() -> std::io::Result<ProbeReply>) -> Result<(), String> {
    let (key, label) = (candidate.key(), candidate.label());
    log::info!("testing {label} (try {}, test {number})", setup.label);
    // On the disk before the driver is called: a crash, or a machine that goes down, leaves this line as the last of the log.
    log::logger().flush();
    let marker = setup.memory.store().begin(&key);
    let verdict = match wait_for(start(), setup.give_up, Receiver::recv_timeout) {
        Ran::Done(verdict) => verdict,
        Ran::Failed(why) => Err(why),
        Ran::TimedOut => {
            let seconds = setup.give_up.as_secs();
            log::warn!(
                "the test of {label} did not return in {seconds} s: a driver call is blocked. It is left out of every try, and of the starts after this one until DiaCraft's version changes or it is started with --reset-graphics"
            );
            setup.memory.leave_out(&key);
            Err(format!("it did not answer in {seconds} s: a driver call is blocked"))
        }
    };
    // The test returned (or was given up on and is in the list now): the marker has told what it had to.
    marker.done();
    verdict
}

/// How an adapter is listed in the log of a try.
fn list_entry(candidate: &Candidate, excluded: &[Key]) -> String {
    if !candidate.presents {
        format!("{}, can't show the window", candidate.label())
    } else if excluded.contains(&candidate.key()) {
        format!("{}, left out", candidate.label())
    } else {
        candidate.label()
    }
}

/// The function eframe gives the adapters to, for one try: ranks them ([`rung_order`]) for the power preference and the name, leaving out those a window could not be made on
/// before and those left out ([`Memory::excluded`]), probes them in that order with the window's own device descriptor ([`choose`], `test_adapter`) when the rules say so, logs every adapter and the
/// choice, records the choice in the memory and returns it. When there is none to choose, the error says why in words (eframe shows it, and the start goes on to the next try).
pub fn selector_with(setup: Setup) -> NativeAdapterSelectorMethod {
    Arc::new(move |adapters, surface| {
        let candidates: Vec<Candidate> = adapters.iter().map(|a| Candidate::of(a, surface)).collect();
        let chosen = select_candidate(&setup, &candidates, |i, candidate| {
            let adapter = adapters.get(i).cloned().ok_or_else(|| std::io::Error::other("adapter not listed"))?;
            let device = Arc::clone(&setup.device);
            let fault = setup.fault.as_deref().and_then(|spec| fault_for(spec, &candidate.name, candidate.backend));
            let label = candidate.label();
            start_work(move || {
                if let Some(fault) = fault {
                    act_on(fault, &label);
                }
                probe(&adapter, &device(&adapter), PROBE_TIMEOUT)
            })
        })?;
        adapters.get(chosen.chosen).cloned().ok_or_else(|| "the chosen graphics adapter is not listed".to_owned())
    })
}

/// Ranks the candidates, runs the eligible probes with their markers and deadline, and records the choice.
fn select_candidate(
    setup: &Setup,
    candidates: &[Candidate],
    mut start: impl FnMut(usize, &Candidate) -> std::io::Result<ProbeReply>,
) -> Result<Pick, String> {
    let excluded = setup.memory.excluded();
    let listed: Vec<String> = candidates.iter().map(|c| list_entry(c, &excluded)).collect();
    log::info!("graphics adapters (try {}): {}", setup.label, listed.join("; "));
    let mut tests = 0_usize;
    let verdict = choose(candidates, setup.power, setup.named.as_deref(), setup.rules, &excluded, |i| {
        let candidate = candidates.get(i).ok_or_else(|| "not listed".to_owned())?;
        tests += 1;
        test_adapter(setup, candidate, tests, || start(i, candidate))
    });
    let picked = verdict.inspect_err(|why| log::warn!("graphics try {}: {why}", setup.label))?;
    for (i, why) in &picked.passed_over {
        log::warn!("the window does not draw on {}: {why}", label_of(candidates, *i));
    }
    let chosen = candidates.get(picked.chosen).ok_or_else(|| "the chosen graphics adapter is not listed".to_owned())?;
    let name = chosen.label();
    if setup.rules.probe {
        log::info!("drawing on {name} (try {}, power preference {:?})", setup.label, setup.power);
    } else {
        log::warn!("drawing on {name} with no test of it (try {}): no adapter passed the test", setup.label);
    }
    setup.memory.chose(chosen.key());
    Ok(picked)
}

/// The instance flags the window starts wgpu with on macOS: `flags` without the check of indirect draw calls, unless
/// [`INDIRECT_ENV`] is set (wgpu then reads it itself). egui draws nothing indirectly, and the sibling craft apps found the check's
/// compute shader failing to compile on older Intel Macs' Metal drivers, which lost the device before the window showed.
pub fn instance_flags(flags: InstanceFlags, indirect_env_set: bool) -> InstanceFlags {
    if indirect_env_set { flags } else { flags.difference(InstanceFlags::VALIDATION_INDIRECT_CALL) }
}

#[cfg(test)]
#[path = "../../../unit-tests/apps/diacraft/src/graphics/tests.rs"]
mod tests;
