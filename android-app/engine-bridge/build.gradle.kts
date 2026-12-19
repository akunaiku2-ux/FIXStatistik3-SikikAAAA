import java.io.File
import java.security.MessageDigest
import java.util.Properties
import org.gradle.api.GradleException
import org.gradle.api.file.DirectoryProperty
import org.gradle.api.tasks.Exec
import org.gradle.api.tasks.OutputDirectory
import org.gradle.api.tasks.Sync

plugins {
    alias(libs.plugins.android.library)
}

abstract class BuildRustNativeLibraryTask : Exec() {
    @get:OutputDirectory
    abstract val outputDirectory: DirectoryProperty
}

abstract class GenerateUniFfiBindingsTask : Exec() {
    @get:OutputDirectory
    abstract val outputDirectory: DirectoryProperty
}

val minimumSdk = providers.gradleProperty("statforge.minSdk").get().toInt()
val targetSdk = providers.gradleProperty("statforge.targetSdk").get().toInt()
val compileSdkParts = providers.gradleProperty("statforge.compileSdk").get().split('.')
require(compileSdkParts.size in 1..2 && compileSdkParts.all { it.toIntOrNull() != null }) {
    "statforge.compileSdk must be an API level with an optional numeric minor version"
}
val compileSdkApiLevel = compileSdkParts[0].toInt()
val compileSdkMinorVersion = compileSdkParts.getOrElse(1) { "0" }.toInt()
require(minimumSdk > 0 && targetSdk >= minimumSdk && compileSdkApiLevel >= targetSdk) {
    "Android SDK properties must satisfy 0 < minSdk <= targetSdk <= compileSdk"
}

val repositoryRoot = rootProject.projectDir.parentFile
val rustCoreDirectory = repositoryRoot.resolve("rust-core")
val rustCorePresent = rustCoreDirectory.isDirectory
val engineApiPresent = rootProject.findProject(":engine-api") != null
val sourceCargoLock = rustCoreDirectory.resolve("Cargo.lock")
val resolvedCargoLock = layout.buildDirectory.file("cargo/resolved-Cargo.lock")
val resolvedCargoLockFingerprint = layout.buildDirectory.file("cargo/resolved-Cargo.lock.sha256")

fun cargoDependencyFingerprint(): String {
    if (!rustCorePresent) return "absent"
    val digest = MessageDigest.getInstance("SHA-256")
    rustCoreDirectory.walkTopDown()
        .onEnter { it.name != "target" && it.name != ".git" }
        .filter {
            it.isFile && (
                it.name == "Cargo.toml" ||
                    it.name == "rust-toolchain.toml" ||
                    it.parentFile.name == ".cargo"
                )
        }
        .sortedBy { it.relativeTo(rustCoreDirectory).path.replace(File.separatorChar, '/') }
        .forEach { file ->
            val relativePath = file.relativeTo(rustCoreDirectory).path.replace(File.separatorChar, '/')
            digest.update(relativePath.toByteArray())
            digest.update(0.toByte())
            digest.update(file.readBytes())
            digest.update(0.toByte())
        }
    return digest.digest().joinToString("") { "%02x".format(it.toInt() and 0xff) }
}

val currentCargoDependencyFingerprint = cargoDependencyFingerprint()
val canReuseResolvedCargoLock =
    rustCorePresent &&
        !sourceCargoLock.isFile &&
        resolvedCargoLock.get().asFile.isFile &&
        resolvedCargoLockFingerprint.get().asFile.isFile &&
        resolvedCargoLockFingerprint.get().asFile.readText().trim() == currentCargoDependencyFingerprint

fun workspaceUniFfiPin(manifest: File): String {
    val pins = Regex("""(?m)^\s*uniffi\s*=\s*"=([^"\s]+)"\s*(?:#.*)?$""")
        .findAll(manifest.readText())
        .map { it.groupValues[1] }
        .toList()
    if (pins.size != 1) {
        throw GradleException(
            "Expected one exact `uniffi = \"=x.y.z\"` workspace pin in ${manifest.path}; found ${pins.size}",
        )
    }
    return pins.single()
}

