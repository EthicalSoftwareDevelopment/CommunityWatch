package com.communitywatch.app.p2p

import kotlinx.coroutines.flow.Flow

/**
 * Platform-facing boundary over the Rust P2P core.
 *
 * The production implementation wraps the UniFFI-generated bindings (package
 * `uniffi.communitywatch`) that are produced from `rust/core`. Keeping the
 * domain layer behind this interface means UI code never touches JNI types and
 * the whole surface is trivial to fake in tests.
 */
interface P2PBridge {

    /** Whether the underlying node is running. */
    val isRunning: State

    /** Emitted for every verified, de-duplicated alert from the suburb topic. */
    fun alerts(): Flow<InboundAlert>

    /**
     * Start the node in client mode for the given suburb.
     *
     * @param suburbId a stable subphrase id (e.g. "melville-jhb").
     * @param secret the shared suburb secret (already exchanged out-of-band).
     */
    suspend fun start(suburbId: String, secret: ByteArray)

    /** Stop the node and release all connections. */
    suspend fun stop()

    /**
     * Publish a signed alert to the current suburb topic.
     * Returns the local nonce assigned to the message.
     */
    suspend fun publishAlert(alert: OutboundAlert): ULong

    /** A lightweight snapshot of the runner state. */
    enum class State { STOPPED, STARTING, RUNNING, ERROR }
}

/** An alert ready to be signed and broadcast. */
data class OutboundAlert(
    val type: AlertKind,
    val latitude: Double,
    val longitude: Double,
    val text: String? = null,
    val voiceClipCid: String? = null,
)

/** An alert received from a peer, already verified by the Rust core. */
data class InboundAlert(
    val type: AlertKind,
    val latitude: Double,
    val longitude: Double,
    val authorPeerId: String,
    val timestampMs: Long,
    val text: String?,
)

/** Mirrors `communitywatch_proto::AlertType`. */
enum class AlertKind { PANIC, REPORT, PATROL_CHECKIN }
