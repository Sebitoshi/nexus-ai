package ai.nexus;

import android.app.*;
import android.os.*;
import android.view.*;
import android.widget.*;
import android.content.*;
import java.util.*;
import java.io.*;
import java.net.*;
import java.security.*;
import java.security.cert.*;
import javax.net.ssl.*;
import org.json.*;

public class Main extends Activity {
    static { System.loadLibrary("nexus"); }
    static native int hilos(boolean permiso,int cpu,int libre,int limite);
    LinearLayout panel;
    ScrollView scroll;
    EditText host,pin,key,q;
    TextView state,history;
    CheckBox web,allow;
    JSONArray turns=new JSONArray();
    String session="";
    int dp(int n){return (int)(n*getResources().getDisplayMetrics().density);}
    void layout(){
        scroll=new ScrollView(this);
        scroll.setBackgroundColor(0xff0b1220);
        panel=new LinearLayout(this);
        panel.setOrientation(LinearLayout.VERTICAL);
        panel.setPadding(dp(20),dp(40),dp(20),dp(42));
        scroll.addView(panel);
        setContentView(scroll);
    }
    <T extends TextView> T add(T v,String t){
        v.setText(t);v.setTextColor(0xffedf5ff);v.setTextSize(16);
        v.setPadding(dp(12),dp(12),dp(12),dp(12));
        v.setSaveEnabled(false);
        LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(-1,-2);lp.bottomMargin=dp(8);
        panel.addView(v,lp);return v;
    }
    TextView title(String s){TextView v=add(new TextView(this),s);v.setTextColor(0xff53dcfa);v.setTextSize(23);return v;}
    EditText field(String hint){EditText v=add(new EditText(this),"");v.setHint(hint);v.setHintTextColor(0xffa1b2ca);v.setSingleLine();v.setBackgroundColor(0xff17263b);return v;}
    Button button(String t,View.OnClickListener f){Button b=add(new Button(this),t);b.setAllCaps(false);b.setBackgroundColor(0xff075d79);b.setOnClickListener(f);return b;}
    @Override public void onCreate(Bundle b){
        super.onCreate(b);layout();title("NEXUS   /   IA local");
        add(new TextView(this),"Introduce los datos de Alojar modelo en el PC. El anfitrión procesa tus mensajes.");
        host=field("IP del PC · 192.168.1.10");
        visible=add(new CheckBox(this),"Mostrar mi celular en la red privada");
        discovery=add(new TextView(this),"Activa la visibilidad en la misma red del PC. Para enviar solo al PC, escribe antes su IP privada.");
        visible.setOnCheckedChangeListener((v,on)->announce(on));
        pin=field("Huella SHA-256 del PC");
        key=field("Clave de la sesión");key.setInputType(129);
        button("Conectar y ver modelo",v->request(false));
        state=add(new TextView(this),"Sin conexión");
        history=add(new TextView(this),"");history.setTextIsSelectable(true);
        q=field("Escribe una pregunta");
        web=add(new CheckBox(this),"Buscar esta pregunta en Bing");
        button("Enviar",v->request(true));
        button("Nuevo chat",v->{history.setText("");turns=new JSONArray();});
        title("Colaborar con el PC");
        add(new TextView(this),"Solo con un anfitrión de confianza. Recibirás capas del modelo por Wi-Fi. Mantén esta pantalla activa. Salir detiene el cálculo.");
        Spinner limits=new Spinner(this);
        limits.setAdapter(new ArrayAdapter<String>(this,android.R.layout.simple_spinner_dropdown_item,new String[]{"256 MiB","512 MiB","1024 MiB"}));
        panel.addView(limits);
        allow=add(new CheckBox(this),"Autorizo usar CPU y RAM durante esta sesión");
        button("Aportar recursos",v->{
            int ram=256<<limits.getSelectedItemPosition();
            ActivityManager.MemoryInfo info=new ActivityManager.MemoryInfo();
            getSystemService(ActivityManager.class).getMemoryInfo(info);
            int n=hilos(allow.isChecked(),Runtime.getRuntime().availableProcessors(),(int)(info.availMem>>20),ram);
            if(n==0){Toast.makeText(this,"Autoriza el uso y deja 512 MiB libres además del límite.",Toast.LENGTH_LONG).show();return;}
            allow.setChecked(false);
            startActivity(new Intent(this,Worker.class).putExtra("threads",n).putExtra("ram",ram).putExtra("allow",true));
        });
    }
    static String fingerprint(X509Certificate cert)throws GeneralSecurityException{
        StringBuilder s=new StringBuilder();
        for(byte b:MessageDigest.getInstance("SHA-256").digest(cert.getEncoded()))s.append(String.format(Locale.US,"%02X",b&255));
        return s.toString();
    }
    boolean busy;
    String value(EditText v){return v.getText().toString().trim();}
    // Anuncio v1 de nexus.proto. Solo ASCII corto y puerto UDP de presencia.
    static byte[] presence(String id,String label) throws IOException {
        ByteArrayOutputStream out=new ByteArrayOutputStream();
        out.write(8);out.write(1);
        out.write(18);out.write(id.length());out.write(id.getBytes("US-ASCII"));
        out.write(26);out.write(label.length());out.write(label.getBytes("US-ASCII"));
        out.write(32);out.write(0xbb);out.write(0xf5);out.write(2);
        return out.toByteArray();
    }
    final String device="android-"+UUID.randomUUID().toString();
    CheckBox visible;
    TextView discovery;
    volatile Thread sender;
    void announce(boolean enabled){
        Thread previous=sender;
        sender=null;
        if(previous!=null)previous.interrupt();
        discovery.setText("Visibilidad desactivada");
        if(!enabled)return;
        final String manual=value(host).replaceFirst("^https?://","").replaceFirst("/.*$","").replaceFirst(":.*$","");
        sender=new Thread(()->{
            Thread current=Thread.currentThread();
            while(sender==current){
                String result="Sin red privada. Revisa el Wi-Fi.";
                try(DatagramSocket socket=new DatagramSocket()){
                    socket.setBroadcast(true);
                    byte[] data=presence(device,"Android "+device.substring(8,12));
                    InetAddress pc=null;
                    if(manual.matches("[0-9]{1,3}([.][0-9]{1,3}){3}")){
                        InetAddress elegida=InetAddress.getByName(manual);
                        if(elegida.isSiteLocalAddress())pc=elegida;
                    }
                    for(NetworkInterface nic:Collections.list(NetworkInterface.getNetworkInterfaces())){
                        if(!nic.isUp()||nic.isLoopback())continue;
                        for(InterfaceAddress addr:nic.getInterfaceAddresses()){
                            InetAddress ip=addr.getAddress(),dest=addr.getBroadcast();
                            if(!(ip instanceof Inet4Address)||!ip.isSiteLocalAddress())continue;
                            if(pc!=null)dest=pc;
                            else if(dest==null)dest=InetAddress.getByName("255.255.255.255");
                            if(dest==null)continue;
                            if(sender!=current)return;
                            socket.send(new DatagramPacket(data,data.length,dest,47801));
                            result="Anuncio enviado desde "+ip.getHostAddress()+(pc!=null?" al PC "+pc.getHostAddress():"")+". Busca Android "+device.substring(8,12)+" en Ver equipos. Falta conectar el chat.";
                        }
                    }
                }catch(Exception e){result="No se pudo anunciar. Revisa la IP y el Wi-Fi.";}
                final String message=result;
                runOnUiThread(()->{if(sender==current)discovery.setText(message);});
                try{Thread.sleep(2000);}catch(InterruptedException e){return;}
            }
        });
        sender.start();
    }
    @Override protected void onStop(){
        visible.setChecked(false);
        announce(false);
        super.onStop();
    }
    void request(boolean send){
        if(busy)return;
        String ip=value(host).replaceFirst("^https://","").replaceFirst("(:47802)?/?$","");
        String hash=value(pin).replace(":","").replace(" ","").toUpperCase(Locale.US);
        String token=value(key),question=value(q);
        if(!ip.matches("(10\\.\\d{1,3}|192\\.168|172\\.(1[6-9]|2\\d|3[01]))\\.\\d{1,3}\\.\\d{1,3}")||!hash.matches("[A-F0-9]{64}")||!token.matches("[\\w-]{24}")){
            state.setText("Revisa la IP privada, huella de 64 caracteres y clave.");return;
        }
        if(send&&(question.isEmpty()||question.length()>2000)){state.setText("Escribe de 1 a 2000 caracteres.");return;}
        if(!session.equals(hash+token)){turns=new JSONArray();history.setText("");session=hash+token;}
        final JSONArray context=turns;
        final boolean online=web.isChecked();if(send)web.setChecked(false);
        busy=true;state.setText(send?"Generando…":"Conectando…");
        new Thread(()->{
            HttpsURLConnection conn=null;
            try{
                SSLContext tls=SSLContext.getInstance("TLS");
                tls.init(null,new TrustManager[]{new X509TrustManager(){
                    public X509Certificate[] getAcceptedIssuers(){return new X509Certificate[0];}
                    public void checkClientTrusted(X509Certificate[] c,String a)throws CertificateException{throw new CertificateException();}
                    public void checkServerTrusted(X509Certificate[] c,String a)throws CertificateException{
                        try{if(c.length==0||!fingerprint(c[0]).equals(hash))throw new CertificateException();c[0].checkValidity();}
                        catch(GeneralSecurityException ex){throw new CertificateException(ex);}
                    }
                }},null);
                conn=(HttpsURLConnection)new URL("https://"+ip+":47802/"+(send?"chat":"modelos")).openConnection();
                conn.setSSLSocketFactory(tls.getSocketFactory());conn.setInstanceFollowRedirects(false);
                conn.setConnectTimeout(8000);conn.setReadTimeout(180000);
                conn.setRequestProperty("Authorization","Bearer "+token);
                if(send){
                    conn.setDoOutput(true);conn.setRequestProperty("Content-Type","application/json");
                    JSONObject body=new JSONObject().put("q",question).put("history",context).put("web",online);
                    try(OutputStream out=conn.getOutputStream()){out.write(body.toString().getBytes("UTF-8"));}
                }
                int status=conn.getResponseCode();
                if(status!=200)throw new IOException("HTTP "+status);
                StringBuilder buf=new StringBuilder();
                try(BufferedReader in=new BufferedReader(new InputStreamReader(conn.getInputStream(),"UTF-8"))){
                    String line;while((line=in.readLine())!=null&&buf.length()<65536)buf.append(line);
                }
                JSONObject data=new JSONObject(buf.toString());
                String answer=data.getString(send?"text":"activo");
                StringBuilder refs=new StringBuilder();
                JSONArray src=data.optJSONArray("sources");
                if(src!=null)for(int i=0;i<src.length();i++)refs.append("\n").append(src.getJSONObject(i).getString("url"));
                runOnUiThread(()->{
                    busy=false;if(context!=turns)return;
                    if(!send){state.setText("Modelo · "+answer);return;}
                    context.put(new JSONArray().put(question).put(answer));if(context.length()>6)context.remove(0);
                    history.append("\nTú · "+question+"\n\nNEXUS · "+answer+refs+"\n");
                    state.setText("Tokens · "+data.optString("tokens","—")+(data.optBoolean("offline")?" · Sin web":""));
                    if(value(q).equals(question))q.setText("");
                });
            }catch(Exception ex){runOnUiThread(()->{busy=false;state.setText("Revisa el PC, la red, la huella y la clave. "+ex.getClass().getSimpleName());});}
            finally{if(conn!=null)conn.disconnect();}
        }).start();
    }
}
