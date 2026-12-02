package com.communitywatch.app.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.Chat
import androidx.compose.material.icons.filled.Home
import androidx.compose.material.icons.filled.Place
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.Scaffold
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.hilt.navigation.compose.hiltViewModel
import com.communitywatch.app.R
import com.communitywatch.app.ui.theme.SkyBlue
import kotlinx.coroutines.launch

private enum class Tab(val labelRes: Int, val icon: ImageVector) {
    HOME(R.string.tab_home, Icons.Filled.Home),
    FORUM(R.string.tab_forum, Icons.AutoMirrored.Filled.Chat),
    MAP(R.string.tab_map, Icons.Filled.Place),
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun CommunityWatchApp(viewModel: MainViewModel = hiltViewModel()) {
    var tab by remember { mutableStateOf(Tab.HOME) }
    val snackbarHostState = remember { SnackbarHostState() }
    val scope = rememberCoroutineScope()
    val context = LocalContext.current

    Scaffold(
        topBar = { TopAppBar(title = { Text(stringResource(R.string.app_name)) }) },
        bottomBar = {
            NavigationBar {
                Tab.entries.forEach { t ->
                    NavigationBarItem(
                        selected = tab == t,
                        onClick = { tab = t },
                        icon = { Icon(t.icon, contentDescription = null) },
                        label = { Text(stringResource(t.labelRes)) },
                    )
                }
            }
        },
        snackbarHost = { SnackbarHost(snackbarHostState) },
    ) { padding ->
        // Shared pale sky-blue background for every tab (Home / Forum / Map).
        Box(
            Modifier
                .fillMaxSize()
                .background(SkyBlue)
                .padding(padding),
        ) {
            when (tab) {
                Tab.HOME -> HomeScreen(
                    nodeState = viewModel.nodeState,
                    onSendAlert = { lat, lng ->
                        scope.launch {
                            val result = runCatching { viewModel.sendLocationAlert(lat, lng) }
                            val message = result.fold(
                                onSuccess = { context.getString(R.string.alert_sent, lat, lng) },
                                onFailure = { context.getString(R.string.alert_failed, it.message ?: "unknown") },
                            )
                            snackbarHostState.showSnackbar(message)
                        }
                    },
                    onPermissionDenied = {
                        scope.launch {
                            snackbarHostState.showSnackbar(context.getString(R.string.alert_no_permission))
                        }
                    },
                )
                Tab.FORUM -> ForumScreen()
                Tab.MAP -> MapScreen(
                    pins = viewModel.pins,
                    onAddPin = viewModel::addPin,
                )
            }
        }
    }
}