fun lockedPackageVersions(lockFile: File, packageName: String): Set<String> {
    val sections = lockFile.readText()
        .split(Regex("""(?m)^\[\[package\]\]\s*$"""))
        .drop(1)
    return sections
        .filter {
            Regex("""(?m)^name\s*=\s*"${Regex.escape(packageName)}"\s*$""")
                .containsMatchIn(it)
        }
        .mapNotNull {
            Regex("""(?m)^version\s*=\s*"([^"]+)"\s*$""")
                .find(it)
                ?.groupValues
                ?.get(1)
        }
        .toSet()
}

val uniffiVersion = if (rustCorePresent) {
    val pin = workspaceUniFfiPin(rustCoreDirectory.resolve("Cargo.toml"))
    if (sourceCargoLock.isFile) {
        val lockedVersions = lockedPackageVersions(sourceCargoLock, "uniffi")
        if (pin !in lockedVersions) {
            throw GradleException(
                "rust-core/Cargo.lock does not contain the exact workspace UniFFI pin $pin; found $lockedVersions",
            )
        }
    } else {
        logger.warn(
            "rust-core/Cargo.lock is absent; engine-bridge will use the exact workspace UniFFI pin $pin " +
                "and keep the generated lock under its ignored build directory.",
        )
    }
    pin
} else {
    null
}

val rustToolchain = if (rustCorePresent) {
    val toolchainFile = rustCoreDirectory.resolve("rust-toolchain.toml")
    val channel = Regex("""(?m)^\s*channel\s*=\s*"([^"]+)"\s*$""")
        .find(toolchainFile.readText())
        ?.groupValues
        ?.get(1)
        ?: throw GradleException("No toolchain channel found in ${toolchainFile.path}")
    channel
} else {
    null
}

fun configuredAndroidSdkDirectory(): File? {
    val environmentPath = sequenceOf(
        System.getenv("ANDROID_SDK_ROOT"),
        System.getenv("ANDROID_HOME"),
    ).firstOrNull { !it.isNullOrBlank() }
    if (environmentPath != null) return File(environmentPath)

    val localProperties = rootProject.file("local.properties")
    if (!localProperties.isFile) return null
    val properties = Properties()
    localProperties.inputStream().use { properties.load(it) }
    return properties.getProperty("sdk.dir")?.takeIf { it.isNotBlank() }?.let { File(it) }
}

val configuredAndroidSdk = configuredAndroidSdkDirectory()

fun androidSdkNdkDirectory(sdkDirectory: File): File? {
    val ndkDirectory = sdkDirectory.resolve("ndk")
    if (ndkDirectory.resolve("toolchains/llvm/prebuilt").isDirectory) return ndkDirectory
    return ndkDirectory.listFiles()
        ?.asSequence()
        ?.filter { it.isDirectory && it.resolve("toolchains/llvm/prebuilt").isDirectory }
        ?.sortedByDescending { it.name }
        ?.firstOrNull()
}

val rustWorkspace = layout.buildDirectory.dir("cargo/rust-core")
val rustTargetDirectory = layout.buildDirectory.dir("cargo/target")
val nativeLibraryDirectory = layout.buildDirectory.dir("generated/jniLibs")
val nativeLibrary = nativeLibraryDirectory.map { it.file("arm64-v8a/libstatforge.so") }
val generatedBindingsDirectory = layout.buildDirectory.dir("generated/source/uniffi/main")
val uniffiConfig = layout.projectDirectory.file("uniffi-global.toml")
val cargoNdkVersion = "4.1.2"
val cargoNdkRoot = layout.buildDirectory.dir("tools/cargo-ndk")
val uniffiBindgenRoot = layout.buildDirectory.dir("tools/uniffi-bindgen")
val executableSuffix = if (System.getProperty("os.name").startsWith("Windows", ignoreCase = true)) {
    ".exe"
} else {
    ""
}
val cargoNdkExecutable = cargoNdkRoot.map { it.file("bin/cargo-ndk$executableSuffix") }
val uniffiBindgenExecutable = uniffiBindgenRoot.map {
    it.file("bin/uniffi-bindgen$executableSuffix")
}

