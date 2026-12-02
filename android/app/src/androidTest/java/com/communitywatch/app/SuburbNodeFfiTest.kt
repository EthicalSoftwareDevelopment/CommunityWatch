package com.communitywatch.app

import androidx.test.ext.junit.runners.AndroidJUnit4
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import uniffi.communitywatch_ffi.AlertKind
import uniffi.communitywatch_ffi.NodeMode
import uniffi.communitywatch_ffi.SuburbConfig
import uniffi.communitywatch_ffi.SuburbNode
import uniffi.communitywatch_ffi.WatchNode

/**
 * On-device verification that the packaged libcommunitywatch_ffi.so loads and the
 * UniFFI node lifecycle (start/listen/stop) and crypto round-trip both work.
 */
@RunWith(AndroidJUnit4::class)
class SuburbNodeFfiTest {

    private fun config() = SuburbConfig(
        suburbId = "melville-jhb",
        secret = "secret".toByteArray(),
        mode = NodeMode.CLIENT,
        bootstrapPeers = emptyList(),
        enableMdns = false,
    )

    @Test
    fun nodeStartsListensAndStops() {
        val node = SuburbNode.start(config())
        try {
            node.listen("/ip4/127.0.0.1/tcp/0")
            assertTrue("peer id empty", node.localPeerId().isNotEmpty())
            assertTrue(
                "unexpected topic: " + node.gossipTopic(),
                node.gossipTopic().startsWith("/suburb-watch/gossip/"),
            )
        } finally {
            node.close()
        }
    }

    @Test
    fun alertSignAndVerifyRoundTrips() {
        val node = WatchNode(config())
        try {
            val bytes = node.createAlert(AlertKind.PANIC, -26.2, 28.0, "help", 1uL)
            node.verifyAlert(bytes) // throws FfiException if invalid
            assertTrue(node.gossipTopic().startsWith("/suburb-watch/gossip/"))
        } finally {
            node.close()
        }
    }
}