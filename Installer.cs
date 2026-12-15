using System;
using System.IO;
using System.IO.Compression;
using System.Reflection;
using System.Security.Cryptography;
using System.Text;
using System.Windows.Forms;
[assembly:AssemblyTitle("GTA VI 香港繁中 Beta 1")]
[assembly:AssemblyCompany("柔軟的蝦")]
[assembly:AssemblyVersion("0.1.0.0")]
static class Installer {
 const string Digest="dda6cb33172cfc0fd2060e7f00914cdc6e8290517e2394c818761bf4fd11230c";
 const string Title="GTA VI  香港繁中  |  Beta 1";
 const string Cfg="enabled=true\r\ntarget_language=zh-TW\r\nsubtitles_only=false\r\npack_path=zh-Hant-HK.lar1.bin\r\nfont_path=HK-native-font-no-override.disabled\r\n";
 static string Hash(Stream s){using(var h=SHA256.Create())return BitConverter.ToString(h.ComputeHash(s)).Replace("-","").ToLowerInvariant();}
 static string HashFile(string f){using(var fs=File.OpenRead(f))return Hash(fs);}
 static Stream Data(){return new GZipStream(Assembly.GetExecutingAssembly().GetManifestResourceStream("HK.gz"),CompressionMode.Decompress);}
 static void Require(bool ok,string msg){if(!ok)throw new IOException(msg);}
 static void Real(string p){Require((File.GetAttributes(p)&FileAttributes.ReparsePoint)==0,"不支援連結或接合點。");}
 static void Apply(string dir,string mode){
  var folder=new DirectoryInfo(dir);
  Require(folder.Exists && folder.Parent!=null && !folder.FullName.StartsWith(@"\\"),"請選擇本機現有的 mods 資料夾。");
  for(var d=folder;d!=null;d=d.Parent)Real(d.FullName);
  string bin=Path.Combine(folder.FullName,"zh-Hant-HK.lar1.bin"), ini=Path.Combine(folder.FullName,"gta6_arabic_fr.ini");
  if(mode=="--uninstall" || mode=="--verify"){
   Real(bin);Real(ini);
   Require(HashFile(bin)==Digest && Convert.ToBase64String(File.ReadAllBytes(ini))==Convert.ToBase64String(Encoding.ASCII.GetBytes(Cfg)),"檔案已變更，保留原檔。");
   if(mode=="--uninstall"){File.Delete(ini);File.Delete(bin);}
   return;
  }
  if(mode=="--install"){
   string dll=Path.Combine(folder.FullName,"gta6_arabic_fr.dll");
   Require(File.Exists(dll),"找不到 gta6_arabic_fr.dll。請先確認已安裝可信且相容的文字載入器。");
   Real(dll);
  }
  foreach(string f in new[]{bin,ini,Path.Combine(folder.FullName,"HK-native-font-no-override.disabled")})
   Require(!File.Exists(f)&&!Directory.Exists(f),"發現同名檔案，已停止安裝。請先備份並處理衝突。");
  using(var data=Data())Require(Hash(data)==Digest,"內置語言包校驗失敗。");
  bool madeBin=false,madeIni=false;
  try{
   using(var dest=File.Open(bin,FileMode.CreateNew,FileAccess.Write,FileShare.None)){
    madeBin=true;using(var data=Data())data.CopyTo(dest);
   }
   Require(HashFile(bin)==Digest,"語言檔回讀失敗。");
   using(var dest=File.Open(ini,FileMode.CreateNew,FileAccess.Write,FileShare.None)){
    madeIni=true;byte[] bytes=Encoding.ASCII.GetBytes(Cfg);dest.Write(bytes,0,bytes.Length);
   }
   Require(File.ReadAllText(ini)==Cfg,"設定檔回讀失敗。");
  }catch{
   try{if(madeIni)File.Delete(ini);}finally{if(madeBin)File.Delete(bin);}
   throw;
  }
 }
 [STAThread] static int Main(string[] args){
  bool gui=args.Length==0;
  try{
   string mode,dir;
   if(gui){
    Application.EnableVisualStyles();
    var op=MessageBox.Show("Xbox Series 1.0.2.1 移植版 · Vodka 測試用\n尚未通過實機驗收。請先關閉遊戲，使用獨立測試副本，並確認已安裝可信的相容載入器。\n\n「是」安裝香港繁中\n「否」移除本版\n「取消」離開",Title,MessageBoxButtons.YesNoCancel,MessageBoxIcon.Information,MessageBoxDefaultButton.Button3);
    if(op==DialogResult.Cancel)return 0;
    mode=op==DialogResult.Yes?"--install":"--uninstall";
    using(var pick=new FolderBrowserDialog()){
     pick.Description="請選擇 Vodka 的 mods 資料夾";pick.ShowNewFolderButton=false;
     if(pick.ShowDialog()!=DialogResult.OK)return 0;dir=pick.SelectedPath;
    }
    if(MessageBox.Show((mode=="--install"?"安裝到":"從以下位置移除本版")+"\n"+dir,Title,MessageBoxButtons.OKCancel,MessageBoxIcon.Question,MessageBoxDefaultButton.Button2)!=DialogResult.OK)return 0;
   }else{
    if(args.Length!=2 || Array.IndexOf(new[]{"--install","--uninstall","--verify","--stage"},args[0])<0)return 2;
    mode=args[0];dir=args[1];
   }
   Apply(dir,mode);
   if(gui)MessageBox.Show(mode=="--install"?"檔案已寫入及核對。請在遊戲選擇繁體中文，確認能否載入。":"已移除本版語言檔及設定。",Title);
   return 0;
  }catch(Exception e){if(gui)MessageBox.Show(e.Message,Title,MessageBoxButtons.OK,MessageBoxIcon.Error);else Console.Error.WriteLine("GTA VI HK: "+modeError(args));return 1;}
 }
 static string modeError(string[] a){
  if(a.Length==2 && a[0]=="--install" && !File.Exists(Path.Combine(a[1],"gta6_arabic_fr.dll")))return "Compatible gta6_arabic_fr.dll required.";
  return "Check folder permissions, conflicts and file integrity.";
 }
}
