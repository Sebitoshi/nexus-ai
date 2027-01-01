using System;
using System.Diagnostics;
using System.IO;
using System.IO.Compression;
using System.Reflection;
using System.Windows.Forms;

static class Instalar {
    const int Version = VERSION_NEXUS;
    static string baseDir = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "NexusMobilePC");
    static string carpeta = Path.Combine(baseDir, Version.ToString());

    static void Acceso(string nombre, string argumento) {
        dynamic shell = Activator.CreateInstance(Type.GetTypeFromProgID("WScript.Shell"));
        dynamic link = shell.CreateShortcut(Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.Programs), nombre + ".lnk"));
        link.TargetPath = Path.Combine(carpeta, "Inicio.exe");
        link.WorkingDirectory = carpeta;
        link.IconLocation = Path.Combine(carpeta, argumento == "editor" ? "nexus-editor.exe" : "nexus-ai.exe");
        link.Arguments = argumento;
        link.Save();
    }

    [STAThread]
    static int Main(string[] args) {
        try {
#if INICIO
            var dir = AppDomain.CurrentDomain.BaseDirectory;
            bool editor = args.Length > 0 && args[0] == "editor";
            Process.Start(new ProcessStartInfo(Path.Combine(dir, editor ? "nexus-editor.exe" : "nexus-ai.exe")) { WorkingDirectory = dir });
            if (File.Exists(Path.Combine(baseDir,"automatico"))) {
                Process.Start(new ProcessStartInfo(Path.Combine(dir,"nexus-runtime","node.exe"),"actualizar.cjs " + Version) {
                    WorkingDirectory = dir, UseShellExecute = false, CreateNoWindow = true
                });
            }
#else
            bool prueba = args.Length == 1 && args[0] == "--probar";
            bool auto = args.Length == 1 && args[0] == "--actualizar";
            if (prueba) {
                baseDir = Path.Combine(Path.GetTempPath(), "nexus-" + Guid.NewGuid());
                carpeta = Path.Combine(baseDir, Version.ToString());
            }
            Directory.CreateDirectory(baseDir);
            var marcador = Path.Combine(baseDir,"version");
            if (File.Exists(marcador) && Int32.Parse(File.ReadAllText(marcador)) > Version)
                throw new Exception("Ya tienes una versión más reciente.");
            if (!prueba && !auto && MessageBox.Show("¿Instalar NEXUS AI y su editor para este usuario en " + carpeta + "?","NEXUS AI",MessageBoxButtons.OKCancel) != DialogResult.OK) return 1;
            if (!Directory.Exists(carpeta)) {
                string tmp = Path.Combine(baseDir,Guid.NewGuid().ToString());
                Directory.CreateDirectory(tmp);
                using (var stream = Assembly.GetExecutingAssembly().GetManifestResourceStream("payload"))
                using (var zip = new ZipArchive(stream, ZipArchiveMode.Read)) zip.ExtractToDirectory(tmp);
                foreach (string archivo in new[]{"nexus-ai.exe","nexus-editor.exe","nexus-runtime/node.exe","nexus-runtime/llama-server.exe","Inicio.exe","actualizar.cjs"})
                    if (!File.Exists(Path.Combine(tmp,archivo))) throw new Exception("Paquete incompleto.");
                Directory.Move(tmp,carpeta);
            }
            if (prueba) { Directory.Delete(baseDir,true); return 0; }
            Acceso("NEXUS AI","app");
            Acceso("NEXUS Editor","editor");
            File.WriteAllText(marcador,Version.ToString());
            if (!auto) {
                string opcion = Path.Combine(baseDir,"automatico");
                if (MessageBox.Show("¿Buscar e instalar versiones firmadas, incluidas betas, al abrir NEXUS desde Inicio? Requiere consultar GitHub. Se aplican en el siguiente inicio.","Actualizaciones",MessageBoxButtons.YesNo) == DialogResult.Yes)
                    File.WriteAllText(opcion,"si");
                else if (File.Exists(opcion)) File.Delete(opcion);
                MessageBox.Show("Listo. Abre NEXUS AI o NEXUS Editor desde Inicio.");
            }
#endif
            return 0;
        } catch (Exception e) {
            if (args.Length == 0) MessageBox.Show(e.Message,"NEXUS AI");
            return 2;
        }
    }
}
