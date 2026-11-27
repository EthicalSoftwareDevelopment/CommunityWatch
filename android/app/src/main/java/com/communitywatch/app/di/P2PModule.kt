package com.communitywatch.app.di

import com.communitywatch.app.p2p.P2PBridge
import com.communitywatch.app.p2p.UniFfiP2PBridge
import dagger.Binds
import dagger.Module
import dagger.hilt.InstallIn
import dagger.hilt.components.SingletonComponent
import javax.inject.Singleton

/**
 * Wires the [P2PBridge] interface to its UniFFI-backed implementation.
 *
 * Tests can swap in a fake without touching UI code.
 */
@Module
@InstallIn(SingletonComponent::class)
abstract class P2PModule {

    @Binds
    @Singleton
    abstract fun bindP2PBridge(impl: UniFfiP2PBridge): P2PBridge
}
