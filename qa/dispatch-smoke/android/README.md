# Android dispatch smoke project

This isolated Android application tests the developer workflow's Gradle test
filter and debug APK assembly. It is not the StatForge Android app and says
nothing about product or engine functionality.

The Gradle wrapper script and JAR are from the Apache-2.0-licensed
[Gradle v8.14.3 source tree](https://github.com/gradle/gradle/tree/v8.14.3),
with Git blob IDs `0f14772e0e50ffe504fa3be1a869e6281b09ccd1` and
`1b33c55baabb587c669f562ae36f953de2481846`, respectively. The wrapper pins
the Gradle distribution SHA-256 published in the GitHub release metadata.
The Android Gradle Plugin version is the one in Google's
[agp-8.10 recipe](https://github.com/android/gradle-recipes/blob/agp-8.10/addBuildTypeUsingDslFinalize/gradle/libs.versions.toml).
