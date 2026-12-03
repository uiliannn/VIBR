//! Abrir o jogo: as variáveis que o `VitoriaBR play` do fork põe (play.rs SETTINGS), o nosso pacote da thread de envio,
//! o que o usuário escolheu (o mesmo arquivo do menu F1), DLSS e geração de quadros oficiais da NVIDIA quando os 8
//! arquivos estão lá e assinados pela NVIDIA, e `vitoriabr-engine.exe run <jogo> --execute`. Porte do `jogar_Uilian.ps1`.

use std::collections::BTreeMap;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};

use crate::config::Launcher;
use crate::settings;

/// Sem janela de console para os processos que o launcher abre.
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const MNK_BINDINGS: &str = include_str!("../../../bindings.ini");

/// Os SETTINGS do `VitoriaBR play` do motor (`apps/VitoriaBR/src/play.rs`, v2026.11.29.05), o `UPLOAD_LOW=0`
/// (KNOWN_ISSUES Y), log só de avisos e o nosso pacote da thread de envio. Desde a v0.3.5:
/// - sem `vitoriabr_CARD_AWAKE` (mais lento na placa e no fps, como o `play.rs` diz e medimos);
/// - `BVH_MISS`, `NAN_SCRUB` e `SAMPLED_MARKS` como no `play.rs` (sem plantas roxas nem manchas pretas). As três entram na
///   chave do cache de shaders (`crates/vitoriabr-gpu/src/shader_cache.rs`): quem atualiza prepara de novo uma vez;
/// - o pacote de memória medido aqui (A2): janelas de cópia num só lado pelo BAR (`WINDOWS_BAR_MB=2048`,
///   `CARD_WINDOWS_MB=512`), texturas a 70% do orçamento e as frias soltas (`SAMPLED_EVICT=1`, que pede o
///   `SAMPLED_MARKS`); a biblioteca de pipelines não encolhe ao fechar (`LIBRARY_KEEP_MB=0`, o preparo completo fica).
///
/// Tudo isso pode ser trocado no arquivo de configurações (`vitoriabr_X=valor`; vazio tira a chave).
#[rustfmt::skip]
const DEFAULTS: &[(&str, &str)] = &[
    ("vitoriabr_THIN", "1"), ("vitoriabr_JOIN_PARTS", "8"), ("vitoriabr_RELAY", "2"), ("vitoriabr_RELAY_COPY", "1"),
    ("vitoriabr_WIDE_BACK", "1"), ("vitoriabr_CARD_REHASH_RUNS", "1"), ("vitoriabr_JOIN_COPIES", "1"), ("vitoriabr_CARD_STEPS", "2"),
    ("vitoriabr_CARD_BUFFERS_MIN_KB", "64"), ("vitoriabr_INDIRECT_WINDOW", "1"),
    ("vitoriabr_INDIRECT_BATCH", "2"), ("vitoriabr_UPLOAD_AHEAD", "0"), ("vitoriabr_SHOW_AFTER", "1"), ("vitoriabr_MAP_THREADS", "1"),
    ("vitoriabr_TEXSPK_PASS_MS", "8"), ("vitoriabr_PASSES_HOT", "1"), ("vitoriabr_HELPER_PRIORITY", "1"),
    ("vitoriabr_WC_NO_BACK", "1"), ("vitoriabr_WC_NO_BACK_MIN_KB", "1024"), ("vitoriabr_SOFT_VIEWS", "copies"),
    ("vitoriabr_TEXTURE_POOL", "1"), ("vitoriabr_RIPE_BLOCKS", "0"), ("vitoriabr_TEXTURE_NO_WAIT", "1"), ("vitoriabr_TEXTURE_CATCHUP", "1"),
    ("vitoriabr_TEXTURE_STAGE_MS", "24"), ("vitoriabr_LEVELS_ON_DEMAND", "0"), ("vitoriabr_PRELUDE_UPLOADS", "1"),
    ("vitoriabr_SHOW_NEW_LATER", "1"), ("vitoriabr_POOL_SMALL", "1"), ("vitoriabr_TABLED_REREAD", "1"), ("vitoriabr_QUEUE_HOST_TEXTURES", "0"),
    ("vitoriabr_HEAP_SYNC_FIRST", "1"), ("vitoriabr_SYNC_IN_PLACE", "1"), ("vitoriabr_SPANS_QUICK", "1"), ("vitoriabr_SYNC_FINE", "1"),
    ("vitoriabr_HEAP_SYNC_AT_SUBMIT", "1"), ("vitoriabr_AMBIENT", "0.8"), ("vitoriabr_AMBIENT_AIR", "1"),
    ("vitoriabr_BVH_MISS", "1"), ("vitoriabr_NAN_SCRUB", "1"),
    ("vitoriabr_EARLY_DEPTH", "1"), ("vitoriabr_LEAVE_OUT", "02384a60fda6f2d0,731a39171b568298"), ("vitoriabr_PIPELINE_BOOK", "1"),
    ("vitoriabr_SLOT_EVICT", "1"), ("vitoriabr_SAMPLED_MARKS", "1"), ("vitoriabr_SAMPLED_EVICT", "1"),
    ("vitoriabr_ALLOCATOR_TRIM", "1"), ("vitoriabr_BUDGET_PACK", "1"),
    ("vitoriabr_WINDOWS_BAR_MB", "4096"), ("vitoriabr_CARD_WINDOWS_MB", "0"), ("vitoriabr_TEXTURE_ROOM_PERCENT", "70"),
    ("vitoriabr_LIBRARY_KEEP_MB", "0"),
    ("vitoriabr_UPLOAD_LOW", "0"), ("vitoriabr_LOG", "warn"),
    ("vitoriabr_LAND_ASIDE", "1"), ("vitoriabr_PRELUDE_AHEAD", "1"), ("vitoriabr_LIST_CLOSED_POOL", "1"),
    ("vitoriabr_PORT_CONSTANTS", "0"), ("vitoriabr_SWEEP_CURSOR", "1"), ("vitoriabr_REFRESH_FAST", "1"),
    ("vitoriabr_TEX_HASH_EVERY", "64"), ("vitoriabr_TEX_ONCE_FRAME", "1"), ("vitoriabr_TEXTURE_TURN_SPREAD", "1"),
    ("vitoriabr_TEXTURE_SOFT_MB", "5120"), ("vitoriabr_WC_BAR", "1"), ("vitoriabr_WAIT_RESIDENT", "textures"),
    ("vitoriabr_LATE_WAIT_LISTS", "512"), ("vitoriabr_CARD_STEPS_JOIN", "4096"), ("vitoriabr_HEAP_HOOKS", "1"),
    ("vitoriabr_WAIT_SPIN", "100"), ("vitoriabr_WIDE_SPIN", "50"), ("vitoriabr_WIDE_CHUNK", "4"),
    ("vitoriabr_SUBMIT_PRIORITY", "2"), ("vitoriabr_SEND_BESIDE", "1"), ("vitoriabr_SETTLE_UNLOCKED", "1"),
    ("vitoriabr_COPY_BESIDE", "1"), ("vitoriabr_STORE_BESIDE", "1"),
    ("vitoriabr_SUBMIT_SPLIT", "1"), ("vitoriabr_ASK_FIRST", "1"),
    ("vitoriabr_OFF_LINE", "1"), ("vitoriabr_SNAP_BESIDE", "1"), ("vitoriabr_DUE_INDEX", "1"),
    ("vitoriabr_PLACED_FILLS", "1"), ("vitoriabr_RYZEN_PREP", "1"),
    ("vitoriabr_WRITES_FAST", "1"), ("vitoriabr_TEXBACK_SAME", "1"),
    ("vitoriabr_MNK", "1"), ("vitoriabr_MOUSE_CAPTURE", "1"), ("vitoriabr_CONTROLS", "keyboard"),
    // Otimizações de CPU: economia em pausa, publicação lock-free e retirement controlado por fence.
    ("vitoriabr_PAUSE_IDLE_SECS", "15"), ("vitoriabr_PAUSE_IDLE_FPS", "10"),
    ("vitoriabr_FAST_PUBLISH", "1"), ("vitoriabr_STREAM_RETIRE", "1"),
];

