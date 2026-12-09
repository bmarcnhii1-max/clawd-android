package com.clawd.pet

import android.content.Intent
import android.service.notification.NotificationListenerService
import android.service.notification.StatusBarNotification

class PetNotificationListener : NotificationListenerService() {
    override fun onNotificationPosted(sbn: StatusBarNotification) {
        super.onNotificationPosted(sbn)
        if (sbn.packageName == packageName) return
        if (!PetService.running) return
        try {
            startService(
                Intent(this, PetService::class.java)
                    .setAction(PetService.ACTION_REACT_NOTIFICATION),
            )
        } catch (_: Exception) {
        }
    }
}
