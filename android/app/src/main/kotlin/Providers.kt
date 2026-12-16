package io.github.reiwand

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import java.text.DateFormat
import java.util.Date
import org.json.JSONArray
import org.json.JSONObject

fun Main.report(reply: Any?) {
    val got = (reply as? JSONArray)?.let { list -> (0 until list.length()).sumOf { list.getJSONObject(it).optInt("brought") } } ?: 0
    toast(if (got == 0) getString(R.string.provider_nothing) else resources.getQuantityString(R.plurals.provider_got, got, got))
    changed()
}

@Composable
fun Providers(main: Main, shown: JSONObject, run: Run, library: (String) -> Unit) {
    var adding by remember { mutableStateOf<JSONObject?>(null) }
    val kinds = shown.optJSONArray("kinds").objects()
    Group(stringResource(R.string.providers))
    WhatIs(
        stringResource(R.string.providers_intro),
        stringResource(if (shown.optString("network") == "any") R.string.provider_network_any else R.string.provider_network_wifi),
    )
    shown.optJSONArray("providers").objects().forEach { provider ->
        Provider(main, provider, kinds.firstOrNull { it.getString("kind") == provider.getString("kind") }, run, library)
    }
    Group(stringResource(R.string.provider_add_title))
    val cut = cut()
    Column(Modifier.fillMaxWidth().padding(horizontal = Measure.margin, vertical = Measure.e2), Arrangement.spacedBy(Measure.e3)) {
        kinds.forEach { kind -> QuietAction({ adding = kind }, Modifier.fillMaxWidth(), enabled = !cut) { Text(kindName(kind.getString("kind"), kind)) } }
    }
    if (cut) Why(stringResource(R.string.private_no_connect))
    adding?.let { ProviderForm(main, it, null, run) { adding = null } }
}

@Composable
private fun Provider(main: Main, provider: JSONObject, kind: JSONObject?, run: Run, library: (String) -> Unit) {
    var editing by remember { mutableStateOf(false) }
    var removing by remember { mutableStateOf(false) }
    var crediting by remember { mutableStateOf(false) }
    val (id, name) = provider.getString("id") to provider.getString("kind")
    val on = provider.optBoolean("on")
    val downloading = stringResource(R.string.provider_downloading)
    val count = provider.optInt("count")
    Column(Modifier.padding(16.dp, 8.dp), Arrangement.spacedBy(4.dp)) {
        Text(kindName(name, kind) + if (id != name.removePrefix(PLUGIN)) " ($id)" else "", style = MaterialTheme.typography.titleMedium)
        val error = provider.optJSONObject("last_error")?.let(::refusal)?.let(main::told)
        val last = provider.optLong("last_sync")
        val time = DateFormat.getDateTimeInstance(DateFormat.SHORT, DateFormat.SHORT).format(Date(last * 1000))
        Text(if (last > 0) stringResource(R.string.provider_last, time, count) else stringResource(R.string.provider_never))
        error?.let { Text(it, color = MaterialTheme.colorScheme.error) }
        Toggle(stringResource(R.string.provider_turn_on), on) { now ->
            run(if (now) downloading else "") {
                account("provider_on", "id" to id, "on" to now)
                if (now) main.report(account("provider_sync", "id" to id, "force" to true))
            }
        }
        if (provider.optBoolean("plain")) Note(stringResource(R.string.provider_plain), MaterialTheme.colorScheme.error)
        kind?.let { Note(stringResource(kindSentWords(name), sentTo(it, provider.optJSONArray("hosts").strings())), Color.Unspecified) }
        val credited = provider.optJSONArray("credits").objects().isNotEmpty()
        val cut = Net.cut.value
        Row(horizontalArrangement = Arrangement.spacedBy(4.dp)) {
            WordAction({ run(downloading) { main.report(account("provider_sync", "id" to id, "force" to true)) } }, enabled = on && !cut) { Text(stringResource(R.string.provider_sync)) }
            WordAction({ library("tag:from-$id") }, enabled = count > 0) { Text(stringResource(R.string.provider_see, count)) }
        }
        Row(horizontalArrangement = Arrangement.spacedBy(4.dp)) {
            WordAction({ editing = true }, enabled = kind != null) { Text(stringResource(R.string.provider_options)) }
            WordAction({ crediting = true }, enabled = credited) { Text(stringResource(R.string.provider_credits)) }
            WordAction({ removing = true }) { Text(stringResource(R.string.remove)) }
        }
        val reasons = listOfNotNull(
            stringResource(R.string.private_no_connect).takeIf { on && cut },
            stringResource(R.string.provider_sync_why).takeIf { !on },
            stringResource(R.string.provider_see_why).takeIf { count == 0 },
            stringResource(R.string.provider_options_why).takeIf { kind == null },
            stringResource(R.string.provider_credits_why).takeIf { !credited },
        )
        if (reasons.isNotEmpty()) Why(reasons.joinToString(" · ") { it.replaceFirstChar(Char::lowercase) }.replaceFirstChar(Char::uppercase), Modifier.padding(start = 0.dp))
    }
    if (editing && kind != null) ProviderForm(main, kind, provider, run) { editing = false }
    if (crediting) Credits(provider.optJSONArray("credits").objects()) { crediting = false }
    if (removing) Removing(id, run) { removing = false }
}

@Composable
private fun Credits(credits: List<JSONObject>, close: () -> Unit) = Sheet(close, stringResource(R.string.provider_credits)) {
    Column(Modifier.weight(1f, fill = false).verticalScroll(rememberScrollState()).padding(horizontal = Measure.margin), Arrangement.spacedBy(Measure.e2)) {
        credits.forEach { credit ->
            val attribution = credit.takeUnless { it.isNull("attribution") }?.optString("attribution")?.ifEmpty { null }
            val license = credit.takeUnless { it.isNull("license") }?.optString("license")?.ifEmpty { null }
            Text(listOfNotNull(credit.optString("title"), attribution, license).joinToString(" · "), style = Type.text)
        }
    }
    QuietAction(close, Modifier.fillMaxWidth().padding(start = Measure.margin, end = Measure.margin, top = Measure.e4)) { Text(stringResource(R.string.close)) }
}

@Composable
private fun Removing(id: String, run: Run, close: () -> Unit) {
    var purge by remember { mutableStateOf(false) }
    Sheet(close, stringResource(R.string.provider_remove_question)) {
        Toggle(stringResource(R.string.provider_remove_pictures), purge) { purge = it }
        Row(Modifier.fillMaxWidth().padding(start = Measure.margin, end = Measure.margin, top = Measure.e4), Arrangement.spacedBy(Measure.e2)) {
            QuietAction(close, Modifier.weight(1f)) { Text(stringResource(R.string.cancel)) }
            Action({ close(); run("") { account("provider_remove", "id" to id, "purge" to purge) } }, Modifier.weight(1f), kind = Kind.Remove) {
                Text(stringResource(R.string.remove))
            }
        }
    }
}
