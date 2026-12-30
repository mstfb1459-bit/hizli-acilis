#![windows_subsystem = "windows"]
//! Hızlı Açılış: Windows açılınca başlayan programları gösterir, istenmeyeni bir şalterle kapatır.

mod acilis;

use acilis::{bilgi, Girdi, Tavsiye};
use corseus_ortak::{
    depo::{bitti, Depo, Is},
    dil::iki,
    dosya,
    egui::{self, pos2, vec2, Align2, Color32, ColorImage, Id, Key, Rect, RichText, ScrollArea, Sense, Stroke, TextureHandle, Ui, UiBuilder, WidgetInfo, WidgetType},
    ikif,
    kabuk::{self, Bilgi, Kabuk, Uygulama},
    surec,
    tema::{self, kalin, yazi, Tur},
    ton,
};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, time::Duration};

static BILGI: Bilgi = Bilgi {
    kimlik: "HizliAcilis",
    ad: ("Hızlı Açılış", "Quick Startup"),
    surum: env!("CARGO_PKG_VERSION"),
    simge: include_bytes!(concat!(env!("OUT_DIR"), "/simge64.rgba")),
    takim: [0xDBE3E6, 0xCDD8DC, 0xF8FAFB, 0xE6ECEE, 0xB4C2C8, 0x1B272D, 0x4A5B63, 0xBF480B, 0xB3420A, 0xFF9A4D, 0x8A3206],
    boy: [1040.0, 800.0],
    en_az: [760.0, 560.0],
    tepsili: false,
    yazilar: &[],
};

const KART: egui::Vec2 = egui::Vec2::new(152.0, 244.0);

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
struct Ayar {
    /// Daha önce görülen girdiler; sonradan eklenen "Yeni" diye işaretlenir.
    bilinen: Vec<String>,
}

type Okunan = (Vec<Girdi>, Vec<(String, Option<ColorImage>)>);

struct Program {
    d: Depo<Ayar>,
    l: Vec<Girdi>,
    yeni: Vec<String>,
    simge: HashMap<String, Option<TextureHandle>>,
    secili: usize,
    okuma: Option<Is<Okunan>>,
    okundu: Option<f64>,
    degisen: Option<Is<(String, bool, Result<bool, String>)>>,
    geri: Option<(String, bool)>,
    kaydir: bool,
}

fn main() {
    if let Some(k) = acilis::yardimci() {
        std::process::exit(k);
    }
    kabuk::calistir(&BILGI, |k| {
        let mut p = Program { d: Depo::ac(k.veri.join("secim.json")), l: vec![], yeni: vec![], simge: HashMap::new(), secili: 0, okuma: None, okundu: None, degisen: None, geri: None, kaydir: false };
        p.oku(k);
        p
    });
}

fn agirlik(g: &Girdi) -> (&'static str, Color32) {
    const MB: u64 = 1 << 20;
    if g.kayip {
        (iki("Dosyası yok", "File missing"), ton::sonuk())
    } else if !g.acik {
        (iki("Kapalı", "Off"), ton::sonuk())
    } else if !g.calisiyor {
        (iki("Şu an çalışmıyor", "Not running now"), ton::sonuk())
    } else if g.bellek >= 200 * MB {
        (iki("Ağır", "Heavy"), ton::renk(0xB02A12))
    } else if g.bellek >= 60 * MB {
        (iki("Orta", "Medium"), ton::renk(0x8A5A00))
    } else {
        (iki("Hafif", "Light"), ton::renk(0x1E6B4A))
    }
}
fn sure(s: f64) -> String {
    let s = s.round() as u64;
    if s < 60 {
        ikif!("{s} sn", "{s} s")
    } else {
        let (d, s) = (s / 60, s % 60);
        ikif!("{d} dk {s} sn", "{d} min {s} s")
    }
}

