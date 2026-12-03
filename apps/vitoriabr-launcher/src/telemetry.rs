//! Coleta automática de specs do PC, métricas de FPS/RAM/VRAM do log e envio HTTPS para servidor.

use std::path::Path;

use serde::Serialize;

use crate::config::Launcher;
use crate::net;

#[derive(Debug, Serialize)]
pub struct HardwareSpecs {
    pub cpu: String,
    pub threads: usize,
    pub ram_total_gb: f64,
    pub gpu: String,
}

#[derive(Debug, Default, Serialize, PartialEq)]
pub struct MetricsSummary {
    pub amostras: usize,
    pub fps_medio: f64,
    pub fps_min: f64,
    pub fps_max: f64,
    pub ram_jogo_max_gb: f64,
    pub ram_pc_max_gb: f64,
    pub vram_max_gb: f64,
}

#[derive(Debug, Serialize)]
struct Payload {
    launcher_version: &'static str,
    tester: String,
    hardware: HardwareSpecs,
    metrics: MetricsSummary,
    log_name: String,
    log_content: String,
}

/// Coleta informações básicas do computador (CPU, threads, RAM total, GPU).
pub fn collect_specs(gpu_hint: Option<&str>) -> HardwareSpecs {
    let threads = std::thread::available_parallelism().map_or(0, |n| n.get());
    let cpu = std::env::var("PROCESSOR_IDENTIFIER").unwrap_or_else(|_| "Desconhecida".to_owned());
    let ram_total_gb = total_ram_gb();
    HardwareSpecs {
        cpu,
        threads,
        ram_total_gb,
        gpu: gpu_hint.unwrap_or("Desconhecida").to_owned(),
    }
}

fn total_ram_gb() -> f64 {
    #[repr(C)]
    #[allow(non_snake_case)]
    struct MemoryStatusEx {
        dwLength: u32,
        dwMemoryLoad: u32,
        ullTotalPhys: u64,
        ullAvailPhys: u64,
        ullTotalPageFile: u64,
        ullAvailPageFile: u64,
        ullTotalVirtual: u64,
        ullAvailVirtual: u64,
        ullAvailExtendedVirtual: u64,
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GlobalMemoryStatusEx(lpBuffer: *mut MemoryStatusEx) -> i32;
    }
    let mut st = MemoryStatusEx {
        dwLength: size_of::<MemoryStatusEx>() as u32,
        dwMemoryLoad: 0,
        ullTotalPhys: 0,
        ullAvailPhys: 0,
        ullTotalPageFile: 0,
        ullAvailPageFile: 0,
        ullTotalVirtual: 0,
        ullAvailVirtual: 0,
        ullAvailExtendedVirtual: 0,
    };
    // SAFETY: struct inicializada com `dwLength` válido.
    if unsafe { GlobalMemoryStatusEx(&mut st) } != 0 {
        (st.ullTotalPhys as f64 / (1u64 << 30) as f64 * 10.0).round() / 10.0
    } else {
        0.0
    }
}

/// Extrai resumo de FPS, RAM e VRAM a partir das linhas `telemetria: ...` do log.
pub fn parse_metrics(log_text: &str) -> MetricsSummary {
    let mut out = MetricsSummary::default();
    let mut fps_sum = 0.0;
    for line in log_text.lines() {
        let Some(rest) = line.strip_prefix("telemetria:") else {
            continue;
        };
        let mut fps = None;
        for part in rest.split_whitespace() {
            let Some((k, v)) = part.split_once('=') else { continue };
            let Ok(val) = v.parse::<f64>() else { continue };
            match k {
                "fps" => fps = Some(val),
                "ram_jogo_gb" => out.ram_jogo_max_gb = out.ram_jogo_max_gb.max(val),
                "ram_pc_usada_gb" => out.ram_pc_max_gb = out.ram_pc_max_gb.max(val),
                "vram_usada_gb" => out.vram_max_gb = out.vram_max_gb.max(val),
                _ => {}
            }
        }
        if let Some(f) = fps {
            out.amostras += 1;
            fps_sum += f;
            out.fps_min = if out.amostras == 1 { f } else { out.fps_min.min(f) };
            out.fps_max = out.fps_max.max(f);
        }
    }
    if out.amostras > 0 {
        out.fps_medio = (fps_sum / out.amostras as f64 * 10.0).round() / 10.0;
    }
    out
}

/// Remove o nome do usuário do Windows do texto do log por privacidade.
pub fn sanitize(text: &str) -> String {
    let user = std::env::var("USERNAME").unwrap_or_default();
    if user.is_empty() {
        return text.to_owned();
    }
    text.replace(&format!("\\{user}\\"), "\\<USER>\\")
        .replace(&format!("/{user}/"), "/<USER>/")
}

/// Gera o relatório JSON em `<data_dir>/logs/` e envia automaticamente via HTTPS POST se `telemetry_url` estiver configurada.
pub fn send_automatic(cfg: &Launcher, log_path: &Path, gpu_hint: Option<&str>) {
    let Ok(raw_log) = std::fs::read_to_string(log_path) else {
        return;
    };
    let clean_log = sanitize(&raw_log);
    let metrics = parse_metrics(&clean_log);
    let tester = if cfg.tester_name.trim().is_empty() {
        "Anônimo".to_owned()
    } else {
        cfg.tester_name.trim().to_owned()
    };
    let payload = Payload {
        launcher_version: env!("CARGO_PKG_VERSION"),
        tester,
        hardware: collect_specs(gpu_hint),
        metrics,
        log_name: log_path.file_name().map_or_else(String::new, |n| n.to_string_lossy().into_owned()),
        log_content: clean_log,
    };
    let Ok(json) = serde_json::to_vec_pretty(&payload) else {
        return;
    };
    let report_path = log_path.with_extension("telemetry.json");
    let _ = std::fs::write(&report_path, &json);

    let url = std::env::var("VITORIABR_TELEMETRY_URL")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .unwrap_or_else(|| cfg.telemetry_url.clone());
    if url.trim().is_empty() {
        return;
    }
    let key = std::env::var("VITORIABR_TELEMETRY_KEY")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .unwrap_or_else(|| cfg.telemetry_key.clone());
    let _ = net::post_json(url.trim(), &key, &json);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_fps_ram_and_vram_metrics_from_log() {
        let log = "\
alguma linha\n\
telemetria: fps=30.0 quadro_ms=33.3 ram_jogo_gb=24.1 ram_pc_usada_gb=30.0 ram_pc_total_gb=40.0 vram_usada_gb=11.5 vram_limite_gb=14.3 vram_compart_gb=2.1\n\
telemetria: fps=40.0 quadro_ms=25.0 ram_jogo_gb=25.5 ram_pc_usada_gb=31.2 ram_pc_total_gb=40.0 vram_usada_gb=12.8 vram_limite_gb=14.3 vram_compart_gb=2.4\n";
        let m = parse_metrics(log);
        assert_eq!(m.amostras, 2);
        assert_eq!(m.fps_medio, 35.0);
        assert_eq!(m.fps_min, 30.0);
        assert_eq!(m.fps_max, 40.0);
        assert_eq!(m.ram_jogo_max_gb, 25.5);
        assert_eq!(m.ram_pc_max_gb, 31.2);
        assert_eq!(m.vram_max_gb, 12.8);
    }
}
