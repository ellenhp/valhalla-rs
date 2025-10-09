plugins {
    alias(libs.plugins.android.library)
    alias(libs.plugins.kotlin.android)
    alias(libs.plugins.cargo.ndk)
}

android {
    namespace = "me.ellenhp.valhalla"
    compileSdk = 36

    defaultConfig {
        minSdk = 24

        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
    }

    buildTypes {
        release {
            isMinifyEnabled = false
            proguardFiles(
                getDefaultProguardFile("proguard-android-optimize.txt"),
                "proguard-rules.pro"
            )
        }
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_11
        targetCompatibility = JavaVersion.VERSION_11
    }
    kotlinOptions {
        jvmTarget = "11"
    }

    // Define a single UniFFI binding generation task outside of applicationVariants.all to avoid duplication
    tasks.register<Exec>("generateUniFFIBindings") {
        workingDir = file("../..")  // Workspace root directory
        commandLine = listOf(
            "cargo",
            "run",
            "--bin",
            "uniffi-bindgen",
            "generate",
            "--library",
            "target/aarch64-linux-android/release/libvalhalla.so",
            "--language",
            "kotlin",
            "--out-dir",
            layout.buildDirectory.dir("generated/source/uniffi/java").get().toString()
        )
        // Depend on both cargo builds to ensure native libraries are available
        dependsOn("buildCargoNdkRelease")
    }

    sourceSets {
        getByName("main") {
            java.srcDir(layout.buildDirectory.dir("generated/source/uniffi"))
        }
    }
}

cargoNdk {
    targets = arrayListOf("arm64", "x86_64")
    module = ".."  // Point to crate root directory
    librariesNames = arrayListOf("libvalhalla.so")
    buildType = "release"
}

dependencies {
    implementation(libs.androidx.core.ktx)
    implementation(libs.androidx.appcompat)
    implementation(libs.material)
    testImplementation(libs.junit)
    androidTestImplementation(libs.androidx.junit)
    androidTestImplementation(libs.androidx.espresso.core)
}