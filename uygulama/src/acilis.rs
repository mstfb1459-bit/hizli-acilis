//! Windows açılınca başlayan programlar: bulma, ölçme, açma ve kapatma.
//! Kapatma, Görev Yöneticisi'nin kullandığı işaretle yapılır; hiçbir kayıt silinmez.

use corseus_ortak::{dil::iki, kayit::*, surec, win::genis};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::Mutex,
};
use windows_sys::Win32::{
    Foundation::{CloseHandle, GetLastError, FILETIME},
    System::{SystemInformation::GetSystemTimeAsFileTime, Threading::*},
    UI::Shell::*,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Yer {
    KulRun,
    MakRun,
    MakRun32,
    KulKlasor,
    MakKlasor,
    Magaza,
}
use Yer::*;
const YERLER: [Yer; 6] = [KulRun, MakRun, MakRun32, KulKlasor, MakKlasor, Magaza];

impl Yer {
    /// Bütün kullanıcıları etkiler; değiştirmek yönetici izni ister.
    pub fn herkes(self) -> bool {
        matches!(self, MakRun | MakRun32 | MakKlasor)
    }
    fn kok(self) -> (HKEY, String) {
        match (std::env::var_os("HIZLIACILIS_DENEME").is_some(), self.herkes()) {
            (true, h) => (HKEY_CURRENT_USER, format!("Software\\CorseusDeneme\\HizliAcilis\\{}\\", if h { "Mak" } else { "Kul" })),
            (_, true) => (HKEY_LOCAL_MACHINE, String::new()),
            _ => (HKEY_CURRENT_USER, String::new()),
        }
    }
    fn liste(self) -> Option<&'static str> {
        match self {
            KulRun | MakRun => Some("Software\\Microsoft\\Windows\\CurrentVersion\\Run"),
            MakRun32 => Some("Software\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\Run"),
            _ => None,
        }
    }
    fn izin(self) -> &'static str {
        match self {
            KulRun | MakRun => "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run",
            MakRun32 => "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run32",
            _ => "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\StartupFolder",
        }
    }
    fn klasor(self) -> Option<PathBuf> {
        let (deg, alt) = match self {
            KulKlasor => ("APPDATA", "kul"),
            MakKlasor => ("ProgramData", "mak"),
            _ => return None,
        };
        if let Some(d) = std::env::var_os("HIZLIACILIS_DENEME") {
            return Some(PathBuf::from(d).join(alt));
        }
        Some(PathBuf::from(std::env::var_os(deg)?).join("Microsoft\\Windows\\Start Menu\\Programs\\Startup"))
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Girdi {
    pub yer: Yer,
    /// Kayıttaki adı; değiştirirken bu kullanılır.
    pub ad: String,
    pub goster: String,
    pub firma: Option<String>,
    pub exe: Option<PathBuf>,
    /// Simgesi alınacak dosya.
    pub simge: Option<PathBuf>,
    pub acik: bool,
    /// Kurumun ya da Windows'un kilitlediği girdi.
    pub kilitli: bool,
    pub kayip: bool,
    pub bellek: u64,
    pub islemci: f64,
    pub calisiyor: bool,
}
impl Girdi {
    pub fn kimlik(&self) -> String {
        format!("{:?}|{}", self.yer, self.ad)
    }
}

const MAGAZA: &str = "Software\\Classes\\Local Settings\\Software\\Microsoft\\Windows\\CurrentVersion\\AppModel\\SystemAppData";
const PAKET: &str = "Software\\Classes\\Local Settings\\Software\\Microsoft\\Windows\\CurrentVersion\\AppModel\\Repository\\Packages";

/// Programın kendi klasörü: yardımcı süreçleri de onunla birlikte ölçülür.
fn grup(exe: &Path) -> (Option<PathBuf>, bool) {
    let y = exe.to_string_lossy().to_lowercase();
    let win = std::env::var("SystemRoot").unwrap_or_default().to_lowercase();
    if y.starts_with(&win) {
        // Başkalarına aracı olan Windows dosyaları kendi başına ölçülemez.
        let araci = ["rundll32.exe", "cmd.exe", "explorer.exe", "wscript.exe", "cscript.exe", "regsvr32.exe", "powershell.exe", "mshta.exe"];
        return (None, !araci.iter().any(|a| y.ends_with(a)));
    }
    let Some(k) = exe.parent() else { return (None, true) };
    let ozel = ["ProgramFiles", "ProgramFiles(x86)", "USERPROFILE", "LOCALAPPDATA", "APPDATA", "ProgramData", "TEMP"].iter().filter_map(std::env::var_os).any(|d| Path::new(&d) == k);
    let genel = k.file_name().is_none_or(|a| matches!(a.to_string_lossy().to_lowercase().as_str(), "downloads" | "desktop" | "documents" | "temp" | "programs"));
    if ozel || genel {
        (None, true)
    } else {
        (Some(k.into()), true)
    }
}

fn kunye(exe: &Path) -> (Option<String>, Option<String>) {
    static ONCEKI: Mutex<Option<HashMap<PathBuf, (Option<String>, Option<String>)>>> = Mutex::new(None);
    let mut o = ONCEKI.lock().unwrap();
    o.get_or_insert_default().entry(exe.into()).or_insert_with(|| surec::kunye(exe)).clone()
}

/// Yolun yazdığı ad: "Discord.exe" → "Discord".
fn govde(p: &Path) -> String {
    p.file_stem().unwrap_or_default().to_string_lossy().to_string()
}

pub fn oku() -> Vec<Girdi> {
    let surecler: Vec<(surec::Surec, String)> = surec::hepsi().into_iter().map(|s| { let y = s.yol.to_string_lossy().to_lowercase(); (s, y) }).collect();
    let olc = |g: &mut Girdi, kok: Option<PathBuf>, tam: Option<&Path>| {
        let kok = kok.map(|k| format!("{}\\", k.to_string_lossy().to_lowercase().trim_end_matches('\\')));
        let tam = tam.map(|t| t.to_string_lossy().to_lowercase());
        for (s, y) in &surecler {
            if !y.is_empty() && (tam.as_ref() == Some(y) || kok.as_ref().is_some_and(|k| y.starts_with(k) && !y.contains("\\steamapps\\"))) {
                g.bellek += s.bellek;
                g.islemci += s.islemci;
                g.calisiyor = true;
            }
        }
    };
    let mut l: Vec<Girdi> = vec![];
    for yer in YERLER {
        let (hk, on) = yer.kok();
        let mut ham: Vec<(String, Option<PathBuf>, Option<PathBuf>, String)> = vec![];
        if let Some(a) = yer.liste() {
            for (ad, tur, v) in degerler(hk, &format!("{on}{a}")) {
                if ad.is_empty() || !(tur == REG_SZ || tur == REG_EXPAND_SZ) {
                    continue;
                }
                let k = yaziya(&v);
                let e = surec::komuttan(&k);
                ham.push((ad, e.clone(), e, k));
            }
        } else if let Some(k) = yer.klasor() {
            for d in std::fs::read_dir(k).into_iter().flatten().flatten() {
                let ad = d.file_name().to_string_lossy().to_string();
                if ad.eq_ignore_ascii_case("desktop.ini") || !d.path().is_file() {
                    continue;
                }
                let kisa = ad.to_lowercase().ends_with(".lnk");
                let e = if kisa { surec::kisayol(&d.path()) } else { Some(d.path()) };
                ham.push((ad, e, Some(d.path()), String::new()));
            }
        }
        for (ad, exe, simge, komut) in ham {
            let (tanim, firma) = exe.as_deref().map(kunye).unwrap_or_default();
            // Aracı program (Update.exe) kendi adını değil, başlattığını gösterir.
            let baslat = komut.split_once("--processStart").and_then(|b| b.1.trim_matches([' ', '=', '"']).split(['"', ' ']).next().map(|s| govde(Path::new(s)))).filter(|b| !b.is_empty());
            let kisa_ad = if yer.klasor().is_some() { govde(Path::new(&ad)) } else { ad.clone() };
            let araci = exe.as_deref().is_some_and(|e| !grup(e).1);
            let goster = baslat.or(tanim.filter(|t| !araci && t.chars().count() <= 40 && !t.to_lowercase().ends_with(".exe") && !t.eq_ignore_ascii_case("update") && !t.eq_ignore_ascii_case("electron"))).unwrap_or(kisa_ad);
            let mut g = Girdi {
                acik: ham_acik(ham_izin(yer, &ad)),
                kilitli: false,
                kayip: exe.as_deref().is_some_and(|e| e.is_absolute() && !e.exists()),
                yer,
                ad,
                goster,
                firma,
                simge,
                exe,
                bellek: 0,
                islemci: 0.0,
                calisiyor: false,
            };
            if let Some(e) = g.exe.clone() {
                let (k, kendi) = grup(&e);
                olc(&mut g, k, kendi.then_some(e.as_path()));
            }
            l.push(g);
        }
    }
    // Mağaza uygulamaları
    let (hk, on) = Magaza.kok();
    let paketler = altlar(hk, &format!("{on}{PAKET}"));
    for p in altlar(hk, &format!("{on}{MAGAZA}")) {
        for t in altlar(hk, &format!("{on}{MAGAZA}\\{p}")) {
            let Some(d) = sayi(hk, &format!("{on}{MAGAZA}\\{p}\\{t}"), "State") else { continue };
            // Hiç açılmamış ve kullanıcının dokunmadığı görevler listeyi doldurmasın.
            if d == 0 && sayi(hk, &format!("{on}{MAGAZA}\\{p}\\{t}"), "UserEnabledStartupOnce").unwrap_or(0) == 0 {
                continue;
            }
            let Some((ad, ozet)) = p.rsplit_once('_') else { continue };
            let Some(tam) = paketler.iter().find(|x| x.starts_with(&format!("{ad}_")) && x.ends_with(&format!("_{ozet}"))) else { continue };
            let y = format!("{on}{PAKET}\\{tam}");
            let goster = metin(hk, &y, "DisplayName").and_then(|m| magaza_adi(&m)).unwrap_or_else(|| ad.rsplit('.').next().unwrap_or(ad).to_string());
            let kok = metin(hk, &y, "PackageRootFolder").map(PathBuf::from);
            let mut g = Girdi { yer: Magaza, ad: format!("{p}\\{t}"), goster, firma: None, exe: None, simge: None, acik: d == 2 || d == 4, kilitli: d > 2, kayip: false, bellek: 0, islemci: 0.0, calisiyor: false };
            olc(&mut g, kok, None);
            l.push(g);
        }
    }
    l
}

fn magaza_adi(m: &str) -> Option<String> {
    if !m.starts_with('@') {
        return Some(m.into());
    }
    let mut b = [0u16; 256];
    let k = unsafe { SHLoadIndirectString(genis(m).as_ptr(), b.as_mut_ptr(), b.len() as u32, std::ptr::null()) };
    (k == 0).then(|| String::from_utf16_lossy(&b[..b.iter().position(|c| *c == 0).unwrap_or(0)])).filter(|a| !a.is_empty())
}

fn ham_izin(yer: Yer, ad: &str) -> Option<Vec<u8>> {
    let (hk, on) = yer.kok();
    ham(hk, &format!("{on}{}", yer.izin()), ad)
}
/// İşaret yoksa ya da ilk bayt çiftse açık.
fn ham_acik(v: Option<Vec<u8>>) -> bool {
    v.and_then(|v| v.first().copied()).is_none_or(|b| b & 1 == 0)
}

pub enum Olmadi {
    Izin,
    Baska(u32),
}

/// Şalteri çevirir. Yönetici izni gerekiyorsa `Izin` döner.
pub fn yaz_durum(yer: Yer, ad: &str, acik: bool) -> Result<(), Olmadi> {
    let (hk, on) = yer.kok();
    let hata = |k| if k == 5 { Olmadi::Izin } else { Olmadi::Baska(k) };
    if yer == Magaza {
        let y = format!("{on}{MAGAZA}\\{ad}");
        match sayi(hk, &y, "State") {
            Some(0..=2) => {}
            _ => return Err(Olmadi::Baska(2)),
        }
        if acik {
            yaz(hk, &y, "UserEnabledStartupOnce", REG_DWORD, &1u32.to_le_bytes()).map_err(hata)?;
        }
        return yaz(hk, &y, "State", REG_DWORD, &(if acik { 2u32 } else { 1 }).to_le_bytes()).map_err(hata);
    }
    // Yalnız gerçekten var olan bir girdinin işareti değişir.
    let var = match (yer.liste(), yer.klasor()) {
        (Some(a), _) => ham(hk, &format!("{on}{a}"), ad).is_some(),
        (_, Some(k)) => !ad.contains(['\\', '/', ':']) && k.join(ad).is_file(),
        _ => false,
    };
    if !var {
        return Err(Olmadi::Baska(2));
    }
    let mut v = [0u8; 12];
    v[0] = if acik { 2 } else { 3 };
    if !acik {
        let mut z = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
        unsafe { GetSystemTimeAsFileTime(&mut z) };
        v[4..8].copy_from_slice(&z.dwLowDateTime.to_le_bytes());
        v[8..].copy_from_slice(&z.dwHighDateTime.to_le_bytes());
    }
    yaz(hk, &format!("{on}{}", yer.izin()), ad, REG_BINARY, &v).map_err(hata)
}

/// Şalteri çevirir; gerekirse Windows'un izin sorusunu açar. `Ok(false)`: kullanıcı izin vermedi.
pub fn degistir(yer: Yer, ad: &str, acik: bool) -> Result<bool, String> {
    let genel = |k: u32| corseus_ortak::ikif!("Windows bu ayarı değiştirmedi (kod {k}).", "Windows did not change this setting (code {k}).");
    match yaz_durum(yer, ad, acik) {
        Ok(()) => return Ok(true),
        Err(Olmadi::Baska(2)) => return Err(iki("Bu girdi artık yok.", "This entry no longer exists.").into()),
        Err(Olmadi::Baska(k)) => return Err(genel(k)),
        Err(Olmadi::Izin) => {}
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let no = YERLER.iter().position(|y| *y == yer).unwrap();
    let onalti: String = ad.bytes().map(|b| format!("{b:02x}")).collect();
    let (fiil, dosya, arg) = (genis("runas"), genis(&exe.to_string_lossy()), genis(&format!("--salter {no} {} {onalti}", acik as u8)));
    unsafe {
        let mut b: SHELLEXECUTEINFOW = std::mem::zeroed();
        b.cbSize = std::mem::size_of::<SHELLEXECUTEINFOW>() as u32;
        b.fMask = SEE_MASK_NOCLOSEPROCESS;
        (b.lpVerb, b.lpFile, b.lpParameters) = (fiil.as_ptr(), dosya.as_ptr(), arg.as_ptr());
        if ShellExecuteExW(&mut b) == 0 {
            return match GetLastError() {
                1223 => Ok(false),
                k => Err(genel(k)),
            };
        }
        let mut kod = 1;
        WaitForSingleObject(b.hProcess, 60_000);
        GetExitCodeProcess(b.hProcess, &mut kod);
        CloseHandle(b.hProcess);
        if kod == 0 { Ok(true) } else { Err(genel(kod)) }
    }
}

/// Yönetici izniyle açılan yardımcı kopya: tek şalteri çevirir ve kapanır.
pub fn yardimci() -> Option<i32> {
    let a: Vec<String> = std::env::args().skip(1).collect();
    if a.first().map(String::as_str) != Some("--salter") {
        return None;
    }
    let is = || -> Option<Result<(), Olmadi>> {
        let yer = *YERLER.get(a.get(1)?.parse::<usize>().ok()?)?;
        let h = a.get(3)?;
        let b: Option<Vec<u8>> = (0..h.len() / 2).map(|i| u8::from_str_radix(h.get(i * 2..i * 2 + 2)?, 16).ok()).collect();
        Some(yaz_durum(yer, &String::from_utf8(b?).ok()?, a.get(2)? == "1"))
    };
    Some(match is() {
        Some(Ok(())) => 0,
        Some(Err(Olmadi::Izin)) => 5,
        Some(Err(Olmadi::Baska(k))) => k as i32,
        None => 87,
    })
}

#[derive(Clone, Copy, PartialEq)]
pub enum Tavsiye {
    Kalsin,
    Olur,
    Bilinmez,
}
/// Bilinen programlar: ne işe yarar, kapatınca ne olur.
pub fn bilgi(g: &Girdi) -> (String, Tavsiye) {
    use Tavsiye::*;
    let a = format!("{} {} {}", g.ad, g.goster, g.exe.as_deref().map(|e| e.to_string_lossy().to_string()).unwrap_or_default()).to_lowercase();
    const L: &[(&[&str], Tavsiye, &str, &str)] = &[
        (&["securityhealth"], Kalsin, "Windows Güvenliği'nin saatin yanındaki simgesi. Uyarıları görmek için açık kalsın.", "The Windows Security icon next to the clock. Keep it on to see its warnings."),
        (&["avast", "avg", "kaspersky", "bitdefender", "eset", "egui.exe", "mcafee", "norton", "malwarebytes", "mbam", "avira"], Kalsin, "Virüs koruma programı. Açık kalsın.", "Antivirus software. Keep it on."),
        (&["synt", "etdctrl", "elan", "apoint", "touchpad"], Kalsin, "Dokunmatik yüzeyin ayarları. Kapatırsan kaydırma hareketleri çalışmayabilir.", "Touchpad settings. Scrolling gestures may stop working if you turn it off."),
        (&["ctfmon"], Kalsin, "Klavye dili ve yazma yardımı. Açık kalsın.", "Keyboard language and typing help. Keep it on."),
        (&["rtkaud", "rthdv", "ravcpl", "realtek", "waves"], Bilinmez, "Ses kartının ayar programı. Kapatırsan ses yine çalışır, kulaklık takınca açılan pencere gelmeyebilir.", "Sound card settings. Sound keeps working without it, but the headphone pop-up may not appear."),
        (&["nvbackend", "nvidia", "nvtray", "radeon", "amdnoise", "igfx", "igcc"], Bilinmez, "Ekran kartının yardımcı programı. Kapatınca görüntü etkilenmez.", "Graphics card helper. The display is not affected when it is off."),
        (&["onedrive"], Bilinmez, "OneDrive dosya eşitlemesi. Kapatırsan dosyaların sen açana kadar buluta gitmez.", "OneDrive file sync. If it is off, files are not synced until you open it."),
        (&["dropbox", "googledrive", "google drive", "drivefs", "icloud", "megasync", "yandexdisk"], Bilinmez, "Bulut eşitlemesi. Kapatırsan dosyaların sen açana kadar eşitlenmez.", "Cloud sync. If it is off, files are not synced until you open it."),
        (&["steam", "epicgames", "ubisoft", "upc.exe", "eadesktop", "origin", "battle.net", "galaxyclient", "riotclient", "playnite"], Olur, "Oyun mağazası. Oyun oynarken elle açman yeter.", "Game launcher. Opening it when you play is enough."),
        (&["discord", "teams", "zoom", "skype", "slack", "whatsapp", "telegram", "viber"], Olur, "Mesajlaşma. Kapatırsan mesajlar programı açana kadar gelmez.", "Messaging. If it is off, messages wait until you open the app."),
        (&["spotify", "itunes", "applemusic"], Olur, "Müzik programı. Dinlemek isteyince açman yeter.", "Music app. Open it when you want to listen."),
        (&["autolaunch", "chrome", "msedge", "opera", "brave", "firefox", "vivaldi", "yandex"], Olur, "Tarayıcı önceden yükleniyor. Kapatırsan yalnız ilk açılışı biraz uzar.", "The browser preloads itself. If it is off, only its first start takes a little longer."),
        (&["adobe", "acrotray", "ccxprocess", "creative cloud"], Olur, "Adobe'nin yardımcı programı. Adobe programları onsuz da açılır.", "Adobe helper. Adobe apps open without it too."),
        (&["jusched", "update", "updater"], Olur, "Güncelleme denetleyicisi. Kapatırsan yenilikleri program açılınca denetler.", "Update checker. If it is off, updates are checked when you open the app."),
        (&["logi", "lghub", "razer", "icue", "corsair", "steelseries", "armoury"], Bilinmez, "Fare, klavye ya da kulaklık ayarları. Kapatırsan özel tuşların ve ışıkların çalışmayabilir.", "Mouse, keyboard or headset settings. Custom keys and lights may stop working without it."),
        (&["torrent"], Olur, "İndirme programı. Kapatırsan indirmeler sen açana kadar bekler.", "Download app. Downloads wait until you open it."),
        (&["ccleaner"], Olur, "Temizlik programı. Gerekince elle açman yeter.", "Cleaning tool. Open it when you need it."),
        (&["docker", "vmware", "virtualbox"], Olur, "Yazılımcı aracı. Kullanacağın zaman açman yeter.", "Developer tool. Open it when you need it."),
    ];
    match L.iter().find(|(k, ..)| k.iter().any(|k| a.contains(k))) {
        Some((_, t, tr, en)) => (iki(tr, en).to_string(), *t),
        None => (iki("Kapatırsan yalnız kendiliğinden başlamaz; elle yine açabilirsin.", "If you turn it off, it just won't start by itself. You can still open it.").into(), Bilinmez),
    }
}

#[cfg(test)]
mod sinama {
    use super::*;

    #[test]
    fn isaret() {
        assert!(ham_acik(None) && ham_acik(Some(vec![2, 0])) && ham_acik(Some(vec![6])) && !ham_acik(Some(vec![3, 0])) && !ham_acik(Some(vec![7])));
    }
    #[test]
    fn komut() {
        std::env::set_var("DENEME_YER", "C:\\Windows");
        let k = |m: &str| surec::komuttan(m).map(|p| p.to_string_lossy().to_lowercase());
        assert_eq!(k("\"C:\\Bir Yer\\a.exe\" --x").as_deref(), Some("c:\\bir yer\\a.exe"));
        assert_eq!(k("%DENEME_YER%\\explorer.exe /x").as_deref(), Some("c:\\windows\\explorer.exe"));
        assert_eq!(k("notepad.exe dosya").as_deref(), Some("c:\\windows\\system32\\notepad.exe"));
        assert_eq!(k("C:\\Yok Olan\\b.exe -a").as_deref(), Some("c:\\yok olan\\b.exe"));
        assert_eq!(k(""), None);
    }
    /// Yalnız kendi deneme anahtarında; gerçek açılış ayarlarına dokunmaz.
    #[test]
    fn cevir() {
        std::env::set_var("HIZLIACILIS_DENEME", std::env::temp_dir().join("hizli-acilis-sinama"));
        let (hk, on) = KulRun.kok();
        assert!(on.contains("CorseusDeneme"));
        yaz_metin(hk, &format!("{on}{}", KulRun.liste().unwrap()), "Sınama", "C:\\Windows\\notepad.exe").unwrap();
        let bak = || oku().into_iter().find(|g| g.ad == "Sınama" && g.yer == KulRun).unwrap();
        assert!(yaz_durum(KulRun, "Sınama", true).is_ok() && bak().acik);
        assert!(yaz_durum(KulRun, "Sınama", false).is_ok() && !bak().acik);
        assert!(matches!(yaz_durum(KulRun, "Olmayan", false), Err(Olmadi::Baska(2))));
        assert!(matches!(yaz_durum(KulKlasor, "..\\x", false), Err(Olmadi::Baska(2))));
    }
}
