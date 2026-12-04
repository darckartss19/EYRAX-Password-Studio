plugins { kotlin("jvm") }
kotlin {
    jvmToolchain(21)
    compilerOptions { jvmTarget.set(org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_17) }
    sourceSets.main { kotlin.srcDir("../generated") }
}
java {
    sourceCompatibility = JavaVersion.VERSION_17
    targetCompatibility = JavaVersion.VERSION_17
}
dependencies {
    // Android will supply JNA's AAR; desktop contract tests use its JAR.
    compileOnly("net.java.dev.jna:jna:5.19.1")
    testImplementation("net.java.dev.jna:jna:5.19.1")
    testImplementation(kotlin("test-junit"))
}
dependencyLocking {
    lockAllConfigurations()
    lockMode.set(LockMode.STRICT)
}
tasks.test {
    val library = providers.gradleProperty("eyraxNativeLibrary")
    val work = providers.gradleProperty("eyraxTestWork")
    inputs.file(library).withPropertyName("eyraxNativeLibrary")
    doFirst {
        val path = file(library.get())
        require(path.isFile) { "Build and supply the real Rust library before running the tests." }
        systemProperty("uniffi.component.eyrax_mobile.libraryOverride", path.absolutePath)
        systemProperty("eyrax.test.work", work.get())
    }
    maxParallelForks = 1
    testLogging { events("passed", "failed", "skipped") }
}
