/**
 * Vigil sees every notification, so it must have no way to tell anyone. These checks stop the build if a library
 * appears, if any code could open a connection, or if the finished app asks Android for a permission that isn't listed.
 */
val checkSockets = tasks.register("checkSockets") {
    val source = files("src/main").asFileTree.matching { include("**/*.kt", "**/*.java") }
    inputs.files(source)
    doLast {
        val ways = Regex("""java\.net\.|javax\.net|java\.nio\.channels|android\.net\.(?!Uri\b)|android\.webkit|DownloadManager|HttpURLConnection|\bSocket\(|\bURL\(""")
        val found = source.files.flatMap { f -> f.readLines().withIndex().filter { ways.containsMatchIn(it.value) }.map { "${f.name}:${it.index + 1}" } }
        check(found.isEmpty()) { "Nothing in Vigil may connect to anything: $found" }
    }
}

val checkLibraries = tasks.register("checkLibraries") {
    val libraries = configurations.named("releaseRuntimeClasspath").flatMap { it.incoming.artifacts.resolvedArtifacts }
        .map { all -> all.map { it.id.componentIdentifier.displayName }.toSortedSet().toList() }
    inputs.property("libraries", libraries)
    doLast {
        val others = libraries.get().filter { lib -> listOf("org.jetbrains.kotlin:kotlin-stdlib", "org.jetbrains:annotations:").none(lib::startsWith) }
        check(others.isEmpty()) { "Not allowed in Vigil: $others" }
    }
}

val checkPermissions = tasks.register("checkPermissions") {
    val manifest = layout.buildDirectory.file("intermediates/merged_manifest/release/processReleaseMainManifest/AndroidManifest.xml")
    dependsOn("processReleaseMainManifest")
    inputs.file(manifest)
    doLast {
        // For opening by itself on the wireless charger, and for haptics. There is no internet permission, and there must never be one.
        val allowed = setOf("android.permission.SYSTEM_ALERT_WINDOW", "android.permission.VIBRATE")
        val asked = Regex("""<uses-permission[^>]*?android:name="([^"]+)"""").findAll(manifest.get().asFile.readText()).map { it.groupValues[1] }.toSet()
        check((asked - allowed).isEmpty()) { "Vigil would ask for ${asked - allowed}" }
    }
}

tasks.named("preBuild") { dependsOn(checkLibraries, checkSockets) }
tasks.configureEach { if (name == "assembleRelease") dependsOn(checkPermissions) }
