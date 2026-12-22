package run.bespex.tasqlet

import run.bespex.tasqlet.kit.LocalInRail
import run.bespex.tasqlet.kit.LocalWide

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.paddingFromBaseline
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

// The app's own style (A34, A37, A38): what the user wrote in a serif, what the app says in the
// system sans; the head's title light.

/** Font of what the user wrote: titles, steps, notes. */
val TitleFont: FontFamily = FontFamily.Serif

/** Opens the search from the logo; provided by the app, so every head can carry the logo (A42). */
val LocalOpenSearch = androidx.compose.runtime.staticCompositionLocalOf<() -> Unit> { {} }

/** The day the ages are counted from; provided by the app, which looks again when it is opened. */
val LocalToday = androidx.compose.runtime.compositionLocalOf<java.time.LocalDate> { java.time.LocalDate.now() }

/** Space between the status bar and the head. */
val HEAD_TOP = 8.dp

/**
 * The head of a view: the logo on the left, which is the search field; on the right a [title] and
 * below it a line of [detail], right-aligned.
 */
@Composable
fun Header(title: String, detail: String?, trailing: (@Composable () -> Unit)? = null) {
    if (LocalWide.current) return WideHeader(title, detail, trailing)
    val search = LocalOpenSearch.current
    // The same head as in Maillet: the logo and the title stand at the same place on every view, so nothing jumps.
    Row(Modifier.fillMaxWidth().padding(start = 0.dp, end = 4.dp, top = HEAD_TOP, bottom = 12.dp)) {
        Logo("TASQLET", stringResource(R.string.search_open), onClick = search)
        Column(Modifier.weight(1f).padding(start = 12.dp), horizontalAlignment = Alignment.End) {
            Row {
                // A small symbol before the title, such as the cup of the coffee break (A48).
                if (trailing != null) Box(Modifier.padding(end = 6.dp)) { trailing() }
                Text(
                    title, fontWeight = FontWeight.Light, fontSize = 24.sp, lineHeight = 28.sp, letterSpacing = (-0.3).sp,
                    textAlign = TextAlign.End, modifier = Modifier.paddingFromBaseline(top = LOGO_BASELINE),
                )
            }
            if (detail != null) {
                Text(detail, color = tq.muted, fontSize = 12.5.sp, textAlign = TextAlign.End, modifier = Modifier.padding(top = 3.dp))
            }
        }
    }
}

/**
 * The head when the window is wide (A54): the logo stands in the rail, so only one line is left: the title on the left (with its
 * small symbol), the detail on the right. In a sub view the rail carries the title too; then only the detail is left.
 */
@Composable
private fun WideHeader(title: String, detail: String?, trailing: (@Composable () -> Unit)?) {
    val side = detail?.let { d -> @Composable { Text(d, color = tq.muted, fontSize = 13.sp, lineHeight = 18.sp, textAlign = TextAlign.End) } }
    if (LocalInRail.current) {
        if (side == null) { Box(Modifier.height(12.dp)); return }
        Box(Modifier.fillMaxWidth().padding(top = 10.dp, bottom = 10.dp, end = 4.dp).heightIn(min = 32.dp), contentAlignment = Alignment.CenterEnd) { side() }
        return
    }
    Row(Modifier.fillMaxWidth().padding(top = HEAD_TOP, bottom = 10.dp, end = 4.dp).heightIn(min = LOGO_BOX), verticalAlignment = Alignment.CenterVertically) {
        Text(title, fontWeight = FontWeight.Light, fontSize = 20.sp, lineHeight = 24.sp, letterSpacing = (-0.2).sp, maxLines = 1,
            modifier = Modifier.padding(start = 6.dp, end = 4.dp))
        if (trailing != null) trailing()
        Box(Modifier.weight(1f).padding(start = 12.dp), contentAlignment = Alignment.CenterEnd) { side?.invoke() }
    }
}

/** The way back in the rail of a sub view (A54): the angle of the logo. */
@Composable
fun BackMark(onBack: () -> Unit) = RailLogo(stringResource(R.string.back), back = true, onClick = onBack)

/** A sub view when the window is wide (A54): the rail at the left with the way back, the [title] and its [rail] buttons. */
@Composable
fun SubFrame(title: String?, onBack: () -> Unit, rail: (@Composable androidx.compose.foundation.layout.ColumnScope.() -> Unit)? = null, content: @Composable () -> Unit) =
    run.bespex.tasqlet.kit.SubFrame({ BackMark(onBack) }, title, rail, content)

/** Room kept free below a list: for the bar below, or a little when the bar stands at the left (A54). */
@Composable
fun barRoom(): androidx.compose.ui.unit.Dp = if (LocalWide.current) 32.dp else 120.dp

/**
 * How long something has waited or been set aside, in steps and without a verdict (A45, R2): "since today",
 * "since yesterday", "since 5 days", from eight weeks "since 9 weeks". Never a colour, never a deadline.
 */
@Composable
fun sinceText(ms: Long): String {
    val zone = java.time.ZoneId.systemDefault()
    val days = java.time.temporal.ChronoUnit.DAYS.between(
        java.time.Instant.ofEpochMilli(ms).atZone(zone).toLocalDate(), LocalToday.current,
    ).coerceAtLeast(0).toInt()
    return when {
        days == 0 -> stringResource(R.string.since_today)
        days == 1 -> stringResource(R.string.since_yesterday)
        days < 56 -> pluralStringResource(R.plurals.since_days, days, days)
        else -> pluralStringResource(R.plurals.since_weeks, days / 7, days / 7)
    }
}


/** A section head: small, spaced capitals, the count on the right. */
@Composable
internal fun Label(
    text: String,
    count: Int,
    showCount: Boolean = count > 0,
    countText: String = count.toString(),
    inset: Dp = 6.dp,
) {
    Row(Modifier.fillMaxWidth().padding(start = inset, end = inset, top = 22.dp, bottom = 9.dp)) {
        Text(
            text.uppercase(), color = tq.muted, fontSize = 11.5.sp, fontWeight = FontWeight.SemiBold,
            letterSpacing = 1.2.sp, modifier = Modifier.weight(1f),
        )
        if (showCount) Text(countText, color = tq.faint, fontSize = 11.5.sp, fontWeight = FontWeight.SemiBold)
    }
}
