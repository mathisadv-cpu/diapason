//! Lecture de la configuration réelle du PC (DXGI pour les cartes, WMI pour le reste).
use crate::hardware::{self, Gpu};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Default, Debug)]
pub struct Detected {
    pub cpu_name: String, pub cores: u32, pub cpu_id: Option<&'static str>,
    pub ram_gb: f64, pub ram_type: Option<&'static str>, pub ram_mts: Option<u32>, pub ram_sticks: u32,
    pub gpus: Vec<DetectedGpu>, pub storage: Option<&'static str>, pub disks: Vec<String>,
}
#[derive(Serialize, Debug)]
pub struct DetectedGpu { pub name: String, pub vram: f64, pub known: Option<Gpu> }

#[derive(Deserialize)] #[serde(rename = "Win32_Processor", rename_all = "PascalCase")]
struct Processor { name: String, number_of_cores: u32 }
#[derive(Deserialize)] #[serde(rename = "Win32_PhysicalMemory")]
struct Memory {
    #[serde(rename = "Capacity")] capacity: Option<u64>,
    #[serde(rename = "SMBIOSMemoryType")] kind: Option<u32>,
    #[serde(rename = "ConfiguredClockSpeed")] clock: Option<u32>,
}
#[derive(Deserialize)] #[serde(rename = "MSFT_PhysicalDisk", rename_all = "PascalCase")]
struct Disk { friendly_name: Option<String>, media_type: Option<u16>, bus_type: Option<u16> }

fn dxgi() -> Vec<(String, f64)> {
    use windows::Win32::Graphics::Dxgi::*;
    let mut out: Vec<(String, f64)> = vec![];
    unsafe {
        let Ok(factory) = CreateDXGIFactory1::<IDXGIFactory1>() else { return out };
        for i in 0.. {
            let Ok(adapter) = factory.EnumAdapters1(i) else { break };
            let Ok(d) = adapter.GetDesc1() else { continue };
            if d.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 != 0 { continue; }
            let end = d.Description.iter().position(|&c| c == 0).unwrap_or(d.Description.len());
            let e = (String::from_utf16_lossy(&d.Description[..end]).trim().to_string(), d.DedicatedVideoMemory as f64 / 1073741824.);
            if !out.contains(&e) { out.push(e); }
        }
    }
    out
}

pub fn match_cpu(name: &str) -> Option<&'static str> {
    let up = name.to_uppercase();
    let words: Vec<&str> = up.split([' ', '-']).collect();
    hardware::CPUS.iter().find(|c| c.name.to_uppercase().split([' ', '/', ',', '(', ')'])
        .any(|t| t.len() >= 4 && t.chars().next().unwrap().is_ascii_digit() && words.contains(&t))).map(|c| c.id)
}

pub fn detect() -> Detected {
    let mut d = Detected::default();
    d.gpus = dxgi().into_iter().filter(|(n, v)| *v >= 1. && !n.contains("Virtual") && !n.contains("Microsoft Basic"))
        .map(|(name, vram)| DetectedGpu { known: hardware::match_gpu(&name, vram), name, vram }).collect();
    // Carte dédiée la plus performante d'abord ; un circuit intégré n'est jamais « connu ».
    d.gpus.sort_by(|a, b| {
        let k = |g: &DetectedGpu| g.known.as_ref().map_or(0., |x| x.vram * 1000. + x.bw);
        k(b).total_cmp(&k(a)).then(b.vram.total_cmp(&a.vram))
    });
    if let Ok(w) = wmi::WMIConnection::new() {
        if let Some(p) = w.query::<Processor>().ok().and_then(|v| v.into_iter().next()) {
            d.cpu_id = match_cpu(&p.name);
            d.cpu_name = p.name.trim().to_string();
            d.cores = p.number_of_cores;
        }
        if let Ok(m) = w.query::<Memory>() {
            d.ram_gb = m.iter().filter_map(|x| x.capacity).sum::<u64>() as f64 / 1073741824.;
            d.ram_sticks = m.len() as u32;
            d.ram_mts = m.iter().filter_map(|x| x.clock).filter(|&c| c > 0).min();
            d.ram_type = m.iter().filter_map(|x| x.kind).find_map(|k| match k {
                24 | 29 => Some("DDR3"), 26 | 30 => Some("DDR4"), 34 | 35 => Some("DDR5"), _ => None,
            });
        }
    }
    if let Ok(w) = wmi::WMIConnection::with_namespace_path("ROOT\\Microsoft\\Windows\\Storage") {
        for x in w.query::<Disk>().unwrap_or_default() {
            // BusType 17 = NVMe ; 7 = USB, ignoré ; MediaType 3 = HDD, 4 = SSD
            let id = match (x.bus_type, x.media_type) { (Some(7), _) => continue, (Some(17), _) => "nvme4", (_, Some(4)) => "sata", (_, Some(3)) => "hdd", _ => continue };
            d.disks.push(format!("{} ({})", x.friendly_name.unwrap_or_default(), match id { "nvme4" => "NVMe", "sata" => "SSD SATA", _ => "HDD" }));
            let rank = |i: &str| ["nvme4", "sata", "hdd"].iter().position(|y| *y == i).unwrap_or(9);
            if d.storage.is_none_or(|s| rank(id) < rank(s)) { d.storage = Some(id); }
        }
    }
    d
}

#[cfg(test)]
mod tests {
    #[test]
    fn processeurs() {
        assert_eq!(super::match_cpu("AMD Ryzen 9 5950X 16-Core Processor"), Some("r9-am4"));
        assert_eq!(super::match_cpu("Intel(R) Core(TM) i7-4790K CPU @ 4.00GHz"), Some("i7-4"));
        assert_eq!(super::match_cpu("Intel(R) Core(TM) i5-13600K"), Some("i5-1x"));
        assert_eq!(super::match_cpu("Processeur inconnu 1234"), None);
    }
    #[test]
    #[ignore = "dépend du PC"]
    fn ce_pc() { println!("{:#?}", super::detect()); }
}
