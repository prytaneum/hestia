plugins {
    java
    id("com.gradleup.shadow") version "9.6.1"
}

providers.gradleProperty("hestia.buildDir").orNull?.let {
    layout.buildDirectory.set(file(it))
}

java {
    toolchain {
        languageVersion = JavaLanguageVersion.of(25)
    }
}

tasks.withType<JavaCompile>().configureEach {
    options.release = 8
    options.encoding = "UTF-8"
    options.compilerArgs.addAll(listOf("-Xlint:all", "-Xlint:-options", "-Werror"))
}

tasks.withType<AbstractArchiveTask>().configureEach {
    isPreserveFileTimestamps = false
    isReproducibleFileOrder = true
}

tasks.jar {
    enabled = false
}

tasks.shadowJar {
    archiveFileName = "hestia-java.jar"
    addMultiReleaseAttribute = false
}
