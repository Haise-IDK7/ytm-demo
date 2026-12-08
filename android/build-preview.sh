#!/usr/bin/env bash
set -euo pipefail

# The GPL-3.0 Android port and its vendor tree are pinned so this build can be reproduced.
readonly source_url=https://github.com/Zyd93/enormeer-ytm-rs.git
readonly source_revision=b37bbba9952f3cd38e825e5b32a2088f443c6799
root=$(cd "$(dirname "$0")/.." && pwd)
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT

git -C "$work" init -q
git -C "$work" fetch -q --depth=1 "$source_url" "$source_revision"
git -C "$work" checkout -q --detach FETCH_HEAD
test "$(git -C "$work" rev-parse HEAD)" = "$source_revision"

cd "$work"
python3 - <<'PY'
from pathlib import Path

root = Path(".")
old_package = "io.github.zyd93.enormeer"
new_package = "io.github.haiseidk7.ytmdemo"
java_root = root / "android/java/io/github/zyd93/enormeer"
manifest = root / "android/AndroidManifest.xml"

# Keep optional crash reports on-device until the user opens Android's share sheet.
crash_report = java_root / "CrashReport.java"
report = crash_report.read_text()
start = report.index("    // ---- Sentry:")
end = report.index("    static void send(Activity a, String body)", start)
report = report[:start] + report[end:]
report = report.replace(
    "and goes to the developer's crash inbox (Sentry).",
    "and can be shared as a text file.",
).replace(
    '.setPositiveButton("Send report", (d, w) -> upload(a, body))\n'
    '                .setNeutralButton("Share instead", (d, w) -> send(a, body))',
    '.setPositiveButton("Share report", (d, w) -> send(a, body))',
)
assert "upload(a, body)" not in report and "sentry.io" not in report
crash_report.write_text(report)

for source in [
    manifest,
    root / "android/res/xml/shortcuts.xml",
    *java_root.glob("*.java"),
    *(root / "src/android").glob("*.rs"),
    root / "vendor/souvlaki/src/platform/android/mod.rs",
]:
    text = source.read_text()
    for separator in (".", "/", "_"):
        text = text.replace(
            old_package.replace(".", separator),
            new_package.replace(".", separator),
        )
    source.write_text(text)

updater = java_root / "Updater.java"
updater.write_text(updater.read_text().replace(
    "https://api.github.com/repos/Zyd93/enormeer-ytm-rs/releases/latest",
    "https://api.github.com/repos/Haise-IDK7/ytm-demo/releases/latest",
))
manifest.write_text(manifest.read_text().replace(
    'android:label="Enormeer"', 'android:label="YTM Demo"'
))
PY

bash android/build.sh
mkdir -p "$root/android/out"
cp android/out/enormeer-ytm-rs.apk "$root/android/out/ytm-demo-android.apk"
