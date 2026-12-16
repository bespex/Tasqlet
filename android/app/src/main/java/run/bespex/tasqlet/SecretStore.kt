package run.bespex.tasqlet

import android.content.Context
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.security.keystore.StrongBoxUnavailableException
import java.io.File
import java.security.KeyStore
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

/**
 * The secrets of the sync (S3 secret key, vault key) under a key of the Android Keystore (A5,
 * A39). The key never leaves the Keystore (in StrongBox where the phone has one); on disk lies only
 * what it sealed with AES-GCM, bound to the secret's name, in the app's no-backup folder.
 */
class SecretStore(context: Context) {
    private val dir = File(context.noBackupFilesDir, "secrets")

    private fun key(): SecretKey {
        val store = KeyStore.getInstance(KEYSTORE).apply { load(null) }
        (store.getKey(ALIAS, null) as? SecretKey)?.let { return it }
        fun make(strongBox: Boolean): SecretKey {
            val gen = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, KEYSTORE)
            gen.init(
                KeyGenParameterSpec.Builder(ALIAS, KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT)
                    .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
                    .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
                    .setKeySize(256)
                    .setIsStrongBoxBacked(strongBox)
                    .build(),
            )
            return gen.generateKey()
        }
        return try {
            make(strongBox = true)
        } catch (_: StrongBoxUnavailableException) {
            make(strongBox = false)
        }
    }

    private fun file(name: String) = File(dir, name.replace(Regex("[^A-Za-z0-9._-]"), "_"))

    /** Keep [value] under [name], replacing what was there. */
    fun put(name: String, value: String) {
        val cipher = Cipher.getInstance(TRANSFORMATION)
        cipher.init(Cipher.ENCRYPT_MODE, key())
        cipher.updateAAD(name.toByteArray())
        val sealed = cipher.doFinal(value.toByteArray())
        val iv = cipher.iv
        dir.mkdirs()
        val target = file(name)
        val temp = File(dir, ".${target.name}.tmp")
        temp.writeBytes(byteArrayOf(iv.size.toByte()) + iv + sealed)
        if (!temp.renameTo(target)) {
            temp.delete()
            error("secret not stored")
        }
    }

    /** The value under [name], or null if there is none. */
    fun get(name: String): String? {
        val bytes = file(name).takeIf { it.exists() }?.readBytes() ?: return null
        val n = bytes[0].toInt()
        val cipher = Cipher.getInstance(TRANSFORMATION)
        cipher.init(Cipher.DECRYPT_MODE, key(), GCMParameterSpec(128, bytes, 1, n))
        cipher.updateAAD(name.toByteArray())
        return String(cipher.doFinal(bytes, 1 + n, bytes.size - 1 - n))
    }

    fun remove(name: String) {
        file(name).delete()
    }

    companion object {
        private const val KEYSTORE = "AndroidKeyStore"
        private const val ALIAS = "tasqlet-sync-secrets"
        private const val TRANSFORMATION = "AES/GCM/NoPadding"

        // Names as on the desktop (A27), with the device id so a new setup never mixes with an old one.
        fun vaultKey(device: String) = "sync-vault-key:$device"
        fun s3Secret(device: String) = "sync-s3-secret:$device"
    }
}
