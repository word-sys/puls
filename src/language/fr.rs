use std::collections::HashMap;

pub(super) fn dict() -> HashMap<&'static str, &'static str> {
    let mut map = HashMap::new();
    map.insert("tab.dashboard", "1:Tableau");
    map.insert("tab.process", "2:Processus");
    map.insert("tab.cpu", "3:CPU");
    map.insert("tab.memory", "4:Mémoire");
    map.insert("tab.disks", "5:Disques");
    map.insert("tab.network", "6:Réseau");
    map.insert("tab.gpu", "7:GPU");
    map.insert("tab.system", "8:Système");
    map.insert("tab.services", "9:Services");
    map.insert("tab.logs", "0:Journaux");
    map.insert("tab.config", "-:Config");
    map.insert("tab.containers", "=:Conteneurs");
    map.insert("tab.sensors", "+:Capteurs");
    map.insert("tab.cgroups", "\\:Cgroups");
    map.insert("title.cgroups", "Slices cgroup v2");
    map.insert(
        "help.cgroups",
        "q: Quitter | Haut/Bas/PgUp/PgDn: Défiler | Clic: Trier",
    );
    map.insert("title.config", "Configuration");
    map.insert(
        "title.puls",
        "PULS - Moniteur Système & Outil d'Administration",
    );
    map.insert("title.cpu", "CPU");
    map.insert("title.memory", "Mémoire");
    map.insert("title.gpu", "GPU");
    map.insert("title.network", "E/S Réseau");
    map.insert("title.disk", "E/S Disque");
    map.insert("title.processes", "Processus");
    map.insert("title.system_overview", "Vue d'ensemble du Système");
    map.insert("title.system_info", "Informations Système");
    map.insert("title.process_stats", "Statistiques des Processus");
    map.insert("title.containers", "Conteneurs");
    map.insert("title.sensors", "Capteurs");
    map.insert("title.cpu_cores", "Cœurs CPU");
    map.insert("title.disks", "Disques");
    map.insert("title.networks", "Interfaces Réseau");
    map.insert("title.gpus", "Cartes Graphiques (GPU)");
    map.insert("title.services", "Services Système");
    map.insert("title.logs", "Journaux Système");
    map.insert("title.grub", "Paramètres GRUB");
    map.insert("title.network_config", "Configuration Réseau");
    map.insert("title.kernel", "Paramètres du Noyau");
    map.insert("header.pid", "PID");
    map.insert("header.name", "Nom");
    map.insert("header.user", "Utilisateur");
    map.insert("header.cpu", "CPU %");
    map.insert("header.memory", "Mémoire");
    map.insert("header.disk_read", "Lecture Disque");
    map.insert("header.disk_write", "Écriture Disque");
    map.insert("header.service", "Service");
    map.insert("header.status", "État");
    map.insert("header.enabled", "Activé");
    map.insert("header.uptime", "Disponibilité");
    map.insert("header.timestamp", "Horodatage");
    map.insert("header.level", "Niveau");
    map.insert("header.message", "Message");
    map.insert("status.running", "En cours");
    map.insert("status.stopped", "Arrêté");
    map.insert("status.failed", "Échoué");
    map.insert("status.inactive", "Inactif");
    map.insert("status.activating", "Activation");
    map.insert("status.deactivating", "Désactivation");
    map.insert("status.enabled", "Activé");
    map.insert("status.disabled", "Désactivé");
    map.insert("status.active", "Actif");
    map.insert("status.paused", "[EN PAUSE]");
    map.insert("health.idle", "INACTIF");
    map.insert("health.normal", "NORMAL");
    map.insert("health.high", "ÉLEVÉ");
    map.insert("health.overload", "SURCHARGE");
    map.insert("health.critical", "CRITIQUE");
    map.insert("health.healthy", "SAIN");
    map.insert("health.moderate", "MODÉRÉ");
    map.insert("alert.title", "ALERTES");
    map.insert("alert.high_cpu", "CPU ÉLEVÉ !");
    map.insert("alert.high_memory", "MÉMOIRE ÉLEVÉE !");
    map.insert("alert.critical_memory", "MÉMOIRE CRITIQUE !");
    map.insert("alert.disk_critical", "DISQUE CRITIQUE !");
    map.insert("alert.service_down", "SERVICE ARRÊTÉ !");
    map.insert("help.main", "q:Quitter | Tab/1-9:Naviguer | ↑↓:Sélectionner | p:Pause | t:Thème | L:Langue | k:Terminer | /:Rechercher");
    map.insert(
        "help.paused",
        "[EN PAUSE] Reprendre: p | Quitter: q | Onglets: 1-9,0 | Naviguer: ↑↓ | Détails: Entrée",
    );
    map.insert("help.services", "↑↓: Naviguer | Démarrer: s | Arrêter: x | Redémarrer: r | Activer: e | Désactiver: d | Modifier: v | Quitter: q");
    map.insert(
        "help.logs",
        "↑↓: Naviguer | Filtrer: f | Effacer: c | Exporter: e | Rechercher: / | Quitter: q",
    );
    map.insert(
        "help.config",
        "↑↓: Naviguer | Modifier: e | Enregistrer: Ctrl+S | Rétablir: R | Quitter: q",
    );
    map.insert("log.debug", "DÉBOGAGE");
    map.insert("log.info", "INFO");
    map.insert("log.warning", "AVERTISSEMENT");
    map.insert("log.error", "ERREUR");
    map.insert("log.critical", "CRITIQUE");
    map.insert("action.start", "Démarrer");
    map.insert("action.stop", "Arrêter");
    map.insert("action.restart", "Redémarrer");
    map.insert("action.reload", "Recharger");
    map.insert("action.enable", "Activer");
    map.insert("action.disable", "Désactiver");
    map.insert("action.status", "État");
    map.insert("action.logs", "Journaux");
    map.insert("action.edit", "Modifier");
    map.insert("action.save", "Enregistrer");
    map.insert("action.cancel", "Annuler");
    map.insert("info.hostname", "Nom d'hôte");
    map.insert("info.kernel", "Noyau");
    map.insert("info.uptime", "Disponibilité");
    map.insert("info.load", "Charge Moyenne");
    map.insert("info.cores", "Cœurs CPU");
    map.insert("info.threads", "Threads");
    map.insert("info.memory_total", "Mémoire Totale");
    map.insert("info.memory_used", "Mémoire Utilisée");
    map.insert("info.memory_available", "Mémoire Disponible");
    map.insert("info.swap_total", "Swap Total");
    map.insert("info.swap_used", "Swap Utilisé");
    map.insert("config.grub_timeout", "Délai GRUB");
    map.insert("config.grub_default", "Entrée GRUB par Défaut");
    map.insert("config.grub_cmd", "Ligne de Commande du Noyau");
    map.insert("config.hostname", "Nom d'hôte");
    map.insert("config.timezone", "Fuseau Horaire");
    map.insert("config.dns", "Serveurs DNS");
    map.insert("config.ntp", "Service NTP");
    map.insert("msg.success", "Succès");
    map.insert("msg.error", "Erreur");
    map.insert("msg.warning", "Avertissement");
    map.insert("msg.confirm", "Confirmer");
    map.insert("msg.loading", "Chargement...");
    map.insert("msg.saved", "Configuration enregistrée");
    map.insert("msg.failed", "Opération échouée");
    map.insert("msg.unsaved", "Modifications non enregistrées");
    map.insert(
        "msg.container_disabled",
        "Surveillance des conteneurs désactivée",
    );
    map.insert("msg.no_containers", "Aucun conteneur actif");
    map.insert("status.sleeping", "En sommeil");
    map.insert("status.zombie", "Zombie");
    map.insert("status.other", "Autre");
    map.insert("memory.healthy", "SAIN");
    map.insert("memory.moderate", "MODÉRÉ");
    map.insert("memory.high", "ÉLEVÉ");
    map.insert("memory.critical", "CRITIQUE");
    map.insert("memory.comfortable", "CONFORTABLE");
    map.insert("memory.tight", "SERRÉ");
    map.insert("efficiency.optimal", "OPTIMAL");
    map.insert("efficiency.good", "BON");
    map.insert("efficiency.fair", "MOYEN");
    map.insert("efficiency.poor", "MÉDIOCRE");
    map.insert("label.load", "Charge");
    map.insert("label.efficiency", "Effic");
    map.insert("label.available", "Disponible");
    map.insert("label.na", "N/D");
    map.insert(
        "msg.no_cpu_info",
        "Aucune information de cœur CPU disponible",
    );
    map.insert(
        "msg.network_disabled_safe",
        "Surveillance réseau désactivée en mode sans échec",
    );
    map.insert(
        "msg.docker_disabled_or_none",
        "Aucun conteneur actif ou Docker non détecté",
    );
    map.insert("msg.docker_unavailable", "Docker Indisponible");
    map.insert(
        "msg.gpu_disabled_safe",
        "Surveillance GPU désactivée en mode sans échec",
    );
    map.insert("msg.no_gpus_found", "Aucun GPU compatible détecté");
    map.insert("msg.no_services", "Aucun service disponible");
    map.insert("msg.no_logs", "Aucun journal disponible");
    map.insert("msg.no_config", "Aucun paramètre disponible");
    map.insert("msg.no_sensors", "Aucune donnée de capteur disponible");
    map.insert(
        "msg.loading_process_details",
        "Chargement des détails du processus...",
    );
    map.insert("title.confirm_config_change", "Confirmer la Modification");
    map.insert(
        "title.process_filter",
        "Filtre des Processus (Échap pour effacer)",
    );
    map.insert("title.network_interfaces", "Interfaces Réseau");
    map.insert("title.ram_usage", "Utilisation RAM");
    map.insert("title.swap_usage", "Utilisation Swap");
    map.insert("title.details", "Détails");
    map.insert("title.hardware_sensors", "Capteurs Matériels");
    map.insert("title.diagnostics", "Diagnostics");
    map.insert(
        "msg.diagnostics_nominal",
        "Tous les paramètres sont nominaux. Aucun problème actif.",
    );
    map.insert("msg.failed_service", "Service Défaillant");
    map.insert("msg.critical_storage", "Stockage Critique");
    map.insert("msg.high_cpu_temp", "Température CPU Élevée");
    map.insert("msg.high_mem_pressure", "Pression Mémoire Élevée");
    map.insert(
        "help.dashboard",
        "q: Quitter | Tab/1-9: Naviguer | p: Pause | t: Thème",
    );
    map.insert("help.process", "q: Quitter | ↑↓: Sélectionner | t: Arborescence | k: Signal | [/]: Priorité | Entrée: Détails | /: Filtrer");
    map.insert(
        "help.logs",
        "q: Quitter | ↑↓: Naviguer | Entrée: Voir | /: Filtrer | </>: Changer Boot",
    );
    map.insert(
        "help.config",
        "q: Quitter | ↑↓: Naviguer | Entrée: Modifier | u: Mettre à jour GRUB | Échap: Annuler",
    );
    map.insert(
        "help.containers",
        "q: Quitter | ↑↓: Naviguer | l: Voir Journaux",
    );
    map.insert(
        "help.sensors",
        "q: Quitter | Tab/1-9: Naviguer | p: Pause | t: Thème",
    );
    map.insert("settings.title", "Paramètres de l'Application (F2)");
    map.insert(
        "settings.auto_save",
        "Les préférences sont enregistrées dans ~/.config/puls/config.ini",
    );
    map.insert(
        "settings.help",
        "↑↓/Molette: Choisir | ←→/Entrée: Changer | Échap/F2/S: Fermer",
    );
    map.insert(
        "settings.refresh_interval",
        "Intervalle de Rafraîchissement",
    );
    map.insert("settings.temp_units", "Unités de Température");
    map.insert("settings.active_theme", "Thème Actif");
    map.insert("settings.default_tab", "Onglet de Démarrage par Défaut");
    map.insert("settings.process_hierarchy", "Hiérarchie des Processus");
    map.insert("settings.interface_language", "Langue de l'Interface");
    map.insert("settings.tree_hierarchy", "Arborescence");
    map.insert("settings.flat_list", "Liste Plate");
    map.insert("modal.kill_title", "[*] Terminer le Processus");
    map.insert(
        "modal.kill_confirm",
        "Terminer le processus {} ?\\n\\ny: Oui  |  n/Échap: Annuler",
    );
    map.insert("modal.signal_title", "Envoyer un Signal");
    map.insert("modal.signal_target", "Cible : {} (PID {})");
    map.insert(
        "modal.signal_help",
        "Sélectionner signal (↑↓: Déplacer | Entrée: Envoyer | Échap: Annuler) :",
    );
    map.insert("modal.service_title", "[*] Service : {}");
    map.insert(
        "modal.service_confirm",
        "{} le service '{}' ?\\n\\ny: Oui  |  n/Échap: Annuler",
    );
    map.insert("modal.container_title", "[*] Conteneur : {}");
    map.insert(
        "modal.container_confirm",
        "{} conteneur '{}' ({}) ?\\n\\ny: Confirmer  |  n/Échap: Annuler",
    );
    map.insert(
        "modal.container_logs_title",
        "Journaux du Conteneur : {} [{}] (Échap pour fermer)",
    );
    map.insert("modal.status_title", "Statut : {} (Échap pour fermer)");
    map.insert("modal.log_details_title", "Détails de l'Entrée de Journal");
    map.insert(
        "modal.grub_warning",
        "[*] ATTENTION : Modifications de Configuration Système en Attente",
    );
    map.insert("modal.grub_desc1", "Vous êtes sur le point d'enregistrer des modifications dans les fichiers système et de reconstruire GRUB.");
    map.insert(
        "modal.grub_desc2",
        "Veuillez examiner les transformations de paramètres proposées ci-dessous :",
    );
    map.insert("modal.grub_pending", "Transformations en Attente :");
    map.insert("modal.grub_no_changes", "  (Aucune modification détectée)");
    map.insert(
        "modal.grub_confirm_q",
        "Voulez-vous vraiment enregistrer ces modifications et reconstruire GRUB ?",
    );
    map.insert("modal.grub_yes", "[y] Oui, Appliquer et Reconstruire");
    map.insert("modal.grub_cancel", "[n/Échap] Annuler");
    map.insert(
        "modal.grub_root_required",
        "Les privilèges Root/Sudo sont requis pour appliquer ces modifications.",
    );
    map.insert("modal.grub_close", "[Échap] Fermer");
    map.insert(
        "modal.grub_title",
        "Reconstruire et Mettre à Jour le Chargeur de Démarrage (GRUB)",
    );
    map.insert("modal.config_current", "Valeur Actuelle :");
    map.insert("modal.config_new", "Nouvelle Valeur :");
    map.insert("modal.config_confirm", "[Entrée/Y] Confirmer");
    map.insert("modal.config_cancel", "[Échap/N] Annuler");
    map.insert("modal.close_hint", "[Entrée / Échap] Fermer");
    map.insert("modal.read_only", "(Lecture Seule)");
    map.insert("dashboard.cpu_history", "Historique CPU (60s)");
    map.insert("dashboard.mem_history", "Historique Mémoire (60s)");
    map.insert("dashboard.top_processes", "Processus Principaux");
    map.insert("dashboard.storage", "Stockage");
    map.insert("overview.status", "Statut");
    map.insert("overview.load", "Charge");
    map.insert("overview.eff", "Eff");
    map.insert("overview.free", "LIBRE");
    map.insert("overview.up", "Actif");
    map.insert("overview.procs", "Procs");
    map.insert("overview.reboot_required", "[REDÉMARRAGE REQUIS]");
    map.insert("overview.throttled", "LIMITÉ");
    map.insert("cpu.overview", "Aperçu CPU");
    map.insert("cpu.usage_history", "Historique d'Utilisation (60s)");
    map.insert("cpu.total_usage", "Utilisation Totale");
    map.insert("cpu.frequency", "Fréquence :");
    map.insert("cpu.bogomips", "BogoMIPS :");
    map.insert("cpu.l1_cache", "Cache L1 :");
    map.insert("cpu.l2_cache", "Cache L2 :");
    map.insert("cpu.l3_cache", "Cache L3 :");
    map.insert("cpu.virtualization", "Virtualisation :");
    map.insert("cpu.package", "Package :");
    map.insert("cpu.avg_core", "Moy. Cœur :");
    map.insert("cpu.max_core", "Max Cœur :");
    map.insert("cpu.load_avg", "Charge Moyenne :");
    map.insert("cpu.uptime", "Temps d'activité :");
    map.insert("cpu.numa_locality", "NUMA et Localité Mémoire");
    map.insert("cpu.numa_arch", "Architecture NUMA");
    map.insert("cpu.smp_mode", "SMP / Mémoire Uniforme");
    map.insert("cpu.locality", "Localité");
    map.insert("cpu.hits", "Succès :");
    map.insert("cpu.cache", "Cache :");
    map.insert("cpu.free", "Libre :");
    map.insert("cpu.detailed_cores", "Utilisation Détaillée des Cœurs");
    map.insert("cpu.scroll_hint", "↑↓ pour défiler");
    map.insert("cpu.idle", "Inactif");
    map.insert("cpu.normal", "Normal");
    map.insert("cpu.heavy_load", "Forte Charge");
    map.insert("memory.metric", "Métrique");
    map.insert("memory.value", "Valeur");
    map.insert("memory.total_mem", "Mémoire Totale");
    map.insert("memory.used_mem", "Mémoire Utilisée");
    map.insert("memory.cached_buffers", "Cache / Buffers");
    map.insert("memory.free_available", "Libre / Disponible");
    map.insert("memory.type", "Type");
    map.insert("memory.generation", "Génération");
    map.insert("memory.speed", "Vitesse");
    map.insert("memory.temperature", "Température");
    map.insert("memory.unknown", "Inconnu");
    map.insert(
        "disks.title",
        "Utilisation des Disques et Systèmes de Fichiers",
    );
    map.insert("disks.mount", "Montage");
    map.insert("disks.device", "Périphérique");
    map.insert("disks.fs", "SF");
    map.insert("disks.total", "Total");
    map.insert("disks.used", "Utilisé");
    map.insert("disks.free", "Libre");
    map.insert("disks.use_pct", "Util%");
    map.insert("disks.inodes", "Inodes (U/T)");
    map.insert("disks.ino_pct", "Ino%");
    map.insert("disks.read_rate", "Lecture");
    map.insert("disks.write_rate", "Écriture");
    map.insert("disks.temp", "Temp");
    map.insert("disks.health", "Santé");
    map.insert("disks.cycles", "Cycles");
    map.insert("disks.type", "Type");
    map.insert("disks.mount_options", "Options de Montage");
    map.insert("network.iface", "Interface");
    map.insert("network.status", "Statut");
    map.insert("network.down_rate", "Réception/s");
    map.insert("network.up_rate", "Envoi/s");
    map.insert("network.total_down", "Total Reçu");
    map.insert("network.total_up", "Total Envoyé");
    map.insert("network.packets", "Paquets Rx/Tx");
    map.insert("network.active_sockets", "Sockets et Connexions Actives");
    map.insert("network.proto", "Proto");
    map.insert("network.local_addr", "Adresse Locale");
    map.insert("network.remote_addr", "Adresse Distante");
    map.insert("network.state", "État");
    map.insert("network.pid_prog", "PID/Programme");
    map.insert("network.inode", "Inode");
    map.insert("gpu.util_history", "Historique d'Utilisation");
    map.insert("gpu.mem_history", "Historique de Mémoire");
    map.insert("gpu.utilization", "Utilisation");
    map.insert("gpu.mem_usage", "Utilisation Mémoire :");
    map.insert("gpu.core_clock", "Horloge Cœur :");
    map.insert("gpu.mem_engine", "Moteur Mémoire :");
    map.insert("gpu.mem_clock", "Horloge Mémoire :");
    map.insert("gpu.power_draw_lim", "Puissance (Conso/Lim) :");
    map.insert("gpu.pcie_link", "Lien PCIe :");
    map.insert("gpu.throttling", "Limitation :");
    map.insert("gpu.fan_speed", "Vitesse Ventilateur :");
    map.insert("gpu.driver", "Pilote :");
    map.insert("gpu.brand", "Marque :");
    map.insert("gpu.vram_temp", "Temp VRAM :");
    map.insert("gpu.junction_temp", "Temp Jonction :");
    map.insert("gpu.pstate", "État P / Profil :");
    map.insert("gpu.enc_dec", "Enc / Déc :");
    map.insert("gpu.voltage", "Tension cœur :");
    map.insert("gpu.shared_mem", "Partagée / GTT :");
    map.insert("gpu.processes", "Processus GPU");
    map.insert("gpu.proc_type", "Type");
    map.insert("gpu.suspended", "Suspendu (D3cold)");
    map.insert(
        "help.gpu",
        "q: Quitter | Tab/1-9: Naviguer | Gauche/Droite: Changer GPU | p: Pause | t: Thème",
    );
    map.insert("services.subtab_services", "1: Services Systemd ({})");
    map.insert("services.subtab_timers", "2: Minuteurs Systemd ({})");
    map.insert(
        "services.subtab_title",
        "Services et Minuteurs [←/→: Changer de sous-onglet]",
    );
    map.insert("timers.title", "Minuteurs Programmés Systemd");
    map.insert("timers.unit", "Unité");
    map.insert("timers.next", "Prochaine Exécution");
    map.insert("timers.left", "Temps Restant");
    map.insert("timers.last", "Dernière Exécution");
    map.insert("timers.passed", "Écoulé");
    map.insert("timers.activates", "Service Activé");
    map.insert(
        "timers.none",
        "Aucun minuteur systemd actif ou systemctl indisponible.",
    );
    map.insert("timers.loading", "Chargement des minuteurs systemd...");
    map.insert(
        "containers.title_with_controls",
        "Conteneurs ({}) [s: Démarrer | x: Arrêter | r: Redémarrer | p: Pause | Entrée: Journaux]",
    );
    map.insert("containers.id", "ID");
    map.insert("containers.image", "Image");
    map.insert("containers.ports", "Ports");
    map.insert("containers.net_down", "Réseau ↓/s");
    map.insert("containers.net_up", "Réseau ↑/s");
    map.insert("containers.disk_r", "Disque L/s");
    map.insert("containers.disk_w", "Disque É/s");
    map.insert("sensors.sensor", "Capteur");
    map.insert("sensors.value", "Valeur");
    map.insert("sensors.max_seen", "Max Observé");
    map.insert("sensors.limit", "Limite");
    map.insert("sensors.temperatures", "Températures");
    map.insert("sensors.fan_speeds", "Vitesses Ventilateurs");
    map.insert("sensors.voltages", "Tensions");
    map.insert("sensors.power_section", "Puissance");
    map.insert("sensors.current_section", "Courant");
    map.insert("sensors.other_section", "Autre");
    map.insert("power.title", "Alimentation et Batterie ({})");
    map.insert(
        "power.ac_cpu",
        "Adaptateur secteur : {}  |  Gouverneur CPU : {}",
    );
    map.insert("system.sessions_title", "Sessions Utilisateur Actives ({})");
    map.insert("system.user", "Utilisateur");
    map.insert("system.line", "Ligne / TTY");
    map.insert("system.login_time", "Heure de Connexion");
    map.insert("system.host", "Hôte Distant");
    map.insert("system.no_sessions", "Aucune session utilisateur active");
    map.insert(
        "system.loading_sessions",
        "Chargement des sessions utilisateur...",
    );
    map.insert(
        "system.procs_summary",
        "Résumé des Processus : {} Actifs | {} En veille | {} Zombies | {} Autres | Total : {}{}",
    );
    map.insert(
        "system.reboot_yes",
        " | Redémarrage Requis : [OUI - Redémarrage en attente]",
    );
    map.insert(
        "system.reboot_no",
        " | Redémarrage Requis : [NON - Système propre]",
    );
    map.insert("logs.filter_title", "Filtre de Journaux");
    map.insert("logs.boot_title", "Sélection de Démarrage");
    map.insert("logs.press_to_filter", "Appuyez sur / pour filtrer");
    map.insert("logs.filter_label", "Filtre : {}");
    map.insert("logs.no_boot", "Aucune info de démarrage");
    map.insert("proc_detail.overview", "1: Aperçu");
    map.insert("proc_detail.fds", "2: FD Ouverts ({})");
    map.insert("proc_detail.threads", "3: Threads ({})");
    map.insert("proc_detail.environ", "4: Environnement ({})");
    map.insert(
        "proc_detail.title",
        "Processus : {} [PID : {}] (Échap pour revenir)",
    );
    map.insert(
        "proc_detail.nav_hint",
        "[Tab / 1-4 / ←/→] Changer Vue | [↑/↓/PgUp/PgDn] Défiler",
    );
    map.insert(
        "proc_detail.showing",
        "Affichage {}-{} sur {} | [↑/↓/PgUp/PgDn/Home/End] Défiler",
    );
    map.insert("proc_detail.core_usage", "Utilisation des Cœurs CPU");
    map.insert(
        "proc_detail.open_fds_title",
        "Descripteurs de Fichiers Ouverts (Total : {}, Sockets : {}, Tubes : {})",
    );
    map.insert("proc_detail.threads_title", "Threads du Processus ({})");
    map.insert(
        "proc_detail.environ_title",
        "Variables d'Environnement ({})",
    );
    map.insert("proc_detail.header_fd", "FD");
    map.insert("proc_detail.header_type", "TYPE");
    map.insert("proc_detail.header_target", "CIBLE / CHEMIN / RESSOURCE");
    map.insert("proc_detail.header_tid", "TID");
    map.insert("proc_detail.header_comm", "NOM DU THREAD / COMM");
    map.insert("proc_detail.header_status", "STATUT");
    map.insert("proc_detail.header_var", "VARIABLE");
    map.insert("proc_detail.header_val", "VALEUR");
    map.insert(
        "proc_detail.fds_sockets",
        "Descripteurs de Fichiers et Sockets :",
    );
    map.insert("proc_detail.total_fds", "Total FD Ouverts :");
    map.insert("proc_detail.active_sockets", "Sockets Actifs :");
    map.insert("proc_detail.active_pipes", "Tubes Actifs :");
    map.insert("proc_detail.fds_preview", "Aperçu des FD Ouverts :");
    map.insert(
        "proc_detail.none_or_denied",
        "(Aucun ou permission refusée)",
    );
    map.insert(
        "proc_detail.more_fds",
        "... et {} de plus (Appuyez sur '2' pour tout voir)",
    );
    map.insert("proc_detail.threads_preview", "Aperçu des Threads ({}) :");
    map.insert("proc_detail.single_thread", "Thread unique / tâche noyau");
    map.insert(
        "proc_detail.more_threads",
        "... et {} de plus (Appuyez sur '3' pour tout voir)",
    );
    map.insert("proc_detail.command", "Commande :");
    map.insert(
        "proc_detail.environ_preview",
        "Environnement ({} variables) :",
    );
    map.insert(
        "proc_detail.more_environ",
        "... et {} de plus (Appuyez sur '4' pour tout voir)",
    );
    map.insert("proc_detail.nice_priority", "Nice / Priorité :");
    map.insert("proc_detail.parent_pid", "PID Parent :");
    map.insert("proc_detail.started", "Démarré :");
    map.insert("proc_detail.cpu_usage", "Utilisation CPU :");
    map.insert("proc_detail.mem_rss", "Mémoire (RSS) :");
    map.insert("proc_detail.mem_vms", "Mémoire (VMS) :");
    map.insert("proc_detail.disk_read", "Lecture Disque :");
    map.insert("proc_detail.disk_write", "Écriture :");
    map.insert("proc_detail.cwd", "Dossier de travail :");
    map.insert("config.header_key", "Paramètre");
    map.insert("config.header_value", "Valeur");
    map.insert("config.header_desc", "Description");
    map.insert(
        "help.cpu_scroll",
        "↑↓/PgUp/PgDn: Défiler Cœurs | Quitter: q",
    );
    map.insert(
        "help.timers_scroll",
        "←/→: Changer sous-onglet | ↑↓/PgUp/PgDn: Défiler minuteurs | Quitter: q",
    );
    map.insert("help.settings_badge", "F2: Paramètres");
    map.insert("sig.term", "Demande de terminaison normale");
    map.insert("sig.kill", "Arrêt forcé immédiat (non interceptable)");
    map.insert("sig.hup", "Raccrochage / recharger la configuration");
    map.insert("sig.stop", "Suspendre l'exécution (geler le processus)");
    map.insert("sig.cont", "Reprendre l'exécution suspendue");
    map.insert("sig.int", "Interruption terminal (Ctrl+C)");
    map.insert("palette.title", "Palette de commandes");
    map.insert(
        "palette.hint",
        "↑↓: Sélectionner | Enter: Exécuter | Esc: Fermer",
    );
    map.insert("palette.empty", "Aucune commande correspondante");
    map.insert("help_overlay.title", "Raccourcis et aide");
    map.insert("help_overlay.hint", "↑↓/PgUp/PgDn: Défiler | ?/Esc: Fermer");
    map.insert("settings.transparent_bg", "Fond transparent");
    map.insert("settings.compact_mode", "Mode compact");
    map.insert("settings.dry_run", "Mode simulation (Dry-Run)");
    map.insert("dashboard.pinned", "Épinglés");
    map.insert("proc_detail.history_cpu", "Historique CPU");
    map.insert("proc_detail.history_rss", "Historique RSS");
    map.insert("proc_detail.history_io", "Historique E/S");
    map.insert("ui.too_small", "Terminal trop petit : {}x{} (min 40x12)");
    map.insert("alerts.banner_prefix", "{} alerte(s) :");
    map.insert("alerts.banner_hint", "[A: Historique | x: Masquer]");
    map.insert("alerts.modal_title", "Alertes et anomalies");
    map.insert(
        "alerts.modal_hint",
        "↑↓/PgUp/PgDn: Défiler | c: Effacer | A/Esc: Fermer",
    );
    map.insert("alerts.empty", "Aucune alerte enregistrée.");
    map.insert("alerts.section_active", "Alertes actives");
    map.insert("alerts.section_history", "Historique");
    map.insert("alerts.section_anomalies", "Anomalies de processus");
    map.insert("alerts.section_leaks", "Fuites mémoire suspectées");
    map.insert("alerts.section_disk_eta", "Prévisions disque plein");
    map.insert("alerts.section_oom", "Événements OOM-Kill");
    map
}
