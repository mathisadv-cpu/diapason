//! Moteur de conseil : place chaque modèle dans la VRAM, la RAM et le SSD, estime son débit et le note.
use crate::hardware::{Gpu, Storage, Vendor};
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

#[derive(Deserialize, Clone, Debug)]
pub struct Quant { pub name: String, pub gb: f64, pub engram_gb: f64, pub sharded: bool }

#[derive(Deserialize, Clone, Debug)]
pub struct Model {
    pub id: String, pub name: String, pub publisher: String, pub repo: String, pub gguf: String, pub ollama: Option<String>,
    pub params_b: f64, pub active: f64, pub kv_gb_8k: f64, pub vision: bool, pub license: String,
    /// Notes par usage, dans l'ordre de `Usage`.
    pub scores: [f64; 5],
    /// Moyenne obtenue dans l'étude OpenJarvis, si le modèle y figure.
    pub openjarvis: Option<f64>,
    pub summary: String, pub quants: Vec<Quant>,
}

pub static MODELS: LazyLock<Vec<Model>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../data/models.json")).expect("models.json invalide"));

#[derive(Clone, Copy, PartialEq, Eq, Debug, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Usage { Equilibre, Chat, Code, Taches, Jarvis }

impl Usage {
    /// (contexte en milliers de jetons, débit minimal, débit confortable) en jetons/s.
    fn needs(self) -> (f64, f64, f64) {
        match self {
            Usage::Equilibre => (16., 8., 28.),
            Usage::Chat => (8., 7., 22.),
            Usage::Code => (32., 12., 40.),
            Usage::Taches => (16., 6., 20.),
            // Un agent enchaîne plusieurs appels d'outils par demande et relit de longs textes (32k dans l'étude OpenJarvis).
            Usage::Jarvis => (32., 10., 35.),
        }
    }
}

/// Configuration normalisée, prête pour le calcul.
#[derive(Clone, Debug)]
pub struct Rig {
    pub gpu: Option<Gpu>,
    pub ram_gb: f64,
    /// Bande passante RAM utile, déjà limitée par le processeur.
    pub cpu_bw: f64,
    pub storage: Storage,
    /// Autorise la lecture continue des experts depuis le NVMe quand la RAM manque.
    pub stream: bool,
}

#[derive(Serialize, Clone, Debug)]
pub struct Pick {
    pub id: String, pub name: String, pub publisher: String, pub summary: String, pub license: String, pub vision: bool,
    pub quant: String, pub download_gb: f64,
    pub vram_gb: f64, pub ram_gb: f64, pub disk_gb: f64,
    pub tps: f64, pub load_s: f64, pub context_k: f64,
    pub quality: f64, pub score: f64, pub openjarvis: Option<f64>,
    /// "gpu", "mixte", "cpu" ou "disque"
    pub place: &'static str,
    /// Rôle du stockage pendant la génération : "chargement", "engram" ou "continu".
    pub disk_role: &'static str,
    pub url: String, pub page: String, pub cmd_llama: String, pub cmd_ollama: Option<String>,
}

fn bits(q: &str) -> u32 { q.find('Q').and_then(|i| q[i + 1..].chars().next()).and_then(|c| c.to_digit(10)).unwrap_or(4) }

/// Part de la qualité d'origine conservée après compression.
fn quant_factor(q: &str) -> f64 {
    match bits(q) {
        8 => 1.0, 6 => 0.995, 5 => 0.985,
        4 => if q.contains("IQ4") { 0.955 } else { 0.968 },
        3 => if q.contains("IQ3") { 0.88 } else { 0.915 },
        _ => if q.contains("IQ2") { 0.76 } else { 0.80 },
    }
}

pub fn vram_usable(g: &Gpu) -> f64 { (g.vram - if g.vram <= 4. { 0.4 } else { 0.8 }).max(0.) }
/// Ce que Windows et les applis courantes laissent libre.
pub fn ram_usable(gb: f64) -> f64 { (gb - if gb <= 8. { 3.5 } else if gb <= 16. { 5. } else { 7. }).max(0.5) }

