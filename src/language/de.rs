use std::collections::HashMap;

pub(super) fn dict() -> HashMap<&'static str, &'static str> {
    let mut map = HashMap::new();
    map.insert("tab.dashboard", "1:Dashboard");
    map.insert("tab.process", "2:Prozesse");
    map.insert("tab.cpu", "3:CPU");
    map.insert("tab.memory", "4:Speicher");
    map.insert("tab.disks", "5:Datenträger");
    map.insert("tab.network", "6:Netzwerk");
    map.insert("tab.gpu", "7:GPU");
    map.insert("tab.system", "8:System");
    map.insert("tab.services", "9:Dienste");
    map.insert("tab.logs", "0:Protokolle");
    map.insert("tab.config", "-:Konfig");
    map.insert("tab.containers", "=:Container");
    map.insert("tab.sensors", "+:Sensoren");
    map.insert("tab.cgroups", "\\:Cgroups");
    map.insert("title.cgroups", "cgroup v2 Slices");
    map.insert(
        "help.cgroups",
        "q: Beenden | Hoch/Runter/PgUp/PgDn: Scrollen | Klick: Sortieren",
    );
    map.insert("title.config", "Konfiguration");
    map.insert(
        "title.puls",
        "PULS - Systemmonitor & Administrationswerkzeug",
    );
    map.insert("title.cpu", "CPU");
    map.insert("title.memory", "Speicher");
    map.insert("title.gpu", "GPU");
    map.insert("title.network", "Netzwerk E/A");
    map.insert("title.disk", "Festplatten E/A");
    map.insert("title.processes", "Prozesse");
    map.insert("title.system_overview", "Systemübersicht");
    map.insert("title.system_info", "Systeminformationen");
    map.insert("title.process_stats", "Prozessstatistiken");
    map.insert("title.containers", "Container");
    map.insert("title.sensors", "Sensoren");
    map.insert("title.cpu_cores", "CPU-Kerne");
    map.insert("title.disks", "Datenträger");
    map.insert("title.networks", "Netzwerkschnittstellen");
    map.insert("title.gpus", "Grafikkarten (GPU)");
    map.insert("title.services", "Systemdienste");
    map.insert("title.logs", "Systemprotokolle");
    map.insert("title.grub", "GRUB-Einstellungen");
    map.insert("title.network_config", "Netzwerkkonfiguration");
    map.insert("title.kernel", "Kernel-Parameter");
    map.insert("header.pid", "PID");
    map.insert("header.name", "Name");
    map.insert("header.user", "Benutzer");
    map.insert("header.cpu", "CPU %");
    map.insert("header.memory", "Speicher");
    map.insert("header.disk_read", "Lesen");
    map.insert("header.disk_write", "Schreiben");
    map.insert("header.service", "Dienst");
    map.insert("header.status", "Status");
    map.insert("header.enabled", "Aktiviert");
    map.insert("header.uptime", "Betriebszeit");
    map.insert("header.timestamp", "Zeitstempel");
    map.insert("header.level", "Stufe");
    map.insert("header.message", "Nachricht");
    map.insert("status.running", "Aktiv");
    map.insert("status.stopped", "Gestoppt");
    map.insert("status.failed", "Fehlgeschlagen");
    map.insert("status.inactive", "Inaktiv");
    map.insert("status.activating", "Aktivierung");
    map.insert("status.deactivating", "Deaktivierung");
    map.insert("status.enabled", "Aktiviert");
    map.insert("status.disabled", "Deaktiviert");
    map.insert("status.active", "Aktiv");
    map.insert("status.paused", "[PAUSIERT]");
    map.insert("health.idle", "LEERLAUF");
    map.insert("health.normal", "NORMAL");
    map.insert("health.high", "HOCH");
    map.insert("health.overload", "ÜBERLAST");
    map.insert("health.critical", "KRITISCH");
    map.insert("health.healthy", "GESUND");
    map.insert("health.moderate", "MODERAT");
    map.insert("alert.title", "WARNUNGEN");
    map.insert("alert.high_cpu", "HOHE CPU-LAST!");
    map.insert("alert.high_memory", "HOHER SPEICHERVERBRAUCH!");
    map.insert("alert.critical_memory", "KRITISCHER SPEICHERSTAND!");
    map.insert("alert.disk_critical", "KRITISCHER SPEICHERPLATZ!");
    map.insert("alert.service_down", "DIENST AUSGEFALLEN!");
    map.insert("help.main", "q:Beenden | Tab/1-9:Navigieren | ↑↓:Auswählen | p:Pause | t:Design | L:Sprache | k:Beenden | /:Suchen");
    map.insert(
        "help.paused",
        "[PAUSIERT] Fortsetzen: p | Beenden: q | Tabs: 1-9,0 | Navigieren: ↑↓ | Details: Eingabe",
    );
    map.insert("help.services", "↑↓: Navigieren | Start: s | Stopp: x | Neustart: r | Aktivieren: e | Deaktivieren: d | Bearbeiten: v | Beenden: q");
    map.insert(
        "help.logs",
        "↑↓: Navigieren | Filtern: f | Leeren: c | Exportieren: e | Suchen: / | Beenden: q",
    );
    map.insert(
        "help.config",
        "↑↓: Navigieren | Bearbeiten: e | Speichern: Strg+S | Zurücksetzen: R | Beenden: q",
    );
    map.insert("log.debug", "DEBUG");
    map.insert("log.info", "INFO");
    map.insert("log.warning", "WARNUNG");
    map.insert("log.error", "FEHLER");
    map.insert("log.critical", "KRITISCH");
    map.insert("action.start", "Starten");
    map.insert("action.stop", "Stoppen");
    map.insert("action.restart", "Neustarten");
    map.insert("action.reload", "Neu laden");
    map.insert("action.enable", "Aktivieren");
    map.insert("action.disable", "Deaktivieren");
    map.insert("action.status", "Status");
    map.insert("action.logs", "Protokolle");
    map.insert("action.edit", "Bearbeiten");
    map.insert("action.save", "Speichern");
    map.insert("action.cancel", "Abbrechen");
    map.insert("info.hostname", "Hostname");
    map.insert("info.kernel", "Kernel");
    map.insert("info.uptime", "Betriebszeit");
    map.insert("info.load", "Durchschnittslast");
    map.insert("info.cores", "CPU-Kerne");
    map.insert("info.threads", "Threads");
    map.insert("info.memory_total", "Gesamtspeicher");
    map.insert("info.memory_used", "Belegter Speicher");
    map.insert("info.memory_available", "Verfügbarer Speicher");
    map.insert("info.swap_total", "Gesamter Swap");
    map.insert("info.swap_used", "Belegter Swap");
    map.insert("config.grub_timeout", "GRUB-Timeout");
    map.insert("config.grub_default", "GRUB-Standardeintrag");
    map.insert("config.grub_cmd", "Kernel-Befehlszeile");
    map.insert("config.hostname", "Hostname");
    map.insert("config.timezone", "Zeitzone");
    map.insert("config.dns", "DNS-Server");
    map.insert("config.ntp", "NTP-Dienst");
    map.insert("msg.success", "Erfolgreich");
    map.insert("msg.error", "Fehler");
    map.insert("msg.warning", "Warnung");
    map.insert("msg.confirm", "Bestätigen");
    map.insert("msg.loading", "Wird geladen...");
    map.insert("msg.saved", "Konfiguration gespeichert");
    map.insert("msg.failed", "Vorgang fehlgeschlagen");
    map.insert("msg.unsaved", "Ungespeicherte Änderungen");
    map.insert(
        "msg.container_disabled",
        "Container-Überwachung ist deaktiviert",
    );
    map.insert("msg.no_containers", "Keine laufenden Container");
    map.insert("status.sleeping", "Schlafend");
    map.insert("status.zombie", "Zombie");
    map.insert("status.other", "Sonstige");
    map.insert("memory.healthy", "GESUND");
    map.insert("memory.moderate", "MODERAT");
    map.insert("memory.high", "HOCH");
    map.insert("memory.critical", "KRITISCH");
    map.insert("memory.comfortable", "KOMFORTABEL");
    map.insert("memory.tight", "KNAPP");
    map.insert("efficiency.optimal", "OPTIMAL");
    map.insert("efficiency.good", "GUT");
    map.insert("efficiency.fair", "ANGEMESSEN");
    map.insert("efficiency.poor", "SCHLECHT");
    map.insert("label.load", "Last");
    map.insert("label.efficiency", "Eff");
    map.insert("label.available", "Verfügbar");
    map.insert("label.na", "K/A");
    map.insert("msg.no_cpu_info", "Keine CPU-Kern-Informationen verfügbar");
    map.insert(
        "msg.network_disabled_safe",
        "Netzwerküberwachung im abgesicherten Modus deaktiviert",
    );
    map.insert(
        "msg.docker_disabled_or_none",
        "Keine aktiven Container oder Docker nicht gefunden",
    );
    map.insert("msg.docker_unavailable", "Docker nicht verfügbar");
    map.insert(
        "msg.gpu_disabled_safe",
        "GPU-Überwachung im abgesicherten Modus deaktiviert",
    );
    map.insert("msg.no_gpus_found", "Keine unterstützten GPUs gefunden");
    map.insert("msg.no_services", "Keine Dienste verfügbar");
    map.insert("msg.no_logs", "Keine Protokolle verfügbar");
    map.insert("msg.no_config", "Keine Konfigurationselemente verfügbar");
    map.insert("msg.no_sensors", "Keine Sensordaten verfügbar");
    map.insert("msg.loading_process_details", "Lade Prozessdetails...");
    map.insert(
        "title.confirm_config_change",
        "Konfigurationsänderung bestätigen",
    );
    map.insert("title.process_filter", "Prozessfilter (Esc zum Löschen)");
    map.insert("title.network_interfaces", "Netzwerkschnittstellen");
    map.insert("title.ram_usage", "RAM-Auslastung");
    map.insert("title.swap_usage", "Swap-Auslastung");
    map.insert("title.details", "Details");
    map.insert("title.hardware_sensors", "Hardware-Sensoren");
    map.insert("title.diagnostics", "Diagnose");
    map.insert(
        "msg.diagnostics_nominal",
        "Alle Parameter nominal. Keine aktiven Probleme festgestellt.",
    );
    map.insert("msg.failed_service", "Fehlgeschlagener Dienst");
    map.insert("msg.critical_storage", "Kritischer Speicherplatz");
    map.insert("msg.high_cpu_temp", "Hohe CPU-Temperatur");
    map.insert("msg.high_mem_pressure", "Hoher Speicherdruck");
    map.insert(
        "help.dashboard",
        "q: Beenden | Tab/1-9: Navigieren | p: Pause | t: Design",
    );
    map.insert("help.process", "q: Beenden | ↑↓: Auswählen | t: Baum | k: Signal | [/]: Priorität | Eingabe: Details | /: Filtern");
    map.insert(
        "help.logs",
        "q: Beenden | ↑↓: Navigieren | Eingabe: Anzeigen | /: Filtern | </>: Boot wechseln",
    );
    map.insert("help.config", "q: Beenden | ↑↓: Navigieren | Eingabe: Bearbeiten | u: GRUB aktualisieren | Esc: Abbrechen");
    map.insert(
        "help.containers",
        "q: Beenden | ↑↓: Navigieren | l: Protokolle",
    );
    map.insert(
        "help.sensors",
        "q: Beenden | Tab/1-9: Navigieren | p: Pause | t: Design",
    );
    map.insert("settings.title", "Programmeinstellungen (F2)");
    map.insert(
        "settings.auto_save",
        "Einstellungen werden automatisch in ~/.config/puls/config.ini gespeichert",
    );
    map.insert(
        "settings.help",
        "↑↓/Rad: Wählen | ←→/Eingabe: Ändern | Esc/F2/S: Schließen",
    );
    map.insert("settings.refresh_interval", "Aktualisierungsintervall");
    map.insert("settings.temp_units", "Temperatureinheit");
    map.insert("settings.active_theme", "Aktives Farbschema");
    map.insert("settings.default_tab", "Standard-Start-Tab");
    map.insert("settings.process_hierarchy", "Prozesshierarchie");
    map.insert("settings.interface_language", "Oberflächensprache");
    map.insert("settings.tree_hierarchy", "Baumhierarchie");
    map.insert("settings.flat_list", "Flache Liste");
    map.insert("modal.kill_title", "[*] Prozess Beenden");
    map.insert(
        "modal.kill_confirm",
        "Prozess {} beenden?\\n\\ny: Ja  |  n/Esc: Abbrechen",
    );
    map.insert("modal.signal_title", "Signal Senden");
    map.insert("modal.signal_target", "Ziel: {} (PID {})");
    map.insert(
        "modal.signal_help",
        "Signal wählen (↑↓: Bewegen | Eingabe: Senden | Esc: Abbrechen):",
    );
    map.insert("modal.service_title", "[*] Dienst {}");
    map.insert(
        "modal.service_confirm",
        "Dienst '{}' {}?\\n\\ny: Ja  |  n/Esc: Abbrechen",
    );
    map.insert("modal.container_title", "[*] Container {}");
    map.insert(
        "modal.container_confirm",
        "Container '{}' ({}) {}?\\n\\ny: Bestätigen  |  n/Esc: Abbrechen",
    );
    map.insert(
        "modal.container_logs_title",
        "Container-Protokolle: {} [{}] (Esc zum Schließen)",
    );
    map.insert("modal.status_title", "Status: {} (Esc zum Schließen)");
    map.insert("modal.log_details_title", "Protokolleintrag-Details");
    map.insert(
        "modal.grub_warning",
        "[*] WARNUNG: Ausstehende Systemkonfigurationsänderungen",
    );
    map.insert("modal.grub_desc1", "Sie sind dabei, Änderungen in Systemdateien zu schreiben und die Bootloader-Konfiguration neu zu erstellen.");
    map.insert(
        "modal.grub_desc2",
        "Bitte überprüfen Sie die unten vorgeschlagenen Parameteränderungen:",
    );
    map.insert("modal.grub_pending", "Ausstehende Änderungen:");
    map.insert("modal.grub_no_changes", "  (Keine Änderungen erkannt)");
    map.insert(
        "modal.grub_confirm_q",
        "Möchten Sie diese Änderungen wirklich schreiben und GRUB neu erstellen?",
    );
    map.insert("modal.grub_yes", "[y] Ja, Anwenden & Neu erstellen");
    map.insert("modal.grub_cancel", "[n/Esc] Abbrechen");
    map.insert(
        "modal.grub_root_required",
        "Root/Sudo-Rechte sind erforderlich, um diese Änderungen anzuwenden.",
    );
    map.insert("modal.grub_close", "[Esc] Schließen");
    map.insert(
        "modal.grub_title",
        "Bootloader neu erstellen und aktualisieren (GRUB)",
    );
    map.insert("modal.config_current", "Aktueller Wert:");
    map.insert("modal.config_new", "Neuer Wert:");
    map.insert("modal.config_confirm", "[Eingabe/Y] Bestätigen");
    map.insert("modal.config_cancel", "[Esc/N] Abbrechen");
    map.insert("modal.close_hint", "[Eingabe / Esc] Schließen");
    map.insert("modal.read_only", "(Schreibgeschützt)");
    map.insert("dashboard.cpu_history", "CPU-Verlauf (60s)");
    map.insert("dashboard.mem_history", "Speicher-Verlauf (60s)");
    map.insert("dashboard.top_processes", "Top-Prozesse");
    map.insert("dashboard.storage", "Speicherplatz");
    map.insert("overview.status", "Status");
    map.insert("overview.load", "Last");
    map.insert("overview.eff", "Eff");
    map.insert("overview.free", "FREI");
    map.insert("overview.up", "Aktiv");
    map.insert("overview.procs", "Proz");
    map.insert("overview.reboot_required", "[NEUSTART ERFORDERLICH]");
    map.insert("overview.throttled", "GEDROSSELT");
    map.insert("cpu.overview", "CPU-Übersicht");
    map.insert("cpu.usage_history", "Auslastungsverlauf (60s)");
    map.insert("cpu.total_usage", "Gesamtauslastung");
    map.insert("cpu.frequency", "Frequenz:");
    map.insert("cpu.bogomips", "BogoMIPS:");
    map.insert("cpu.l1_cache", "L1-Cache:");
    map.insert("cpu.l2_cache", "L2-Cache:");
    map.insert("cpu.l3_cache", "L3-Cache:");
    map.insert("cpu.virtualization", "Virtualisierung:");
    map.insert("cpu.package", "Gehäuse:");
    map.insert("cpu.avg_core", "Durchschn. Kern:");
    map.insert("cpu.max_core", "Max. Kern:");
    map.insert("cpu.load_avg", "Lastdurchschnitt:");
    map.insert("cpu.uptime", "Betriebszeit:");
    map.insert("cpu.numa_locality", "NUMA & Speicherlokalität");
    map.insert("cpu.numa_arch", "NUMA-Architektur");
    map.insert("cpu.smp_mode", "SMP / Einheitlicher Speicher");
    map.insert("cpu.locality", "Lokalität");
    map.insert("cpu.hits", "Treffer:");
    map.insert("cpu.cache", "Cache:");
    map.insert("cpu.free", "Frei:");
    map.insert("cpu.detailed_cores", "Detaillierte Kernauslastung");
    map.insert("cpu.scroll_hint", "↑↓ zum Scrollen");
    map.insert("cpu.idle", "Leerlauf");
    map.insert("cpu.normal", "Normal");
    map.insert("cpu.heavy_load", "Hohe Last");
    map.insert("memory.metric", "Metrik");
    map.insert("memory.value", "Wert");
    map.insert("memory.total_mem", "Gesamtspeicher");
    map.insert("memory.used_mem", "Belegter Speicher");
    map.insert("memory.cached_buffers", "Cache / Puffer");
    map.insert("memory.free_available", "Frei / Verfügbar");
    map.insert("memory.type", "Typ");
    map.insert("memory.generation", "Generation");
    map.insert("memory.speed", "Geschwindigkeit");
    map.insert("memory.temperature", "Temperatur");
    map.insert("memory.unknown", "Unbekannt");
    map.insert("disks.title", "Festplattenbelegung & Dateisysteme");
    map.insert("disks.mount", "Einhängepunkt");
    map.insert("disks.device", "Gerät");
    map.insert("disks.fs", "FS");
    map.insert("disks.total", "Gesamt");
    map.insert("disks.used", "Belegt");
    map.insert("disks.free", "Frei");
    map.insert("disks.use_pct", "Ausl%");
    map.insert("disks.inodes", "Inodes (B/G)");
    map.insert("disks.ino_pct", "Ino%");
    map.insert("disks.read_rate", "Lesen");
    map.insert("disks.write_rate", "Schreiben");
    map.insert("disks.temp", "Temp");
    map.insert("disks.health", "Zustand");
    map.insert("disks.cycles", "Zyklen");
    map.insert("disks.type", "Typ");
    map.insert("disks.mount_options", "Einhängeoptionen");
    map.insert("network.iface", "Schnittstelle");
    map.insert("network.status", "Status");
    map.insert("network.down_rate", "Download/s");
    map.insert("network.up_rate", "Upload/s");
    map.insert("network.total_down", "Gesamt Down");
    map.insert("network.total_up", "Gesamt Up");
    map.insert("network.packets", "Pakete Rx/Tx");
    map.insert("network.active_sockets", "Aktive Sockets & Verbindungen");
    map.insert("network.proto", "Proto");
    map.insert("network.local_addr", "Lokale Adresse");
    map.insert("network.remote_addr", "Remote-Adresse");
    map.insert("network.state", "Zustand");
    map.insert("network.pid_prog", "PID/Programm");
    map.insert("network.inode", "Inode");
    map.insert("gpu.util_history", "Auslastungsverlauf");
    map.insert("gpu.mem_history", "Speicherauslastungsverlauf");
    map.insert("gpu.utilization", "Auslastung");
    map.insert("gpu.mem_usage", "Speicherbelegung:");
    map.insert("gpu.core_clock", "Kerntakt:");
    map.insert("gpu.mem_engine", "Speicher-Engine:");
    map.insert("gpu.mem_clock", "Speichertakt:");
    map.insert("gpu.power_draw_lim", "Leistung (Verbr/Limit):");
    map.insert("gpu.pcie_link", "PCIe-Link:");
    map.insert("gpu.throttling", "Drosselung:");
    map.insert("gpu.fan_speed", "Lüfterdrehzahl:");
    map.insert("gpu.driver", "Treiber:");
    map.insert("gpu.brand", "Marke:");
    map.insert("gpu.vram_temp", "VRAM-Temp:");
    map.insert("gpu.junction_temp", "Junction-Temp:");
    map.insert("gpu.pstate", "P-State / Profil:");
    map.insert("gpu.enc_dec", "Enc / Dec:");
    map.insert("gpu.voltage", "Kernspannung:");
    map.insert("gpu.shared_mem", "Geteilt / GTT:");
    map.insert("gpu.processes", "GPU-Prozesse");
    map.insert("gpu.proc_type", "Typ");
    map.insert("gpu.suspended", "Ruhezustand (D3cold)");
    map.insert(
        "help.gpu",
        "q: Beenden | Tab/1-9: Navigieren | Links/Rechts: GPU wechseln | p: Pause | t: Thema",
    );
    map.insert("services.subtab_services", "1: Systemd-Dienste ({})");
    map.insert("services.subtab_timers", "2: Systemd-Timer ({})");
    map.insert(
        "services.subtab_title",
        "Dienste & Timer [←/→: Unter-Tabs wechseln]",
    );
    map.insert("timers.title", "Geplante Systemd-Timer");
    map.insert("timers.unit", "Einheit");
    map.insert("timers.next", "Nächste Ausführung");
    map.insert("timers.left", "Verbleibend");
    map.insert("timers.last", "Letzte Ausführung");
    map.insert("timers.passed", "Vor");
    map.insert("timers.activates", "Aktiviert Dienst");
    map.insert(
        "timers.none",
        "Keine systemd-Timer aktiv oder systemctl nicht verfügbar.",
    );
    map.insert("timers.loading", "Lade systemd-Timer...");
    map.insert(
        "containers.title_with_controls",
        "Container ({}) [s: Starten | x: Stoppen | r: Neustarten | p: Pause | Eingabe: Protokolle]",
    );
    map.insert("containers.id", "ID");
    map.insert("containers.image", "Image");
    map.insert("containers.ports", "Ports");
    map.insert("containers.net_down", "Netz ↓/s");
    map.insert("containers.net_up", "Netz ↑/s");
    map.insert("containers.disk_r", "Disk L/s");
    map.insert("containers.disk_w", "Disk S/s");
    map.insert("sensors.sensor", "Sensor");
    map.insert("sensors.value", "Wert");
    map.insert("sensors.max_seen", "Max. Erreicht");
    map.insert("sensors.limit", "Grenze");
    map.insert("sensors.temperatures", "Temperaturen");
    map.insert("sensors.fan_speeds", "Lüfterdrehzahlen");
    map.insert("sensors.voltages", "Spannungen");
    map.insert("sensors.power_section", "Leistung");
    map.insert("sensors.current_section", "Stromstärke");
    map.insert("sensors.other_section", "Sonstiges");
    map.insert("power.title", "Stromversorgung & Akku ({})");
    map.insert("power.ac_cpu", "Netzteil: {}  |  CPU-Governor: {}");
    map.insert("system.sessions_title", "Aktive Benutzersitzungen ({})");
    map.insert("system.user", "Benutzer");
    map.insert("system.line", "Leitung / TTY");
    map.insert("system.login_time", "Anmeldezeit");
    map.insert("system.host", "Remote-Host");
    map.insert(
        "system.no_sessions",
        "Keine aktiven Benutzersitzungen gefunden",
    );
    map.insert("system.loading_sessions", "Lade Benutzersitzungen...");
    map.insert(
        "system.procs_summary",
        "Prozessübersicht: {} Laufend | {} Schlafend | {} Zombie | {} Sonstige | Gesamt: {}{}",
    );
    map.insert(
        "system.reboot_yes",
        " | Neustart erforderlich: [JA - Systemneustart ausstehend]",
    );
    map.insert(
        "system.reboot_no",
        " | Neustart erforderlich: [NEIN - Sauber]",
    );
    map.insert("logs.filter_title", "Protokollfilter");
    map.insert("logs.boot_title", "Boot-Auswahl");
    map.insert("logs.press_to_filter", "Drücken Sie / zum Filtern");
    map.insert("logs.filter_label", "Filter: {}");
    map.insert("logs.no_boot", "Keine Boot-Info");
    map.insert("proc_detail.overview", "1: Übersicht");
    map.insert("proc_detail.fds", "2: Offene FDs ({})");
    map.insert("proc_detail.threads", "3: Threads ({})");
    map.insert("proc_detail.environ", "4: Umgebung ({})");
    map.insert(
        "proc_detail.title",
        "Prozess: {} [PID: {}] (Esc zum Zurückkehren)",
    );
    map.insert(
        "proc_detail.nav_hint",
        "[Tab / 1-4 / ←/→] Ansicht wechseln | [↑/↓/PgUp/PgDn] Scrollen",
    );
    map.insert(
        "proc_detail.showing",
        "Zeige {}-{} von {} | [↑/↓/PgUp/PgDn/Home/End] Scrollen",
    );
    map.insert("proc_detail.core_usage", "CPU-Kernauslastung");
    map.insert(
        "proc_detail.open_fds_title",
        "Offene Dateideskriptoren (Gesamt: {}, Sockets: {}, Pipes: {})",
    );
    map.insert("proc_detail.threads_title", "Prozess-Threads ({})");
    map.insert("proc_detail.environ_title", "Umgebungsvariablen ({})");
    map.insert("proc_detail.header_fd", "FD");
    map.insert("proc_detail.header_type", "TYP");
    map.insert("proc_detail.header_target", "ZIEL / PFAD / RESSOURCE");
    map.insert("proc_detail.header_tid", "TID");
    map.insert("proc_detail.header_comm", "THREAD-NAME / COMM");
    map.insert("proc_detail.header_status", "STATUS");
    map.insert("proc_detail.header_var", "VARIABLE");
    map.insert("proc_detail.header_val", "WERT");
    map.insert("proc_detail.fds_sockets", "Dateideskriptoren & Sockets:");
    map.insert("proc_detail.total_fds", "Gesamt Offene FDs:");
    map.insert("proc_detail.active_sockets", "Aktive Sockets:");
    map.insert("proc_detail.active_pipes", "Aktive Pipes:");
    map.insert("proc_detail.fds_preview", "Vorschau offener FDs:");
    map.insert(
        "proc_detail.none_or_denied",
        "(Keine oder Zugriff verweigert)",
    );
    map.insert(
        "proc_detail.more_fds",
        "... und {} weitere (Drücken Sie '2' für alle)",
    );
    map.insert("proc_detail.threads_preview", "Thread-Vorschau ({}):");
    map.insert(
        "proc_detail.single_thread",
        "Einzelner Thread / Kernel-Aufgabe",
    );
    map.insert(
        "proc_detail.more_threads",
        "... und {} weitere (Drücken Sie '3' für alle)",
    );
    map.insert("proc_detail.command", "Befehl:");
    map.insert("proc_detail.environ_preview", "Umgebung ({} Variablen):");
    map.insert(
        "proc_detail.more_environ",
        "... und {} weitere (Drücken Sie '4' für alle)",
    );
    map.insert("proc_detail.nice_priority", "Nice / Priorität:");
    map.insert("proc_detail.parent_pid", "Eltern-PID:");
    map.insert("proc_detail.started", "Gestartet:");
    map.insert("proc_detail.cpu_usage", "CPU-Auslastung:");
    map.insert("proc_detail.mem_rss", "Speicher (RSS):");
    map.insert("proc_detail.mem_vms", "Speicher (VMS):");
    map.insert("proc_detail.disk_read", "Festplatte Lesen:");
    map.insert("proc_detail.disk_write", "Schreiben:");
    map.insert("proc_detail.cwd", "Arbeitsverzeichnis:");
    map.insert("config.header_key", "Einstellung");
    map.insert("config.header_value", "Wert");
    map.insert("config.header_desc", "Beschreibung");
    map.insert(
        "help.cpu_scroll",
        "↑↓/PgUp/PgDn: Kerne scrollen | Beenden: q",
    );
    map.insert(
        "help.timers_scroll",
        "←/→: Tabs wechseln | ↑↓/PgUp/PgDn: Timer scrollen | Beenden: q",
    );
    map.insert("help.settings_badge", "F2: Einstellungen");
    map.insert("sig.term", "Geordnete Beendigungsanforderung");
    map.insert("sig.kill", "Sofortiges Beenden erzwingen (nicht abfangbar)");
    map.insert("sig.hup", "Auflegen / Daemon-Konfiguration neu laden");
    map.insert("sig.stop", "Ausführung anhalten (Prozess einfrieren)");
    map.insert("sig.cont", "Angehaltene Ausführung fortsetzen");
    map.insert("sig.int", "Terminal-Unterbrechung (Ctrl+C)");
    map.insert("palette.title", "Befehlspalette");
    map.insert(
        "palette.hint",
        "↑↓: Auswählen | Enter: Ausführen | Esc: Schließen",
    );
    map.insert("palette.empty", "Keine passenden Befehle");
    map.insert("help_overlay.title", "Tastenkürzel & Hilfe");
    map.insert(
        "help_overlay.hint",
        "↑↓/PgUp/PgDn: Scrollen | ?/Esc: Schließen",
    );
    map.insert("settings.transparent_bg", "Transparenter Hintergrund");
    map.insert("settings.compact_mode", "Kompakter Modus");
    map.insert("settings.dry_run", "Dry-Run-Modus (Simulation)");
    map.insert("dashboard.pinned", "Angeheftet");
    map.insert("proc_detail.history_cpu", "CPU-Verlauf");
    map.insert("proc_detail.history_rss", "RSS-Verlauf");
    map.insert("proc_detail.history_io", "I/O-Verlauf");
    map.insert("ui.too_small", "Terminal zu klein: {}x{} (min 40x12)");
    map.insert("alerts.banner_prefix", "{} Warnung(en):");
    map.insert("alerts.banner_hint", "[A: Verlauf | x: Ausblenden]");
    map.insert("alerts.modal_title", "Warnungen & Anomalieverlauf");
    map.insert(
        "alerts.modal_hint",
        "↑↓/PgUp/PgDn: Scrollen | c: Leeren | A/Esc: Schließen",
    );
    map.insert("alerts.empty", "Keine Warnungen aufgezeichnet.");
    map.insert("alerts.section_active", "Aktive Warnungen");
    map.insert("alerts.section_history", "Verlauf");
    map.insert("alerts.section_anomalies", "Prozess-Anomalien");
    map.insert("alerts.section_leaks", "Speicherleck-Verdacht");
    map.insert("alerts.section_disk_eta", "Festplatten-Prognosen");
    map.insert("alerts.section_oom", "OOM-Kill-Ereignisse");
    map
}
