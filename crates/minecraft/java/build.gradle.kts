plugins {
    java
    id("com.gradleup.shadow") version "9.6.1"
}

repositories {
    mavenCentral()
}

dependencies {
    implementation("org.ow2.asm:asm:9.11.1")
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
    manifest {
        attributes["Premain-Class"] = "hestia.agent.QuickPlayAgent"
    }
    addMultiReleaseAttribute = false
    relocate("org.objectweb.asm", "hestia.shadow.asm")
    exclude("module-info.class", "META-INF/versions/**", "META-INF/maven/**")
}
