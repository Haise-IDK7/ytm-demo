plugins {
    id("com.android.application")
}

android {
    namespace = "com.haiseidk7.ytmrs"
    compileSdk { version = release(37) { minorApiLevel = 2 } }
    buildToolsVersion = "37.0.0"
    ndkVersion = "28.2.13676358"

    defaultConfig {
        applicationId = "com.haiseidk7.ytmrs"
        minSdk = 26
        targetSdk = 37
        versionCode = 1
        versionName = "0.4.1-probe"
        ndk {
            abiFilters += setOf("arm64-v8a", "x86_64")
        }
    }
    buildTypes {
        release {
            // This is a development probe, not a distributable release.
            isMinifyEnabled = false
        }
    }
}
dependencies {
    implementation("androidx.games:games-activity:4.4.0")
    // GameActivity exposes these types in its public Java superclass/interfaces.
    implementation("androidx.appcompat:appcompat:1.7.1")
    implementation("androidx.core:core:1.17.0")
}