android {
    namespace = "id.statforge.bridge"
    compileSdk = compileSdkApiLevel
    compileSdkMinor = compileSdkMinorVersion

    defaultConfig {
        minSdk = minimumSdk
    }

    // targetSdk is an application setting; read and validate the shared property above, but do not
    // stamp an application target onto this reusable Android library.
    packaging {
        jniLibs.useLegacyPackaging = false
    }

    if (rustCorePresent && engineApiPresent) {
        sourceSets.getByName("main").java.srcDir("src/engineEnabled/java")
        sourceSets.getByName("test").java.srcDir("src/engineEnabledTest/java")
    }
}

dependencies {
    if (engineApiPresent) {
        api(project(":engine-api"))
    }
    if (rustCorePresent) {
        // UniFFI 0.33's Android fixture uses this Maven Central AAR; its minimum is 5.12.0.
        implementation("net.java.dev.jna:jna:5.18.1@aar")
    }
    if (rustCorePresent && engineApiPresent) {
        testImplementation(libs.junit)
    }
}

val syncRustWorkspace = tasks.register<Sync>("syncRustWorkspace") {
    group = "build setup"
    description = "Copies the Rust workspace into the ignored bridge build directory."
    from(rustCoreDirectory) {
        exclude("**/target/**", "**/.git/**")
    }
    if (canReuseResolvedCargoLock) {
        from(resolvedCargoLock) {
            rename { "Cargo.lock" }
        }
    }
    into(rustWorkspace)
    onlyIf("rust-core is present") { rustCorePresent }
}

val toolchainMarker = layout.buildDirectory.file("cargo/toolchain-${rustToolchain ?: "absent"}.marker")
val installPinnedRustToolchain = tasks.register<Exec>("installPinnedRustToolchain") {
    group = "build setup"
    description = "Installs the Rust toolchain selected by rust-core/rust-toolchain.toml."
    dependsOn(syncRustWorkspace)
    onlyIf("rust-core is present") { rustCorePresent }
    inputs.file(rustCoreDirectory.resolve("rust-toolchain.toml"))
    outputs.file(toolchainMarker)
    workingDir(rustWorkspace.get().asFile)
    commandLine("rustup", "toolchain", "install", rustToolchain ?: "", "--profile", "minimal")
    doLast {
        toolchainMarker.get().asFile.apply {
            parentFile.mkdirs()
            writeText(rustToolchain ?: "")
        }
    }
}

val androidTargetMarker = layout.buildDirectory.file("cargo/target-aarch64-linux-android.marker")
val installAndroidRustTarget = tasks.register<Exec>("installAndroidRustTarget") {
    group = "build setup"
    description = "Installs the Rust target required for the arm64-v8a Android library."
    dependsOn(installPinnedRustToolchain)
    onlyIf("rust-core is present") { rustCorePresent }
    inputs.property("rustToolchain", rustToolchain ?: "absent")
    inputs.property("target", "aarch64-linux-android")
    outputs.file(androidTargetMarker)
    workingDir(rustWorkspace.get().asFile)
    commandLine(
        "rustup",
        "target",
        "add",
        "aarch64-linux-android",
        "--toolchain",
        rustToolchain ?: "",
    )
    doLast {
        androidTargetMarker.get().asFile.apply {
            parentFile.mkdirs()
            writeText("aarch64-linux-android")
        }
    }
}

