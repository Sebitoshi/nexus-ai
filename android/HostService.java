package ai.nexus;

import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.app.Service;
import android.content.Intent;
import android.os.Build;
import android.os.IBinder;

/** Mantiene vivo el proceso mientras el celular aloja IA, aunque se apague la pantalla. */
public class HostService extends Service {
    static final String CANAL = "nexus-alojar";
    static final int AVISO = 78;

    @Override public int onStartCommand(Intent intent, int flags, int startId) {
        NotificationManager nm = (NotificationManager) getSystemService(NOTIFICATION_SERVICE);
        Intent abrir = new Intent(this, Main.class);
        abrir.setFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP | Intent.FLAG_ACTIVITY_CLEAR_TOP);
        int pf = PendingIntent.FLAG_UPDATE_CURRENT;
        if (Build.VERSION.SDK_INT >= 23) pf |= PendingIntent.FLAG_IMMUTABLE;
        PendingIntent pi = PendingIntent.getActivity(this, AVISO, abrir, pf);
        Notification.Builder b;
        if (Build.VERSION.SDK_INT >= 26) {
            NotificationChannel ch = new NotificationChannel(
                CANAL, "Alojar IA en el celular", NotificationManager.IMPORTANCE_LOW);
            ch.setDescription("Mantiene la IA disponible en tu red privada");
            if (nm != null) nm.createNotificationChannel(ch);
            b = new Notification.Builder(this, CANAL);
        } else {
            b = new Notification.Builder(this);
        }
        b.setSmallIcon(android.R.drawable.stat_notify_chat)
            .setContentTitle("NEXUS AI aloja IA en tu celular")
            .setContentText("Disponible para tu red privada. Toca para abrir NEXUS y detenerla.")
            .setContentIntent(pi)
            .setOngoing(true);
        startForeground(AVISO, b.build());
        return START_NOT_STICKY;
    }

    @Override public IBinder onBind(Intent intent) {
        return null;
    }
}
