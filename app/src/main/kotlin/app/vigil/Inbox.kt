package app.vigil

import android.app.Notification
import android.app.NotificationManager
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.content.pm.ApplicationInfo
import android.os.BatteryManager
import android.os.Handler
import android.os.Looper
import android.os.Parcelable
import android.provider.Settings
import android.service.notification.NotificationListenerService
import android.service.notification.StatusBarNotification

/** Everything waiting from one person or one app, which is one creature. */
data class Mail(val key: String, val name: String, val lines: List<String>, val ids: List<String>, val time: Long, val group: Boolean = false)

/** What's waiting right now. It's only ever in memory, so nothing about a message is written down. */
object Inbox {
    var mail: List<Mail> = emptyList(); private set
    var listener: Listener? = null
    private val watching = mutableSetOf<() -> Unit>()
    fun watch(f: () -> Unit) { watching += f }
    fun unwatch(f: () -> Unit) { watching -= f }
    fun set(all: List<Mail>) { if (all != mail) { mail = all; watching.toList().forEach { it() } } }
    fun clear(m: Mail) { set(mail - m); listener?.let { l -> m.ids.forEach { id -> runCatching { l.cancelNotification(id) } } } }
}

/** Android gives this the phone's notifications, once the user has allowed it in Android's settings. */
class Listener : NotificationListenerService() {
    private val main = Handler(Looper.getMainLooper())
    private val refresh = Runnable { read() }
    private fun soon() { main.removeCallbacks(refresh); main.postDelayed(refresh, 120) }

    private val charger = object : BroadcastReceiver() {
        override fun onReceive(c: Context, i: Intent) { main.postDelayed({ openOnCharger() }, 700) }
    }

    override fun onCreate() { super.onCreate(); registerReceiver(charger, IntentFilter(Intent.ACTION_POWER_CONNECTED)) }
    override fun onDestroy() { unregisterReceiver(charger); super.onDestroy() }
    override fun onListenerConnected() { Inbox.listener = this; soon() }
    override fun onListenerDisconnected() { Inbox.listener = null; Inbox.set(emptyList()) }
    override fun onNotificationPosted(sbn: StatusBarNotification?) = soon()
    override fun onNotificationRemoved(sbn: StatusBarNotification?) = soon()
    override fun onNotificationRankingUpdate(rankingMap: RankingMap?) = soon()
    fun reread() = soon()

    private fun openOnCharger() {
        val store = Store.of(this)
        if (!store.autoOpen || !Settings.canDrawOverlays(this)) return
        val now = registerReceiver(null, IntentFilter(Intent.ACTION_BATTERY_CHANGED)) ?: return
        if (now.getIntExtra(BatteryManager.EXTRA_PLUGGED, 0) != BatteryManager.BATTERY_PLUGGED_WIRELESS) return
        startActivity(Intent(this, ClockActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_NO_USER_ACTION).putExtra("charger", true))
    }

    private fun read() {
        val silent = Store.of(this).silentToo; val charging = Store.of(this).chargeNotice
        val all = runCatching { activeNotifications }.getOrNull() ?: return
        val rank = Ranking(); val ranks = currentRanking
        val groups = linkedMapOf<String, MutableList<Triple<StatusBarNotification, String, List<String>>>>()
        // An app's summary is only worth showing when it's the only thing there.
        val withChildren = all.filter { it.notification.flags and Notification.FLAG_GROUP_SUMMARY == 0 }.map { it.groupKey }.toSet()
        for (s in all.sortedBy { it.postTime }) {
            val n = s.notification
            if (!s.isClearable || s.packageName == packageName) continue
            if (n.flags and Notification.FLAG_GROUP_SUMMARY != 0 && s.groupKey in withChildren) continue
            if (n.category in listOf(Notification.CATEGORY_TRANSPORT, Notification.CATEGORY_PROGRESS, Notification.CATEGORY_SERVICE)) continue
            if (ranks?.getRanking(s.key, rank) == true && (rank.isSuspended || (!silent && rank.importance < NotificationManager.IMPORTANCE_DEFAULT))) continue
            if (charging != "show" && aboutPower(s, if (ranks?.getRanking(s.key, rank) == true) rank.channel?.id else null)) { if (charging == "clear") cancelNotification(s.key); continue }
            val app = appName(s)
            val (who, lines) = describe(n, app)
            if (lines.isEmpty()) continue
            groups.getOrPut(s.packageName + if (who != app) "|$who" else "") { mutableListOf() } += Triple(s, who, lines)
        }
        Inbox.set(groups.map { (key, list) -> Mail(key, list.last().second, list.flatMap { it.third }.distinct().takeLast(8), list.map { it.first.key }, list.last().first.postTime, list.last().first.notification.extras.getBoolean(Notification.EXTRA_IS_GROUP_CONVERSATION)) }.sortedBy { it.time })
    }

