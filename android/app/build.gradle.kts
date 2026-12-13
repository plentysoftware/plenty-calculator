import java.util.Properties

plugins { id("com.android.application") }

// the version, as 0.20.4 kept it: raising VERSION_NAME on main makes a release (.github/workflows/release.yml)
val props = Properties().apply { file("../../gradle.properties").inputStream().use { load(it) } }

android {
    namespace = "org.plentysoftware.calculator"
    compileSdk = 36
    defaultConfig {
        // the same app ID as 0.20.4, so the update keeps everything (Plenty Core guide §17)
        applicationId = "org.plentysoftware.calculator"
        minSdk = 26
        targetSdk = 36
        versionCode = props.getProperty("VERSION_CODE").toInt()
        versionName = props.getProperty("VERSION_NAME")
    }
    sourceSets["main"].jniLibs.directories.add("../../crates/app/jniLibs")
    // releases are signed with the Plenty Apps key, in GitHub Actions only (its secrets)
    signingConfigs {
        create("release") {
            System.getenv("SIGNING_STORE_FILE")?.let { storeFile = file(it) }
            storePassword = System.getenv("SIGNING_STORE_PASSWORD")
            keyAlias = System.getenv("SIGNING_KEY_ALIAS")
            keyPassword = System.getenv("SIGNING_KEY_PASSWORD")
        }
    }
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
            if (System.getenv("SIGNING_STORE_FILE") != null) signingConfig = signingConfigs.getByName("release")
        }
    }
}

dependencies { implementation(project(":shell")) }
