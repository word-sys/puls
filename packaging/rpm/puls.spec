Name:           puls
Version:        0.11.0
Release:        1%{?dist}
Summary:        Zero-dependency unified Linux system monitor and administration tool

License:        GPL-3.0-only
URL:            https://github.com/word-sys/puls
Source0:        https://github.com/word-sys/puls/archive/refs/tags/v%{version}/%{name}-%{version}.tar.gz

BuildRequires:  cargo >= 1.88
BuildRequires:  rust >= 1.88

%description
PULS is a pure-Rust, zero-dependency terminal system monitor and administration
tool for Linux. It reads directly from /proc, /sys, DRM/NVML, systemd, and
container Unix sockets with zero external Rust crates.

%prep
%autosetup

%build
export PULS_MAN_OUT_DIR="%{_builddir}/man"
cargo build --release --locked

%check
cargo test --locked

%install
install -Dm755 target/release/puls %{buildroot}%{_bindir}/puls
install -Dm644 puls.desktop %{buildroot}%{_datadir}/applications/puls.desktop
install -Dm644 puls_icon.svg %{buildroot}%{_datadir}/icons/hicolor/scalable/apps/puls.svg
install -Dm644 %{_builddir}/man/puls.1 %{buildroot}%{_mandir}/man1/puls.1

install -d %{buildroot}%{_datadir}/bash-completion/completions
install -d %{buildroot}%{_datadir}/zsh/site-functions
install -d %{buildroot}%{_datadir}/fish/vendor_completions.d
%{buildroot}%{_bindir}/puls --completions bash > %{buildroot}%{_datadir}/bash-completion/completions/puls
%{buildroot}%{_bindir}/puls --completions zsh > %{buildroot}%{_datadir}/zsh/site-functions/_puls
%{buildroot}%{_bindir}/puls --completions fish > %{buildroot}%{_datadir}/fish/vendor_completions.d/puls.fish

%files
%license LICENSE
%doc README.md CHANGELOG.md
%{_bindir}/puls
%{_datadir}/applications/puls.desktop
%{_datadir}/icons/hicolor/scalable/apps/puls.svg
%{_mandir}/man1/puls.1*
%{_datadir}/bash-completion/completions/puls
%{_datadir}/zsh/site-functions/_puls
%{_datadir}/fish/vendor_completions.d/puls.fish

%changelog
* Sat Dec 26 2026 word-sys <baringuzeldemir@gmail.com> - 0.11.0-1
- Release v0.11.0 with terminal-native background, expanded GPU/system/cgroup telemetry, alerts, observability exports, safe administration, shell completions, and man page
