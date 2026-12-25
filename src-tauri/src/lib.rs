mod detect;
mod engine;
mod hardware;

use engine::{Pick, Pick3d, Rig, Usage};
use hardware::{Cpu, Gpu, Storage, Vendor};
use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use tauri::{Emitter, Manager, State};
use tauri_plugin_updater::{Update, UpdaterExt};

#[derive(Serialize)]
struct Hardware { nvidia: Vec<Gpu>, amd: Vec<Gpu>, intel: Vec<Gpu>, cpus: &'static [Cpu], storages: &'static [Storage] }

#[derive(Deserialize, Clone)]
struct Config {
    /// Nom d'une carte de la liste ou nom brut donné par Windows ; vide = pas de carte dédiée.
    gpu: Option<String>,
    gpu_vram: Option<f64>,
    ram_gb: f64,
    ram_type: String,
    ram_mts: Option<f64>,
    ram_sticks: Option<f64>,
    cpu_id: Option<String>,
    cpu_name: Option<String>,
    cores: Option<u32>,
    storage: String,
    stream: bool,
    /// 0 = intelligence d'abord, 1 = vitesse d'abord.
    #[serde(default = "half")]
    balance: f64,
}
fn half() -> f64 { 0.5 }

fn resolve_gpu(name: &str, vram: Option<f64>) -> Option<Gpu> {
    let all = [Vendor::Nvidia, Vendor::Amd, Vendor::Intel].into_iter().flat_map(hardware::gpus);
    if let Some(g) = all.into_iter().find(|g| g.name == name) { return Some(g); }
    let vram = vram?;
    hardware::match_gpu(name, vram).or_else(|| {
        // Carte dédiée absente de la liste (Quadro, GTX 900...) : estimation prudente d'après la VRAM.
        let up = name.to_uppercase();
        let vendor = if up.contains("NVIDIA") { Vendor::Nvidia } else if up.contains(" RX ") || up.contains("RADEON PRO") { Vendor::Amd } else { return None };
        Some(Gpu { name: name.into(), series: "Autre", vendor, vram: vram.round(), bw: (vram * 24.).clamp(40., 500.), laptop: false, eff: 0.5,
            backend: if vendor == Vendor::Nvidia { "CUDA" } else { "Vulkan" } })
    })
}

impl Config {
    fn gpu(&self) -> Option<Gpu> { self.gpu.as_deref().filter(|n| !n.is_empty()).and_then(|n| resolve_gpu(n, self.gpu_vram)) }
    fn rig(&self, gpu: Option<Gpu>) -> Rig {
        let cpu_name = self.cpu_name.as_deref().unwrap_or("");
        let cap = self.cpu_id.as_deref().and_then(hardware::cpu).map(|c| c.cap)
            .unwrap_or_else(|| hardware::cpu_cap_guess(cpu_name, self.cores.unwrap_or(4), &self.ram_type));
        let bw = if cpu_name.to_uppercase().contains("AI MAX") { 256. } else {
            match self.ram_mts {
                Some(s) if s > 0. => s * 8. / 1000. * self.ram_sticks.unwrap_or(2.).clamp(1., 2.),
                _ => hardware::ram_bw(&self.ram_type),
            }
        };
        Rig { gpu, ram_gb: self.ram_gb.clamp(2., 2048.), cpu_bw: (bw * 0.8).min(cap), storage: *hardware::storage(&self.storage), stream: self.stream }
    }
}

#[derive(Serialize)]
struct Advice { gpu: Option<Gpu>, equilibre: Vec<Pick>, chat: Vec<Pick>, code: Vec<Pick>, taches: Vec<Pick>, jarvis: Vec<Pick>, trois_d: Vec<Pick3d> }

#[derive(Serialize)]
struct Row { gpu: Gpu, picks: Vec<Pick>, trois_d: Vec<Pick3d> }

#[tauri::command]
fn hardware_lists() -> Hardware {
    Hardware { nvidia: hardware::gpus(Vendor::Nvidia), amd: hardware::gpus(Vendor::Amd), intel: hardware::gpus(Vendor::Intel),
        cpus: hardware::CPUS, storages: hardware::STORAGES }
}

#[tauri::command(async)]
fn detect_pc() -> detect::Detected { detect::detect() }