struct Fit { vram: f64, ram: f64, disk: f64, tps: f64, disk_role: &'static str, all_gpu: bool }

fn place(m: &Model, q: &Quant, ctx_k: f64, rig: &Rig, use_gpu: bool) -> Option<Fit> {
    let gpu = rig.gpu.as_ref().filter(|_| use_gpu);
    let extra = m.kv_gb_8k * ctx_k / 8. + (0.25 + m.params_b * 0.012).min(0.7);
    let need = q.gb + extra;
    let vram = gpu.map_or(0., vram_usable).min(need);
    // Le contexte et les tampons passent d'abord sur la carte : en dessous, la carte n'aide pas.
    if gpu.is_some() && vram < extra + q.gb * 0.08 { return None; }
    let mut free = ram_usable(rig.ram_gb);
    let mut ram = need - vram;
    let mut disk = 0.;
    let mut disk_role = "chargement";
    if ram > free {
        // Débordement : possible seulement pour les modèles à experts, sur NVMe, avec l'accord de l'utilisateur.
        disk = ram - free;
        if !(rig.stream && rig.storage.nvme && m.active < 0.5 && disk <= q.gb * 0.5) { return None; }
        ram = free;
        disk_role = "continu";
    }
    free -= ram;
    let mut overhead = 0.0015;
    if q.engram_gb > 0. {
        // Table n-gram : quelques lectures aléatoires par jeton, donc lisible depuis un SSD mais pas un disque dur.
        if free >= q.engram_gb + 4. { ram += q.engram_gb; }
        else if rig.storage.solid {
            disk += q.engram_gb;
            if disk_role == "chargement" { disk_role = "engram"; }
            overhead += if rig.storage.nvme { 0.0005 } else { 0.002 };
        } else if free >= q.engram_gb { ram += q.engram_gb; }
        else { return None; }
    }
    let moe = m.active < 1.;
    let per_token = q.gb * m.active;
    let streamed = if disk_role == "continu" { (disk - q.engram_gb).max(0.) / q.gb } else { 0. };
    let on_gpu = ((vram - extra).max(0.) / q.gb).min(1.);
    let on_cpu = (1. - on_gpu - streamed).max(0.);
    let mut t = overhead + per_token * on_cpu / rig.cpu_bw;
    if let Some(g) = gpu { t += per_token * on_gpu * if moe { 1.4 } else { 1. } / (g.bw * g.eff); }
    if streamed > 0. { t += per_token * streamed / (rig.storage.read * 0.5); }
    Some(Fit { vram, ram, disk, tps: 1. / t, disk_role, all_gpu: on_gpu > 0.995 })
}

fn speed_factor(tps: f64, min: f64, good: f64) -> f64 {
    if tps >= good { 1. }
    else if tps >= min { 0.68 + 0.32 * (tps / min).ln() / (good / min).ln() }
    else { 0.68 * (tps / min).powf(1.3) }
}

/// Note de 0 à 100 selon l'arbitrage `balance` : 0 = l'intelligence d'abord, 0,5 = équilibre, 1 = la vitesse d'abord.
/// Vers la vitesse, on exige jusqu'à 5 fois plus de débit et la qualité pèse moitié moins.
fn score(quality: f64, tps: f64, (min, good): (f64, f64), balance: f64) -> f64 {
    let k = 5f64.powf(balance * 2. - 1.);
    100. * (quality / 100.).powf(1. - (balance - 0.5).max(0.)) * speed_factor(tps, min * k, good * k)
}

/// Classement au réglage équilibré.
#[cfg(test)]
pub fn rank(rig: &Rig, usage: Usage) -> Vec<Pick> { rank_with(rig, usage, 0.5, false) }

/// Modèles classés du meilleur au moins bon : la meilleure variante de chacun, ou toutes avec `all`.
pub fn rank_with(rig: &Rig, usage: Usage, balance: f64, all: bool) -> Vec<Pick> {
    let (ctx, min, good) = usage.needs();
    let balance = balance.clamp(0., 1.);
    let mut out: Vec<Pick> = MODELS.iter().flat_map(|m| {
        let mut fits: Vec<_> = m.quants.iter().filter_map(|q| {
            let fit = [true, false].into_iter().filter(|&g| !g || rig.gpu.is_some())
                .filter_map(|g| place(m, q, ctx, rig, g))
                .max_by(|a, b| a.tps.total_cmp(&b.tps))?;
            let quality = m.scores[usage as usize] * quant_factor(&q.name);
            Some((score(quality, fit.tps, (min, good), balance), quality, q, fit))
        }).collect();
        fits.sort_by(|a, b| b.0.total_cmp(&a.0));
        if !all { fits.truncate(1); }
        fits.into_iter().map(move |(score, quality, q, f)| {
            let download = q.gb + q.engram_gb;
            Pick {
                id: m.id.clone(), name: m.name.clone(), publisher: m.publisher.clone(), summary: m.summary.clone(),
                license: m.license.clone(), vision: m.vision, quant: q.name.clone(), download_gb: download,
                vram_gb: f.vram, ram_gb: f.ram, disk_gb: f.disk, tps: f.tps, context_k: ctx,
                load_s: (q.gb / rig.storage.read).max(0.5), quality, score, openjarvis: m.openjarvis,
                place: if f.disk_role == "continu" { "disque" } else if f.vram <= 0. { "cpu" }
                    else if f.all_gpu { "gpu" } else { "mixte" },
                disk_role: f.disk_role,
                url: format!("https://huggingface.co/{}/tree/main", m.gguf),
                page: format!("https://huggingface.co/{}", m.repo),
                cmd_llama: format!("llama-server -hf {}:{} -c {}", m.gguf, q.name, (ctx * 1024.) as u32),
                // Ollama : fichier exact depuis Hugging Face s'il est en un seul morceau, sinon la version 4 bits de sa bibliothèque.
                cmd_ollama: if !q.sharded { Some(format!("ollama run hf.co/{}:{}", m.gguf, q.name)) }
                    else if bits(&q.name) == 4 { m.ollama.as_ref().map(|t| format!("ollama run {t}")) } else { None },
            }
        })
    }).collect();
    out.sort_by(|a, b| b.score.total_cmp(&a.score));
    out
}

#[derive(Serialize, Clone, Debug)]
pub struct Pick3d {
    pub name: &'static str, pub publisher: &'static str, pub url: &'static str, pub output: &'static str,
    pub vram_need: f64, pub mode: &'static str, pub score: f64, pub note: &'static str,
}

struct Gen3d {
    name: &'static str, publisher: &'static str, url: &'static str, output: &'static str,
    /// (VRAM nécessaire, note, mode) du plus complet au plus léger.
    modes: &'static [(f64, f64, &'static str)],
    /// Mode utilisable sur AMD (indice), via ComfyUI.
    amd: Option<usize>,
    /// Fonctionne sans carte graphique avec au moins cette RAM.
    cpu_ram: Option<f64>,
    note: &'static str,
}

