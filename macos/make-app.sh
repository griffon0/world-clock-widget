#!/bin/bash
# WorldClock.app 번들 생성. 인자 universal 이면 Intel+Apple Silicon 통합 바이너리
set -e
cd "$(dirname "$0")/.."
APP=target/WorldClock.app
rm -rf "$APP"; mkdir -p "$APP/Contents/MacOS"
if [ "$1" = "universal" ]; then
  lipo -create -output "$APP/Contents/MacOS/world-clock-widget" \
    target/aarch64-apple-darwin/release/world-clock-widget \
    target/x86_64-apple-darwin/release/world-clock-widget
else
  cargo build --release
  cp target/release/world-clock-widget "$APP/Contents/MacOS/"
fi
cp macos/Info.plist "$APP/Contents/"
codesign --force --deep -s - "$APP" || true
(cd target && rm -f WorldClock.app.zip && ditto -c -k --keepParent WorldClock.app WorldClock.app.zip)
echo "완료: $APP"
