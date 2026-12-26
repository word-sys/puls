**Lingue:** [English](README.md) | [Türkçe](README.tr.md) | [Français](README.fr.md) | [Deutsch](README.de.md) | [Español](README.es.md) | [Italiano](README.it.md) | [Русский](README.ru.md)

<p align="left">
  <img src="https://raw.githubusercontent.com/word-sys/puls/main/puls_icon.svg" width="220" height="220" alt="PULS Icon"/>
</p>

# PULS

**Uno strumento unificato di monitoraggio e amministrazione di sistema senza dipendenze per Linux**

PULS combina telemetria del kernel ad alta precisione e amministrazione Linux nativa in un singolo binario statico (~1,6 MB) con **zero crate Rust esterni** (`0` voci in `[dependencies]`). Monitora hardware, pressione Linux PSI, ZRAM e latenza disco, gestisci servizi systemd di sistema e utente (`--user`), ispeziona log journald strutturati, imposta affinità CPU e priorità I/O, modifica GRUB / `systemd-boot` / `sysctl` in tempo reale in modo transazionale, controlla Docker e Podman e registra/riproduci sessioni di telemetria da una TUI ad alto contrasto.

## Screenshot

| **Dashboard e Panoramica di sistema** | **Albero gerarchico dei processi** |
| :---: | :---: |
| <a href="https://raw.githubusercontent.com/word-sys/puls/refs/heads/main/screenshots/screenshot0.png"><img src="https://raw.githubusercontent.com/word-sys/puls/refs/heads/main/screenshots/screenshot0.png" alt="Dashboard" width="450"/></a> | <a href="https://raw.githubusercontent.com/word-sys/puls/refs/heads/main/screenshots/screenshot1.png"><img src="https://raw.githubusercontent.com/word-sys/puls/refs/heads/main/screenshots/screenshot1.png" alt="Albero dei processi" width="450"/></a> |
| **Architettura CPU e NUMA** | **Allocazione Memoria e Swap** |
| <a href="https://raw.githubusercontent.com/word-sys/puls/refs/heads/main/screenshots/screenshot2.png"><img src="https://raw.githubusercontent.com/word-sys/puls/refs/heads/main/screenshots/screenshot2.png" alt="CPU e NUMA" width="450"/></a> | <a href="https://raw.githubusercontent.com/word-sys/puls/refs/heads/main/screenshots/screenshot3.png"><img src="https://raw.githubusercontent.com/word-sys/puls/refs/heads/main/screenshots/screenshot3.png" alt="Memoria e Swap" width="450"/></a> |
| **Archiviazione, Inode e Opzioni di mount** | **Interfacce di rete e Socket attivi** |
| <a href="https://raw.githubusercontent.com/word-sys/puls/refs/heads/main/screenshots/screenshot4.png"><img src="https://raw.githubusercontent.com/word-sys/puls/refs/heads/main/screenshots/screenshot4.png" alt="Archiviazione e Inode" width="450"/></a> | <a href="https://raw.githubusercontent.com/word-sys/puls/refs/heads/main/screenshots/screenshot5.png"><img src="https://raw.githubusercontent.com/word-sys/puls/refs/heads/main/screenshots/screenshot5.png" alt="Rete e Socket" width="450"/></a> |
| **Monitoraggio Multi-GPU (NVIDIA e Intel)** | **Info di sistema, Sessioni e Diagnostica** |
| <a href="https://raw.githubusercontent.com/word-sys/puls/refs/heads/main/screenshots/screenshot6.png"><img src="https://raw.githubusercontent.com/word-sys/puls/refs/heads/main/screenshots/screenshot6.png" alt="Multi-GPU" width="450"/></a> | <a href="https://raw.githubusercontent.com/word-sys/puls/refs/heads/main/screenshots/screenshot7.png"><img src="https://raw.githubusercontent.com/word-sys/puls/refs/heads/main/screenshots/screenshot7.png" alt="Info di sistema" width="450"/></a> |
| **Servizi Systemd e Timer** | **Log di sistema e Cronologia avvii** |
| <a href="https://raw.githubusercontent.com/word-sys/puls/refs/heads/main/screenshots/screenshot8.png"><img src="https://raw.githubusercontent.com/word-sys/puls/refs/heads/main/screenshots/screenshot8.png" alt="Servizi e Timer" width="450"/></a> | <a href="https://raw.githubusercontent.com/word-sys/puls/refs/heads/main/screenshots/screenshot9.png"><img src="https://raw.githubusercontent.com/word-sys/puls/refs/heads/main/screenshots/screenshot9.png" alt="Log di sistema" width="450"/></a> |
| **Configurazione GRUB, systemd-boot e sysctl** | **Sensori hardware, Alimentazione e Ventole** |
| <a href="https://raw.githubusercontent.com/word-sys/puls/refs/heads/main/screenshots/screenshot10.png"><img src="https://raw.githubusercontent.com/word-sys/puls/refs/heads/main/screenshots/screenshot10.png" alt="Bootloader e sysctl" width="450"/></a> | <a href="https://raw.githubusercontent.com/word-sys/puls/refs/heads/main/screenshots/screenshot11.png"><img src="https://raw.githubusercontent.com/word-sys/puls/refs/heads/main/screenshots/screenshot11.png" alt="Sensori e Alimentazione" width="450"/></a> |

