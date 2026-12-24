#!/usr/bin/env sh
# Install and run release APKs of the Dart proof app on a booted emulator.
# Usage: run_dart_android_proof.sh <expected page size> <APK dir> <abi>:<Dart ABI>...
set -eu
page_size="$1"
directory="$2"
shift 2
package=com.fatoora.proof.fatoora_proof

echo "API $(adb shell getprop ro.build.version.sdk | tr -d '\r'), ABIs $(adb shell getprop ro.product.cpu.abilist | tr -d '\r')"
if [ "$page_size" = '16384' ]; then
  test "$(adb shell getconf PAGE_SIZE | tr -d '\r')" = '16384'
fi

# Runs one APK. Returns 0 if it passed, 1 if it failed, and 2 if the emulator's
# Android system broke or the app vanished without a recorded crash.
run_apk() {
  abi="$1"
  dart_abi="$2"
  adb uninstall "$package" >/dev/null 2>&1 || true
  adb install "$directory/app-$abi-release.apk" || return 2
  adb shell dumpsys package "$package" | grep -m1 primaryCpuAbi || true
  # Clearing logcat can fail silently, so read only what follows this launch.
  since="$(adb shell "date '+%m-%d %H:%M:%S.000'" | tr -d '\r')"
  adb shell am start -W -n "$package/.MainActivity" || true
  line=''
  gone=0
  for _ in $(seq 60); do
    line="$(adb logcat -d -T "$since" | grep -m1 -o 'FATOORA_PROOF .*' | tr -d '\r' || true)"
    [ -z "$line" ] || break
    # The log can lag behind the process, so wait a little after it is gone.
    if [ -z "$(adb shell pidof "$package" | tr -d '\r')" ]; then
      gone=$((gone + 1))
      [ "$gone" -lt 5 ] || break
    else
      gone=0
    fi
    sleep 1
  done
  adb logcat -d -T "$since" | grep -m1 -o 'FATOORA_START .*' || echo 'crashed or hung before reaching Dart code'
  # The app reports the ABI it really runs as, so a fallback cannot pass.
  case "$line" in
    "FATOORA_PROOF PASS abi=$dart_abi "*) echo "$line"; return 0 ;;
  esac
  crash="$(adb logcat -d -b crash -T "$since" | tail -40 || true)"
  # Android 11 and later record why a process ended.
  exit_info="$(adb shell dumpsys activity exit-info "$package" | head -40 || true)"
  echo "$exit_info"
  echo "$crash"
  adb logcat -d -T "$since" | grep -iE 'flutter|dlopen|fatoora|linker|libc  |DEBUG|tombstone|lowmemory|lmkd|Zygote' | tail -60 || true
  if [ -n "$line" ]; then
    echo "$line"
    return 1
  elif [ "$gone" -lt 5 ]; then
    echo 'no result within 60 s'
    return 1
  fi
  echo 'the app process ended without a result'
  if printf '%s\n%s\n' "$exit_info" "$crash" | grep -qE 'CRASH|ANR|Fatal signal|FATAL EXCEPTION'; then
    return 1
  fi
  return 2
}

# Waits until Android's services answer again after a restart.
wait_for_system() {
  for _ in $(seq 60); do
    if adb shell pm path android 2>/dev/null | grep -q '^package:' &&
      [ "$(adb shell getprop sys.boot_completed | tr -d '\r')" = '1' ]; then
      return 0
    fi
    sleep 2
  done
  echo 'the emulator did not recover'
  return 1
}

failed=0
for pair in "$@"; do
  echo "== ${pair%%:*}"
  status=0
  run_apk "${pair%%:*}" "${pair##*:}" || status=$?
  if [ "$status" -eq 2 ]; then
    # Emulator images sometimes lose their system services under load.
    echo "::warning::Retrying ${pair%%:*} once after an emulator failure"
    status=0
    wait_for_system && run_apk "${pair%%:*}" "${pair##*:}" || status=$?
  fi
  [ "$status" -eq 0 ] || failed=1
done
exit "$failed"
