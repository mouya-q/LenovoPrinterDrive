package dev.mouya.lenovoprinter

import android.net.nsd.DiscoveryRequest
import android.net.nsd.NsdManager
import android.net.nsd.NsdServiceInfo
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.os.ext.SdkExtensions
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalContext
import java.util.concurrent.Executor
import java.util.concurrent.atomic.AtomicBoolean

internal data class PrinterServiceSelection(
    val name: String,
    val serviceType: String,
    val hostAddress: String,
    val port: Int,
)

private const val PRINTER_SERVICE_TYPE = "_printer._tcp."

@Composable
internal fun rememberSystemPrinterPicker(
    onSelected: (PrinterServiceSelection) -> Unit,
    onStatus: (String) -> Unit,
): () -> Unit {
    val context = LocalContext.current
    val manager = remember(context) {
        runCatching {
            context.getSystemService(NsdManager::class.java)
        }.getOrNull()
    }
    val latestOnSelected by rememberUpdatedState(onSelected)
    val latestOnStatus by rememberUpdatedState(onStatus)
    val callbackExecutor = remember {
        Executor { command -> Handler(Looper.getMainLooper()).post(command) }
    }
    var activeCallback by remember {
        mutableStateOf<NsdManager.ServiceInfoCallback?>(null)
    }

    DisposableEffect(manager) {
        onDispose {
            val callback = activeCallback
            if (callback != null && manager != null) {
                runCatching { manager.unregisterServiceInfoCallback(callback) }
            }
        }
    }

    return remember(manager, callbackExecutor) {
        {
            if (manager == null) {
                latestOnStatus(
                    "Printer discovery is unavailable. Check the app's network permission or enter the address manually.",
                )
            } else if (!supportsSystemPrinterPicker()) {
                latestOnStatus(
                    "The system printer picker is unavailable. Enter the printer address manually.",
                )
            } else if (activeCallback != null) {
                latestOnStatus("The printer picker is already open.")
            } else {
                val selectionMade = AtomicBoolean(false)
                val callback = object : NsdManager.ServiceInfoCallback {
                    override fun onServiceInfoCallbackRegistrationFailed(errorCode: Int) {
                        activeCallback = null
                        latestOnStatus("Printer discovery failed (" + errorCode + ").")
                    }

                    override fun onServiceInfoCallbackUnregistered() {
                        activeCallback = null
                        if (!selectionMade.get()) {
                            latestOnStatus("Printer selection cancelled.")
                        }
                    }

                    override fun onServiceLost() = Unit

                    override fun onServiceLost(serviceInfo: NsdServiceInfo) {
                        latestOnStatus("The selected printer service is no longer available.")
                    }

                    override fun onServiceUpdated(serviceInfo: NsdServiceInfo) {
                        val address = serviceInfo.hostAddresses.firstOrNull()?.hostAddress
                        if (address.isNullOrBlank()) {
                            latestOnStatus(
                                "The selected service did not provide an IP address.",
                            )
                            return
                        }

                        selectionMade.set(true)
                        latestOnSelected(
                            PrinterServiceSelection(
                                name = serviceInfo.serviceName.orEmpty(),
                                serviceType = serviceInfo.serviceType.orEmpty(),
                                hostAddress = address,
                                port = serviceInfo.port,
                            ),
                        )
                        latestOnStatus(
                            "Service selected. Connection and print protocol have not been tested.",
                        )
                    }
                }

                activeCallback = callback
                latestOnStatus("Choose a printer in the Android system picker.")
                runCatching {
                    val request = DiscoveryRequest.Builder(PRINTER_SERVICE_TYPE)
                        .setFlags(DiscoveryRequest.FLAG_SHOW_PICKER)
                        .build()
                    manager.registerServiceInfoCallback(
                        request,
                        callbackExecutor,
                        callback,
                    )
                }.onFailure { failure ->
                    activeCallback = null
                    latestOnStatus(
                        "Could not open printer discovery: " + failure.message.orEmpty(),
                    )
                }
            }
        }
    }
}

private fun supportsSystemPrinterPicker(): Boolean {
    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU) return false
    return SdkExtensions.getExtensionVersion(Build.VERSION_CODES.TIRAMISU) >= 22
}
