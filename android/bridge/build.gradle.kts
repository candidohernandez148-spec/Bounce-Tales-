plugins {
    kotlin("jvm") version "2.0.21"
}

dependencies {
    // Compile against the same Android API level used by cargo-quad-apk.
    compileOnly(files("${System.getenv("ANDROID_HOME")}/platforms/android-35/android.jar"))
}

kotlin {
    jvmToolchain(17)
}

tasks.jar {
    archiveBaseName.set("android-bridge")
    archiveClassifier.set("all")
    duplicatesStrategy = DuplicatesStrategy.EXCLUDE

    // cargo-quad-apk passes this JAR directly to javac and D8, so bundle
    // Kotlin's runtime alongside the bridge class.
    from(configurations.runtimeClasspath.get().map { dependency ->
        if (dependency.isDirectory) dependency else zipTree(dependency)
    })
}
