use std::collections::HashMap;

pub(super) fn dict() -> HashMap<&'static str, &'static str> {
    let mut map = HashMap::new();
    map.insert("tab.dashboard", "1:Dashboard");
    map.insert("tab.process", "2:Processi");
    map.insert("tab.cpu", "3:CPU");
    map.insert("tab.memory", "4:Memoria");
    map.insert("tab.disks", "5:Dischi");
    map.insert("tab.network", "6:Rete");
    map.insert("tab.gpu", "7:GPU");
    map.insert("tab.system", "8:Sistema");
    map.insert("tab.services", "9:Servizi");
    map.insert("tab.logs", "0:Registri");
    map.insert("tab.config", "-:Config");
    map.insert("tab.containers", "=:Container");
    map.insert("tab.sensors", "+:Sensori");
    map.insert("tab.cgroups", "\\:Cgroups");
    map.insert("title.cgroups", "Slice cgroup v2");
    map.insert(
        "help.cgroups",
        "q: Esci | Su/Giù/PgUp/PgDn: Scorri | Clic: Ordina",
    );
    map.insert("title.config", "Configurazione");
    map.insert(
        "title.puls",
        "PULS - Monitor di Sistema & Strumento di Amministrazione",
    );
    map.insert("title.cpu", "CPU");
    map.insert("title.memory", "Memoria");
    map.insert("title.gpu", "GPU");
    map.insert("title.network", "I/O di Rete");
    map.insert("title.disk", "I/O Disco");
    map.insert("title.processes", "Processi");
    map.insert("title.system_overview", "Panoramica di Sistema");
    map.insert("title.system_info", "Informazioni di Sistema");
    map.insert("title.process_stats", "Statistiche dei Processi");
    map.insert("title.containers", "Container");
    map.insert("title.sensors", "Sensori");
    map.insert("title.cpu_cores", "Core della CPU");
    map.insert("title.disks", "Dischi");
    map.insert("title.networks", "Interfacce di Rete");
    map.insert("title.gpus", "Schede Video (GPU)");
    map.insert("title.services", "Servizi di Sistema");
    map.insert("title.logs", "Registri di Sistema");
    map.insert("title.grub", "Impostazioni GRUB");
    map.insert("title.network_config", "Configurazione di Rete");
    map.insert("title.kernel", "Parametri del Kernel");
    map.insert("header.pid", "PID");
    map.insert("header.name", "Nome");
    map.insert("header.user", "Utente");
    map.insert("header.cpu", "CPU %");
    map.insert("header.memory", "Memoria");
    map.insert("header.disk_read", "Lettura Disco");
    map.insert("header.disk_write", "Scrittura Disco");
    map.insert("header.service", "Servizio");
    map.insert("header.status", "Stato");
    map.insert("header.enabled", "Abilitato");
    map.insert("header.uptime", "Tempo Attivo");
    map.insert("header.timestamp", "Orario");
    map.insert("header.level", "Livello");
    map.insert("header.message", "Messaggio");
    map.insert("status.running", "In esecuzione");
    map.insert("status.stopped", "Arrestato");
    map.insert("status.failed", "Fallito");
    map.insert("status.inactive", "Inattivo");
    map.insert("status.activating", "Attivazione");
    map.insert("status.deactivating", "Disattivazione");
    map.insert("status.enabled", "Abilitato");
    map.insert("status.disabled", "Disabilitato");
    map.insert("status.active", "Attivo");
    map.insert("status.paused", "[IN PAUSA]");
    map.insert("health.idle", "INATTIVO");
    map.insert("health.normal", "NORMALE");
    map.insert("health.high", "ELEVATO");
    map.insert("health.overload", "SOVRACCARICO");
    map.insert("health.critical", "CRITICO");
    map.insert("health.healthy", "SANO");
    map.insert("health.moderate", "MODERATO");
    map.insert("alert.title", "AVVISI");
    map.insert("alert.high_cpu", "CPU ELEVATA!");
    map.insert("alert.high_memory", "MEMORIA ELEVATA!");
    map.insert("alert.critical_memory", "MEMORIA CRITICA!");
    map.insert("alert.disk_critical", "DISCO CRITICO!");
    map.insert("alert.service_down", "SERVIZIO ARRESTATO!");
    map.insert("help.main", "q:Esci | Tab/1-9:Naviga | ↑↓:Seleziona | p:Pausa | t:Tema | L:Lingua | k:Termina | /:Cerca");
    map.insert(
        "help.paused",
        "[IN PAUSA] Riprendi: p | Esci: q | Schede: 1-9,0 | Naviga: ↑↓ | Dettagli: Invio",
    );
    map.insert("help.services", "↑↓: Naviga | Avvia: s | Ferma: x | Riavvia: r | Abilita: e | Disabilita: d | Modifica: v | Esci: q");
    map.insert(
        "help.logs",
        "↑↓: Naviga | Filtra: f | Cancella: c | Esporta: e | Cerca: / | Esci: q",
    );
    map.insert(
        "help.config",
        "↑↓: Naviga | Modifica: e | Salva: Ctrl+S | Ripristina: R | Esci: q",
    );
    map.insert("log.debug", "DEBUG");
    map.insert("log.info", "INFO");
    map.insert("log.warning", "AVVISO");
    map.insert("log.error", "ERRORE");
    map.insert("log.critical", "CRITICO");
    map.insert("action.start", "Avvia");
    map.insert("action.stop", "Ferma");
    map.insert("action.restart", "Riavvia");
    map.insert("action.reload", "Ricarica");
    map.insert("action.enable", "Abilita");
    map.insert("action.disable", "Disabilita");
    map.insert("action.status", "Stato");
    map.insert("action.logs", "Registri");
    map.insert("action.edit", "Modifica");
    map.insert("action.save", "Salva");
    map.insert("action.cancel", "Annulla");
    map.insert("info.hostname", "Nome Host");
    map.insert("info.kernel", "Kernel");
    map.insert("info.uptime", "Tempo Attivo");
    map.insert("info.load", "Carico Medio");
    map.insert("info.cores", "Core CPU");
    map.insert("info.threads", "Thread");
    map.insert("info.memory_total", "Memoria Totale");
    map.insert("info.memory_used", "Memoria Usata");
    map.insert("info.memory_available", "Memoria Disponibile");
    map.insert("info.swap_total", "Swap Totale");
    map.insert("info.swap_used", "Swap Usato");
    map.insert("config.grub_timeout", "Timeout GRUB");
    map.insert("config.grub_default", "Voce Predefinita GRUB");
    map.insert("config.grub_cmd", "Parametri di Avvio Kernel");
    map.insert("config.hostname", "Nome Host");
    map.insert("config.timezone", "Fuso Orario");
    map.insert("config.dns", "Server DNS");
    map.insert("config.ntp", "Servizio NTP");
    map.insert("msg.success", "Successo");
    map.insert("msg.error", "Errore");
    map.insert("msg.warning", "Avviso");
    map.insert("msg.confirm", "Conferma");
    map.insert("msg.loading", "Caricamento...");
    map.insert("msg.saved", "Configurazione salvata");
    map.insert("msg.failed", "Operazione fallita");
    map.insert("msg.unsaved", "Modifiche non salvate");
    map.insert(
        "msg.container_disabled",
        "Monitoraggio container disattivato",
    );
    map.insert("msg.no_containers", "Nessun container in esecuzione");
    map.insert("status.sleeping", "Inattivo");
    map.insert("status.zombie", "Zombie");
    map.insert("status.other", "Altro");
    map.insert("memory.healthy", "SANO");
    map.insert("memory.moderate", "MODERATO");
    map.insert("memory.high", "ELEVATO");
    map.insert("memory.critical", "CRITICO");
    map.insert("memory.comfortable", "CONFORTEVOLE");
    map.insert("memory.tight", "LIMITATO");
    map.insert("efficiency.optimal", "OTTIMALE");
    map.insert("efficiency.good", "BUONO");
    map.insert("efficiency.fair", "DISCRETO");
    map.insert("efficiency.poor", "SCARSO");
    map.insert("label.load", "Carico");
    map.insert("label.efficiency", "Effic");
    map.insert("label.available", "Disponibile");
    map.insert("label.na", "N/D");
    map.insert(
        "msg.no_cpu_info",
        "Nessuna informazione sui core CPU disponibile",
    );
    map.insert(
        "msg.network_disabled_safe",
        "Monitoraggio di rete disattivato in modalità sicura",
    );
    map.insert(
        "msg.docker_disabled_or_none",
        "Nessun container o Docker non rilevato",
    );
    map.insert("msg.docker_unavailable", "Docker non disponibile");
    map.insert(
        "msg.gpu_disabled_safe",
        "Monitoraggio GPU disattivato in modalità sicura",
    );
    map.insert("msg.no_gpus_found", "Nessuna GPU supportata trovata");
    map.insert("msg.no_services", "Nessun servizio disponibile");
    map.insert("msg.no_logs", "Nessun registro disponibile");
    map.insert("msg.no_config", "Nessuna configurazione disponibile");
    map.insert("msg.no_sensors", "Nessun dato dai sensori disponibile");
    map.insert(
        "msg.loading_process_details",
        "Caricamento dettagli processo...",
    );
    map.insert(
        "title.confirm_config_change",
        "Conferma Modifica Configurazione",
    );
    map.insert("title.process_filter", "Filtro Processi (Esc per azzerare)");
    map.insert("title.network_interfaces", "Interfacce di Rete");
    map.insert("title.ram_usage", "Utilizzo RAM");
    map.insert("title.swap_usage", "Utilizzo Swap");
    map.insert("title.details", "Dettagli");
    map.insert("title.hardware_sensors", "Sensori Hardware");
    map.insert("title.diagnostics", "Diagnostica");
    map.insert(
        "msg.diagnostics_nominal",
        "Tutti i parametri sono nominali. Nessun problema attivo.",
    );
    map.insert("msg.failed_service", "Servizio Fallito");
    map.insert("msg.critical_storage", "Archiviazione Critica");
    map.insert("msg.high_cpu_temp", "Temperatura CPU Elevata");
    map.insert("msg.high_mem_pressure", "Pressione Memoria Elevata");
    map.insert(
        "help.dashboard",
        "q: Esci | Tab/1-9: Naviga | p: Pausa | t: Tema",
    );
    map.insert("help.process", "q: Esci | ↑↓: Seleziona | t: Albero | k: Segnale | [/]: Priorità | Invio: Dettagli | /: Filtra");
    map.insert(
        "help.logs",
        "q: Esci | ↑↓: Naviga | Invio: Mostra | /: Filtra | </>: Cambia Boot",
    );
    map.insert(
        "help.config",
        "q: Esci | ↑↓: Naviga | Invio: Modifica | u: Aggiorna GRUB | Esc: Annulla",
    );
    map.insert(
        "help.containers",
        "q: Esci | ↑↓: Naviga | l: Mostra Registri",
    );
    map.insert(
        "help.sensors",
        "q: Esci | Tab/1-9: Naviga | p: Pausa | t: Tema",
    );
    map.insert("settings.title", "Impostazioni Applicazione (F2)");
    map.insert(
        "settings.auto_save",
        "Le preferenze vengono salvate in ~/.config/puls/config.ini",
    );
    map.insert(
        "settings.help",
        "↑↓/Rotellina: Scegli | ←→/Invio: Modifica | Esc/F2/S: Chiudi",
    );
    map.insert("settings.refresh_interval", "Intervallo di Aggiornamento");
    map.insert("settings.temp_units", "Unità di Temperatura");
    map.insert("settings.active_theme", "Tema Attivo");
    map.insert("settings.default_tab", "Scheda di Avvio Predefinita");
    map.insert("settings.process_hierarchy", "Gerarchia dei Processi");
    map.insert("settings.interface_language", "Lingua dell'Interfaccia");
    map.insert("settings.tree_hierarchy", "Gerarchia ad Albero");
    map.insert("settings.flat_list", "Elenco Lineare");
    map.insert("modal.kill_title", "[*] Termina Processo");
    map.insert(
        "modal.kill_confirm",
        "Terminare il processo {}?\\n\\ny: Sì  |  n/Esc: Annulla",
    );
    map.insert("modal.signal_title", "Invia Segnale");
    map.insert("modal.signal_target", "Destinazione: {} (PID {})");
    map.insert(
        "modal.signal_help",
        "Seleziona segnale (↑↓: Sposta | Invio: Invia | Esc: Annulla):",
    );
    map.insert("modal.service_title", "[*] {} Servizio");
    map.insert(
        "modal.service_confirm",
        "{} servizio '{}'?\\n\\ny: Sì  |  n/Esc: Annulla",
    );
    map.insert("modal.container_title", "[*] {} Container");
    map.insert(
        "modal.container_confirm",
        "{} container '{}' ({})?\\n\\ny: Conferma  |  n/Esc: Annulla",
    );
    map.insert(
        "modal.container_logs_title",
        "Log del Container: {} [{}] (Esc per chiudere)",
    );
    map.insert("modal.status_title", "Stato: {} (Esc per chiudere)");
    map.insert("modal.log_details_title", "Dettagli Voce di Log");
    map.insert(
        "modal.grub_warning",
        "[*] ATTENZIONE: Modifiche di Configurazione del Sistema in Sospeso",
    );
    map.insert("modal.grub_desc1", "Stai per scrivere modifiche nei file di sistema e ricostruire la configurazione del bootloader.");
    map.insert(
        "modal.grub_desc2",
        "Controlla le modifiche dei parametri proposte di seguito:",
    );
    map.insert("modal.grub_pending", "Modifiche in Sospeso:");
    map.insert("modal.grub_no_changes", "  (Nessuna modifica rilevata)");
    map.insert(
        "modal.grub_confirm_q",
        "Sei sicuro di voler scrivere queste modifiche e ricostruire GRUB?",
    );
    map.insert("modal.grub_yes", "[y] Sì, Applica e Ricostruisci");
    map.insert("modal.grub_cancel", "[n/Esc] Annulla");
    map.insert(
        "modal.grub_root_required",
        "Sono richiesti i privilegi di Root/Sudo per applicare queste modifiche.",
    );
    map.insert("modal.grub_close", "[Esc] Chiudi");
    map.insert(
        "modal.grub_title",
        "Ricostruisci e Aggiorna il Bootloader (GRUB)",
    );
    map.insert("modal.config_current", "Valore Attuale:");
    map.insert("modal.config_new", "Nuovo Valore:");
    map.insert("modal.config_confirm", "[Invio/Y] Conferma");
    map.insert("modal.config_cancel", "[Esc/N] Annulla");
    map.insert("modal.close_hint", "[Invio / Esc] Chiudi");
    map.insert("modal.read_only", "(Sola Lettura)");
    map.insert("dashboard.cpu_history", "Cronologia CPU (60s)");
    map.insert("dashboard.mem_history", "Cronologia Memoria (60s)");
    map.insert("dashboard.top_processes", "Processi Principali");
    map.insert("dashboard.storage", "Archiviazione");
    map.insert("overview.status", "Stato");
    map.insert("overview.load", "Carico");
    map.insert("overview.eff", "Eff");
    map.insert("overview.free", "LIBERO");
    map.insert("overview.up", "Avvio");
    map.insert("overview.procs", "Proc");
    map.insert("overview.reboot_required", "[RIAVVIO RICHIESTO]");
    map.insert("overview.throttled", "LIMITATO");
    map.insert("cpu.overview", "Panoramica CPU");
    map.insert("cpu.usage_history", "Cronologia Utilizzo (60s)");
    map.insert("cpu.total_usage", "Utilizzo Totale");
    map.insert("cpu.frequency", "Frequenza:");
    map.insert("cpu.bogomips", "BogoMIPS:");
    map.insert("cpu.l1_cache", "Cache L1:");
    map.insert("cpu.l2_cache", "Cache L2:");
    map.insert("cpu.l3_cache", "Cache L3:");
    map.insert("cpu.virtualization", "Virtualizzazione:");
    map.insert("cpu.package", "Package:");
    map.insert("cpu.avg_core", "Media Core:");
    map.insert("cpu.max_core", "Max Core:");
    map.insert("cpu.load_avg", "Carico Medio:");
    map.insert("cpu.uptime", "Tempo di attività:");
    map.insert("cpu.numa_locality", "NUMA e Località Memoria");
    map.insert("cpu.numa_arch", "Architettura NUMA");
    map.insert("cpu.smp_mode", "SMP / Memoria Uniforme");
    map.insert("cpu.locality", "Località");
    map.insert("cpu.hits", "Successi:");
    map.insert("cpu.cache", "Cache:");
    map.insert("cpu.free", "Libera:");
    map.insert("cpu.detailed_cores", "Utilizzo Dettagliato Core");
    map.insert("cpu.scroll_hint", "↑↓ per scorrere");
    map.insert("cpu.idle", "Inattivo");
    map.insert("cpu.normal", "Normale");
    map.insert("cpu.heavy_load", "Carico Elevato");
    map.insert("memory.metric", "Metrica");
    map.insert("memory.value", "Valore");
    map.insert("memory.total_mem", "Memoria Totale");
    map.insert("memory.used_mem", "Memoria Usata");
    map.insert("memory.cached_buffers", "Cache / Buffer");
    map.insert("memory.free_available", "Libera / Disponibile");
    map.insert("memory.type", "Tipo");
    map.insert("memory.generation", "Generazione");
    map.insert("memory.speed", "Velocità");
    map.insert("memory.temperature", "Temperatura");
    map.insert("memory.unknown", "Sconosciuto");
    map.insert("disks.title", "Utilizzo Disco e File System");
    map.insert("disks.mount", "Mount");
    map.insert("disks.device", "Dispositivo");
    map.insert("disks.fs", "FS");
    map.insert("disks.total", "Totale");
    map.insert("disks.used", "Usato");
    map.insert("disks.free", "Libero");
    map.insert("disks.use_pct", "Uso%");
    map.insert("disks.inodes", "Inode (U/T)");
    map.insert("disks.ino_pct", "Ino%");
    map.insert("disks.read_rate", "Lettura");
    map.insert("disks.write_rate", "Scrittura");
    map.insert("disks.temp", "Temp");
    map.insert("disks.health", "Salute");
    map.insert("disks.cycles", "Cicli");
    map.insert("disks.type", "Tipo");
    map.insert("disks.mount_options", "Opzioni di Mount");
    map.insert("network.iface", "Interfaccia");
    map.insert("network.status", "Stato");
    map.insert("network.down_rate", "Download/s");
    map.insert("network.up_rate", "Upload/s");
    map.insert("network.total_down", "Totale Ricevuto");
    map.insert("network.total_up", "Totale Inviato");
    map.insert("network.packets", "Pacchetti Rx/Tx");
    map.insert("network.active_sockets", "Socket e Connessioni Attive");
    map.insert("network.proto", "Proto");
    map.insert("network.local_addr", "Indirizzo Locale");
    map.insert("network.remote_addr", "Indirizzo Remoto");
    map.insert("network.state", "Stato");
    map.insert("network.pid_prog", "PID/Programma");
    map.insert("network.inode", "Inode");
    map.insert("gpu.util_history", "Cronologia Utilizzo");
    map.insert("gpu.mem_history", "Cronologia Uso Memoria");
    map.insert("gpu.utilization", "Utilizzo");
    map.insert("gpu.mem_usage", "Utilizzo Memoria:");
    map.insert("gpu.core_clock", "Clock Core:");
    map.insert("gpu.mem_engine", "Motore Memoria:");
    map.insert("gpu.mem_clock", "Clock Memoria:");
    map.insert("gpu.power_draw_lim", "Potenza (Cons/Lim):");
    map.insert("gpu.pcie_link", "Collegamento PCIe:");
    map.insert("gpu.throttling", "Throttling:");
    map.insert("gpu.fan_speed", "Velocità Ventola:");
    map.insert("gpu.driver", "Driver:");
    map.insert("gpu.brand", "Marca:");
    map.insert("gpu.vram_temp", "Temp VRAM:");
    map.insert("gpu.junction_temp", "Temp Giunzione:");
    map.insert("gpu.pstate", "P-State / Profilo:");
    map.insert("gpu.enc_dec", "Enc / Dec:");
    map.insert("gpu.voltage", "Tensione core:");
    map.insert("gpu.shared_mem", "Condivisa / GTT:");
    map.insert("gpu.processes", "Processi GPU");
    map.insert("gpu.proc_type", "Tipo");
    map.insert("gpu.suspended", "Sospesa (D3cold)");
    map.insert(
        "help.gpu",
        "q: Esci | Tab/1-9: Naviga | Sin/Des: Cambia GPU | p: Pausa | t: Tema",
    );
    map.insert("services.subtab_services", "1: Servizi Systemd ({})");
    map.insert("services.subtab_timers", "2: Timer Systemd ({})");
    map.insert(
        "services.subtab_title",
        "Servizi e Timer [←/→: Cambia sotto-scheda]",
    );
    map.insert("timers.title", "Timer Programmati Systemd");
    map.insert("timers.unit", "Unità");
    map.insert("timers.next", "Prossima Esecuzione");
    map.insert("timers.left", "Tempo Rimanente");
    map.insert("timers.last", "Ultima Esecuzione");
    map.insert("timers.passed", "Trascorso");
    map.insert("timers.activates", "Servizio Attivato");
    map.insert(
        "timers.none",
        "Nessun timer systemd attivo o systemctl non disponibile.",
    );
    map.insert("timers.loading", "Caricamento timer systemd...");
    map.insert(
        "containers.title_with_controls",
        "Container ({}) [s: Avvia | x: Ferma | r: Riavvia | p: Sospendi | Invio: Log]",
    );
    map.insert("containers.id", "ID");
    map.insert("containers.image", "Immagine");
    map.insert("containers.ports", "Porte");
    map.insert("containers.net_down", "Rete ↓/s");
    map.insert("containers.net_up", "Rete ↑/s");
    map.insert("containers.disk_r", "Disco L/s");
    map.insert("containers.disk_w", "Disco S/s");
    map.insert("sensors.sensor", "Sensore");
    map.insert("sensors.value", "Valore");
    map.insert("sensors.max_seen", "Max Rilevato");
    map.insert("sensors.limit", "Limite");
    map.insert("sensors.temperatures", "Temperature");
    map.insert("sensors.fan_speeds", "Velocità Ventole");
    map.insert("sensors.voltages", "Tensioni");
    map.insert("sensors.power_section", "Potenza");
    map.insert("sensors.current_section", "Corrente");
    map.insert("sensors.other_section", "Altro");
    map.insert("power.title", "Alimentazione e Batteria ({})");
    map.insert("power.ac_cpu", "Alimentatore AC: {}  |  Governor CPU: {}");
    map.insert("system.sessions_title", "Sessioni Utente Attive ({})");
    map.insert("system.user", "Utente");
    map.insert("system.line", "Linea / TTY");
    map.insert("system.login_time", "Ora di Accesso");
    map.insert("system.host", "Host Remoto");
    map.insert(
        "system.no_sessions",
        "Nessuna sessione utente attiva trovata",
    );
    map.insert("system.loading_sessions", "Caricamento sessioni utente...");
    map.insert(
        "system.procs_summary",
        "Riepilogo Processi: {} In esecuzione | {} Inattivi | {} Zombie | {} Altri | Totale: {}{}",
    );
    map.insert(
        "system.reboot_yes",
        " | Riavvio Richiesto: [SÌ - Riavvio di sistema in sospeso]",
    );
    map.insert("system.reboot_no", " | Riavvio Richiesto: [NO - Pulito]");
    map.insert("logs.filter_title", "Filtro Log");
    map.insert("logs.boot_title", "Selezione Avvio");
    map.insert("logs.press_to_filter", "Premi / per filtrare");
    map.insert("logs.filter_label", "Filtro: {}");
    map.insert("logs.no_boot", "Nessuna info di avvio");
    map.insert("proc_detail.overview", "1: Panoramica");
    map.insert("proc_detail.fds", "2: FD Aperti ({})");
    map.insert("proc_detail.threads", "3: Thread ({})");
    map.insert("proc_detail.environ", "4: Ambiente ({})");
    map.insert(
        "proc_detail.title",
        "Processo: {} [PID: {}] (Esc per tornare)",
    );
    map.insert(
        "proc_detail.nav_hint",
        "[Tab / 1-4 / ←/→] Cambia Vista | [↑/↓/PgUp/PgDn] Scorri",
    );
    map.insert(
        "proc_detail.showing",
        "Visualizzazione {}-{} di {} | [↑/↓/PgUp/PgDn/Home/End] Scorri",
    );
    map.insert("proc_detail.core_usage", "Utilizzo Core CPU");
    map.insert(
        "proc_detail.open_fds_title",
        "Descrittori di File Aperti (Totale: {}, Socket: {}, Pipe: {})",
    );
    map.insert("proc_detail.threads_title", "Thread del Processo ({})");
    map.insert("proc_detail.environ_title", "Variabili di Ambiente ({})");
    map.insert("proc_detail.header_fd", "FD");
    map.insert("proc_detail.header_type", "TIPO");
    map.insert(
        "proc_detail.header_target",
        "DESTINAZIONE / PERCORSO / RISORSA",
    );
    map.insert("proc_detail.header_tid", "TID");
    map.insert("proc_detail.header_comm", "NOME DEL THREAD / COMM");
    map.insert("proc_detail.header_status", "STATO");
    map.insert("proc_detail.header_var", "VARIABILE");
    map.insert("proc_detail.header_val", "VALORE");
    map.insert("proc_detail.fds_sockets", "Descrittori di File e Socket:");
    map.insert("proc_detail.total_fds", "Totale FD Aperti:");
    map.insert("proc_detail.active_sockets", "Socket Attivi:");
    map.insert("proc_detail.active_pipes", "Pipe Attive:");
    map.insert("proc_detail.fds_preview", "Anteprima FD aperti:");
    map.insert(
        "proc_detail.none_or_denied",
        "(Nessuno o autorizzazione negata)",
    );
    map.insert(
        "proc_detail.more_fds",
        "... e altri {} (Premi '2' per visualizzare tutti)",
    );
    map.insert("proc_detail.threads_preview", "Anteprima Thread ({}):");
    map.insert(
        "proc_detail.single_thread",
        "Thread singolo / attività del kernel",
    );
    map.insert(
        "proc_detail.more_threads",
        "... e altri {} (Premi '3' per visualizzare tutti)",
    );
    map.insert("proc_detail.command", "Comando:");
    map.insert("proc_detail.environ_preview", "Ambiente ({} variabili):");
    map.insert(
        "proc_detail.more_environ",
        "... e altri {} (Premi '4' per visualizzare tutti)",
    );
    map.insert("proc_detail.nice_priority", "Nice / Priorità:");
    map.insert("proc_detail.parent_pid", "PID Genitore:");
    map.insert("proc_detail.started", "Avviato:");
    map.insert("proc_detail.cpu_usage", "Utilizzo CPU:");
    map.insert("proc_detail.mem_rss", "Memoria (RSS):");
    map.insert("proc_detail.mem_vms", "Memoria (VMS):");
    map.insert("proc_detail.disk_read", "Lettura Disco:");
    map.insert("proc_detail.disk_write", "Scrittura:");
    map.insert("proc_detail.cwd", "Cartella corrente:");
    map.insert("config.header_key", "Impostazione");
    map.insert("config.header_value", "Valore");
    map.insert("config.header_desc", "Descrizione");
    map.insert("help.cpu_scroll", "↑↓/PgUp/PgDn: Scorri Core | Esci: q");
    map.insert(
        "help.timers_scroll",
        "←/→: Cambia sotto-scheda | ↑↓/PgUp/PgDn: Scorri timer | Esci: q",
    );
    map.insert("help.settings_badge", "F2: Impostazioni");
    map.insert("sig.term", "Richiesta di terminazione normale");
    map.insert(
        "sig.kill",
        "Terminazione forzata immediata (non intercettabile)",
    );
    map.insert("sig.hup", "Riprogramma / ricarica configurazione demone");
    map.insert("sig.stop", "Sospendi esecuzione (congela processo)");
    map.insert("sig.cont", "Riprendi esecuzione sospesa");
    map.insert("sig.int", "Interruzione da terminale (Ctrl+C)");
    map.insert("palette.title", "Palette comandi");
    map.insert(
        "palette.hint",
        "↑↓: Seleziona | Enter: Esegui | Esc: Chiudi",
    );
    map.insert("palette.empty", "Nessun comando corrispondente");
    map.insert("help_overlay.title", "Scorciatoie e aiuto");
    map.insert("help_overlay.hint", "↑↓/PgUp/PgDn: Scorri | ?/Esc: Chiudi");
    map.insert("settings.transparent_bg", "Sfondo trasparente");
    map.insert("settings.compact_mode", "Modalità compatta");
    map.insert("settings.dry_run", "Modalità simulazione (Dry-Run)");
    map.insert("dashboard.pinned", "Fissati");
    map.insert("proc_detail.history_cpu", "Storico CPU");
    map.insert("proc_detail.history_rss", "Storico RSS");
    map.insert("proc_detail.history_io", "Storico I/O");
    map.insert(
        "ui.too_small",
        "Terminale troppo piccolo: {}x{} (min 40x12)",
    );
    map.insert("alerts.banner_prefix", "{} avviso/i:");
    map.insert("alerts.banner_hint", "[A: Cronologia | x: Nascondi]");
    map.insert("alerts.modal_title", "Avvisi e cronologia anomalie");
    map.insert(
        "alerts.modal_hint",
        "↑↓/PgUp/PgDn: Scorri | c: Cancella | A/Esc: Chiudi",
    );
    map.insert("alerts.empty", "Nessun avviso registrato.");
    map.insert("alerts.section_active", "Avvisi attivi");
    map.insert("alerts.section_history", "Cronologia");
    map.insert("alerts.section_anomalies", "Anomalie processi");
    map.insert("alerts.section_leaks", "Sospetti leak di memoria");
    map.insert("alerts.section_disk_eta", "Previsioni disco pieno");
    map.insert("alerts.section_oom", "Eventi OOM-Kill");
    map
}
