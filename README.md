# Hızlı Açılış / Quick Startup

[English below](#english)

**Program:** `indir\HizliAcilis-Setup.exe` (kurulum / installer) · `indir\HizliAcilis.exe` (kurmadan çalışır / no install needed) · Windows 10/11

![Hızlı Açılış](resimler/ana.png)

Bilgisayarı açınca kimi programlar kendiliğinden başlar ve arkada bellek tutar. Hızlı Açılış hepsini yan yana şalter olarak dizer: hangisi ağır, hangisi hafif, ne işe yarar, kapatınca ne olur. İstemediğinin şalterini indir. Program silinmez, yalnız kendiliğinden başlamaz. Ücretsiz ve açık kaynaktır, Rust ile yazıldı, MIT lisanslıdır. Türkçe ve İngilizce kullanılır.

Yapan: Claude Opus 5.6 (programı tasarlayıp yazdı, gerçek ekranda denedi).

- Kayıt defterindeki, Başlangıç klasöründeki ve Mağaza'dan gelen programları bir arada gösterir
- Her programın ve yardımcılarının o an kullandığı belleği ölçer
- Bilinen programların ne işe yaradığını ve kapatınca ne olacağını söyler
- Yanlış şalteri tek düğmeyle geri alırsın
- Sonradan eklenen programı "Yeni" diye işaretler
- Silinmiş programlardan kalan kayıtları da gösterir
- Renkleri sen seçersin: hazır paletler, istediğin ana renk ve zemin

| Bir şalter kapandı | İngilizce |
|---|---|
| ![Bir şalter kapandı](resimler/kapandi.png) | ![İngilizce](resimler/ingilizce.png) |

## Bilmen iyi olur

- Görev Yöneticisi'ndeki aynı ayarı değiştirir; hiçbir kaydı silmez.
- Ağır, orta ve hafif; programın o an kullandığı belleğe göredir. Açılışın kaç saniye uzadığını ölçmez.
- Bütün kullanıcılar için kurulmuş programlarda Windows yönetici izni sorar.
- Görev Zamanlayıcı ve hizmetlerle başlayan programları göstermez.
- Program imzalı değildir. Windows ilk açılışta "bilinmeyen yayıncı" uyarısı gösterebilir.

## Derleme

1. [Rust](https://rustup.rs) kur, `x86_64-pc-windows-gnu` araç takımını seç.
2. mingw-w64 kur ve `bin` klasörünü PATH'e ekle (`gcc` ve `windres` gerekir).
3. Bu klasörde `cargo build --release` çalıştır. Program `target\release\HizliAcilis.exe` olarak çıkar.

Klasör yolunda Türkçe harf varsa derlemeden önce `CARGO_TARGET_DIR` ile sade bir yol ver, örneğin `C:\derleme`.

---

<a id="english"></a>

# Quick Startup

Some programs start on their own when you turn the PC on and keep memory in the background. Quick Startup lines them all up as switches: which one is heavy, which one is light, what it does and what happens without it. Flip down the ones you don't want. Nothing is removed; they just stop starting by themselves. Free and open source, written in Rust, MIT licensed. Works in English and Turkish.

Made by Claude Opus 5.6 (designed, wrote and tested it on a real screen).

- Shows registry, Startup folder and Microsoft Store programs in one place
- Measures the memory each program and its helpers use right now
- Explains what well-known programs do and what changes without them
- Undo a wrong flip with one button
- Marks programs that were added later as "New"
- Shows entries left behind by programs that no longer exist
- Pick your own colors: ready palettes, or any main and background color

| One switch turned off | English |
|---|---|
| ![One switch turned off](resimler/kapandi.png) | ![English](resimler/ingilizce.png) |

## Good to know

- It changes the same setting as Task Manager and never deletes an entry.
- Heavy, medium and light are based on current memory use. It does not measure how many seconds are added to startup.
- For programs installed for all users, Windows asks for administrator permission.
- It does not list programs started by Task Scheduler or services.
- The program is not signed. Windows may show an "unknown publisher" warning on first run.

## Build

1. Install [Rust](https://rustup.rs) with the `x86_64-pc-windows-gnu` toolchain.
2. Install mingw-w64 and add its `bin` folder to PATH (`gcc` and `windres` are needed).
3. Run `cargo build --release` here. The program appears at `target\release\HizliAcilis.exe`.

## Kullanılan parçalar / Built with

- [egui / eframe](https://github.com/emilk/egui) (MIT / Apache-2.0)

