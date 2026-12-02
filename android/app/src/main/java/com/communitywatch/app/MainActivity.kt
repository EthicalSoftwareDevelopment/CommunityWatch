package com.communitywatch.app

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import com.communitywatch.app.ui.CommunityWatchApp
import com.communitywatch.app.ui.theme.CommunityWatchTheme
import dagger.hilt.android.AndroidEntryPoint

/** Single-activity host for the tabbed CommunityWatch app. */
@AndroidEntryPoint
class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        setContent {
            CommunityWatchTheme {
                CommunityWatchApp()
            }
        }
    }
}