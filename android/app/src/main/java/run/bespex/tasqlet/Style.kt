package run.bespex.tasqlet

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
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
fun Header(title: String, detail: String?) {
    val search = LocalOpenSearch.current
    // The same head as in Maillet: the logo and the title stand at the same place on every view, so nothing jumps.
    Row(Modifier.fillMaxWidth().padding(start = 0.dp, end = 4.dp, top = HEAD_TOP, bottom = 18.dp)) {
        Logo("TASQLET", stringResource(R.string.search_open), onClick = search)
        Column(Modifier.weight(1f).padding(start = 12.dp), horizontalAlignment = Alignment.End) {
            Text(
                title, fontWeight = FontWeight.Light, fontSize = 26.sp, lineHeight = 30.sp, letterSpacing = (-0.3).sp,
                textAlign = TextAlign.End, modifier = Modifier.paddingFromBaseline(top = LOGO_BASELINE),
            )
            if (detail != null) {
                Text(detail, color = tq.muted, fontSize = 13.sp, textAlign = TextAlign.End, modifier = Modifier.padding(top = 4.dp))
            }
        }
    }
}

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

/** The head of "Im Blick": the title and what is open; the number informs, it is no goal (A45). */
@Composable
fun TasksHeader(open: Int) {
    Header(
        stringResource(R.string.tab_tasks),
        if (open > 0) pluralStringResource(R.plurals.sub_open, open, open) else null,
    )
}

/** A section head: small, spaced capitals, the count on the right. */
@Composable
internal fun Label(text: String, count: Int, showCount: Boolean = count > 0, countText: String = count.toString()) {
    Row(Modifier.fillMaxWidth().padding(start = 6.dp, end = 6.dp, top = 30.dp, bottom = 12.dp)) {
        Text(
            text.uppercase(), color = tq.muted, fontSize = 12.sp, fontWeight = FontWeight.SemiBold,
            letterSpacing = 1.2.sp, modifier = Modifier.weight(1f),
        )
        if (showCount) Text(countText, color = tq.muted, fontSize = 12.sp, fontWeight = FontWeight.SemiBold)
    }
}
