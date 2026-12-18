import com.android.build.api.dsl.ApplicationExtension
import com.android.build.api.dsl.CommonExtension
import com.android.build.api.dsl.DefaultConfig
import com.android.build.api.dsl.LibraryExtension

plugins {
    alias(libs.plugins.android.application) apply false
    alias(libs.plugins.android.library) apply false
    alias(libs.plugins.kotlin.android) apply false
    alias(libs.plugins.kotlin.compose) apply false
    alias(libs.plugins.kotlin.serialization) apply false
}

val minimumSdk = providers.gradleProperty("statforge.minSdk").get().toInt()
val targetSdkVersion = providers.gradleProperty("statforge.targetSdk").get().toInt()
val compileSdkParts = providers.gradleProperty("statforge.compileSdk").get().split('.')
require(compileSdkParts.size in 1..2 && compileSdkParts.all { it.toIntOrNull() != null }) {
    "statforge.compileSdk must be an API level with an optional numeric minor version"
}
val compileSdkVersion = compileSdkParts[0].toInt()
val minorSdkVersion = compileSdkParts.getOrElse(1) { "0" }.toInt()

private fun <T : DefaultConfig> CommonExtension<*, *, *, T, *, *, *, *>.configureStatforge(
    moduleNamespace: String,
    minSdkVersion: Int,
    compileSdk: Int,
    compileSdkMinor: Int,
    targetSdk: Int,
) {
    namespace = moduleNamespace
    this.compileSdk = compileSdk
    this.compileSdkMinor = compileSdkMinor
    defaultConfig {
        minSdk = minSdkVersion
        this.targetSdk = targetSdk
    }
}

subprojects {
    // PLATFORM configures its own bridge module; APP only supplies inclusion.
    if (name == "engine-bridge") return@subprojects

    val moduleNamespace = "id.statforge.${name.replace('-', '.')}"
    plugins.withId("com.android.application") {
        extensions.configure<ApplicationExtension> {
            configureStatforge(
                moduleNamespace,
                minimumSdk,
                compileSdkVersion,
                minorSdkVersion,
                targetSdkVersion,
            )
        }
    }
    plugins.withId("com.android.library") {
        extensions.configure<LibraryExtension> {
            configureStatforge(
                moduleNamespace,
                minimumSdk,
                compileSdkVersion,
                minorSdkVersion,
                targetSdkVersion,
            )
        }
    }
}
