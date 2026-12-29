package app.zenvellia.bridge

import android.app.Activity
import android.content.Intent
import androidx.activity.result.ActivityResult
import app.tauri.annotation.ActivityCallback
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import java.io.File
import java.io.IOException
import java.util.concurrent.Executors

@InvokeArg
class VaultFileArgs {
    lateinit var path: String
    lateinit var fileName: String
}

@TauriPlugin
class VaultFiles(private val activity: Activity) : Plugin(activity) {
    private val io = Executors.newSingleThreadExecutor()

    @Command
    fun importVault(invoke: Invoke) {
        pick(invoke, Intent(Intent.ACTION_OPEN_DOCUMENT).setType("*/*"), "readDocument")
    }

    @Command
    fun exportVault(invoke: Invoke) {
        val args = invoke.parseArgs(VaultFileArgs::class.java)
        pick(
            invoke,
            Intent(Intent.ACTION_CREATE_DOCUMENT)
                .setType("application/octet-stream")
                .putExtra(Intent.EXTRA_TITLE, args.fileName),
            "writeDocument",
        )
    }

    private fun pick(invoke: Invoke, intent: Intent, callback: String) {
        intent.addCategory(Intent.CATEGORY_OPENABLE)
        activity.runOnUiThread {
            try {
                startActivityForResult(invoke, intent, callback)
            } catch (_: Exception) {
                invoke.reject("Android could not open the document picker.")
            }
        }
    }

    @ActivityCallback
    fun readDocument(invoke: Invoke, result: ActivityResult) = transfer(invoke, result, false)

    @ActivityCallback
    fun writeDocument(invoke: Invoke, result: ActivityResult) = transfer(invoke, result, true)

    private fun transfer(invoke: Invoke, result: ActivityResult, exporting: Boolean) {
        if (result.resultCode != Activity.RESULT_OK) {
            invoke.resolve(JSObject().put("completed", false))
            return
        }
        val uri = result.data?.data
        if (uri == null) {
            invoke.reject("The document picker did not return a file.")
            return
        }
        io.execute {
            try {
                val args = invoke.parseArgs(VaultFileArgs::class.java)
                val file = File(args.path).canonicalFile
                val root = (if (exporting) activity.cacheDir else File(activity.applicationInfo.dataDir)).canonicalPath
                require(file.path.startsWith(root + File.separator))
                val resolver = activity.contentResolver
                if (exporting) {
                    val stream = resolver.openOutputStream(uri, "wt") ?: throw IOException()
                    stream.use { output -> file.inputStream().use { it.copyTo(output) } }
                } else {
                    val stream = resolver.openInputStream(uri) ?: throw IOException()
                    stream.use { input ->
                        file.outputStream().use { output ->
                            val buffer = ByteArray(65536)
                            var total = 0L
                            while (true) {
                                val count = input.read(buffer)
                                if (count < 0) break
                                total += count
                                if (total > 512L * 1024 * 1024) throw IOException("Vault exceeds 512 MB")
                                output.write(buffer, 0, count)
                            }
                            output.fd.sync()
                        }
                    }
                }
                invoke.resolve(JSObject().put("completed", true))
            } catch (_: Exception) {
                invoke.reject(if (exporting) "Could not finish writing the backup. Try a new file." else "Could not read the vault. Select a readable file under 512 MB.")
            }
        }
    }
}
