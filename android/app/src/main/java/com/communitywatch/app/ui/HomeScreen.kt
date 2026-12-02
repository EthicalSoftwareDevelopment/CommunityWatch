package com.communitywatch.app.ui

import android.Manifest
import android.annotation.SuppressLint
import android.content.Context
import android.content.pm.PackageManager
import android.location.Location
import android.location.LocationManager
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.core.content.ContextCompat
import com.communitywatch.app.R
import com.communitywatch.app.p2p.P2PBridge
import com.communitywatch.app.ui.theme.SkyBlue

/** Fallback coordinates (Johannesburg CBD) used if no location fix is available. */
private const val FALLBACK_LAT = -26.2041
private const val FALLBACK_LNG = 28.0473

@Composable
fun HomeScreen(
    nodeState: P2PBridge.State,
    onSendAlert: (Double, Double) -> Unit,
    onPermissionDenied: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val context = LocalContext.current

    val permissionLauncher = rememberLauncherForActivityResult(
        ActivityResultContracts.RequestMultiplePermissions(),
    ) { grants ->
        if (grants.values.any { it }) {
            val loc = lastKnownLocation(context)
            onSendAlert(loc?.latitude ?: FALLBACK_LAT, loc?.longitude ?: FALLBACK_LNG)
        } else {
            onPermissionDenied()
        }
    }

    fun onAlertClick() {
        val fine = ContextCompat.checkSelfPermission(context, Manifest.permission.ACCESS_FINE_LOCATION) == PackageManager.PERMISSION_GRANTED
        val coarse = ContextCompat.checkSelfPermission(context, Manifest.permission.ACCESS_COARSE_LOCATION) == PackageManager.PERMISSION_GRANTED
        if (fine || coarse) {
            val loc = lastKnownLocation(context)
            onSendAlert(loc?.latitude ?: FALLBACK_LAT, loc?.longitude ?: FALLBACK_LNG)
        } else {
            permissionLauncher.launch(
                arrayOf(
                    Manifest.permission.ACCESS_FINE_LOCATION,
                    Manifest.permission.ACCESS_COARSE_LOCATION,
                ),
            )
        }
    }

    Box(
        modifier = modifier
            .fillMaxSize()
            .background(SkyBlue),
    ) {
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(24.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            Spacer(Modifier.weight(1f))
            Text(
                text = stringResource(R.string.app_name),
                style = MaterialTheme.typography.headlineLarge,
                fontWeight = FontWeight.Bold,
            )
            Spacer(Modifier.height(8.dp))
            Text(
                text = stringResource(R.string.demo_banner),
                style = MaterialTheme.typography.bodySmall,
                textAlign = TextAlign.Center,
            )
            Spacer(Modifier.height(20.dp))
            NodeStatusChip(nodeState)
            Spacer(Modifier.height(40.dp))
            AlertButton(onClick = { onAlertClick() })
            Spacer(Modifier.height(16.dp))
            Text(
                text = stringResource(R.string.alert_hint),
                style = MaterialTheme.typography.bodyMedium,
                textAlign = TextAlign.Center,
            )
            Spacer(Modifier.weight(1f))
        }
    }
}

@SuppressLint("MissingPermission")
private fun lastKnownLocation(context: Context): Location? {
    val lm = context.getSystemService(Context.LOCATION_SERVICE) as? LocationManager ?: return null
    val providers = listOf(
        LocationManager.GPS_PROVIDER,
        LocationManager.NETWORK_PROVIDER,
        LocationManager.PASSIVE_PROVIDER,
    )
    return providers
        .mapNotNull { p -> runCatching { lm.getLastKnownLocation(p) }.getOrNull() }
        .maxByOrNull { it.time }
}

@Composable
private fun NodeStatusChip(state: P2PBridge.State) {
    val labelRes: Int
    val color: Color
    when (state) {
        P2PBridge.State.RUNNING -> { labelRes = R.string.node_online; color = Color(0xFF2E7D32) }
        P2PBridge.State.STARTING -> { labelRes = R.string.node_starting; color = Color(0xFFF9A825) }
        P2PBridge.State.ERROR -> { labelRes = R.string.node_error; color = Color(0xFFC62828) }
        P2PBridge.State.STOPPED -> { labelRes = R.string.node_offline; color = Color(0xFF616161) }
    }
    Surface(color = color.copy(alpha = 0.14f), shape = RoundedCornerShape(50)) {
        Row(
            modifier = Modifier.padding(horizontal = 12.dp, vertical = 6.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Box(
                Modifier
                    .size(8.dp)
                    .clip(CircleShape)
                    .background(color),
            )
            Spacer(Modifier.width(8.dp))
            Text(
                text = stringResource(labelRes),
                style = MaterialTheme.typography.labelMedium,
                color = color,
            )
        }
    }
}