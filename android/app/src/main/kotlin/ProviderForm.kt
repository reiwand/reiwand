package io.github.reiwand

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.input.KeyboardType
import org.json.JSONObject

fun sentTo(kind: JSONObject, hosts: List<String>) =
    hosts.joinToString(", ").ifEmpty { null } ?: kind.optString("kind")

@Composable
fun ProviderForm(main: Main, kind: JSONObject, current: JSONObject?, run: Run, close: () -> Unit) {
    val name = kind.getString("kind")
    val fields = kind.getJSONArray("options").objects()
    val values = remember { mutableStateMapOf<String, String>().apply { fields.forEach { put(it.getString("key"), current?.optJSONObject("options")?.optString(it.getString("key")) ?: it.getString("default")) } } }
    val secret = kind.optJSONObject("secret")
    var typed by remember { mutableStateOf("") }
    var on by remember { mutableStateOf(false) }
    var problem by remember { mutableStateOf<String?>(null) }
    val hosts = kind.optJSONArray("hosts").strings().ifEmpty { listOf(hostOf(values["url"] ?: values["server"].orEmpty())).filter(String::isNotEmpty) }
    val downloading = stringResource(R.string.provider_downloading)
    fun save() = run(if (on) downloading else "") {
        try {
            val id = current?.getString("id") ?: account("provider_add", "kind" to name, "options" to JSONObject(values.toMap()), "secret" to typed, "on" to on) as String
            if (current != null) {
                fields.map { it.getString("key") }.filter { values[it] != current.optJSONObject("options")?.optString(it) }.forEach { account("provider_set", "id" to id, "key" to it, "value" to values[it]) }
                if (typed.isNotEmpty()) account("provider_secret", "id" to id, "secret" to typed)
            }
            close()
            if (on) main.report(account("provider_sync", "id" to id, "force" to true))
        } catch (e: Refused) {
            problem = main.told(e)
        }
    }
    val foot = Modifier.padding(horizontal = Measure.margin)
    Sheet(close, kindName(name, kind)) {
        Column(Modifier.weight(1f, fill = false).verticalScroll(rememberScrollState()), Arrangement.spacedBy(Measure.e2)) {
            Text(kindAbout(name, kind), foot, tones.mist, style = Type.text)
            fields.forEach { field ->
                val key = field.getString("key")
                val label = fieldLabel(field)
                if (field.getString("type") == "bool") {
                    Toggle(label, values[key] == "true") { values[key] = it.toString() }
                } else if (field.getString("type") == "pick") {
                    val options = field.optJSONArray("values").strings().map { it to (valueLabel(key, it)?.let { id -> stringResource(id) } ?: it) }
                    Choices(label, options, values[key].orEmpty()) { values[key] = it }
                } else {
                    val number = if (field.getString("type") == "int") KeyboardType.Number else if (field.getString("type") == "url") KeyboardType.Uri else KeyboardType.Text
                    val range = fieldRange(field)?.let { (low, high) -> stringResource(R.string.option_range, low, high) }
                        ?: stringResource(R.string.option_market_example).takeIf { key == "market" }
                    TextBox(label, values[key].orEmpty(), { values[key] = it; problem = null }, example = range, kind = number)
                }
            }
            secret?.let {
                val label = if (plugged(name)) it.getString("name") else stringResource(if (it.getString("name") == "password") R.string.secret_password else R.string.secret_key)
                val hint = if (it.getBoolean("required")) null else stringResource(R.string.secret_optional)
                val held = current?.optJSONObject("secret")?.optBoolean("held") == true
                val kept = stringResource(R.string.secret_kept).takeIf { held }
                TextBox(listOfNotNull(label, hint).joinToString(" · "), typed, { typed = it; problem = null }, example = kept, hidden = true)
            }
            if (fields.any { it.getString("type") == "url" && values[it.getString("key")].orEmpty().trim().startsWith("http://") }) {
                Text(stringResource(R.string.provider_plain), foot, tones.coral, style = Type.foot)
            }
            Text(stringResource(kindSentWords(name), sentTo(kind, hosts)), foot, tones.mist, style = Type.foot)
            if (current == null) Toggle(stringResource(R.string.provider_turn_on), on) { on = it }
            problem?.let { Text(it, foot, tones.coral, style = Type.foot) }
        }
        Row(Modifier.fillMaxWidth().padding(start = Measure.margin, end = Measure.margin, top = Measure.e4), Arrangement.spacedBy(Measure.e2)) {
            QuietAction(close, Modifier.weight(1f)) { Text(stringResource(R.string.cancel)) }
            Action(::save, Modifier.weight(1f)) { Text(stringResource(if (current == null) R.string.provider_add else R.string.provider_save)) }
        }
    }
}
