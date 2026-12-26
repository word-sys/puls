{ lib
, stdenv
, fetchFromGitHub
, cargo
, rustc
, installShellFiles
}:

stdenv.mkDerivation rec {
  pname = "puls";
  version = "0.11.0";

  src = fetchFromGitHub {
    owner = "word-sys";
    repo = "puls";
    rev = "v${version}";
    hash = "sha256-AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=";
  };

  nativeBuildInputs = [
    cargo
    rustc
    installShellFiles
  ];

  buildPhase = ''
    runHook preBuild
    export PULS_MAN_OUT_DIR="$TMPDIR/man"
    cargo build --release --offline
    runHook postBuild
  '';

  checkPhase = ''
    runHook preCheck
    cargo test --offline
    runHook postCheck
  '';

  doCheck = true;

  installPhase = ''
    runHook preInstall
    install -Dm755 target/release/puls $out/bin/puls
    install -Dm644 puls.desktop $out/share/applications/puls.desktop
    install -Dm644 puls_icon.svg $out/share/icons/hicolor/scalable/apps/puls.svg
    installManPage $TMPDIR/man/puls.1
    installShellCompletion --cmd puls \
      --bash <($out/bin/puls --completions bash) \
      --zsh <($out/bin/puls --completions zsh) \
      --fish <($out/bin/puls --completions fish)
    runHook postInstall
  '';

  meta = with lib; {
    description = "Zero-dependency unified Linux system monitor and administration tool";
    homepage = "https://github.com/word-sys/puls";
    license = licenses.gpl3Only;
    platforms = platforms.linux;
    mainProgram = "puls";
  };
}
