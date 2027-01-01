package ai.nexus;

import android.app.*;
import android.content.*;
import android.database.Cursor;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.net.Uri;
import android.net.wifi.WifiManager;
import android.os.*;
import android.provider.OpenableColumns;
import android.text.InputType;
import android.view.*;
import android.widget.*;
import java.io.*;
import java.net.*;
import java.nio.charset.StandardCharsets;
import java.security.*;
import java.security.cert.*;
import java.util.*;
import javax.net.ssl.*;
import org.json.*;

public class Main extends Activity {
    static { System.loadLibrary("nexus"); }
    static native int hilos(boolean permiso, int cpu, int libre, int limite);

    int FONDO = 0xff09121d;
    int PANEL = 0xff102031;
    int SUPERFICIE = 0xff14283b;
    int BORDE = 0xff29384a;
    int TEXTO = 0xfff2f6fc;
    int TENUE = 0xffa6b7cd;
    int ACENTO = 0xff61e5ce;
    int PELIGRO = 0xfff87171;
    // {nombre visible, archivo, URL, SHA-256}
    static final String[][] MODELOS = {
        {"Qwen 2.5 · 0.5B · 491 MB", "qwen2.5-0.5b-instruct-q4_k_m.gguf",
            "https://huggingface.co/Qwen/Qwen2.5-0.5B-Instruct-GGUF/resolve/main/qwen2.5-0.5b-instruct-q4_k_m.gguf",
            "74a4da8c9fdbcd15bd1f6d01d621410d31c6fc00986f5eb687824e7b93d7a9db"},
        {"Qwen 2.5 · 1.5B · 1,12 GB", "qwen2.5-1.5b-instruct-q4_k_m.gguf",
            "https://huggingface.co/Qwen/Qwen2.5-1.5B-Instruct-GGUF/resolve/main/qwen2.5-1.5b-instruct-q4_k_m.gguf",
            "6a1a2eb6d15622bf3c96857206351ba97e1af16c30d7a74ee38970e434e9407e"},
        {"Qwen 2.5 · 3B · 2,10 GB", "qwen2.5-3b-instruct-q4_k_m.gguf",
            "https://huggingface.co/Qwen/Qwen2.5-3B-Instruct-GGUF/resolve/main/qwen2.5-3b-instruct-q4_k_m.gguf",
            "626b4a6678b86442240e33df819e00132d3ba7dddfe1cdc4fbb18e0a9615c62d"},
        {"Llama 3.2 · 1B · 808 MB", "Llama-3.2-1B-Instruct-Q4_K_M.gguf",
            "https://huggingface.co/bartowski/Llama-3.2-1B-Instruct-GGUF/resolve/main/Llama-3.2-1B-Instruct-Q4_K_M.gguf",
            "6f85a640a97cf2bf5b8e764087b1e83da0fdb51d7c9fab7d0fece9385611df83"}
    };

    LinearLayout raiz, panelChat, panelDispositivo, panelLan, mensajes, lanLista;
    ScrollView scrollChat;
    TextView tabChat, tabDispositivo, tabLan, estadoChat, pensando, nuevo;
    TextView modeloEstado, hostEstado, estadoPc, discovery, lanEstado, nombrePortada;
    EditText pcHost, pin, key, q, nombreCampo;
    CheckBox visible, hostAllow, web, allow;
    Spinner limites, modelosSpinner;
    TextView botonHost, botonEnviar, botonElegir, botonDescargar, botonAportar;
    TextView modoConsumidor, modoColaborador, modoHibrido, modoEstado;
    int modo; // 0 consumidor, 1 colaborador, 2 hibrido
    NodoRed nodoRed;
    File modeloSeleccionado;
    boolean modeloDescargando, hostBusy, busy, pcConectado;
    String pcModelo = "";
    Host anfitrion;
    final Handler handler = new Handler(Looper.getMainLooper());
    JSONArray turns = new JSONArray();
    String session = "";
    volatile Thread sender;
    volatile boolean lanActivo;
    volatile DatagramSocket lanSocket;
    volatile Thread lanReceptor;
    WifiManager.MulticastLock multicastLock;
    final Map<String, EquipoLan> equiposLanMap = new LinkedHashMap<>();
    final String device = "android-" + UUID.randomUUID().toString();
    final Runnable lanTicker = new Runnable() {
        public void run() {
            if (!lanActivo) return;
            pintarLan();
            handler.postDelayed(this, 2000);
        }
    };

    static final class EquipoLan {
        final String id, nombre, direccion;
        final long visto;
        EquipoLan(String id, String nombre, String direccion, long visto) {
            this.id = id;
            this.nombre = nombre;
            this.direccion = direccion;
            this.visto = visto;
        }
    }

    int dp(int n) {
        return (int) (n * getResources().getDisplayMetrics().density);
    }

    GradientDrawable fondo(int color, float radius) {
        GradientDrawable g = new GradientDrawable();
        g.setColor(color);
        g.setCornerRadius(dp((int) radius));
        return g;
    }

    GradientDrawable fondoBorde(int color, float radius, int borde, int grosor) {
        GradientDrawable g = fondo(color, radius);
        g.setStroke(dp(grosor), borde);
        return g;
    }

    GradientDrawable fondoBurbuja(int color, float radio, float pequeno) {
        GradientDrawable g = new GradientDrawable();
        g.setColor(color);
        float r = dp((int) radio), s = dp((int) pequeno);
        g.setCornerRadii(new float[]{r, r, r, r, s, s, r, r});
        return g;
    }

    TextView textoBase(String s, int size, int color, boolean bold) {
        TextView v = new TextView(this);
        v.setText(s);
        v.setTextSize(size);
        v.setTextColor(color);
        if (bold) v.setTypeface(null, Typeface.BOLD);
        v.setLineSpacing(dp(2), 1.15f);
        return v;
    }

    TextView boton(String texto, boolean primario, View.OnClickListener click) {
        TextView b = textoBase(texto, 14, primario ? contraste : TEXTO, primario);
        b.setGravity(Gravity.CENTER);
        b.setPadding(dp(14), dp(12), dp(14), dp(12));
        b.setBackground(primario ? fondo(ACENTO, 14) : fondoBorde(SUPERFICIE, 14, BORDE, 1));
        b.setClickable(true);
        b.setFocusable(true);
        b.setMinHeight(dp(44));
        b.setOnClickListener(click);
        return b;
    }

