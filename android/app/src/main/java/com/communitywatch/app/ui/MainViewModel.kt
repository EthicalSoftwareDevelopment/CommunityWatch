package com.communitywatch.app.ui

import androidx.lifecycle.ViewModel
import com.communitywatch.app.p2p.P2PBridge
import dagger.hilt.android.lifecycle.HiltViewModel
import javax.inject.Inject

/** Exposes the P2P node state to the UI (used by the status chip). */
@HiltViewModel
class MainViewModel @Inject constructor(
    private val p2p: P2PBridge,
) : ViewModel() {
    val nodeState: P2PBridge.State get() = p2p.isRunning
}