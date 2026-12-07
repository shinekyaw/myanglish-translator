#!/usr/bin/env bash
set -euo pipefail

DICT_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
RUST_DIR="$DICT_ROOT/rust-core"
ANDROID_DIR="$DICT_ROOT/android"
JNI_DIR="$ANDROID_DIR/app/src/main/jniLibs"
KOTLIN_OUT="$ANDROID_DIR/app/src/main/java"

export PATH="$HOME/.cargo/bin:$PATH"

NDK_HOME="${ANDROID_NDK_HOME:-$HOME/Library/Android/sdk/ndk/28.2.13676358}"
if [ ! -d "$NDK_HOME" ]; then
  NDK_HOME="$(ls -d "$HOME/Library/Android/sdk/ndk/"* | head -n 1)"
fi
TOOLCHAIN="$NDK_HOME/toolchains/llvm/prebuilt/darwin-x86_64/bin"

if [ ! -d "$TOOLCHAIN" ]; then
  echo "NDK LLVM toolchain not found at $TOOLCHAIN" >&2
  exit 1
fi

cd "$RUST_DIR"

echo "==> Building host library for UniFFI Kotlin binding generation..."
cargo build --release

HOST_LIB="$RUST_DIR/target/release/libmyanglish_core.dylib"
echo "==> Generating UniFFI Kotlin bindings into myanglish-translator..."
cargo run --bin uniffi-bindgen -- generate \
  --library "$HOST_LIB" \
  --language kotlin \
  --out-dir "$KOTLIN_OUT"

echo "==> Cross-compiling Android .so libraries (minSdk 26)..."
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$TOOLCHAIN/aarch64-linux-android26-clang"
export CARGO_TARGET_ARMV7_LINUX_ANDROIDEABI_LINKER="$TOOLCHAIN/armv7a-linux-androideabi26-clang"
export CARGO_TARGET_X86_64_LINUX_ANDROID_LINKER="$TOOLCHAIN/x86_64-linux-android26-clang"

export CC_aarch64_linux_android="$TOOLCHAIN/aarch64-linux-android26-clang"
export CC_armv7_linux_androideabi="$TOOLCHAIN/armv7a-linux-androideabi26-clang"
export CC_x86_64_linux_android="$TOOLCHAIN/x86_64-linux-android26-clang"

cargo build --release --target aarch64-linux-android
cargo build --release --target armv7-linux-androideabi
cargo build --release --target x86_64-linux-android

mkdir -p "$JNI_DIR/arm64-v8a" "$JNI_DIR/armeabi-v7a" "$JNI_DIR/x86_64"
cp "$RUST_DIR/target/aarch64-linux-android/release/libmyanglish_core.so" "$JNI_DIR/arm64-v8a/"
cp "$RUST_DIR/target/armv7-linux-androideabi/release/libmyanglish_core.so" "$JNI_DIR/armeabi-v7a/"
cp "$RUST_DIR/target/x86_64-linux-android/release/libmyanglish_core.so" "$JNI_DIR/x86_64/"

ls -lh "$JNI_DIR/arm64-v8a/libmyanglish_core.so" "$JNI_DIR/armeabi-v7a/libmyanglish_core.so" "$JNI_DIR/x86_64/libmyanglish_core.so"
echo "==> Done!"