val installCargoNdk = tasks.register<Exec>("installCargoNdk") {
    group = "build setup"
    description = "Installs the pinned cargo-ndk release used for the Android cross-build."
    dependsOn(installPinnedRustToolchain)
    onlyIf("rust-core is present") { rustCorePresent }
    inputs.property("cargoNdkVersion", cargoNdkVersion)
    outputs.file(cargoNdkExecutable)
    workingDir(rustWorkspace.get().asFile)
    commandLine(
        "cargo",
        "install",
        "--force",
        "--locked",
        "--version",
        cargoNdkVersion,
        "--root",
        cargoNdkRoot.get().asFile.absolutePath,
        "cargo-ndk",
    )
}

val installUniFfiBindgen = tasks.register<Exec>("installUniFfiBindgen") {
    group = "build setup"
    description = "Installs the UniFFI generator at the exact version pinned by stat-ffi."
    dependsOn(installPinnedRustToolchain)
    onlyIf("rust-core is present") { rustCorePresent }
    inputs.property("uniffiVersion", uniffiVersion ?: "absent")
    outputs.file(uniffiBindgenExecutable)
    workingDir(rustWorkspace.get().asFile)
    commandLine(
        "cargo",
        "install",
        "--force",
        "--locked",
        "--version",
        uniffiVersion ?: "",
        "--features",
        "cli",
        "--bin",
        "uniffi-bindgen",
        "--root",
        uniffiBindgenRoot.get().asFile.absolutePath,
        "uniffi",
    )
}

val buildRustNativeLibrary = tasks.register<BuildRustNativeLibraryTask>("buildRustNativeLibrary") {
    group = "build"
    description = "Builds libstatforge.so for arm64-v8a using cargo-ndk."
    dependsOn(syncRustWorkspace, installAndroidRustTarget, installCargoNdk)
    onlyIf("rust-core is present") { rustCorePresent }
    inputs.files(fileTree(rustCoreDirectory) {
        exclude("**/target/**", "**/.git/**")
    })
    inputs.property("cargoNdkVersion", cargoNdkVersion)
    inputs.property("uniffiVersion", uniffiVersion ?: "absent")
    inputs.property("minSdk", minimumSdk)
    inputs.property("sourceCargoLockPresent", sourceCargoLock.isFile)
    inputs.property("resolvedCargoLockReusable", canReuseResolvedCargoLock)
    inputs.property("cargoDependencyFingerprint", currentCargoDependencyFingerprint)
    outputDirectory.set(nativeLibraryDirectory)
    if (!sourceCargoLock.isFile) {
        outputs.file(resolvedCargoLock)
        outputs.file(resolvedCargoLockFingerprint)
    }
    workingDir(rustWorkspace.get().asFile)
    environment("CARGO_TARGET_DIR", rustTargetDirectory.get().asFile.absolutePath)
    environment(
        "PATH",
        listOf(cargoNdkRoot.get().file("bin").asFile.absolutePath, System.getenv("PATH").orEmpty())
            .joinToString(File.pathSeparator),
    )
    if (configuredAndroidSdk != null) {
        environment("ANDROID_HOME", configuredAndroidSdk.absolutePath)
        environment("ANDROID_SDK_ROOT", configuredAndroidSdk.absolutePath)
        val ndkEnvironmentIsConfigured = sequenceOf(
            System.getenv("ANDROID_NDK_HOME"),
            System.getenv("ANDROID_NDK_ROOT"),
            System.getenv("ANDROID_NDK_PATH"),
        ).any { !it.isNullOrBlank() }
        if (!ndkEnvironmentIsConfigured) {
            androidSdkNdkDirectory(configuredAndroidSdk)?.let {
                environment("ANDROID_NDK_HOME", it.absolutePath)
            }
        }
    }
    val cargoArguments = mutableListOf(
        "cargo",
        "ndk",
        "-t",
        "arm64-v8a",
        "-P",
        minimumSdk.toString(),
        "-o",
        nativeLibraryDirectory.get().asFile.absolutePath,
        "build",
        "--release",
        "--package",
        "stat-ffi",
        "--lib",
    )
    if (sourceCargoLock.isFile || canReuseResolvedCargoLock) cargoArguments += "--locked"
    commandLine(cargoArguments)
    doFirst {
        nativeLibraryDirectory.get().asFile.deleteRecursively()
    }
    doLast {
        val builtLibrary = nativeLibrary.get().asFile
        if (!builtLibrary.isFile) {
            throw GradleException("cargo-ndk did not produce ${builtLibrary.absolutePath}")
        }
        val copiedLock = rustWorkspace.get().file("Cargo.lock").asFile
        if (!copiedLock.isFile || uniffiVersion !in lockedPackageVersions(copiedLock, "uniffi")) {
            throw GradleException(
                "The build workspace lock does not contain the exact UniFFI version ${uniffiVersion ?: "<missing>"}",
            )
        }
        if (!sourceCargoLock.isFile) {
            resolvedCargoLock.get().asFile.apply {
                parentFile.mkdirs()
                copiedLock.copyTo(this, overwrite = true)
            }
            resolvedCargoLockFingerprint.get().asFile.writeText(currentCargoDependencyFingerprint)
            logger.warn(
                "Built with exact workspace UniFFI pin $uniffiVersion; no committed rust-core/Cargo.lock " +
                    "was available for lockfile parity verification.",
            )
        }
    }
}

