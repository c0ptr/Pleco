class Pleco < Formula
  desc "Terminal cleaner TUI for macOS and Linux"
  homepage "https://github.com/c0ptr/Pleco"
  url "https://github.com/c0ptr/Pleco/archive/refs/tags/v0.1.1.tar.gz"
  sha256 "d1a478235389f52a88d76b5c7136e4c66c31982151b305b6bc7c7094f8afa94d"
  license "GPL-3.0-only"

  depends_on "rust" => :build

  def install
    system "cargo", "install", *std_cargo_args
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/pleco --version")
  end
end
