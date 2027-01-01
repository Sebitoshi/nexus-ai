package ai.nexus;

import android.app.*;
import android.os.*;
import android.widget.*;
import android.view.*;
import android.security.keystore.*;
import java.io.*;
import java.net.*;
import java.util.*;
import java.security.*;
import java.security.cert.X509Certificate;
import javax.net.ssl.*;

public final class Worker extends Activity {
    static {System.loadLibrary("nexus");}
    static native void iniciar(boolean allowed,int threads,int port);
    TextView status;
    int threads,ram,port;
    volatile boolean started;
    final Handler handler=new Handler(Looper.getMainLooper());
    @Override public void onCreate(Bundle b){
        super.onCreate(b);
        threads=getIntent().getIntExtra("threads",0);ram=getIntent().getIntExtra("ram",0);
        if(!getIntent().getBooleanExtra("allow",false)||b!=null||threads<1||threads>2||ram<256||ram>1024){stopNow();return;}
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        LinearLayout box=new LinearLayout(this);box.setOrientation(LinearLayout.VERTICAL);
        box.setPadding(48,135,48,40);box.setBackgroundColor(0xff0b1220);setContentView(box);
        status=new TextView(this);status.setTextSize(17);status.setTextColor(0xff70dff6);status.setTextIsSelectable(true);
        status.setText("Preparando conexión privada…");box.addView(status);
        Button stop=new Button(this);stop.setText("Detener y retirar permiso");stop.setOnClickListener(v->stopNow());box.addView(stop);
        new Thread(this::serve).start();
        handler.postDelayed(new Runnable(){public void run(){
            if(Debug.getPss()>ram*1024){stopNow();return;}
            handler.postDelayed(this,1000);
        }},1000);
    }
    void stopNow(){finish();android.os.Process.killProcess(android.os.Process.myPid());}
    @Override protected void onStop(){super.onStop();stopNow();}
    @Override public void onTrimMemory(int level){super.onTrimMemory(level);if(level>=10)stopNow();}
    InetAddress address()throws Exception{
        for(NetworkInterface nic:Collections.list(NetworkInterface.getNetworkInterfaces()))
            if(nic.isUp()&&!nic.isLoopback()&&nic.getName().startsWith("wlan"))
                for(InetAddress addr:Collections.list(nic.getInetAddresses()))
                    if(addr instanceof Inet4Address&&addr.isSiteLocalAddress())return addr;
        throw new IOException("Conecta el teléfono a la Wi-Fi privada.");
    }
    void serve(){
        try{
            InetAddress ip=address();
            KeyStore store=KeyStore.getInstance("AndroidKeyStore");store.load(null);
            String alias="nexus-rpc";
            if(!store.containsAlias(alias)){
                KeyPairGenerator g=KeyPairGenerator.getInstance("EC","AndroidKeyStore");
                g.initialize(new KeyGenParameterSpec.Builder(alias,KeyProperties.PURPOSE_SIGN|KeyProperties.PURPOSE_VERIFY)
                    .setDigests(KeyProperties.DIGEST_SHA256,KeyProperties.DIGEST_SHA384,KeyProperties.DIGEST_SHA512).build());
                g.generateKeyPair();
            }
            SSLContext tls=Host.tlsServidor(store,alias);
            SSLServerSocket server=(SSLServerSocket)tls.getServerSocketFactory().createServerSocket(0,8,ip);
            byte[] bytes=new byte[18];new SecureRandom().nextBytes(bytes);
            String secret=Base64.getUrlEncoder().withoutPadding().encodeToString(bytes);
            String code=ip.getHostAddress()+":"+server.getLocalPort()+"/"+secret+"/"+Main.fingerprint((X509Certificate)store.getCertificate(alias));
            runOnUiThread(()->status.setText("NEXUS · "+threads+" hilo(s) · "+ram+" MiB\n\nEn el PC, pega este código en Compartir IA → Códigos de colaboradores antes de alojar el modelo. No cierres esta pantalla.\n\n"+code+"\n\n"));
            java.util.concurrent.Semaphore slots=new java.util.concurrent.Semaphore(12);
            while(true){
                SSLSocket client=(SSLSocket)server.accept();
                if(!slots.tryAcquire()){client.close();continue;}
                new Thread(()->{try{relay(client,secret);}catch(Exception ignored){}finally{slots.release();}}).start();
            }
        }catch(Exception e){runOnUiThread(()->status.setText("No se pudo iniciar. "+e.getMessage()));}
    }
    synchronized void launch()throws IOException{
        if(started)return;
        try(ServerSocket s=new ServerSocket(0,1,InetAddress.getByName("127.0.0.1"))){port=s.getLocalPort();}
        if(port<10000)throw new IOException();
        started=true;
        new Thread(()->{iniciar(true,threads,port);stopNow();}).start();
        runOnUiThread(()->status.append("PC autenticado. Iniciando motor.\n"));
    }
    void relay(SSLSocket client,String secret)throws Exception{
        try(SSLSocket s=client){
            s.setSoTimeout(6000);s.startHandshake();
            byte[] auth=new byte[24];InputStream in=s.getInputStream();
            for(int pos=0;pos<auth.length;){
                int n=in.read(auth,pos,auth.length-pos);
                if(n<0)return;
                pos+=n;
            }
            if(!MessageDigest.isEqual(auth,secret.getBytes("US-ASCII")))return;
            s.setTcpNoDelay(true);s.setSoTimeout(180000);launch();
            for(int i=0;i<50;i++){
                try(Socket local=new Socket("127.0.0.1",port)){
                    local.setTcpNoDelay(true);
                    new Thread(()->copy(local,s)).start();copy(s,local);return;
                }catch(ConnectException e){Thread.sleep(60);}
            }
        }
    }
    static void copy(Socket from,Socket to){
        try{
            byte[] b=new byte[65536];InputStream in=from.getInputStream();OutputStream out=to.getOutputStream();
            int n;while((n=in.read(b))!=-1)out.write(b,0,n);
        }catch(IOException ignored){}finally{try{from.close();to.close();}catch(IOException ignored){}}
    }
}
