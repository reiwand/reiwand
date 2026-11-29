package io.github.reiwand

import java.io.ByteArrayOutputStream
import java.io.DataOutputStream
import java.io.File
import java.security.KeyStore

fun saveUserRoots(file: File) {
    val bytes = runCatching {
        val store = KeyStore.getInstance("AndroidCAStore").apply { load(null) }
        val out = ByteArrayOutputStream()
        DataOutputStream(out).use { data ->
            store.aliases().toList().filter { it.startsWith("user:") }.mapNotNull { store.getCertificate(it)?.encoded }
                .forEach { data.writeInt(it.size); data.write(it) }
        }
        out.toByteArray()
    }.getOrDefault(ByteArray(0))
    runCatching { file.writeBytes(bytes) }
}