// VRAM : chiffres publiés par les éditeurs dans leurs dépôts officiels.
const GEN3D: &[Gen3d] = &[
    Gen3d { name: "TRELLIS.2 4B", publisher: "Microsoft", url: "https://huggingface.co/microsoft/TRELLIS.2-4B", output: "Maillage texturé PBR",
        modes: &[(24., 95., "Complet")], amd: None, cpu_ram: None, note: "Le plus abouti. L'éditeur demande 24 Go sur une carte NVIDIA, de préférence sous Linux." },
    Gen3d { name: "Hunyuan3D 2.1", publisher: "Tencent", url: "https://huggingface.co/tencent/Hunyuan3D-2.1", output: "Maillage, texture PBR",
        modes: &[(21., 90., "Forme puis texture"), (10., 80., "Forme seule")], amd: Some(1), cpu_ram: None, note: "Très bon maillage. La texture demande 21 Go et CUDA." },
    Gen3d { name: "Hunyuan3D 2.0", publisher: "Tencent", url: "https://huggingface.co/tencent/Hunyuan3D-2", output: "Maillage texturé",
        modes: &[(16., 84., "Forme et texture"), (6., 72., "Forme seule")], amd: Some(1), cpu_ram: None, note: "Compatible Windows, s'utilise facilement dans ComfyUI." },
    Gen3d { name: "TripoSG", publisher: "VAST AI", url: "https://huggingface.co/VAST-AI/TripoSG", output: "Maillage sans texture",
        modes: &[(8.1, 76., "Forme seule")], amd: None, cpu_ram: None, note: "Formes précises. Demande plus de 8 Go sur une carte NVIDIA." },
    Gen3d { name: "SPAR3D", publisher: "Stability AI", url: "https://huggingface.co/stabilityai/stable-point-aware-3d", output: "Maillage texturé",
        modes: &[(10.5, 74., "Complet"), (7., 71., "Mémoire réduite")], amd: None, cpu_ram: Some(32.), note: "Rapide, corrige bien l'arrière des objets." },
    Gen3d { name: "Stable Fast 3D", publisher: "Stability AI", url: "https://huggingface.co/stabilityai/stable-fast-3d", output: "Maillage texturé",
        modes: &[(6., 66., "Complet")], amd: None, cpu_ram: Some(16.), note: "Image vers objet en quelques secondes. Fonctionne aussi sur le processeur, lentement." },
    Gen3d { name: "TripoSR", publisher: "Tripo AI / Stability AI", url: "https://huggingface.co/stabilityai/TripoSR", output: "Maillage coloré",
        modes: &[(6., 55., "Complet")], amd: None, cpu_ram: Some(8.), note: "Ancien mais léger, bon pour des ébauches." },
];

