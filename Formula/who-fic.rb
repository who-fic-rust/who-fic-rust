class WhoFic < Formula
  desc "Command-line interface for the WHO Family of International Classifications"
  homepage "https://github.com/who-fic-rust/who-fic-rust"
  url "https://github.com/who-fic-rust/who-fic-rust.git", tag: "who-fic-cli-v0.1.0"
  license any_of: [
    "MIT",
    "Apache-2.0",
    "BSD-3-Clause",
    "GPL-2.0-only",
    "GPL-3.0-only",
    "OGL-UK-3.0",
    "CC-BY-SA-4.0",
  ]
  head "https://github.com/who-fic-rust/who-fic-rust.git", branch: "main"

  depends_on "rust" => :build

  def install
    system "cargo", "install", *std_cargo_args(path: "who-fic-cli")
  end

  test do
    output = shell_output("#{bin}/who-fic fake --kind icd10 --count 2 --seed 1")
    assert_equal 3, output.lines.count
    assert_match "kind\tcode\ttitle", output
  end
end
