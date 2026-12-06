class Pleco < Formula
  desc "Terminal cleaner TUI for macOS and Linux"
  homepage "https://github.com/c0ptr/Pleco"
  url "https://github.com/c0ptr/Pleco/archive/refs/tags/v0.1.0.tar.gz"
  sha256 "56e287e38e87debf351771d7c047183be11546d5a7969fef1ec51d10e97f048a"
  license "GPL-3.0-only"

  depends_on "rust" => :build

  def install
    system "cargo", "install", *std_cargo_args
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/pleco --version")
  end
end
