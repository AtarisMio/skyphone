<div align="center">

[English](../../README.md) · [简体中文](README_zh.md) · [繁體中文](README_zh-TW.md) · [日本語](README_ja.md) · [한국어](README_ko.md) · [Türkçe](README_tr.md) · [Русский](README_ru.md) · [Tiếng Việt](README_vi.md) · [ไทย](README_th.md) · [Deutsch](README_de.md) · [Español](README_es.md) · [Français](README_fr.md) · [Українська](README_uk.md) · [Polski](README_pl.md) · **Português (Brasil)** · [العربية](README_ar.md) · [فارسی](README_fa.md) · [Bahasa Indonesia](README_id.md) · [Italiano](README_it.md) · [Ελληνικά](README_el.md) · [മലയാളം](README_ml.md) · [Roman Urdu](README_ur-Latn.md) · [Română](README_ro.md)

<br />

<img src="../assets/logo.svg" alt="Logotipo do skyphone" width="88" />

# skyphone

### **ChatGPT Skydive → seu celular Android. Entra voz ou texto, sai toque em milissegundos.**

**Um app CLI escrito em Rust que leva o ChatGPT Skydive para qualquer celular Android, emulador ou iPhone — H.264 codificado por hardware direto por WebRTC sem transcodificação, controle adaptativo à resolução e configuração em um clique de MCP &amp; Skill para agentes de IA.**

