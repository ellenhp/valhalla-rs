#!/bin/sh
set -xe
cd boost_for_android && patch --forward -p1 < ../ndk29.patch || echo "Patch failed, likely already applied"
./build-android.sh $HOME/Android/Sdk/ndk/29.0.14206865/ 

cd ../valhalla && patch --forward -p1 < ../valhalla_cmakelists.patch || echo "Patch failed, likely already applied"
export ANDROID_NDK=$HOME/Android/Sdk/ndk/29.0.14206865/
export CC=$ANDROID_NDK/toolchains/llvm/prebuilt/linux-x86_64/bin/aarch64-linux-android21-clang
export CXX=$ANDROID_NDK/toolchains/llvm/prebuilt/linux-x86_64/bin/aarch64-linux-android21-clang++
cargo build --release --target aarch64-linux-android
