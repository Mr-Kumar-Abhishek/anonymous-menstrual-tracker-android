package com.anon.menstrualtracker

import android.app.Activity
import android.content.Intent
import android.os.Bundle
import android.text.InputType
import android.view.WindowManager
import android.widget.Button
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import android.widget.Toast
import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

class MainActivity : Activity() {
    companion object {
        private const val REQ_EXPORT_BACKUP = 3001
        private const val REQ_IMPORT_BACKUP = 3002
        private const val VAULT_FILE = "cycle_vault.amt"
    }

    private var currentPin: String? = null
    private var logJson: String = """{"entries":[]}"""

    private lateinit var summaryText: TextView
    private lateinit var statusText: TextView

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        // Prevent screenshots and hide sensitive health data from OS recents preview.
        window.setFlags(
            WindowManager.LayoutParams.FLAG_SECURE,
            WindowManager.LayoutParams.FLAG_SECURE
        )
        showUnlockScreen()
    }

    private fun vaultFile(): File = File(filesDir, VAULT_FILE)

    private fun showUnlockScreen() {
        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(48, 64, 48, 48)
        }
        val title = TextView(this).apply {
            text = getString(R.string.app_name)
            textSize = 24f
        }
        val subtitle = TextView(this).apply {
            text = if (vaultFile().exists()) {
                "Enter your PIN to decrypt local cycle vault"
            } else {
                "Create a PIN to encrypt your offline cycle vault"
            }
            setPadding(0, 16, 0, 24)
        }
        val pinInput = EditText(this).apply {
            hint = "PIN / Passphrase"
            inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_PASSWORD
        }
        val unlockBtn = Button(this).apply {
            text = if (vaultFile().exists()) "Unlock Vault" else "Create Encrypted Vault"
            setOnClickListener {
                val pin = pinInput.text.toString()
                if (pin.length < 4) {
                    Toast.makeText(this@MainActivity, "Use at least 4 characters", Toast.LENGTH_SHORT).show()
                    return@setOnClickListener
                }
                if (vaultFile().exists()) {
                    val bytes = vaultFile().readBytes()
                    val dec = CycleCoreBridge.nativeDecryptLog(bytes, pin)
                    if (dec == null) {
                        Toast.makeText(this@MainActivity, "Wrong PIN or corrupted vault", Toast.LENGTH_SHORT).show()
                        return@setOnClickListener
                    }
                    logJson = dec
                } else {
                    logJson = """{"entries":[]}"""
                    val enc = CycleCoreBridge.nativeEncryptLog(logJson, pin)
                    if (enc != null) vaultFile().writeBytes(enc)
                }
                currentPin = pin
                showDashboard()
            }
        }
        val disclaimer = TextView(this).apply {
            text = getString(R.string.non_medical_disclaimer)
            textSize = 12f
            setPadding(0, 32, 0, 0)
        }

        root.addView(title)
        root.addView(subtitle)
        root.addView(pinInput)
        root.addView(unlockBtn)
        root.addView(disclaimer)
        setContentView(ScrollView(this).apply { addView(root) })
    }

    private fun showDashboard() {
        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(40, 48, 40, 48)
        }
        val title = TextView(this).apply {
            text = "${getString(R.string.app_name)} (Offline & Encrypted)"
            textSize = 20f
        }
        summaryText = TextView(this).apply {
            setPadding(0, 20, 0, 20)
        }
        statusText = TextView(this).apply {
            setPadding(0, 8, 0, 16)
        }

        val logTodayBtn = Button(this).apply {
            text = "Log Period Today (Medium)"
            setOnClickListener { logToday() }
        }
        val exportBtn = Button(this).apply {
            text = "Export Encrypted Backup (.amt)"
            setOnClickListener {
                val intent = Intent(Intent.ACTION_CREATE_DOCUMENT).apply {
                    addCategory(Intent.CATEGORY_OPENABLE)
                    type = "application/octet-stream"
                    putExtra(Intent.EXTRA_TITLE, "cycle-backup.amt")
                }
                @Suppress("DEPRECATION")
                startActivityForResult(intent, REQ_EXPORT_BACKUP)
            }
        }
        val importBtn = Button(this).apply {
            text = "Import Encrypted Backup (.amt)"
            setOnClickListener {
                val intent = Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
                    addCategory(Intent.CATEGORY_OPENABLE)
                    type = "*/*"
                }
                @Suppress("DEPRECATION")
                startActivityForResult(intent, REQ_IMPORT_BACKUP)
            }
        }
        val wipeBtn = Button(this).apply {
            text = "Panic Wipe All Local Data"
            setOnClickListener {
                logJson = """{"entries":[]}"""
                vaultFile().delete()
                currentPin = null
                Toast.makeText(this@MainActivity, "All local data wiped", Toast.LENGTH_SHORT).show()
                showUnlockScreen()
            }
        }

        root.addView(title)
        root.addView(summaryText)
        root.addView(statusText)
        root.addView(logTodayBtn)
        root.addView(exportBtn)
        root.addView(importBtn)
        root.addView(wipeBtn)
        setContentView(ScrollView(this).apply { addView(root) })
        refreshSummary()
    }

    private fun logToday() {
        val today = SimpleDateFormat("yyyy-MM-dd", Locale.US).format(Date())
        val obj = JSONObject(logJson)
        val entries = obj.optJSONArray("entries") ?: JSONArray()
        val entry = JSONObject().apply {
            put("date", today)
            put("flow", "Medium")
            put("symptoms", JSONArray())
            put("notes", "")
        }
        entries.put(entry)
        obj.put("entries", entries)
        logJson = obj.toString()
        saveVault()
        refreshSummary()
    }

    private fun saveVault() {
        val pin = currentPin ?: return
        val enc = CycleCoreBridge.nativeEncryptLog(logJson, pin) ?: return
        vaultFile().writeBytes(enc)
    }

    private fun refreshSummary() {
        summaryText.text = CycleCoreBridge.nativePredictSummary(logJson)
            ?: getString(R.string.non_medical_disclaimer)
        val count = JSONObject(logJson).optJSONArray("entries")?.length() ?: 0
        statusText.text = "Encrypted entries stored locally: $count"
    }

    @Suppress("OVERRIDE_DEPRECATION")
    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        super.onActivityResult(requestCode, resultCode, data)
        if (resultCode != RESULT_OK || data?.data == null) return
        val uri = data.data!!
        val pin = currentPin ?: return

        when (requestCode) {
            REQ_EXPORT_BACKUP -> {
                val enc = CycleCoreBridge.nativeEncryptLog(logJson, pin) ?: return
                contentResolver.openOutputStream(uri)?.use { it.write(enc) }
                Toast.makeText(this, "Encrypted backup exported", Toast.LENGTH_SHORT).show()
            }
            REQ_IMPORT_BACKUP -> {
                val bytes = contentResolver.openInputStream(uri)?.use { it.readBytes() } ?: return
                val dec = CycleCoreBridge.nativeDecryptLog(bytes, pin)
                if (dec == null) {
                    Toast.makeText(this, "Wrong PIN or invalid backup", Toast.LENGTH_SHORT).show()
                } else {
                    logJson = dec
                    saveVault()
                    refreshSummary()
                    Toast.makeText(this, "Encrypted backup imported", Toast.LENGTH_SHORT).show()
                }
            }
        }
    }
}
