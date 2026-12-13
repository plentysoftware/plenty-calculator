plugins { id("com.android.application") }

android {
    namespace = "org.plentysoftware.calculator"
    compileSdk = 36
    defaultConfig {
        // the same app ID as 0.20.4, so the update keeps everything (Plenty Core guide §17)
        applicationId = "org.plentysoftware.calculator"
        minSdk = 30
        targetSdk = 36
        versionCode = 11
        versionName = "0.21.0"
    }
    sourceSets["main"].jniLibs.directories.add("../../crates/app/jniLibs")
    packaging { jniLibs { useLegacyPackaging = false } }
    buildTypes {
        // built here to check on the phone: its own ID beside the real app, signed with this computer's key
        debug {
            applicationIdSuffix = ".debug"
        }
        // releases are built and signed with the Plenty Apps key in GitHub Actions only
        release {
            isMinifyEnabled = true
            isShrinkResources = true
        }
    }
}

dependencies { implementation(project(":shell")) }
