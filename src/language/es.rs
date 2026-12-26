use std::collections::HashMap;

pub(super) fn dict() -> HashMap<&'static str, &'static str> {
    let mut map = HashMap::new();
    map.insert("tab.dashboard", "1:Panel");
    map.insert("tab.process", "2:Procesos");
    map.insert("tab.cpu", "3:CPU");
    map.insert("tab.memory", "4:Memoria");
    map.insert("tab.disks", "5:Discos");
    map.insert("tab.network", "6:Red");
    map.insert("tab.gpu", "7:GPU");
    map.insert("tab.system", "8:Sistema");
    map.insert("tab.services", "9:Servicios");
    map.insert("tab.logs", "0:Registros");
    map.insert("tab.config", "-:Config");
    map.insert("tab.containers", "=:Contenedores");
    map.insert("tab.sensors", "+:Sensores");
    map.insert("tab.cgroups", "\\:Cgroups");
    map.insert("title.cgroups", "Slices cgroup v2");
    map.insert(
        "help.cgroups",
        "q: Salir | Arriba/Abajo/PgUp/PgDn: Desplazar | Clic: Ordenar",
    );
    map.insert("title.config", "Configuración");
    map.insert(
        "title.puls",
        "PULS - Monitor del Sistema & Herramienta de Administración",
    );
    map.insert("title.cpu", "CPU");
    map.insert("title.memory", "Memoria");
    map.insert("title.gpu", "GPU");
    map.insert("title.network", "E/S de Red");
    map.insert("title.disk", "E/S de Disco");
    map.insert("title.processes", "Procesos");
    map.insert("title.system_overview", "Resumen del Sistema");
    map.insert("title.system_info", "Información del Sistema");
    map.insert("title.process_stats", "Estadísticas de Procesos");
    map.insert("title.containers", "Contenedores");
    map.insert("title.sensors", "Sensores");
    map.insert("title.cpu_cores", "Núcleos de CPU");
    map.insert("title.disks", "Discos");
    map.insert("title.networks", "Interfaces de Red");
    map.insert("title.gpus", "Tarjetas Gráficas (GPU)");
    map.insert("title.services", "Servicios del Sistema");
    map.insert("title.logs", "Registros del Sistema");
    map.insert("title.grub", "Ajustes de GRUB");
    map.insert("title.network_config", "Configuración de Red");
    map.insert("title.kernel", "Parámetros del Kernel");
    map.insert("header.pid", "PID");
    map.insert("header.name", "Nombre");
    map.insert("header.user", "Usuario");
    map.insert("header.cpu", "CPU %");
    map.insert("header.memory", "Memoria");
    map.insert("header.disk_read", "Lectura");
    map.insert("header.disk_write", "Escritura");
    map.insert("header.service", "Servicio");
    map.insert("header.status", "Estado");
    map.insert("header.enabled", "Habilitado");
    map.insert("header.uptime", "Tiempo Activo");
    map.insert("header.timestamp", "Marca Temporal");
    map.insert("header.level", "Nivel");
    map.insert("header.message", "Mensaje");
    map.insert("status.running", "En ejecución");
    map.insert("status.stopped", "Detenido");
    map.insert("status.failed", "Fallido");
    map.insert("status.inactive", "Inactivo");
    map.insert("status.activating", "Activando");
    map.insert("status.deactivating", "Desactivando");
    map.insert("status.enabled", "Habilitado");
    map.insert("status.disabled", "Deshabilitado");
    map.insert("status.active", "Activo");
    map.insert("status.paused", "[PAUSADO]");
    map.insert("health.idle", "INACTIVO");
    map.insert("health.normal", "NORMAL");
    map.insert("health.high", "ALTO");
    map.insert("health.overload", "SOBRECARGA");
    map.insert("health.critical", "CRÍTICO");
    map.insert("health.healthy", "SALUDABLE");
    map.insert("health.moderate", "MODERADO");
    map.insert("alert.title", "ALERTAS");
    map.insert("alert.high_cpu", "¡CPU ALTA!");
    map.insert("alert.high_memory", "¡MEMORIA ALTA!");
    map.insert("alert.critical_memory", "¡MEMORIA CRÍTICA!");
    map.insert("alert.disk_critical", "¡DISCO CRÍTICO!");
    map.insert("alert.service_down", "¡SERVICIO CAÍDO!");
    map.insert("help.main", "q:Salir | Tab/1-9:Navegar | ↑↓:Seleccionar | p:Pausar | t:Tema | L:Idioma | k:Terminar | /:Buscar");
    map.insert(
        "help.paused",
        "[PAUSADO] Reanudar: p | Salir: q | Pestañas: 1-9,0 | Navegar: ↑↓ | Detalles: Intro",
    );
    map.insert("help.services", "↑↓: Navegar | Iniciar: s | Detener: x | Reiniciar: r | Habilitar: e | Deshabilitar: d | Editar: v | Salir: q");
    map.insert(
        "help.logs",
        "↑↓: Navegar | Filtrar: f | Limpiar: c | Exportar: e | Buscar: / | Salir: q",
    );
    map.insert(
        "help.config",
        "↑↓: Navegar | Editar: e | Guardar: Ctrl+S | Revertir: R | Salir: q",
    );
    map.insert("log.debug", "DEPURACIÓN");
    map.insert("log.info", "INFO");
    map.insert("log.warning", "AVISO");
    map.insert("log.error", "ERROR");
    map.insert("log.critical", "CRÍTICO");
    map.insert("action.start", "Iniciar");
    map.insert("action.stop", "Detener");
    map.insert("action.restart", "Reiniciar");
    map.insert("action.reload", "Recargar");
    map.insert("action.enable", "Habilitar");
    map.insert("action.disable", "Deshabilitar");
    map.insert("action.status", "Estado");
    map.insert("action.logs", "Registros");
    map.insert("action.edit", "Editar");
    map.insert("action.save", "Guardar");
    map.insert("action.cancel", "Cancelar");
    map.insert("info.hostname", "Nombre de Host");
    map.insert("info.kernel", "Kernel");
    map.insert("info.uptime", "Tiempo Activo");
    map.insert("info.load", "Carga Media");
    map.insert("info.cores", "Núcleos CPU");
    map.insert("info.threads", "Hilos");
    map.insert("info.memory_total", "Memoria Total");
    map.insert("info.memory_used", "Memoria Usada");
    map.insert("info.memory_available", "Memoria Disponible");
    map.insert("info.swap_total", "Swap Total");
    map.insert("info.swap_used", "Swap Usado");
    map.insert("config.grub_timeout", "Tiempo de Espera GRUB");
    map.insert("config.grub_default", "Entrada Predeterminada GRUB");
    map.insert("config.grub_cmd", "Línea de Comandos del Kernel");
    map.insert("config.hostname", "Nombre de Host");
    map.insert("config.timezone", "Zona Horaria");
    map.insert("config.dns", "Servidores DNS");
    map.insert("config.ntp", "Servicio NTP");
    map.insert("msg.success", "Éxito");
    map.insert("msg.error", "Error");
    map.insert("msg.warning", "Advertencia");
    map.insert("msg.confirm", "Confirmar");
    map.insert("msg.loading", "Cargando...");
    map.insert("msg.saved", "Configuración guardada");
    map.insert("msg.failed", "Operación fallida");
    map.insert("msg.unsaved", "Cambios sin guardar");
    map.insert(
        "msg.container_disabled",
        "Monitoreo de contenedores deshabilitado",
    );
    map.insert("msg.no_containers", "No hay contenedores en ejecución");
    map.insert("status.sleeping", "Durmiendo");
    map.insert("status.zombie", "Zombi");
    map.insert("status.other", "Otro");
    map.insert("memory.healthy", "SALUDABLE");
    map.insert("memory.moderate", "MODERADO");
    map.insert("memory.high", "ALTO");
    map.insert("memory.critical", "CRÍTICO");
    map.insert("memory.comfortable", "CONFORTABLE");
    map.insert("memory.tight", "AJUSTADO");
    map.insert("efficiency.optimal", "ÓPTIMO");
    map.insert("efficiency.good", "BUENO");
    map.insert("efficiency.fair", "REGULAR");
    map.insert("efficiency.poor", "DEFICIENTE");
    map.insert("label.load", "Carga");
    map.insert("label.efficiency", "Efic");
    map.insert("label.available", "Disponible");
    map.insert("label.na", "N/D");
    map.insert(
        "msg.no_cpu_info",
        "No hay información de núcleos CPU disponible",
    );
    map.insert(
        "msg.network_disabled_safe",
        "Monitoreo de red deshabilitado en modo seguro",
    );
    map.insert(
        "msg.docker_disabled_or_none",
        "No hay contenedores o Docker no detectado",
    );
    map.insert("msg.docker_unavailable", "Docker no disponible");
    map.insert(
        "msg.gpu_disabled_safe",
        "Monitoreo de GPU deshabilitado en modo seguro",
    );
    map.insert("msg.no_gpus_found", "No se encontraron GPUs compatibles");
    map.insert("msg.no_services", "No hay servicios disponibles");
    map.insert("msg.no_logs", "No hay registros disponibles");
    map.insert("msg.no_config", "No hay configuración disponible");
    map.insert("msg.no_sensors", "No hay datos de sensores disponibles");
    map.insert(
        "msg.loading_process_details",
        "Cargando detalles del proceso...",
    );
    map.insert("title.confirm_config_change", "Confirmar Modificación");
    map.insert(
        "title.process_filter",
        "Filtro de Procesos (Esc para limpiar)",
    );
    map.insert("title.network_interfaces", "Interfaces de Red");
    map.insert("title.ram_usage", "Uso de RAM");
    map.insert("title.swap_usage", "Uso de Swap");
    map.insert("title.details", "Detalles");
    map.insert("title.hardware_sensors", "Sensores de Hardware");
    map.insert("title.diagnostics", "Diagnóstico");
    map.insert(
        "msg.diagnostics_nominal",
        "Todos los parámetros son nominales. No hay problemas detectados.",
    );
    map.insert("msg.failed_service", "Servicio Fallido");
    map.insert("msg.critical_storage", "Almacenamiento Crítico");
    map.insert("msg.high_cpu_temp", "Temperatura de CPU Elevada");
    map.insert("msg.high_mem_pressure", "Presión de Memoria Elevada");
    map.insert(
        "help.dashboard",
        "q: Salir | Tab/1-9: Navegar | p: Pausar | t: Tema",
    );
    map.insert("help.process", "q: Salir | ↑↓: Seleccionar | t: Árbol | k: Señal | [/]: Prioridad | Intro: Detalles | /: Filtrar");
    map.insert(
        "help.logs",
        "q: Salir | ↑↓: Navegar | Intro: Ver | /: Filtrar | </>: Cambiar Boot",
    );
    map.insert(
        "help.config",
        "q: Salir | ↑↓: Navegar | Intro: Editar | u: Actualizar GRUB | Esc: Cancelar",
    );
    map.insert(
        "help.containers",
        "q: Salir | ↑↓: Navegar | l: Ver Registros",
    );
    map.insert(
        "help.sensors",
        "q: Salir | Tab/1-9: Navegar | p: Pausar | t: Tema",
    );
    map.insert("settings.title", "Ajustes de la Aplicación (F2)");
    map.insert(
        "settings.auto_save",
        "Las preferencias se guardan en ~/.config/puls/config.ini",
    );
    map.insert(
        "settings.help",
        "↑↓/Rueda: Elegir | ←→/Intro: Cambiar | Esc/F2/S: Cerrar",
    );
    map.insert("settings.refresh_interval", "Intervalo de Actualización");
    map.insert("settings.temp_units", "Unidades de Temperatura");
    map.insert("settings.active_theme", "Tema Activo");
    map.insert("settings.default_tab", "Pestaña de Inicio Predeterminada");
    map.insert("settings.process_hierarchy", "Jerarquía de Procesos");
    map.insert("settings.interface_language", "Idioma de la Interfaz");
    map.insert("settings.tree_hierarchy", "Jerarquía en Árbol");
    map.insert("settings.flat_list", "Lista Plana");
    map.insert("modal.kill_title", "[*] Finalizar Proceso");
    map.insert(
        "modal.kill_confirm",
        "¿Finalizar el proceso {}?\\n\\ny: Sí  |  n/Esc: Cancelar",
    );
    map.insert("modal.signal_title", "Enviar Señal");
    map.insert("modal.signal_target", "Objetivo: {} (PID {})");
    map.insert(
        "modal.signal_help",
        "Seleccione señal (↑↓: Mover | Intro: Enviar | Esc: Cancelar):",
    );
    map.insert("modal.service_title", "[*] {} Servicio");
    map.insert(
        "modal.service_confirm",
        "¿{} servicio '{}'?\\n\\ny: Sí  |  n/Esc: Cancelar",
    );
    map.insert("modal.container_title", "[*] {} Contenedor");
    map.insert(
        "modal.container_confirm",
        "¿{} contenedor '{}' ({})?\\n\\ny: Confirmar  |  n/Esc: Cancelar",
    );
    map.insert(
        "modal.container_logs_title",
        "Registros del Contenedor: {} [{}] (Esc para cerrar)",
    );
    map.insert("modal.status_title", "Estado: {} (Esc para cerrar)");
    map.insert(
        "modal.log_details_title",
        "Detalles de la Entrada de Registro",
    );
    map.insert(
        "modal.grub_warning",
        "[*] ADVERTENCIA: Modificaciones de Configuración del Sistema Pendientes",
    );
    map.insert("modal.grub_desc1", "Está a punto de escribir cambios en archivos del sistema y reconstruir la configuración de GRUB.");
    map.insert(
        "modal.grub_desc2",
        "Por favor revise las transformaciones de parámetros propuestas a continuación:",
    );
    map.insert("modal.grub_pending", "Transformaciones Pendientes:");
    map.insert("modal.grub_no_changes", "  (No se detectaron cambios)");
    map.insert(
        "modal.grub_confirm_q",
        "¿Seguro que desea guardar estos cambios y reconstruir GRUB?",
    );
    map.insert("modal.grub_yes", "[y] Sí, Aplicar y Reconstruir");
    map.insert("modal.grub_cancel", "[n/Esc] Cancelar");
    map.insert(
        "modal.grub_root_required",
        "Se requieren privilegios de Root/Sudo para aplicar estos cambios.",
    );
    map.insert("modal.grub_close", "[Esc] Cerrar");
    map.insert(
        "modal.grub_title",
        "Reconstruir y Actualizar Cargador de Arranque (GRUB)",
    );
    map.insert("modal.config_current", "Valor Actual:");
    map.insert("modal.config_new", "Nuevo Valor:");
    map.insert("modal.config_confirm", "[Intro/Y] Confirmar");
    map.insert("modal.config_cancel", "[Esc/N] Cancelar");
    map.insert("modal.close_hint", "[Intro / Esc] Cerrar");
    map.insert("modal.read_only", "(Solo Lectura)");
    map.insert("dashboard.cpu_history", "Historial de CPU (60s)");
    map.insert("dashboard.mem_history", "Historial de Memoria (60s)");
    map.insert("dashboard.top_processes", "Procesos Principales");
    map.insert("dashboard.storage", "Almacenamiento");
    map.insert("overview.status", "Estado");
    map.insert("overview.load", "Carga");
    map.insert("overview.eff", "Efic");
    map.insert("overview.free", "LIBRE");
    map.insert("overview.up", "Tiempo");
    map.insert("overview.procs", "Procs");
    map.insert("overview.reboot_required", "[REINICIO REQUERIDO]");
    map.insert("overview.throttled", "LIMITADO");
    map.insert("cpu.overview", "Resumen de CPU");
    map.insert("cpu.usage_history", "Historial de Uso (60s)");
    map.insert("cpu.total_usage", "Uso Total");
    map.insert("cpu.frequency", "Frecuencia:");
    map.insert("cpu.bogomips", "BogoMIPS:");
    map.insert("cpu.l1_cache", "Caché L1:");
    map.insert("cpu.l2_cache", "Caché L2:");
    map.insert("cpu.l3_cache", "Caché L3:");
    map.insert("cpu.virtualization", "Virtualización:");
    map.insert("cpu.package", "Paquete:");
    map.insert("cpu.avg_core", "Núcleo Med:");
    map.insert("cpu.max_core", "Núcleo Máx:");
    map.insert("cpu.load_avg", "Carga Media:");
    map.insert("cpu.uptime", "Tiempo activo:");
    map.insert("cpu.numa_locality", "NUMA y Localidad de Memoria");
    map.insert("cpu.numa_arch", "Arquitectura NUMA");
    map.insert("cpu.smp_mode", "SMP / Memoria Uniforme");
    map.insert("cpu.locality", "Localidad");
    map.insert("cpu.hits", "Aciertos:");
    map.insert("cpu.cache", "Caché:");
    map.insert("cpu.free", "Libre:");
    map.insert("cpu.detailed_cores", "Uso Detallado de Núcleos");
    map.insert("cpu.scroll_hint", "↑↓ para desplazar");
    map.insert("cpu.idle", "Inactivo");
    map.insert("cpu.normal", "Normal");
    map.insert("cpu.heavy_load", "Carga Pesada");
    map.insert("memory.metric", "Métrica");
    map.insert("memory.value", "Valor");
    map.insert("memory.total_mem", "Memoria Total");
    map.insert("memory.used_mem", "Memoria Usada");
    map.insert("memory.cached_buffers", "Caché / Búferes");
    map.insert("memory.free_available", "Libre / Disponible");
    map.insert("memory.type", "Tipo");
    map.insert("memory.generation", "Generación");
    map.insert("memory.speed", "Velocidad");
    map.insert("memory.temperature", "Temperatura");
    map.insert("memory.unknown", "Desconocido");
    map.insert("disks.title", "Uso de Discos y Sistemas de Archivos");
    map.insert("disks.mount", "Montaje");
    map.insert("disks.device", "Dispositivo");
    map.insert("disks.fs", "SA");
    map.insert("disks.total", "Total");
    map.insert("disks.used", "Usado");
    map.insert("disks.free", "Libre");
    map.insert("disks.use_pct", "Uso%");
    map.insert("disks.inodes", "Inodos (U/T)");
    map.insert("disks.ino_pct", "Ino%");
    map.insert("disks.read_rate", "Lectura");
    map.insert("disks.write_rate", "Escritura");
    map.insert("disks.temp", "Temp");
    map.insert("disks.health", "Salud");
    map.insert("disks.cycles", "Ciclos");
    map.insert("disks.type", "Tipo");
    map.insert("disks.mount_options", "Opciones de Montaje");
    map.insert("network.iface", "Interfaz");
    map.insert("network.status", "Estado");
    map.insert("network.down_rate", "Descarga/s");
    map.insert("network.up_rate", "Subida/s");
    map.insert("network.total_down", "Total Descargado");
    map.insert("network.total_up", "Total Subido");
    map.insert("network.packets", "Paquetes Rx/Tx");
    map.insert("network.active_sockets", "Sockets y Conexiones Activas");
    map.insert("network.proto", "Proto");
    map.insert("network.local_addr", "Dirección Local");
    map.insert("network.remote_addr", "Dirección Remota");
    map.insert("network.state", "Estado");
    map.insert("network.pid_prog", "PID/Programa");
    map.insert("network.inode", "Inodo");
    map.insert("gpu.util_history", "Historial de Utilización");
    map.insert("gpu.mem_history", "Historial de Uso de Memoria");
    map.insert("gpu.utilization", "Utilización");
    map.insert("gpu.mem_usage", "Uso de Memoria:");
    map.insert("gpu.core_clock", "Reloj del Núcleo:");
    map.insert("gpu.mem_engine", "Motor de Memoria:");
    map.insert("gpu.mem_clock", "Reloj de Memoria:");
    map.insert("gpu.power_draw_lim", "Potencia (Cons/Lím):");
    map.insert("gpu.pcie_link", "Enlace PCIe:");
    map.insert("gpu.throttling", "Limitación:");
    map.insert("gpu.fan_speed", "Velocidad Ventilador:");
    map.insert("gpu.driver", "Controlador:");
    map.insert("gpu.brand", "Marca:");
    map.insert("gpu.vram_temp", "Temp VRAM:");
    map.insert("gpu.junction_temp", "Temp Unión:");
    map.insert("gpu.pstate", "P-State / Perfil:");
    map.insert("gpu.enc_dec", "Enc / Dec:");
    map.insert("gpu.voltage", "Voltaje núcleo:");
    map.insert("gpu.shared_mem", "Compartida / GTT:");
    map.insert("gpu.processes", "Procesos GPU");
    map.insert("gpu.proc_type", "Tipo");
    map.insert("gpu.suspended", "Suspendida (D3cold)");
    map.insert(
        "help.gpu",
        "q: Salir | Tab/1-9: Navegar | Izq/Der: Cambiar GPU | p: Pausa | t: Tema",
    );
    map.insert("services.subtab_services", "1: Servicios Systemd ({})");
    map.insert("services.subtab_timers", "2: Temporizadores Systemd ({})");
    map.insert(
        "services.subtab_title",
        "Servicios y Temporizadores [←/→: Cambiar subpestaña]",
    );
    map.insert("timers.title", "Temporizadores Programados de Systemd");
    map.insert("timers.unit", "Unidad");
    map.insert("timers.next", "Próxima Ejecución");
    map.insert("timers.left", "Tiempo Restante");
    map.insert("timers.last", "Última Ejecución");
    map.insert("timers.passed", "Transcurrido");
    map.insert("timers.activates", "Servicio Activado");
    map.insert(
        "timers.none",
        "No hay temporizadores systemd activos o systemctl no está disponible.",
    );
    map.insert("timers.loading", "Cargando temporizadores systemd...");
    map.insert(
        "containers.title_with_controls",
        "Contenedores ({}) [s: Iniciar | x: Detener | r: Reiniciar | p: Pausar | Intro: Registros]",
    );
    map.insert("containers.id", "ID");
    map.insert("containers.image", "Imagen");
    map.insert("containers.ports", "Puertos");
    map.insert("containers.net_down", "Red ↓/s");
    map.insert("containers.net_up", "Red ↑/s");
    map.insert("containers.disk_r", "Disco L/s");
    map.insert("containers.disk_w", "Disco E/s");
    map.insert("sensors.sensor", "Sensor");
    map.insert("sensors.value", "Valor");
    map.insert("sensors.max_seen", "Máx Visto");
    map.insert("sensors.limit", "Límite");
    map.insert("sensors.temperatures", "Temperaturas");
    map.insert("sensors.fan_speeds", "Velocidades del Ventilador");
    map.insert("sensors.voltages", "Voltajes");
    map.insert("sensors.power_section", "Potencia");
    map.insert("sensors.current_section", "Corriente");
    map.insert("sensors.other_section", "Otro");
    map.insert("power.title", "Fuente de Alimentación y Batería ({})");
    map.insert("power.ac_cpu", "Adaptador CA: {}  |  Gobernador CPU: {}");
    map.insert("system.sessions_title", "Sesiones de Usuario Activas ({})");
    map.insert("system.user", "Usuario");
    map.insert("system.line", "Línea / TTY");
    map.insert("system.login_time", "Hora de Inicio");
    map.insert("system.host", "Host Remoto");
    map.insert(
        "system.no_sessions",
        "No se encontraron sesiones de usuario activas",
    );
    map.insert("system.loading_sessions", "Cargando sesiones de usuario...");
    map.insert("system.procs_summary", "Resumen de Procesos: {} En ejecución | {} Suspendidos | {} Zombies | {} Otros | Total: {}{}");
    map.insert(
        "system.reboot_yes",
        " | Reinicio Requerido: [SÍ - Reinicio pendiente del sistema]",
    );
    map.insert("system.reboot_no", " | Reinicio Requerido: [NO - Limpio]");
    map.insert("logs.filter_title", "Filtro de Registros");
    map.insert("logs.boot_title", "Selección de Arranque");
    map.insert("logs.press_to_filter", "Pulse / para filtrar");
    map.insert("logs.filter_label", "Filtro: {}");
    map.insert("logs.no_boot", "Sin información de arranque");
    map.insert("proc_detail.overview", "1: Resumen");
    map.insert("proc_detail.fds", "2: FD Abiertos ({})");
    map.insert("proc_detail.threads", "3: Hilos ({})");
    map.insert("proc_detail.environ", "4: Entorno ({})");
    map.insert(
        "proc_detail.title",
        "Proceso: {} [PID: {}] (Esc para volver)",
    );
    map.insert(
        "proc_detail.nav_hint",
        "[Tab / 1-4 / ←/→] Cambiar Vista | [↑/↓/PgUp/PgDn] Desplazar",
    );
    map.insert(
        "proc_detail.showing",
        "Mostrando {}-{} de {} | [↑/↓/PgUp/PgDn/Home/End] Desplazar",
    );
    map.insert("proc_detail.core_usage", "Uso de Núcleos de CPU");
    map.insert(
        "proc_detail.open_fds_title",
        "Descriptores de Archivos Abiertos (Total: {}, Sockets: {}, Tuberías: {})",
    );
    map.insert("proc_detail.threads_title", "Hilos del Proceso ({})");
    map.insert("proc_detail.environ_title", "Variables de Entorno ({})");
    map.insert("proc_detail.header_fd", "FD");
    map.insert("proc_detail.header_type", "TIPO");
    map.insert("proc_detail.header_target", "DESTINO / RUTA / RECURSO");
    map.insert("proc_detail.header_tid", "TID");
    map.insert("proc_detail.header_comm", "NOMBRE DEL HILO / COMM");
    map.insert("proc_detail.header_status", "ESTADO");
    map.insert("proc_detail.header_var", "VARIABLE");
    map.insert("proc_detail.header_val", "VALOR");
    map.insert(
        "proc_detail.fds_sockets",
        "Descriptores de Archivos y Sockets:",
    );
    map.insert("proc_detail.total_fds", "Total FD Abiertos:");
    map.insert("proc_detail.active_sockets", "Sockets Activos:");
    map.insert("proc_detail.active_pipes", "Tuberías Activas:");
    map.insert("proc_detail.fds_preview", "Vista previa de FD abiertos:");
    map.insert("proc_detail.none_or_denied", "(Ninguno o permiso denegado)");
    map.insert(
        "proc_detail.more_fds",
        "... y {} más (Pulse '2' para ver todos)",
    );
    map.insert("proc_detail.threads_preview", "Vista previa de Hilos ({}):");
    map.insert("proc_detail.single_thread", "Hilo único / tarea del núcleo");
    map.insert(
        "proc_detail.more_threads",
        "... y {} más (Pulse '3' para ver todos)",
    );
    map.insert("proc_detail.command", "Comando:");
    map.insert("proc_detail.environ_preview", "Entorno ({} variables):");
    map.insert(
        "proc_detail.more_environ",
        "... y {} más (Pulse '4' para ver todos)",
    );
    map.insert("proc_detail.nice_priority", "Nice / Prioridad:");
    map.insert("proc_detail.parent_pid", "PID Padre:");
    map.insert("proc_detail.started", "Iniciado:");
    map.insert("proc_detail.cpu_usage", "Uso de CPU:");
    map.insert("proc_detail.mem_rss", "Memoria (RSS):");
    map.insert("proc_detail.mem_vms", "Memoria (VMS):");
    map.insert("proc_detail.disk_read", "Lectura Disco:");
    map.insert("proc_detail.disk_write", "Escritura:");
    map.insert("proc_detail.cwd", "Directorio actual:");
    map.insert("config.header_key", "Ajuste");
    map.insert("config.header_value", "Valor");
    map.insert("config.header_desc", "Descripción");
    map.insert(
        "help.cpu_scroll",
        "↑↓/PgUp/PgDn: Desplazar Núcleos | Salir: q",
    );
    map.insert(
        "help.timers_scroll",
        "←/→: Cambiar subpestaña | ↑↓/PgUp/PgDn: Desplazar temporizadores | Salir: q",
    );
    map.insert("help.settings_badge", "F2: Ajustes");
    map.insert("sig.term", "Solicitud de terminación ordenada");
    map.insert("sig.kill", "Forzar terminación inmediata (ininterrumpible)");
    map.insert("sig.hup", "Colgar / recargar configuración del demonio");
    map.insert("sig.stop", "Pausar ejecución (congelar proceso)");
    map.insert("sig.cont", "Reanudar ejecución pausada");
    map.insert("sig.int", "Interrupción de terminal (Ctrl+C)");
    map.insert("palette.title", "Paleta de comandos");
    map.insert(
        "palette.hint",
        "↑↓: Seleccionar | Enter: Ejecutar | Esc: Cerrar",
    );
    map.insert("palette.empty", "Sin comandos coincidentes");
    map.insert("help_overlay.title", "Atajos y ayuda");
    map.insert(
        "help_overlay.hint",
        "↑↓/PgUp/PgDn: Desplazar | ?/Esc: Cerrar",
    );
    map.insert("settings.transparent_bg", "Fondo transparente");
    map.insert("settings.compact_mode", "Modo compacto");
    map.insert("settings.dry_run", "Modo simulación (Dry-Run)");
    map.insert("dashboard.pinned", "Fijados");
    map.insert("proc_detail.history_cpu", "Historial CPU");
    map.insert("proc_detail.history_rss", "Historial RSS");
    map.insert("proc_detail.history_io", "Historial E/S");
    map.insert(
        "ui.too_small",
        "Terminal demasiado pequeña: {}x{} (mín 40x12)",
    );
    map.insert("alerts.banner_prefix", "{} alerta(s):");
    map.insert("alerts.banner_hint", "[A: Historial | x: Ocultar]");
    map.insert("alerts.modal_title", "Alertas e historial de anomalías");
    map.insert(
        "alerts.modal_hint",
        "↑↓/PgUp/PgDn: Desplazar | c: Limpiar | A/Esc: Cerrar",
    );
    map.insert("alerts.empty", "No hay alertas registradas.");
    map.insert("alerts.section_active", "Alertas activas");
    map.insert("alerts.section_history", "Historial");
    map.insert("alerts.section_anomalies", "Anomalías de procesos");
    map.insert("alerts.section_leaks", "Sospechas de fuga de memoria");
    map.insert("alerts.section_disk_eta", "Predicciones de disco lleno");
    map.insert("alerts.section_oom", "Eventos OOM-Kill");
    map
}
