class Cortexgate < Formula
  desc "Manage local Cortex tools and verify signed distributions"
  homepage "https://github.com/SynthGates/CortexGate"
  url "https://github.com/SynthGates/CortexGate/releases/download/v8.0.0/macos-arm64-cortexgate"
  version "8.0.0"
  sha256 "957cbca029379327e5635c5084f2cf45199caf6b8dd0539a4673617bbee7fce5"
  license "Apache-2.0"

  depends_on arch: :arm64
  depends_on :macos

  def install
    bin.install "macos-arm64-cortexgate" => "cortexgate"
  end

  test do
    assert_match version.to_s, shell_output("#{bin}/cortexgate --version")
  end
end