impl Program {
    fn oku(&mut self, k: &Kabuk) {
        if self.okuma.is_none() {
            let var: Vec<String> = self.simge.keys().cloned().collect();
            self.okuma = Some(Is::basla(&k.ctx, move |_| {
                let l = acilis::oku();
                let s = l.iter().filter(|g| !var.contains(&g.kimlik())).map(|g| (g.kimlik(), g.simge.as_deref().filter(|_| !g.kayip).and_then(|y| surec::simge(y, 48)))).collect();
                (l, s)
            }));
        }
    }
    fn cevir(&mut self, i: usize, k: &Kabuk) {
        let Some(g) = self.l.get(i).filter(|g| !g.kilitli) else { return };
        if self.degisen.is_none() {
            let (yer, ad, id, yeni) = (g.yer, g.ad.clone(), g.kimlik(), !g.acik);
            self.degisen = Some(Is::basla(&k.ctx, move |_| {
                let s = acilis::degistir(yer, &ad, yeni);
                (id, yeni, s)
            }));
        }
    }

    fn kart(&self, ui: &mut Ui, i: usize, boy: egui::Vec2) -> (bool, bool) {
        let g = &self.l[i];
        let (r, c) = ui.allocate_exact_size(boy, Sense::click());
        if !ui.is_rect_visible(r) {
            return (false, false);
        }
        c.widget_info(|| WidgetInfo::selected(WidgetType::SelectableLabel, true, i == self.secili, &g.goster));
        let (m, renk) = agirlik(g);
        let zemin = if g.acik { ton::kart() } else { ton::kart2() };
        let p = ui.painter();
        p.rect(r, 10.0, zemin, if i == self.secili { Stroke::new(2.0_f32, ton::yazi()) } else { Stroke::new(1.0_f32, ton::kenar()) });
        // Simge
        let s = Rect::from_center_size(pos2(r.center().x, r.top() + 34.0), vec2(36.0, 36.0));
        let soluk = if g.acik { Color32::WHITE } else { Color32::WHITE.gamma_multiply(0.45) };
        match self.simge.get(&g.kimlik()) {
            Some(Some(t)) => { p.image(t.id(), s, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), soluk); }
            _ => {
                p.rect_filled(s, 8.0, ton::yan());
                p.text(s.center(), Align2::CENTER_CENTER, g.goster.chars().next().unwrap_or('?').to_uppercase(), kalin(19.0), ton::yazi());
            }
        }
        let mut is = egui::text::LayoutJob::simple(g.goster.clone(), kalin(14.0), ton::yazi(), r.width() - 16.0);
        is.halign = egui::Align::Center;
        is.wrap.max_rows = 2;
        let y = p.layout_job(is);
        p.galley(pos2(r.center().x, r.top() + 78.0 - y.size().y / 2.0), y, ton::yazi());
        // Şalter
        let kutu = Rect::from_center_size(pos2(r.center().x, r.top() + 146.0), vec2(48.0, 88.0));
        let sc = ui.interact(kutu.expand(5.0), Id::new(("salter", g.kimlik())), if g.kilitli { Sense::hover() } else { Sense::click() });
        sc.widget_info(|| WidgetInfo::selected(WidgetType::Checkbox, !g.kilitli, g.acik, ikif!("{} açılışta başlasın", "Start {} with Windows", g.goster)));
        let t = ui.ctx().animate_bool_with_time(sc.id, g.acik, 0.16);
        let p = ui.painter();
        p.rect_filled(kutu, 9.0, ton::renk(0x1B272D));
        let a = kutu.shrink(5.0);
        let par = Rect::from_min_size(pos2(a.left(), a.top() + (1.0 - tema::yumusak(t)) * a.height() * 0.5), vec2(a.width(), a.height() * 0.5));
        let on = ton::renk(0x71828A).lerp_to_gamma(ton::renk(0xFF7A2E), t);
        p.rect_filled(par, 6.0, if g.kilitli { ton::renk(0x54636A) } else if sc.hovered() { on.lerp_to_gamma(Color32::WHITE, 0.18) } else { on });
        for j in -1..=1 {
            let y = par.center().y + j as f32 * 5.0;
            p.hline(par.center().x - 7.0..=par.center().x + 7.0, y, Stroke::new(1.5_f32, Color32::from_black_alpha(70)));
        }
        if sc.has_focus() {
            p.rect_stroke(kutu.expand(3.0), 11.0, Stroke::new(2.0_f32, ton::bakir()));
        }
        p.text(pos2(r.center().x, r.bottom() - 41.0), Align2::CENTER_CENTER, m, kalin(14.0), ton::okunur(renk, zemin, 4.5));
        if g.calisiyor && !g.kayip {
            p.text(pos2(r.center().x, r.bottom() - 21.0), Align2::CENTER_CENTER, dosya::boyut(g.bellek), yazi(13.0), ton::sonuk());
        }
        if self.yeni.contains(&g.kimlik()) {
            let b = Rect::from_min_size(r.min + vec2(8.0, 8.0), vec2(38.0, 20.0));
            p.rect_filled(b, 5.0, ton::bakir());
            p.text(b.center(), Align2::CENTER_CENTER, iki("Yeni", "New"), kalin(12.0), Color32::WHITE);
        }
        (c.clicked() || sc.clicked(), sc.clicked())
    }

    /// Alttaki etiket: seçili programın ne olduğu ve kapatınca ne olacağı.
    fn etiket(&self, ui: &mut Ui, r: Rect) {
        ui.painter().rect_filled(r, 0.0, ton::yan());
        ui.painter().hline(r.x_range(), r.top(), Stroke::new(1.0_f32, ton::kenar()));
        let Some(g) = self.l.get(self.secili) else { return };
        let ic = r.shrink2(vec2(24.0, 14.0));
        let (ne, t) = bilgi(g);
        let acilir = g.exe.as_deref().is_some_and(|e| e.exists());
        let sol = Rect::from_min_max(ic.min, pos2(ic.right() - if acilir { 180.0 } else { 0.0 }, ic.bottom()));
        ui.allocate_new_ui(UiBuilder::new().max_rect(sol), |ui| {
            ui.spacing_mut().item_spacing = vec2(10.0, 3.0);
            ui.horizontal(|ui| {
                ui.add(egui::Label::new(RichText::new(&g.goster).font(kalin(17.0))).truncate());
                if let Some(f) = &g.firma {
                    ui.add(egui::Label::new(RichText::new(f).font(yazi(14.0)).color(ton::sonuk())).truncate());
                }
            });
            let ek = match t {
                Tavsiye::Olur => iki(" Kapatabilirsin.", " Safe to turn off."),
                _ => "",
            };
            let m = if g.kayip { iki("Bu programın dosyası artık yok; kapatman bir şeyi bozmaz.", "This program's file no longer exists; turning it off is safe.").to_string() } else { format!("{ne}{ek}") };
            ui.add(egui::Label::new(RichText::new(m).font(yazi(14.5))).wrap());
            let mut alt = vec![];
            if g.kilitli {
                alt.push(iki("Bu ayar kilitli, buradan değişmez.", "This setting is locked and can't be changed here.").to_string());
            } else if g.yer.herkes() {
                alt.push(iki("Çevirirken Windows izin sorar.", "Windows asks for permission when you flip it.").into());
            }
            if g.calisiyor && g.islemci >= 1.0 {
                let s = sure(g.islemci);
                alt.push(ikif!("Açıldığından beri işlemciyi {s} kullandı.", "Used {s} of processor time since it started."));
            }
            ui.label(RichText::new(alt.join("  ")).font(yazi(13.5)).color(ton::sonuk()));
        });
        if acilir {
            ui.allocate_new_ui(UiBuilder::new().max_rect(Rect::from_min_max(pos2(ic.right() - 160.0, ic.top() + 12.0), ic.max)), |ui| {
                if tema::dugme(ui, "", iki("Dosyasını göster", "Show its file"), Tur::Yan, 40.0, 160.0).clicked() {
                    dosya::goster(g.exe.as_deref().unwrap());
                }
            });
        }
    }
}