/// Threads de trabalho escaladas pelos núcleos lógicos do PC (`16` -> `5/4/4/4`, evitando contenção com o jogo).
fn default_threads(logical: usize) -> [(&'static str, usize); 4] {
    let aux = (logical / 4).clamp(2, 6);
    [
        ("vitoriabr_THIN_THREADS", (logical / 3).clamp(4, 8)),
        ("vitoriabr_VIEW_THREADS", aux),
        ("vitoriabr_UNDER_THREADS", aux),
        ("vitoriabr_LAND_THREADS", aux),
    ]
}

/// As alturas de cena do Series S que o F1 oferece e o modo do DLSS de cada uma (a imagem é 1920x1080), como o
/// `play.rs` do motor (`S_SIZES`): no Series S a altura escolhida manda no modo. Sem DLAA e sem 360p.
const S_SIZES: [(&str, &str); 3] = [("540", "performance"), ("626", "balanced"), ("720", "quality")];

/// Do arquivo de configurações nunca valem: o que baixa ou carrega coisa de terceiros (FSR da AMD, SDKs, o caminho
/// de uma DLL do MFG Unlocker), o que só o launcher decide (DLSS, geração de quadros, pastas) e as escolhas do menu
/// (`MENU_*`), tratadas à parte. O MFG Unlocker em si (`vitoriabr_MFG_UNLOCKER=1`) vale desde a v0.3.0 (decisão do
/// usuário, 30/11/2026): o motor baixa a v1.7.2 do autor e confere o SHA-256 do zip e da DLL
/// (`scripts/get-mfg-unlocker.ps1`) antes de carregar.
fn forbidden(var: &str) -> bool {
    let rest = var.trim_start_matches("vitoriabr_");
    ["DLSS", "FRAMEGEN", "FSR_", "MFG_UNLOCKER_DLL", "WARMUP_", "MENU_"].iter().any(|p| rest.starts_with(p))
        || [
            "STREAMLINE_DIR", "FIDELITYFX_DIR", "PC_DXC", "LIGHT_PROBE", "TEXTURE_STORE", "RECORD", "PRELOAD", "GAME_DIR", "CACHE_DIR",
            "DATA_DIR", "KEYS",
        ]
        .contains(&rest)
}

pub struct Plan {
    pub vars: BTreeMap<String, String>,
    pub console: String,
    pub summary: String,
    pub notes: Vec<String>,
    /// DLSS e geração de quadros: `Ok` com os arquivos da NVIDIA conferidos, ou o motivo de estarem desligados.
    pub nvidia: Result<(), crate::nvidia::NvidiaError>,
}

/// As variáveis e o console desta partida.
pub fn plan(cfg: &Launcher) -> Plan {
    let lines = settings::read(Path::new(&cfg.menu_file));
    let nvidia = crate::nvidia::check(Path::new(&cfg.nvidia_dir));
    plan_de(cfg, &lines, nvidia)
}

/// [`plan`] com as linhas do arquivo de configurações já lidas e a conferência dos arquivos da NVIDIA já feita
/// (os testes passam as duas).
fn plan_de(cfg: &Launcher, lines: &[(String, String)], nvidia: Result<(), crate::nvidia::NvidiaError>) -> Plan {
    fn migrate_dlss(d: &str) -> &str { if d == "ultraperformance" { "performance" } else { d } }
    fn migrate_s_res(r: &str) -> &str { if r == "360" { "540" } else { r } }
    let get = |k: &str| settings::saved(lines, k);
    let pos = |k: &str| lines.iter().rposition(|(n, _)| n == k);
    let mut v: BTreeMap<String, String> = DEFAULTS.iter().map(|(k, x)| ((*k).to_owned(), (*x).to_owned())).collect();
    let set = |v: &mut BTreeMap<String, String>, k: &str, x: &str| drop(v.insert(k.to_owned(), x.to_owned()));
    let logical = std::thread::available_parallelism().map_or(12, usize::from);
    for (k, n) in default_threads(logical) {
        set(&mut v, k, &n.to_string());
    }
    let mut notes = Vec::new();
    let console = if get("vitoriabr_MENU_CONSOLE") == Some("series-x") { "series-x" } else { "series-s" };
    let fps = get("vitoriabr_MENU_FPS").and_then(|f| f.parse::<u32>().ok()).filter(|f| (1..=1000).contains(f)).unwrap_or(1000);
    set(&mut v, "vitoriabr_FRAME_INTERVAL_US", &((1_000_000.0 / f64::from(fps)).round() as u64).to_string());
    let res = get("vitoriabr_MENU_RES").filter(|r| ["1440", "1080to1440", "4k"].contains(r)).unwrap_or("1440");
    if console == "series-x" {
        match res {
            "1440" => set(&mut v, "vitoriabr_NATIVE_1440P", "1"),
            "1080to1440" => set(&mut v, "vitoriabr_RENDER_1080P", "1"),
            _ => {}
        }
    }
    // DLSS e geração de quadros oficiais (como o `settings` do play.rs do motor).
    let (mut dlss, mut fg, mut fg_type) = ("off", 0u32, "auto");
    let mut s_res = "720";
    if nvidia.is_ok() {
        dlss = get("vitoriabr_MENU_DLSS")
            .map(migrate_dlss)
            .filter(|d| ["quality", "balanced", "performance", "dlaa", "off"].contains(d))
            .unwrap_or("performance");
        if console == "series-s" && dlss != "off" {
            s_res = S_SIZES
                .iter()
                .find(|(_, m)| *m == dlss)
                .map_or("720", |(h, _)| *h);
            let sres_wins = match (pos("vitoriabr_MENU_DLSS"), pos("vitoriabr_MENU_S_RES")) {
                (Some(d), Some(r)) => r > d,
                (None, Some(_)) => true,
                _ => false,
            };
            if sres_wins
                && let Some(r) = get("vitoriabr_MENU_S_RES")
                    .map(migrate_s_res)
                    .and_then(|r| S_SIZES.iter().find(|(h, _)| *h == r))
                    .map(|(h, _)| *h)
            {
                s_res = r;
            }
            if let Some((_, mode)) = S_SIZES.iter().find(|(h, _)| *h == s_res) {
                dlss = *mode;
            }
        }
        // 0 desligada (padrão), ou 2x a 6x.
        fg = get("vitoriabr_MENU_FRAMEGEN").and_then(|f| f.parse::<u32>().ok()).unwrap_or(0).min(6);
        if fg == 1 {
            fg = 2;
        }
        match get("vitoriabr_MENU_FG_TYPE") {
            Some("fsr") => notes.push("FSR 3 pede arquivos da AMD, que não estão instalados: usando o da NVIDIA".to_owned()),
            Some("dlss") => fg_type = "dlss",
            _ => {}
        }
        if dlss == "off" {
            fg = 0;
        } else {
            set(&mut v, "vitoriabr_DLSS", "1");
            set(&mut v, "vitoriabr_DLSS_MODE", dlss);
            set(&mut v, "vitoriabr_STREAMLINE_DIR", &cfg.nvidia_dir);
            // Só com a geração ligada: "pronta e desligada" (`FRAMEGEN_X=0`) põe os quadros na swap chain do
            // Streamline, que segurou uma RTX 5070 Ti em 14 fps contra 20 sem ela (play.rs, `--framegen-ready`).
            // Ligar no F1 uma partida que começou sem ela pede reinício (o F1 pergunta).
            if fg >= 2 {
                set(&mut v, "vitoriabr_FRAMEGEN", "1");
                set(&mut v, "vitoriabr_FRAMEGEN_X", &fg.to_string());
            }
            // As texturas ficam nos 70% do pacote de memória também com o frame gen (medido assim aqui: A2 com 2x).
        }
    }
    // As chaves da camada que o arquivo tem, por cima dos padrões.
    for (k, x) in lines {
        if k.starts_with("vitoriabr_MENU_") {
            continue;
        }
        if k == "vitoriabr_DLSS_PRESET" {
            if dlss != "off" && ["", "auto", "j", "k", "l", "m"].contains(&x.as_str()) {
                if x.is_empty() { v.remove(k) } else { v.insert(k.clone(), x.clone()) };
            }
            continue;
        }
        if k == "vitoriabr_TEXTURE_ROOM_PERCENT" {
            if x.parse::<u32>().is_ok_and(|p| (50..=97).contains(&p)) {
                v.insert(k.clone(), x.clone());
            }
            continue;
        }
        if forbidden(k) {
            notes.push(format!("{k} gravada no arquivo, mas bloqueada"));
            continue;
        }
        if x.is_empty() { v.remove(k) } else { v.insert(k.clone(), x.clone()) };
    }
    // FORÇAR 3X NA RTX 40 (F1; mod MFG Unlocker): liga o mod e passa a geração de 2x para 3x, como o `VitoriaBR play`
    // faz (`apps/VitoriaBR/src/play.rs`, `force_mfg`). Desligada continua desligada; 4x a 6x ficam.
    if dlss != "off" && get("vitoriabr_FORCE_MFG_RTX40") == Some("1") {
        set(&mut v, "vitoriabr_MFG_UNLOCKER", "1");
        if fg == 2 {
            fg = 3;
            set(&mut v, "vitoriabr_FRAMEGEN_X", "3");
        }
    }
    // Para o menu F1: onde gravar, como reiniciar (este launcher, `--play`) e o que mostrar como escolha atual.
    let me = std::env::current_exe().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
    let (fg_text, fps_text) = (fg.to_string(), fps.to_string());
    for (k, x) in [
        ("vitoriabr_MENU_FILE", cfg.menu_file.as_str()),
        ("vitoriabr_MENU_PLAY", me.as_str()),
        ("vitoriabr_MENU_ARGS", "--play"),
        ("vitoriabr_MENU_CONSOLE", console),
        ("vitoriabr_MENU_RES", res),
        ("vitoriabr_MENU_S_RES", s_res),
        ("vitoriabr_MENU_DLSS", dlss),
        ("vitoriabr_MENU_FRAMEGEN", fg_text.as_str()),
        ("vitoriabr_MENU_FG_TYPE", fg_type),
        ("vitoriabr_MENU_FPS", fps_text.as_str()),
        ("vitoriabr_GAME_DIR", cfg.game_dir.as_str()),
        ("vitoriabr_CACHE_DIR", cfg.cache_dir.as_str()),
        ("vitoriabr_DATA_DIR", cfg.data_dir.as_str()),
    ] {
        set(&mut v, k, x);
    }
    // Quem disse "agora não" ao convite do preparo no launcher não é perguntado de novo pelo F1 do jogo
    // (o motor guarda a marca dele à parte: `crates/vitoriabr-gpu/src/preload_mark.rs`).
    if crate::install::preparo_recusado(Path::new(&cfg.cache_dir), Path::new(&cfg.engine)) {
        set(&mut v, "vitoriabr_PRELOAD_ASK", "0");
    }
    if v.get("vitoriabr_MNK").is_some_and(|x| x == "1") && !v.contains_key("vitoriabr_MNK_BINDINGS") {
        let bindings = Path::new(&cfg.menu_file)
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."))
            .join("bindings.ini");
        set(&mut v, "vitoriabr_MNK_BINDINGS", &bindings.to_string_lossy());
    }
    let console_name = if console == "series-x" { "Series X" } else { "Series S" };
    let summary = match (&nvidia, dlss) {
        (Ok(()), "off") => format!("{console_name} · DLSS desligado"),
        (Ok(()), mode) => format!(
            "{console_name} · DLSS {} · {}",
            mode.to_uppercase(),
            match fg {
                0 => "geração de quadros desligada (o F1 liga; pede reinício)".to_owned(),
                2 => "geração de quadros 2x".to_owned(),
                n => format!("geração de quadros até {n}x (acima de 2x só na RTX 50)"),
            }
        ),
        (Err(_), _) => format!("{console_name} · sem DLSS (arquivos da NVIDIA ausentes)"),
    };
    Plan { vars: v, console: console.to_owned(), summary, notes, nvidia }
}

/// Se há um `vitoriabr.exe` ou `vitoriabr-engine.exe` rodando.
pub fn game_running() -> bool {
    ["vitoriabr.exe", "vitoriabr-engine.exe"].into_iter().any(|exe| {
        Command::new("tasklist")
            .args(["/FI", &format!("IMAGENAME eq {exe}"), "/NH"])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .is_ok_and(|o| String::from_utf8_lossy(&o.stdout).to_ascii_lowercase().contains(exe))
    })
}

/// Abre o jogo; devolve `(resumo, caminho_do_log)`.
pub fn play(cfg: &Launcher) -> Result<(String, std::path::PathBuf), String> {
    let game = cfg.game_exe();
    if !game.is_file() {
        return Err(format!("não achei o jogo em {} (Instalação > pasta do jogo)", game.display()));
    }
    let engine = Path::new(&cfg.engine);
    if !engine.is_file() {
        return Err(format!("não achei o motor em {}", engine.display()));
    }
    let engine_dir = engine.parent().unwrap_or(Path::new("."));
    // Nada ao lado do motor que o faça carregar DLL de terceiro (FSR, Streamline, MFG, DLLs de proxy).
    // `D3D12\` (Agility SDK oficial da Microsoft) é validada e mantida no Windows 10.
    for name in [
        "fidelityfx", "nvidia-sdk", "streamline", "mfg-unlocker", "MFGUnlocker.dll", "winmm.dll", "version.dll", "dxgi.dll",
        "d3d12.dll", "xinput1_4.dll", "dinput8.dll", "winhttp.dll",
    ] {
        if engine_dir.join(name).exists() {
            return Err(format!("não pode existir ao lado do motor: {}", engine_dir.join(name).display()));
        }
    }
    crate::install::ensure_d3d12(engine, &mut |_, _, _| {})?;
    // Um jogo por vez: o reinício pelo F1 chega aqui logo depois de o jogo anterior fechar.
    let began = std::time::Instant::now();
    while game_running() {
        if began.elapsed() > std::time::Duration::from_secs(30) {
            return Err("já há um jogo (vitoriabr-engine.exe) aberto".to_owned());
        }
        std::thread::sleep(std::time::Duration::from_millis(500));
    }
    for dir in [&cfg.data_dir, &cfg.cache_dir] {
        std::fs::create_dir_all(dir).map_err(|e| format!("não deu para criar {dir}: {e}"))?;
    }
    // O F1 grava as configurações sem criar a pasta: ela já tem que existir.
    if let Some(pasta) = Path::new(&cfg.menu_file).parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(pasta).map_err(|e| format!("não deu para criar {}: {e}", pasta.display()))?;
    }
    let plan = plan(cfg);
    if let Some(bindings) = plan.vars.get("vitoriabr_MNK_BINDINGS")
        && !Path::new(bindings).is_file()
    {
        if let Some(pasta) = Path::new(bindings).parent().filter(|p| !p.as_os_str().is_empty()) {
            let _ = std::fs::create_dir_all(pasta);
        }
        let _ = std::fs::write(bindings, MNK_BINDINGS);
    }
    let logs = Path::new(&cfg.data_dir).join("logs");
    std::fs::create_dir_all(&logs).map_err(|e| format!("não deu para criar {}: {e}", logs.display()))?;
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let log_path = logs.join(format!("VitoriaBR-{stamp}.log"));
    let log = std::fs::File::create(&log_path).map_err(|e| format!("não deu para criar o log: {e}"))?;
    let log2 = log.try_clone().map_err(|e| e.to_string())?;
    let mut cmd = Command::new(engine);
    // vitoriabr_* / VITORIABR_* herdadas (do terminal ou do jogo que se reiniciou pelo F1) não vazam para esta partida.
    for (k, _) in std::env::vars_os() {
        let s = k.to_string_lossy();
        if s.starts_with("vitoriabr_") || s.starts_with("VITORIABR_") {
            cmd.env_remove(k);
        }
    }
    cmd.envs(&plan.vars);
    for (k, v) in &plan.vars {
        if let Some(rest) = k.strip_prefix("vitoriabr_") {
            cmd.env(format!("VITORIABR_{rest}"), v);
        }
    }
    cmd.arg("run")
        .arg(&game)
        .arg("--execute")
        .arg("--console")
        .arg(&plan.console)
        .current_dir(engine_dir)
        .stdin(Stdio::null())
        .stdout(log)
        .stderr(log2)
        .creation_flags(CREATE_NO_WINDOW);
    cmd.spawn().map_err(|e| format!("o motor não abriu: {e}"))?;
    Ok((format!("{} — log em {}", plan.summary, log_path.display()), log_path))
}

