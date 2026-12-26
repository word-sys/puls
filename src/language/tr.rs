use std::collections::HashMap;

pub(super) fn dict() -> HashMap<&'static str, &'static str> {
    let mut map = HashMap::new();
    map.insert("tab.dashboard", "1:Kontrol Paneli");
    map.insert("tab.process", "2:İşlemler");
    map.insert("tab.cpu", "3:CPU");
    map.insert("tab.memory", "4:Bellek");
    map.insert("tab.disks", "5:Diskler");
    map.insert("tab.network", "6:Ağ");
    map.insert("tab.gpu", "7:GPU");
    map.insert("tab.system", "8:Sistem");
    map.insert("tab.services", "9:Hizmetler");
    map.insert("tab.logs", "0:Günlükler");
    map.insert("tab.config", "-:Ayarlar");
    map.insert("tab.containers", "=:Konteynerler");
    map.insert("tab.sensors", "+:Sensörler");
    map.insert("tab.cgroups", "\\:Cgroups");
    map.insert("title.cgroups", "cgroup v2 Dilimleri");
    map.insert(
        "help.cgroups",
        "q: Çıkış | Yukarı/Aşağı/PgUp/PgDn: Kaydır | Başlığa Tıkla: Sırala",
    );
    map.insert("title.config", "Ayarlar");
    map.insert("title.puls", "PULS - Sistem İzleyici & Yönetim Aracı");
    map.insert("title.cpu", "CPU");
    map.insert("title.memory", "Bellek");
    map.insert("title.gpu", "GPU");
    map.insert("title.network", "Ağ G/Ç");
    map.insert("title.disk", "Disk G/Ç");
    map.insert("title.processes", "İşlemler");
    map.insert("title.system_overview", "Sistem Özeti");
    map.insert("title.system_info", "Sistem Bilgileri");
    map.insert("title.process_stats", "İşlem İstatistikleri");
    map.insert("title.containers", "Konteynerler");
    map.insert("title.sensors", "Sensörler");
    map.insert("title.cpu_cores", "CPU Çekirdekleri");
    map.insert("title.disks", "Diskler");
    map.insert("title.networks", "Ağ Arayüzleri");
    map.insert("title.gpus", "GPU'lar");
    map.insert("title.services", "Sistem Hizmetleri");
    map.insert("title.logs", "Sistem Günlükleri");
    map.insert("title.grub", "GRUB Ayarları");
    map.insert("title.network_config", "Ağ Yapılandırması");
    map.insert("title.kernel", "Çekirdek Parametreleri");
    map.insert("header.pid", "PID");
    map.insert("header.name", "Ad");
    map.insert("header.user", "Kullanıcı");
    map.insert("header.cpu", "CPU %");
    map.insert("header.memory", "Bellek");
    map.insert("header.disk_read", "Disk Okuma");
    map.insert("header.disk_write", "Disk Yazma");
    map.insert("header.service", "Hizmet");
    map.insert("header.status", "Durum");
    map.insert("header.enabled", "Etkin");
    map.insert("header.uptime", "Çalışma Süresi");
    map.insert("header.timestamp", "Zaman Damgası");
    map.insert("header.level", "Seviye");
    map.insert("header.message", "İleti");
    map.insert("status.running", "Çalışıyor");
    map.insert("status.stopped", "Durduruldu");
    map.insert("status.failed", "Başarısız");
    map.insert("status.inactive", "Pasif");
    map.insert("status.activating", "Başlatılıyor");
    map.insert("status.deactivating", "Durduruluyor");
    map.insert("status.enabled", "Etkin");
    map.insert("status.disabled", "Devre Dışı");
    map.insert("status.active", "Aktif");
    map.insert("status.paused", "[DURAKLATILDI]");
    map.insert("health.idle", "BOŞ");
    map.insert("health.normal", "NORMAL");
    map.insert("health.high", "YÜKSEK");
    map.insert("health.overload", "AŞIRI YÜK");
    map.insert("health.critical", "KRİTİK");
    map.insert("health.healthy", "SAĞLIKLI");
    map.insert("health.moderate", "UYGUN");
    map.insert("alert.title", "UYARILAR");
    map.insert("alert.high_cpu", "YÜKSEK CPU!");
    map.insert("alert.high_memory", "YÜKSEK BELLEK!");
    map.insert("alert.critical_memory", "KRİTİK BELLEK!");
    map.insert("alert.disk_critical", "DISK KRİTİK!");
    map.insert("alert.service_down", "HİZMET KAPALI!");
    map.insert(
        "help.main",
        "q:Çık | Tab/1-9:Gezin | ↑↓:Seç | p:Duraklat | t:Tema | L:Dil | k:Sonlandır | /:Ara",
    );
    map.insert(
        "help.paused",
        "[DURAKLATILDI] Devam: p | Çık: q | Sekmeler: 1-9,0 | Gezin: ↑↓ | Detaylar: Enter",
    );
    map.insert("help.services", "↑↓: Gezin | Başlat: s | Durdur: x | Yeniden Başlat: r | Etkinleştir: e | Devre Dışı: d | Düzenle: v | Çık: q");
    map.insert(
        "help.logs",
        "↑↓: Gezin | Filtre: f | Temizle: c | Dışa Aktar: e | Ara: / | Çık: q",
    );
    map.insert(
        "help.config",
        "↑↓: Gezin | Düzenle: e | Kaydet: Ctrl+S | Geri Al: R | Çık: q",
    );
    map.insert("log.debug", "HATA AYIKLAMA");
    map.insert("log.info", "BİLGİ");
    map.insert("log.warning", "UYARI");
    map.insert("log.error", "HATA");
    map.insert("log.critical", "KRİTİK");
    map.insert("action.start", "Başlat");
    map.insert("action.stop", "Durdur");
    map.insert("action.restart", "Yeniden Başlat");
    map.insert("action.reload", "Yeniden Yükle");
    map.insert("action.enable", "Etkinleştir");
    map.insert("action.disable", "Devre Dışı Bırak");
    map.insert("action.status", "Durum");
    map.insert("action.logs", "Günlükleri Görüntüle");
    map.insert("action.edit", "Düzenle");
    map.insert("action.save", "Kaydet");
    map.insert("action.cancel", "İptal");
    map.insert("info.hostname", "Bilgisayar Adı");
    map.insert("info.kernel", "Çekirdek");
    map.insert("info.uptime", "Çalışma Süresi");
    map.insert("info.load", "Ortalama Yük");
    map.insert("info.cores", "CPU Çekirdekleri");
    map.insert("info.threads", "Konular");
    map.insert("info.memory_total", "Toplam Bellek");
    map.insert("info.memory_used", "Kullanılan Bellek");
    map.insert("info.memory_available", "Kullanılabilir Bellek");
    map.insert("info.swap_total", "Toplam Takas");
    map.insert("info.swap_used", "Kullanılan Takas");
    map.insert("config.grub_timeout", "GRUB Zaman Aşımı");
    map.insert("config.grub_default", "GRUB Varsayılan Giriş");
    map.insert("config.grub_cmd", "Çekirdek Komut Satırı");
    map.insert("config.hostname", "Bilgisayar Adı");
    map.insert("config.timezone", "Saat Dilimi");
    map.insert("config.dns", "DNS Sunucuları");
    map.insert("config.ntp", "NTP Hizmeti");
    map.insert("msg.success", "Başarılı");
    map.insert("msg.error", "Hata");
    map.insert("msg.warning", "Uyarı");
    map.insert("msg.confirm", "Onayla");
    map.insert("msg.loading", "Yükleniyor...");
    map.insert("msg.saved", "Yapılandırma kaydedildi");
    map.insert("msg.failed", "İşlem başarısız");
    map.insert("msg.unsaved", "Kaydedilmemiş değişiklikler");
    map.insert(
        "msg.container_disabled",
        "Konteyner izlemesi devre dışı bırakıldı",
    );
    map.insert("msg.no_containers", "Çalışan konteyner yok");
    map.insert("status.sleeping", "Beklemede");
    map.insert("status.zombie", "Zombi");
    map.insert("status.other", "Diğer");
    map.insert("memory.healthy", "SAĞLIKLI");
    map.insert("memory.moderate", "UYGUN");
    map.insert("memory.high", "YÜKSEK");
    map.insert("memory.critical", "KRİTİK");
    map.insert("memory.comfortable", "RAHAT");
    map.insert("memory.tight", "SIKIŞTI");
    map.insert("efficiency.optimal", "OPTİMAL");
    map.insert("efficiency.good", "İYİ");
    map.insert("efficiency.fair", "ORTA");
    map.insert("efficiency.poor", "KÖTÜ");
    map.insert("label.load", "Yük");
    map.insert("label.efficiency", "Ver");
    map.insert("label.available", "Kullanılabilir");
    map.insert("label.na", "Yok");
    map.insert("msg.no_cpu_info", "CPU çekirdek bilgisi mevcut değil");
    map.insert(
        "msg.network_disabled_safe",
        "Güvenli modda ağ izleme devre dışı",
    );
    map.insert(
        "msg.docker_disabled_or_none",
        "Konteyner çalışmıyor veya Docker algılanmadı",
    );
    map.insert("msg.docker_unavailable", "Docker Kullanılamıyor");
    map.insert(
        "msg.gpu_disabled_safe",
        "Güvenli modda GPU izleme devre dışı",
    );
    map.insert("msg.no_gpus_found", "Desteklenen GPU bulunamadı");
    map.insert("msg.no_services", "Kullanılabilir hizmet yok");
    map.insert("msg.no_logs", "Kullanılabilir günlük yok");
    map.insert("msg.no_config", "Kullanılabilir yapılandırma ögesi yok");
    map.insert("msg.no_sensors", "Sensör verisi mevcut değil");
    map.insert(
        "msg.loading_process_details",
        "İşlem detayları yükleniyor...",
    );
    map.insert(
        "title.confirm_config_change",
        "Yapılandırma Değişikliğini Onayla",
    );
    map.insert(
        "title.process_filter",
        "İşlem Filtresi (Temizlemek için Esc)",
    );
    map.insert("title.network_interfaces", "Ağ Arayüzleri");
    map.insert("title.ram_usage", "RAM Kullanımı");
    map.insert("title.swap_usage", "Takas Alanı Kullanımı");
    map.insert("title.details", "Detaylar");
    map.insert("title.hardware_sensors", "Donanım Sensörleri");
    map.insert("title.diagnostics", "Tanılama");
    map.insert(
        "msg.diagnostics_nominal",
        "Tüm parametreler normal. Aktif sorun tespit edilmedi.",
    );
    map.insert("msg.failed_service", "Başarısız Hizmet");
    map.insert("msg.critical_storage", "Kritik Depolama");
    map.insert("msg.high_cpu_temp", "Yüksek CPU Sıcaklığı");
    map.insert("msg.high_mem_pressure", "Yüksek Bellek Baskısı");
    map.insert(
        "help.dashboard",
        "q: Çık | Tab/1-9: Gezin | p: Duraklat | t: Tema",
    );
    map.insert(
        "help.process",
        "q: Çık | ↑↓: Seç | t: Ağaç | k: Sinyal | [/]: Öncelik | Enter: Detaylar | /: Filtrele",
    );
    map.insert(
        "help.logs",
        "q: Çık | ↑↓: Gezin | Enter: Görüntüle | /: Filtrele | </>: Önyükleme Seç",
    );
    map.insert(
        "help.config",
        "q: Çık | ↑↓: Gezin | Enter: Düzenle | u: GRUB Güncelle | Esc: İptal",
    );
    map.insert("help.containers", "q: Çık | ↑↓: Gezin | l: Günlükleri Gör");
    map.insert(
        "help.sensors",
        "q: Çık | Tab/1-9: Gezin | p: Duraklat | t: Tema",
    );
    map.insert("settings.title", "Uygulama Ayarları (F2)");
    map.insert(
        "settings.auto_save",
        "Tercihler otomatik olarak ~/.config/puls/config.ini dosyasına kaydedilir",
    );
    map.insert(
        "settings.help",
        "↑↓/Tekerlek: Seç | ←→/Enter: Değiştir | Esc/F2/S: Kapat",
    );
    map.insert("settings.refresh_interval", "Yenileme Aralığı");
    map.insert("settings.temp_units", "Sıcaklık Birimi");
    map.insert("settings.active_theme", "Etkin Tema");
    map.insert("settings.default_tab", "Varsayılan Başlangıç Sekmesi");
    map.insert("settings.process_hierarchy", "İşlem Hiyerarşisi");
    map.insert("settings.interface_language", "Arayüz Dili");
    map.insert("settings.tree_hierarchy", "Ağaç Hiyerarşisi");
    map.insert("settings.flat_list", "Düz Liste");
    map.insert("modal.kill_title", "[*] İşlemi Sonlandır");
    map.insert(
        "modal.kill_confirm",
        "{} işlemi sonlandırılsın mı?\\n\\ny: Evet  |  n/Esc: İptal",
    );
    map.insert("modal.signal_title", "Sinyal Gönder");
    map.insert("modal.signal_target", "Hedef: {} (PID {})");
    map.insert(
        "modal.signal_help",
        "Sinyal seçin (↑↓: Gezin | Enter: Gönder | Esc: İptal):",
    );
    map.insert("modal.service_title", "[*] Hizmeti {}");
    map.insert(
        "modal.service_confirm",
        "'{}' hizmeti {} işlemi uygulansın mı?\\n\\ny: Evet  |  n/Esc: İptal",
    );
    map.insert("modal.container_title", "[*] Konteyneri {}");
    map.insert(
        "modal.container_confirm",
        "'{}' ({}) konteyneri {} işlemi uygulansın mı?\\n\\ny: Onayla  |  n/Esc: İptal",
    );
    map.insert(
        "modal.container_logs_title",
        "Konteyner Günlükleri: {} [{}] (Esc: Kapat)",
    );
    map.insert("modal.status_title", "Durum: {} (Esc: Kapat)");
    map.insert("modal.log_details_title", "Günlük Kaydı Ayrıntıları");
    map.insert(
        "modal.grub_warning",
        "[*] UYARI: Bekleyen Sistem Yapılandırma Değişiklikleri",
    );
    map.insert("modal.grub_desc1", "Değişiklikleri doğrudan sistem dosyalarına yazmak ve önyükleyici yapılandırmasını yeniden derlemek üzeresiniz.");
    map.insert(
        "modal.grub_desc2",
        "Lütfen aşağıdaki önerilen parametre dönüşümlerini gözden geçirin:",
    );
    map.insert("modal.grub_pending", "Bekleyen Dönüşümler:");
    map.insert("modal.grub_no_changes", "  (Değişiklik algılanmadı)");
    map.insert(
        "modal.grub_confirm_q",
        "Bu değişiklikleri yazmak ve GRUB'ı yeniden oluşturmak istediğinizden emin misiniz?",
    );
    map.insert("modal.grub_yes", "[y] Evet, Uygula ve Oluştur");
    map.insert("modal.grub_cancel", "[n/Esc] İptal");
    map.insert(
        "modal.grub_root_required",
        "Bu değişiklikleri uygulamak için Root/Sudo yetkileri gereklidir.",
    );
    map.insert("modal.grub_close", "[Esc] Kapat");
    map.insert(
        "modal.grub_title",
        "Önyükleyiciyi Yeniden Oluştur ve Güncelle (GRUB)",
    );
    map.insert("modal.config_current", "Geçerli Değer:");
    map.insert("modal.config_new", "Yeni Değer:");
    map.insert("modal.config_confirm", "[Enter/Y] Onayla");
    map.insert("modal.config_cancel", "[Esc/N] İptal");
    map.insert("modal.close_hint", "[Enter / Esc] Kapat");
    map.insert("modal.read_only", "(Salt Okunur)");
    map.insert("dashboard.cpu_history", "CPU Geçmişi (60sn)");
    map.insert("dashboard.mem_history", "Bellek Geçmişi (60sn)");
    map.insert("dashboard.top_processes", "En Çok Kaynak Kullanan İşlemler");
    map.insert("dashboard.storage", "Depolama");
    map.insert("overview.status", "Durum");
    map.insert("overview.load", "Yük");
    map.insert("overview.eff", "Verim");
    map.insert("overview.free", "BOŞ");
    map.insert("overview.up", "Çalışma");
    map.insert("overview.procs", "İşlem");
    map.insert("overview.reboot_required", "[YENİDEN BAŞLATMA GEREKLİ]");
    map.insert("overview.throttled", "KISITLANDI");
    map.insert("cpu.overview", "CPU Genel Bakış");
    map.insert("cpu.usage_history", "Kullanım Geçmişi (60sn)");
    map.insert("cpu.total_usage", "Toplam Kullanım");
    map.insert("cpu.frequency", "Frekans:");
    map.insert("cpu.bogomips", "BogoMIPS:");
    map.insert("cpu.l1_cache", "L1 Önbellek:");
    map.insert("cpu.l2_cache", "L2 Önbellek:");
    map.insert("cpu.l3_cache", "L3 Önbellek:");
    map.insert("cpu.virtualization", "Sanallaştırma:");
    map.insert("cpu.package", "Paket:");
    map.insert("cpu.avg_core", "Ort Çekirdek:");
    map.insert("cpu.max_core", "Maks Çekirdek:");
    map.insert("cpu.load_avg", "Ortalama Yük:");
    map.insert("cpu.uptime", "Çalışma Süresi:");
    map.insert("cpu.numa_locality", "NUMA ve Bellek Yerelliği");
    map.insert("cpu.numa_arch", "NUMA Mimarisi");
    map.insert("cpu.smp_mode", "SMP / Tekdüze Bellek");
    map.insert("cpu.locality", "Yerellik");
    map.insert("cpu.hits", "İsabet:");
    map.insert("cpu.cache", "Önbellek:");
    map.insert("cpu.free", "Boş:");
    map.insert("cpu.detailed_cores", "Ayrıntılı Çekirdek Kullanımı");
    map.insert("cpu.scroll_hint", "Kaydırmak için ↑↓");
    map.insert("cpu.idle", "Boşta");
    map.insert("cpu.normal", "Normal");
    map.insert("cpu.heavy_load", "Ağır Yük");
    map.insert("memory.metric", "Metrik");
    map.insert("memory.value", "Değer");
    map.insert("memory.total_mem", "Toplam Bellek");
    map.insert("memory.used_mem", "Kullanılan Bellek");
    map.insert("memory.cached_buffers", "Önbellek / Arabellek");
    map.insert("memory.free_available", "Boş / Kullanılabilir");
    map.insert("memory.type", "Tür");
    map.insert("memory.generation", "Nesil");
    map.insert("memory.speed", "Hız");
    map.insert("memory.temperature", "Sıcaklık");
    map.insert("memory.unknown", "Bilinmiyor");
    map.insert("disks.title", "Disk Kullanımı ve Dosya Sistemleri");
    map.insert("disks.mount", "Bağlama");
    map.insert("disks.device", "Aygıt");
    map.insert("disks.fs", "DS");
    map.insert("disks.total", "Toplam");
    map.insert("disks.used", "Kullanılan");
    map.insert("disks.free", "Boş");
    map.insert("disks.use_pct", "Kul%");
    map.insert("disks.inodes", "Inodelar (K/T)");
    map.insert("disks.ino_pct", "Ino%");
    map.insert("disks.read_rate", "Okuma");
    map.insert("disks.write_rate", "Yazma");
    map.insert("disks.temp", "Sıcaklık");
    map.insert("disks.health", "Sağlık");
    map.insert("disks.cycles", "Döngü");
    map.insert("disks.type", "Tür");
    map.insert("disks.mount_options", "Bağlama Seçenekleri");
    map.insert("network.iface", "Arayüz");
    map.insert("network.status", "Durum");
    map.insert("network.down_rate", "İndirme/sn");
    map.insert("network.up_rate", "Yükleme/sn");
    map.insert("network.total_down", "Toplam İndirme");
    map.insert("network.total_up", "Toplam Yükleme");
    map.insert("network.packets", "Paketler Alınan/İletilen");
    map.insert("network.active_sockets", "Etkin Soketler ve Bağlantılar");
    map.insert("network.proto", "Proto");
    map.insert("network.local_addr", "Yerel Adres");
    map.insert("network.remote_addr", "Uzak Adres");
    map.insert("network.state", "Durum");
    map.insert("network.pid_prog", "PID/Program");
    map.insert("network.inode", "Inode");
    map.insert("gpu.util_history", "Kullanım Geçmişi");
    map.insert("gpu.mem_history", "Bellek Kullanım Geçmişi");
    map.insert("gpu.utilization", "Kullanım");
    map.insert("gpu.mem_usage", "Bellek Kullanımı:");
    map.insert("gpu.core_clock", "Çekirdek Saati:");
    map.insert("gpu.mem_engine", "Bellek Motoru:");
    map.insert("gpu.mem_clock", "Bellek Saati:");
    map.insert("gpu.power_draw_lim", "Güç (Tüketim/Limit):");
    map.insert("gpu.pcie_link", "PCIe Bağlantısı:");
    map.insert("gpu.throttling", "Kısıtlama:");
    map.insert("gpu.fan_speed", "Fan Hızı:");
    map.insert("gpu.driver", "Sürücü:");
    map.insert("gpu.brand", "Marka:");
    map.insert("gpu.vram_temp", "VRAM Sıcaklığı:");
    map.insert("gpu.junction_temp", "Jonksiyon Sıcaklığı:");
    map.insert("gpu.pstate", "P-Durum / Profil:");
    map.insert("gpu.enc_dec", "Kod / Çöz:");
    map.insert("gpu.voltage", "Çekirdek Voltajı:");
    map.insert("gpu.shared_mem", "Paylaşılan / GTT:");
    map.insert("gpu.processes", "GPU İşlemleri");
    map.insert("gpu.proc_type", "Tür");
    map.insert("gpu.suspended", "Askıda (D3cold)");
    map.insert(
        "help.gpu",
        "q: Çıkış | Tab/1-9: Gezin | Sol/Sağ: GPU Değiştir | p: Duraklat | t: Tema",
    );
    map.insert("services.subtab_services", "1: Systemd Hizmetleri ({})");
    map.insert("services.subtab_timers", "2: Systemd Zamanlayıcıları ({})");
    map.insert(
        "services.subtab_title",
        "Hizmetler ve Zamanlayıcılar [←/→: Sekme Değiştir]",
    );
    map.insert("timers.title", "Zamanlanmış Systemd Zamanlayıcıları");
    map.insert("timers.unit", "Birim");
    map.insert("timers.next", "Sonraki Çalıştırma");
    map.insert("timers.left", "Kalan Süre");
    map.insert("timers.last", "Son Çalıştırma");
    map.insert("timers.passed", "Geçen Süre");
    map.insert("timers.activates", "Tetiklenen Hizmet");
    map.insert(
        "timers.none",
        "Etkin systemd zamanlayıcısı yok veya systemctl kullanılamıyor.",
    );
    map.insert("timers.loading", "Systemd zamanlayıcıları yükleniyor...");
    map.insert("containers.title_with_controls", "Konteynerler ({}) [s: Başlat | x: Durdur | r: Yeniden Başlat | p: Duraklat | Enter: Günlükler]");
    map.insert("containers.id", "Kimlik");
    map.insert("containers.image", "İmaj");
    map.insert("containers.ports", "Portlar");
    map.insert("containers.net_down", "Ağ ↓/sn");
    map.insert("containers.net_up", "Ağ ↑/sn");
    map.insert("containers.disk_r", "Disk O/sn");
    map.insert("containers.disk_w", "Disk Y/sn");
    map.insert("sensors.sensor", "Sensör");
    map.insert("sensors.value", "Değer");
    map.insert("sensors.max_seen", "Görülen Maks");
    map.insert("sensors.limit", "Limit");
    map.insert("sensors.temperatures", "Sıcaklıklar");
    map.insert("sensors.fan_speeds", "Fan Hızları");
    map.insert("sensors.voltages", "Voltajlar");
    map.insert("sensors.power_section", "Güç");
    map.insert("sensors.current_section", "Akım");
    map.insert("sensors.other_section", "Diğer");
    map.insert("power.title", "Güç Kaynağı ve Pil ({})");
    map.insert(
        "power.ac_cpu",
        "AC Adaptörü: {}  |  CPU Frekans Yöneticisi: {}",
    );
    map.insert("system.sessions_title", "Etkin Kullanıcı Oturumları ({})");
    map.insert("system.user", "Kullanıcı");
    map.insert("system.line", "Hat / TTY");
    map.insert("system.login_time", "Giriş Saati");
    map.insert("system.host", "Uzak Ana Bilgisayar");
    map.insert("system.no_sessions", "Etkin kullanıcı oturumu bulunamadı");
    map.insert(
        "system.loading_sessions",
        "Kullanıcı oturumları yükleniyor...",
    );
    map.insert(
        "system.procs_summary",
        "İşlem Özeti: {} Çalışan | {} Uyuyan | {} Zombi | {} Diğer | Toplam: {}{}",
    );
    map.insert(
        "system.reboot_yes",
        " | Yeniden Başlatma Gerekli: [EVET - Bekleyen sistem yeniden başlatması]",
    );
    map.insert(
        "system.reboot_no",
        " | Yeniden Başlatma Gerekli: [HAYIR - Temiz]",
    );
    map.insert("logs.filter_title", "Günlük Filtresi");
    map.insert("logs.boot_title", "Önyükleme Seçimi");
    map.insert("logs.press_to_filter", "Filtrelemek için / basın");
    map.insert("logs.filter_label", "Filtre: {}");
    map.insert("logs.no_boot", "Önyükleme bilgisi yok");
    map.insert("proc_detail.overview", "1: Genel Bakış");
    map.insert("proc_detail.fds", "2: Açık Dosyalar ({})");
    map.insert("proc_detail.threads", "3: İş Parçacıkları ({})");
    map.insert("proc_detail.environ", "4: Ortam Değişkenleri ({})");
    map.insert(
        "proc_detail.title",
        "İşlem: {} [PID: {}] (Geri dönmek için Esc)",
    );
    map.insert(
        "proc_detail.nav_hint",
        "[Tab / 1-4 / ←/→] Görünüm Değiştir | [↑/↓/PgUp/PgDn] Kaydır",
    );
    map.insert(
        "proc_detail.showing",
        "{}-{} / {} Gösteriliyor | [↑/↓/PgUp/PgDn/Home/End] Kaydır",
    );
    map.insert("proc_detail.core_usage", "CPU Çekirdek Kullanımı");
    map.insert(
        "proc_detail.open_fds_title",
        "Açık Dosya Tanımlayıcıları (Toplam: {}, Soketler: {}, Borular: {})",
    );
    map.insert("proc_detail.threads_title", "İşlem İş Parçacıkları ({})");
    map.insert("proc_detail.environ_title", "Ortam Değişkenleri ({})");
    map.insert("proc_detail.header_fd", "FD");
    map.insert("proc_detail.header_type", "TÜR");
    map.insert("proc_detail.header_target", "HEDEF / YOL / KAYNAK");
    map.insert("proc_detail.header_tid", "TID");
    map.insert("proc_detail.header_comm", "İŞ PARÇACIĞI ADI / COMM");
    map.insert("proc_detail.header_status", "DURUM");
    map.insert("proc_detail.header_var", "DEĞİŞKEN");
    map.insert("proc_detail.header_val", "DEĞER");
    map.insert(
        "proc_detail.fds_sockets",
        "Dosya Tanımlayıcıları ve Soketler:",
    );
    map.insert("proc_detail.total_fds", "Toplam Açık FD:");
    map.insert("proc_detail.active_sockets", "Etkin Soketler:");
    map.insert("proc_detail.active_pipes", "Etkin Borular:");
    map.insert("proc_detail.fds_preview", "Açık FD Önizlemesi:");
    map.insert("proc_detail.none_or_denied", "(Yok veya erişim engellendi)");
    map.insert(
        "proc_detail.more_fds",
        "... ve {} tane daha (Tümünü görmek için '2' basın)",
    );
    map.insert(
        "proc_detail.threads_preview",
        "İş Parçacıkları ({}) Önizlemesi:",
    );
    map.insert(
        "proc_detail.single_thread",
        "Tek iş parçacığı / çekirdek görevi",
    );
    map.insert(
        "proc_detail.more_threads",
        "... ve {} tane daha (Tümünü görmek için '3' basın)",
    );
    map.insert("proc_detail.command", "Komut:");
    map.insert("proc_detail.environ_preview", "Ortam ({} değişken):");
    map.insert(
        "proc_detail.more_environ",
        "... ve {} tane daha (Tümünü görmek için '4' basın)",
    );
    map.insert("proc_detail.nice_priority", "Nice / Öncelik:");
    map.insert("proc_detail.parent_pid", "Üst PID:");
    map.insert("proc_detail.started", "Başlatıldı:");
    map.insert("proc_detail.cpu_usage", "CPU Kullanımı:");
    map.insert("proc_detail.mem_rss", "Bellek (RSS):");
    map.insert("proc_detail.mem_vms", "Bellek (VMS):");
    map.insert("proc_detail.disk_read", "Disk Okuma:");
    map.insert("proc_detail.disk_write", "Yazma:");
    map.insert("proc_detail.cwd", "Çalışma Dizini:");
    map.insert("config.header_key", "Ayar");
    map.insert("config.header_value", "Değer");
    map.insert("config.header_desc", "Açıklama");
    map.insert(
        "help.cpu_scroll",
        "↑↓/PgUp/PgDn: Çekirdekleri Kaydır | Çıkış: q",
    );
    map.insert(
        "help.timers_scroll",
        "←/→: Sekme Değiştir | ↑↓/PgUp/PgDn: Zamanlayıcıları Kaydır | Çıkış: q",
    );
    map.insert("help.settings_badge", "F2: Ayarlar");
    map.insert("sig.term", "Düzgün sonlandırma isteği");
    map.insert("sig.kill", "Hemen zorla sonlandır (yakalanamaz)");
    map.insert("sig.hup", "Kapat / servis yapılandırmasını yeniden yükle");
    map.insert("sig.stop", "Yürütmeyi duraklat (işlemi dondur)");
    map.insert("sig.cont", "Duraklatılan yürütmeyi sürdür");
    map.insert("sig.int", "Terminal kesmesi (Ctrl+C)");
    map.insert("palette.title", "Komut Paleti");
    map.insert("palette.hint", "↑↓: Seç | Enter: Çalıştır | Esc: Kapat");
    map.insert("palette.empty", "Eşleşen komut yok");
    map.insert("help_overlay.title", "Tuş Atamaları ve Yardım");
    map.insert("help_overlay.hint", "↑↓/PgUp/PgDn: Kaydır | ?/Esc: Kapat");
    map.insert("settings.transparent_bg", "Saydam Arka Plan");
    map.insert("settings.compact_mode", "Kompakt Görünüm Modu");
    map.insert("settings.dry_run", "Deneme Modu (Dry-Run)");
    map.insert("dashboard.pinned", "Sabitlenenler");
    map.insert("proc_detail.history_cpu", "CPU Geçmişi");
    map.insert("proc_detail.history_rss", "RSS Geçmişi");
    map.insert("proc_detail.history_io", "G/Ç Geçmişi");
    map.insert("ui.too_small", "Terminal çok küçük: {}x{} (min 40x12)");
    map.insert("alerts.banner_prefix", "{} uyarı:");
    map.insert("alerts.banner_hint", "[A: Geçmiş | x: Gizle]");
    map.insert("alerts.modal_title", "Uyarılar ve Anomali Geçmişi");
    map.insert(
        "alerts.modal_hint",
        "↑↓/PgUp/PgDn: Kaydır | c: Temizle | A/Esc: Kapat",
    );
    map.insert("alerts.empty", "Kayıtlı uyarı yok.");
    map.insert("alerts.section_active", "Aktif Uyarılar");
    map.insert("alerts.section_history", "Geçmiş");
    map.insert("alerts.section_anomalies", "Süreç Anomalileri");
    map.insert("alerts.section_leaks", "Bellek Sızıntısı Şüphelileri");
    map.insert("alerts.section_disk_eta", "Disk Dolum Tahminleri");
    map.insert("alerts.section_oom", "OOM-Kill Olayları");
    map
}