    void addFull(LinearLayout parent, View v) {
        LinearLayout.LayoutParams p = new LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT);
        p.bottomMargin = dp(8);
        parent.addView(v, p);
    }

    void seccion(LinearLayout parent, String titulo) {
        TextView t = textoBase(titulo, 17, TEXTO, true);
        LinearLayout.LayoutParams p = new LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT);
        p.topMargin = dp(14);
        p.bottomMargin = dp(6);
        parent.addView(t, p);
    }

    void nota(LinearLayout parent, String s) {
        TextView t = textoBase(s, 13, TENUE, false);
        addFull(parent, t);
    }

    CheckBox check(String s) {
        CheckBox c = new CheckBox(this);
        c.setText(s);
        c.setTextColor(TEXTO);
        c.setTextSize(13);
        c.setMinHeight(dp(48));
        c.setButtonTintList(android.content.res.ColorStateList.valueOf(ACENTO));
        c.setPadding(0, dp(4), 0, dp(4));
        return c;
    }

    EditText field(String hint, boolean password) {
        EditText e = new EditText(this);
        e.setHint(hint);
        e.setHintTextColor(TENUE);
        e.setTextColor(TEXTO);
        e.setTextSize(15);
        e.setSingleLine(true);
        e.setBackground(fondo(SUPERFICIE, 14));
        e.setPadding(dp(12), dp(11), dp(12), dp(11));
        if (password) e.setInputType(InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_VARIATION_PASSWORD);
        return e;
    }

    @Override public void onCreate(Bundle b) {
        claro = prefs().getBoolean("temaClaro", false);
        if (claro) {
            setTheme(android.R.style.Theme_Material_Light_NoActionBar);
            FONDO = 0xffeff4f8; PANEL = 0xffffffff; SUPERFICIE = 0xffe4edf4;
            BORDE = 0xffc2d3df; TEXTO = 0xff122438; TENUE = 0xff405770;
            ACENTO = 0xff00776f; PELIGRO = 0xffb5223d; contraste = 0xffffffff;
        }
        super.onCreate(b);
        if (android.os.Build.VERSION.SDK_INT >= 33
            && checkSelfPermission("android.permission.POST_NOTIFICATIONS") != android.content.pm.PackageManager.PERMISSION_GRANTED) {
            requestPermissions(new String[]{"android.permission.POST_NOTIFICATIONS"}, 77);
        }
        modo = Math.max(0, Math.min(2, prefs().getInt("modo", 0)));
        anfitrion = new Host(this);
        construirUi();
        actualizarModoUi();
        cargarModeloGuardado();
        actualizarEstadoChat();
    }

    boolean claro;
    int contraste = 0xff082329;
    Mapa mapa;

    // Los botones del mapa usan el mismo emparejamiento que la lista.
    final class Mapa extends FrameLayout {
        final android.graphics.Paint tinta = new android.graphics.Paint(android.graphics.Paint.ANTI_ALIAS_FLAG);
        Mapa() {
            super(Main.this);
            setBackground(fondoBorde(PANEL, 24, BORDE, 1));
            setWillNotDraw(false);
        }
        void mostrar(List<EquipoLan> lista) {
            removeAllViews();
            int n = Math.min(6, lista.size());
            for (int i = 0; i < n; i++) {
                EquipoLan e = lista.get(i);
                boolean activo = SystemClock.elapsedRealtime() - e.visto <= 10000;
                TextView t = textoBase(e.nombre, 12, activo ? ACENTO : TENUE, true);
                t.setGravity(Gravity.CENTER);
                t.setSingleLine(true);
                t.setEllipsize(android.text.TextUtils.TruncateAt.END);
                t.setPadding(dp(6),0,dp(6),0);
                t.setBackground(fondoBorde(SUPERFICIE, 15, activo ? matiz(ACENTO,140) : BORDE,1));
                t.setContentDescription(e.nombre + (activo ? " · Usar IA" : " · Inactivo"));
                if (activo && e.direccion.indexOf(':') > 0 && e.direccion.indexOf(':') == e.direccion.lastIndexOf(':') && e.direccion.contains(":")) {
                    t.setOnClickListener(v -> vincular(e.direccion.substring(0,e.direccion.indexOf(':'))));
                }
                addView(t, new FrameLayout.LayoutParams(dp(90),dp(46)));
            }
            invalidate();
        }
        @Override protected void onLayout(boolean changed, int l, int t, int r, int b) {
            for (int i = 0; i < getChildCount(); i++) {
                double a = 2 * Math.PI * i / getChildCount();
                int x = (int)((getWidth()/2 - dp(49)) * (1 + Math.cos(a))) + dp(4);
                int y = (int)((getHeight()/2 - dp(28)) * (1 + Math.sin(a))) + dp(5);
                getChildAt(i).layout(x,y,x + dp(90),y + dp(46));
            }
        }
        @Override protected void onDraw(android.graphics.Canvas c) {
            float x = getWidth()/2f, y = getHeight()/2f;
            tinta.setStyle(android.graphics.Paint.Style.STROKE);
            tinta.setStrokeWidth(dp(1));
            for(int i=1;i<=4;i++){
                tinta.setColor(matiz(ACENTO, 54-i*10));
                c.drawCircle(x,y,dp(32*i),tinta);
            }
            tinta.setStyle(android.graphics.Paint.Style.FILL);
            tinta.setStrokeWidth(dp(2));
            tinta.setColor(BORDE);
            for (int i = 0; i < getChildCount(); i++) {
                View v = getChildAt(i);
                c.drawLine(x,y,v.getLeft()+v.getWidth()/2f,v.getTop()+v.getHeight()/2f,tinta);
            }
            tinta.setColor(matiz(ACENTO,32));
            c.drawCircle(x,y,dp(33),tinta);
            tinta.setColor(ACENTO);
            c.drawCircle(x,y,dp(23),tinta);
            tinta.setTextAlign(android.graphics.Paint.Align.CENTER);
            tinta.setTextSize(dp(13));
            tinta.setColor(contraste);
            c.drawText("Yo",x,y+dp(5),tinta);
        }
    }

    void construirUi() {
        raiz = new LinearLayout(this);
        raiz.setOrientation(LinearLayout.VERTICAL);
        raiz.setBackgroundColor(FONDO);
        raiz.setPadding(0, dp(26), 0, 0);

        LinearLayout barra = new LinearLayout(this);
        barra.setOrientation(LinearLayout.HORIZONTAL);
        barra.setGravity(Gravity.CENTER_VERTICAL);
        barra.setPadding(dp(14), dp(8), dp(14), dp(8));
        View logo = new View(this) {
            @Override protected void onDraw(android.graphics.Canvas c) {
                android.graphics.Paint p = new android.graphics.Paint(android.graphics.Paint.ANTI_ALIAS_FLAG);
                p.setColor(contraste);
                p.setStrokeWidth(dp(2));
                float[] puntos = {15,7,7,22,23,22};
                for (int i = 0; i < 6; i += 2) {
                    float x = dp((int)puntos[i]), y = dp((int)puntos[i+1]);
                    c.drawCircle(x,y,dp(3),p);
                    c.drawLine(x,y,dp((int)puntos[(i+2)%6]),dp((int)puntos[(i+3)%6]),p);
                }
            }
        };

        logo.setBackground(fondo(ACENTO, 12));
        LinearLayout.LayoutParams logoLp = new LinearLayout.LayoutParams(dp(30), dp(30));
        barra.addView(logo, logoLp);
        TextView marca = textoBase("NEXUS AI", 16, TEXTO, true);
        LinearLayout.LayoutParams marcaLp = new LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f);
        marcaLp.leftMargin = dp(10);
        barra.addView(marca, marcaLp);
        barra.addView(boton(claro ? "Modo oscuro" : "Modo claro", false, v -> {
            if (busy || hostBusy || modeloDescargando || vinculando || actualizador.ocupado || anfitrion.isActive() || nodoRed != null) {
                Toast.makeText(this, "Finaliza la operación activa antes de cambiar el tema.", Toast.LENGTH_SHORT).show();
                return;
            }
            new AlertDialog.Builder(this).setTitle("Cambiar tema")
                .setMessage("La pantalla se reiniciará y se cerrará el chat actual.")
                .setNegativeButton("Cancelar", null).setPositiveButton("Cambiar", (d, i) -> {
                    prefs().edit().putBoolean("temaClaro", !claro).apply();
                    recreate();
                }).show();
        }));

        tabChat = tabButton("Chat", 0);
        tabDispositivo = tabButton("Dispositivo", 1);
        tabLan = tabButton("LAN", 2);
        raiz.addView(barra);
        LinearLayout tabs = new LinearLayout(this);
        tabs.setPadding(dp(12), dp(4), dp(12), dp(10));
        for (TextView tab : new TextView[]{tabChat, tabDispositivo, tabLan}) {
            tab.setGravity(Gravity.CENTER);
            tab.setMinHeight(dp(46));
            tab.setPadding(dp(2), dp(4), dp(2), dp(4));
            tabs.addView(tab, new LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, tab == tabDispositivo ? 1.45f : 1f));
        }
        raiz.addView(tabs);


        View linea = new View(this);
        linea.setBackgroundColor(BORDE);
        raiz.addView(linea, new LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, dp(1)));

        FrameLayout main = new FrameLayout(this);
        panelChat = construirChat();
        panelDispositivo = construirDispositivo();
        panelLan = construirLan();
        main.addView(panelChat, new FrameLayout.LayoutParams(FrameLayout.LayoutParams.MATCH_PARENT, FrameLayout.LayoutParams.MATCH_PARENT));
        main.addView(panelDispositivo, new FrameLayout.LayoutParams(FrameLayout.LayoutParams.MATCH_PARENT, FrameLayout.LayoutParams.MATCH_PARENT));
        main.addView(panelLan, new FrameLayout.LayoutParams(FrameLayout.LayoutParams.MATCH_PARENT, FrameLayout.LayoutParams.MATCH_PARENT));
        raiz.addView(main, new LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, 0, 1f));
        setContentView(raiz);
        mostrarTab(0);
    }

    TextView tabButton(String texto, int indice) {
        final TextView t = textoBase(texto, 13, TENUE, false);
        t.setSingleLine(true);
        t.setPadding(dp(10), dp(7), dp(10), dp(7));
        t.setClickable(true);
        t.setFocusable(true);
        t.setOnClickListener(v -> mostrarTab(indice));
        return t;
    }

    void estiloTab(TextView t, boolean activo) {
        if (t == null) return;
        t.setSelected(activo);
        t.setTextColor(activo ? ACENTO : TENUE);
        t.setTypeface(null, activo ? Typeface.BOLD : Typeface.NORMAL);
        t.setBackground(activo ? fondo(SUPERFICIE, 999) : fondo(0x00000000, 999));
    }

    void mostrarTab(int indice) {
        panelChat.setVisibility(indice == 0 ? View.VISIBLE : View.GONE);
        panelDispositivo.setVisibility(indice == 1 ? View.VISIBLE : View.GONE);
        panelLan.setVisibility(indice == 2 ? View.VISIBLE : View.GONE);
        View activo = indice == 0 ? panelChat : indice == 1 ? panelDispositivo : panelLan;
        activo.setAlpha(0.45f);
        activo.animate().alpha(1f).setDuration(180).start();
        estiloTab(tabChat, indice == 0);
        estiloTab(tabDispositivo, indice == 1);
        estiloTab(tabLan, indice == 2);
        if (indice == 0) actualizarEstadoChat();
        if (indice == 2) pintarLan();
    }

    LinearLayout construirChat() {
        LinearLayout panel = new LinearLayout(this);
        panel.setOrientation(LinearLayout.VERTICAL);
        panel.setBackgroundColor(FONDO);

        LinearLayout cabecera = new LinearLayout(this);
        cabecera.setOrientation(LinearLayout.HORIZONTAL);
        cabecera.setGravity(Gravity.CENTER_VERTICAL);
        cabecera.setPadding(dp(16), dp(4), dp(12), dp(4));
        estadoChat = textoBase("Sin conexión", 12, TENUE, false);
        estadoChat.setMaxLines(2);
        estadoChat.setMinHeight(dp(44));
        estadoChat.setGravity(Gravity.CENTER_VERTICAL);
        estadoChat.setTextColor(ACENTO);
        estadoChat.setOnClickListener(v -> mostrarTab(pcConectado || anfitrion.isActive() || vinculando ? 1 : 2));
        LinearLayout.LayoutParams estLp = new LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f);
        cabecera.addView(estadoChat, estLp);
        nuevo = textoBase("＋ Nuevo chat", 12, TEXTO, false);
        nuevo.setPadding(dp(10), dp(6), dp(10), dp(6));
        nuevo.setBackground(fondoBorde(SUPERFICIE, 999, BORDE, 1));
        nuevo.setClickable(true);
        nuevo.setOnClickListener(v -> nuevoChat());
        cabecera.addView(nuevo);
        LinearLayout.LayoutParams cabLp = new LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT);
        cabLp.bottomMargin = dp(4);
        panel.addView(cabecera, cabLp);

        scrollChat = new ScrollView(this);
        scrollChat.setFillViewport(true);
        mensajes = new LinearLayout(this);
        mensajes.setOrientation(LinearLayout.VERTICAL);
        mensajes.setPadding(dp(14), dp(4), dp(14), dp(12));
        scrollChat.addView(mensajes, new ScrollView.LayoutParams(ScrollView.LayoutParams.MATCH_PARENT, ScrollView.LayoutParams.WRAP_CONTENT));
        panel.addView(scrollChat, new LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, 0, 1f));

        LinearLayout compositor = new LinearLayout(this);
        compositor.setOrientation(LinearLayout.HORIZONTAL);
        compositor.setGravity(Gravity.BOTTOM);
        compositor.setPadding(dp(12), dp(6), dp(12), dp(12));
        compositor.setBackgroundColor(FONDO);
        q = new EditText(this);
        q.setHint("Escribe un mensaje");
        q.setHintTextColor(TENUE);
        q.setTextColor(TEXTO);
        q.setTextSize(16);
        q.setBackground(fondoBorde(SUPERFICIE, 18, BORDE, 1));
        q.setPadding(dp(14), dp(11), dp(14), dp(11));
        q.setInputType(InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_FLAG_MULTI_LINE | InputType.TYPE_TEXT_FLAG_CAP_SENTENCES);
        q.setMinHeight(dp(46));
        q.setMaxLines(4);
        q.setSingleLine(false);
        q.setHorizontallyScrolling(false);
        compositor.addView(q, new LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f));
        botonEnviar = textoBase("↑", 21, contraste, true);
        botonEnviar.setGravity(Gravity.CENTER);
        botonEnviar.setBackground(fondo(ACENTO, 999));
        botonEnviar.setContentDescription("Enviar");
        botonEnviar.setClickable(true);
        botonEnviar.setOnClickListener(v -> enviarChat());
        LinearLayout.LayoutParams envLp = new LinearLayout.LayoutParams(dp(44), dp(44));
        envLp.leftMargin = dp(8);
        compositor.addView(botonEnviar, envLp);
        panel.addView(compositor, new LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT));

        return panel;
    }

    int matiz(int color, int alfa) {
        return (color & 0x00ffffff) | (alfa << 24);
    }

    // Iconos escalables dibujados sobre una cuadrícula de 24 unidades.
    View simbolo(String tipo, int color) {
        View icono = new View(this) {
            final android.graphics.Paint p = new android.graphics.Paint(android.graphics.Paint.ANTI_ALIAS_FLAG);
            @Override protected void onDraw(android.graphics.Canvas c) {
                c.save();
                c.scale(getWidth()/40f, getHeight()/40f);
                c.translate(8,8);
                p.setColor(color);
                p.setStyle(android.graphics.Paint.Style.STROKE);
                p.setStrokeWidth(1.7f);
                p.setStrokeCap(android.graphics.Paint.Cap.ROUND);
                switch (tipo) {
                    case "movil":
                        c.drawRoundRect(5,2,19,22,3,3,p);
                        c.drawLine(10,18,14,18,p);
                        break;
                    case "pc":
                        c.drawRoundRect(2,4,22,17,3,3,p);
                        c.drawLines(new float[]{12,17,12,21,8,21,16,21},p);
                        break;
                    case "chip":
                        c.drawRoundRect(5,5,19,19,3,3,p);
                        c.drawRect(9,9,15,15,p);
                        for (int k=0;k<4;k++) {
                            c.drawLines(new float[]{9,2,9,5,15,2,15,5},p);
                            c.rotate(90,12,12);
                        }
                        break;
                    case "descarga":
                        c.drawLines(new float[]{12,3,12,16,6,10,12,16,12,16,18,10,4,20,20,20},p);
                        break;
                    case "modelo":
                        for (int k=0;k<3;k++) {
                            c.drawOval(1,8,23,16,p);
                            c.rotate(60,12,12);
                        }
                        break;
                    default:
                        c.drawLines(new float[]{11,7,6,16,13,7,18,16,7,18,17,18},p);
                        c.drawCircle(12,5,2.5f,p);
                        c.drawCircle(5,18,2.5f,p);
                        c.drawCircle(19,18,2.5f,p);
                }
                c.restore();
            }
        };
        icono.setBackground(fondo(matiz(color, 30), 13));
        icono.setImportantForAccessibility(View.IMPORTANT_FOR_ACCESSIBILITY_NO);
        return icono;
    }

    LinearLayout tarjeta(LinearLayout raiz, String titulo, String subtitulo, String icono, boolean plegable) {
        LinearLayout bloque = new LinearLayout(this);
        bloque.setOrientation(LinearLayout.VERTICAL);
        bloque.setPadding(dp(14),dp(14),dp(14),dp(6));
        bloque.setBackground(fondoBorde(PANEL,22,BORDE,1));
        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(-1,-2);
        lp.bottomMargin = dp(14);
        raiz.addView(bloque,lp);
        LinearLayout fila = new LinearLayout(this);
        fila.setGravity(Gravity.CENTER_VERTICAL);
        fila.setMinimumHeight(dp(50));
        int tono = icono.equals("modelo") || icono.equals("descarga")
            ? (claro ? 0xff6446bc : 0xffb5a4ff) : ACENTO;
        fila.addView(simbolo(icono,tono),dp(40),dp(40));
        LinearLayout etiquetas = new LinearLayout(this);
        etiquetas.setOrientation(LinearLayout.VERTICAL);
        etiquetas.setPadding(dp(12),0,dp(6),0);
        etiquetas.addView(textoBase(titulo,16,TEXTO,true));
        if (!subtitulo.isEmpty()) etiquetas.addView(textoBase(subtitulo,12,TENUE,false));
        fila.addView(etiquetas,new LinearLayout.LayoutParams(0,-2,1));
        addFull(bloque,fila);
        LinearLayout cuerpo = new LinearLayout(this);
        cuerpo.setOrientation(LinearLayout.VERTICAL);
        bloque.addView(cuerpo,new LinearLayout.LayoutParams(-1,-2));
        if (plegable) {
            TextView flecha = textoBase("⌄",22,TENUE,false);
            flecha.setGravity(Gravity.CENTER);
            fila.addView(flecha,dp(32),dp(38));
            cuerpo.setVisibility(View.GONE);
            fila.setFocusable(true);
            fila.setContentDescription(titulo + ". " + subtitulo + ". Expandir");
            fila.setOnClickListener(v -> {
                boolean abrir = cuerpo.getVisibility() != View.VISIBLE;
                cuerpo.setVisibility(abrir ? View.VISIBLE : View.GONE);
                fila.setContentDescription(titulo + ". " + subtitulo + (abrir ? ". Contraer" : ". Expandir"));
                flecha.animate().rotation(abrir ? 180 : 0).setDuration(180).start();
                if (abrir) {
                    cuerpo.setAlpha(0f);
                    cuerpo.setTranslationY(-dp(6));
                    cuerpo.animate().alpha(1f).translationY(0).setDuration(190).start();
                }
            });
        }
        return cuerpo;
    }

    TextView resumenModo;
    TextView portada(LinearLayout padre, boolean red) {
        LinearLayout caja = new LinearLayout(this);
        caja.setGravity(Gravity.CENTER_VERTICAL);
        GradientDrawable gradiente = new GradientDrawable(GradientDrawable.Orientation.TL_BR,
            claro ? new int[]{0xffd1f6ed,0xffe3eafa,0xffeee9ff}
                  : new int[]{0xff104741,0xff102d40,0xff242342});
        gradiente.setCornerRadius(dp(24));
        caja.setBackground(gradiente);
        caja.setPadding(dp(18),dp(20),dp(14),dp(20));
        LinearLayout texto = new LinearLayout(this);
        texto.setOrientation(LinearLayout.VERTICAL);
        TextView etiqueta = textoBase(red ? "RED LOCAL" : "ESTE DISPOSITIVO",11,ACENTO,true);
        etiqueta.setLetterSpacing(0.13f);
        texto.addView(etiqueta);
        TextView nombre = textoBase(red ? "Mi red" : nombreDispositivo(),24,TEXTO,true);
        nombre.setPadding(0,dp(4),0,dp(4));
        nombre.setMaxLines(2);
        nombre.setEllipsize(android.text.TextUtils.TruncateAt.END);
        texto.addView(nombre);
        if (!red) nombrePortada = nombre;
        TextView detalle = textoBase(red ? "Buscando equipos…" : "",13,TEXTO,false);
        texto.addView(detalle);
        caja.addView(texto,new LinearLayout.LayoutParams(0,-2,1));
        caja.addView(simbolo(red ? "red" : "movil", ACENTO),dp(62),dp(62));
        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(-1,-2);
        lp.bottomMargin = dp(16);
        padre.addView(caja,lp);
        return detalle;
    }

    LinearLayout construirDispositivo() {
        LinearLayout contenedor = new LinearLayout(this);
        contenedor.setOrientation(LinearLayout.VERTICAL);
        contenedor.setBackgroundColor(FONDO);
        ScrollView scroll = new ScrollView(this);
        scroll.setFillViewport(true);
        LinearLayout inner = new LinearLayout(this);
        inner.setOrientation(LinearLayout.VERTICAL);
        inner.setPadding(dp(16), dp(8), dp(16), dp(34));
        scroll.addView(inner, new ScrollView.LayoutParams(ScrollView.LayoutParams.MATCH_PARENT, ScrollView.LayoutParams.WRAP_CONTENT));
        contenedor.addView(scroll, new LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.MATCH_PARENT));

        LinearLayout pagina = inner;
        resumenModo = portada(pagina, false);
        inner = tarjeta(pagina,"Participación","Elige cómo usar la red","red",false);
        LinearLayout filaModo = new LinearLayout(this);
        filaModo.setOrientation(LinearLayout.VERTICAL);
        modoConsumidor = boton("Consumidor", false, v -> cambiarModo(0));
        modoColaborador = boton("Colaborador", false, v -> cambiarModo(1));
        modoHibrido = boton("Híbrido", false, v -> cambiarModo(2));
        for (TextView opcion : new TextView[]{modoConsumidor,modoColaborador,modoHibrido}) {
            opcion.setGravity(Gravity.CENTER_VERTICAL | Gravity.START);
            opcion.setMinHeight(dp(48));
            addFull(filaModo,opcion);
        }
        addFull(inner, filaModo);
        modoEstado = textoBase("", 12, TENUE, false);
        addFull(inner, modoEstado);

        inner = tarjeta(pagina,"Nombre del dispositivo","Cómo te ven otros equipos en la red","movil",false);
        nombreCampo = field("Nombre visible, por ejemplo Sala o Mi celular", false);
        nombreCampo.setText(nombreDispositivo());
        addFull(inner, nombreCampo);
        addFull(inner, boton("Guardar nombre", false, v -> guardarNombre()));
        nota(inner,"De 1 a 32 caracteres. Se usa al anunciarte y al aportar recursos.");

        inner = tarjeta(pagina,"IA de otro equipo","Conexión y acceso manual","pc",true);
        nota(inner,"El equipo que elijas recibirá tus mensajes.");
        addFull(inner,boton("Elegir equipo en la red",true,v -> mostrarTab(2)));
        addFull(inner, boton("Desconectar o cancelar solicitud", false, v -> {
            if (!busy) cancelarVinculo();
        }));
        LinearLayout manual = new LinearLayout(this);
        manual.setOrientation(LinearLayout.VERTICAL);
        manual.setVisibility(View.GONE);
        addFull(inner, boton("Conexión manual avanzada", false, v ->
            manual.setVisibility(manual.getVisibility() == View.VISIBLE ? View.GONE : View.VISIBLE)));
        addFull(inner, manual);
        pcHost = field("IP del PC · 192.168.1.10", false);
        addFull(manual, pcHost);
        pin = field("Huella SHA-256 del PC", false);
        addFull(manual, pin);
        key = field("Clave de la sesión", true);
        addFull(manual, key);
        addFull(manual, boton("Conectar y ver modelo", false, v -> verificarPc()));
        estadoPc = textoBase("Sin conexión", 12, TENUE, false);
        estadoPc.setTextIsSelectable(true);
        android.text.TextWatcher cambio = new android.text.TextWatcher() {
            public void beforeTextChanged(CharSequence s,int start,int count,int after) {}
            public void onTextChanged(CharSequence s,int start,int before,int count) {}
            public void afterTextChanged(android.text.Editable s) {
                pcConectado = false;
                pcModelo = "";
                estadoPc.setText("Comprueba la huella y la clave en el PC antes de conectar.");
                actualizarEstadoChat();
            }
        };
        for (EditText campo : new EditText[]{pcHost,pin,key}) campo.addTextChangedListener(cambio);
        addFull(inner, estadoPc);
        web = check("Buscar esta pregunta en Bing");
        addFull(inner, web);

        inner = tarjeta(pagina,"IA local","Modelos y alojamiento","modelo",true);
        nota(inner,"El modelo se guarda en tu celular. Para alojarlo, mantén NEXUS en primer plano.");
        modeloEstado = textoBase("Sin modelo elegido.", 13, TEXTO, false);
        modeloEstado.setTextIsSelectable(true);
        addFull(inner, modeloEstado);
        botonElegir = boton("Elegir archivo GGUF del teléfono", false, v -> elegirModelo());
        addFull(inner, botonElegir);
        modelosSpinner = new Spinner(this);
        String[] etiquetas = new String[MODELOS.length];
        for (int i = 0; i < MODELOS.length; i++) etiquetas[i] = MODELOS[i][0];
        modelosSpinner.setAdapter(new ArrayAdapter<String>(this, android.R.layout.simple_spinner_dropdown_item, etiquetas));
        modelosSpinner.setSelection(Math.max(0, Math.min(MODELOS.length - 1, prefs().getInt("modelo_descarga", 0))));
        addFull(inner, modelosSpinner);
        modelosSpinner.setOnItemSelectedListener(new AdapterView.OnItemSelectedListener() {
            public void onItemSelected(AdapterView<?> parent, View view, int pos, long id) {
                prefs().edit().putInt("modelo_descarga", pos).apply();
            }
            public void onNothingSelected(AdapterView<?> parent) {}
        });
        botonDescargar = boton("Descargar la IA elegida", false, v -> descargarModelo());
        addFull(inner, botonDescargar);
        hostAllow = check("Autorizo CPU y RAM para alojar IA y anunciar el modelo en mi LAN privada");
        addFull(inner, hostAllow);
        hostAllow.setOnCheckedChangeListener((v, on) -> {
            if (!on && anfitrion != null && anfitrion.isActive()) detenerHost();
        });
        botonHost = boton("Alojar IA en el celular", true, v -> alternarHost());
        addFull(inner, botonHost);
        hostEstado = textoBase("", 12, ACENTO, false);
        hostEstado.setTextIsSelectable(true);
        addFull(inner, hostEstado);
        addFull(inner, boton("Revocar accesos vinculados", false, v -> {
            anfitrion.revoke();
            Toast.makeText(this,"Accesos revocados. Para invalidar la clave manual detén la IA.",Toast.LENGTH_LONG).show();
        }));

        inner = tarjeta(pagina,"Recursos","CPU y memoria compartidas","chip",true);
        nota(inner,"Los equipos de tu red privada podrán enviar tareas sin código. Al salir, se detiene el aporte.");
        nota(inner,"Límite de memoria");
        limites = new Spinner(this);
        limites.setAdapter(new ArrayAdapter<String>(this, android.R.layout.simple_spinner_dropdown_item, new String[]{"256 MiB", "512 MiB", "1024 MiB"}));
        addFull(inner, limites);
        allow = check("Autorizo usar CPU y RAM de este celular en la red privada");
        addFull(inner, allow);
        allow.setOnCheckedChangeListener((v, on) -> {
            if (!on && nodoRed != null) detenerNodoRed();
        });
        botonAportar = boton("Aportar recursos a la red", false, v -> aportarRecursos());
        addFull(inner, botonAportar);
        nota(inner, "Para calcular capas del modelo de un PC de confianza, inicia una sesión dedicada y mantén su pantalla abierta.");
        addFull(inner, boton("Colaborar en inferencia", true, v -> colaborarIA()));

        inner = tarjeta(pagina,"Actualizaciones","Versión y descargas","descarga",true);
        actualizador = new Actualizador(this, inner);
        inner = tarjeta(pagina,"VS Code","Conecta el editor desde el PC","pc",true);
        nota(inner,"En NEXUS para Windows abre Chat → Conectar VS Code.");
        addFull(inner, boton("Ver equipos de la red", false, v -> mostrarTab(2)));
        return contenedor;
    }

    LinearLayout construirLan() {
        LinearLayout contenedor = new LinearLayout(this);
        contenedor.setOrientation(LinearLayout.VERTICAL);
        contenedor.setBackgroundColor(FONDO);
        ScrollView scroll = new ScrollView(this);
        scroll.setFillViewport(true);
        LinearLayout inner = new LinearLayout(this);
        inner.setOrientation(LinearLayout.VERTICAL);
        inner.setPadding(dp(16), dp(8), dp(16), dp(34));
        scroll.addView(inner, new ScrollView.LayoutParams(ScrollView.LayoutParams.MATCH_PARENT, ScrollView.LayoutParams.WRAP_CONTENT));
        contenedor.addView(scroll, new LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.MATCH_PARENT));

        LinearLayout pagina = inner;
        lanEstado = portada(pagina,true);
        mapa = new Mapa();
        LinearLayout.LayoutParams plano = new LinearLayout.LayoutParams(-1,dp(248));
        plano.bottomMargin = dp(14);
        pagina.addView(mapa,plano);
        inner = tarjeta(pagina,"Equipos cercanos","Toca un equipo activo para solicitar acceso","pc",false);
        lanLista = new LinearLayout(this);
        lanLista.setOrientation(LinearLayout.VERTICAL);
        inner.addView(lanLista,new LinearLayout.LayoutParams(-1,-2));
        addFull(inner, boton("Actualizar lista", false, v -> actualizarRed()));
        inner = tarjeta(pagina,"Visibilidad","Controla quién puede encontrarte","movil",false);
        visible = check("Mostrar mi celular en la red privada");
        addFull(inner, visible);
        discovery = textoBase("Puedes usar la IA de otro equipo sin anunciar tu celular.", 13, TENUE, false);
        addFull(inner, discovery);
        visible.setOnCheckedChangeListener((v, on) -> announce(on));
        inner = tarjeta(pagina,"Diagnóstico","Dirección IP, puertos y conexión","red",true);
        nota(inner,"El PC se anuncia mientras NEXUS está abierto en la misma red Wi-Fi. Si el botón «Actualizar lista» no muestra nada, pulsa «Diagnóstico de conexión».");
        addFull(inner, boton("Diagnóstico de conexión", false, v -> {
            InetAddress ip = localWifiAddress();
            String info = (ip == null ? "Sin IPv4 privada" : ip.getHostAddress())
                + "\nUDP 47801 · " + (lanSocket != null ? "Escuchando" : "Reconectando")
                + "\nAnfitrión · " + anfitrion.estadoTls
                + "\nChat 47802 · " + (pcConectado ? "Conectado" : "Sin conexión")
                + "\nNodo 47803 · " + (nodoRed == null ? "Detenido" : "Activo")
                + "\n" + prefs().getString("ultimoFallo", "Sin fallos de vinculación registrados");
            new AlertDialog.Builder(this).setTitle("Red local").setMessage(info).setPositiveButton("Cerrar", null).show();
        }));
        return contenedor;
    }

    /** El botón «Actualizar lista» reanuda la escucha, reanuncia el celular y repinta. */
    void actualizarRed() {
        if (!lanActivo || lanReceptor == null || !lanReceptor.isAlive()) {
            detenerReceptorLan();
            iniciarReceptorLan();
        }
        InetAddress ip = localWifiAddress();
        if (ip == null) {
            if (discovery != null) discovery.setText("Sin Wi-Fi privada. Conecta el celular y el PC a la misma red.");
        } else if (visible != null && visible.isChecked()) {
            announce(true);
        } else if (discovery != null) {
            discovery.setText("El celular no se anuncia. Marca «Mostrar mi celular» para que el PC te encuentre.");
        }
        pintarLan();
    }

    void iniciarReceptorLan() {
        if (lanActivo) return;
        lanActivo = true;
        try {
            WifiManager wm = (WifiManager) getApplicationContext().getSystemService(WIFI_SERVICE);
            if (wm != null) {
                multicastLock = wm.createMulticastLock("nexus-lan");
                multicastLock.setReferenceCounted(false);
                multicastLock.acquire();
            }
        } catch (RuntimeException ignored) {
            // Sin bloqueo multicast el socket sigue escuchando; algunas redes filtran difusión.
        }
        handler.removeCallbacks(lanTicker);
        handler.postDelayed(lanTicker, 1000);
        lanReceptor = new Thread(this::escucharLan, "nexus-lan");
        lanReceptor.setDaemon(true);
        lanReceptor.start();
    }

    void escucharLan() {
        Thread actual = Thread.currentThread();
        int espera = 500;
        byte[] buf = new byte[1024];
        while (actual == lanReceptor) {
            try (DatagramSocket socket = new DatagramSocket(null)) {
                socket.setReuseAddress(true);
                socket.setBroadcast(true);
                socket.bind(new InetSocketAddress(Lan.PUERTO));
                synchronized (this) {
                    if (actual != lanReceptor) return;
                    lanSocket = socket;
                }
                while (actual == lanReceptor) {
                    DatagramPacket p = new DatagramPacket(buf, buf.length);
                    socket.receive(p);
                    espera = 500;
                    if (!(p.getAddress() instanceof Inet4Address) || !p.getAddress().isSiteLocalAddress()) continue;
                    Lan.Anuncio a = Lan.parse(p.getData(), p.getLength());
                    if (a == null || device.equals(a.id)) continue;
                    String dir = p.getAddress().getHostAddress() + ":" + a.puerto;
                    synchronized (equiposLanMap) {
                        if (actual != lanReceptor) return;
                        if (equiposLanMap.size() >= 128 && !equiposLanMap.containsKey(a.id)) continue;
                        equiposLanMap.put(a.id, new EquipoLan(a.id, a.nombre, dir, SystemClock.elapsedRealtime()));
                    }
                }
            } catch (IOException | SecurityException ex) {
                if (actual != lanReceptor) return;
                android.util.Log.w("NexusLAN", "Reintentando escucha UDP", ex);
            } finally {
                synchronized (this) {
                    if (actual == lanReceptor) lanSocket = null;
                }
            }
            try { Thread.sleep(espera); } catch (InterruptedException fin) { return; }
            espera = Math.min(8000, espera * 2);
        }
    }

    synchronized void detenerReceptorLan() {
        lanActivo = false;
        if (multicastLock != null) {
            try {
                if (multicastLock.isHeld()) multicastLock.release();
            } catch (RuntimeException ignored) {
            }
            multicastLock = null;
        }
        handler.removeCallbacks(lanTicker);
        Thread anterior = lanReceptor;
        lanReceptor = null;
        if (lanSocket != null) lanSocket.close();
        lanSocket = null;
        if (anterior != null) anterior.interrupt();
    }

    List<Object> ultimaVistaLan;

    void pintarLan() {
        if (lanLista == null) return;
        long ahora = SystemClock.elapsedRealtime();
        List<EquipoLan> lista;
        synchronized (equiposLanMap) {
            equiposLanMap.values().removeIf(e -> ahora - e.visto > 60000);
            lista = new ArrayList<>(equiposLanMap.values());
        }
        Collections.sort(lista, Comparator.comparing((EquipoLan e) -> ahora - e.visto > 10000)
            .thenComparing(e -> e.nombre, String.CASE_INSENSITIVE_ORDER));
        // Conservar el foco y los toques mientras solo cambie la hora del anuncio.
        List<Object> vista = new ArrayList<>();
        for (EquipoLan e : lista) {
            vista.add(e.id);
            vista.add(e.nombre);
            vista.add(e.direccion);
            vista.add(ahora - e.visto <= 10000);
        }
        if (vista.equals(ultimaVistaLan)) return;
        ultimaVistaLan = vista;
        int activos = 0;
        mapa.mostrar(lista);
        lanLista.removeAllViews();
        if (lista.isEmpty()) {
            TextView vacio = textoBase("Enciende NEXUS en el PC y conecta ambos a la misma red Wi-Fi. Para usar su IA, en el PC pulsa «Alojar IA en este PC».", 13, TENUE, false);
            vacio.setPadding(dp(12), dp(12), dp(12), dp(12));
            vacio.setBackground(fondo(SUPERFICIE, 14));
            lanLista.addView(vacio, new LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT));
        } else {
            for (EquipoLan e : lista) {
                boolean activo = ahora - e.visto <= 10000;
                if (activo) activos++;
                LinearLayout fila = new LinearLayout(this);
                fila.setOrientation(LinearLayout.HORIZONTAL);
                fila.setGravity(Gravity.CENTER_VERTICAL);
                fila.setPadding(dp(12), dp(10), dp(12), dp(10));
                fila.setBackground(fondoBorde(SUPERFICIE, 14, BORDE, 1));
                fila.addView(simbolo(e.id.startsWith("android-") ? "movil" : "pc",activo ? ACENTO : TENUE),dp(34),dp(34));
                LinearLayout textos = new LinearLayout(this);
                textos.setPadding(dp(8),0,dp(4),0);
                textos.setOrientation(LinearLayout.VERTICAL);
                TextView nombre = textoBase(e.nombre, 14, TEXTO, true);
                nombre.setMaxLines(2);
                nombre.setEllipsize(android.text.TextUtils.TruncateAt.END);
                TextView detalle = textoBase(e.direccion, 12, TENUE, false);
                textos.addView(nombre);
                textos.addView(detalle);
                fila.addView(textos, new LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f));
                TextView estado = textoBase(activo ? "Activo" : "Inactivo", 12, activo ? ACENTO : TENUE, true);
                estado.setPadding(dp(10), dp(4), dp(10), dp(4));
                estado.setBackground(fondoBorde(activo ? PANEL : SUPERFICIE, 999, activo ? ACENTO : BORDE, 1));
                fila.addView(estado);
                if (activo && e.direccion.indexOf(':') == e.direccion.lastIndexOf(':')) {
                    String ip = e.direccion.substring(0, e.direccion.indexOf(':'));
                    String puerto = e.direccion.substring(e.direccion.indexOf(':') + 1);
                    detalle.setText(ip);
                    if (puerto.equals("47802") || e.id.startsWith("android-")) {
                        estado.setText("Usar IA  ›");
                        fila.setFocusable(true);
                        fila.setOnClickListener(v -> vincular(ip));
                    } else if (!e.id.startsWith("android-")) {
                        estado.setText("PC visible");
                        detalle.setText(ip + "\nAbre «Alojar IA en este PC» para usar su IA.");
                    }
                }
                LinearLayout.LayoutParams flp = new LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT);
                flp.bottomMargin = dp(8);
                lanLista.addView(fila, flp);
            }
        }
        if (lanEstado != null) {
            lanEstado.setText(lista.isEmpty() ? "Sin equipos cercanos" : activos + (activos == 1 ? " activo" : " activos") + "  ·  " + lista.size() + " en tu red");
        }
    }

    void mostrarBienvenida() {
        LinearLayout bien = new LinearLayout(this);
        bien.setOrientation(LinearLayout.VERTICAL);
        bien.setGravity(Gravity.CENTER_HORIZONTAL);
        bien.setPadding(dp(4), dp(52), dp(4), dp(20));
        TextView logo = textoBase("N", 21, contraste, true);
        logo.setGravity(Gravity.CENTER);
        logo.setBackground(fondo(ACENTO, 12));
        LinearLayout.LayoutParams logoLp = new LinearLayout.LayoutParams(dp(48), dp(48));
        bien.addView(logo, logoLp);
        TextView h1 = textoBase("¿En qué puedo ayudarte?", 23, TEXTO, true);
        h1.setGravity(Gravity.CENTER);
        LinearLayout.LayoutParams hLp = new LinearLayout.LayoutParams(LinearLayout.LayoutParams.WRAP_CONTENT, LinearLayout.LayoutParams.WRAP_CONTENT);
        hLp.topMargin = dp(16);
        bien.addView(h1, hLp);
        TextView sub = textoBase("Elige una idea o escribe tu pregunta.", 14, TENUE, false);
        sub.setGravity(Gravity.CENTER);
        LinearLayout.LayoutParams subLp = new LinearLayout.LayoutParams(LinearLayout.LayoutParams.WRAP_CONTENT, LinearLayout.LayoutParams.WRAP_CONTENT);
        subLp.topMargin = dp(6);
        bien.addView(sub, subLp);
        String[] etiquetas = {"✧    Entender un concepto", "✎    Redactar un mensaje", "☷    Organizar una tarea"};
        String[] prompts = {"Explícame algo interesante en pocas palabras.", "Ayúdame a escribir un mensaje claro y breve.", "Dame ideas prácticas para organizar una tarea."};
        for (int i = 0; i < etiquetas.length; i++) {
            final String prompt = prompts[i];
            TextView chip = textoBase(etiquetas[i], 15, TEXTO, false);
            chip.setPadding(dp(14), dp(9), dp(14), dp(9));
            chip.setBackground(fondoBorde(PANEL, 16, BORDE, 1));
            chip.setMinHeight(dp(52));
            chip.setGravity(Gravity.CENTER_VERTICAL);
            chip.setFocusable(true);
            chip.setClickable(true);
            chip.setOnClickListener(v -> {
                q.setText(prompt);
                q.setSelection(prompt.length());
                q.requestFocus();
            });
            LinearLayout.LayoutParams cLp = new LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT);
            cLp.topMargin = dp(8);
            cLp.gravity = Gravity.CENTER_HORIZONTAL;
            bien.addView(chip, cLp);
        }
        mensajes.addView(bien, new LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT));
        scrollAbajo();
    }

    void scrollAbajo() {
        scrollChat.post(() -> scrollChat.fullScroll(View.FOCUS_DOWN));
    }

    void agregarMensajeUsuario(String texto) {
        LinearLayout fila = new LinearLayout(this);
        fila.setOrientation(LinearLayout.HORIZONTAL);
        fila.setGravity(Gravity.END);
        TextView b = textoBase(texto, 15, TEXTO, false);
        b.setPadding(dp(13), dp(10), dp(13), dp(10));
        b.setBackground(fondoBurbuja(SUPERFICIE, 20, 5));
        b.setMaxWidth((int) (getResources().getDisplayMetrics().widthPixels * 0.82));
        b.setTextIsSelectable(true);
        fila.addView(b, new LinearLayout.LayoutParams(LinearLayout.LayoutParams.WRAP_CONTENT, LinearLayout.LayoutParams.WRAP_CONTENT));
        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT);
        lp.topMargin = dp(14);
        mensajes.addView(fila, lp);
        scrollAbajo();
    }

    TextView agregarMensajeAsistente(String texto, boolean error, boolean pensandoAhora) {
        LinearLayout fila = new LinearLayout(this);
        fila.setOrientation(LinearLayout.HORIZONTAL);
        fila.setGravity(Gravity.TOP);
        TextView avatar = textoBase("N", 12, contraste, true);
        avatar.setGravity(Gravity.CENTER);
        avatar.setBackground(fondo(ACENTO, 999));
        LinearLayout.LayoutParams avLp = new LinearLayout.LayoutParams(dp(28), dp(28));
        avLp.rightMargin = dp(10);
        fila.addView(avatar, avLp);
        TextView cuerpo = textoBase(texto, 15, error ? PELIGRO : TEXTO, false);
        cuerpo.setMaxWidth((int) (getResources().getDisplayMetrics().widthPixels * 0.75));
        cuerpo.setTextIsSelectable(true);
        if (pensandoAhora) cuerpo.setTypeface(null, Typeface.ITALIC);
        fila.addView(cuerpo, new LinearLayout.LayoutParams(LinearLayout.LayoutParams.WRAP_CONTENT, LinearLayout.LayoutParams.WRAP_CONTENT));
        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT);
        lp.topMargin = dp(14);
        mensajes.addView(fila, lp);
        scrollAbajo();
        return cuerpo;
    }

    void nuevoChat() {
        if (busy || vinculando) return;
        turns = new JSONArray();
        session = "";
        mensajes.removeAllViews();
        mostrarBienvenida();
        estadoChat.setText(estadoConexion());
        q.setText("");
        pensando = null;
    }

    String estadoConexion() {
        if (anfitrion != null && anfitrion.isActive()) return "IA en este celular · lista";
        if (pcConectado && datosPcValidos()) return "LAN · " + pcModelo;
        if (datosPcValidos()) return "PC configurado · pulsa Conectar";
        return "Sin conexión · elige un equipo en LAN";
    }

    void actualizarEstadoChat() {
        if (busy || vinculando) return;
        if (estadoChat != null) estadoChat.setText(estadoConexion());
    }

    void enviarChat() {
        if (busy || vinculando) return;
        final String question = q.getText().toString().trim();
        if (question.isEmpty()) return;
        if (question.length() > 2000) {
            estadoChat.setText("Escribe hasta 2000 caracteres.");
            return;
        }
        final boolean local = anfitrion != null && anfitrion.isActive();
        String ip = "", hash = "", token = "";
        if (!local) {
            if (!puedeConsumir()) {
                estadoChat.setText("Modo Colaborador: cambia a Consumidor o Híbrido para usar IA de otros equipos.");
                return;
            }
            if (!datosPcValidos()) {
                estadoChat.setText("Elige un equipo en LAN o aloja la IA en este celular.");
                mostrarTab(1);
                return;
            }
            String[] vals = datosPc();
            ip = vals[0];
            hash = vals[1];
            token = vals[2];
            String id = hash + token;
            if (!session.equals(id)) {
                turns = new JSONArray();
                session = id;
            }
        } else {
            String id = "local:" + anfitrion.getUrl();
            if (!session.equals(id)) {
                turns = new JSONArray();
                session = id;
            }
        }
        final boolean online = web != null && web.isChecked();
        if (online && web != null) web.setChecked(false);
        final JSONArray context = turns;
        final String fip = ip, fhash = hash, ftoken = token;
        busy = true;
        botonEnviar.setEnabled(false);
        botonEnviar.setAlpha(0.45f);
        q.setEnabled(false);
        estadoChat.setText(local ? "Generando en el celular…" : "Generando en el PC…");
        agregarMensajeUsuario(question);
        q.setText("");
        pensando = agregarMensajeAsistente("Pensando…", false, true);
        final TextView burbuja = pensando;
        new Thread(() -> {
            try {
                JSONObject data = local
                    ? anfitrion.ask(question, context, online)
                    : consultarPc(fip, fhash, ftoken, question, context, online);
                final String answer = data.getString("text");
                StringBuilder refs = new StringBuilder();
                JSONArray src = data.optJSONArray("sources");
                if (src != null) {
                    for (int i = 0; i < src.length(); i++) refs.append("\n").append(src.getJSONObject(i).getString("url"));
                }
                final String full = answer + refs;
                final String tokens = data.has("tokens") ? String.valueOf(data.opt("tokens")) : "";
                final boolean offline = data.optBoolean("offline", false);
                runOnUiThread(() -> {
                    busy = false;
                    botonEnviar.setEnabled(true);
                    botonEnviar.setAlpha(1f);
                    q.setEnabled(true);
                    if (context != turns) return;
                    burbuja.setTypeface(null, Typeface.NORMAL);
                    burbuja.setTextColor(TEXTO);
                    burbuja.setText(full);
                    try {
                        context.put(new JSONArray().put(question).put(answer));
                        while (context.length() > 6) context.remove(0);
                    } catch (Exception ignored) {
                    }
                    String extra = tokens.isEmpty() ? "" : " · Tokens · " + tokens;
                    estadoChat.setText((local ? "IA en este celular" : data.optBoolean("distributed") ? "Inferencia distribuida" : data.optBoolean("recovered") ? "PC · Respaldo local" : "PC") + extra + (online && offline ? " · Sin web" : ""));
                });
            } catch (final Exception ex) {
                runOnUiThread(() -> {
                    busy = false;
                    botonEnviar.setEnabled(true);
                    botonEnviar.setAlpha(1f);
                    q.setEnabled(true);
                    if (context != turns) return;
                    burbuja.setTypeface(null, Typeface.NORMAL);
                    burbuja.setTextColor(PELIGRO);
                    burbuja.setText("No se pudo responder. " + mensaje(ex));
                    estadoChat.setText("Error de conexión");
                });
            }
        }).start();
    }

    String valor(EditText e) {
        return e.getText().toString().trim();
    }

    String[] datosPc() {
        String ip = valor(pcHost).replaceFirst("^https://", "").replaceFirst("(:47802)?/?$", "");
        String hash = valor(pin).replace(":", "").replace(" ", "").toUpperCase(Locale.US);
        String token = valor(key);
        return new String[]{ip, hash, token};
    }

    boolean datosPcValidos() {
        if (pcHost == null || pin == null || key == null) return false;
        String[] v = datosPc();
        return v[0].matches("(10\\.\\d{1,3}|192\\.168|172\\.(1[6-9]|2\\d|3[01]))\\.\\d{1,3}\\.\\d{1,3}")
            && v[1].matches("[A-F0-9]{64}")
            && v[2].matches("[\\w-]{24}|[\\w-]{32}");
    }

    static SSLContext contextoPc(final String hash) throws Exception {
        SSLContext tls = SSLContext.getInstance("TLS");
        tls.init(null, new TrustManager[]{new X509TrustManager() {
            public X509Certificate[] getAcceptedIssuers() { return new X509Certificate[0]; }
            public void checkClientTrusted(X509Certificate[] c, String a) throws CertificateException { throw new CertificateException(); }
            public void checkServerTrusted(X509Certificate[] c, String a) throws CertificateException {
                try {
                    if (c.length == 0 || !fingerprint(c[0]).equals(hash)) throw new CertificateException();
                    c[0].checkValidity();
                } catch (GeneralSecurityException ex) {
                    throw new CertificateException(ex);
                }
            }
        }}, null);
        return tls;
    }

    JSONObject consultarPc(String ip, String hash, String token, String question, JSONArray context, boolean online) throws Exception {
        SSLContext tls = contextoPc(hash);
        HttpsURLConnection conn = null;
        try {
            conn = (HttpsURLConnection) new URL("https://" + ip + ":47802/chat").openConnection();
            fijarIdentidad(conn, tls, hash);
            conn.setConnectTimeout(8000);
            conn.setReadTimeout(180000);
            conn.setRequestProperty("Authorization", "Bearer " + token);
            conn.setRequestMethod("POST");
            conn.setDoOutput(true);
            conn.setRequestProperty("Content-Type", "application/json");
            JSONObject body = new JSONObject().put("q", question).put("history", context).put("web", online);
            try (OutputStream out = conn.getOutputStream()) {
                out.write(body.toString().getBytes(StandardCharsets.UTF_8));
            }
            int status = conn.getResponseCode();
            if (status != 200) throw new IOException("HTTP " + status);
            StringBuilder buf = new StringBuilder();
            try (BufferedReader in = new BufferedReader(new InputStreamReader(conn.getInputStream(), StandardCharsets.UTF_8))) {
                String line;
                while ((line = in.readLine()) != null && buf.length() < 65536) buf.append(line);
            }
            return new JSONObject(buf.toString());
        } finally {
            if (conn != null) conn.disconnect();
        }
    }

    private volatile int intento;
    private boolean vinculando;

    void cancelarVinculo() {
        intento++;
        vinculando = false;
        pcConectado = false;
        pcModelo = "";
        pin.setText("");
        key.setText("");
        pcHost.setText("");
        estadoPc.setText("Sin conexión");
        actualizarEstadoChat();
    }

    void avisoVinculo(int actual, String mensaje) {
        if (actual != intento) return;
        vinculando = false;
        prefs().edit().putString("ultimoFallo", new Date() + " · " + mensaje).apply();
        estadoChat.setText(mensaje);
        estadoPc.setText(mensaje);
    }
    // Descubrir la identidad sin enviar HTTP ni secretos en la primera conexión.
    private String observar(String ip) throws Exception {
        final String[] observed = {null};
        SSLContext probe = SSLContext.getInstance("TLS");
        probe.init(null, new TrustManager[]{new X509TrustManager() {
            public X509Certificate[] getAcceptedIssuers() { return new X509Certificate[0]; }
            public void checkClientTrusted(X509Certificate[] chain, String type) throws CertificateException {
                throw new CertificateException();
            }
            public void checkServerTrusted(X509Certificate[] chain, String type) throws CertificateException {
                try {
                    chain[0].checkValidity();
                    observed[0] = fingerprint(chain[0]);
                } catch (Exception e) { throw new CertificateException(e); }
                throw new CertificateException("Solo descubrimiento");
            }
        }}, null);
        try (SSLSocket socket = (SSLSocket) probe.getSocketFactory().createSocket()) {
            socket.connect(new InetSocketAddress(ip, 47802), 5000);
            socket.setSoTimeout(5000);
            try { socket.startHandshake(); }
            catch (IOException e) { if (observed[0] == null) throw e; }
        }
        if (observed[0] == null) throw new IOException("Sin identidad");
        return observed[0];
    }

    static void fijarIdentidad(HttpsURLConnection conn, SSLContext tls, String expected) {
        conn.setSSLSocketFactory(tls.getSocketFactory());
        // AndroidKeyStore usa un certificado sin el nombre DNS de la red.
        conn.setHostnameVerifier((host, session) -> {
            try { return expected.equals(fingerprint((X509Certificate) session.getPeerCertificates()[0])); }
            catch (Exception e) { return false; }
        });
        conn.setInstanceFollowRedirects(false);
    }

    void vincular(String ip) {
        if (busy || hostBusy || anfitrion.isActive()) {
            Toast.makeText(this, "Finaliza la tarea o detén el alojamiento antes de cambiar de nodo.", Toast.LENGTH_LONG).show();
            return;
        }
        if (!puedeConsumir()) {
            Toast.makeText(this, "Modo Colaborador: cambia a Consumidor o Híbrido para usar IA de otros equipos.", Toast.LENGTH_LONG).show();
            return;
        }
        cancelarVinculo();
        final int actual = ++intento;
        vinculando = true;
        mostrarTab(0);
        estadoChat.setText("Buscando IA en " + ip);
        pcConectado = false;
        new Thread(() -> {
            try {
                if (!InetAddress.getByName(ip).isSiteLocalAddress()) throw new IOException();
                String huella = observar(ip);
                // Cada toque pide permiso nuevo. El sondeo mantiene el mismo código.
                String anterior = prefs().getString("lan-" + huella, "");
                String token = secret(18);
                String id = Lan.digest(token);
                SSLContext tls = contextoPc(huella);
                runOnUiThread(() -> {
                    if (actual == intento) estadoChat.setText("Compara " + Lan.code(huella, id) + " con el anfitrión. Esperando permiso…");
                });
                for (int i = 0; i < 40 && actual == intento; i++) {
                    HttpsURLConnection c = (HttpsURLConnection) new URL("https://" + ip + ":47802/pair").openConnection();
                    try {
                        fijarIdentidad(c, tls, huella);
                        c.setRequestMethod("POST");
                        c.setConnectTimeout(5000);
                        c.setReadTimeout(6000);
                        c.setRequestProperty("X-Nexus-Id", id);
                        if (!anterior.isEmpty()) c.setRequestProperty("X-Nexus-Previous", anterior);
                        int status = c.getResponseCode();
                        if (status == 200) {
                            runOnUiThread(() -> {
                                if (actual != intento) return;
                                vinculando = false;
                                if (busy || anfitrion.isActive()) return;
                                prefs().edit().putString("lan-" + huella, token).apply();
                                if (!session.equals(huella + token)) nuevoChat();
                                pcHost.setText(ip);
                                pin.setText(huella);
                                key.setText(token);
                                estadoChat.setText("Verificando modelo…");
                                verificarPc();
                            });
                            return;
                        }
                        if (status != 202) {
                            String error = status == 429 ? "Otra solicitud en curso." : status == 403 ? "El anfitrión rechazó la solicitud." : "No se pudo solicitar acceso.";
                            runOnUiThread(() -> { avisoVinculo(actual, error); });
                            return;
                        }
                    } finally { c.disconnect(); }
                    Thread.sleep(1500);
                }
                throw new IOException();
            } catch (Exception ex) {
                runOnUiThread(() -> {
                    avisoVinculo(actual, "Sin acceso. Comprueba que el nodo esté alojando IA y vuelve a LAN.");
                });
            }
        }, "nexus-pair").start();
    }

    void verificarPc() {
        if (busy || vinculando) return;
        if (!puedeConsumir()) {
            estadoPc.setText("Modo Colaborador: cambia a Consumidor o Híbrido para usar IA de otros equipos.");
            return;
        }
        if (!datosPcValidos()) {
            estadoPc.setText("Revisa la IP privada, huella de 64 caracteres y clave.");
            return;
        }
        final String[] v = datosPc();
        estadoPc.setText("Conectando…");
        new Thread(() -> {
            HttpsURLConnection conn = null;
            try {
                SSLContext tls = contextoPc(v[1]);
                conn = (HttpsURLConnection) new URL("https://" + v[0] + ":47802/modelos").openConnection();
                fijarIdentidad(conn, tls, v[1]);
                conn.setConnectTimeout(8000);
                conn.setReadTimeout(15000);
                conn.setRequestProperty("Authorization", "Bearer " + v[2]);
                int status = conn.getResponseCode();
                if (status != 200) throw new IOException("HTTP " + status);
                StringBuilder buf = new StringBuilder();
                try (BufferedReader in = new BufferedReader(new InputStreamReader(conn.getInputStream(), StandardCharsets.UTF_8))) {
                    String line;
                    while ((line = in.readLine()) != null && buf.length() < 65536) buf.append(line);
                }
                final String activo = new JSONObject(buf.toString()).getString("activo");
                runOnUiThread(() -> {
                    if (!java.util.Arrays.equals(v, datosPc())) return;
                    pcConectado = true;
                    pcModelo = activo;
                    if (panelDispositivo.getVisibility() == View.VISIBLE && !anfitrion.isActive()) mostrarTab(0);
                    estadoPc.setText("Modelo · " + activo);
                    actualizarEstadoChat();
                });
            } catch (final Exception ex) {
                runOnUiThread(() -> {
                    if (!java.util.Arrays.equals(v, datosPc())) return;
                    pcConectado = false;
                    estadoPc.setText("Revisa el PC, la red, la huella y la clave. " + mensaje(ex));
                    actualizarEstadoChat();
                });
            } finally {
                if (conn != null) conn.disconnect();
            }
        }).start();
    }

    boolean puedeConsumir() {
        return modo == 0 || modo == 2;
    }

    boolean puedeAportar() {
        return modo == 1 || modo == 2;
    }

    void actualizarModoUi() {
        TextView[] botones = {modoConsumidor, modoColaborador, modoHibrido};
        for (int i = 0; i < botones.length; i++) {
            if (botones[i] == null) continue;
            boolean activo = modo == i;
            botones[i].setSelected(activo);
            botones[i].setText((activo ? "●    " : "○    ") + new String[]{"Consumidor","Colaborador","Híbrido"}[i]);
            botones[i].setBackground(fondoBorde(activo ? matiz(ACENTO,26) : SUPERFICIE,14,activo ? ACENTO : BORDE,1));
            botones[i].setTextColor(activo ? ACENTO : TEXTO);
            botones[i].setTypeface(null,activo ? Typeface.BOLD : Typeface.NORMAL);
        }
        resumenModo.setText("Android " + Build.VERSION.RELEASE + "  ·  " + new String[]{"Consumidor","Colaborador","Híbrido"}[modo]);
        modoEstado.setText(modo == 0 ? "Usa la IA de otros equipos sin aportar recursos."
            : modo == 1 ? "Puedes aportar recursos cuando lo autorices. El chat remoto está desactivado."
            : "Usa la IA de la red y elige si quieres aportar recursos.");
    }

    void cambiarModo(int nuevo) {
        if (nuevo < 0 || nuevo > 2) return;
        modo = nuevo;
        prefs().edit().putInt("modo", modo).apply();
        if (modo == 0) {
            if (nodoRed != null) detenerNodoRed();
            if ((anfitrion != null && anfitrion.isActive()) || hostBusy) detenerHost();
        }
        if (modo == 1) cancelarVinculo();
        actualizarModoUi();
        actualizarEstadoChat();
        Toast.makeText(this, "Modo " + (modo == 0 ? "Consumidor" : modo == 1 ? "Colaborador" : "Híbrido"), Toast.LENGTH_SHORT).show();
    }

    static String limpiarNombre(String texto) {
        if (texto == null) return "";
        StringBuilder s = new StringBuilder();
        for (int i = 0; i < texto.length(); i++) {
            char c = texto.charAt(i);
            if (!Character.isISOControl(c)) s.append(c);
        }
        String limpio = s.toString().trim();
        return limpio.length() > 32 ? limpio.substring(0, 32).trim() : limpio;
    }

    String nombreDispositivo() {
        String guardado = limpiarNombre(prefs().getString("nombre_dispositivo", ""));
        return guardado.isEmpty() ? "Android " + device.substring(8, 12) : guardado;
    }

    void guardarNombre() {
        if (nombreCampo == null) return;
        String limpio = limpiarNombre(nombreCampo.getText().toString());
        if (limpio.isEmpty()) {
            Toast.makeText(this, "Escribe un nombre de 1 a 32 caracteres.", Toast.LENGTH_LONG).show();
            return;
        }
        prefs().edit().putString("nombre_dispositivo", limpio).apply();
        nombreCampo.setText(limpio);
        if (nombrePortada != null) nombrePortada.setText(limpio);
        if (nodoRed != null) {
            detenerNodoRed();
            aportarRecursos();
        } else if (visible != null && visible.isChecked()) announce(true);
        Toast.makeText(this, "Nombre guardado: " + limpio, Toast.LENGTH_SHORT).show();
    }

    String etiquetaRed() {
        String label = nombreDispositivo();
        if (anfitrion != null && anfitrion.isActive() && anfitrion.getUrl().endsWith(":47802")) {
            String name = anfitrion.getModelName().replaceAll("[^a-zA-Z0-9._-]", "_");
            label += " - " + name.substring(0, Math.min(40, name.length()));
        }
        if (nodoRed != null) label += " - Recursos";
        return label.length() > 100 ? label.substring(0, 100) : label;
    }

    void colaborarIA() {
        if (!puedeAportar() || !allow.isChecked()) {
            Toast.makeText(this, "Elige Colaborador o Híbrido y autoriza CPU y RAM.", Toast.LENGTH_LONG).show();
            return;
        }
        if (busy || hostBusy || vinculando || nodoRed != null || anfitrion.isActive() || modeloDescargando) {
            Toast.makeText(this, "Termina la tarea o detén el nodo y la IA local antes de colaborar.", Toast.LENGTH_LONG).show();
            return;
        }
        int ram = 256 << Math.max(0, Math.min(2, limites.getSelectedItemPosition()));
        ActivityManager.MemoryInfo info = new ActivityManager.MemoryInfo();
        getSystemService(ActivityManager.class).getMemoryInfo(info);
        int cpu = hilos(true, Runtime.getRuntime().availableProcessors(), (int)(info.availMem >> 20), ram);
        if (cpu == 0 || info.lowMemory) {
            Toast.makeText(this, "Recursos insuficientes. Reduce el límite de memoria.", Toast.LENGTH_LONG).show();
            return;
        }
        allow.setChecked(false);
        startActivity(new Intent(this, Worker.class).putExtra("allow", true)
            .putExtra("threads", cpu).putExtra("ram", ram));
    }

    void aportarRecursos() {
        if (nodoRed != null) {
            detenerNodoRed();
            return;
        }
        if (!puedeAportar()) {
            Toast.makeText(this, "Modo Consumidor: cambia a Colaborador o Híbrido para aportar recursos.", Toast.LENGTH_LONG).show();
            return;
        }
        if (!allow.isChecked()) {
            Toast.makeText(this, "Marca la autorización para usar CPU y RAM de este celular.", Toast.LENGTH_LONG).show();
            return;
        }
        int ram = 256 << Math.max(0, Math.min(2, limites.getSelectedItemPosition()));
        int cpu = Math.max(1, Runtime.getRuntime().availableProcessors());
        NodoRed nuevo = new NodoRed(device, etiquetaRed(), cpu, ram, msg -> runOnUiThread(() ->
            Toast.makeText(this, msg, Toast.LENGTH_SHORT).show()));
        try {
            nuevo.iniciar();
        } catch (IOException e) {
            Toast.makeText(this, "No se pudo aportar a la red (puerto 47803 ocupado).", Toast.LENGTH_LONG).show();
            return;
        }
        nodoRed = nuevo;
        if (botonAportar != null) botonAportar.setText("Dejar de aportar recursos");
        if (visible != null && !visible.isChecked()) visible.setChecked(true);
        else announce(true);
        Toast.makeText(this, "Aportando CPU y RAM a la red privada sin contraseñas.", Toast.LENGTH_LONG).show();
    }

    void detenerNodoRed() {
        NodoRed n = nodoRed;
        nodoRed = null;
        if (n != null) n.detener();
        if (botonAportar != null) botonAportar.setText("Aportar recursos a la red");
        if (visible != null && visible.isChecked()) announce(true);
    }

    void alternarHost() {
        if (hostBusy || vinculando || busy) return;
        if (anfitrion != null && anfitrion.isActive()) {
            detenerHost();
            return;
        }
        if (!puedeAportar()) {
            hostEstado.setText("Modo Consumidor: cambia a Colaborador o Híbrido para alojar IA.");
            return;
        }
        if (modeloSeleccionado == null || !modeloSeleccionado.isFile()) {
            hostEstado.setText("Elige o descarga un modelo GGUF primero.");
            return;
        }
        if (!hostAllow.isChecked()) {
            hostEstado.setText("Marca la autorización para usar CPU y RAM de este celular.");
            return;
        }
        ActivityManager.MemoryInfo info = new ActivityManager.MemoryInfo();
        getSystemService(ActivityManager.class).getMemoryInfo(info);
        if (info.availMem < 700L * 1048576L) {
            hostEstado.setText("Memoria libre insuficiente. Deja al menos 700 MB libres.");
            return;
        }
        hostBusy = true;
        botonHost.setEnabled(false);
        botonHost.setAlpha(0.5f);
        hostEstado.setText("Iniciando IA local…");
        Intent servicio = new Intent(this, HostService.class);
        if (android.os.Build.VERSION.SDK_INT >= 26) startForegroundService(servicio);
        else startService(servicio);
        int threads = Math.max(1, Math.min(2, Runtime.getRuntime().availableProcessors() / 2));
        final File model = modeloSeleccionado;
        new Thread(() -> anfitrion.start(model, threads, new Host.Listener() {
            public void onProgress(final String msg) {
                runOnUiThread(() -> {
                    if (!isFinishing()) hostEstado.setText(msg);
                });
            }
            public void onStarted(final String info) {
                runOnUiThread(() -> {
                    hostBusy = false;
                    botonHost.setEnabled(true);
                    botonHost.setAlpha(1f);
                    botonHost.setText("Detener IA en el celular");
                    hostEstado.setText("Modelo activo · " + anfitrion.getModelName() + "\n" + anfitrion.estadoTls + "\nToca aquí para consultar el acceso manual al navegador.");
                    hostEstado.setOnClickListener(v -> {
                        if (anfitrion.isActive()) new AlertDialog.Builder(Main.this)
                            .setTitle("Acceso manual al navegador").setMessage(info)
                            .setPositiveButton("Cerrar", null).show();
                    });
                    if (anfitrion.getUrl().endsWith(":47802")) {
                        if (visible.isChecked()) announce(true);
                        else visible.setChecked(true);
                    }
                    actualizarEstadoChat();
                    Toast.makeText(Main.this, "IA local lista", Toast.LENGTH_SHORT).show();
                });
            }
            public void onError(final String msg) {
                runOnUiThread(() -> {
                    stopService(new Intent(Main.this, HostService.class));
                    hostBusy = false;
                    botonHost.setEnabled(true);
                    botonHost.setAlpha(1f);
                    botonHost.setText("Alojar IA en el celular");
                    hostEstado.setText(msg);
                    actualizarEstadoChat();
                });
            }
        })).start();
    }

    void detenerHost() {
        stopService(new Intent(this, HostService.class));
        if (visible != null && nodoRed == null) visible.setChecked(false);
        else if (nodoRed != null) announce(true);
        if (anfitrion != null) anfitrion.stop();
        hostBusy = false;
        if (botonHost != null) {
            botonHost.setEnabled(true);
            botonHost.setAlpha(1f);
            botonHost.setText("Alojar IA en el celular");
        }
        if (hostAllow != null) hostAllow.setChecked(false);
        if (hostEstado != null) { hostEstado.setOnClickListener(null); hostEstado.setText("IA local detenida."); }
        actualizarEstadoChat();
    }

    SharedPreferences prefs() {
        return getSharedPreferences("nexus", MODE_PRIVATE);
    }

    void cargarModeloGuardado() {
        String ruta = prefs().getString("modelo", "");
        if (!ruta.isEmpty()) {
            File f = new File(ruta);
            if (f.isFile()) modeloSeleccionado = f;
        }
        mostrarModelo();
    }

    void mostrarModelo() {
        if (modeloSeleccionado != null && modeloSeleccionado.isFile()) {
            long mb = modeloSeleccionado.length() / 1048576L;
            modeloEstado.setText("Modelo: " + modeloSeleccionado.getName() + " · " + mb + " MB");
        } else {
            modeloSeleccionado = null;
            modeloEstado.setText("Sin modelo elegido. Elige un GGUF del teléfono o descarga una IA.");
        }
    }

    void seleccionarModelo(File f) {
        modeloSeleccionado = f;
        prefs().edit().putString("modelo", f.getAbsolutePath()).apply();
        mostrarModelo();
    }

    void elegirModelo() {
        if (modeloDescargando) return;
        Intent intent = new Intent(Intent.ACTION_OPEN_DOCUMENT);
        intent.addCategory(Intent.CATEGORY_OPENABLE);
        intent.setType("*/*");
        startActivityForResult(intent, 41);
    }

    @Override protected void onActivityResult(int requestCode, int resultCode, Intent data) {
        super.onActivityResult(requestCode, resultCode, data);
        if (requestCode == 41 && resultCode == RESULT_OK && data != null && data.getData() != null) {
            copiarModelo(data.getData());
        }
    }

    void copiarModelo(final Uri uri) {
        if (modeloDescargando) return;
        if ((anfitrion != null && anfitrion.isActive()) || hostBusy) {
            Toast.makeText(this, "Detén la IA local antes de cambiar de modelo.", Toast.LENGTH_LONG).show();
            return;
        }
        String name = "modelo.gguf";
        try (Cursor c = getContentResolver().query(uri, new String[]{OpenableColumns.DISPLAY_NAME}, null, null, null)) {
            if (c != null && c.moveToFirst()) {
                int idx = c.getColumnIndex(OpenableColumns.DISPLAY_NAME);
                if (idx >= 0) {
                    String s = c.getString(idx);
                    if (s != null && !s.trim().isEmpty()) name = s.trim();
                }
            }
        } catch (Exception ignored) {
        }
        name = name.replaceAll("[^A-Za-z0-9._-]", "_");
        if (!name.toLowerCase(Locale.US).endsWith(".gguf")) name += ".gguf";
        final String fileName = name;
        modeloDescargando = true;
        botonElegir.setEnabled(false);
        botonDescargar.setEnabled(false);
        modeloEstado.setText("Copiando " + fileName + "…");
        new Thread(() -> {
            File dir = new File(getFilesDir(), "modelos");
            dir.mkdirs();
            File dest = new File(dir, fileName);
            File tmp = new File(dir, fileName + ".part");
            try {
                try (InputStream in = getContentResolver().openInputStream(uri); OutputStream out = new FileOutputStream(tmp)) {
                    if (in == null) throw new IOException("No se pudo abrir el archivo.");
                    byte[] buf = new byte[65536];
                    int n;
                    long total = 0, last = 0;
                    while ((n = in.read(buf)) != -1) {
                        out.write(buf, 0, n);
                        total += n;
                        if (total - last > 2L * 1048576L) {
                            last = total;
                            final long mb = total / 1048576L;
                            runOnUiThread(() -> {
                                if (!isFinishing()) modeloEstado.setText("Copiando " + fileName + " · " + mb + " MB");
                            });
                        }
                    }
                    out.flush();
                }
                if (dest.exists() && !dest.delete()) throw new IOException("No se pudo reemplazar el modelo.");
                if (!tmp.renameTo(dest)) throw new IOException("No se pudo guardar el modelo.");
                runOnUiThread(() -> {
                    terminarModelo();
                    seleccionarModelo(dest);
                    Toast.makeText(Main.this, "Modelo elegido", Toast.LENGTH_SHORT).show();
                });
            } catch (final Exception e) {
                tmp.delete();
                runOnUiThread(() -> {
                    terminarModelo();
                    modeloEstado.setText("No se pudo copiar: " + mensaje(e));
                });
            }
        }).start();
    }

    void descargarModelo() {
        if (modeloDescargando) return;
        if ((anfitrion != null && anfitrion.isActive()) || hostBusy) {
            Toast.makeText(this, "Detén la IA local antes de cambiar de modelo.", Toast.LENGTH_LONG).show();
            return;
        }
        int elegido = 0;
        if (modelosSpinner != null && modelosSpinner.getSelectedItemPosition() >= 0) {
            elegido = Math.min(MODELOS.length - 1, modelosSpinner.getSelectedItemPosition());
        }
        final String[] modelo = MODELOS[elegido];
        modeloDescargando = true;
        botonElegir.setEnabled(false);
        botonDescargar.setEnabled(false);
        modeloEstado.setText("Preparando descarga…");
        new Thread(() -> {
            File dir = new File(getFilesDir(), "modelos");
            dir.mkdirs();
            File dest = new File(dir, modelo[1]);
            File tmp = new File(dir, dest.getName() + ".part");
            try {
                if (dest.isFile() && modelo[3].equalsIgnoreCase(sha256(dest))) {
                    runOnUiThread(() -> {
                        terminarModelo();
                        seleccionarModelo(dest);
                        Toast.makeText(Main.this, "Modelo listo", Toast.LENGTH_SHORT).show();
                    });
                    return;
                }
                if (dest.isFile()) dest.delete();
                HttpURLConnection conn = (HttpURLConnection) new URL(modelo[2]).openConnection();
                try {
                    conn.setInstanceFollowRedirects(true);
                    conn.setConnectTimeout(30000);
                    conn.setReadTimeout(60000);
                    conn.setRequestProperty("User-Agent", "NexusAI/1.0");
                    int code = conn.getResponseCode();
                    if (code != 200) throw new IOException("HTTP " + code);
                    MessageDigest md = MessageDigest.getInstance("SHA-256");
                    long total = 0, last = 0;
                    try (InputStream in = conn.getInputStream(); FileOutputStream out = new FileOutputStream(tmp)) {
                        byte[] buf = new byte[65536];
                        int n;
                        while ((n = in.read(buf)) != -1) {
                            out.write(buf, 0, n);
                            md.update(buf, 0, n);
                            total += n;
                            long now = System.currentTimeMillis();
                            if (now - last > 400) {
                                last = now;
                                final long mb = total / 1048576L;
                                runOnUiThread(() -> {
                                    if (!isFinishing()) modeloEstado.setText("Descargando " + modelo[0] + " · " + mb + " MB");
                                });
                            }
                        }
                    }
                    StringBuilder hex = new StringBuilder();
                    for (byte b : md.digest()) hex.append(String.format(Locale.US, "%02x", b & 255));
                    if (!modelo[3].equalsIgnoreCase(hex.toString())) {
                        tmp.delete();
                        throw new IOException("El archivo no coincide con el original. No se activó.");
                    }
                } finally {
                    conn.disconnect();
                }
                if (dest.exists() && !dest.delete()) throw new IOException("No se pudo reemplazar el modelo.");
                if (!tmp.renameTo(dest)) throw new IOException("No se pudo guardar el modelo.");
                runOnUiThread(() -> {
                    terminarModelo();
                    seleccionarModelo(dest);
                    Toast.makeText(Main.this, "Modelo listo", Toast.LENGTH_SHORT).show();
                });
            } catch (final Exception e) {
                tmp.delete();
                runOnUiThread(() -> {
                    terminarModelo();
                    modeloEstado.setText("No se pudo descargar: " + mensaje(e) + " Puedes elegir un GGUF del teléfono.");
                });
            }
        }).start();
    }

    void terminarModelo() {
        modeloDescargando = false;
        botonElegir.setEnabled(true);
        botonDescargar.setEnabled(true);
    }

    static String sha256(File file) throws Exception {
        MessageDigest md = MessageDigest.getInstance("SHA-256");
        try (InputStream in = new FileInputStream(file)) {
            byte[] buf = new byte[65536];
            int n;
            while ((n = in.read(buf)) != -1) md.update(buf, 0, n);
        }
        StringBuilder hex = new StringBuilder();
        for (byte b : md.digest()) hex.append(String.format(Locale.US, "%02x", b & 255));
        return hex.toString();
    }

    static String mensaje(Exception e) {
        String msg = e.getMessage();
        return msg == null || msg.trim().isEmpty() ? e.getClass().getSimpleName() : msg;
    }

    static String secret(int bytes) {
        byte[] data = new byte[bytes];
        new SecureRandom().nextBytes(data);
        return Base64.getUrlEncoder().withoutPadding().encodeToString(data);
    }

    static InetAddress localWifiAddress() {
        try {
            for (NetworkInterface nic : Collections.list(NetworkInterface.getNetworkInterfaces())) {
                if (!nic.isUp() || nic.isLoopback() || !nic.getName().startsWith("wlan")) continue;
                for (InetAddress addr : Collections.list(nic.getInetAddresses())) {
                    if (addr instanceof Inet4Address && addr.isSiteLocalAddress()) return addr;
                }
            }
        } catch (Exception ignored) {
        }
        return null;
    }

    static String fingerprint(X509Certificate cert) throws GeneralSecurityException {
        StringBuilder s = new StringBuilder();
        for (byte b : MessageDigest.getInstance("SHA-256").digest(cert.getEncoded())) {
            s.append(String.format(Locale.US, "%02X", b & 255));
        }
        return s.toString();
    }

    // Anuncio v1 de nexus.proto. Solo ASCII corto y puerto UDP de presencia.
    void announce(boolean enabled) {
        Thread previous = sender;
        sender = null;
        if (previous != null) previous.interrupt();
        if (discovery != null) discovery.setText("Visibilidad desactivada");
        if (!enabled) return;
        final String manual = anfitrion.isActive() ? "" : valor(pcHost).replaceFirst("^https?://", "").replaceFirst("/.*$", "").replaceFirst(":.*$", "");
        sender = new Thread(() -> {
            Thread current = Thread.currentThread();
            while (sender == current) {
                String result = "Sin red privada. Revisa el Wi-Fi.";
                try (DatagramSocket socket = new DatagramSocket()) {
                    socket.setBroadcast(true);
                    byte[] data = Lan.presence(device, etiquetaRed());
                    InetAddress pc = null;
                    if (manual.matches("[0-9]{1,3}([.][0-9]{1,3}){3}")) {
                        InetAddress elegida = InetAddress.getByName(manual);
                        if (elegida.isSiteLocalAddress()) pc = elegida;
                    }
                    for (NetworkInterface nic : Collections.list(NetworkInterface.getNetworkInterfaces())) {
                        if (!nic.isUp() || nic.isLoopback()) continue;
                        for (InterfaceAddress addr : nic.getInterfaceAddresses()) {
                            InetAddress ip = addr.getAddress(), dest = addr.getBroadcast();
                            if (!(ip instanceof Inet4Address) || !ip.isSiteLocalAddress()) continue;
                            if (pc != null) dest = pc;
                            else if (dest == null) dest = InetAddress.getByName("255.255.255.255");
                            if (dest == null) continue;
                            if (sender != current) return;
                            socket.send(new DatagramPacket(data, data.length, dest, Lan.PUERTO));
                            result = "Anuncio enviado desde " + ip.getHostAddress()
                                + (pc != null ? " al PC " + pc.getHostAddress() : "")
                                + ". Busca " + nombreDispositivo()
                                + " en Ver equipos. Para conversar elige Usar IA.";
                        }
                    }
                } catch (Exception e) {
                    result = "No se pudo anunciar. Revisa la IP y el Wi-Fi.";
                }
                final String message = result;
                runOnUiThread(() -> {
                    if (sender == current && discovery != null) discovery.setText(message);
                });
                try {
                    Thread.sleep(2000);
                } catch (InterruptedException e) {
                    return;
                }
            }
        });
        sender.start();
    }

    Actualizador actualizador;

    @Override protected void onStart() {
        super.onStart();
        actualizador.inicio();
        iniciarReceptorLan();
    }

    @Override protected void onResume() {
        super.onResume();
        if (anfitrion != null) anfitrion.mostrarSolicitudPendiente();
    }

    @Override protected void onStop() {
        actualizador.visible = false;
        intento++;
        vinculando = false;
        if (nodoRed != null) detenerNodoRed();
        boolean aloja = (anfitrion != null && anfitrion.isActive()) || hostBusy;
        if (aloja) {
            // La IA sigue disponible con la pantalla apagada; HostService muestra un aviso fijo.
            if (visible != null && visible.isChecked()) announce(true);
        } else {
            detenerReceptorLan();
            if (visible != null) visible.setChecked(false);
            announce(false);
        }
        super.onStop();
    }

    @Override protected void onDestroy() {
        stopService(new Intent(this, HostService.class));
        detenerReceptorLan();
        if (sender != null) sender.interrupt();
        if (nodoRed != null) { nodoRed.detener(); nodoRed = null; }
        if (anfitrion != null) anfitrion.stop();
        super.onDestroy();
    }
}
