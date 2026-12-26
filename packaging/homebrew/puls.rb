class Puls < Formula
  desc "Zero-dependency unified Linux system monitor and administration tool"
  homepage "https://github.com/word-sys/puls"
  url "https://github.com/word-sys/puls/archive/refs/tags/v0.11.0.tar.gz"
  license "GPL-3.0-only"

  depends_on :linux
  depends_on "rust" => :build

  def install
    ENV["PULS_MAN_OUT_DIR"] = buildpath/"man"
    system "cargo", "build", "--release", "--locked"
    bin.install "target/release/puls"
    man1.install buildpath/"man/puls.1"
    generate_completions_from_executable(bin/"puls", "--completions")
  end

  test do
    assert_match "puls v#{version}", shell_output("#{bin}/puls --help")
    assert_match "complete -F _puls puls", shell_output("#{bin}/puls --completions bash")
  end
end
