plugins {
    kotlin("jvm") version "2.2.21" apply false
    kotlin("android") version "2.2.21" apply false
    id("com.android.application") version "8.13.2" apply false
}
val outputRoot = providers.gradleProperty("eyraxBuildRoot")
allprojects {
    if (outputRoot.isPresent) layout.buildDirectory.set(file(outputRoot.get()).resolve(project.name))
}