fun findExecutableOnPath(name: String): File? {
    val windows = System.getProperty("os.name").startsWith("Windows", ignoreCase = true)
    val candidateNames = if (windows) listOf("$name.exe", name) else listOf(name)
    return System.getenv("PATH").orEmpty()
        .split(File.pathSeparator)
        .asSequence()
        .filter { it.isNotBlank() }
        .flatMap { directory -> candidateNames.asSequence().map { File(directory, it) } }
        .firstOrNull { it.isFile && (windows || it.canExecute()) }
}

fun androidNdkRoots(): List<File> {
    val configuredRoots = sequenceOf(
        System.getenv("ANDROID_NDK_HOME"),
        System.getenv("ANDROID_NDK_ROOT"),
        System.getenv("ANDROID_NDK_PATH"),
    )
        .filterNotNull()
        .filter { it.isNotBlank() }
        .map(::File)
        .toMutableList()
    configuredAndroidSdk?.let(::androidSdkNdkDirectory)?.let(configuredRoots::add)

    return configuredRoots.flatMap { root ->
        if (root.resolve("toolchains/llvm/prebuilt").isDirectory) {
            listOf(root)
        } else {
            root.listFiles()?.filter { it.isDirectory }?.sortedByDescending { it.name }.orEmpty()
        }
    }
}

fun ndkReadelf(): File? {
    val osName = System.getProperty("os.name").lowercase()
    val architecture = System.getProperty("os.arch").lowercase()
    val hostTag = when {
        osName.contains("win") -> "windows-x86_64"
        osName.contains("mac") || osName.contains("darwin") ->
            if (architecture == "aarch64" || architecture == "arm64") "darwin-arm64" else "darwin-x86_64"
        osName.contains("linux") ->
            if (architecture == "aarch64" || architecture == "arm64") "linux-aarch64" else "linux-x86_64"
        else -> return null
    }
    val extension = if (osName.contains("win")) ".exe" else ""
    return androidNdkRoots()
        .asSequence()
        .map { it.resolve("toolchains/llvm/prebuilt/$hostTag/bin/llvm-readelf$extension") }
        .firstOrNull { it.isFile && (osName.contains("win") || it.canExecute()) }
}

