use std::collections::HashMap;

pub(super) fn dict() -> HashMap<&'static str, &'static str> {
    let mut map = HashMap::new();
    map.insert("tab.dashboard", "1:Панель");
    map.insert("tab.process", "2:Процессы");
    map.insert("tab.cpu", "3:ЦП");
    map.insert("tab.memory", "4:Память");
    map.insert("tab.disks", "5:Диски");
    map.insert("tab.network", "6:Сеть");
    map.insert("tab.gpu", "7:ГПУ");
    map.insert("tab.system", "8:Система");
    map.insert("tab.services", "9:Службы");
    map.insert("tab.logs", "0:Журналы");
    map.insert("tab.config", "-:Конфиг");
    map.insert("tab.containers", "=:Контейнеры");
    map.insert("tab.sensors", "+:Датчики");
    map.insert("tab.cgroups", "\\:Cgroups");
    map.insert("title.cgroups", "Срезы cgroup v2");
    map.insert(
        "help.cgroups",
        "q: Выход | Вверх/Вниз/PgUp/PgDn: Прокрутка | Клик: Сортировка",
    );
    map.insert("title.config", "Конфигурация");
    map.insert(
        "title.puls",
        "PULS - Монитор системы & Инструмент администрирования",
    );
    map.insert("title.cpu", "ЦП");
    map.insert("title.memory", "Память");
    map.insert("title.gpu", "ГПУ");
    map.insert("title.network", "Сетевой ввод/вывод");
    map.insert("title.disk", "Дисковый ввод/вывод");
    map.insert("title.processes", "Процессы");
    map.insert("title.system_overview", "Обзор системы");
    map.insert("title.system_info", "Информация о системе");
    map.insert("title.process_stats", "Статистика процессов");
    map.insert("title.containers", "Контейнеры");
    map.insert("title.sensors", "Датчики");
    map.insert("title.cpu_cores", "Ядра ЦП");
    map.insert("title.disks", "Диски");
    map.insert("title.networks", "Сетевые интерфейсы");
    map.insert("title.gpus", "Видеокарты (ГПУ)");
    map.insert("title.services", "Системные службы");
    map.insert("title.logs", "Системные журналы");
    map.insert("title.grub", "Параметры GRUB");
    map.insert("title.network_config", "Настройка сети");
    map.insert("title.kernel", "Параметры ядра");
    map.insert("header.pid", "PID");
    map.insert("header.name", "Имя");
    map.insert("header.user", "Пользователь");
    map.insert("header.cpu", "ЦП %");
    map.insert("header.memory", "Память");
    map.insert("header.disk_read", "Чтение");
    map.insert("header.disk_write", "Запись");
    map.insert("header.service", "Служба");
    map.insert("header.status", "Статус");
    map.insert("header.enabled", "Включено");
    map.insert("header.uptime", "Время работы");
    map.insert("header.timestamp", "Метка времени");
    map.insert("header.level", "Уровень");
    map.insert("header.message", "Сообщение");
    map.insert("status.running", "Работает");
    map.insert("status.stopped", "Остановлен");
    map.insert("status.failed", "Сбой");
    map.insert("status.inactive", "Неактивен");
    map.insert("status.activating", "Активация");
    map.insert("status.deactivating", "Деактивация");
    map.insert("status.enabled", "Включено");
    map.insert("status.disabled", "Отключено");
    map.insert("status.active", "Активен");
    map.insert("status.paused", "[ПАУЗА]");
    map.insert("health.idle", "ПРОСТОЙ");
    map.insert("health.normal", "НОРМА");
    map.insert("health.high", "ВЫСОКИЙ");
    map.insert("health.overload", "ПЕРЕГРУЗКА");
    map.insert("health.critical", "КРИТИЧЕСКИЙ");
    map.insert("health.healthy", "НОРМА");
    map.insert("health.moderate", "УМЕРЕННЫЙ");
    map.insert("alert.title", "ОПОВЕЩЕНИЯ");
    map.insert("alert.high_cpu", "ВЫСОКАЯ НАГРУЗКА ЦП!");
    map.insert("alert.high_memory", "ВЫСОКИЙ РАСХОД ПАМЯТИ!");
    map.insert("alert.critical_memory", "КРИТИЧЕСКИЙ УРОВЕНЬ ПАМЯТИ!");
    map.insert("alert.disk_critical", "КРИТИЧЕСКИЙ ОБЪЕМ ДИСКА!");
    map.insert("alert.service_down", "СЛУЖБА ОСТАНОВЛЕНА!");
    map.insert(
        "help.main",
        "q:Выход | Tab/1-9:Переход | ↑↓:Выбор | p:Пауза | t:Тема | L:Язык | k:Завершить | /:Поиск",
    );
    map.insert(
        "help.paused",
        "[ПАУЗА] Продолжить: p | Выход: q | Вкладки: 1-9,0 | Навигация: ↑↓ | Детали: Enter",
    );
    map.insert("help.services", "↑↓: Навигация | Запуск: s | Стоп: x | Рестарт: r | Вкл: e | Откл: d | Правка: v | Выход: q");
    map.insert(
        "help.logs",
        "↑↓: Навигация | Фильтр: f | Очистить: c | Экспорт: e | Поиск: / | Выход: q",
    );
    map.insert(
        "help.config",
        "↑↓: Навигация | Правка: e | Сохранить: Ctrl+S | Сброс: R | Выход: q",
    );
    map.insert("log.debug", "ОТЛАДКА");
    map.insert("log.info", "ИНФО");
    map.insert("log.warning", "ПРЕДУПРЕЖДЕНИЕ");
    map.insert("log.error", "ОШИБКА");
    map.insert("log.critical", "КРИТИЧЕСКИЙ");
    map.insert("action.start", "Запуск");
    map.insert("action.stop", "Стоп");
    map.insert("action.restart", "Перезапуск");
    map.insert("action.reload", "Перезагрузка");
    map.insert("action.enable", "Включить");
    map.insert("action.disable", "Отключить");
    map.insert("action.status", "Статус");
    map.insert("action.logs", "Журналы");
    map.insert("action.edit", "Правка");
    map.insert("action.save", "Сохранить");
    map.insert("action.cancel", "Отмена");
    map.insert("info.hostname", "Имя хоста");
    map.insert("info.kernel", "Ядро");
    map.insert("info.uptime", "Время работы");
    map.insert("info.load", "Средняя нагрузка");
    map.insert("info.cores", "Ядра ЦП");
    map.insert("info.threads", "Потоки");
    map.insert("info.memory_total", "Всего памяти");
    map.insert("info.memory_used", "Занято памяти");
    map.insert("info.memory_available", "Доступно памяти");
    map.insert("info.swap_total", "Всего Swap");
    map.insert("info.swap_used", "Занято Swap");
    map.insert("config.grub_timeout", "Таймаут GRUB");
    map.insert("config.grub_default", "Пункт GRUB по умолчанию");
    map.insert("config.grub_cmd", "Параметры ядра");
    map.insert("config.hostname", "Имя хоста");
    map.insert("config.timezone", "Часовой пояс");
    map.insert("config.dns", "DNS-серверы");
    map.insert("config.ntp", "Служба NTP");
    map.insert("msg.success", "Успешно");
    map.insert("msg.error", "Ошибка");
    map.insert("msg.warning", "Предупреждение");
    map.insert("msg.confirm", "Подтвердить");
    map.insert("msg.loading", "Загрузка...");
    map.insert("msg.saved", "Конфигурация сохранена");
    map.insert("msg.failed", "Операция не удалась");
    map.insert("msg.unsaved", "Несохраненные изменения");
    map.insert("msg.container_disabled", "Мониторинг контейнеров отключен");
    map.insert("msg.no_containers", "Нет запущенных контейнеров");
    map.insert("status.sleeping", "Спит");
    map.insert("status.zombie", "Зомби");
    map.insert("status.other", "Другое");
    map.insert("memory.healthy", "НОРМА");
    map.insert("memory.moderate", "УМЕРЕННО");
    map.insert("memory.high", "ВЫСОКИЙ");
    map.insert("memory.critical", "КРИТИЧЕСКИЙ");
    map.insert("memory.comfortable", "КОМФОРТНО");
    map.insert("memory.tight", "ПЛОТНО");
    map.insert("efficiency.optimal", "ОПТИМАЛЬНО");
    map.insert("efficiency.good", "ХОРОШО");
    map.insert("efficiency.fair", "СРЕДНЕ");
    map.insert("efficiency.poor", "ПЛОХО");
    map.insert("label.load", "Нагрузка");
    map.insert("label.efficiency", "Эфф");
    map.insert("label.available", "Доступно");
    map.insert("label.na", "Н/Д");
    map.insert("msg.no_cpu_info", "Информация о ядрах ЦП недоступна");
    map.insert(
        "msg.network_disabled_safe",
        "Мониторинг сети отключен в безопасном режиме",
    );
    map.insert(
        "msg.docker_disabled_or_none",
        "Контейнеры не запущены или Docker не обнаружен",
    );
    map.insert("msg.docker_unavailable", "Docker недоступен");
    map.insert(
        "msg.gpu_disabled_safe",
        "Мониторинг ГПУ отключен в безопасном режиме",
    );
    map.insert("msg.no_gpus_found", "Поддерживаемые ГПУ не найдены");
    map.insert("msg.no_services", "Службы недоступны");
    map.insert("msg.no_logs", "Журналы недоступны");
    map.insert("msg.no_config", "Конфигурация недоступна");
    map.insert("msg.no_sensors", "Данные датчиков недоступны");
    map.insert("msg.loading_process_details", "Загрузка данных процесса...");
    map.insert("title.confirm_config_change", "Подтвердить изменение");
    map.insert("title.process_filter", "Фильтр процессов (Esc для сброса)");
    map.insert("title.network_interfaces", "Сетевые интерфейсы");
    map.insert("title.ram_usage", "Использование RAM");
    map.insert("title.swap_usage", "Использование Swap");
    map.insert("title.details", "Детали");
    map.insert("title.hardware_sensors", "Аппаратные датчики");
    map.insert("title.diagnostics", "Диагностика");
    map.insert(
        "msg.diagnostics_nominal",
        "Все параметры в норме. Проблем не обнаружено.",
    );
    map.insert("msg.failed_service", "Сбойная служба");
    map.insert("msg.critical_storage", "Мало места на диске");
    map.insert("msg.high_cpu_temp", "Высокая температура ЦП");
    map.insert("msg.high_mem_pressure", "Высокая нагрузка на память");
    map.insert(
        "help.dashboard",
        "q: Выход | Tab/1-9: Вкладки | p: Пауза | t: Тема",
    );
    map.insert(
        "help.process",
        "q: Выход | ↑↓: Выбор | t: Дерево | k: Сигнал | [/]: Приоритет | Enter: Детали | /: Фильтр",
    );
    map.insert(
        "help.logs",
        "q: Выход | ↑↓: Навигация | Enter: Открыть | /: Фильтр | </>: Сменить Boot",
    );
    map.insert(
        "help.config",
        "q: Выход | ↑↓: Навигация | Enter: Править | u: Обновить GRUB | Esc: Отмена",
    );
    map.insert(
        "help.containers",
        "q: Выход | ↑↓: Навигация | l: Просмотр журнала",
    );
    map.insert(
        "help.sensors",
        "q: Выход | Tab/1-9: Вкладки | p: Пауза | t: Тема",
    );
    map.insert("settings.title", "Настройки приложения (F2)");
    map.insert(
        "settings.auto_save",
        "Настройки автоматически сохраняются в ~/.config/puls/config.ini",
    );
    map.insert(
        "settings.help",
        "↑↓/Колесо: Выбор | ←→/Enter: Изменить | Esc/F2/S: Закрыть",
    );
    map.insert("settings.refresh_interval", "Интервал обновления");
    map.insert("settings.temp_units", "Единицы температуры");
    map.insert("settings.active_theme", "Активная тема");
    map.insert("settings.default_tab", "Вкладка по умолчанию");
    map.insert("settings.process_hierarchy", "Иерархия процессов");
    map.insert("settings.interface_language", "Язык интерфейса");
    map.insert("settings.tree_hierarchy", "Дерево процессов");
    map.insert("settings.flat_list", "Плоский список");
    map.insert("modal.kill_title", "[*] Завершить процесс");
    map.insert(
        "modal.kill_confirm",
        "Завершить процесс {}?\\n\\ny: Да  |  n/Esc: Отмена",
    );
    map.insert("modal.signal_title", "Отправить сигнал");
    map.insert("modal.signal_target", "Цель: {} (PID {})");
    map.insert(
        "modal.signal_help",
        "Выберите сигнал (↑↓: Выбор | Enter: Отправить | Esc: Отмена):",
    );
    map.insert("modal.service_title", "[*] Служба: {}");
    map.insert(
        "modal.service_confirm",
        "{} службу '{}'?\\n\\ny: Да  |  n/Esc: Отмена",
    );
    map.insert("modal.container_title", "[*] Контейнер: {}");
    map.insert(
        "modal.container_confirm",
        "{} контейнер '{}' ({})?\\n\\ny: Подтвердить  |  n/Esc: Отмена",
    );
    map.insert(
        "modal.container_logs_title",
        "Журнал контейнера: {} [{}] (Esc для закрытия)",
    );
    map.insert("modal.status_title", "Статус: {} (Esc для закрытия)");
    map.insert("modal.log_details_title", "Подробности записи журнала");
    map.insert(
        "modal.grub_warning",
        "[*] ВНИМАНИЕ: Ожидаются изменения конфигурации системы",
    );
    map.insert(
        "modal.grub_desc1",
        "Вы собираетесь записать изменения в системные файлы и обновить конфигурацию загрузчика.",
    );
    map.insert(
        "modal.grub_desc2",
        "Пожалуйста, проверьте предлагаемые изменения параметров ниже:",
    );
    map.insert("modal.grub_pending", "Ожидающие изменения:");
    map.insert("modal.grub_no_changes", "  (Изменений не обнаружено)");
    map.insert(
        "modal.grub_confirm_q",
        "Вы уверены, что хотите применить эти изменения и обновить GRUB?",
    );
    map.insert("modal.grub_yes", "[y] Да, применить и обновить");
    map.insert("modal.grub_cancel", "[n/Esc] Отмена");
    map.insert(
        "modal.grub_root_required",
        "Для применения этих изменений требуются права Root/Sudo.",
    );
    map.insert("modal.grub_close", "[Esc] Закрыть");
    map.insert(
        "modal.grub_title",
        "Обновление конфигурации загрузчика (GRUB)",
    );
    map.insert("modal.config_current", "Текущее значение:");
    map.insert("modal.config_new", "Новое значение:");
    map.insert("modal.config_confirm", "[Enter/Y] Подтвердить");
    map.insert("modal.config_cancel", "[Esc/N] Отмена");
    map.insert("modal.close_hint", "[Enter / Esc] Закрыть");
    map.insert("modal.read_only", "(Только чтение)");
    map.insert("dashboard.cpu_history", "История ЦП (60с)");
    map.insert("dashboard.mem_history", "История памяти (60с)");
    map.insert("dashboard.top_processes", "Топ процессов");
    map.insert("dashboard.storage", "Хранилище");
    map.insert("overview.status", "Статус");
    map.insert("overview.load", "Нагрузка");
    map.insert("overview.eff", "Эфф");
    map.insert("overview.free", "СВОБОДНО");
    map.insert("overview.up", "Аптайм");
    map.insert("overview.procs", "Проц");
    map.insert("overview.reboot_required", "[ТРЕБУЕТСЯ ПЕРЕЗАГРУЗКА]");
    map.insert("overview.throttled", "ТРОТТЛИНГ");
    map.insert("cpu.overview", "Обзор ЦП");
    map.insert("cpu.usage_history", "История загрузки (60с)");
    map.insert("cpu.total_usage", "Общая загрузка");
    map.insert("cpu.frequency", "Частота:");
    map.insert("cpu.bogomips", "BogoMIPS:");
    map.insert("cpu.l1_cache", "Кэш L1:");
    map.insert("cpu.l2_cache", "Кэш L2:");
    map.insert("cpu.l3_cache", "Кэш L3:");
    map.insert("cpu.virtualization", "Виртуализация:");
    map.insert("cpu.package", "Корпус:");
    map.insert("cpu.avg_core", "Сред. ядро:");
    map.insert("cpu.max_core", "Макс. ядро:");
    map.insert("cpu.load_avg", "Средняя нагрузка:");
    map.insert("cpu.uptime", "Время работы:");
    map.insert("cpu.numa_locality", "NUMA и локальность памяти");
    map.insert("cpu.numa_arch", "Архитектура NUMA");
    map.insert("cpu.smp_mode", "SMP / Однородная память");
    map.insert("cpu.locality", "Локальность");
    map.insert("cpu.hits", "Попадания:");
    map.insert("cpu.cache", "Кэш:");
    map.insert("cpu.free", "Свободно:");
    map.insert("cpu.detailed_cores", "Подробная загрузка ядер");
    map.insert("cpu.scroll_hint", "↑↓ для прокрутки");
    map.insert("cpu.idle", "Простой");
    map.insert("cpu.normal", "Норма");
    map.insert("cpu.heavy_load", "Высокая нагрузка");
    map.insert("memory.metric", "Метрика");
    map.insert("memory.value", "Значение");
    map.insert("memory.total_mem", "Всего памяти");
    map.insert("memory.used_mem", "Занято памяти");
    map.insert("memory.cached_buffers", "Кэш / Буферы");
    map.insert("memory.free_available", "Свободно / Доступно");
    map.insert("memory.type", "Тип");
    map.insert("memory.generation", "Поколение");
    map.insert("memory.speed", "Скорость");
    map.insert("memory.temperature", "Температура");
    map.insert("memory.unknown", "Неизвестно");
    map.insert("disks.title", "Использование дисков и файловые системы");
    map.insert("disks.mount", "Точка монт.");
    map.insert("disks.device", "Устройство");
    map.insert("disks.fs", "ФС");
    map.insert("disks.total", "Всего");
    map.insert("disks.used", "Занято");
    map.insert("disks.free", "Свободно");
    map.insert("disks.use_pct", "Исп%");
    map.insert("disks.inodes", "Inode (З/В)");
    map.insert("disks.ino_pct", "Ino%");
    map.insert("disks.read_rate", "Чтение");
    map.insert("disks.write_rate", "Запись");
    map.insert("disks.temp", "Темп");
    map.insert("disks.health", "Здоровье");
    map.insert("disks.cycles", "Циклы");
    map.insert("disks.type", "Тип");
    map.insert("disks.mount_options", "Опции монтирования");
    map.insert("network.iface", "Интерфейс");
    map.insert("network.status", "Статус");
    map.insert("network.down_rate", "Входящий/с");
    map.insert("network.up_rate", "Исходящий/с");
    map.insert("network.total_down", "Всего входящего");
    map.insert("network.total_up", "Всего исходящего");
    map.insert("network.packets", "Пакеты Rx/Tx");
    map.insert("network.active_sockets", "Активные сокеты и соединения");
    map.insert("network.proto", "Протокол");
    map.insert("network.local_addr", "Локальный адрес");
    map.insert("network.remote_addr", "Удаленный адрес");
    map.insert("network.state", "Состояние");
    map.insert("network.pid_prog", "PID/Программа");
    map.insert("network.inode", "Inode");
    map.insert("gpu.util_history", "История загрузки");
    map.insert("gpu.mem_history", "История видеопамяти");
    map.insert("gpu.utilization", "Загрузка");
    map.insert("gpu.mem_usage", "Использование памяти:");
    map.insert("gpu.core_clock", "Частота ядра:");
    map.insert("gpu.mem_engine", "Контроллер памяти:");
    map.insert("gpu.mem_clock", "Частота памяти:");
    map.insert("gpu.power_draw_lim", "Питание (Потр/Лимит):");
    map.insert("gpu.pcie_link", "Шина PCIe:");
    map.insert("gpu.throttling", "Троттлинг:");
    map.insert("gpu.fan_speed", "Обороты кулера:");
    map.insert("gpu.driver", "Драйвер:");
    map.insert("gpu.brand", "Марка:");
    map.insert("gpu.vram_temp", "Темп VRAM:");
    map.insert("gpu.junction_temp", "Темп перехода:");
    map.insert("gpu.pstate", "P-State / Профиль:");
    map.insert("gpu.enc_dec", "Кодер / Декодер:");
    map.insert("gpu.voltage", "Напряжение ядра:");
    map.insert("gpu.shared_mem", "Общая / GTT:");
    map.insert("gpu.processes", "Процессы GPU");
    map.insert("gpu.proc_type", "Тип");
    map.insert("gpu.suspended", "Сон (D3cold)");
    map.insert(
        "help.gpu",
        "q: Выход | Tab/1-9: Навигация | Влево/Вправо: Сменить GPU | p: Пауза | t: Тема",
    );
    map.insert("services.subtab_services", "1: Службы Systemd ({})");
    map.insert("services.subtab_timers", "2: Таймеры Systemd ({})");
    map.insert(
        "services.subtab_title",
        "Службы и таймеры [←/→: Переключение вкладок]",
    );
    map.insert("timers.title", "Запланированные таймеры Systemd");
    map.insert("timers.unit", "Юнит");
    map.insert("timers.next", "Следующий запуск");
    map.insert("timers.left", "Осталось");
    map.insert("timers.last", "Последний запуск");
    map.insert("timers.passed", "Прошло");
    map.insert("timers.activates", "Запускает службу");
    map.insert(
        "timers.none",
        "Нет активных таймеров systemd или systemctl недоступен.",
    );
    map.insert("timers.loading", "Загрузка таймеров systemd...");
    map.insert(
        "containers.title_with_controls",
        "Контейнеры ({}) [s: Старт | x: Стоп | r: Перезапуск | p: Пауза | Enter: Логи]",
    );
    map.insert("containers.id", "ID");
    map.insert("containers.image", "Образ");
    map.insert("containers.ports", "Порты");
    map.insert("containers.net_down", "Сеть ↓/с");
    map.insert("containers.net_up", "Сеть ↑/с");
    map.insert("containers.disk_r", "Диск Ч/с");
    map.insert("containers.disk_w", "Диск З/с");
    map.insert("sensors.sensor", "Датчик");
    map.insert("sensors.value", "Значение");
    map.insert("sensors.max_seen", "Макс. замер");
    map.insert("sensors.limit", "Лимит");
    map.insert("sensors.temperatures", "Температуры");
    map.insert("sensors.fan_speeds", "Обороты вентиляторов");
    map.insert("sensors.voltages", "Напряжения");
    map.insert("sensors.power_section", "Питание");
    map.insert("sensors.current_section", "Сила тока");
    map.insert("sensors.other_section", "Другие");
    map.insert("power.title", "Электропитание и батарея ({})");
    map.insert(
        "power.ac_cpu",
        "Сетевой адаптер: {}  |  Регулятор частоты ЦП: {}",
    );
    map.insert(
        "system.sessions_title",
        "Активные сеансы пользователей ({})",
    );
    map.insert("system.user", "Пользователь");
    map.insert("system.line", "Линия / TTY");
    map.insert("system.login_time", "Время входа");
    map.insert("system.host", "Удаленный хост");
    map.insert(
        "system.no_sessions",
        "Активных сеансов пользователей не найдено",
    );
    map.insert(
        "system.loading_sessions",
        "Загрузка сеансов пользователей...",
    );
    map.insert(
        "system.procs_summary",
        "Сводка процессов: {} Работает | {} Спит | {} Зомби | {} Другие | Всего: {}{}",
    );
    map.insert(
        "system.reboot_yes",
        " | Требуется перезагрузка: [ДА - Ожидает перезапуска системы]",
    );
    map.insert(
        "system.reboot_no",
        " | Требуется перезагрузка: [НЕТ - Чисто]",
    );
    map.insert("logs.filter_title", "Фильтр журнала");
    map.insert("logs.boot_title", "Выбор загрузки");
    map.insert("logs.press_to_filter", "Нажмите / для фильтра");
    map.insert("logs.filter_label", "Фильтр: {}");
    map.insert("logs.no_boot", "Нет данных о загрузках");
    map.insert("proc_detail.overview", "1: Обзор");
    map.insert("proc_detail.fds", "2: Открытые FD ({})");
    map.insert("proc_detail.threads", "3: Потоки ({})");
    map.insert("proc_detail.environ", "4: Переменные окружения ({})");
    map.insert(
        "proc_detail.title",
        "Процесс: {} [PID: {}] (Esc для возврата)",
    );
    map.insert(
        "proc_detail.nav_hint",
        "[Tab / 1-4 / ←/→] Сменить вид | [↑/↓/PgUp/PgDn] Прокрутка",
    );
    map.insert(
        "proc_detail.showing",
        "Показано {}-{} из {} | [↑/↓/PgUp/PgDn/Home/End] Прокрутка",
    );
    map.insert("proc_detail.core_usage", "Загрузка ядер ЦП");
    map.insert(
        "proc_detail.open_fds_title",
        "Открытые дескрипторы файлов (Всего: {}, Сокеты: {}, Каналы: {})",
    );
    map.insert("proc_detail.threads_title", "Потоки процесса ({})");
    map.insert("proc_detail.environ_title", "Переменные окружения ({})");
    map.insert("proc_detail.header_fd", "FD");
    map.insert("proc_detail.header_type", "ТИП");
    map.insert("proc_detail.header_target", "ЦЕЛЬ / ПУТЬ / РЕСУРС");
    map.insert("proc_detail.header_tid", "TID");
    map.insert("proc_detail.header_comm", "ИМЯ ПОТОКА / COMM");
    map.insert("proc_detail.header_status", "СТАТУС");
    map.insert("proc_detail.header_var", "ПЕРЕМЕННАЯ");
    map.insert("proc_detail.header_val", "ЗНАЧЕНИЕ");
    map.insert("proc_detail.fds_sockets", "Дескрипторы файлов и сокеты:");
    map.insert("proc_detail.total_fds", "Всего открытых FD:");
    map.insert("proc_detail.active_sockets", "Активные сокеты:");
    map.insert("proc_detail.active_pipes", "Активные каналы:");
    map.insert("proc_detail.fds_preview", "Предпросмотр открытых FD:");
    map.insert("proc_detail.none_or_denied", "(Нет или доступ запрещен)");
    map.insert(
        "proc_detail.more_fds",
        "... и еще {} (Нажмите '2' для просмотра всех)",
    );
    map.insert("proc_detail.threads_preview", "Предпросмотр потоков ({}):");
    map.insert("proc_detail.single_thread", "Один поток / задача ядра");
    map.insert(
        "proc_detail.more_threads",
        "... и еще {} (Нажмите '3' для просмотра всех)",
    );
    map.insert("proc_detail.command", "Команда:");
    map.insert("proc_detail.environ_preview", "Окружение ({} переменных):");
    map.insert(
        "proc_detail.more_environ",
        "... и еще {} (Нажмите '4' для просмотра всех)",
    );
    map.insert("proc_detail.nice_priority", "Nice / Приоритет:");
    map.insert("proc_detail.parent_pid", "Родительский PID:");
    map.insert("proc_detail.started", "Запущен:");
    map.insert("proc_detail.cpu_usage", "Загрузка ЦП:");
    map.insert("proc_detail.mem_rss", "Память (RSS):");
    map.insert("proc_detail.mem_vms", "Память (VMS):");
    map.insert("proc_detail.disk_read", "Чтение с диска:");
    map.insert("proc_detail.disk_write", "Запись:");
    map.insert("proc_detail.cwd", "Рабочий каталог:");
    map.insert("config.header_key", "Параметр");
    map.insert("config.header_value", "Значение");
    map.insert("config.header_desc", "Описание");
    map.insert("help.cpu_scroll", "↑↓/PgUp/PgDn: Прокрутка ядер | Выход: q");
    map.insert(
        "help.timers_scroll",
        "←/→: Смена вкладок | ↑↓/PgUp/PgDn: Прокрутка таймеров | Выход: q",
    );
    map.insert("help.settings_badge", "F2: Настройки");
    map.insert("sig.term", "Запрос корректного завершения");
    map.insert("sig.kill", "Принудительное завершение (не перехватывается)");
    map.insert("sig.hup", "Перезагрузка конфигурации демона");
    map.insert("sig.stop", "Приостановить выполнение (заморозить процесс)");
    map.insert("sig.cont", "Возобновить выполнение");
    map.insert("sig.int", "Прерывание с терминала (Ctrl+C)");
    map.insert("palette.title", "Палитра команд");
    map.insert(
        "palette.hint",
        "↑↓: Выбор | Enter: Выполнить | Esc: Закрыть",
    );
    map.insert("palette.empty", "Совпадений не найдено");
    map.insert("help_overlay.title", "Клавиши и справка");
    map.insert(
        "help_overlay.hint",
        "↑↓/PgUp/PgDn: Прокрутка | ?/Esc: Закрыть",
    );
    map.insert("settings.transparent_bg", "Прозрачный фон");
    map.insert("settings.compact_mode", "Компактный режим");
    map.insert("settings.dry_run", "Режим симуляции (Dry-Run)");
    map.insert("dashboard.pinned", "Закреплённые");
    map.insert("proc_detail.history_cpu", "История CPU");
    map.insert("proc_detail.history_rss", "История RSS");
    map.insert("proc_detail.history_io", "История I/O");
    map.insert("ui.too_small", "Терминал слишком мал: {}x{} (мин 40x12)");
    map.insert("alerts.banner_prefix", "Оповещений: {}");
    map.insert("alerts.banner_hint", "[A: История | x: Скрыть]");
    map.insert("alerts.modal_title", "Оповещения и аномалии");
    map.insert(
        "alerts.modal_hint",
        "↑↓/PgUp/PgDn: Прокрутка | c: Очистить | A/Esc: Закрыть",
    );
    map.insert("alerts.empty", "Оповещений пока нет.");
    map.insert("alerts.section_active", "Активные оповещения");
    map.insert("alerts.section_history", "История");
    map.insert("alerts.section_anomalies", "Аномалии процессов");
    map.insert("alerts.section_leaks", "Подозрение на утечку памяти");
    map.insert("alerts.section_disk_eta", "Прогноз заполнения диска");
    map.insert("alerts.section_oom", "События OOM-Kill");
    map
}
