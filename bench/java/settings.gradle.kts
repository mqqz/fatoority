// Builds the benchmark against the checkout's Kotlin/Java bindings.
pluginManagement { repositories { google(); mavenCentral(); gradlePluginPortal() } }
dependencyResolutionManagement { repositories { mavenCentral() } }
rootProject.name = "fatoora-java-bench"
includeBuild("../../bindings/kotlin")
