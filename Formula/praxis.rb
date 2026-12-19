class Praxis < Formula
  desc "Log of signed claims, proved by machines"
  homepage "https://github.com/sunyang713/praxis"
  url "https://github.com/sunyang713/praxis/archive/refs/tags/0.0.0.tar.gz"
  sha256 "b48e69260f05db6281049d8bd6bad7e81db3bd880178340058936f1b73040375"
  license "AGPL-3.0-only"
  head "https://github.com/sunyang713/praxis.git", branch: "master"

  depends_on "cmake" => :build
  depends_on "rustup" => :build

  def install
    ENV.prepend_path "PATH", Formula["rustup"].bin
    system "rustup", "toolchain", "install"
    system "make", "install", "prefix=#{prefix}"
  end

  test do
    assert_match "usage: praxis tui", shell_output("#{bin}/praxis 2>&1", 1)
    assert_path_exists libexec/"praxis/git-entails"
    assert_path_exists libexec/"praxis/smt-decides"
  end
end
