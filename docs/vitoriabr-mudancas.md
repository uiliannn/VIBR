# Mudanças do VitoriaBR3.0 (`VitoriaBR3.0.exe`, menu F1/F2/F3 e telemetria)

Resumo técnico das alterações aplicadas sobre a base do repositório para criar o ecossistema **VitoriaBR3.0**: renomeação de projeto, novo launcher nativo Win32/Direct2D, tema e tradução do menu no jogo, ajustes de CPU, telemetria automática em MySQL e distribuição de builds via servidor próprio.

## 1. Identidade e estrutura do projeto

| Item | Configuração atual |
|---|---|
| Identificador do projeto / variáveis | `vitoriabr` / `VITORIABR_*` |
| Autor / repositório | `Uilian` / `uiliannn/VIBR` |
| Executável do launcher | `VitoriaBR3.0.exe` (alvo Cargo `VitoriaBR3_0`) |
| Executável do motor | `vitoriabr.exe` |
| Arquivo de configuração do launcher | `VitoriaBR-launcher.toml` |
| Controle de versão | Repositório limpo sem `.git` / `.github` legados |

## 2. Launcher nativo (`apps/vitoriabr-launcher`)

O launcher (`src/ui/telas.rs`, `src/ui/mod.rs`, `src/config.rs`, `src/atualizar.rs`, `src/telemetry.rs`, `src/launch.rs`, `src/net.rs`) mantém a renderização direta em Win32 + Direct2D/DirectWrite e recebeu as seguintes alterações:

| Área | Alteração | Onde |
|---|---|---|
| Navegação | Abas movidas da lateral/rodapé para o cabeçalho superior (`INÍCIO`, `GRÁFICOS`, `DESEMPENHO`, `TELA`, `INSTALAÇÃO`, `ATUALIZAÇÕES`, `LOG`) | `src/ui/telas.rs` |
| Marca | Cabeçalho e tela inicial exibindo `VITORIABR3.0` | `src/ui/telas.rs`, `src/ui/mod.rs` |
| Nome do testador | Campo `USUÁRIO` (`tester_name`) editável inline na aba `INSTALAÇÃO` (`ALTERAR NOME` / `SALVAR (ENTER)`), salvo em `VitoriaBR-launcher.toml` e enviado nos logs | `src/config.rs`, `src/ui/telas.rs`, `src/ui/mod.rs` |
| Checagem de atualização | Botão `CHECAR ATUALIZAÇÃO` no topo direito da aba `INÍCIO` e na aba `ATUALIZAÇÕES` consultando `https://vitoriabr.uilian.cloud/api.php?action=downloads` (`latest_launcher`) | `src/atualizar.rs`, `src/ui/telas.rs` |
| Download da engine | Botão `BAIXAR O MOTOR` na aba `INSTALAÇÃO` sempre disponível ao lado de `ESCOLHER`, baixando `latest_engine` (`.exe` ou `.zip`) de `downloads/engine/` | `src/atualizar.rs`, `src/ui/telas.rs` |
| Telemetria automática | Ao encerrar o jogo, coleta CPU, threads, RAM total, GPU, usuário testador e métricas do log (`FPS` médio/mín/máx, `RAM` do jogo/PC, `VRAM`) e envia automaticamente via `POST` JSON com `X-API-Key` | `src/telemetry.rs`, `src/net.rs`, `src/ui/mod.rs` |
| Detecção de processo | `game_running()` verifica tanto `vitoriabr.exe` quanto `vitoriabr-engine.exe` | `src/launch.rs` |

### Otimizações padrão de CPU (`apps/vitoriabr-launcher/src/launch.rs`)

Backup criado antes da alteração em `VitoriaBR-launcher` (`VitoriaBR3.0-backup-antes-cpu.zip`). Os padrões enviados ao motor quando não sobrescritos pelo usuário passaram a priorizar menor contenção de CPU:

- `VITORIABR_WAIT_SPIN=100`
- `VITORIABR_WIDE_SPIN=50`
- `VITORIABR_PAUSE_IDLE_SECS=15` e `VITORIABR_PAUSE_IDLE_FPS=10`
- `VITORIABR_FAST_PUBLISH=1` e `VITORIABR_STREAM_RETIRE=1`
- Redução do cálculo de `default_threads` para evitar saturação de núcleos em máquinas com muitos threads.

## 3. Menu no jogo (`crates/vitoriabr-gpu/src/host/`)

| Arquivo | Mudança |
|---|---|
| `font.rs` | Paleta e tema visual **Miami Neon** (tons neon rosa, ciano, âmbar e roxo escuro). |
| `menu.rs` | Tradução completa do menu **F1** para português (abas, opções, avisos, saves e atalhos) e rodapé `REPO` alterado para `"Desenvolvido por:Uilian"`. |
| `panel.rs` | Tradução do **Advisor (F2)** e do **Painel de Estatísticas (F3)** para português, além da função `maybe_log_telemetry()` que grava métricas periódicas a cada 10 segundos no log (`telemetria: fps=... ram=... vram=...`). |

## 4. Servidor de telemetria e distribuição

- Recepção automática de telemetria e logs de execução enviados pelo launcher.
- Armazenamento estruturado das métricas (`FPS`, `RAM`, `VRAM`, hardware e nome do testador).
- Distribuição de versões separadas por categoria (**Launcher** e **Engine**) para atualização pelo próprio launcher.

## 5. Publicador externo (`VitoriaBR-Publisher.exe`)

Criado em projeto independente fora do repositório Git (`vitoriabr-publisher`) para não expor credenciais nem binários de publicação no controle de versão:

- Interface Win32 + Direct2D/DirectWrite (também operável via CLI com `--tipo`, `--versao`, `--origem`).
- Empacota **Launcher** ou **Engine** em `.zip` (Deflate via `zlib-rs`), incluindo automaticamente `.dll`s e arquivos extras da pasta quando habilitado.
- Envia o pacote em blocos para o servidor de distribuição.
