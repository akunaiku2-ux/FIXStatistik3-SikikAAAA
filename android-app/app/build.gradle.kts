plugins {
    alias(libs.plugins.android.application)
}

android {
    defaultConfig {
        applicationId = "id.statforge"
        versionCode = 1
        versionName = "0.1.0"
    }
}

dependencies {
    if (rootDir.resolve("engine-bridge").isDirectory) {
        implementation(project(":engine-bridge"))
    }
}
