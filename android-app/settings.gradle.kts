pluginManagement {
    repositories {
        google()
        mavenCentral()
        gradlePluginPortal()
    }
}

dependencyResolutionManagement {
    repositoriesMode.set(RepositoriesMode.FAIL_ON_PROJECT_REPOS)
    repositories {
        google()
        mavenCentral()
    }
}

rootProject.name = "statforge-android"

val appModules = rootDir.listFiles().orEmpty()
    .filter {
        it.isDirectory &&
            it.name != "engine-bridge" &&
            File(it, "build.gradle.kts").isFile
    }
    .map { it.name }
    .sorted()

include(appModules.map { ":$it" }.toTypedArray())

if (rootDir.resolve("engine-bridge").isDirectory) {
    include(":engine-bridge")
}
