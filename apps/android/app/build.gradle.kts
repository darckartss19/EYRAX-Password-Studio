plugins {
    id("com.android.application")
    kotlin("android")
}
val nativeRoot = providers.gradleProperty("eyraxNativeRoot")
android {
    namespace = "studio.eyrax.android"
    compileSdk = 36
    buildToolsVersion = "36.0.0"
    ndkVersion = "28.2.13676358"
    defaultConfig {
        applicationId = "studio.eyrax.android"
        minSdk = 26
        targetSdk = 36
        versionCode = 12
        versionName = "0.1.11-local"
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
        ndk { abiFilters += listOf("arm64-v8a", "x86_64") }
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    sourceSets["main"].jniLibs.srcDir(nativeRoot.orElse("src/main/jniLibs"))
    packaging { jniLibs.useLegacyPackaging = false }
}
kotlin { compilerOptions.jvmTarget.set(org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_17) }
dependencies {
    implementation(project(":core"))
    implementation("androidx.activity:activity:1.13.0")
    implementation("net.java.dev.jna:jna:5.19.1@aar")
    androidTestImplementation("androidx.test:runner:1.7.0")
    androidTestImplementation("androidx.test:core:1.7.0")
    androidTestImplementation("androidx.test.ext:junit:1.3.0")
    androidTestImplementation("androidx.test.espresso:espresso-core:3.7.0")
}
dependencyLocking {
    lockAllConfigurations()
    lockMode.set(LockMode.STRICT)
}
tasks.named("preBuild") {
    doFirst {
        require(nativeRoot.isPresent) { "Supply -PeyraxNativeRoot with the built Android libraries." }
        for (abi in listOf("arm64-v8a", "x86_64")) {
            require(file(nativeRoot.get()).resolve("$abi/libeyrax_mobile.so").isFile) { "Missing native library for $abi." }
        }
    }
}
