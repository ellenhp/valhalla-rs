use miniserde::{Deserialize, json};
use std::fs;
use std::path::Path;

fn build_zlib_for_android(
    target_arch: &str,
    build_type: &str,
) -> (std::path::PathBuf, std::path::PathBuf) {
    let current_dir = std::env::current_dir().expect("Failed to get current directory");
    let zlib_android_dir = current_dir
        .join("target")
        .join("zlib_android")
        .join(target_arch);

    // Check if zlib libraries are already built
    let zlib_lib_dir = zlib_android_dir.join("lib");
    let zlib_include_dir = zlib_android_dir.join("include");

    if zlib_lib_dir.exists() && zlib_include_dir.exists() {
        println!(
            "cargo:warning=Using existing zlib build for {}",
            target_arch
        );
        return (zlib_include_dir, zlib_lib_dir);
    }

    // Build zlib libraries for Android
    println!(
        "cargo:warning=Building zlib libraries for Android {}",
        target_arch
    );
    let _zlib_android_dst = cmake::Config::new("zlib")
        .define("CMAKE_BUILD_TYPE", build_type)
        .define("CMAKE_INSTALL_PREFIX", &zlib_android_dir)
        .build_target("install")
        .out_dir(
            &current_dir
                .join("target")
                .join("zlib_android_build")
                .join(target_arch),
        )
        .build();

    (zlib_include_dir, zlib_lib_dir)
}

fn build_lz4_for_android(
    target_arch: &str,
    build_type: &str,
) -> (std::path::PathBuf, std::path::PathBuf) {
    let current_dir = std::env::current_dir().expect("Failed to get current directory");
    let lz4_android_dir = current_dir
        .join("target")
        .join("lz4_android")
        .join(target_arch);

    // Check if lz4 libraries are already built
    let lz4_lib_dir = lz4_android_dir.join("lib");
    let lz4_include_dir = lz4_android_dir.join("include");

    if lz4_lib_dir.exists() && lz4_include_dir.exists() {
        println!("cargo:warning=Using existing lz4 build for {}", target_arch);
        return (lz4_include_dir, lz4_lib_dir);
    }

    // Build lz4 libraries for Android
    println!(
        "cargo:warning=Building lz4 libraries for Android {}",
        target_arch
    );
    let _lz4_android_dst = cmake::Config::new("lz4/build/cmake")
        .define("CMAKE_BUILD_TYPE", build_type)
        .define("LZ4_BUILD_CLI", "OFF")
        .define("LZ4_BUILD_LEGACY_LZ4C", "OFF")
        .define("CMAKE_INSTALL_PREFIX", &lz4_android_dir)
        .build_target("install")
        .out_dir(
            &current_dir
                .join("target")
                .join("lz4_android_build")
                .join(target_arch),
        )
        .build();

    (lz4_include_dir, lz4_lib_dir)
}

fn build_protobuf_for_android(
    target_arch: &str,
    build_type: &str,
) -> (std::path::PathBuf, std::path::PathBuf) {
    let current_dir = std::env::current_dir().expect("Failed to get current directory");
    let protobuf_android_dir = current_dir
        .join("target")
        .join("protobuf_android")
        .join(target_arch);

    // Check if protobuf libraries are already built
    let protobuf_lib_dir = protobuf_android_dir.join("lib");
    let protobuf_include_dir = protobuf_android_dir.join("include");

    if protobuf_lib_dir.exists() && protobuf_include_dir.exists() {
        println!(
            "cargo:warning=Using existing protobuf build for {}",
            target_arch
        );
        return (protobuf_include_dir, protobuf_lib_dir);
    }

    // Build protobuf libraries for Android (protoc will be system protoc)
    println!(
        "cargo:warning=Building protobuf libraries for Android {}",
        target_arch
    );
    let _protobuf_android_dst = cmake::Config::new("protobuf/cmake")
        .define("CMAKE_BUILD_TYPE", build_type)
        .define("protobuf_BUILD_TESTS", "OFF")
        .define("protobuf_BUILD_EXAMPLES", "OFF")
        .define("protobuf_BUILD_PROTOC_BINARIES", "OFF") // Don't build protoc for Android
        .define("protobuf_BUILD_LIBPROTOC", "OFF")
        .define("CMAKE_INSTALL_PREFIX", &protobuf_android_dir)
        .build_target("install")
        .out_dir(
            &current_dir
                .join("target")
                .join("protobuf_android_build")
                .join(target_arch),
        )
        .build();

    (protobuf_include_dir, protobuf_lib_dir)
}