#[tauri::command(async)]
fn advise(config: Config) -> Advice {
    let gpu = config.gpu();
    let rig = config.rig(gpu.clone());
    let rank = |u| engine::rank_with(&rig, u, config.balance, false);
    Advice { gpu, equilibre: rank(Usage::Equilibre), chat: rank(Usage::Chat), code: rank(Usage::Code),
        taches: rank(Usage::Taches), jarvis: rank(Usage::Jarvis), trois_d: engine::rank_3d(&rig) }
}

fn usage_of(s: &str) -> Usage {
    match s { "chat" => Usage::Chat, "code" | "3d" => Usage::Code, "taches" => Usage::Taches, "jarvis" => Usage::Jarvis, _ => Usage::Equilibre }
}

#[derive(Serialize)]
struct Comparison { gpu: Option<Gpu>, picks: Vec<Pick> }

/// Tous les modèles qui tiennent sur une machine ; `all` détaille chaque version compressée.
#[tauri::command(async)]
fn compare(config: Config, usage: String, all: bool) -> Comparison {
    let gpu = config.gpu();
    Comparison { picks: engine::rank_with(&config.rig(gpu.clone()), usage_of(&usage), config.balance, all), gpu }
}

/// Une ligne par carte. `usage` vaut "3d" ou un usage texte ; en 3D, `picks` contient l'assistant de code pour Blender.
#[tauri::command(async)]
fn gpu_table(vendor: String, usage: String, config: Config) -> Vec<Row> {
    let v = if vendor == "amd" { Vendor::Amd } else { Vendor::Nvidia };
    let u = usage_of(&usage);
    hardware::gpus(v).into_iter().map(|gpu| {
        let rig = config.rig(Some(gpu.clone()));
        let mut picks = engine::rank_with(&rig, u, config.balance, false);
        picks.truncate(4);
        Row { gpu, picks, trois_d: if usage == "3d" { engine::rank_3d(&rig) } else { vec![] } }
    }).collect()
}

#[tauri::command(async)]
fn catalog() -> serde_json::Value { serde_json::from_str(include_str!("../data/catalog.json")).unwrap_or_default() }

#[tauri::command]
fn open_link(url: String) -> Result<(), String> {
    const HOSTS: [&str; 4] = ["https://huggingface.co/", "https://ollama.com/", "https://github.com/", "https://lmstudio.ai/"];
    if !HOSTS.iter().any(|h| url.starts_with(h)) { return Err("Adresse non autorisée".into()); }
    tauri_plugin_opener::open_url(url, None::<&str>).map_err(|e| e.to_string())
}

/// Mise à jour téléchargée et vérifiée, en attente d'installation.
#[derive(Default)]
struct Pending(Mutex<Option<(Update, Vec<u8>)>>);

#[derive(Serialize)]
struct UpdateInfo { version: String, notes: Option<String> }

/// Cherche une version plus récente et la télécharge (la signature est vérifiée par le module de mise à jour).
#[tauri::command]
async fn fetch_update(app: tauri::AppHandle, pending: State<'_, Pending>) -> Result<Option<UpdateInfo>, String> {
    let Some(u) = app.updater().map_err(|e| e.to_string())?.check().await.map_err(|e| e.to_string())? else { return Ok(None) };
    let info = UpdateInfo { version: u.version.clone(), notes: u.body.clone() };
    let mut got = 0u64;
    let bytes = u.download(|n, total| {
        got += n as u64;
        if let Some(t) = total.filter(|t| *t > 0) { let _ = app.emit("update-progress", got as f64 / t as f64); }
    }, || {}).await.map_err(|e| e.to_string())?;
    *pending.0.lock().unwrap() = Some((u, bytes));
    Ok(Some(info))
}

/// Lance l'installateur ; Windows ferme puis rouvre l'application.
#[tauri::command]
fn apply_update(pending: State<'_, Pending>) -> Result<(), String> {
    let (u, bytes) = pending.0.lock().unwrap().take().ok_or("Aucune mise à jour prête")?;
    u.install(bytes).map_err(|e| e.to_string())
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(w) = app.get_webview_window("main") { let _ = w.unminimize(); let _ = w.set_focus(); }
        }))
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(Pending::default())
        .invoke_handler(tauri::generate_handler![hardware_lists, detect_pc, advise, compare, gpu_table, catalog, open_link, fetch_update, apply_update])
        .run(tauri::generate_context!())
        .expect("impossible de démarrer Diapason");
}
