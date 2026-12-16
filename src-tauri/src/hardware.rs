//! Hardwareprofil (ändert sich selten, wird gespeichert) und freier Speicher (immer frisch).

use crate::error::{AppError, Result};
use nvml_wrapper::Nvml;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;
use sysinfo::System;
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE, IDXGIFactory1,
};

const NVIDIA: u32 = 0x10de;
/// Darunter ist es praktisch immer integrierte Grafik, die sich den RAM teilt.
const MIN_DEDICATED: u64 = 2 << 30;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Gpu {
    pub name: String,
    pub vram: u64,
    pub dedicated: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Profile {
    pub cpu: String,
    pub threads: usize,
    pub ram: u64,
    pub gpus: Vec<Gpu>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Memory {
    pub ram_total: u64,
    pub ram_free: u64,
    pub vram_total: u64,
    /// `None`, wenn sich der freie Speicher nicht messen lässt (derzeit: nicht NVIDIA).
    pub vram_free: Option<u64>,
}

impl Memory {
    /// RAM, den eine Engine belegen darf, ohne dass Windows auslagern muss. Frei bleibt
    /// ein Achtel, mindestens 4 GB. Unter 2 GB geht es nicht, sonst startet kein Modell.
    pub fn ram_budget(&self) -> u64 {
        let reserve = (self.ram_total / 8).max(4 << 30);
        self.ram_free.saturating_sub(reserve).max(2 << 30)
    }

    /// Freier Speicher, wenn die laufende Engine beendet wäre. `before` wurde direkt
    /// vor ihrem Start gemessen. Windows verrät nicht, wie viel VRAM ein Prozess belegt.
    pub fn without_engine(mut self, before: &Memory) -> Memory {
        self.ram_free = self.ram_free.max(before.ram_free);
        self.vram_free = self.vram_free.max(before.vram_free);
        self
    }
}

fn nvml() -> Option<&'static Nvml> {
    static NVML: OnceLock<Option<Nvml>> = OnceLock::new();
    NVML.get_or_init(|| Nvml::init().ok()).as_ref()
}

fn nvidia_devices() -> Vec<(String, u64, u64)> {
    let Some(nvml) = nvml() else { return vec![] };
    (0..nvml.device_count().unwrap_or(0))
        .filter_map(|i| {
            let device = nvml.device_by_index(i).ok()?;
            let memory = device.memory_info().ok()?;
            Some((device.name().ok()?, memory.total, memory.free))
        })
        .collect()
}

fn dxgi_adapters(skip_nvidia: bool) -> Vec<Gpu> {
    let mut gpus = Vec::new();
    // SAFETY: reine Abfragen, die COM-Objekte räumt das windows-Crate auf.
    unsafe {
        let Ok(factory) = CreateDXGIFactory1::<IDXGIFactory1>() else {
            return gpus;
        };
        for i in 0.. {
            let Ok(adapter) = factory.EnumAdapters1(i) else {
                break;
            };
            let Ok(desc) = adapter.GetDesc1() else {
                continue;
            };
            let software = desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 != 0;
            if software || (skip_nvidia && desc.VendorId == NVIDIA) {
                continue;
            }
            let end = desc.Description.iter().position(|c| *c == 0);
            let gpu = Gpu {
                name: String::from_utf16_lossy(&desc.Description[..end.unwrap_or(128)]),
                vram: desc.DedicatedVideoMemory as u64,
                dedicated: desc.DedicatedVideoMemory as u64 >= MIN_DEDICATED,
            };
            // Virtuelle Monitore melden dieselbe Grafikkarte teils mehrfach.
            if !gpus.contains(&gpu) {
                gpus.push(gpu);
            }
        }
    }
    gpus
}

fn system() -> Result<System> {
    System::new().map_err(|e| AppError::new("hardware", e))
}

pub fn analyse() -> Result<Profile> {
    let mut system = system()?;
    system.refresh_memory();
    system.refresh_cpu_all();
    let nvidia = nvidia_devices();
    let mut gpus: Vec<Gpu> = nvidia
        .iter()
        .map(|(name, vram, _)| Gpu {
            name: name.clone(),
            vram: *vram,
            dedicated: true,
        })
        .collect();
    gpus.extend(dxgi_adapters(!nvidia.is_empty()));
    Ok(Profile {
        cpu: system
            .cpus()
            .first()
            .map(|c| c.brand().trim().to_string())
            .unwrap_or_default(),
        threads: system.cpus().len(),
        ram: system.total_memory(),
        gpus,
    })
}

pub fn memory(profile: &Profile) -> Result<Memory> {
    let mut system = system()?;
    system.refresh_memory();
    let dedicated = profile.gpus.iter().filter(|g| g.dedicated);
    let nvidia = nvidia_devices();
    // Nur eine Zahl nennen, wenn sie alle genutzten Karten abdeckt.
    let measurable = !nvidia.is_empty() && dedicated.clone().count() == nvidia.len();
    Ok(Memory {
        ram_total: system.total_memory(),
        ram_free: system.available_memory(),
        vram_total: dedicated.map(|g| g.vram).sum(),
        vram_free: measurable.then(|| nvidia.iter().map(|n| n.2).sum()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn some_ram_stays_free() {
        let budget = |total: u64, free: u64| {
            let memory = Memory {
                ram_total: total << 30,
                ram_free: free << 30,
                vram_total: 0,
                vram_free: None,
            };
            memory.ram_budget() >> 30
        };
        assert_eq!(budget(64, 40), 32);
        assert_eq!(budget(16, 10), 6);
        assert_eq!(budget(8, 3), 2);
    }

    #[test]
    fn running_engine_does_not_count_as_used() {
        let memory = |ram_free, vram_free| Memory {
            ram_total: 64,
            ram_free,
            vram_total: 12,
            vram_free,
        };
        let m = memory(35, Some(2)).without_engine(&memory(40, Some(11)));
        assert_eq!((m.ram_free, m.vram_free), (40, Some(11)));
        // Inzwischen mehr frei als damals: der aktuelle Wert zählt.
        let m = memory(50, Some(12)).without_engine(&memory(40, Some(11)));
        assert_eq!((m.ram_free, m.vram_free), (50, Some(12)));
    }
}
