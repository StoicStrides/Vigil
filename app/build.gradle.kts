plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
}

android {
    namespace = "app.vigil"
    compileSdk = 36

    defaultConfig {
        applicationId = "app.vigil"
        minSdk = 33
        targetSdk = 36
        // Goes up each time, so every build installs over the previous one.
        versionCode = (System.getenv("VIGIL_BUILD") ?: "1").toInt()
        versionName = "0.1.$versionCode"
    }

    signingConfigs {
        // The key never lives in the repo. Without it, builds are signed with a throwaway key:
        // they install, but not over a build with a different key.
        System.getenv("VIGIL_KEYSTORE")?.takeIf { it.isNotBlank() }?.let { path ->
            create("release") {
                storeFile = file(path)
                storePassword = System.getenv("VIGIL_KEYSTORE_PASSWORD")
                keyAlias = "vigil"
                keyPassword = System.getenv("VIGIL_KEYSTORE_PASSWORD")
            }
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"))
            signingConfig = signingConfigs.findByName("release") ?: signingConfigs.getByName("debug")
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    // Already compressed, and quicker to open when it's stored as it is.
    androidResources { noCompress += "webp" }
    // Otherwise the APK carries an encrypted list of its libraries that only Google can read.
    dependenciesInfo { includeInApk = false; includeInBundle = false }
}

kotlin {
    compilerOptions { jvmTarget.set(org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_17) }
}

// The app itself uses no libraries at all, only Android and Kotlin.
dependencies {
    testImplementation("junit:junit:4.13.2")
    // Android has this built in. Tests run without Android, so they need it from somewhere.
    testImplementation("org.json:json:20240303")
}

apply(from = rootProject.file("gradle/privacy.gradle.kts"))