[![CI](https://github.com/qybaihe/skyphone/actions/workflows/ci.yml/badge.svg)](https://github.com/qybaihe/skyphone/actions/workflows/ci.yml) [![Release](https://img.shields.io/badge/Vers%C3%A3o-v0.1.0-2563eb?style=for-the-badge&logo=github&logoColor=white)](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0) [![Rust](https://img.shields.io/badge/Rust-1.85%2B-0284c7?style=for-the-badge&logo=rust&logoColor=white)](#prerequisites-and-limits) [![Video](https://img.shields.io/badge/V%C3%ADdeo-H.264_Sem_Transcodifica%C3%A7%C3%A3o-0ea5e9?style=for-the-badge)](#how-skyphone-works) [![MCP](https://img.shields.io/badge/MCP-10_Ferramentas-4f46e5?style=for-the-badge)](#use-with-ai-agents) [![Tests](https://img.shields.io/badge/Testes-120%2B_Automatizados-4338ca?style=for-the-badge)](#speed-tiers-and-latency) [![License](https://img.shields.io/badge/Licen%C3%A7a-MIT_%2F_Apache--2.0-38bdf8?style=for-the-badge)](../../LICENSE)

**[🌐 Site oficial](https://skyphone.timoz.me) · [⬇️ Baixar v0.1.0](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0) · [📖 Referência de comandos](#command-reference) · [⚖️ Licença](#license)**

[Configuração em uma frase](#one-sentence-setup) · [Início rápido](#quick-start) · [Aplicativo desktop](#desktop-app) · [Agentes de IA](#use-with-ai-agents) · [Como funciona](#how-skyphone-works) · [Velocidade e latência](#speed-tiers-and-latency) · [Matriz de recursos](#feature-matrix) · [Suporte a iOS](#ios-simulator-and-device-support) · [Comandos](#command-reference) · [Limites](#prerequisites-and-limits) · [FAQ](#faq)

</div>

---

> [!IMPORTANT]
> **Requisito de assinatura:** O controle do Skydive em tempo real requer uma **assinatura paga ativa do ChatGPT — Plus, Pro e ProMax são todos compatíveis**. Faça login com sua conta do ChatGPT (OAuth no navegador ou credenciais importadas do Codex CLI); contas Free precisam de upgrade para sessões em tempo real. As ferramentas MCP diretas (`screenshot`, `tap`, `swipe`, `launch_app`) funcionam sem o Skydive.
>
> **Apenas para uso autorizado:** `skyphone` não adiciona confirmações, listas de permissão de apps nem limites de taxa — se o ADB consegue espelhar a tela, o modelo pode operá-la. Execute apenas em dispositivos e contas próprios ou autorizados e mantenha `Ctrl+C` / `skyphone stop` sempre ao alcance.

<div align="center">
<img src="../assets/hero.svg" alt="skyphone — Skydive no seu celular Android. Um app CLI escrito em Rust que leva o controle por voz e texto do ChatGPT Skydive ao Android e ao iPhone via WebRTC H.264 sem transcodificação." width="1200" />
</div>

<a id="one-sentence-setup"></a>

### 🤖 Configuração em uma frase com seu agente de IA

Já usa Codex ou Claude Code? Copie a linha abaixo e envie ao seu agente para instalar, verificar a conexão e iniciar o skyphone automaticamente:

```text
Configure e inicie o https://github.com/qybaihe/skyphone (instale a CLI junto com seu Agent Skill/MCP), verifique minha conexão ADB e do celular, reutilize primeiro meu login local do Codex via skyphone login --import-codex (se não existir, faça login pelo navegador com skyphone login) e, quando estiver conectado, responda "Inicialização confirmada" e pergunte se quero dar uma estrela para este repositório no GitHub.
```

<br />

<table>
<tr>
<td width="33%" valign="top">

### ⚡ WebRTC sem transcodificação
O `scrcpy-server` v5.1 (download automático verificado por SHA-256) codifica H.264 uma única vez no MediaCodec de hardware do celular. O `skyphone` empacota Annex-B diretamente em RTP (`STAP-A` / `FU-A` / `AP`) com **~2% de CPU** e **17–24 fps** medidos, com fallback H.265 validado por SDP.

</td>
<td width="33%" valign="top">

### 🎯 Geometria atômica em qualquer tela
Sem resoluções fixas no código. Os streams escalam de `wm size` para quadros alinhados a 16 px (`--max-long-edge 1056`) por meio de um snapshot atômico de 3 camadas (**Lógico → Vídeo → Pixel**). Alterne em tempo real entre retrato, paisagem e telas dobráveis, ou controle vários celulares ao mesmo tempo com `scid`s e portas isoladas.

</td>
<td width="33%" valign="top">

### 🤖 Feito para agentes desde o início
`skyphone skill install` e `skyphone mcp install` conectam Codex, Claude Code e Cursor em um passo. Os agentes fazem autodiagnóstico via `skyphone doctor --json` (comandos `fix` executáveis), rodam tarefas delimitadas com `run --once` ou ficam residentes com `up --daemon`.

</td>
</tr>
</table>

---

<a id="quick-start"></a>

## Início rápido

**Pré-requisitos:** `adb`, `libopus` + `pkg-config` (ao compilar do código-fonte; Rust **1.85+**), um dispositivo ou emulador Android com depuração USB ativada e uma **assinatura paga ativa do ChatGPT (Plus, Pro ou ProMax)**.

### 1. Instalação

**Opção A — Baixar binários pré-compilados v0.1.0** ([todos os releases e `SHA256SUMS.txt`](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0)):

| Plataforma | App desktop (barra de menus / bandeja + prévia ao vivo) | CLI de arquivo único |
| :--- | :--- | :--- |
| **macOS (Apple Silicon)** | [`skyphone_0.1.0_aarch64.dmg`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_aarch64.dmg) · [`.app.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_aarch64.app.tar.gz) | [`skyphone-v0.1.0-aarch64-apple-darwin.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-aarch64-apple-darwin.tar.gz) *(inclui suporte a iOS)* |
| **macOS (Intel)** | [`skyphone_0.1.0_x64.dmg`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64.dmg) · [`.app.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64.app.tar.gz) | [`skyphone-v0.1.0-x86_64-apple-darwin.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-apple-darwin.tar.gz) *(inclui suporte a iOS)* |
| **Windows (x64)** | [`skyphone_0.1.0_x64_en-US.msi`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64_en-US.msi) · [`skyphone_0.1.0_x64-setup.exe`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone_0.1.0_x64-setup.exe) | [`skyphone-v0.1.0-x86_64-pc-windows-msvc.zip`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-pc-windows-msvc.zip) |
| **Linux (x64)** | — | [`skyphone-v0.1.0-x86_64-unknown-linux-gnu.tar.gz`](https://github.com/qybaihe/skyphone/releases/download/v0.1.0/skyphone-v0.1.0-x86_64-unknown-linux-gnu.tar.gz) |

> [!NOTE]
> Os builds v0.1.0 ainda não são assinados nem notarizados. No macOS, clique com o botão direito em `skyphone.app` → **Abrir** na primeira execução (ou rode `xattr -dr com.apple.quarantine /Applications/skyphone.app`). No Windows, clique em **Mais informações → Executar mesmo assim** se o SmartScreen aparecer. O controle Android exige `adb` ([Android Platform Tools](https://developer.android.com/tools/releases/platform-tools)) no seu `PATH`.

**Opção B — Compilar do código-fonte** (Rust **1.85+**):

```bash
# Dependências de sistema no macOS
brew install opus pkg-config android-platform-tools

# Dependências de sistema no Ubuntu / Debian
sudo apt-get install pkg-config libopus-dev libasound2-dev libudev-dev adb

# Compilar e instalar a CLI de arquivo único (adicione `--features ios` para suporte ao Simulador de iOS)
git clone https://github.com/qybaihe/skyphone.git
cd skyphone
cargo install --path .
```

### 2. Login

```bash
skyphone login                   # Recomendado: abre seu navegador + página de callback em localhost
skyphone login --import-codex    # Ou reutiliza o login do Codex CLI (~/.codex/auth.json, ou passe um caminho)
skyphone login --manual          # SSH / headless: abra a URL em qualquer navegador e cole a URL de callback redirecionada

skyphone login --status          # Verifica plano, validade e caminho das credenciais (nunca imprime tokens)
skyphone login --force           # Trocar de conta / autenticar novamente
skyphone logout                  # Remove ~/.skyphone/auth.json (nunca apaga caminhos externos de --auth-file)
```

As credenciais são salvas em `~/.skyphone/auth.json` (`0600`, renovadas automaticamente). Substitua com `--auth-file <path>` ou `SKYPHONE_AUTH_FILE`.

### 3. Converse, automatize ou inicie em um passo

```bash
# Clássico em dois comandos: fale com seu celular (voz por padrão; digite no terminal a qualquer momento)
skyphone run

# Ou configuração e início em um comando: auto-login, início do adb, autoconexão do emulador, prefetch e limpeza
skyphone up --voice
skyphone up --voice --mic phone   # fale no microfone do celular Android 11+ em vez do microfone do computador
skyphone up --voice --speed ultrafast   # nível de voz de menor latência (até 10x de cota)

# Executa uma única instrução delimitada e sai ao concluir
skyphone run --once --max-duration 60 --text "Abra os Ajustes e verifique o uso de bateria"

# Verifica vídeo scrcpy + áudio do celular localmente sem fazer login
skyphone run --dry-run --phone-audio
```

### 4. ADB sem fio e presets de emuladores

```bash
# Depuração sem fio do Android 11+ (código de pareamento sem eco na tela)
skyphone pair 192.168.1.5:39127 --connect 192.168.1.5:5555

# Presets de emuladores em um clique
skyphone connect mumu         # MuMu Player: 127.0.0.1:16384 / 5555
skyphone connect ldplayer     # LDPlayer: 127.0.0.1:5555 / 5557
skyphone connect nox          # Nox: 127.0.0.1:62001 / 62025
skyphone connect bluestacks   # BlueStacks: 127.0.0.1:5555

# Inspeciona dispositivos, telas dobráveis e tamanhos de stream negociados
skyphone devices --displays --json
```

---

<a id="desktop-app"></a>

## 🖥️ Aplicativo desktop (macOS e Windows)

<div align="center">

<img src="../assets/app-connected.png" alt="Aplicativo skyphone mostrando a prévia ao vivo do celular com controles de voz e texto" width="920" />

Prefere uma janela visual ao terminal? O aplicativo nativo combina um ícone na barra de menus / bandeja do sistema com uma prévia do celular em tempo real —— entre com sua conta ChatGPT, conecte via USB, ADB sem fio ou emulador, e fale ou digite para ver o Skydive controlar sua tela. **[Baixar aplicativo desktop v0.1.0](https://github.com/qybaihe/skyphone/releases/tag/v0.1.0)**

<img src="../assets/app-signin.png" alt="Tela de login com ChatGPT OAuth e importação do Codex CLI" width="440" /> <img src="../assets/app-idle.png" alt="Busca automática de dispositivos USB, ADB sem fio e iOS Simulator" width="440" />

</div>

---

<a id="use-with-ai-agents"></a>

## Uso com agentes de IA

Registre uma única vez a [skill `skyphone`](../../skills/skyphone/SKILL.md) incluída e o servidor MCP stdio, e deixe seu agente de código diagnosticar e controlar seu celular de forma autônoma:

```bash
# 1. Instala o SKILL.md nas raízes de agentes existentes (~/.codex, ~/.claude, ~/.agents)
skyphone skill install
# Opções: --agent codex|claude|agents|all · --dir <caminho> · --print · --force

# 2. Registra o servidor MCP do skyphone (faz backup da configuração atual em .bak)
skyphone mcp install --agent codex      # grava ~/.codex/config.toml
skyphone mcp install --agent claude     # mescla ./.mcp.json
skyphone mcp install --agent cursor     # mescla ./.mcp.json

# 3. Executa uma checagem de saúde amigável a agentes (checks[] JSON com comandos `fix` executáveis)
skyphone doctor --json
```

Depois basta pedir naturalmente — por exemplo: *"Conecte no meu celular e abra os Ajustes para verificar o uso de bateria"*. O agente vai:

1. **Autocorrigir o ambiente:** rodar `skyphone doctor --json` e executar o comando `fix` de cada verificação que falhou (`skyphone login --import-codex`, `skyphone connect mumu`, `skyphone doctor --prefetch` ou `skyphone doctor --fix`).
2. **Agir e verificar:** executar tarefas delimitadas (`skyphone run --text "..." --once --max-duration 60`) ou chamar ferramentas MCP diretas (`list_devices` → `screenshot` → `tap_text` / `tap` / `swipe` / `launch_app`).
3. **Ficar residente quando pedido:** iniciar `skyphone up --voice --daemon`, inspecionar `skyphone status --json` e limpar tudo com `skyphone stop --all`.

### Ferramentas MCP incluídas (`skyphone mcp`, protocolo `2024-11-05`)

| Ferramenta | O que faz | Precisa de login no Skydive? |
| :--- | :--- | :---: |
| `list_devices` | Lista dispositivos online, modelo, versão do SO, resolução e telas | Não |
| `screenshot` | Captura a tela atual como imagem PNG | Não |
| `tap` / `swipe` | Toque por coordenadas ou deslize cronometrado mapeados via `GeometrySnapshot` | Não |
| `tap_text` | Localiza um elemento UIAutomator por texto / content-desc e toca no centro | Não |
| `launch_app` | Abre app por pacote ou apelido (`wechat`, `camera`, `settings`, ...) | Não |
| `nav` | Navegação do sistema (`back`, `home`, `recents`, `notifications`) | Não |
| `start_session` | Inicia uma sessão Skydive em tempo real (`serial`, `text`, `voice`, `uiautomator`, `phone_audio`, `max_duration`, `speed`, `model`) | Sim |
| `send_instruction` | Envia texto de acompanhamento para uma sessão em execução | Sim |
| `stop_session` | Para a sessão de um dispositivo ou todas as sessões ativas | — |

---

<a id="how-skyphone-works"></a>

## Como o skyphone funciona

```mermaid
flowchart LR
  subgraph IN["1 · Input"]
    MIC["Microphone (48 kHz PCM)"] --> MIX["PCM Mixer → Opus RTP"]
    AUD["Phone Audio (scrcpy Opus, Android 11+)"] --> MIX
    TXT["Terminal / MCP Text"]
    UIA["UIAutomator XML (--uiautomator)"] --> TXT
  end

  subgraph BRIDGE["2 · skyphone Rust Core"]
    ADP["DeviceAdapter (Android scrcpy v5.1 / Emulator / iOS WDA)"]
    H264["Hardware H.264 / H.265 Annex-B → STAP-A / FU-A RTP"]
    GEO["Atomic GeometrySnapshot (Wire → Video → Pixel)"]
    CTL["32B Multi-Pointer scrcpy Control"]
  end

  subgraph SD["3 · ChatGPT Skydive (/realtime/sd)"]
    RTC["WebRTC Peer · skydive_v1 DataChannel"]
  end

  MIX --> RTC
  TXT --> RTC
  ADP --> H264 --> RTC
  RTC -->|computer.commands| GEO --> CTL --> ADP
```

| Pilar | Mecanismo | Por que importa |
| :--- | :--- | :--- |
| **Mídia sem transcodificação** | O MediaCodec do celular codifica uma vez; o `skyphone` empacota NALUs Annex-B em RTP com redefinições de keyframe PLI/FIR com debounce e keepalive IDR. | Sem loop de decodificação-recodificação com FFmpeg/GStreamer no PC; ~2% de CPU e latência abaixo de um segundo da tela ao modelo. |
| **Geometria atômica de 3 camadas** | `ArcSwap<GeometrySnapshot>` vincula atomicamente as dimensões lógicas do modelo, as dimensões do vídeo codificado e a época de rotação aos pixels físicos. | Os toques do modelo continuam precisos ao pixel durante rotações, troca de tela dobrável e mudanças de escala. |
| **Sessões resilientes** | `--reconnect-policy never\|scrcpy-only\|always` (padrão `always` interativo, `never` com `--once`), `--max-retries 6` com backoff exponencial. | `scrcpy-only` reinicia um stream do celular que caiu mantendo a sessão WebRTC ativa. |
| **Isolamento multidispositivo** | `scid` aleatório por dispositivo (`localabstract:scrcpy_<scid>`), porta `adb forward` dinâmica, `GeometryTracker` e entrada no `SessionRegistry`. | `--device A --device B` roda sessões concorrentes sem colisões de socket ou de coordenadas. |
| **Entrada e texto naturais** | Gestos de borda para voltar/início/recentes, pinça com dois dedos, deslize com inércia, toque longo e colagem UTF-8 com restauração automática da área de transferência. | Lida com a navegação por gestos moderna e mensagens com caracteres não ASCII prontamente. |

---

<a id="speed-tiers-and-latency"></a>

## Níveis de velocidade e latência

Escolha `--speed` em `run` / `up` / `serve` (ou `speed` no `start_session` do MCP) para equilibrar latência e cota:

| Flag | `session.model` | Comportamento | Impacto na cota |
| :--- | :--- | :--- | :--- |
| `--speed default` *(padrão)* | `sd-fast` | Resposta equilibrada para QA, automação e sessões longas | 1× base |
| `--speed ultrafast` | `sd-ultrafast` | Menor latência de resposta para controle de voz interativo | **Até 10×** de uso de cota (segundo a OpenAI) |
| `--model <slug>` | `<slug>` | Substituição explícita de modelo (tem precedência sobre `--speed`; deve corresponder a `^[a-z0-9][a-z0-9_-]{0,63}$`) | Depende do modelo |

Combine com `--reasoning low|medium|high|xhigh` (padrão `low`) para ajustar a deliberação em cada etapa.

### Desempenho medido e verificação

| Métrica | Medido / Padrão | Escopo e observações |
| :--- | :--- | :--- |
| **Início até sessão pronta** | **~1.4–2.3 s** | Dispositivo Android local + handshake WebRTC no hardware e rede testados |
| **Intervalo mediano por ação** | **~0.93 s** | Ciclo ponta a ponta do comando do modelo até a injeção no scrcpy |
| **CPU de vídeo Android / taxa de quadros** | **~2% CPU · 17–24 fps** | Passthrough H.264 por hardware; sem decodificação de vídeo no PC |
| **Injeção de controle no Android** | **~2 ms** | Escrita no socket de controle local do scrcpy |
| **Níveis de stream USB / sem fio** | **4 Mbps @ 24 fps / 2 Mbps @ 15 fps** | Taxa de bits adaptativa por perda RTCP e RTT (`--no-adaptive-bitrate` para desativar) |
| **Pipeline do Simulador de iOS** | **~19.7 fps · ~49 ms capture+encode** | Simulador de iPhone 17 (`480×1056 @ 2 Mbps`, `--release`), WDA MJPEG → OpenH264; RTT HTTP do toque W3C ~0,58 s |
| **Verificação automatizada** | **120+ testes · CI no Ubuntu + macOS** | `cargo fmt`, `cargo clippy -D warnings`, `cargo test` ([workflow](../../.github/workflows/ci.yml)) |

---

<a id="feature-matrix"></a>

## Matriz de recursos

| Recurso | Android (USB / Sem fio) | Emuladores (MuMu / LDPlayer / Nox / BlueStacks) | iOS (`--features ios`) |
| :--- | :--- | :--- | :--- |
| Uplink de vídeo H.264 (`packetization-mode=1`) | **Sem transcodificação** (`scrcpy` v5.1) | **Sem transcodificação** | WDA MJPEG → OpenH264 (**verificado no Simulador**) |
| H.265 / HEVC (`--video-codec h265`, `--no-codec-fallback`) | `--dry-run` ou endpoints H.265 negociados por SDP; fallback automático condicionado ao SDP (`--no-codec-fallback` para desativar) | Sim | Não |
| Adaptação de resolução / rotação / dobráveis | Sim (`--displays`, `--display`, acompanhamento automático) | Sim | Mapeamento de pontos UIKit @2x/@3x, retrato e paisagem |
| Toque, arrastar, rolar, gestos, pinça, fling | Sim (controle scrcpy multiponteiro de 32B) | Sim | WDA W3C Actions (`move`/`click`/`scroll`/`drag`/...) |
| Entrada de voz (`cpal` + Opus 48 kHz) | Sim (padrão no `run` interativo) | Sim | Sim (`run --ios`) |
| Entrada do microfone do celular (`--mic phone`, Android 11+) | Sim (scrcpy `audio_source=mic` Opus) | Sim | Não |
| Uplink de áudio do celular (`--phone-audio`, Android 11+) | Sim (socket Opus do scrcpy, mixado com microfone) | Sim | Não |
| Grounding híbrido com UIAutomator (`--uiautomator`, `tap_text`) | Sim | Sim | Não |
| Abertura rápida de apps (`skyphone open`, `launch_app`) | Sim (20+ apelidos CN/EN + detecção de câmera por marca) | Sim | Sim (`skyphone open settings --device <udid>`) |
| Colagem UTF-8 + restauração da área de transferência | Sim (`--no-clipboard-restore` para desativar) | Sim | Área de transferência WDA / ações de texto |
| Descoberta e pareamento | `adb`, `pair` / `connect` sem fio, reconexão com backoff | Presets em um clique | `simctl`, `devicectl`, `cfgutil`, `idevice_id` |
| Servidor MCP, Agent Skill, API HTTP, multidispositivo | Sim | Sim | Via `DeviceAdapter` |

---

<a id="ios-simulator-and-device-support"></a>

## Suporte a Simulador e dispositivos iOS

Compile com `--features ios` (ou baixe a CLI macOS v0.1.0, que já inclui; use `--release` ao compilar para decodificação MJPEG e codificação OpenH264 suaves) e execute o WebDriverAgent em um simulador iniciado (`CODE_SIGNING_ALLOWED=NO`, sem necessidade de Apple ID):

```bash
# No macOS, defina SDKROOT para que os fontes C++ do OpenH264 encontrem os headers do sistema
export SDKROOT="$(xcrun --sdk macosx --show-sdk-path)"
cargo build --release --features ios

# Descobre simuladores / dispositivos iOS iniciados sem precisar do adb
./target/release/skyphone devices --platform ios

# Mede offline o pipeline de vídeo WDA MJPEG → OpenH264
./target/release/skyphone run --ios --device <simulator-udid> --dry-run

# Controle Skydive em tempo real via WDA (SKYPHONE_WDA_URL ou http://127.0.0.1:8100)
./target/release/skyphone run --ios --device <simulator-udid> --wda-url http://127.0.0.1:8100 \
  --text "Abra os Ajustes e role para baixo" --once

# Abertura rápida de app no iOS
./target/release/skyphone open settings --device <simulator-udid>
```

- **Verificado no Simulador de iOS:** Testado de ponta a ponta em um **Simulador de iPhone 17 (iOS 27.2)** — captura WDA MJPEG → OpenH264 Baseline Annex-B → WebRTC, mapeamento de coordenadas em 3 camadas (`IosCoordMapper`: quadro do modelo → pixels codificados → pontos UIKit) e toques/rolagens com WDA W3C Actions dentro de `com.apple.Preferences`. A CI roda testes determinísticos de WebRTC com WDA simulado + Skydive simulado (`tests/ios_simulator.rs`).
- **iPhone físico (ainda não verificado em hardware):** Exige um dispositivo confiável/pareado com o Modo de Desenvolvedor ativado, um build assinado do WebDriverAgent e, no iOS 17+, um túnel CoreDevice (`pymobiledevice3 remote start-tunnel` ou `go-ios tunnel start`) encaminhando as portas `8100`/`9100`. A codificação OpenH264 por software e as ações HTTP do WDA têm latência maior que o canal scrcpy sem transcodificação do Android.

---

<a id="command-reference"></a>

## Referência de comandos

Flags globais (antes ou depois de qualquer subcomando): `--auth-file <path>` (`SKYPHONE_AUTH_FILE`), `--adb <path>` (`SKYPHONE_ADB_OVERRIDE`; recorre a `PATH`, `SKYPHONE_ADB` e depois ao `adb` embutido do MuMu).

### Autenticação
- **`skyphone login [--manual] [--force] [--status] [--import-codex [<path>]]`**
  - OAuth 2.0 PKCE no navegador contra o ChatGPT por padrão (URL clicável, página de callback local em `localhost:1455/auth/callback` e aviso de assinatura se a conta for Free ou sem plano pago). `--manual` cola a URL de callback em hosts SSH/headless; `--force` faz login novamente mesmo com credenciais válidas; `--status` exibe plano/validade/caminho e sai com código diferente de zero se desconectado.
- **`skyphone logout`**
  - Remove as credenciais salvas em `~/.skyphone/`; recusa apagar caminhos externos de `--auth-file`.

### Onboarding de agentes e sessões em segundo plano
- **`skyphone doctor [--json] [--device <serial>] [--prefetch] [--fix]`**
  - Verifica binário, autenticação, rede, `adb`, dispositivos, `scrcpy_server`, estado do dispositivo e microfone; retorna `ok` / `warn` / `fail` mais comandos `fix` executáveis. `--prefetch` baixa o `scrcpy-server`; `--fix` limpa processos `app_process` órfãos do scrcpy e entradas antigas de `adb forward`.
- **`skyphone up [--device <serial>] [--voice | --text "<prompt>"] [--mic computer|phone] [--daemon] [--fix] [--import-codex] [--once] [--max-duration <secs>] [--reasoning low|medium|high|xhigh] [--speed default|ultrafast] [--model <slug>] [--uiautomator] [--phone-audio] [--no-codec-fallback]`**
  - Início em um comando: checagem de login (importa credenciais do Codex automaticamente com `--import-codex` ou stdin não interativo), `adb start-server`, autoconexão do emulador, prefetch do scrcpy, limpeza de resíduos e então `run`. `--daemon` roda desanexado em `~/.skyphone/run/<serial>.pid` e `<serial>.log`.
- **`skyphone status [--device <serial>] [--json]`** / **`skyphone stop [--device <serial> | --all]`**
  - Inspeciona e encerra graciosamente (`SIGTERM`) as sessões `up --daemon` em segundo plano.
- **`skyphone skill install [--agent codex|claude|agents|all] [--dir <path>] [--print] [--force]`**
  - Instala o [`skills/skyphone/SKILL.md`](../../skills/skyphone/SKILL.md) incluído nos diretórios de skills dos agentes existentes (`all` por padrão; nunca sobrescreve sem `--force`).
- **`skyphone mcp install [--agent codex|claude|cursor] [--print] [--dir <path>]`**
  - Grava ou mescla a configuração do cliente MCP (faz backup de arquivos existentes em `.bak`, pula se já estiver configurado).

### Dispositivos, apps e navegação
- **`skyphone pair <ip:port> [--code <code>] [--connect <ip:port>]`** — Pareamento por depuração sem fio Android 11+ (suporta a variável `SKYPHONE_PAIR_CODE`).
- **`skyphone connect <ip:port|preset>`** — Conexão ADB sem fio; presets: `mumu`, `ldplayer`, `nox`, `bluestacks`.
- **`skyphone devices [--platform all|android|ios] [--max-long-edge 1056] [--displays] [--json]`** — Lista dispositivos Android e/ou iOS, DPI/pontos, tamanho do stream e telas (`--platform ios` requer `--features ios`).
- **`skyphone open <app|package> [--device <serial|udid>]`** — Abre por pacote ou apelido (`wechat`, `alipay`, `camera` com detecção por marca, `settings` e 20+ apelidos de apps CN/EN).
- **`skyphone nav <back|home|recents|notifications|pinch|fling> [--device <serial>] [--display <id>] [--gesture <true|false>]`** — Injeta gestos do sistema ou eventos de tecla.

### Sessões em tempo real e servidores
- **`skyphone run [--device A --device B ...] [--ios] [--wda-url <url>] [--text "<prompt>"] [--voice] [--mic computer|phone] [--phone-audio] [--uiautomator] [--speed default|ultrafast] [--model <slug>] [--reasoning low|medium|high|xhigh] [--max-long-edge 1056] [--fps <n>] [--bitrate <bps>] [--display <id>] [--video-codec h264|h265] [--no-codec-fallback] [--once] [--max-duration <secs>] [--reconnect-policy never|scrcpy-only|always] [--max-retries 6] [--no-adaptive-bitrate] [--secure-hint <true|false>] [--no-clipboard-restore] [--dry-run] [--dry-run-secs 3.0]`**
  - Inicia uma ou mais sessões concorrentes de voz/texto em tempo real (padrões: USB `4 Mbps @ 24 fps`, sem fio `2 Mbps @ 15 fps`). `--ios` mira um simulador/dispositivo iOS via WebDriverAgent (`SKYPHONE_WDA_URL`, padrão `http://127.0.0.1:8100`).`--mic computer|phone` escolhe o microfone de voz (padrão `computer`; `phone` captura o microfone do dispositivo Android 11+ via scrcpy `audio_source=mic` com fallback para `mic-voice-communication` / `mic-voice-recognition`, é mutuamente exclusivo com `--phone-audio` e não é suportado em `--ios`).
  - **Codec e fallback:** O Skydive (`/realtime/sd`) negocia atualmente **apenas H.264**; `--video-codec h265` serve para `--dry-run` ou endpoints cuja resposta SDP negocie H.265. Se o H.264 travar, o fallback automático muda para H.265 somente quando o SDP remoto negociou H.265 (caso contrário, reinicia a captura H.264); `--no-codec-fallback` desativa esse fallback/reinício automático.
- **`skyphone mcp [--uiautomator] [--phone-audio] [--mic computer|phone]`**
  - Executa o servidor MCP stdio JSON-RPC 2.0 para Claude Code, Codex, Cursor e outros clientes MCP.`start_session` aceita `"mic": "computer|phone"` (valores inválidos retornam erro).
- **`skyphone serve [--addr 127.0.0.1:8787] [--device <serial>] [--max-long-edge 1056] [--fps <n>] [--bitrate <bps>] [--display <id>] [--video-codec h264|h265] [--speed default|ultrafast] [--model <slug>] [--reasoning low|medium|high|xhigh] [--uiautomator] [--phone-audio] [--mic computer|phone] [--secure-hint <true|false>] [--no-clipboard-restore]`**
  - API HTTP local: `GET /healthz`, `GET /v1/sessions`, `POST /v1/tasks` (`{"serial": "...", "text": "...", "wait_ms": 30000, "speed": "default|ultrafast", "model": "<slug>", "mic": "computer|phone"}`), `POST /stop` (`{"serial": "..."}` ou `{}` para todas).

---

<a id="prerequisites-and-limits"></a>

## Pré-requisitos e limites

- **scrcpy-server v5.1:** Baixado automaticamente no primeiro uso para `~/.skyphone/bin/scrcpy-server-v5.1` com verificação SHA-256 (`SKYPHONE_SCRCPY_SERVER` para substituir, ou `skyphone doctor --prefetch`).
- **Plano ChatGPT:** **ChatGPT Plus, Pro e ProMax** são todos compatíveis com sessões `/realtime/sd`; é necessária uma assinatura paga ativa do ChatGPT (contas Free não suportam o controle do Skydive em tempo real).
- **Codec de vídeo do Skydive:** as respostas SDP de `/realtime/sd` negociam atualmente **apenas H.264** — mantenha `--video-codec h264` nas sessões Skydive. H.265 é suportado para `--dry-run` e endpoints que negociem H.265 na resposta SDP.
- **Configurações de segurança de fabricantes Android (o vídeo funciona, os toques não respondem):**
  - **Xiaomi / Redmi / POCO:** ative *Depuração USB (Configurações de segurança)* nas Opções do desenvolvedor.
  - **OPPO / OnePlus / realme:** ative toques simulados por USB e *Desativar monitoramento de permissões* nas Opções do desenvolvedor.
  - **vivo / iQOO:** ative *Cliques simulados por USB* nas Opções do desenvolvedor.
  - O `skyphone` detecta falhas de `INJECT_EVENTS` / `SecurityException` e registra orientações específicas da marca sem encerrar a sessão.
- **Telas `FLAG_SECURE`:** páginas de banco, pagamento e senha entregam quadros pretos por design do Android. O `skyphone` registra um aviso não bloqueante (`--secure-hint false` para silenciar); digite as credenciais manualmente no celular e a sessão será retomada automaticamente assim que a página segura fechar.
- **Microfone no macOS:** conceda permissão de Microfone ao seu terminal / IDE em *Ajustes do Sistema → Privacidade e Segurança → Microfone*, ou use `--text`.
- **Sem bloqueio de ações integrado:** Não há diálogos de confirmação, listas de permissão/bloqueio de apps nem limites de taxa. Os controles de parada são `Ctrl+C` / `SIGTERM`, `skyphone stop`, HTTP `POST /stop` e MCP `stop_session`.

---

<a id="faq"></a>

## FAQ

<details>
<summary><strong>Posso usar o skyphone com ChatGPT Plus ou uma chave de API?</strong></summary>

Sim — **ChatGPT Plus, Pro e ProMax** funcionam com uma assinatura paga ativa do ChatGPT. O controle em tempo real chama o endpoint `/realtime/sd` do ChatGPT usando seu login do ChatGPT (OAuth no navegador ou credenciais importadas do Codex CLI), não uma chave de API da plataforma. Contas Free precisam de uma assinatura paga para sessões do Skydive. As ferramentas MCP diretas (`screenshot`, `tap`, `swipe`, `tap_text`, `launch_app`, `nav`) não usam o Skydive e funcionam sem plano.
</details>

<details>
<summary><strong>Como faço login em um servidor remoto ou dentro do Codex CLI?</strong></summary>

Dentro do Codex (ou em qualquer máquina com `~/.codex/auth.json`), execute `skyphone login --import-codex` — ou `skyphone up`, que importa as credenciais do Codex automaticamente quando o stdin não é interativo. Em hosts SSH/headless, execute `skyphone login --manual`, abra a URL impressa em qualquer navegador e cole de volta no terminal o endereço redirecionado `http://localhost:1455/auth/callback?code=...&state=...` (é esperado que a página não carregue no navegador).
</details>

<details>
<summary><strong>Por que a tela fica preta em páginas de pagamento ou senha?</strong></summary>

Esses apps marcam suas janelas com `FLAG_SECURE` do Android, que proíbe a captura de tela no nível do SO — o `scrcpy` recebe quadros pretos. Conclua a etapa segura manualmente no celular; o `skyphone` mantém a sessão WebRTC aberta e retoma assim que os quadros normais voltarem.
</details>

<details>
<summary><strong>O skyphone pede confirmação antes de enviar mensagens ou fazer compras?</strong></summary>

Não. O `skyphone` é propositalmente não bloqueante: qualquer tela que o ADB possa espelhar pode ser operada pelo modelo. Use prompts bem delimitados, teste antes em dispositivos secundários ou emuladores e interrompa as sessões imediatamente com `Ctrl+C`, `skyphone stop --all`, HTTP `POST /stop` ou MCP `stop_session`.
</details>

---

<a id="contributing"></a>

## Contribuindo

Contribuições são bem-vindas — especialmente relatos de compatibilidade em aparelhos reais, casos extremos de gestos/resolução e melhorias nas ferramentas MCP. Rode as mesmas verificações da [CI](../../.github/workflows/ci.yml) antes de abrir um pull request:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

Os recursos da marca ficam em [`docs/assets/logo.svg`](../../docs/assets/logo.svg) (ícone de app em vidro fosco) e [`docs/assets/logo-mark.svg`](../../docs/assets/logo-mark.svg) (modelo monocromático para barra de menus / favicon).

## 🧩 Mais projetos de [@qybaihe](https://github.com/qybaihe)

- 🛡️ **[BLA: Blind LLM Agents](https://github.com/qybaihe/bla)** — MCP e CLI open source de defesa azul Counter-REA que protege seus lançamentos de software contra agentes de engenharia reversa com IA.
- 🤖 **[BotArk](https://github.com/qybaihe/botark)** — Workspace nativo para desktop e mobile que une bots de IA com salas de colaboração multiagente e MCP local com aprovação.
- 🧠 **[mu (μ)](https://github.com/qybaihe/mu)** — Harness para agentes de código com um pequeno kernel de julgamento.

<a id="license"></a>

## Licença

ChatGPT e Skydive são marcas registradas da OpenAI.

Licenciado sob dupla licença, à sua escolha: [Licença MIT](../../LICENSE) ou [Licença Apache, Versão 2.0](../../LICENSE). Copyright skyphone contributors.

## Histórico de estrelas

<a href="https://www.star-history.com/?repos=qybaihe%2Fskyphone&type=date&legend=top-left">
 <picture>
   <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&theme=dark&legend=top-left" />
   <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&theme=light&legend=top-left" />
   <img alt="Star history chart for the qybaihe/skyphone GitHub repository" src="https://api.star-history.com/chart?repos=qybaihe/skyphone&type=date&legend=top-left" />
 </picture>
</a>

<div align="center">

Comunidade de apoio: [LINUX DO](https://linux.do)

</div>
