package com.communitywatch.app.p2p

import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.channels.BufferOverflow
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.asSharedFlow
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import uniffi.communitywatch_ffi.SuburbConfig
import uniffi.communitywatch_ffi.SuburbNode
import uniffi.communitywatch_ffi.WatchNode
import java.util.concurrent.atomic.AtomicLong
import javax.inject.Inject
import javax.inject.Singleton
import uniffi.communitywatch_ffi.AlertKind as FfiAlertKind
import uniffi.communitywatch_ffi.NodeMode as FfiNodeMode

/**
 * Production [P2PBridge] backed by the UniFFI-generated bindings from
 * `communitywatch-ffi`.
 *
 * The Rust side owns a dedicated tokio runtime; we poll its event queue on an
 * IO coroutine and translate mesh events into domain events. Because
 * `SuburbNode.pollEvent` blocks (up to the timeout) on the Rust side, all calls
 * run on [Dispatchers.IO].
 */
@Singleton
class UniFfiP2PBridge @Inject constructor() : P2PBridge {

    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.IO)
    private val nonce = AtomicLong(0)

    private val _alerts = MutableSharedFlow<InboundAlert>(
        extraBufferCapacity = 32,
        onBufferOverflow = BufferOverflow.DROP_OLDEST,
    )

    @Volatile
    private var state: P2PBridge.State = P2PBridge.State.STOPPED

    private var socket: SuburbNode? = null
    private var crypto: WatchNode? = null
    private var pump: Job? = null

    override val isRunning: P2PBridge.State
        get() = state

    override suspend fun start(suburbId: String, secret: ByteArray) {
        state = P2PBridge.State.STARTING
        try {
            val config = SuburbConfig(
                suburbId = suburbId,
                secret = secret,
                mode = FfiNodeMode.CLIENT,
                bootstrapPeers = emptyList(),
                enableMdns = true,
            )
            // A separate crypto handle keeps signing primitives available even
            // before the swarm finishes bootstrapping.
            crypto = WatchNode(config)

            val node = SuburbNode.start(config)
            node.listen("/ip4/0.0.0.0/tcp/0")
            socket = node
            state = P2PBridge.State.RUNNING
            startEventPump(node)
        } catch (t: Throwable) {
            state = P2PBridge.State.ERROR
            throw t
        }
    }

    private fun startEventPump(node: SuburbNode) {
        pump?.cancel()
        pump = scope.launch {
            while (isActive) {
                val event = node.pollEvent(POLL_TIMEOUT_MS)
                if (event == null) continue
                onMeshEvent(event.kind, event.peerId, event.address)
            }
        }
    }

    /**
     * Handles a single mesh event.
     *
     * Phase 0 only tracks connectivity. GossipSub alert delivery (translating
     * inbound payloads into [InboundAlert] emissions) is added in Phase 1.
     */
    private fun onMeshEvent(kind: String, peerId: String?, address: String?) {
        when (kind) {
            "listening" -> Unit
            "discovered" -> Unit
            "connected" -> Unit
            "disconnected" -> Unit
            else -> Unit
        }
    }

    override suspend fun stop() {
        pump?.cancel()
        pump = null
        socket?.close()
        socket = null
        crypto = null
        state = P2PBridge.State.STOPPED
    }

    override fun alerts(): Flow<InboundAlert> = _alerts.asSharedFlow()

    override suspend fun publishAlert(alert: OutboundAlert): ULong {
        val handle = crypto ?: error("node is not started")
        val n = nonce.incrementAndGet().toULong()
        // Exercises the real signing path now; publishing the signed bytes on
        // the suburb GossipSub topic is wired in Phase 1.
        handle.createAlert(
            kind = alert.type.toFfi(),
            latitude = alert.latitude,
            longitude = alert.longitude,
            text = alert.text,
            nonce = n,
        )
        return n
    }

    private fun AlertKind.toFfi(): FfiAlertKind = when (this) {
        AlertKind.PANIC -> FfiAlertKind.PANIC
        AlertKind.REPORT -> FfiAlertKind.REPORT
        AlertKind.PATROL_CHECKIN -> FfiAlertKind.PATROL_CHECKIN
    }

    private companion object {
        const val POLL_TIMEOUT_MS = 2_000UL
    }
}