val verifyRustElfAlignment = tasks.register("verifyRustElfAlignment") {
    group = "verification"
    description = "Verifies every LOAD segment in libstatforge.so is aligned to at least 16 KB."
    dependsOn(buildRustNativeLibrary)
    onlyIf("rust-core is present") { rustCorePresent }
    inputs.file(nativeLibrary)
    doLast {
        val library = nativeLibrary.get().asFile
        if (!library.isFile) throw GradleException("Native library is missing: ${library.absolutePath}")
        val reader = findExecutableOnPath("readelf")
            ?: findExecutableOnPath("llvm-readelf")
            ?: ndkReadelf()
            ?: throw GradleException(
                "Cannot verify ELF alignment: install readelf or use an Android NDK with llvm-readelf.",
            )
        val process = try {
            ProcessBuilder(reader.absolutePath, "-lW", library.absolutePath)
                .redirectErrorStream(true)
                .start()
        } catch (error: Exception) {
            throw GradleException("Could not execute ${reader.absolutePath}", error)
        }
        val output = process.inputStream.bufferedReader().use { it.readText() }
        val exitCode = process.waitFor()
        if (exitCode != 0) {
            throw GradleException("${reader.name} failed to inspect ${library.name}:\n$output")
        }
        val loadLines = output.lineSequence()
            .filter { it.trimStart().startsWith("LOAD ") }
            .toList()
        if (loadLines.isEmpty()) {
            throw GradleException("${reader.name} reported no LOAD segments for ${library.name}")
        }
        val alignments = loadLines.map { line ->
            val value = Regex("""(0x[0-9a-fA-F]+)\s*$""")
                .find(line)
                ?.groupValues
                ?.get(1)
                ?: throw GradleException("Could not parse LOAD alignment from: $line")
            value.removePrefix("0x").toLong(16)
        }
        val undersized = alignments.filter { it < 0x4000 }
        if (undersized.isNotEmpty()) {
            throw GradleException(
                "${library.name} has LOAD alignment(s) below 0x4000: " +
                    undersized.joinToString { "0x${it.toString(16)}" },
            )
        }
        logger.lifecycle(
            "Verified ${loadLines.size} LOAD segments in ${library.name}; minimum alignment is " +
                "0x${alignments.minOrNull()?.toString(16)}.",
        )
    }
}

val generateUniFfiBindings = tasks.register<GenerateUniFfiBindingsTask>("generateUniFfiBindings") {
    group = "build"
    description = "Generates Kotlin bindings from the built libstatforge.so with UniFFI."
    dependsOn(buildRustNativeLibrary, installUniFfiBindgen)
    onlyIf("rust-core is present") { rustCorePresent }
    inputs.file(nativeLibrary)
    inputs.file(uniffiConfig)
    inputs.property("uniffiVersion", uniffiVersion ?: "absent")
    outputDirectory.set(generatedBindingsDirectory)
    workingDir(rustWorkspace.get().asFile)
    commandLine(
        uniffiBindgenExecutable.get().asFile.absolutePath,
        "generate",
        "--library",
        nativeLibrary.get().asFile.absolutePath,
        "--language",
        "kotlin",
        "--out-dir",
        generatedBindingsDirectory.get().asFile.absolutePath,
        "--config",
        uniffiConfig.asFile.absolutePath,
    )
    doFirst {
        generatedBindingsDirectory.get().asFile.deleteRecursively()
        generatedBindingsDirectory.get().asFile.mkdirs()
    }
    doLast {
        val copiedLock = rustWorkspace.get().file("Cargo.lock").asFile
        if (!copiedLock.isFile || uniffiVersion !in lockedPackageVersions(copiedLock, "uniffi")) {
            throw GradleException("Generated bindings do not match the Rust workspace UniFFI version")
        }
        if (generatedBindingsDirectory.get().asFile.walkTopDown().none { it.isFile && it.extension == "kt" }) {
            throw GradleException("uniffi-bindgen did not generate Kotlin source files")
        }
    }
}

if (rustCorePresent) {
    androidComponents {
        onVariants { variant ->
            variant.sources.java?.addGeneratedSourceDirectory(
                generateUniFfiBindings,
                GenerateUniFfiBindingsTask::outputDirectory,
            )
            variant.sources.jniLibs?.addGeneratedSourceDirectory(
                buildRustNativeLibrary,
                BuildRustNativeLibraryTask::outputDirectory,
            )
        }
    }

    tasks.named("preBuild").configure {
        dependsOn(buildRustNativeLibrary, verifyRustElfAlignment, generateUniFfiBindings)
    }
}