#[cfg(test)]
mod tests {
    use super::{Plan, plan_de};
    use crate::config::Launcher;

    fn cfg() -> Launcher {
        Launcher {
            game_dir: "jogo".to_owned(),
            engine: "motor-inexistente/vitoriabr-engine.exe".to_owned(),
            data_dir: "dados".to_owned(),
            cache_dir: "cache-inexistente".to_owned(),
            nvidia_dir: "nvidia".to_owned(),
            menu_file: "VitoriaBR.txt".to_owned(),
            capa: String::new(),
            telemetry_url: String::new(),
            telemetry_key: String::new(),
            tester_name: String::new(),
        }
    }

    /// O plano com estas linhas no arquivo de configurações e os arquivos da NVIDIA conferidos (`nvidia`) ou não.
    fn com(linhas: &[(&str, &str)], nvidia: bool) -> Plan {
        let lines: Vec<(String, String)> = linhas.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect();
        plan_de(&cfg(), &lines, if nvidia { Ok(()) } else { Err(crate::nvidia::NvidiaError::MissingDll { dir: "jogo/NVIDIA".into(), name: "sl.interposer.dll".into() }) })
    }

    fn var<'a>(p: &'a Plan, k: &str) -> Option<&'a str> {
        p.vars.get(k).map(String::as_str)
    }

    #[test]
    fn a_altura_do_series_s_manda_no_modo_do_dlss() {
        // S_RES legado 360 migra para 540 / performance; quando DLSS vem depois de S_RES, DLSS vence.
        let p = com(&[("vitoriabr_MENU_CONSOLE", "series-s"), ("vitoriabr_MENU_S_RES", "360"), ("vitoriabr_MENU_DLSS", "performance")], true);
        assert_eq!(var(&p, "vitoriabr_DLSS_MODE"), Some("performance"));
        assert_eq!(var(&p, "vitoriabr_MENU_DLSS"), Some("performance"));
        assert_eq!(var(&p, "vitoriabr_MENU_S_RES"), Some("540"));
        let p2 = com(&[("vitoriabr_MENU_CONSOLE", "series-s"), ("vitoriabr_MENU_DLSS", "quality"), ("vitoriabr_MENU_S_RES", "540")], true);
        assert_eq!(var(&p2, "vitoriabr_DLSS_MODE"), Some("performance"));
        assert_eq!(var(&p2, "vitoriabr_MENU_S_RES"), Some("540"));
    }

    #[test]
    fn sem_altura_gravada_vale_a_do_modo() {
        let p = com(&[("vitoriabr_MENU_CONSOLE", "series-s"), ("vitoriabr_MENU_DLSS", "balanced")], true);
        assert_eq!(var(&p, "vitoriabr_DLSS_MODE"), Some("balanced"));
        assert_eq!(var(&p, "vitoriabr_MENU_S_RES"), Some("626"));
    }

    #[test]
    fn dlaa_no_series_s_vira_qualidade_em_720() {
        let p = com(&[("vitoriabr_MENU_CONSOLE", "series-s"), ("vitoriabr_MENU_DLSS", "dlaa")], true);
        assert_eq!(var(&p, "vitoriabr_DLSS_MODE"), Some("quality"));
        assert_eq!(var(&p, "vitoriabr_MENU_S_RES"), Some("720"));
    }

    #[test]
    fn no_series_x_a_altura_do_series_s_nao_vale() {
        let p = com(&[("vitoriabr_MENU_CONSOLE", "series-x"), ("vitoriabr_MENU_S_RES", "360"), ("vitoriabr_MENU_DLSS", "quality")], true);
        assert_eq!(var(&p, "vitoriabr_DLSS_MODE"), Some("quality"));
        assert_eq!(var(&p, "vitoriabr_NATIVE_1440P"), Some("1"));
    }

    #[test]
    fn sem_os_arquivos_da_nvidia_nao_ha_dlss_e_a_altura_fica_720() {
        let p = com(&[("vitoriabr_MENU_CONSOLE", "series-s"), ("vitoriabr_MENU_S_RES", "360"), ("vitoriabr_MENU_FRAMEGEN", "2")], false);
        assert_eq!(var(&p, "vitoriabr_DLSS"), None);
        assert_eq!(var(&p, "vitoriabr_FRAMEGEN"), None);
        assert_eq!(var(&p, "vitoriabr_MENU_S_RES"), Some("720"));
        assert_eq!(var(&p, "vitoriabr_MENU_DLSS"), Some("off"));
    }

    #[test]
    fn fg_desligado_nao_poe_a_swap_chain_do_streamline() {
        let p = com(&[("vitoriabr_MENU_DLSS", "performance"), ("vitoriabr_MENU_FRAMEGEN", "0")], true);
        assert_eq!(var(&p, "vitoriabr_DLSS"), Some("1"));
        assert_eq!(var(&p, "vitoriabr_FRAMEGEN"), None);
        assert_eq!(var(&p, "vitoriabr_FRAMEGEN_X"), None);
        assert_eq!(var(&p, "vitoriabr_MENU_FRAMEGEN"), Some("0"));
    }

    #[test]
    fn fg_2x_liga_a_geracao() {
        let p = com(&[("vitoriabr_MENU_DLSS", "performance"), ("vitoriabr_MENU_FRAMEGEN", "2")], true);
        assert_eq!(var(&p, "vitoriabr_FRAMEGEN"), Some("1"));
        assert_eq!(var(&p, "vitoriabr_FRAMEGEN_X"), Some("2"));
        // O pacote de memória fica nos 70% também com o frame gen.
        assert_eq!(var(&p, "vitoriabr_TEXTURE_ROOM_PERCENT"), Some("70"));
    }

    #[test]
    fn os_padroes_seguem_o_play_do_motor_e_o_pacote_de_memoria() {
        let p = com(&[], true);
        assert_eq!(var(&p, "vitoriabr_CARD_AWAKE"), None);
        assert_eq!(var(&p, "vitoriabr_AMBIENT_SPECULAR"), None);
        for (k, v) in [
            ("vitoriabr_BVH_MISS", "1"),
            ("vitoriabr_NAN_SCRUB", "1"),
            ("vitoriabr_SAMPLED_MARKS", "1"),
            ("vitoriabr_SAMPLED_EVICT", "1"),
            ("vitoriabr_SLOT_EVICT", "1"),
            ("vitoriabr_TEXSPK_PASS_MS", "8"),
            ("vitoriabr_PASSES_HOT", "1"),
            ("vitoriabr_HELPER_PRIORITY", "1"),
            ("vitoriabr_TEXTURE_CATCHUP", "1"),
            ("vitoriabr_TEXTURE_STAGE_MS", "24"),
            ("vitoriabr_AMBIENT_AIR", "1"),
            ("vitoriabr_WINDOWS_BAR_MB", "4096"),
            ("vitoriabr_CARD_WINDOWS_MB", "0"),
            ("vitoriabr_TEXTURE_ROOM_PERCENT", "70"),
            ("vitoriabr_POOL_SMALL", "1"),
            ("vitoriabr_UPLOAD_AHEAD", "0"),
            ("vitoriabr_PORT_CONSTANTS", "0"),
            ("vitoriabr_SWEEP_CURSOR", "1"),
            ("vitoriabr_REFRESH_FAST", "1"),
            ("vitoriabr_TEX_ONCE_FRAME", "1"),
            ("vitoriabr_TEXTURE_SOFT_MB", "5120"),
            ("vitoriabr_LIBRARY_KEEP_MB", "0"),
            ("vitoriabr_LAND_ASIDE", "1"),
            ("vitoriabr_SUBMIT_SPLIT", "1"),
            ("vitoriabr_ASK_FIRST", "1"),
            ("vitoriabr_OFF_LINE", "1"),
            ("vitoriabr_SNAP_BESIDE", "1"),
            ("vitoriabr_DUE_INDEX", "1"),
            ("vitoriabr_PLACED_FILLS", "1"),
            ("vitoriabr_RYZEN_PREP", "1"),
            ("vitoriabr_WRITES_FAST", "1"),
            ("vitoriabr_TEXBACK_SAME", "1"),
            ("vitoriabr_MNK", "1"),
            ("vitoriabr_MOUSE_CAPTURE", "1"),
            ("vitoriabr_CONTROLS", "keyboard"),
        ] {
            assert_eq!(var(&p, k), Some(v), "{k}");
        }
        assert_eq!(
            super::default_threads(24),
            [("vitoriabr_THIN_THREADS", 8), ("vitoriabr_VIEW_THREADS", 6), ("vitoriabr_UNDER_THREADS", 6), ("vitoriabr_LAND_THREADS", 6)]
        );
        assert_eq!(
            super::default_threads(12),
            [("vitoriabr_THIN_THREADS", 4), ("vitoriabr_VIEW_THREADS", 3), ("vitoriabr_UNDER_THREADS", 3), ("vitoriabr_LAND_THREADS", 3)]
        );
        assert_eq!(var(&p, "vitoriabr_DLSS_MODE"), Some("performance"));
        assert_eq!(var(&p, "vitoriabr_MENU_S_RES"), Some("540"));
        assert_eq!(var(&p, "vitoriabr_FRAMEGEN"), None);
        assert!(var(&p, "vitoriabr_MNK_BINDINGS").is_some_and(|b| b.ends_with("bindings.ini")));
        let sem_mnk = com(&[("vitoriabr_MNK", "")], true);
        assert_eq!(var(&sem_mnk, "vitoriabr_MNK_BINDINGS"), None);
    }

    #[test]
    fn o_arquivo_passa_por_cima_dos_padroes() {
        let p = com(
            &[("vitoriabr_TEXTURE_ROOM_PERCENT", "80"), ("vitoriabr_SAMPLED_EVICT", ""), ("vitoriabr_AMBIENT_SPECULAR", "1"), ("vitoriabr_WINDOWS_BAR_MB", "0")],
            true,
        );
        assert_eq!(var(&p, "vitoriabr_TEXTURE_ROOM_PERCENT"), Some("80"));
        assert_eq!(var(&p, "vitoriabr_SAMPLED_EVICT"), None);
        assert_eq!(var(&p, "vitoriabr_AMBIENT_SPECULAR"), Some("1"));
        assert_eq!(var(&p, "vitoriabr_WINDOWS_BAR_MB"), Some("0"));
    }
}