---

## Architettura e Principi di Progettazione

PULS v0.11.0 è basato interamente sulla libreria standard Rust e sulle interfacce dirette del kernel Linux con **zero dipendenze esterne**:

*   **Zero Dipendenze (`[dependencies]` vuoto in `Cargo.toml`)**: Sostituiti completamente `ratatui`, `crossterm`, `sysinfo`, `bollard`, `tokio`, `futures-util`, `log` ed `env_logger` (`Cargo.lock` ridotto da 230 pacchetti a 1).
*   **Motore Terminale Linux Nativo (`src/term/`)**: Modalità raw `termios`, ridimensionamento `ioctl(TIOCGWINSZ)` + `SIGWINCH`, `poll(2)`, tastiera UTF-8 + mouse SGR 1006 + eventi di focus (`\x1b[?1004h`), aggiornamento adattivo basato sul focus, buffer di celle inline senza allocazioni, renderer differenziale a doppio buffer sincronizzato preservando lo sfondo del terminale (canvas solido opzionale con il tema Light, o `transparent_background = true` in `config.ini` per disattivarlo), consumo proprio nel piè di pagina (`PULS: CPU% / RSS`) e grafici Braille 2×4.
*   **Telemetria Kernel Diretta (`src/sys/`)**: Parser `/proc` e `/sys`, decodifica binaria SMBIOS Tipo 17 DMI, sessioni `utmp`/logind, NVML dinamico (`dlopen("libnvidia-ml.so.1")`), VRAM DRM per PID e chiamate di sistema dirette (`kill`, `setpriority`, `sethostname`, `sched_setaffinity`, `ioprio_set`).
*   **Client Container Nativo**: Client HTTP/1.1 + JSON su socket Unix con percorso rapido Cgroup v2 per Docker e Podman rootless.
*   **Editor Transazionale di Avvio e `sysctl`**: Modifica GRUB, `systemd-boot`, `/etc/kernel/cmdline` e parametri `sysctl` in memoria (`/proc/sys` -> `/etc/sysctl.d/99-puls.conf`) con anteprima diff (`u`) prima del salvataggio atomico.

---

## Funzionalità

### 1. Monitoraggio Risorse e Hardware
*   **CPU, NUMA e PSI**: Barre per core, griglie adattive (128+ core), cache L1/L2/L3, governor di frequenza, topologia NUMA e Linux PSI (`/proc/pressure/cpu`).
*   **Memoria, ZRAM e PSI**: Indicatori RAM e Swap affiancati, grafico Braille live, ripartizione visiva (Attiva, Cache, Disponibile, Swap), compressione ZRAM, dettagli DIMM SMBIOS e PSI memoria.
*   **Archiviazione, Latenza e Inode**: Dashboard multipannello con schede volume, velocità I/O, `await_ms`/`busy_pct`, scheduler I/O, temperature NVMe/SMART, PSI I/O e inode (`statvfs`).
*   **Rete e Ispettore Socket**: Banda interfaccia, velocità/MTU, segnale Wi-Fi (`/proc/net/wireless`), code `TxQ/RxQ`, ritrasmissioni TCP, filtro `/` e salto diretto al PID (`Enter`).
*   **GPU NVIDIA, AMD e Intel**: Selezione multi-GPU (`Sin`/`Des`) tramite NVML dinamico / `nvidia-smi` (`pmon`) e DRM/hwmon nativo (`i915`/`xe` RC6 e RAPL `uncore`, `amdgpu` sensori per etichetta, profilo DPM, tensione e GTT, nomi `pci.ids`, stato `D3cold`) con clock (`att`/`max`), temperature (`N/A` senza sensore), Enc/Dec %, PCIe/throughput, limiti di potenza, throttling e tabella VRAM/GTT per PID.
*   **Alimentazione e Sensori**: Salute batteria, watt, voltaggio, cicli, stato AC e sensori hwmon raggruppati.