impl Uygulama for Program {
    fn her_kare(&mut self, k: &mut Kabuk) {
        self.d.tik(&k.ctx);
        let simdi = k.ctx.input(|i| i.time);
        if let Some((l, s)) = bitti(&mut self.okuma, &k.ctx) {
            for (id, r) in s {
                let t = r.map(|r| k.ctx.load_texture(&id, r, egui::TextureOptions::LINEAR));
                self.simge.insert(id, t);
            }
            let ilk = self.okundu.replace(simdi).is_none();
            // Yerler sabit kalır; yalnız yeni gelen sona eklenir.
            let mut gelen: Vec<Girdi> = l;
            let mut sira: Vec<Girdi> = vec![];
            for e in &self.l {
                if let Some(j) = gelen.iter().position(|g| g.yer == e.yer && g.ad == e.ad) {
                    sira.push(gelen.swap_remove(j));
                }
            }
            gelen.sort_by_key(|g| (!g.acik, std::cmp::Reverse(g.bellek), g.goster.to_lowercase()));
            sira.extend(gelen);
            self.l = sira;
            self.secili = self.secili.min(self.l.len().saturating_sub(1));
            let yeniler: Vec<String> = self.l.iter().map(|g| g.kimlik()).filter(|i| !self.d.bilinen.contains(i)).collect();
            if !yeniler.is_empty() {
                if !(ilk && self.d.bilinen.is_empty()) {
                    self.yeni.extend(yeniler.iter().cloned());
                }
                self.d.yaz().bilinen.extend(yeniler);
            }
        }
        // Pencere öndeyken üç saniyede bir yeniden ölç; Görev Yöneticisi'nden yapılan değişiklik de görünsün.
        if k.ctx.input(|i| i.focused) {
            let gecen = self.okundu.map_or(0.0, |o| simdi - o);
            if gecen >= 3.0 && self.degisen.is_none() {
                self.oku(k);
            } else if self.okuma.is_none() {
                k.ctx.request_repaint_after(Duration::from_secs_f64((3.0 - gecen).max(0.05)));
            }
        }
        if let Some((id, yeni, s)) = bitti(&mut self.degisen, &k.ctx) {
            match s {
                Ok(true) => {
                    if let Some(g) = self.l.iter_mut().find(|g| g.kimlik() == id) {
                        g.acik = yeni;
                        let ad = g.goster.clone();
                        let m = if yeni { ikif!("{ad} Windows ile birlikte başlayacak.", "{ad} will start with Windows.") } else { ikif!("{ad} artık kendiliğinden başlamayacak.", "{ad} will no longer start by itself.") };
                        k.soyle_dugme(m, iki("Geri al", "Undo"), 1);
                        self.geri = Some((id, !yeni));
                    }
                }
                Ok(false) => k.soyle(iki("İzin verilmedi, ayar değişmedi.", "Permission was not given, nothing changed.")),
                Err(e) => k.soyle(e),
            }
        }
        if k.cevap(1) {
            if let Some((id, eski)) = self.geri.take() {
                if let Some(i) = self.l.iter().position(|g| g.kimlik() == id && g.acik != eski) {
                    self.cevir(i, k);
                }
            }
        }
        if !k.soru_acik() && !self.l.is_empty() && k.ctx.memory(|m| m.focused().is_none()) {
            let (sol, sag, bos) = k.ctx.input(|i| (i.key_pressed(Key::ArrowLeft), i.key_pressed(Key::ArrowRight), i.key_pressed(Key::Space)));
            if sol && self.secili > 0 {
                self.secili -= 1;
                self.kaydir = true;
            }
            if sag && self.secili + 1 < self.l.len() {
                self.secili += 1;
                self.kaydir = true;
            }
            if bos {
                self.cevir(self.secili, k);
            }
        }
    }
    fn ciz(&mut self, ui: &mut Ui, k: &mut Kabuk) {
        let r = ui.max_rect();
        let bas = Rect::from_min_max(r.min + vec2(24.0, 18.0), pos2(r.right() - 20.0, r.top() + 84.0));
        ui.allocate_new_ui(UiBuilder::new().max_rect(Rect::from_min_size(pos2(bas.right() - 40.0, bas.top()), vec2(40.0, 40.0))), |ui| k.ayar_dugmesi(ui, 38.0));
        ui.allocate_new_ui(UiBuilder::new().max_rect(bas.with_max_x(bas.right() - 50.0)), |ui| {
            ui.spacing_mut().item_spacing.y = 3.0;
            ui.label(RichText::new(iki("Açılış şalterleri", "Startup switches")).font(kalin(26.0)));
            let n = self.l.iter().filter(|g| g.acik).count();
            let b: u64 = self.l.iter().filter(|g| g.acik).map(|g| g.bellek).sum();
            let m = if self.okundu.is_none() {
                iki("Bakılıyor…", "Looking…").to_string()
            } else if n == 0 {
                iki("Windows açılınca hiçbir program kendiliğinden başlamıyor.", "No program starts by itself with Windows.").into()
            } else {
                let b = dosya::boyut(b);
                if n == 1 { ikif!("Windows açılınca 1 program başlıyor. Şu an {b} bellek kullanıyor.", "1 program starts with Windows. It is using {b} of memory right now.") } else { ikif!("Windows açılınca {n} program başlıyor. Şu an {b} bellek kullanıyorlar.", "{n} programs start with Windows. They are using {b} of memory right now.") }
            };
            ui.add(egui::Label::new(RichText::new(m).font(yazi(15.0)).color(ton::sonuk())).truncate());
        });
        let alt = Rect::from_min_max(pos2(r.left(), r.bottom() - 112.0), r.max);
        let orta = Rect::from_min_max(pos2(r.left() + 24.0, bas.bottom() + 6.0), pos2(r.right() - 10.0, alt.top() - 10.0));
        if self.l.is_empty() {
            if self.okundu.is_some() {
                ui.allocate_new_ui(UiBuilder::new().max_rect(orta), |ui| kabuk::bos(ui, tema::ikon::BITIR, iki("Açılışın tertemiz", "Your startup is clean"), iki("Kendiliğinden başlayan program yok.", "Nothing starts by itself.")));
            }
            return;
        }
        let mut cevir = None;
        ui.allocate_new_ui(UiBuilder::new().max_rect(orta), |ui| {
            ScrollArea::vertical().id_salt("pano").auto_shrink([false, false]).show(ui, |ui| {
                ui.spacing_mut().item_spacing = vec2(12.0, 12.0);
                let sut = (((ui.available_width() - 4.0) / (KART.x + 12.0)) as usize).max(1);
                let boy = vec2((ui.available_width() - 14.0 - 12.0 * (sut - 1) as f32) / sut as f32, KART.y);
                let n = self.l.len();
                ui.add_space(2.0);
                for bas in (0..n).step_by(sut) {
                    ui.horizontal(|ui| {
                        ui.add_space(2.0);
                        ui.spacing_mut().item_spacing.x = 12.0;
                        for i in bas..(bas + sut).min(n) {
                            let once = ui.cursor().min;
                            let (sec, cev) = self.kart(ui, i, boy);
                            if sec {
                                self.secili = i;
                            }
                            if cev {
                                cevir = Some(i);
                            }
                            if self.kaydir && i == self.secili {
                                ui.scroll_to_rect(Rect::from_min_size(once, boy), None);
                            }
                        }
                    });
                }
                self.kaydir = false;
            });
        });
        if let Some(i) = cevir {
            self.cevir(i, k);
        }
        self.etiket(ui, alt);
    }
    fn ayarlar(&mut self, ui: &mut Ui, _: &mut Kabuk) {
        kabuk::baslik(ui, iki("Nasıl çalışır?", "How does it work?"));
        ui.label(
            RichText::new(iki(
                "Kapattığın program silinmez, yalnız Windows açılınca kendiliğinden başlamaz. Ağır, orta ve hafif; programın şu an kullandığı belleğe göredir. Görev Yöneticisi'ndeki aynı ayarı değiştirir.",
                "Programs you turn off are not removed; they just don't start with Windows. Heavy, medium and light are based on the memory a program uses right now. It changes the same setting as Task Manager.",
            ))
            .font(yazi(14.0))
            .color(ton::sonuk()),
        );
    }
    fn birak(&mut self) {
        self.d.simdi();
    }
}