    /** Whether it's the phone itself saying that it's charging, or that something's wrong with how. Only what came with the phone counts, and never a message. */
    @Suppress("DEPRECATION")
    private fun aboutPower(s: StatusBarNotification, channel: String?): Boolean {
        val n = s.notification; if (n.category == Notification.CATEGORY_MESSAGE || n.category == Notification.CATEGORY_EMAIL || n.category == Notification.CATEGORY_CALL || n.category == Notification.CATEGORY_ALARM) return false
        val own = s.packageName == "android" || (runCatching { packageManager.getApplicationInfo(s.packageName, 0).flags }.getOrNull() ?: n.extras.getParcelable<ApplicationInfo>("android.appInfo")?.flags ?: 0) and ApplicationInfo.FLAG_SYSTEM != 0
        return own && Charging.about(s.packageName, channel.orEmpty(), n.extras.getCharSequence(Notification.EXTRA_TITLE)?.toString().orEmpty(), (n.extras.getCharSequence(Notification.EXTRA_BIG_TEXT) ?: n.extras.getCharSequence(Notification.EXTRA_TEXT))?.toString().orEmpty())
    }

    @Suppress("DEPRECATION")
    private fun describe(n: Notification, app: String): Pair<String, List<String>> {
        val x = n.extras
        val title = x.getCharSequence(Notification.EXTRA_TITLE)?.toString()?.trim().orEmpty()
        val body = (x.getCharSequence(Notification.EXTRA_BIG_TEXT) ?: x.getCharSequence(Notification.EXTRA_TEXT))?.toString()?.trim().orEmpty()
        val messages = x.getParcelableArray(Notification.EXTRA_MESSAGES)?.let { Notification.MessagingStyle.Message.getMessagesFromBundleArray(it as Array<Parcelable>) }.orEmpty()
        if (messages.isNotEmpty()) {
            val chat = x.getCharSequence(Notification.EXTRA_CONVERSATION_TITLE)?.toString()?.trim().orEmpty()
            val group = x.getBoolean(Notification.EXTRA_IS_GROUP_CONVERSATION) && chat.isNotEmpty()
            val lines = messages.takeLast(6).mapNotNull { m -> m.text?.toString()?.trim()?.ifEmpty { null }?.let { if (group && m.senderPerson?.name != null) "${m.senderPerson?.name}: $it" else it } }
            return chat.ifEmpty { title }.ifEmpty { app } to lines.ifEmpty { listOf(body).filter { it.isNotEmpty() } }
        }
        val fromPerson = n.category == Notification.CATEGORY_MESSAGE || n.category == Notification.CATEGORY_EMAIL
        if (fromPerson && title.isNotEmpty()) return title to listOf(body).filter { it.isNotEmpty() }
        return app to listOf(listOf(title, body).filter { it.isNotEmpty() && it != app }.distinct().joinToString("\n")).filter { it.isNotEmpty() }
    }

    @Suppress("DEPRECATION")
    private fun appName(s: StatusBarNotification): String {
        val info = runCatching { packageManager.getApplicationInfo(s.packageName, 0) }.getOrNull() ?: s.notification.extras.getParcelable<ApplicationInfo>("android.appInfo")
        return info?.let { runCatching { packageManager.getApplicationLabel(it).toString() }.getOrNull() } ?: s.packageName.substringAfterLast('.')
    }
}

/** Tells the phone's notices about charging from everything else that comes with the phone. */
object Charging {
    private val FROM = listOf("battery", "powermanager", "charg", "athena", "systemui"); private val WORDS = Regex("\\bcharg(e|ed|er|ing)\\b|\\bbattery\\b|\\b(super|air)?vooc\\b", RegexOption.IGNORE_CASE); private val ROOM = Regex("charg|battery", RegexOption.IGNORE_CASE)
    /** The maker's own apps, but never the likes of Gmail, which also come with the phone. */
    private val MAKER = listOf("com.oplus.", "com.coloros.", "com.oppo.", "com.heytap.", "com.oneplus.", "com.android.", "com.samsung.android.")
    fun about(app: String, channel: String, title: String, body: String) = (app == "android" || MAKER.any(app::startsWith)) && (ROOM.containsMatchIn(channel) || WORDS.containsMatchIn(title) || (app == "android" || FROM.any { it in app }) && WORDS.containsMatchIn(body))
}
