plugins {
    kotlin("jvm") version "2.1.20"
    application
}
repositories { mavenCentral() }
dependencies { implementation("com.fatoority:fatoority:0.8.0") }
application { mainClass.set("MainKt") }
