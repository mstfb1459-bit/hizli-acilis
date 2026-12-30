; Hızlı Açılış kurulum programı: ISCC /DKaynak=<release klasörü> kurulum.iss
#define Ad "Hızlı Açılış"
#define Kimlik "C14C0405-C89B-594A-88D4-87BE33664F5A"
#define Exe "HizliAcilis.exe"
#ifndef Kaynak
  #define Kaynak SourcePath + "..\target\release"
#endif
#define Surum GetStringFileInfo(Kaynak + "\" + Exe, "ProductVersion")
#define Site "https://github.com/mstfb1459-bit/hizli-acilis"
#ifndef Cikti
  #define Cikti SourcePath + "..\indir"
#endif
#define CiktiAdi "HizliAcilis-Setup"
#define Simge SourcePath + "logo.ico"
#define Resim SourcePath + "logo.png"
#define YanResim SourcePath + "yan.png"
#define Kilit "Local\Corseus.HizliAcilis"
#define Veri "{localappdata}\Corseus\HizliAcilis"

#include "sablon.iss"

[Files]
Source: "{#Kaynak}\{#Exe}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
