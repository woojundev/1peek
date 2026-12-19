# Template for woojundev/homebrew-tap Casks/1peek.rb.
# The release workflow fills in version and sha256 when a release is published.
cask "1peek" do
  version "0.1.0"
  sha256 "0000000000000000000000000000000000000000000000000000000000000000"

  url "https://github.com/woojundev/1peek/releases/download/v#{version}/1Peek_#{version}_universal.dmg"
  name "1Peek"
  desc "Read KakaoTalk messages without clearing the unread count"
  homepage "https://github.com/woojundev/1peek"

  auto_updates true
  depends_on macos: ">= :ventura"

  app "1Peek.app"

  zap trash: [
    "~/Library/Application Support/dev.woojun.onepeek",
    "~/Library/Caches/dev.woojun.onepeek",
    "~/Library/LaunchAgents/1Peek.plist",
    "~/Library/Saved Application State/dev.woojun.onepeek.savedState",
    "~/Library/WebKit/dev.woojun.onepeek",
  ]
end
