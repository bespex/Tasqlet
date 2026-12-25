package run.bespex.tasqlet

import run.bespex.tasqlet.kit.LocalInRail
import run.bespex.tasqlet.kit.LocalWide

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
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
import androidx.compose.ui.layout.layout
import androidx.compose.ui.semantics.Role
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
 * below it a line of [detail], right-aligned; with [onDetail] it leads somewhere.
 */
@Composable
fun Header(title: String, detail: String?, onDetail: (() -> Unit)? = null, trailing: (@Composable () -> Unit)? = null) {
    if (LocalWide.current) return WideHeader(title, detail, onDetail, trailing)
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
                DetailLine(detail, 12.5.sp, onDetail, Modifier.padding(top = 3.dp))
            }
        }
    }
}

/**
 * The head when the window is wide (A54): the logo stands in the rail, so only one line is left: the title on the left (with its
 * small symbol), the detail on the right. In a sub view the rail carries the title too; then only the detail is left.
 */
@Composable
private fun WideHeader(title: String, detail: String?, onDetail: (() -> Unit)?, trailing: (@Composable () -> Unit)?) {
    val side = detail?.let { d -> @Composable { DetailLine(d, 13.sp, onDetail) } }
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

/** The line below the title. As a way to somewhere it is higher to the touch, without moving the head. */
@Composable
private fun DetailLine(text: String, size: androidx.compose.ui.unit.TextUnit, onClick: (() -> Unit)?, modifier: Modifier = Modifier) {
    val touch = if (onClick == null) Modifier else Modifier
        .layout { measurable, constraints ->
            // 14 dp more to touch above and below, which the head does not notice.
            val extra = 14.dp.roundToPx()
            val placeable = measurable.measure(constraints.copy(minHeight = 0, maxHeight = androidx.compose.ui.unit.Constraints.Infinity))
            layout(placeable.width, placeable.height - 2 * extra) { placeable.place(0, -extra) }
        }
        .clip(RoundedCornerShape(10.dp)).clickable(role = Role.Button, onClick = onClick).padding(horizontal = 6.dp, vertical = 14.dp)
    Text(text + if (onClick == null) "" else " ›", color = tq.muted, fontSize = size, lineHeight = 18.sp, textAlign = TextAlign.End, modifier = modifier.then(touch))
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


/**
 * A noted day (`2026-12-26`) as on the desktop: "Heute", "Morgen", "Gestern", else "Fr, 27.11.". Only shown, never
 * judged (D2): no colour, no "overdue".
 */
@Composable
internal fun dayText(iso: String): String {
    val day = java.time.LocalDate.parse(iso)
    return when (java.time.temporal.ChronoUnit.DAYS.between(LocalToday.current, day)) {
        0L -> stringResource(R.string.day_today)
        1L -> stringResource(R.string.day_tomorrow)
        -1L -> stringResource(R.string.day_yesterday)
        else -> {
            val locale = androidx.compose.ui.platform.LocalConfiguration.current.locales[0]
            val weekday = day.dayOfWeek.getDisplayName(java.time.format.TextStyle.SHORT, locale).removeSuffix(".")
            "$weekday, %02d.%02d.".format(day.dayOfMonth, day.monthValue)
        }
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
