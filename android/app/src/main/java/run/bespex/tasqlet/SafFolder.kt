package run.bespex.tasqlet

import android.content.ContentResolver
import android.content.Context
import android.net.Uri
import android.provider.DocumentsContract
import android.provider.DocumentsContract.Document
import run.bespex.tasqlet.core.FolderAccess
import run.bespex.tasqlet.core.FolderException
import java.io.FileNotFoundException
import java.security.SecureRandom

/**
 * A folder the user chose (Syncthing and the like) as the sync's storage, over the Storage Access
 * Framework with `DocumentsContract` (faster than `DocumentFile`, A18). Keys like `ops/<device>/3.enc`
 * are sub-folders and a file. An object is written under a hidden temporary name and then renamed,
 * so no reader ever sees half of one; hidden names are never listed.
 */
class SafFolder(context: Context, private val tree: Uri) : FolderAccess {
    private val resolver: ContentResolver = context.contentResolver
    private val rootId: String = DocumentsContract.getTreeDocumentId(tree)

    private data class Child(val id: String, val name: String, val dir: Boolean)

    private fun uri(id: String) = DocumentsContract.buildDocumentUriUsingTree(tree, id)

    private fun children(parent: String): List<Child> {
        val out = mutableListOf<Child>()
        resolver.query(
            DocumentsContract.buildChildDocumentsUriUsingTree(tree, parent),
            arrayOf(Document.COLUMN_DOCUMENT_ID, Document.COLUMN_DISPLAY_NAME, Document.COLUMN_MIME_TYPE),
            null, null, null,
        )?.use { c ->
            while (c.moveToNext()) {
                out += Child(c.getString(0), c.getString(1) ?: continue, c.getString(2) == Document.MIME_TYPE_DIR)
            }
        } ?: throw FolderException.Unavailable("the folder app did not answer")
        return out
    }

    private fun child(parent: String, name: String) = children(parent).find { it.name == name }

    /** The folder of [parts] below the root; made on the way if [create]. */
    private fun folder(parts: List<String>, create: Boolean): String? {
        var id = rootId
        for (p in parts) {
            val c = child(id, p)
            id = when {
                c != null && c.dir -> c.id
                c != null -> throw FolderException.Other("$p is a file")
                !create -> return null
                else -> DocumentsContract.createDocument(resolver, uri(id), Document.MIME_TYPE_DIR, p)
                    ?.let { DocumentsContract.getDocumentId(it) }
                    ?: throw FolderException.Other("folder $p not made")
            }
        }
        return id
    }

    private fun split(key: String): Pair<List<String>, String> {
        val parts = key.split('/')
        return parts.dropLast(1) to parts.last()
    }

    /** Errors of the folder app, sorted as the core expects them. */
    private fun <T> guard(block: () -> T): T = try {
        block()
    } catch (e: FolderException) {
        throw e
    } catch (e: SecurityException) {
        throw FolderException.Forbidden(e.message ?: "no access to the folder")
    } catch (e: FileNotFoundException) {
        throw FolderException.NotFound(e.message ?: "folder not found")
    } catch (e: Exception) {
        throw FolderException.Other(e.message ?: e.javaClass.simpleName)
    }

    override fun list(prefix: String): List<String> = guard {
        val out = mutableListOf<String>()
        fun walk(id: String, path: String) {
            for (c in children(id)) {
                if (c.name.startsWith(".")) continue
                val key = path + c.name
                if (c.dir) {
                    // Only folders on the way to the prefix, or below it.
                    if (prefix.startsWith("$key/") || "$key/".startsWith(prefix)) walk(c.id, "$key/")
                } else if (key.startsWith(prefix)) {
                    out += key
                }
            }
        }
        walk(rootId, "")
        out
    }

    override fun get(key: String): ByteArray? = guard {
        val (dirs, name) = split(key)
        val parent = folder(dirs, create = false) ?: return@guard null
        val f = child(parent, name)?.takeIf { !it.dir } ?: return@guard null
        resolver.openInputStream(uri(f.id))?.use { it.readBytes() }
            ?: throw FolderException.Unavailable("cannot read $key")
    }

    override fun put(key: String, data: ByteArray) = guard {
        val (dirs, name) = split(key)
        val parent = folder(dirs, create = true)!!
        val temp = ".$name.tmp-" + ByteArray(6).also { SecureRandom().nextBytes(it) }.joinToString("") { "%02x".format(it) }
        var written = DocumentsContract.createDocument(resolver, uri(parent), "application/octet-stream", temp)
            ?: throw FolderException.Other("cannot create $key")
        try {
            resolver.openOutputStream(written, "w")?.use { it.write(data) }
                ?: throw FolderException.Unavailable("cannot write $key")
            // Renaming onto an existing name would give it a suffix: the old one goes first.
            child(parent, name)?.let { DocumentsContract.deleteDocument(resolver, uri(it.id)) }
            written = DocumentsContract.renameDocument(resolver, written, name)
                ?: throw FolderException.Other("the folder app cannot rename files")
            // A folder app that changed the name (a suffix) would hide the object from the core.
            if (child(parent, name) == null) throw FolderException.Other("the folder app renamed $key")
        } catch (e: Exception) {
            runCatching { DocumentsContract.deleteDocument(resolver, written) }
            throw e
        }
    }

    override fun delete(key: String) = guard {
        val (dirs, name) = split(key)
        val parent = folder(dirs, create = false) ?: return@guard
        child(parent, name)?.let { DocumentsContract.deleteDocument(resolver, uri(it.id)) }
        Unit
    }

    companion object {
        /** The name of a chosen folder, for display. */
        fun name(context: Context, tree: Uri): String? = runCatching {
            val doc = DocumentsContract.buildDocumentUriUsingTree(tree, DocumentsContract.getTreeDocumentId(tree))
            context.contentResolver.query(doc, arrayOf(Document.COLUMN_DISPLAY_NAME), null, null, null)?.use {
                if (it.moveToFirst()) it.getString(0) else null
            }
        }.getOrNull()
    }
}
