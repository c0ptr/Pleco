class Pleco < Formula
  desc "Terminal cleaner TUI for macOS and Linux"
  homepage "https://github.com/c0ptr/Pleco"
  url "https://github.com/c0ptr/Pleco/archive/refs/tags/v0.2.0.tar.gz"
  sha256 "1f3afa7971236205401820d2f98a2da7725bd5df452c7e73b6b3f2e7c586c3b4"
  license "GPL-3.0-only"

  depends_on "rust" => :build

  def install
    system "cargo", "install", *std_cargo_args
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/pleco --version")
  end
end
