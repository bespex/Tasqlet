package run.bespex.tasqlet

import android.content.Context
import run.bespex.tasqlet.kit.KeystoreSecretStore

/**
 * The secrets of the sync (S3 secret key, vault key) under a key of the Android Keystore,
 * delegated to [KeystoreSecretStore] from `bespex/kit`.
 */
class SecretStore(context: Context) {
    private val store = KeystoreSecretStore(context, ALIAS)

    fun put(name: String, value: String) = store.put(name, value)
    fun get(name: String): String? = store.get(name)
    fun remove(name: String) = store.remove(name)

    companion object {
        private const val ALIAS = "tasqlet-sync-secrets"

        // Names as on the desktop (A27), with the device id so a new setup never mixes with an old one.
        fun vaultKey(device: String) = "sync-vault-key:$device"
        fun s3Secret(device: String) = "sync-s3-secret:$device"
    }
}