pub fn rank_3d(rig: &Rig) -> Vec<Pick3d> {
    let mut out: Vec<Pick3d> = GEN3D.iter().filter_map(|g| {
        let on_gpu = rig.gpu.as_ref().and_then(|gpu| match gpu.vendor {
            Vendor::Nvidia if gpu.bw >= 100. => g.modes.iter().find(|m| m.0 <= gpu.vram),
            Vendor::Amd if gpu.eff >= 0.7 => g.amd.map(|i| &g.modes[i]).filter(|m| m.0 <= gpu.vram),
            _ => None,
        });
        let (need, score, mode) = match (on_gpu, g.cpu_ram) {
            (Some(m), _) => *m,
            (None, Some(r)) if rig.ram_gb >= r => (0., g.modes[0].1 * 0.5, "Processeur, lent"),
            _ => return None,
        };
        Some(Pick3d { name: g.name, publisher: g.publisher, url: g.url, output: if mode == "Forme seule" { "Maillage sans texture" } else { g.output }, vram_need: need, mode, score, note: g.note })
    }).collect();
    out.sort_by(|a, b| b.score.total_cmp(&a.score));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hardware::*;

    fn rig(gpu: &str, ram: f64, kind: &str, cpu_id: &str, disk: &str) -> Rig {
        let g = [Vendor::Nvidia, Vendor::Amd].into_iter().flat_map(gpus).find(|g| g.name == gpu);
        assert!(g.is_some() || gpu.is_empty(), "{gpu}");
        Rig { gpu: g, ram_gb: ram, cpu_bw: (ram_bw(kind) * 0.8).min(cpu(cpu_id).unwrap().cap), storage: *storage(disk), stream: false }
    }
    fn tps(r: &Rig, id: &str, quant: &str, ctx: f64) -> f64 {
        let m = MODELS.iter().find(|m| m.id == id).unwrap();
        let q = m.quants.iter().find(|q| q.name == quant).unwrap();
        place(m, q, ctx, r, r.gpu.is_some()).unwrap().tps
    }
    fn close(got: f64, measured: f64) { assert!(got / measured < 1.6 && measured / got < 1.6, "estimé {got:.0}, mesuré {measured}"); }

    /// Débits relevés par des utilisateurs (llama.cpp), voir README.
    #[test]
    fn debits_proches_des_mesures() {
        for (g, t) in [("RTX 5090", 283.), ("RTX 4080 SUPER", 187.), ("RTX 3090", 162.), ("RTX 5060 Ti 16 Go", 112.)] {
            close(tps(&rig(g, 32., "DDR5", "r7-am5", "nvme4"), "gpt-oss-20b", "Q4_K_M", 8.), t);
        }
        close(tps(&rig("RX 7900 XTX", 32., "DDR5", "r7-am5", "nvme4"), "muse-glimmer-1.5", "UD-Q4_K_XL", 8.), 49.);
        close(tps(&rig("RTX 5060 Ti 16 Go", 32., "DDR4", "r7-am4", "nvme4"), "qwen4-35b", "UD-IQ4_XS", 8.), 63.);
        close(tps(&rig("RTX 4060", 32., "DDR4", "r7-am4", "nvme4"), "qwen4-35b", "UD-IQ4_XS", 8.), 29.);
    }

    #[test]
    fn toujours_un_conseil_et_jamais_de_depassement() {
        for v in [Vendor::Nvidia, Vendor::Amd] { for g in gpus(v) { for (kind, c) in [("DDR3", "i5-23"), ("DDR4", "r5-am4"), ("DDR5", "r9-x3d")] {
            for ram in [8., 16., 32., 64., 128.] { for disk in ["nvme4", "sata", "hdd"] {
                let r = rig(&g.name, ram, kind, c, disk);
                for u in [Usage::Equilibre, Usage::Chat, Usage::Code, Usage::Taches, Usage::Jarvis] {
                    let p = rank(&r, u);
                    assert!(!p.is_empty(), "{} {ram}", g.name);
                    for x in &p {
                        assert!(x.vram_gb <= g.vram && x.ram_gb <= ram, "{x:?}");
                        assert!(x.tps.is_finite() && x.tps > 0.);
                        if disk == "hdd" { assert_eq!(x.disk_role, "chargement"); }
                    }
                }
            }}
        }}}
    }

    #[test]
    fn le_reglage_arbitre_entre_vitesse_et_intelligence() {
        for (g, ram, k, c) in [("RTX 5090", 64., "DDR5", "r9-x3d"), ("RX 9070 XT", 32., "DDR4", "r9-am4"), ("RTX 4060", 16., "DDR5", "r5-am5"), ("GT 1030 GDDR5", 8., "DDR3", "i5-23")] {
            let r = rig(g, ram, k, c, "nvme4");
            for u in [Usage::Equilibre, Usage::Chat, Usage::Code, Usage::Taches, Usage::Jarvis] {
                let top = [0., 0.1, 0.5, 0.9, 1.].map(|b| rank_with(&r, u, b, false).remove(0));
                println!("{g} {u:?}: {}", top.iter().map(|p| format!("{} {} {:.0}t/s q{:.0}", p.name, p.quant, p.tps, p.quality)).collect::<Vec<_>>().join(" | "));
                for w in top.windows(2) { assert!(w[1].tps >= w[0].tps * 0.999 && w[1].quality <= w[0].quality * 1.001, "{g} {u:?}"); }
                assert!(top[4].tps > top[0].tps, "{g} {u:?} : le réglage ne change rien");
            }
        }
    }

    #[test]
    fn toutes_les_versions_contiennent_la_meilleure() {
        let r = rig("RX 9070 XT", 32., "DDR4", "r9-am4", "nvme4");
        let (one, all) = (rank_with(&r, Usage::Equilibre, 0.5, false), rank_with(&r, Usage::Equilibre, 0.5, true));
        assert!(all.len() > one.len());
        assert_eq!((&one[0].id, &one[0].quant), (&all[0].id, &all[0].quant));
        assert!(one.iter().all(|p| all.iter().any(|a| a.id == p.id && a.quant == p.quant)));
    }

    #[test]
    fn plus_de_materiel_ne_degrade_jamais() {
        let best = |g: &str, ram, k, c| rank(&rig(g, ram, k, c, "nvme4"), Usage::Equilibre)[0].score;
        assert!(best("RTX 5090", 64., "DDR5", "r9-x3d") >= best("RTX 4070", 64., "DDR5", "r9-x3d"));
        assert!(best("RTX 4070", 64., "DDR5", "r9-x3d") > best("GT 1030 GDDR5", 64., "DDR5", "r9-x3d"));
        assert!(best("RTX 3060 12 Go", 64., "DDR5", "r9-x3d") >= best("RTX 3060 12 Go", 16., "DDR3", "i5-23"));
    }

    #[test]
    fn nvme_continu_seulement_si_autorise() {
        let mut r = rig("RTX 4070", 32., "DDR5", "r7-am5", "nvme5");
        assert!(rank(&r, Usage::Equilibre).iter().all(|p| p.disk_role != "continu"));
        r.stream = true;
        assert!(rank(&r, Usage::Equilibre).iter().any(|p| p.disk_role == "continu"));
        r.storage = *storage("sata");
        assert!(rank(&r, Usage::Equilibre).iter().all(|p| p.disk_role != "continu"));
    }

    #[test]
    fn reconnait_les_noms_windows() {
        for (n, v, e) in [("NVIDIA GeForce RTX 4060 Ti", 16., "RTX 4060 Ti 16 Go"), ("NVIDIA GeForce RTX 4060 Ti", 8., "RTX 4060 Ti 8 Go"),
            ("NVIDIA GeForce RTX 3060 Laptop GPU", 6., "RTX 3060 Laptop"), ("AMD Radeon RX 9070 XT", 15.9, "RX 9070 XT"),
            ("AMD Radeon RX 9060 XT", 15.9, "RX 9060 XT 16 Go"), ("Radeon RX 580 Series", 8., "RX 580 8 Go"), ("NVIDIA GeForce GTX 1060 3GB", 3., "GTX 1060 3 Go"),
            ("NVIDIA GeForce GT 1030", 2., "GT 1030 GDDR5"), ("Intel(R) Arc(TM) B580 Graphics", 12., "Arc B580")] {
            assert_eq!(match_gpu(n, v).map(|g| g.name).unwrap_or_default(), e, "{n}");
        }
    }

    #[test]
    #[ignore = "affichage"]
    fn apercu() {
        for (g, ram, k, c) in [("RX 9070 XT", 64., "DDR4", "r9-am4"), ("RTX 5090", 64., "DDR5", "r9-x3d"), ("RTX 4090", 32., "DDR5", "r7-am5"), ("RTX 4070", 32., "DDR5", "r5-am5"),
            ("RTX 4070", 16., "DDR4", "r5-am4"), ("RTX 3060 12 Go", 16., "DDR4", "r5-am4"), ("RTX 4060", 16., "DDR5", "r5-am5"), ("RTX 3050 6 Go", 16., "DDR4", "r5-am4"), ("GTX 1650", 16., "DDR4", "i5-10"), ("GTX 1060 3 Go", 8., "DDR3", "i5-4"),
            ("GT 1030 GDDR5", 8., "DDR3", "i5-23"), ("GT 1030 DDR4", 32., "DDR4", "r5-am4"), ("RX 580 8 Go", 16., "DDR4", "r5-am4"), ("RX 550 2 Go", 8., "DDR3", "fx"), ("RX 7900 XTX", 128., "DDR5", "r9-x3d")] {
            let r = rig(g, ram, k, c, "nvme4");
            println!("\n## {g} {ram} {k}");
            for u in [Usage::Equilibre, Usage::Chat, Usage::Code, Usage::Taches, Usage::Jarvis] {
                let p = rank(&r, u);
                println!("{u:?}: {}", p.iter().take(3).map(|x| format!("{} {} {:.0}t/s {} {}", x.name, x.quant, x.tps, x.place, x.disk_role)).collect::<Vec<_>>().join(" | "));
            }
            println!("3D: {:?}", rank_3d(&r).iter().take(2).map(|x| (x.name, x.mode)).collect::<Vec<_>>());
        }
    }
}
