//! Tables de matériel : cartes graphiques, processeurs, mémoire et stockage.
use serde::Serialize;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Vendor { Nvidia, Amd, Intel }

#[derive(Clone, Debug, Serialize)]
pub struct Gpu {
    pub name: String,
    pub series: &'static str,
    pub vendor: Vendor,
    pub vram: f64,
    /// Bande passante mémoire en Go/s.
    pub bw: f64,
    pub laptop: bool,
    /// Part de la bande passante réellement exploitable en inférence.
    #[serde(skip)]
    pub eff: f64,
    pub backend: &'static str,
}

type Row = (&'static str, f64, f64);

const NV: &[(&str, f64, &str, &[Row])] = &[
    ("RTX 50", 0.80, "CUDA", &[
        ("RTX 5090", 32., 1792.), ("RTX 5090 D", 32., 1792.), ("RTX 5080", 16., 960.), ("RTX 5070 Ti", 16., 896.),
        ("RTX 5070", 12., 672.), ("RTX 5060 Ti 16 Go", 16., 448.), ("RTX 5060 Ti 8 Go", 8., 448.),
        ("RTX 5060", 8., 448.), ("RTX 5050", 8., 320.),
        ("RTX 5090 Laptop", 24., 896.), ("RTX 5080 Laptop", 16., 896.), ("RTX 5070 Ti Laptop", 12., 672.),
        ("RTX 5070 Laptop 12 Go", 12., 384.), ("RTX 5070 Laptop 8 Go", 8., 384.), ("RTX 5060 Laptop", 8., 384.), ("RTX 5050 Laptop", 8., 384.),
    ]),
    ("RTX 40", 0.80, "CUDA", &[
        ("RTX 4090", 24., 1008.), ("RTX 4080 SUPER", 16., 736.), ("RTX 4080", 16., 717.), ("RTX 4070 Ti SUPER", 16., 672.),
        ("RTX 4070 Ti", 12., 504.), ("RTX 4070 SUPER", 12., 504.), ("RTX 4070", 12., 504.),
        ("RTX 4060 Ti 16 Go", 16., 288.), ("RTX 4060 Ti 8 Go", 8., 288.), ("RTX 4060", 8., 272.),
        ("RTX 4090 Laptop", 16., 576.), ("RTX 4080 Laptop", 12., 432.), ("RTX 4070 Laptop", 8., 256.),
        ("RTX 4060 Laptop", 8., 256.), ("RTX 4050 Laptop", 6., 192.),
    ]),
    ("RTX 30", 0.72, "CUDA", &[
        ("RTX 3090 Ti", 24., 1008.), ("RTX 3090", 24., 936.), ("RTX 3080 Ti", 12., 912.), ("RTX 3080 12 Go", 12., 912.),
        ("RTX 3080 10 Go", 10., 760.), ("RTX 3070 Ti", 8., 608.), ("RTX 3070", 8., 448.), ("RTX 3060 Ti", 8., 448.),
        ("RTX 3060 12 Go", 12., 360.), ("RTX 3060 8 Go", 8., 240.), ("RTX 3050 8 Go", 8., 224.), ("RTX 3050 6 Go", 6., 168.),
        ("RTX 3080 Ti Laptop", 16., 512.), ("RTX 3080 Laptop 16 Go", 16., 448.), ("RTX 3080 Laptop 8 Go", 8., 448.),
        ("RTX 3070 Ti Laptop", 8., 448.), ("RTX 3070 Laptop", 8., 448.), ("RTX 3060 Laptop", 6., 336.),
        ("RTX 3050 Ti Laptop", 4., 192.), ("RTX 3050 Laptop 6 Go", 6., 144.), ("RTX 3050 Laptop 4 Go", 4., 192.),
    ]),
    ("RTX 20", 0.70, "CUDA", &[
        ("TITAN RTX", 24., 672.), ("RTX 2080 Ti", 11., 616.), ("RTX 2080 SUPER", 8., 496.), ("RTX 2080", 8., 448.),
        ("RTX 2070 SUPER", 8., 448.), ("RTX 2070", 8., 448.), ("RTX 2060 SUPER", 8., 448.), ("RTX 2060 12 Go", 12., 336.),
        ("RTX 2060 6 Go", 6., 336.),
        ("RTX 2080 Laptop", 8., 384.), ("RTX 2070 Laptop", 8., 384.), ("RTX 2060 Laptop", 6., 264.), ("RTX 2050 Laptop", 4., 112.),
    ]),
    ("GTX 16", 0.62, "CUDA", &[
        ("GTX 1660 Ti", 6., 288.), ("GTX 1660 SUPER", 6., 336.), ("GTX 1660", 6., 192.), ("GTX 1650 SUPER", 4., 192.),
        ("GTX 1650", 4., 128.), ("GTX 1630", 4., 96.),
        ("GTX 1660 Ti Laptop", 6., 288.), ("GTX 1650 Ti Laptop", 4., 192.), ("GTX 1650 Laptop", 4., 128.),
    ]),
    ("GTX 10", 0.58, "CUDA (ancien)", &[
        ("TITAN Xp", 12., 547.), ("GTX 1080 Ti", 11., 484.), ("GTX 1080", 8., 320.), ("GTX 1070 Ti", 8., 256.),
        ("GTX 1070", 8., 256.), ("GTX 1060 6 Go", 6., 192.), ("GTX 1060 5 Go", 5., 160.), ("GTX 1060 3 Go", 3., 192.),
        ("GTX 1050 Ti", 4., 112.), ("GTX 1050 3 Go", 3., 84.), ("GTX 1050 2 Go", 2., 112.),
        ("GT 1030 GDDR5", 2., 48.), ("GT 1030 DDR4", 2., 16.8),
    ]),
];

const AMD: &[(&str, f64, &str, &[Row])] = &[
    ("RX 9000", 0.80, "ROCm / Vulkan", &[
        ("RX 9070 XT", 16., 640.), ("RX 9070", 16., 560.), ("RX 9070 GRE", 12., 432.), ("RX 9060 XT 16 Go", 16., 320.),
        ("RX 9060 XT 8 Go", 8., 320.), ("RX 9060", 8., 288.), ("RX 9050", 8., 288.),
    ]),
    ("RX 7000", 0.80, "ROCm / Vulkan", &[
        ("RX 7900 XTX", 24., 960.), ("RX 7900 XT", 20., 800.), ("RX 7900 GRE", 16., 576.), ("RX 7800 XT", 16., 624.),
        ("RX 7700 XT", 12., 432.), ("RX 7700", 16., 624.), ("RX 7600 XT", 16., 288.), ("RX 7650 GRE", 8., 288.),
        ("RX 7600", 8., 288.), ("RX 7400", 8., 173.),
        ("RX 7900M", 16., 576.), ("RX 7800M", 12., 432.), ("RX 7600M XT", 8., 288.), ("RX 7600S", 8., 256.),
    ]),
    ("RX 6000", 0.70, "Vulkan", &[
        ("RX 6950 XT", 16., 576.), ("RX 6900 XT", 16., 512.), ("RX 6800 XT", 16., 512.), ("RX 6800", 16., 512.),
        ("RX 6750 XT", 12., 432.), ("RX 6700 XT", 12., 384.), ("RX 6750 GRE 12 Go", 12., 432.), ("RX 6750 GRE 10 Go", 10., 320.),
        ("RX 6700", 10., 320.), ("RX 6650 XT", 8., 280.), ("RX 6600 XT", 8., 256.), ("RX 6600", 8., 224.),
        ("RX 6500 XT 8 Go", 8., 144.), ("RX 6500 XT 4 Go", 4., 144.), ("RX 6400", 4., 128.),
        ("RX 6850M XT", 12., 432.), ("RX 6800M", 12., 384.), ("RX 6700M", 10., 320.), ("RX 6600M", 8., 224.),
    ]),
    ("RX 5000", 0.60, "Vulkan", &[
        ("RX 5700 XT", 8., 448.), ("RX 5700", 8., 448.), ("RX 5600 XT", 6., 336.), ("RX 5500 XT 8 Go", 8., 224.),
        ("RX 5500 XT 4 Go", 4., 224.),
    ]),
    ("Vega", 0.50, "Vulkan", &[
        ("Radeon VII", 16., 1024.), ("RX Vega 64", 8., 484.), ("RX Vega 56", 8., 410.),
    ]),
    ("RX 500 / 400", 0.50, "Vulkan", &[
        ("RX 590", 8., 256.), ("RX 580 8 Go", 8., 256.), ("RX 580 4 Go", 4., 224.), ("RX 570 8 Go", 8., 224.), ("RX 570 4 Go", 4., 224.),
        ("RX 480 8 Go", 8., 256.), ("RX 480 4 Go", 4., 224.), ("RX 470", 4., 211.), ("RX 560", 4., 112.), ("RX 460", 4., 112.),
        ("RX 550 4 Go", 4., 112.), ("RX 550 2 Go", 2., 112.),
    ]),
];

const INTEL: &[(&str, f64, &str, &[Row])] = &[("Arc", 0.55, "Vulkan / SYCL", &[
    ("Arc B580", 12., 456.), ("Arc B570", 10., 380.), ("Arc A770 16 Go", 16., 560.), ("Arc A770 8 Go", 8., 512.),
    ("Arc A750", 8., 512.), ("Arc A580", 8., 512.), ("Arc A380", 6., 186.), ("Arc A310", 4., 124.),
])];

pub fn gpus(vendor: Vendor) -> Vec<Gpu> {
    let t = match vendor { Vendor::Nvidia => NV, Vendor::Amd => AMD, Vendor::Intel => INTEL };
    t.iter().flat_map(|(series, eff, backend, rows)| rows.iter().map(move |&(name, vram, bw)| Gpu {
        name: name.into(), series, vendor, vram, bw, backend, eff: *eff,
        laptop: name.contains("Laptop") || name.split(' ').any(|w| w.len() == 5 && (w.ends_with('M') || w.ends_with('S')) && w.starts_with(['6', '7'])),
    })).collect()
}

fn norm(s: &str) -> String {
    let mut s = s.to_uppercase();
    for x in ["(TM)", "(R)", "NVIDIA", "GEFORCE", "AMD", "RADEON", "INTEL", "GRAPHICS", "SERIES", "GPU", "GDDR5", "DDR4", "WITH MAX-Q DESIGN"] { s = s.replace(x, " "); }
    let words: Vec<&str> = s.split_whitespace().collect();
    let mut out: Vec<&str> = vec![];
    let mut i = 0;
    while i < words.len() {
        // on retire « 16 Go » / « 16GB » : la VRAM départage les variantes
        if i + 1 < words.len() && words[i].parse::<u32>().is_ok() && matches!(words[i + 1], "GO" | "GB") { i += 2; continue; }
        if words[i].ends_with("GB") { i += 1; continue; }
        out.push(words[i]); i += 1;
    }
    out.join(" ")
}

/// Retrouve une carte à partir du nom donné par Windows et de sa VRAM réelle.
pub fn match_gpu(name: &str, vram: f64) -> Option<Gpu> {
    let up = name.to_uppercase();
    let v = if up.contains("NVIDIA") || up.contains("GEFORCE") { Vendor::Nvidia }
        else if up.contains("RADEON") || up.contains("AMD") { Vendor::Amd }
        else if up.contains("ARC") { Vendor::Intel } else { return None };
    let n = norm(name);
    gpus(v).into_iter().filter(|g| norm(&g.name) == n)
        .min_by(|a, b| (a.vram - vram).abs().total_cmp(&(b.vram - vram).abs()))
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Cpu {
    pub id: &'static str,
    pub name: &'static str,
    pub ram: &'static [&'static str],
    /// Débit mémoire maximal que le processeur sait absorber en inférence (Go/s).
    #[serde(skip)]
    pub cap: f64,
}

const D3: &[&str] = &["DDR3"];
const D4: &[&str] = &["DDR4"];
const D5: &[&str] = &["DDR5"];
const D45: &[&str] = &["DDR5", "DDR4"];
const D34: &[&str] = &["DDR4", "DDR3"];

pub const CPUS: &[Cpu] = &[
    Cpu { id: "r9-x3d", name: "Ryzen 9 9950X / 9900X / 7950X / 7900X", ram: D5, cap: 85. },
    Cpu { id: "r7-am5", name: "Ryzen 7 9800X3D / 9700X / 7800X3D / 7700X", ram: D5, cap: 68. },
    Cpu { id: "r5-am5", name: "Ryzen 5 9600X / 7600X / 7500F / 8600G", ram: D5, cap: 60. },
    Cpu { id: "cu9", name: "Core Ultra 9 285K / Ultra 7 265K", ram: D5, cap: 92. },
    Cpu { id: "cu5", name: "Core Ultra 5 245K / 225", ram: D5, cap: 78. },
    Cpu { id: "i9-1x", name: "Core i9 14900K / 13900K / 12900K", ram: D45, cap: 85. },
    Cpu { id: "i7-1x", name: "Core i7 14700K / 13700K / 12700K", ram: D45, cap: 80. },
    Cpu { id: "i5-1x", name: "Core i5 14600K / 13600K / 13400F / 12400F", ram: D45, cap: 65. },
    Cpu { id: "i3-1x", name: "Core i3 14100F / 13100F / 12100F", ram: D45, cap: 45. },
    Cpu { id: "r9-am4", name: "Ryzen 9 5950X / 5900X / 3950X / 3900X", ram: D4, cap: 50. },
    Cpu { id: "r7-am4", name: "Ryzen 7 5800X3D / 5700X / 3700X", ram: D4, cap: 46. },
    Cpu { id: "r5-am4", name: "Ryzen 5 5600X / 5600 / 3600", ram: D4, cap: 42. },
    Cpu { id: "r-zen1", name: "Ryzen 1000 / 2000 (1600, 1700X, 2600, 2700X)", ram: D4, cap: 28. },
    Cpu { id: "r3-am4", name: "Ryzen 3 3100 / 3200G / 2200G", ram: D4, cap: 24. },
    Cpu { id: "i9-10", name: "Core i9 11900K / 10900K / 9900K", ram: D4, cap: 42. },
    Cpu { id: "i7-10", name: "Core i7 11700K / 10700K / 9700K / 8700K", ram: D4, cap: 38. },
    Cpu { id: "i5-10", name: "Core i5 11400F / 10400F / 9400F / 8400", ram: D4, cap: 32. },
    Cpu { id: "i7-67", name: "Core i7 7700K / 6700K", ram: D34, cap: 26. },
    Cpu { id: "i5-67", name: "Core i5 7500 / 6500, i3 8100 / 10100F", ram: D34, cap: 22. },
    Cpu { id: "i7-4", name: "Core i7 4790K / 4770 / 5775C", ram: D3, cap: 19. },
    Cpu { id: "i5-4", name: "Core i5 4690K / 4570 / 4460", ram: D3, cap: 16. },
    Cpu { id: "i7-23", name: "Core i7 3770K / 2600K (sans AVX2)", ram: D3, cap: 11. },
    Cpu { id: "i5-23", name: "Core i5 3570K / 2500K (sans AVX2)", ram: D3, cap: 9. },
    Cpu { id: "fx", name: "AMD FX 8350 / 6300", ram: D3, cap: 8. },
];

pub fn cpu(id: &str) -> Option<&'static Cpu> { CPUS.iter().find(|c| c.id == id) }

/// Débit absorbable estimé pour un processeur détecté mais absent de la liste.
pub fn cpu_cap_guess(name: &str, cores: u32, ram: &str) -> f64 {
    if name.to_uppercase().contains("AI MAX") { return 170.; }
    match ram {
        "DDR5" => (35. + cores as f64 * 4.).min(90.),
        "DDR4" => (14. + cores as f64 * 3.5).min(50.),
        _ => (4. + cores as f64 * 3.).min(18.),
    }
}

/// Bande passante théorique en double canal (Go/s) pour une fréquence courante.
pub fn ram_bw(kind: &str) -> f64 { match kind { "DDR5" => 89.6, "DDR4" => 51.2, _ => 25.6 } }

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Storage { pub id: &'static str, pub name: &'static str, #[serde(skip)] pub read: f64, pub solid: bool, pub nvme: bool }

pub const STORAGES: &[Storage] = &[
    Storage { id: "nvme5", name: "NVMe PCIe 5.0", read: 12., solid: true, nvme: true },
    Storage { id: "nvme4", name: "NVMe PCIe 4.0", read: 6.5, solid: true, nvme: true },
    Storage { id: "nvme3", name: "NVMe PCIe 3.0", read: 3.2, solid: true, nvme: true },
    Storage { id: "sata", name: "SSD SATA", read: 0.53, solid: true, nvme: false },
    Storage { id: "hdd", name: "Disque dur (HDD)", read: 0.15, solid: false, nvme: false },
];
pub fn storage(id: &str) -> &'static Storage { STORAGES.iter().find(|s| s.id == id).unwrap_or(&STORAGES[1]) }
