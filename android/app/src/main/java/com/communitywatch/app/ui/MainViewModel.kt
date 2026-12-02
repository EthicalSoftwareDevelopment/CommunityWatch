package com.communitywatch.app.ui

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.lifecycle.ViewModel
import com.communitywatch.app.p2p.AlertKind
import com.communitywatch.app.p2p.OutboundAlert
import com.communitywatch.app.p2p.P2PBridge
import dagger.hilt.android.lifecycle.HiltViewModel
import javax.inject.Inject

/** A crime pin shown on the map. */
data class Pin(val latitude: Double, val longitude: Double)

@HiltViewModel
class MainViewModel @Inject constructor(
    private val p2p: P2PBridge,
) : ViewModel() {

    var nodeState: P2PBridge.State by mutableStateOf(p2p.isRunning)
        private set

    /** Every pin placed on the map (from an alert or a manual map tap). */
    val pins = mutableStateListOf<Pin>()

    fun addPin(latitude: Double, longitude: Double) {
        pins.add(Pin(latitude, longitude))
    }

    /**
     * Builds and signs a location alert over the FFI (starting the node on first
     * use) and records the alert location as a pin on the map.
     */
    suspend fun sendLocationAlert(latitude: Double, longitude: Double): ULong {
        if (p2p.isRunning == P2PBridge.State.STOPPED) {
            p2p.start(DEMO_SUBURB_ID, DEMO_SECRET)
            nodeState = p2p.isRunning
        }
        val nonce = p2p.publishAlert(
            OutboundAlert(
                type = AlertKind.REPORT,
                latitude = latitude,
                longitude = longitude,
                text = "Location alert",
            ),
        )
        addPin(latitude, longitude)
        return nonce
    }

    private companion object {
        const val DEMO_SUBURB_ID = "melville-jhb"
        val DEMO_SECRET = "demo-suburb-secret".toByteArray()
    }
}