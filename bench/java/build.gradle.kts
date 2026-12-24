plugins {
    java
    application
}

// setup.py passes the work directory holding the extracted official SDK.
val work = file(providers.gradleProperty("benchWork").get())
layout.buildDirectory.set(work.resolve("build"))

sourceSets.main { java { setSrcDirs(listOf(".")); include("Bench.java") } }
tasks.withType<JavaCompile>().configureEach { options.release.set(11) }

dependencies {
    implementation("com.fatoority:fatoority")
    implementation(files(work.resolve("official/zatca-einvoicing-sdk-238-R3.4.8.jar")))
}

application { mainClass.set("Bench") }
