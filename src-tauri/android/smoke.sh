#!/usr/bin/env bash
set -euo pipefail

app=com.aumbry.app
if [[ "$SIGN_MODE" == debug-preview ]]; then app+=.test; fi

adb install dist-apk/*-x86_64-*.apk
adb shell svc wifi disable
adb shell svc data disable
adb logcat -c
adb shell am start -W -n "$app/com.aumbry.app.MainActivity"

for attempt in {1..12}; do
  if adb shell pidof "$app" >/dev/null &&
     adb shell uiautomator dump /sdcard/zenvellia-ui.xml >/dev/null &&
     adb shell cat /sdcard/zenvellia-ui.xml | grep -Fi 'Explore the demo' >/dev/null; then
    exit 0
  fi
  sleep 2
done

adb logcat -d -t 150
echo "Welcome screen did not load offline."
exit 1
