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

failed=0
for pair in "$@"; do
  abi="${pair%%:*}"
  dart_abi="${pair##*:}"
  echo "== $abi"
  adb uninstall "$package" >/dev/null 2>&1 || true
  adb install "$directory/app-$abi-release.apk"
  adb shell dumpsys package "$package" | grep -m1 primaryCpuAbi || true
  if [ "$page_size" = '16384' ]; then
    # Android 16 runs misaligned libraries in a compatibility mode, which would
    # hide that they do not support 16 KiB pages.
    compat="$(adb shell dumpsys package "$package" | grep -m1 -o 'pageSizeCompat=[0-9]*' || true)"
    if [ "$compat" != 'pageSizeCompat=0' ]; then
      echo "expected pageSizeCompat=0, got '${compat:-nothing}'"
      failed=1
    fi
  fi
  # Clearing logcat can fail silently, so read only what follows this launch.
  since="$(adb shell "date '+%m-%d %H:%M:%S.000'" | tr -d '\r')"
  adb shell am start -W -n "$package/.MainActivity" || true
  line=''
  gone=0
  for _ in $(seq 60); do
    line="$(adb logcat -d -T "$since" | grep -m1 -o 'FATOORA_PROOF .*' | tr -d '\r' || true)"
    [ -z "$line" ] || break
    # `pidof` fails once the process is gone, but the log can lag behind it.
    if [ -z "$(adb shell pidof "$package" | tr -d '\r')" ]; then
      gone=$((gone + 1))
      [ "$gone" -lt 5 ] || break
    else
      gone=0
    fi
    sleep 1
  done
  adb logcat -d -T "$since" | grep -m1 -o 'FATOORA_START .*' || echo 'crashed or hung before reaching Dart code'
  if [ -z "$line" ] && [ "$gone" -ge 5 ]; then
    line='the app process died without a result'
  fi
  echo "${line:-no result within 60 s}"
  # The app reports the ABI it really runs as, so a fallback cannot pass.
  case "$line" in
    "FATOORA_PROOF PASS abi=$dart_abi "*) ;;
    *) failed=1
      # Android 11 and later record why a process ended.
      adb shell dumpsys activity exit-info "$package" | head -40 || true
      adb logcat -d -b crash -T "$since" | tail -40; adb logcat -d -T "$since" | grep -iE 'flutter|dlopen|fatoora|linker|libc  |DEBUG|tombstone|translation|berberis|lowmemory|lmkd|Zygote' | tail -60 || true ;;
  esac
done
exit "$failed"
