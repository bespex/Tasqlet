package run.bespex.tasqlet

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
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

/**
 * The head of a view: "TASQLET" with a short accent stroke on the left; on the right a [title]
 * and below it a line of [detail], right-aligned.
 */
@Composable
fun Header(title: String, detail: String?) {
    Row(Modifier.fillMaxWidth().padding(start = 4.dp, end = 4.dp, top = 4.dp, bottom = 22.dp)) {
        Column {
            Text("TASQLET", fontSize = 12.sp, fontWeight = FontWeight.Bold, letterSpacing = 3.sp, color = tq.ink)
            Box(Modifier.padding(top = 8.dp).width(28.dp).height(3.dp).clip(RoundedCornerShape(2.dp)).background(tq.accent))
        }
        Column(Modifier.weight(1f).padding(start = 16.dp), horizontalAlignment = Alignment.End) {
            Text(
                title, fontWeight = FontWeight.Light, fontSize = 26.sp, lineHeight = 30.sp, letterSpacing = (-0.3).sp,
                textAlign = TextAlign.End,
            )
            if (detail != null) {
                Text(detail, color = tq.muted, fontSize = 13.sp, textAlign = TextAlign.End, modifier = Modifier.padding(top = 4.dp))
            }
        }
    }
}

/** The head of the task view: the question of the moment and the count (A34). */
@Composable
fun TasksHeader(focus: Int, between: Int, ready: Boolean) {
    val title = stringResource(
        when {
            focus == 0 -> R.string.sub_free
            ready -> R.string.q_ready
            else -> R.string.q_now
        },
    )
    // With nothing in focus the title says so; the line below only counts what is left.
    val f = if (focus > 0) pluralStringResource(R.plurals.sub_focus, focus, focus) else null
    val b = if (between > 0) pluralStringResource(R.plurals.sub_between, between, between) else null
    Header(title, listOfNotNull(f, b).joinToString(" · ").ifEmpty { null })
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
