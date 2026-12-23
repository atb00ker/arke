package io.github.atb00ker.arke

import android.app.Activity
import android.content.ClipData
import android.content.Intent
import android.graphics.Color
import android.net.Uri
import android.provider.DocumentsContract
import android.provider.DocumentsContract.Document
import android.provider.OpenableColumns
import androidx.activity.result.ActivityResult
import app.tauri.annotation.ActivityCallback
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSArray
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import java.io.FileNotFoundException
import java.util.concurrent.Executors

@InvokeArg
class DocumentArgs {
  lateinit var address: String
}

@InvokeArg
class OpenArgs {
  lateinit var address: String
  var write = false
}

@InvokeArg
class CreateArgs {
  lateinit var folder: String
  lateinit var name: String
  /** Not `isFolder`, which the reader of the input takes for a second `folder`. */
  var asFolder = false
}

@InvokeArg
class RenameArgs {
  lateinit var address: String
  lateinit var name: String
}

@InvokeArg
class PaintArgs {
  lateinit var color: String
  var dark = false
}

/**
 * The files and folders that a person picks, for `packages/native/src/phone.rs`. Android names them
 * with an address instead of a path, and Arke sees nothing else on the phone.
 */
@TauriPlugin
class DevicePlugin(private val activity: Activity) : Plugin(activity) {
  private val documents = activity.contentResolver
  /** Files are slow, so they never hold up the screen. */
  private val background = Executors.newSingleThreadExecutor()

  @Command
  fun pickFile(invoke: Invoke) {
    val intent =
      Intent(Intent.ACTION_OPEN_DOCUMENT)
        .addCategory(Intent.CATEGORY_OPENABLE)
        .setType("*/*")
        .putExtra(Intent.EXTRA_LOCAL_ONLY, true)
    startActivityForResult(invoke, intent, "filePicked")
  }

  @ActivityCallback
  fun filePicked(invoke: Invoke, result: ActivityResult) {
    // Closing the picker is a choice, not a failure.
    val file = result.data?.data ?: return invoke.resolve(JSObject())
    later(invoke) { describe(file, nameOf(file)) }
  }

  @Command
  fun pickFolder(invoke: Invoke) {
    val intent = Intent(Intent.ACTION_OPEN_DOCUMENT_TREE).putExtra(Intent.EXTRA_LOCAL_ONLY, true)
    startActivityForResult(invoke, intent, "folderPicked")
  }

  @ActivityCallback
  fun folderPicked(invoke: Invoke, result: ActivityResult) {
    val tree = result.data?.data ?: return invoke.resolve(JSObject())
    later(invoke) {
      val id = DocumentsContract.getTreeDocumentId(tree)
      val folder = DocumentsContract.buildDocumentUriUsingTree(tree, id)
      val name = nameOf(folder)
      // The phone's own storage has ids such as `primary:Documents/Trip`.
      val isStorage = tree.authority == "com.android.externalstorage.documents"
      val place = if (isStorage) id.substringAfter(':').ifEmpty { name } else name
      describe(folder, name).put("place", place)
    }
  }

  /** What is directly inside a folder. */
  @Command
  fun list(invoke: Invoke) = later(invoke) {
    val folder = Uri.parse(invoke.parseArgs(DocumentArgs::class.java).address)
    val id = DocumentsContract.getDocumentId(folder)
    val children = DocumentsContract.buildChildDocumentsUriUsingTree(folder, id)
    val columns =
      arrayOf(
        Document.COLUMN_DOCUMENT_ID,
        Document.COLUMN_DISPLAY_NAME,
        Document.COLUMN_MIME_TYPE,
        Document.COLUMN_SIZE,
        Document.COLUMN_LAST_MODIFIED,
        Document.COLUMN_FLAGS,
      )
    val items = JSArray()
    val rows = documents.query(children, columns, null, null, null) ?: throw FileNotFoundException()
    rows.use {
      while (it.moveToNext()) {
        val isVirtual = it.getInt(5) and Document.FLAG_VIRTUAL_DOCUMENT != 0
        val address = DocumentsContract.buildDocumentUriUsingTree(folder, it.getString(0))
        items.put(
          describe(address, it.getString(1))
            .put("isFolder", it.getString(2) == Document.MIME_TYPE_DIR)
            .put("isFile", it.getString(2) != Document.MIME_TYPE_DIR && !isVirtual)
            .put("size", it.getLong(3))
            .put("modified", it.getLong(4))
        )
      }
    }
    JSObject().put("items", items)
  }

  /** Hands the open file over. The other side closes it. */
  @Command
  fun open(invoke: Invoke) = later(invoke) {
    val args = invoke.parseArgs(OpenArgs::class.java)
    val file = documents.openFileDescriptor(Uri.parse(args.address), if (args.write) "w" else "r")
    JSObject().put("file", (file ?: throw FileNotFoundException()).detachFd())
  }

  /** Makes a new file or folder. When the name is taken, Android adds a number to it. */
  @Command
  fun create(invoke: Invoke) = later(invoke) {
    val args = invoke.parseArgs(CreateArgs::class.java)
    // Android leaves the name of a file as it is only when the type says nothing about it.
    val type = if (args.asFolder) Document.MIME_TYPE_DIR else "application/octet-stream"
    val made = DocumentsContract.createDocument(documents, Uri.parse(args.folder), type, args.name)
    describe(made ?: throw FileNotFoundException(), args.name)
  }

  /** Gives a finished file or folder its name, or the name with a number when it is taken. */
  @Command
  fun rename(invoke: Invoke) = later(invoke) {
    val args = invoke.parseArgs(RenameArgs::class.java)
    val before = Uri.parse(args.address)
    // Nothing comes back when the address stays the same.
    val after = DocumentsContract.renameDocument(documents, before, args.name) ?: before
    describe(after, nameOf(after))
  }

  @Command
  fun delete(invoke: Invoke) = later(invoke) {
    val document = Uri.parse(invoke.parseArgs(DocumentArgs::class.java).address)
    DocumentsContract.deleteDocument(documents, document)
    JSObject()
  }

  /** Offers a file to the other apps of the phone. */
  @Command
  fun share(invoke: Invoke) {
    val file = Uri.parse(invoke.parseArgs(DocumentArgs::class.java).address)
    val intent =
      Intent(Intent.ACTION_SEND)
        .setType("application/octet-stream")
        .putExtra(Intent.EXTRA_STREAM, file)
        .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
    // The preview of the question may read it too.
    intent.clipData = ClipData.newRawUri(null, file)
    activity.startActivity(Intent.createChooser(intent, null))
    invoke.resolve()
  }

  /** The bars of the phone take the page's own background. */
  @Command
  fun paint(invoke: Invoke) {
    val args = invoke.parseArgs(PaintArgs::class.java)
    activity.runOnUiThread {
      (activity as MainActivity).paint(Color.parseColor(args.color), args.dark)
      invoke.resolve()
    }
  }

  private fun describe(address: Uri, name: String) =
    JSObject().put("address", address.toString()).put("name", name)

  private fun nameOf(document: Uri): String {
    val columns = arrayOf(OpenableColumns.DISPLAY_NAME)
    val name =
      documents.query(document, columns, null, null, null)?.use {
        if (it.moveToFirst()) it.getString(0) else null
      }
    return name ?: throw FileNotFoundException()
  }

  private fun later(invoke: Invoke, work: () -> JSObject) =
    background.execute {
      try {
        invoke.resolve(work())
      } catch (reason: Exception) {
        // Whatever the app behind a folder throws, such as when the folder is gone.
        invoke.reject(reason.message ?: "Android did not allow it")
      }
    }
}
