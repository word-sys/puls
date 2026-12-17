use super::procfs::*;
use super::unix_http::*;

const PROC_STAT: &str = include_str!("../../tests/fixtures/proc_stat.txt");
const MEMINFO: &str = include_str!("../../tests/fixtures/meminfo.txt");
const MOUNTS: &str = include_str!("../../tests/fixtures/mounts.txt");
const NET_DEV: &str = include_str!("../../tests/fixtures/net_dev.txt");
const PSI_CPU: &str = include_str!("../../tests/fixtures/psi_cpu.txt");
const CGROUP: &str = include_str!("../../tests/fixtures/cgroup.txt");
const LOADAVG: &str = include_str!("../../tests/fixtures/loadavg.txt");
const UPTIME: &str = include_str!("../../tests/fixtures/uptime.txt");
const OS_RELEASE: &str = include_str!("../../tests/fixtures/os_release.txt");

struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0 >> 33
    }
}

fn garbage(seed: u64, len: usize) -> String {
    let alphabet: Vec<char> = "0123456789 \n\t:=()[]{}\"\\/-.,%abcXYZ\u{e9}\u{4e2d}\u{1f600}"
        .chars()
        .collect();
    let mut rng = Lcg(seed);
    (0..len)
        .map(|_| alphabet[(rng.next() as usize) % alphabet.len()])
        .collect()
}

fn truncations(s: &str) -> Vec<String> {
    let chars: Vec<char> = s.chars().collect();
    (0..=chars.len())
        .map(|n| chars[..n].iter().collect())
        .collect()
}

fn run_all_text_parsers(input: &str) {
    let _ = parse_proc_stat(input);
    let _ = parse_meminfo(input);
    let _ = parse_load_average(input);
    let _ = parse_uptime(input);
    let _ = parse_os_release(input);
    let _ = parse_cpuinfo(input);
    let _ = parse_mounts(input);
    let _ = parse_net_dev(input);
    let _ = parse_proc_net_wireless(input);
    let _ = parse_proc_pid_stat(input, 4096);
    let _ = parse_smaps_rollup(input);
    let _ = parse_cgroup_unit(input);
    let _ = parse_psi_file(input);
    let _ = parse_diskstats(input);
}

#[test]
fn proc_stat_fixture() {
    let (global, cores, btime) = parse_proc_stat(PROC_STAT);
    assert_eq!(cores.len(), 2);
    assert_eq!(btime, 1700000000);
    assert!(global.total() > 0);
}

#[test]
fn meminfo_fixture() {
    let m = parse_meminfo(MEMINFO);
    assert_eq!(m.total, 16384000 * 1024);
    assert_eq!(m.available, 8192000 * 1024);
    assert_eq!(m.swap_used(), 1024000 * 1024);
}

#[test]
fn mounts_fixture() {
    let mounts = parse_mounts(MOUNTS);
    assert!(mounts
        .iter()
        .any(|m| m.mount_point == "/" && m.fs_type == "ext4"));
    assert!(mounts.iter().any(|m| m.mount_point == "/mnt/my disk"));
    assert!(!mounts.iter().any(|m| m.fs_type == "proc"));
}

#[test]
fn net_dev_fixture() {
    let devs = parse_net_dev(NET_DEV);
    let eth = devs.iter().find(|d| d.name == "eth0").unwrap();
    assert_eq!(eth.rx_bytes, 9876543);
    assert_eq!(eth.tx_bytes, 5432100);
}

#[test]
fn psi_loadavg_uptime_os_cgroup_fixtures() {
    let psi = parse_psi_file(PSI_CPU);
    assert!((psi.some_avg10 - 1.5).abs() < 0.001);
    assert_eq!(psi.some_total_us, 123456);
    let load = parse_load_average(LOADAVG);
    assert!((load.0 - 0.85).abs() < 0.001);
    assert_eq!(parse_uptime(UPTIME), 12345);
    assert_eq!(
        parse_os_release(OS_RELEASE).as_deref(),
        Some("Debian GNU/Linux 12 (bookworm)")
    );
    assert_eq!(parse_cgroup_unit(CGROUP).as_deref(), Some("ssh.service"));
}

#[test]
fn text_parsers_survive_truncated_fixtures() {
    for fixture in [
        PROC_STAT, MEMINFO, MOUNTS, NET_DEV, PSI_CPU, CGROUP, LOADAVG, UPTIME, OS_RELEASE,
    ] {
        for t in truncations(fixture) {
            run_all_text_parsers(&t);
        }
    }
}

#[test]
fn text_parsers_survive_garbage() {
    for seed in 0..300u64 {
        run_all_text_parsers(&garbage(seed, (seed as usize % 200) + 1));
    }
    run_all_text_parsers("");
    run_all_text_parsers("\n\n\n");
    run_all_text_parsers("cpu");
    run_all_text_parsers("cpu\u{e9}x 1 2 3");
}

#[test]
fn json_parser_survives_garbage_and_truncation() {
    let valid = r#"{"a":[1,2.5,-3e2,true,false,null,"x\u00e9\n"],"b":{"c":"d"}}"#;
    assert!(JsonValue::parse(valid).is_ok());
    for t in truncations(valid) {
        let _ = JsonValue::parse(&t);
    }
    for seed in 0..500u64 {
        let _ = JsonValue::parse(&garbage(seed, (seed as usize % 120) + 1));
    }
    let ok = "[".repeat(50) + &"]".repeat(50);
    assert!(JsonValue::parse(&ok).is_ok());
    let deep = "[".repeat(100000) + &"]".repeat(100000);
    assert!(JsonValue::parse(&deep).is_err());
    let deep_obj = "{\"a\":".repeat(100000);
    assert!(JsonValue::parse(&deep_obj).is_err());
}

#[test]
fn http_helpers_survive_garbage_and_truncation() {
    let raw = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n5\r\nhello\r\n0\r\n\r\n";
    for n in 0..=raw.len() {
        let _ = parse_http_response(&raw[..n]);
        let _ = decode_chunked_body(&raw[..n]);
        let _ = decode_docker_log_payload(&raw[..n]);
    }
    for seed in 0..300u64 {
        let g = garbage(seed, (seed as usize % 150) + 1);
        let _ = parse_http_response(g.as_bytes());
        let _ = decode_chunked_body(g.as_bytes());
        let _ = decode_docker_log_payload(g.as_bytes());
    }
    let huge_len = b"ffffffffffffffff\r\nabc\r\n";
    let _ = decode_chunked_body(huge_len);
    let frame = [1u8, 0, 0, 0, 0xff, 0xff, 0xff, 0xff, b'x'];
    let _ = decode_docker_log_payload(&frame);
}
