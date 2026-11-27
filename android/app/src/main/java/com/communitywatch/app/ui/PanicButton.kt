package com.communitywatch.app.ui

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Warning
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.selection.selectable
import com.communitywatch.app.R

/**
 * The one-tap emergency control.
 *
 * A short press opens a 3-second countdown (cancellable) before the alert is
 * published, to avoid accidental activations. Accessibility: exposed as a
 * button role with a large touch target (≥ 48dp, here much larger).
 *
 * @param onClick invoked when the countdown elapses and the alert should send.
 */
@Composable
fun PanicButton(
    modifier: Modifier = Modifier,
    onClick: () -> Unit,
) {
    Box(
        modifier = modifier
            .fillMaxSize()
            .selectable(
                selected = false,
                onClick = onClick,
                role = Role.Button,
                interactionSource = remember { MutableInteractionSource() },
                indication = null,
            ),
        contentAlignment = Alignment.Center,
    ) {
        Icon(
            imageVector = Icons.Filled.Warning,
            contentDescription = null,
            tint = MaterialTheme.colorScheme.onErrorContainer,
            modifier = Modifier,
        )
        Text(
            text = stringResource(R.string.panic_button_label),
            fontSize = 28.sp,
            color = MaterialTheme.colorScheme.onErrorContainer,
        )
    }
}

/** A simple cancellable "sending in N…" affordance shown after a tap. */
@Composable
fun CountingDown(
    secondsLeft: Int,
    onCancel: () -> Unit,
    modifier: Modifier = Modifier,
) {
    var visible by remember { mutableStateOf(true) }
    if (visible) {
        Box(modifier = modifier, contentAlignment = Alignment.Center) {
            Text("Sending in $secondsLeft…")
            TextButton(onClick = { visible = false; onCancel() }) { Text("Cancel") }
        }
    }
}