### 2. Processi, Servizi, Log e Snapshot
*   **Processi e Container**: Albero gerarchico (`t`), colonna `Unit / Cgroup`, segnali POSIX (`k`/`F9`), renice (`[`/`]`), affinità CPU (`a`), priorità I/O (`i`), ispettore PSS/FD/Thread (`Enter`), controllo Docker/Podman (`s`/`x`/`r`/`p`/`l`).
*   **Servizi Systemd e Log**: Passaggio sistema/`--user` (`u`), visualizzatore unit file (`v`), timer e `Boot Blame` (`Sinistra`/`Destra`), log strutturati JSON a 4 colonne (`EMERG..DEBUG`).
*   **Snapshot e Flight Recorder**: Esportazione JSON/Markdown headless (`--snapshot [PERCORSO]` o tasto `E`), registrazione JSONL (`--record`) e riproduzione offline (`--replay` con `<`/`>`).
*   **7 Lingue, Temi Personalizzati e `NO_COLOR`**: Impostazioni persistenti (`F2`/`Shift+S` -> `~/.config/puls/config.ini` con `[puls]`, `[keybindings]`, `[filters]`, `[pins]`), 6 temi integrati (`t`) + temi `~/.config/puls/themes/*.toml`, `--no-color` / `NO_COLOR` e modalità compatta (`--compact` / `C`, automatica sotto `80×24`, avviso sotto `40×12`).
*   **Palette Comandi, Aiuto e Usabilità**: Palette comandi fuzzy (`:` / `Ctrl+P`), guida scorciatoie live (`?` / `F1`), scorciatoie personalizzabili, ordinamento con clic sulle intestazioni, supporto mouse in tabelle e modali (selezione, doppio clic per aprire, clic esterno per chiudere), selezione multipla (`Space`) per segnali/renice in blocco, ricerca strutturata/regex (`user:`, `port:`, `file:`, `re:`/`/.../`) con filtri salvati (`Ctrl+F` / `'`), sparkline CPU/RSS/I/O nell'ispettore e elementi fissati nella dashboard (`f`).
*   **Avvisi, Anomalie e Modalità `--watch`**: Regole `[alerts]` in `config.ini` (CPU, memoria, disco %, temp, PSI, carico/core, riavvii container), banner e cronologia (`A` / `x`), `notify-send` / `log_file` / `on_alert_cmd` (bloccato in `--safe`), picchi CPU/RSS, rilevamento OOM-kill (`journalctl`/`dmesg`), stima disco pieno (ETA), sospetti leak memoria e CLI `--watch` / `--watch-count` / `--watch-json` / `--config` (uscita `0` OK, `2` avviso).
*   **Osservabilità ed Esportazione**: Endpoint Prometheus `/metrics` integrato (`--prometheus <addr>`), stream NDJSON (`--json-stream` / `--stream-count`), registratore con rotazione (`--record-interval`, `--record-max-mb`, `--record-rotations`), replay avanzato (`Space`, `[`/`]`, `n`/`N`, `m`, `X` / `--export-csv`), diff snapshot (`--diff a.json b.json`) e report di salute Markdown (`--report [PATH]`).
*   **Copertura Approfondita del Sistema**: Scheda dedicata cgroup v2 (tasto `\`: CPU %, quota, throttling, memoria, I/O, PID), sottoschede Dischi (`SMART & Health`, LVM/RAID/btrfs/ZFS e audit opzioni di mount), Rete (storico per interfaccia, DNS/rotte/latenza gateway, banda per processo), Sistema (`Kernel & dmesg` con flag taint, moduli e filtro `f`; `Security & Firewall` con SELinux/AppArmor, accessi falliti/sudo, audit porte e contatori nftables/iptables in sola lettura), Servizi `Calendar & Cron`, Container `VMs & Guests` (libvirt/LXC/nspawn) e `Kubernetes Node` (sola lettura), e Sensori `Power & Wake-ups` (stima energetica RAPL e contatori wake-up).
*   **Amministrazione Sicura**: Finestre di conferma con riepilogo d'impatto per ogni azione distruttiva, registro di audit (`~/.local/state/puls/actions.log`), annullamento in sessione per `sysctl` e `renice` (`Ctrl+Z` / `Z`), backup automatici del bootloader con rollback a un tasto (`R` in Config), modalità simulazione (`--dry-run` o F2 Impostazioni) e prompt di riavvio con `sudo` quando servono privilegi root.
*   **Distribuzione e Pacchettizzazione**: Completamenti shell (`--completions bash|zsh|fish`), pagina man generata in build (`puls.1`, senza crate), ricette in `packaging/{aur,rpm,nix,homebrew}`, rilasci statici `musl` (senza AppImage) con checksum SHA256 e firme GPG/cosign, e mappa tasti aggiornata a 14 schede (`\` Cgroups v2, `Ctrl+Z`/`Z` Annulla, `R` Rollback, `+`/`_` abilita/disabilita servizi).

---

## Scorciatoie da Tastiera

| Tasto | Azione |
| :--- | :--- |
| `q` / `Esc` | Esci da PULS (o chiudi la finestra modale) |
| `Tab` / `1`..`9`, `0`, `-`, `=`, `+` | Cambia scheda (`1`: Dashboard, `2`: Processi, `3`: CPU, `4`: Memoria, `5`: Dischi, `6`: Rete, `7`: GPU, `8`: Sistema, `9`: Servizi, `0`: Log, `-`: Config, `=`: Container, `+`: Sensori) |
| `A` / `x` | Apri cronologia avvisi / Nascondi banner |
| `:` / `Ctrl+P` | Apri palette comandi |
| `?` / `F1` | Apri guida e scorciatoie live |
| `C` | Attiva/disattiva modalità compatta |
| `Space` / `f` | Selezione multipla / Fissa processo o servizio in dashboard |
| `Ctrl+F` / `'` | Salva filtro / Scorri filtri salvati |
| `F2` / `Shift+S` / `s` | Apri / chiudi Impostazioni |
| `E` | Esporta snapshot JSON istantaneo (`puls_snapshot_<data>.json`) |
| `<` / `>` | Naviga nella timeline `--replay` (o cambia avvio nei Log) |
| `L` / `t` / `p` | Cambia lingua / tema / pausa |
| Processi `t` / `k` / `a` / `i` / `[` `]` / `Enter` | Albero / Segnali / Affinità CPU / Priorità I/O / Renice / Ispettore |
| Rete `/` / `Enter` | Filtra socket / Ispeziona PID proprietario |
| Servizi `u` / `v` / `g` / `Left` `Right` | Modalità `--user` / Unit file / Log / Sottoschede (Servizi, Timer, Boot Blame) |
| Config `Left` `Right` / `Enter` / `u` | Bootloader vs `sysctl` / Modifica / Revisiona e applica diff |

---

## Installazione

### Binario Statico (Portatile)
```bash
# Per x86_64 (AMD64)
wget https://github.com/word-sys/puls/releases/latest/download/puls-0.11.0-x86_64-linux-musl.tar.gz
tar -xzf puls-0.11.0-x86_64-linux-musl.tar.gz
sudo mv puls /usr/local/bin/puls

# Per aarch64 (ARM64)
wget https://github.com/word-sys/puls/releases/latest/download/puls-0.11.0-aarch64-linux-musl.tar.gz
tar -xzf puls-0.11.0-aarch64-linux-musl.tar.gz
sudo mv puls /usr/local/bin/puls
```

### Pacchetto Debian / Ubuntu (.deb)
```bash
# AMD64
wget https://github.com/word-sys/puls/releases/latest/download/puls_0.11.0_amd64.deb
sudo apt install ./puls_0.11.0_amd64.deb

# ARM64
wget https://github.com/word-sys/puls/releases/latest/download/puls_0.11.0_arm64.deb
sudo apt install ./puls_0.11.0_arm64.deb
```

### Compilazione dai Sorgenti
Prerequisito: toolchain Rust 1.88+ (`rust-version` in `Cargo.toml`).

```bash
cargo build --release --target x86_64-unknown-linux-musl
```

---

## Utilizzo

| Comando | Modalità |
| :--- | :--- |
| `puls` | **Modalità Standard**: Monitoraggio completo di sistema, processi, container e servizi utente. |
| `sudo puls` | **Modalità Amministratore**: Controllo completo di systemd, log, bootloader e `sysctl`. |
| `puls --safe` | **Modalità Sicura**: Sola lettura, disattiva ogni azione di modifica. |
| `puls --snapshot [PERCORSO]` | **Snapshot Headless**: Stampa diagnostica JSON su stdout (o salva `.json`/`.md` in `PERCORSO`). |
| `puls --record <FILE.jsonl>` | **Flight Recorder**: Registra i frame di telemetria live in formato JSONL. |
| `puls --replay <FILE.jsonl>` | **Riproduzione Offline**: Apre una registrazione JSONL offline con `<`/`>`. |
| `puls --telemetry` | **Modalità Telemetria**: Mostra i tempi di avvio durante l'inizializzazione. |

---

## Licenza

PULS è rilasciato sotto licenza [GNU General Public License v3.0](LICENSE).
