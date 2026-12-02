// Root build file - declares plugins for all modules without applying them.
// NOTE: AGP 9.x has built-in Kotlin, so org.jetbrains.kotlin.android is not applied,
// but the Compose Compiler plugin is still required when Compose is enabled.
plugins {
    alias(libs.plugins.android.application) apply false
    alias(libs.plugins.kotlin.compose) apply false
    alias(libs.plugins.ksp) apply false
    alias(libs.plugins.hilt) apply false
}