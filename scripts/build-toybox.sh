#!/usr/bin/env bash
# Builds toybox (0BSD licence, https://landley.net/toybox/license.html) for
# Android arm64 as libtoybox.so, for the ARA Terminal. The source tarball is
# pinned by SHA-256. Only a fixed set of commands is compiled in: no shell,
# no network tools, no tar/patch/ln/xargs.
#
# usage: build-toybox.sh <out-jniLibs-dir>
#   env ANDROID_NDK_HOME  NDK root (CI: $ANDROID_HOME/ndk/<version>)
#   env TOYBOX_CC         override the C compiler (host test builds only)
#   env TOYBOX_OUT_NAME   override the output file name (default libtoybox.so)
set -euo pipefail

OUT="${1:?usage: build-toybox.sh <out-jniLibs-dir>}"
VERSION=0.8.12
SHA256=ad88a921133ae2231d9f2df875ec0bd42af4429145caea7d7db9e02208a6fd2e
URL="https://landley.net/toybox/downloads/toybox-${VERSION}.tar.gz"
API=26

# Commands compiled in. Keep in step with READ_COMMANDS / WRITE_COMMANDS in
# core/crates/ara-tools/src/native_terminal.rs.
CMDS="LS CAT HEAD TAIL WC GREP SED FIND SORT UNIQ CUT TR TEE_ NL REV TAC COMM PASTE EXPAND DIFF STAT DU FILE STRINGS OD BASENAME DIRNAME MD5SUM SHA256SUM ZCAT GZIP DATE ECHO PRINTF TEST TRUE FALSE MKDIR RMDIR RM CP MV TOUCH CHMOD"
CMDS="${CMDS/TEE_ /}"

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
cd "$work"
curl -fsSL --retry 3 -o toybox.tgz "$URL"
echo "$SHA256  toybox.tgz" | sha256sum -c -
tar xzf toybox.tgz
cd "toybox-${VERSION}"
# getentropy() is missing from the NDK headers below API 28 (our minSdk is 26).
# Skip that branch: toybox then reads /dev/urandom, which is what it falls back to anyway.
sed -i 's|^#if __has_include(<sys/random.h>)|#if 0|' lib/portability.c

if [ -n "${TOYBOX_CC:-}" ]; then
  CC="$TOYBOX_CC"; STRIP_BIN="${STRIP:-strip}"
else
  : "${ANDROID_NDK_HOME:?set ANDROID_NDK_HOME}"
  tc="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin"
  CC="$tc/aarch64-linux-android${API}-clang"
  STRIP_BIN="$tc/llvm-strip"
fi

make allnoconfig >/dev/null
for c in $CMDS; do
  grep -q "^# CONFIG_${c} is not set" .config || { echo "toybox ${VERSION} has no CONFIG_${c}"; exit 1; }
  sed -i "s/^# CONFIG_${c} is not set/CONFIG_${c}=y/" .config
done
make oldconfig </dev/null >/dev/null

# 16 KB page size alignment keeps the binary valid on Android 15 devices
# that use 16 KB pages.
make -j"$(nproc)" CC="$CC" STRIP="$STRIP_BIN" HOSTCC=cc \
  LDFLAGS="-Wl,-z,max-page-size=16384" >/dev/null

mkdir -p "$OUT/arm64-v8a"
cp toybox "$OUT/arm64-v8a/${TOYBOX_OUT_NAME:-libtoybox.so}"
chmod 755 "$OUT/arm64-v8a/${TOYBOX_OUT_NAME:-libtoybox.so}"
echo "built toybox ${VERSION}: $(wc -c <"$OUT/arm64-v8a/${TOYBOX_OUT_NAME:-libtoybox.so}") bytes"