fn main() {
    if !std::env::var("TARGET")
        .unwrap_or_default()
        .contains("android")
    {
        return;
    }

    let build_type = match (
        std::env::var("PROFILE").as_deref(),
        std::env::var("DEBUG").as_deref(),
    ) {
        (Ok("debug"), _) => "Debug",
        (Ok("release"), Ok("true")) => "RelWithDebInfo",
        _ => "Release",
    };

    // Build & link required Valhalla libraries
    let mut cmake_config = cmake::Config::new("valhalla");
    cmake_config
        .define("CMAKE_BUILD_TYPE", build_type)
        .define("CMAKE_EXPORT_COMPILE_COMMANDS", "ON") // Required to extract include paths
        // // Enable link-time optimization only in Release configuration to have reasonable compile times in Debug
        // .define(
        //     "CMAKE_INTERPROCEDURAL_OPTIMIZATION",
        //     if build_type == "Release" { "ON" } else { "OFF" },
        // )
        // Disable everything we don't need to reduce number of system dependencies and speed up compilation
        .define("ENABLE_TOOLS", "OFF")
        .define("ENABLE_DATA_TOOLS", "OFF")
        .define("ENABLE_SERVICES", "OFF")
        .define("ENABLE_HTTP", "OFF")
        .define("ENABLE_PYTHON_BINDINGS", "OFF")
        .define("ENABLE_TESTS", "OFF")
        .define("ENABLE_GDAL", "OFF")
        .define("ENABLE_SINGLE_FILES_WERROR", "OFF")
        // Switch `graph_tile_ptr` to `std::shared_ptr` that together with cxx `SharedPtr` allows to use `GraphTile` in Rust
        .define("ENABLE_THREAD_SAFE_TILE_REF_COUNT", "ON")
        .define("LOGGING_LEVEL", "WARN") // todo: Provide an API for setting custom loggers to Valhalla
        .build_target("valhalla");

    // Configure Boost paths for Android builds

    {
        let target_arch = if std::env::var("TARGET")
            .unwrap_or_default()
            .contains("armv7")
        {
            "armeabi-v7a"
        } else if std::env::var("TARGET")
            .unwrap_or_default()
            .contains("aarch64")
        {
            "arm64-v8a"
        } else if std::env::var("TARGET").unwrap_or_default().contains("i686") {
            "x86"
        } else if std::env::var("TARGET")
            .unwrap_or_default()
            .contains("x86_64")
        {
            "x86_64"
        } else {
            "armeabi-v7a" // default fallback
        };

        let current_dir = std::env::current_dir().expect("Failed to get current directory");
        let boost_root = current_dir
            .join("boost_for_android/build/out")
            .join(target_arch);
        let boost_include_dir = boost_root.join("include/boost-1_85");
        let boost_library_dir = boost_root.join("lib");

        // Build dependencies for Android
        let (zlib_include_dir, zlib_lib_dir) = build_zlib_for_android(target_arch, build_type);
        let (lz4_include_dir, lz4_lib_dir) = build_lz4_for_android(target_arch, build_type);
        let (protobuf_include_dir, protobuf_lib_dir) =
            build_protobuf_for_android(target_arch, build_type);

        cmake_config
            .define("Boost_INCLUDE_DIR", &boost_include_dir)
            .define("Boost_LIBRARY_DIR", &boost_library_dir)
            .define("Boost_ROOT", &boost_root)
            .define("BOOST_ROOT", &boost_root)
            .define("Boost_NO_SYSTEM_PATHS", "ON")
            // Use locally built protobuf libraries for Android with system protoc
            .define("Protobuf_INCLUDE_DIR", &protobuf_include_dir)
            .define("Protobuf_LIBRARY", protobuf_lib_dir.join("libprotobuf.a"))
            .define(
                "Protobuf_LITE_LIBRARY",
                protobuf_lib_dir.join("libprotobuf-lite.a"),
            )
            .define("Protobuf_PROTOC_EXECUTABLE", "/usr/bin/protoc") // Use system protoc
            // Use locally built zlib for Android
            .define("ZLIB_INCLUDE_DIR", &zlib_include_dir)
            .define("ZLIB_LIBRARIES", zlib_lib_dir.join("libz.a"))
            // Use locally built lz4 for Android - try different variable names
            .define("LZ4_INCLUDE_DIR", &lz4_include_dir)
            .define("LZ4_LIBRARY", lz4_lib_dir.join("liblz4.so"))
            .define("LZ4_INCLUDE_DIRS", &lz4_include_dir)
            .define("LZ4_LIBRARIES", lz4_lib_dir.join("liblz4.so"))
            .define("PKG_CONFIG_PATH", lz4_lib_dir.join("pkgconfig"))
            .define("CMAKE_FIND_ROOT_PATH_MODE_LIBRARY", "BOTH")
            .define("CMAKE_FIND_ROOT_PATH_MODE_INCLUDE", "BOTH");
    }

    let dst = cmake_config.build();
    // Clean up temporary created `valhalla/third_party/tz/leapseconds` to keep source tree clean.
    let _ = fs::remove_file("valhalla/third_party/tz/leapseconds");

    let valhalla_includes = extract_includes(&dst.join("build/compile_commands.json"), "config.cc");

    // Link Valhalla and its requirements via libvalhalla.pc file, generated by cmake
    let dst = dst.display().to_string();
    println!("cargo:rustc-link-search={dst}/build/src/");

    // Configure pkg-config for cross-compilation
    if std::env::var("TARGET")
        .unwrap_or_default()
        .contains("android")
    {
        let target_arch = if std::env::var("TARGET")
            .unwrap_or_default()
            .contains("armv7")
        {
            "armeabi-v7a"
        } else if std::env::var("TARGET")
            .unwrap_or_default()
            .contains("aarch64")
        {
            "arm64-v8a"
        } else if std::env::var("TARGET").unwrap_or_default().contains("i686") {
            "x86"
        } else if std::env::var("TARGET")
            .unwrap_or_default()
            .contains("x86_64")
        {
            "x86_64"
        } else {
            "armeabi-v7a" // default fallback
        };

        let current_dir = std::env::current_dir().expect("Failed to get current directory");

        // Add library search paths for our Android-built dependencies
        println!(
            "cargo:rustc-link-search=native={}/target/protobuf_android/{}/lib",
            current_dir.display(),
            target_arch
        );
        println!(
            "cargo:rustc-link-search=native={}/target/zlib_android/{}/lib",
            current_dir.display(),
            target_arch
        );
        println!(
            "cargo:rustc-link-search=native={}/target/lz4_android/{}/lib",
            current_dir.display(),
            target_arch
        );

        // For Android, we'll manually link the libraries instead of using pkg-config
        println!("cargo:rustc-link-lib=static=valhalla");

        // Check which protobuf library exists and link accordingly
        let protobuf_lib_dir = current_dir
            .join("target")
            .join("protobuf_android")
            .join(target_arch)
            .join("lib");
        if protobuf_lib_dir.join("libprotobufd.a").exists() {
            println!("cargo:rustc-link-lib=static=protobufd");
        } else {
            println!("cargo:rustc-link-lib=static=protobuf");
        }

        println!("cargo:rustc-link-lib=static=z");
        println!("cargo:rustc-link-lib=dylib=lz4");
    } else {
        pkg_config::Config::new()
            .arg("--with-path")
            .arg(format!("{dst}/build"))
            .probe("libvalhalla")
            .unwrap();
    }

    // bindings
    cxx_build::bridges(["src/lib.rs", "src/config.rs", "src/actor.rs"])
        .file("src/libvalhalla.cpp")
        // Hacky workaraound for linking issue because `get_formatted_date()` function is being called in header file
        // and somehow compiler is unable to resolve it when building bridge library.
        // ```
        // const date::local_seconds pivot_date_ = get_formatted_date(kPivotDate + "T00:00");
        // ```
        .file("valhalla/src/baldr/datetime.cc")
        .std("c++17")
        .includes(valhalla_includes)
        // Should be defined to have consistent behavior with valhalla tile ref definition
        .define("ENABLE_THREAD_SAFE_TILE_REF_COUNT", None)
        .compile("libvalhalla-cxxbridge");
    println!("cargo:rerun-if-changed=src/actor.hpp");
    println!("cargo:rerun-if-changed=src/config.hpp");
    println!("cargo:rerun-if-changed=src/libvalhalla.hpp");
    println!("cargo:rerun-if-changed=src/libvalhalla.cpp");
    println!("cargo:rerun-if-changed=src/lib.rs");
    println!("cargo:rerun-if-changed=valhalla");

    // protos
    let proto_files: Vec<_> = fs::read_dir("valhalla/proto")
        .expect("Failed to read valhalla/proto directory")
        .map(|entry| entry.expect("Bad fs entry").path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "proto"))
        .collect();
    prost_build::compile_protos(&proto_files, &["valhalla/proto/"])
        .expect("Failed to compile proto files");
}

/// https://clang.llvm.org/docs/JSONCompilationDatabase.html
#[derive(Deserialize)]
struct CompileCommand {
    command: String,
    file: String,
}

fn extract_includes(compile_commands: &Path, cpp_source: &str) -> Vec<String> {
    assert!(compile_commands.exists(), "compile_commands.json not found");

    let content =
        fs::read_to_string(compile_commands).expect("Failed to read compile_commands.json");
    let commands: Vec<CompileCommand> =
        json::from_str(&content).expect("Failed to parse compile_commands.json");

    let command = commands
        .into_iter()
        .find(|cmd| cmd.file.ends_with(cpp_source))
        .expect("Failed to find reference cpp source file");

    // Parse -I/path/to/include and -isystem /path/to/include
    let args: Vec<&str> = command.command.split_whitespace().collect();
    let mut includes = Vec::new();

    for i in 0..args.len() {
        if args[i].starts_with("-I") {
            // Handle -I/path/to/include
            includes.push(args[i][2..].to_string());
        } else if args[i] == "-isystem" && i + 1 < args.len() {
            // Handle -isystem /path/to/include
            includes.push(args[i + 1].to_string());
        }
    }
    includes
}
