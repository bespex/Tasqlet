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
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

// The app's own style (A34): a notebook look, task titles and the header question in a serif,
// everything else in the system sans.

/** Font of task titles and of the header's question. */
val TitleFont: FontFamily = FontFamily.Serif

/**
 * The head of the task view: "TASQLET" with a short accent stroke on the left; on the right the
 * question of the moment and the count, right-aligned.
 */
@Composable
fun Header(focus: Int, between: Int, ready: Boolean) {
    Row(Modifier.fillMaxWidth().padding(start = 4.dp, end = 4.dp, top = 4.dp, bottom = 22.dp)) {
        Column {
            Text("TASQLET", fontSize = 12.sp, fontWeight = FontWeight.Bold, letterSpacing = 3.sp, color = tq.ink)
            Box(Modifier.padding(top = 8.dp).width(28.dp).height(3.dp).clip(RoundedCornerShape(2.dp)).background(tq.accent))
        }
        Box(Modifier.weight(1f))
        Column(horizontalAlignment = Alignment.End) {
            Text(
                stringResource(
                    when {
                        focus == 0 -> R.string.sub_free
                        ready -> R.string.q_ready
                        else -> R.string.q_now
                    },
                ),
                fontFamily = TitleFont, fontSize = 26.sp, lineHeight = 30.sp, letterSpacing = (-0.2).sp,
            )
            Text(
                summary(focus, between), color = tq.muted, fontSize = 13.sp, fontFamily = TitleFont,
                modifier = Modifier.padding(top = 4.dp),
            )
        }
    }
}

@Composable
internal fun summary(focus: Int, between: Int): String {
    if (focus == 0) return stringResource(R.string.sub_free)
    val f = pluralStringResource(R.plurals.sub_focus, focus, focus)
    return if (between == 0) f else f + " · " + pluralStringResource(R.plurals.sub_between, between, between)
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
