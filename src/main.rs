use rand::Rng;
use raylib::ffi;
use raylib::prelude::*;
use serde::{Deserialize, Serialize};
use std::f32::consts::PI;
use std::ffi::CString;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread;

// --- GÖRSEL PALET ---
const RENK_ARKAPLAN: Color = Color::new(8, 8, 16, 255);
const RENK_ZEHIR_ARKAPLAN: Color = Color::new(6, 18, 10, 255);
const RENK_KAOS_ARKAPLAN: Color = Color::new(20, 8, 12, 255);
const RENK_KABUS_ARKAPLAN: Color = Color::new(14, 6, 22, 255);

const NEON_MAVI: Color = Color::new(0, 240, 255, 255);
const NEON_KIRMIZI: Color = Color::new(255, 40, 70, 255);
const NIGHT_RED: Color = Color::new(230, 0, 0, 255);
const NEON_YESIL: Color = Color::new(50, 255, 120, 255);
const ZEHIR_YESILI: Color = Color::new(80, 255, 60, 255);
const NEON_SARI: Color = Color::new(255, 220, 0, 255);
const NEON_MOR: Color = Color::new(180, 40, 255, 255);
const NEON_TURUNCU: Color = Color::new(255, 130, 20, 255);
const NEON_PEMBE: Color = Color::new(255, 60, 190, 255);
const NEON_BUZ: Color = Color::new(120, 235, 255, 255);

const RENK_IZGARA: Color = Color::new(30, 30, 60, 80);
const ZEHIR_IZGARA: Color = Color::new(30, 85, 40, 90);
const KAOS_IZGARA: Color = Color::new(85, 25, 35, 90);
const KABUS_IZGARA: Color = Color::new(60, 25, 95, 90);
const KAN_RENGI: Color = Color::new(160, 0, 0, 200);

const RENK_PALETI: [Color; 8] = [
    Color::new(0, 120, 255, 255),
    Color::new(255, 30, 30, 255),
    Color::new(30, 255, 30, 255),
    Color::new(255, 200, 0, 255),
    Color::new(200, 0, 255, 255),
    Color::new(240, 240, 255, 255),
    Color::new(40, 40, 40, 255),
    Color::new(255, 80, 180, 255),
];

const KAN_LEKE_NOKTALARI: [(f32, f32, f32); 14] = [
    (0.24, -0.28, 0.22),
    (-0.34, 0.20, 0.25),
    (0.10, 0.40, 0.20),
    (-0.20, -0.38, 0.24),
    (0.44, 0.12, 0.19),
    (-0.46, -0.10, 0.22),
    (0.04, -0.10, 0.27),
    (-0.12, 0.24, 0.24),
    (0.30, 0.34, 0.21),
    (-0.36, -0.30, 0.22),
    (0.18, -0.48, 0.18),
    (-0.15, 0.48, 0.19),
    (0.48, -0.22, 0.17),
    (-0.50, 0.26, 0.18),
];

fn dosya_yolu_bul(dosya_adi: &str) -> Option<String> {
    let adaylar = [
        dosya_adi.to_string(),
        format!("assets/{}", dosya_adi),
        format!("assets/intro/{}", dosya_adi),
        format!("assets/music/{}", dosya_adi),
        format!("assets/sfx/{}", dosya_adi),
        format!("music/{}", dosya_adi),
    ];
    for yol in adaylar {
        if Path::new(&yol).exists() {
            return Some(yol);
        }
    }
    None
}

// --- INTRO.MP4 OYNATICI ---
struct IntroVideoOynatici {
    genislik: i32,
    yukseklik: i32,
    fps: f32,
    zaman_sayaci: f32,
    doku: Option<Texture2D>,
    kare_alici: Option<Receiver<Vec<u8>>>,
    islem: Option<std::process::Child>,
    bitti: bool,
    ses_muzigi: Option<ffi::Music>,
    gecici_ses_yolu: Option<PathBuf>,
}

impl IntroVideoOynatici {
    fn baslat(rl: &mut RaylibHandle, thread: &RaylibThread, ses_seviyesi: f32) -> Self {
        let mut oynatici = Self {
            genislik: 1280,
            yukseklik: 720,
            fps: 30.0,
            zaman_sayaci: 0.0,
            doku: None,
            kare_alici: None,
            islem: None,
            bitti: true,
            ses_muzigi: None,
            gecici_ses_yolu: None,
        };

        let video_yolu = match dosya_yolu_bul("intro.mp4") {
            Some(y) => y,
            None => return oynatici,
        };

        let mut img = Image::gen_image_color(oynatici.genislik, oynatici.yukseklik, Color::BLACK);
        img.set_format(PixelFormat::PIXELFORMAT_UNCOMPRESSED_R8G8B8A8);
        let doku = match rl.load_texture_from_image(thread, &img) {
            Ok(t) => t,
            Err(_) => return oynatici,
        };

        let temp_wav = std::env::temp_dir().join("night_survivor_intro_audio.wav");
        let _ = fs::remove_file(&temp_wav);
        let ses_cikarildi = Command::new("ffmpeg")
            .args([
                "-y",
                "-loglevel",
                "quiet",
                "-i",
                &video_yolu,
                "-vn",
                "-acodec",
                "pcm_s16le",
                "-ar",
                "44100",
                "-ac",
                "2",
            ])
            .arg(&temp_wav)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|s| s.success() && temp_wav.exists())
            .unwrap_or(false);

        let child = Command::new("ffmpeg")
            .args([
                "-loglevel",
                "quiet",
                "-i",
                &video_yolu,
                "-vf",
                "scale=1280:720:force_original_aspect_ratio=decrease,pad=1280:720:(ow-iw)/2:(oh-ih)/2",
                "-r",
                "30",
                "-f",
                "rawvideo",
                "-pix_fmt",
                "rgba",
                "-",
            ])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn();

        if let Ok(mut c) = child {
            if let Some(mut stdout) = c.stdout.take() {
                let (tx, rx) = mpsc::sync_channel::<Vec<u8>>(3);
                let kare_bayt = (oynatici.genislik * oynatici.yukseklik * 4) as usize;
                thread::spawn(move || loop {
                    let mut buf = vec![0u8; kare_bayt];
                    if stdout.read_exact(&mut buf).is_err() {
                        break;
                    }
                    if tx.send(buf).is_err() {
                        break;
                    }
                });
                oynatici.kare_alici = Some(rx);
            }

            oynatici.doku = Some(doku);
            oynatici.islem = Some(c);
            oynatici.bitti = false;

            if ses_cikarildi {
                if let Some(wav_str) = temp_wav.to_str() {
                    if let Ok(c_yol) = CString::new(wav_str) {
                        let mut m = unsafe { ffi::LoadMusicStream(c_yol.as_ptr()) };
                        if m.frameCount > 0 {
                            m.looping = false;
                            unsafe {
                                ffi::PlayMusicStream(m);
                                ffi::SetMusicVolume(m, ses_seviyesi.clamp(0.0, 1.0));
                            }
                            oynatici.ses_muzigi = Some(m);
                            oynatici.gecici_ses_yolu = Some(temp_wav);
                        }
                    }
                }
            }
        }
        oynatici
    }

    fn guncelle(&mut self, dt: f32) -> bool {
        if self.bitti {
            return true;
        }
        if let Some(m) = self.ses_muzigi {
            unsafe {
                ffi::UpdateMusicStream(m);
            }
        }
        self.zaman_sayaci += dt;
        let kare_suresi = 1.0 / self.fps;
        while self.zaman_sayaci >= kare_suresi {
            self.zaman_sayaci -= kare_suresi;
            if let Some(rx) = &self.kare_alici {
                match rx.try_recv() {
                    Ok(buf) => {
                        if let Some(tex) = &mut self.doku {
                            let _ = tex.update_texture(&buf);
                        }
                    }
                    Err(mpsc::TryRecvError::Empty) => {
                        break;
                    }
                    Err(mpsc::TryRecvError::Disconnected) => {
                        self.durdur();
                        return true;
                    }
                }
            } else {
                self.durdur();
                return true;
            }
        }
        self.bitti
    }

    fn durdur(&mut self) {
        self.bitti = true;
        self.kare_alici = None;
        if let Some(mut c) = self.islem.take() {
            let _ = c.kill();
            let _ = c.wait();
        }
        if let Some(m) = self.ses_muzigi.take() {
            unsafe {
                ffi::StopMusicStream(m);
                ffi::UnloadMusicStream(m);
            }
        }
        if let Some(wav_path) = self.gecici_ses_yolu.take() {
            let _ = fs::remove_file(wav_path);
        }
    }
}

impl Drop for IntroVideoOynatici {
    fn drop(&mut self) {
        self.durdur();
    }
}

#[derive(Clone, Copy, PartialEq)]
enum MuzikKategorisi {
    Yok,
    Lobi,
    Savas,
    RaundBitis,
    Market,
    Boss,
    MegaBoss,
    Olum,
}

struct CalmaListesi {
    parcalar: Vec<ffi::Music>,
    indeks: usize,
    dongulu_tekli: bool,
}

impl CalmaListesi {
    fn yeni(dosyalar: &[&str], dongulu_tekli: bool) -> Self {
        let mut parcalar = Vec::new();
        for dosya in dosyalar {
            if let Some(yol) = dosya_yolu_bul(dosya) {
                if let Ok(c_yol) = CString::new(yol) {
                    let mut m = unsafe { ffi::LoadMusicStream(c_yol.as_ptr()) };
                    if m.frameCount > 0 {
                        m.looping = dongulu_tekli;
                        parcalar.push(m);
                    }
                }
            }
        }
        Self {
            parcalar,
            indeks: 0,
            dongulu_tekli,
        }
    }

    fn aktif_muzik(&self) -> Option<ffi::Music> {
        self.parcalar.get(self.indeks).copied()
    }

    fn baslat(&mut self, sifirla: bool) {
        if self.parcalar.is_empty() {
            return;
        }
        if sifirla {
            self.indeks = 0;
        }
        if let Some(m) = self.aktif_muzik() {
            unsafe {
                ffi::StopMusicStream(m);
                ffi::PlayMusicStream(m);
            }
        }
    }

    fn durdur(&self) {
        for m in &self.parcalar {
            unsafe {
                ffi::StopMusicStream(*m);
            }
        }
    }

    fn guncelle(&mut self, ses_seviyesi: f32) {
        if self.parcalar.is_empty() {
            return;
        }
        if let Some(m) = self.aktif_muzik() {
            unsafe {
                ffi::UpdateMusicStream(m);
                ffi::SetMusicVolume(m, ses_seviyesi.clamp(0.0, 1.0));

                if !self.dongulu_tekli && self.parcalar.len() > 1 {
                    let uzunluk = ffi::GetMusicTimeLength(m);
                    let gecen = ffi::GetMusicTimePlayed(m);
                    let bitti = (uzunluk > 0.5 && gecen >= uzunluk - 0.15)
                        || !ffi::IsMusicStreamPlaying(m);
                    if bitti {
                        ffi::StopMusicStream(m);
                        self.indeks = (self.indeks + 1) % self.parcalar.len();
                        if let Some(sonraki) = self.aktif_muzik() {
                            ffi::PlayMusicStream(sonraki);
                            ffi::SetMusicVolume(sonraki, ses_seviyesi.clamp(0.0, 1.0));
                        }
                    }
                } else if !ffi::IsMusicStreamPlaying(m) {
                    ffi::PlayMusicStream(m);
                }
            }
        }
    }
}

impl Drop for CalmaListesi {
    fn drop(&mut self) {
        for m in &self.parcalar {
            unsafe {
                ffi::UnloadMusicStream(*m);
            }
        }
    }
}

struct SesMotoru {
    muzik_ses: f32,
    efekt_ses: f32,
    zombi_ses_cd: f32,
    sfx_yurume: Option<ffi::Sound>,
    sfx_tik: Option<ffi::Sound>,
    sfx_zombi: Option<ffi::Sound>,
    sfx_levelup: Option<ffi::Sound>,
    sfx_patlama: Option<ffi::Sound>,
    sfx_ates: Option<ffi::Sound>,
    aktif_kategori: MuzikKategorisi,
    liste_lobi: CalmaListesi,
    liste_savas: CalmaListesi,
    liste_raund_bitis: CalmaListesi,
    liste_market: CalmaListesi,
    liste_boss: CalmaListesi,
    liste_mega_boss: CalmaListesi,
    liste_olum: CalmaListesi,
}

impl SesMotoru {
    fn yeni() -> Self {
        unsafe {
            ffi::InitAudioDevice();
            ffi::SetMasterVolume(1.0);
        }

        let yukle_ses = |dosya: &str| -> Option<ffi::Sound> {
            if let Some(yol) = dosya_yolu_bul(dosya) {
                if let Ok(c_yol) = CString::new(yol) {
                    let s = unsafe { ffi::LoadSound(c_yol.as_ptr()) };
                    if s.frameCount > 0 {
                        return Some(s);
                    }
                }
            }
            None
        };

        Self {
            muzik_ses: 0.55,
            efekt_ses: 0.65,
            zombi_ses_cd: 0.0,
            sfx_yurume: yukle_ses("walk_mono.wav"),
            sfx_tik: yukle_ses("click_mono.wav"),
            sfx_zombi: yukle_ses("zombie_mono.wav"),
            sfx_levelup: yukle_ses("levelup_mono.wav"),
            sfx_patlama: yukle_ses("explode_mono.wav"),
            sfx_ates: yukle_ses("shoot_mono.wav"),
            aktif_kategori: MuzikKategorisi::Yok,
            liste_lobi: CalmaListesi::yeni(
                &["lobi_muzigi.mp3", "lobi_muzigi_2.mp3", "lobi_muzigi_3.mp3"],
                false,
            ),
            liste_savas: CalmaListesi::yeni(&["savas_muzigi.mp3", "savas_muzigi_2.mp3"], false),
            liste_raund_bitis: CalmaListesi::yeni(
                &["raund_bitis_muzigi.mp3", "raund_bitis_muzigi_2.mp3"],
                false,
            ),
            liste_market: CalmaListesi::yeni(&["market_muzigi.mp3"], true),
            liste_boss: CalmaListesi::yeni(&["boss_fight_muzigi.mp3"], true),
            liste_mega_boss: CalmaListesi::yeni(&["mega_boss_fight_muzigi.mp3"], true),
            liste_olum: CalmaListesi::yeni(&["olum_muzigi.mp3"], true),
        }
    }

    fn tum_muzikleri_durdur(&self) {
        self.liste_lobi.durdur();
        self.liste_savas.durdur();
        self.liste_raund_bitis.durdur();
        self.liste_market.durdur();
        self.liste_boss.durdur();
        self.liste_mega_boss.durdur();
        self.liste_olum.durdur();
    }

    fn guncelle(&mut self, dt: f32, hedef_kategori: MuzikKategorisi) {
        if self.zombi_ses_cd > 0.0 {
            self.zombi_ses_cd = (self.zombi_ses_cd - dt).max(0.0);
        }

        if hedef_kategori != self.aktif_kategori {
            self.tum_muzikleri_durdur();
            self.aktif_kategori = hedef_kategori;
            match self.aktif_kategori {
                MuzikKategorisi::Yok => {}
                MuzikKategorisi::Lobi => self.liste_lobi.baslat(false),
                MuzikKategorisi::Savas => self.liste_savas.baslat(false),
                MuzikKategorisi::RaundBitis => self.liste_raund_bitis.baslat(false),
                MuzikKategorisi::Market => self.liste_market.baslat(true),
                MuzikKategorisi::Boss => self.liste_boss.baslat(true),
                MuzikKategorisi::MegaBoss => self.liste_mega_boss.baslat(true),
                MuzikKategorisi::Olum => self.liste_olum.baslat(true),
            }
        }

        match self.aktif_kategori {
            MuzikKategorisi::Yok => {}
            MuzikKategorisi::Lobi => self.liste_lobi.guncelle(self.muzik_ses),
            MuzikKategorisi::Savas => self.liste_savas.guncelle(self.muzik_ses),
            MuzikKategorisi::RaundBitis => self.liste_raund_bitis.guncelle(self.muzik_ses),
            MuzikKategorisi::Market => self.liste_market.guncelle(self.muzik_ses),
            MuzikKategorisi::Boss => self.liste_boss.guncelle(self.muzik_ses),
            MuzikKategorisi::MegaBoss => self.liste_mega_boss.guncelle(self.muzik_ses),
            MuzikKategorisi::Olum => self.liste_olum.guncelle(self.muzik_ses),
        }
    }

    fn cal_ses(&self, ses: Option<ffi::Sound>, carpan: f32) {
        if let Some(s) = ses {
            unsafe {
                ffi::SetSoundVolume(s, (self.efekt_ses * carpan).clamp(0.0, 1.0));
                ffi::PlaySound(s);
            }
        }
    }

    fn cal_tik(&self) {
        self.cal_ses(self.sfx_tik, 1.0);
    }

    fn cal_yurume(&self) {
        self.cal_ses(self.sfx_yurume, 0.7);
    }

    fn cal_zombi(&mut self) {
        if self.zombi_ses_cd > 0.0 {
            return;
        }
        if let Some(s) = self.sfx_zombi {
            unsafe {
                if ffi::IsSoundPlaying(s) {
                    return;
                }
                ffi::SetSoundVolume(s, (self.efekt_ses * 0.85).clamp(0.0, 1.0));
                ffi::PlaySound(s);
            }
            self.zombi_ses_cd = 0.45;
        }
    }

    fn cal_levelup(&self) {
        self.cal_ses(self.sfx_levelup, 1.0);
    }

    fn cal_patlama(&self) {
        self.cal_ses(self.sfx_patlama, 1.0);
    }

    fn cal_ates(&self) {
        self.cal_ses(self.sfx_ates, 0.8);
    }
}

impl Drop for SesMotoru {
    fn drop(&mut self) {
        unsafe {
            if let Some(s) = self.sfx_yurume { ffi::UnloadSound(s); }
            if let Some(s) = self.sfx_tik { ffi::UnloadSound(s); }
            if let Some(s) = self.sfx_zombi { ffi::UnloadSound(s); }
            if let Some(s) = self.sfx_levelup { ffi::UnloadSound(s); }
            if let Some(s) = self.sfx_patlama { ffi::UnloadSound(s); }
            if let Some(s) = self.sfx_ates { ffi::UnloadSound(s); }
            ffi::CloseAudioDevice();
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum OyunDurumu {
    IntroVideo,
    IntroBeyazGlitch,
    IntroDemirKapanis,
    IntroYukleme,
    Lobi,
    OyunModlari,
    Rehber,
    Ozellestirme,
    Ayarlar,
    HaritaHazirlaniyor,
    Oynuyor,
    Duraklatildi,
    Market,
    Fuzyon,
    SlotSecimi,
    OyunBitti,
}

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
enum OyunModu {
    Klasik,
    ZehirliSavas,
    KaosModu,
    BossHucumu,
    TekAtis,
    SonsuzKabus,
}

impl OyunModu {
    fn ad(&self) -> &'static str {
        match self {
            OyunModu::Klasik => "KLASIK HAYATTA KALMA",
            OyunModu::ZehirliSavas => "ZEHIRLI SAVAS",
            OyunModu::KaosModu => "KAOS & PATLAMA",
            OyunModu::BossHucumu => "BOSS HUCUMU",
            OyunModu::TekAtis => "TEK ATIS OLUM",
            OyunModu::SonsuzKabus => "SONSUZ KABUS",
        }
    }

    fn renk(&self) -> Color {
        match self {
            OyunModu::Klasik => NEON_MAVI,
            OyunModu::ZehirliSavas => ZEHIR_YESILI,
            OyunModu::KaosModu => NEON_TURUNCU,
            OyunModu::BossHucumu => NEON_KIRMIZI,
            OyunModu::TekAtis => NEON_SARI,
            OyunModu::SonsuzKabus => NEON_MOR,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
enum Nadirlik {
    Yaygin,
    Nadir,
    Epik,
    Efsanevi,
    Ilahi,
}

#[derive(Clone, Copy, PartialEq)]
enum MermiOzel {
    Normal,
    Patlayici,
    Yildirim,
    Delici,
    Alev,
    Buzul,
}

impl MermiOzel {
    fn etiket(&self) -> &'static str {
        match self {
            MermiOzel::Normal => "",
            MermiOzel::Patlayici => "[PATLAYICI]",
            MermiOzel::Yildirim => "[YILDIRIM]",
            MermiOzel::Delici => "[DELICI]",
            MermiOzel::Alev => "[ALEV]",
            MermiOzel::Buzul => "[BUZUL]",
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum ZombiTipi {
    Normal,
    Kosucu,
    Tank,
    Hayalet,
    Kamikaze,
    Mutant,
    Boss,
    Zehirli,
    Sifaci,
    Buzul,
}

#[derive(Clone)]
struct Silah {
    isim: String,
    hasar: i32,
    atis_hizi: f32,
    mermi_sayisi: i32,
    dagilma: f32,
    fiyat: i32,
    seviye: Nadirlik,
    mermi_rengi: Color,
    otomatik: bool,
    ozel: MermiOzel,
    fuzyon_seviyesi: i32,
}

impl Silah {
    fn bos() -> Self {
        Self {
            isim: "BOS".to_string(),
            hasar: 0,
            atis_hizi: 0.5,
            mermi_sayisi: 1,
            dagilma: 0.0,
            fiyat: 0,
            seviye: Nadirlik::Yaygin,
            mermi_rengi: Color::WHITE,
            otomatik: false,
            ozel: MermiOzel::Normal,
            fuzyon_seviyesi: 0,
        }
    }

    fn gorunen_isim(&self) -> String {
        if self.hasar <= 0 {
            "BOS".to_string()
        } else if self.fuzyon_seviyesi > 0 {
            format!("{} +{}", self.isim, self.fuzyon_seviyesi)
        } else {
            self.isim.clone()
        }
    }

    fn fuzyon_yukselt(&mut self) {
        self.fuzyon_seviyesi += 1;
        self.hasar = ((self.hasar as f32) * 1.60).round() as i32;
        self.atis_hizi = (self.atis_hizi * 0.86).max(0.015);
        if self.fuzyon_seviyesi % 2 == 0 || self.fuzyon_seviyesi >= 3 {
            self.mermi_sayisi += 1;
        }
    }

    fn get_color(&self) -> Color {
        match self.seviye {
            Nadirlik::Yaygin => Color::WHITE,
            Nadirlik::Nadir => NEON_YESIL,
            Nadirlik::Epik => NEON_MAVI,
            Nadirlik::Efsanevi => NEON_MOR,
            Nadirlik::Ilahi => NEON_SARI,
        }
    }
}

struct Oyuncu {
    poz: Vector2,
    can: f32,
    max_can: f32,
    hiz: f32,
    para: i32,
    level: i32,
    xp: f32,
    max_xp: f32,
    dash_cd: f32,
    ulti_enerji: f32,
    ulti_aktif: bool,
    hava_saldirisi_cd: f32,
    bomba_cd: f32,
    stamina: f32,
    max_stamina: f32,
    kosuyor: bool,
    stamina_regen_cd: f32,
    adim_sayaci: f32,
    yurume_fazi: f32,
    nefes_fazi: f32,
    silah_tepmesi: f32,
    namlu_parlama: f32,
    hasar_flas: f32,
    yavaslama_sure: f32,
    envanter: [Silah; 3],
    aktif_slot: usize,
    atis_zaman: f32,
    hasar_seviyesi: i32,
    hiz_seviyesi: i32,
    govde_rengi: Color,
    canta_rengi: Color,
    goz_rengi: Color,
    glow_rengi: Color,
}

impl Oyuncu {
    fn yeni(poz: Vector2) -> Self {
        Self {
            poz,
            can: 150.0,
            max_can: 150.0,
            hiz: 7.4,
            para: 2000,
            level: 1,
            xp: 0.0,
            max_xp: 100.0,
            dash_cd: 0.0,
            ulti_enerji: 0.0,
            ulti_aktif: false,
            hava_saldirisi_cd: 0.0,
            bomba_cd: 0.0,
            stamina: 100.0,
            max_stamina: 100.0,
            kosuyor: false,
            stamina_regen_cd: 0.0,
            adim_sayaci: 0.0,
            yurume_fazi: 0.0,
            nefes_fazi: 0.0,
            silah_tepmesi: 0.0,
            namlu_parlama: 0.0,
            hasar_flas: 0.0,
            yavaslama_sure: 0.0,
            envanter: [
                Silah {
                    isim: "P99 TABANCA".to_string(),
                    hasar: 38,
                    atis_hizi: 0.20,
                    mermi_sayisi: 1,
                    dagilma: 0.04,
                    fiyat: 0,
                    seviye: Nadirlik::Yaygin,
                    mermi_rengi: Color::YELLOW,
                    otomatik: false,
                    ozel: MermiOzel::Normal,
                    fuzyon_seviyesi: 0,
                },
                Silah::bos(),
                Silah::bos(),
            ],
            aktif_slot: 0,
            atis_zaman: 0.0,
            hasar_seviyesi: 0,
            hiz_seviyesi: 0,
            govde_rengi: Color::new(0, 120, 255, 255),
            canta_rengi: Color::new(20, 50, 120, 255),
            goz_rengi: Color::new(150, 220, 255, 255),
            glow_rengi: Color::new(0, 200, 255, 255),
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum EngelTipi {
    BetonBlok,
    Konteyner,
    Jenerator,
    DuvarBarikat,
}

struct Engel {
    poz: Vector2,
    genislik: f32,
    yukseklik: f32,
    tip: EngelTipi,
}

struct Zombi {
    poz: Vector2,
    can: f32,
    max_can: f32,
    hiz: f32,
    renk: Color,
    boyut_base: f32,
    vurulma_efekti: f32,
    anim_fazi: f32,
    tip: ZombiTipi,
    trail: [Vector2; 10],
    trail_len: usize,
    yavaslama_sure: f32,
    ozel_cd: f32,
}

struct AsitHavuzu {
    poz: Vector2,
    yaricap: f32,
    omur: f32,
    max_omur: f32,
}

struct KanLekesi {
    poz: Vector2,
    boyut: f32,
    renk: Color,
}

struct YanikIzi {
    poz: Vector2,
    yaricap: f32,
    alfa: f32,
}

struct SokDalgasi {
    poz: Vector2,
    yaricap: f32,
    max_yaricap: f32,
    kalinlik: f32,
    renk: Color,
    omur: f32,
    max_omur: f32,
}

struct Kovan {
    poz: Vector2,
    hiz: Vector2,
    rotasyon: f32,
    rotasyon_hizi: f32,
    omur: f32,
}

struct YildirimArki {
    noktalar: [Vector2; 7],
    renk: Color,
    omur: f32,
    max_omur: f32,
    kalinlik: f32,
}

struct LazerIz {
    baslangic: Vector2,
    bitis: Vector2,
    renk: Color,
    kalinlik: f32,
    omur: f32,
    max_omur: f32,
}

struct IsikSutunu {
    poz: Vector2,
    genislik: f32,
    renk: Color,
    omur: f32,
    max_omur: f32,
}

struct RuzgarCizgisi {
    poz: Vector2,
    yon: Vector2,
    uzunluk: f32,
    renk: Color,
    omur: f32,
    max_omur: f32,
}

struct SpawnPortal {
    poz: Vector2,
    yaricap: f32,
    renk: Color,
    omur: f32,
    max_omur: f32,
}

struct LobiParcacik {
    poz: Vector2,
    hiz: Vector2,
    boyut: f32,
    renk: Color,
}

struct Bomba {
    poz: Vector2,
    hedef: Vector2,
    zamanlayici: f32,
    aktif: bool,
}

struct Mermi {
    poz: Vector2,
    baslangic_poz: Vector2,
    yon: Vector2,
    hiz: f32,
    hasar: i32,
    renk: Color,
    omur: f32,
    kritik: bool,
    patlayici: bool,
    ozel: MermiOzel,
    aktif: bool,
    kuyruk: [Vector2; 12],
    kuyruk_len: usize,
}

#[derive(Clone, Copy, PartialEq)]
enum ParcacikSekli {
    Kivilcim,
    Duman,
    Kare,
}

struct Parcacik {
    poz: Vector2,
    hiz: Vector2,
    omur: f32,
    max_omur: f32,
    boyut: f32,
    renk: Color,
    surtunme: f32,
    rotasyon: f32,
    rotasyon_hizi: f32,
    sekil: ParcacikSekli,
}

struct Yazi {
    poz: Vector2,
    metin: String,
    omur: f32,
    renk: Color,
    boyut: i32,
}

struct UcanYazi {
    poz: Vector2,
    metin: String,
    omur: f32,
    max_omur: f32,
    renk: Color,
    hiz_x: f32,
    hiz_y: f32,
    boyut: i32,
}

struct Kutu {
    poz: Vector2,
    omur: f32,
}

#[derive(Serialize, Deserialize)]
struct KayitVerisi {
    dalga: i32,
    para: i32,
    can: f32,
    level: i32,
    xp: f32,
    hasar_seviyesi: i32,
    hiz_seviyesi: i32,
    govde: [u8; 3],
    canta: [u8; 3],
    goz: [u8; 3],
    glow: [u8; 3],
    kill: i32,
    silahlar: [String; 3],
    #[serde(default)]
    fuzyon_seviyeleri: [i32; 3],
    #[serde(default = "varsayilan_mod")]
    oyun_modu: OyunModu,
}

fn varsayilan_mod() -> OyunModu {
    OyunModu::Klasik
}

// AABB kutu çarpışma çözümü: Karakter ve zombiler engellerin içine ASLA giremez, kenardan kayar
fn kutu_carpisma_coz(poz: &mut Vector2, yari_cap: f32, kutu: Rectangle) {
    let min_x = kutu.x - yari_cap;
    let max_x = kutu.x + kutu.width + yari_cap;
    let min_y = kutu.y - yari_cap;
    let max_y = kutu.y + kutu.height + yari_cap;

    if poz.x > min_x && poz.x < max_x && poz.y > min_y && poz.y < max_y {
        let sol_itme = (poz.x - min_x).abs();
        let sag_itme = (max_x - poz.x).abs();
        let ust_itme = (poz.y - min_y).abs();
        let alt_itme = (max_y - poz.y).abs();

        let en_kucuk = sol_itme.min(sag_itme).min(ust_itme).min(alt_itme);
        if (en_kucuk - sol_itme).abs() < 0.001 {
            poz.x = min_x;
        } else if (en_kucuk - sag_itme).abs() < 0.001 {
            poz.x = max_x;
        } else if (en_kucuk - ust_itme).abs() < 0.001 {
            poz.y = min_y;
        } else {
            poz.y = max_y;
        }
    }
}

fn engeller_carpisma_coz(poz: &mut Vector2, yari_cap: f32, engeller: &[Engel]) {
    for e in engeller {
        kutu_carpisma_coz(
            poz,
            yari_cap,
            Rectangle::new(e.poz.x, e.poz.y, e.genislik, e.yukseklik),
        );
    }
}

fn fuzyon_eslesmesi_bul(envanter: &[Silah; 3]) -> Option<(usize, usize)> {
    for i in 0..3 {
        if envanter[i].hasar <= 0 {
            continue;
        }
        for j in (i + 1)..3 {
            if envanter[j].hasar > 0
                && envanter[i].isim == envanter[j].isim
                && envanter[i].fuzyon_seviyesi == envanter[j].fuzyon_seviyesi
            {
                return Some((i, j));
            }
        }
    }
    None
}

fn demir_kivilcim_patlat(
    kivilcimlar: &mut Vec<Parcacik>,
    genislik: i32,
    yukseklik: i32,
    adet: usize,
    rng: &mut impl Rng,
) {
    let orta_y = yukseklik as f32 * 0.5;
    for _ in 0..adet {
        let sx = rng.gen_range(0.0..genislik as f32);
        let yukari_mi = rng.gen_bool(0.5);
        let vy = if yukari_mi {
            rng.gen_range(-480.0..-90.0)
        } else {
            rng.gen_range(90.0..480.0)
        };
        let renk = if rng.gen_bool(0.45) {
            NEON_SARI
        } else if rng.gen_bool(0.5) {
            NEON_TURUNCU
        } else {
            Color::WHITE
        };
        let omur = rng.gen_range(0.35..0.95);
        kivilcimlar.push(Parcacik {
            poz: Vector2::new(sx, orta_y),
            hiz: Vector2::new(rng.gen_range(-280.0..280.0), vy),
            omur,
            max_omur: omur,
            boyut: rng.gen_range(2.5..6.5),
            renk,
            surtunme: 0.99,
            rotasyon: rng.gen_range(0.0..360.0),
            rotasyon_hizi: rng.gen_range(-360.0..360.0),
            sekil: ParcacikSekli::Kivilcim,
        });
    }
}

fn ciz_demir_plakalar(
    d: &mut RaylibDrawHandle,
    genislik: i32,
    yukseklik: i32,
    kapanma_orani: f32,
    parlama: f32,
) {
    let t = kapanma_orani.clamp(0.0, 1.0);
    if t <= 0.001 {
        return;
    }

    let yari_h = yukseklik as f32 * 0.5;
    let plaka_h = yari_h * t;
    let ust_alt_kenar = plaka_h;
    let alt_ust_kenar = yukseklik as f32 - plaka_h;

    let plaka_ana = Color::new(14, 16, 24, 255);
    let plaka_serit = Color::new(26, 30, 44, 255);
    let percin_renk = Color::new(85, 95, 118, 255);

    d.draw_rectangle(0, 0, genislik, ust_alt_kenar as i32 + 1, plaka_ana);
    d.draw_rectangle(0, alt_ust_kenar as i32, genislik, plaka_h as i32 + 2, plaka_ana);

    let adim_x = 110;
    let mut x = 25;
    while x < genislik {
        if ust_alt_kenar > 24.0 {
            d.draw_rectangle(x, 0, 5, (ust_alt_kenar - 14.0) as i32, plaka_serit);
            d.draw_circle(x + 2, (ust_alt_kenar - 16.0) as i32, 3.8, percin_renk);
        }
        if plaka_h > 24.0 {
            d.draw_rectangle(x, (alt_ust_kenar + 14.0) as i32, 5, (plaka_h - 14.0) as i32, plaka_serit);
            d.draw_circle(x + 2, (alt_ust_kenar + 16.0) as i32, 3.8, percin_renk);
        }
        x += adim_x;
    }

    // Ortadaki kilit mekanizması dişleri
    let orta_x = genislik / 2;
    if ust_alt_kenar > 45.0 {
        d.draw_rectangle(orta_x - 90, (ust_alt_kenar - 32.0) as i32, 180, 32, Color::new(22, 26, 38, 255));
        d.draw_rectangle_lines(orta_x - 90, (ust_alt_kenar - 32.0) as i32, 180, 32, NIGHT_RED);
    }
    if plaka_h > 45.0 {
        d.draw_rectangle(orta_x - 90, alt_ust_kenar as i32, 180, 32, Color::new(22, 26, 38, 255));
        d.draw_rectangle_lines(orta_x - 90, alt_ust_kenar as i32, 180, 32, NIGHT_RED);
    }

    let cizgi_kalinlik = 4.0 + parlama * 5.0;
    let kenar_renk = if parlama > 0.1 { Color::WHITE } else { NEON_SARI };
    d.draw_line_ex(
        Vector2::new(0.0, ust_alt_kenar),
        Vector2::new(genislik as f32, ust_alt_kenar),
        cizgi_kalinlik,
        kenar_renk,
    );
    d.draw_line_ex(
        Vector2::new(0.0, ust_alt_kenar - 4.0),
        Vector2::new(genislik as f32, ust_alt_kenar - 4.0),
        2.0,
        NIGHT_RED,
    );

    d.draw_line_ex(
        Vector2::new(0.0, alt_ust_kenar),
        Vector2::new(genislik as f32, alt_ust_kenar),
        cizgi_kalinlik,
        kenar_renk,
    );
    d.draw_line_ex(
        Vector2::new(0.0, alt_ust_kenar + 4.0),
        Vector2::new(genislik as f32, alt_ust_kenar + 4.0),
        2.0,
        NIGHT_RED,
    );
}

fn ciz_intro_beyaz_glitch(
    d: &mut RaylibDrawHandle,
    genislik: i32,
    yukseklik: i32,
    t: f32,
    global_zaman: f32,
    rng: &mut impl Rng,
) {
    d.clear_background(Color::new(244, 246, 252, 255));

    let ust_yazi = "TDA_45 SUNAR";
    let ana_yazi = "NIGHT SURVIVOR REMASTER";
    let uw = d.measure_text(ust_yazi, 28);
    let aw = d.measure_text(ana_yazi, 54);

    if t < 1.15 {
        let gorunurluk = (t / 0.45).clamp(0.0, 1.0);
        let kayma = ((1.0 - gorunurluk) * 24.0) as i32;
        d.draw_text(
            ust_yazi,
            (genislik - uw) / 2,
            yukseklik / 2 - 65 + kayma,
            28,
            Color::new(25, 30, 45, (255.0 * gorunurluk) as u8),
        );
        d.draw_text(
            ana_yazi,
            (genislik - aw) / 2,
            yukseklik / 2 - 20 + kayma,
            54,
            NIGHT_RED.alpha(gorunurluk),
        );
        let cizgi_w = (aw as f32 * gorunurluk) as i32;
        d.draw_rectangle(
            (genislik - cizgi_w) / 2,
            yukseklik / 2 + 46,
            cizgi_w,
            4,
            NIGHT_RED.alpha(gorunurluk),
        );
    } else {
        let gl_oran = ((t - 1.15) / 0.70).clamp(0.0, 1.0);
        if rng.gen_bool(0.45) {
            d.clear_background(Color::new(14, 14, 20, 255));
        } else {
            d.clear_background(Color::new(235, 238, 245, 255));
        }

        let jitter_x = rng.gen_range(-34..34);
        let jitter_y = rng.gen_range(-16..16);
        d.draw_text(
            ana_yazi,
            (genislik - aw) / 2 + jitter_x - 8,
            yukseklik / 2 - 20 + jitter_y,
            54,
            NEON_MAVI,
        );
        d.draw_text(
            ana_yazi,
            (genislik - aw) / 2 - jitter_x + 8,
            yukseklik / 2 - 20 - jitter_y,
            54,
            NIGHT_RED,
        );

        for _ in 0..28 {
            let gy = rng.gen_range(0..yukseklik);
            let gh = rng.gen_range(4..34);
            let gx = rng.gen_range(-80..80);
            let col = match rng.gen_range(0..4) {
                0 => Color::BLACK,
                1 => NIGHT_RED,
                2 => NEON_MAVI,
                _ => Color::WHITE,
            };
            d.draw_rectangle(gx, gy, genislik, gh, col.alpha(0.85));
        }

        let err_x = genislik / 2 - 230 + rng.gen_range(-10..10);
        let err_y = yukseklik / 2 + 70 + rng.gen_range(-6..6);
        d.draw_rectangle(err_x, err_y, 460, 42, Color::BLACK);
        d.draw_rectangle_lines(err_x, err_y, 460, 42, NIGHT_RED);
        d.draw_text(
            &format!("ERR_BOOT_SYNC // 0x{:04X} [CRASH]", ((global_zaman * 9999.0) as u32) & 0xFFFF),
            err_x + 18,
            err_y + 11,
            20,
            if gl_oran > 0.5 { NEON_SARI } else { NIGHT_RED },
        );
    }
}

fn main() {
    let (mut rl, thread) = raylib::init()
        .size(1280, 720)
        .title("NIGHT SURVIVOR REMASTER — RUST EDITION")
        .msaa_4x()
        .vsync()
        .build();

    rl.set_exit_key(None);

    let (mut genislik, mut yukseklik) = unsafe {
        let monitor = ffi::GetCurrentMonitor();
        (ffi::GetMonitorWidth(monitor), ffi::GetMonitorHeight(monitor))
    };
    if genislik <= 0 || yukseklik <= 0 {
        genislik = 1280;
        yukseklik = 720;
    }

    rl.set_window_size(genislik, yukseklik);
    if !rl.is_window_fullscreen() {
        rl.toggle_fullscreen();
    }
    rl.set_target_fps(60);

    let mut ses = SesMotoru::yeni();
    let mut intro_video = IntroVideoOynatici::baslat(&mut rl, &thread, ses.muzik_ses);
    let player_texture: Option<Texture2D> = if Path::new("player.png").exists() {
        rl.load_texture(&thread, "player.png").ok()
    } else {
        None
    };

    let mut ayar_fps_goster = false;
    let ayar_sarsinti = true;
    let ayar_bol_kan = true;
    let ayar_yuksek_kalite = true;

    let mut dalga_gecis_sure: f32 = 0.0;
    let dalga_gecis_max: f32 = 2.8;
    let mut dalga_gecis_baslik = String::new();
    let mut dalga_gecis_alt = String::new();
    let mut dalga_gecis_renk = NEON_SARI;

    let mut durum = if intro_video.bitti {
        OyunDurumu::IntroBeyazGlitch
    } else {
        OyunDurumu::IntroVideo
    };
    let mut oyun_modu = OyunModu::Klasik;
    let mut intro_glitch_t: f32 = 0.0;
    let mut intro_bam_caldi = false;
    let mut intro_ilerleme: f32 = 0.0;
    let mut demir_gecis_t: f32 = 0.0;
    let mut demir_carpti = false;
    let mut harita_yukleme_ilerleme: f32 = 0.0;
    let mut bolunme_animasyonu: f32 = 0.0;
    let mut yuklemeden_oyuna = false;
    let mut market_sayfa: usize = 0;

    let mut p = Oyuncu::yeni(Vector2::new(0.0, 40.0));
    let mut kam = Camera2D {
        target: p.poz,
        offset: Vector2::new(genislik as f32 / 2.0, yukseklik as f32 / 2.0),
        rotation: 0.0,
        zoom: 1.0,
    };

    let mut zombiler: Vec<Zombi> = Vec::with_capacity(128);
    let mut asit_havuzlari: Vec<AsitHavuzu> = Vec::with_capacity(64);
    let mut mermiler: Vec<Mermi> = Vec::with_capacity(256);
    let mut partikuller: Vec<Parcacik> = Vec::with_capacity(2000);
    let mut intro_kivilcimlar: Vec<Parcacik> = Vec::with_capacity(256);
    let mut yazilar: Vec<Yazi> = Vec::with_capacity(32);
    let mut hasar_yazilari: Vec<UcanYazi> = Vec::with_capacity(64);
    let mut kutular: Vec<Kutu> = Vec::with_capacity(16);
    let mut kan_lekeleri: Vec<KanLekesi> = Vec::with_capacity(900);
    let mut yanik_izleri: Vec<YanikIzi> = Vec::with_capacity(128);
    let mut sok_dalgalari: Vec<SokDalgasi> = Vec::with_capacity(80);
    let mut kovanlar: Vec<Kovan> = Vec::with_capacity(160);
    let mut yildirimlar: Vec<YildirimArki> = Vec::with_capacity(60);
    let mut lazer_izleri: Vec<LazerIz> = Vec::with_capacity(48);
    let mut isik_sutunlari: Vec<IsikSutunu> = Vec::with_capacity(24);
    let mut ruzgar_cizgileri: Vec<RuzgarCizgisi> = Vec::with_capacity(48);
    let mut portallar: Vec<SpawnPortal> = Vec::with_capacity(32);
    let mut engeller: Vec<Engel> = Vec::with_capacity(40);
    let mut bombalar: Vec<Bomba> = Vec::with_capacity(16);

    let mut rng = rand::thread_rng();
    let mut lobi_parcaciklari: Vec<LobiParcacik> = (0..110)
        .map(|_| LobiParcacik {
            poz: Vector2::new(
                rng.gen_range(0.0..genislik as f32),
                rng.gen_range(0.0..yukseklik as f32),
            ),
            hiz: Vector2::new(rng.gen_range(-24.0..24.0), rng.gen_range(-85.0..-25.0)),
            boyut: rng.gen_range(2.0..6.0),
            renk: if rng.gen_bool(0.5) {
                NIGHT_RED
            } else if rng.gen_bool(0.5) {
                NEON_MAVI
            } else {
                NEON_SARI
            },
        })
        .collect();

    let market_silahlari = silah_listesi_olustur();
    let mut secilen_silah = Silah::bos();

    let mut dalga: i32 = 1;
    let mut dalga_aktif = false;
    let mut dogacak_zombi: i32 = 0;
    let mut spawn_timer: f32 = 0.0;
    let mut kabus_zamanlayici: f32 = 24.0;
    let mut sarsinti: f32 = 0.0;
    let mut global_zaman: f32 = 0.0;
    let mut toplam_oldurme: i32 = 0;
    let mut crosshair_scale: f32 = 1.0;

    let mut ekran_flas_renk = Color::WHITE;
    let mut ekran_flas_alfa: f32 = 0.0;
    let mut hitstop: f32 = 0.0;
    let mut kombo: i32 = 0;
    let mut kombo_sure: f32 = 0.0;
    let mut kombo_scale: f32 = 1.0;

    let kayit_dosyasi = kayit_yolu_al();

    while !rl.window_should_close() {
        let dt = rl.get_frame_time().min(0.05);
        global_zaman += dt;

        for lp in &mut lobi_parcaciklari {
            lp.poz += lp.hiz * dt;
            if lp.poz.y < -10.0 {
                lp.poz.y = yukseklik as f32 + 10.0;
                lp.poz.x = rng.gen_range(0.0..genislik as f32);
            }
            if lp.poz.x < -10.0 {
                lp.poz.x = genislik as f32 + 10.0;
            } else if lp.poz.x > genislik as f32 + 10.0 {
                lp.poz.x = -10.0;
            }
        }

        let mut ki = 0;
        while ki < intro_kivilcimlar.len() {
            let hiz = intro_kivilcimlar[ki].hiz;
            let rot_hizi = intro_kivilcimlar[ki].rotasyon_hizi;
            intro_kivilcimlar[ki].poz += hiz * dt;
            intro_kivilcimlar[ki].hiz.y += 450.0 * dt;
            intro_kivilcimlar[ki].hiz *= 0.985;
            intro_kivilcimlar[ki].omur -= dt;
            intro_kivilcimlar[ki].rotasyon += rot_hizi * dt;
            if intro_kivilcimlar[ki].omur <= 0.0 {
                intro_kivilcimlar.swap_remove(ki);
            } else {
                ki += 1;
            }
        }

        if ekran_flas_alfa > 0.0 {
            ekran_flas_alfa = (ekran_flas_alfa - dt * 2.5).max(0.0);
        }

        let boss_canli = zombiler.iter().any(|z| z.tip == ZombiTipi::Boss);
        let hedef_muzik = match durum {
            OyunDurumu::IntroVideo
            | OyunDurumu::IntroBeyazGlitch
            | OyunDurumu::IntroDemirKapanis => MuzikKategorisi::Yok,
            OyunDurumu::IntroYukleme
            | OyunDurumu::Lobi
            | OyunDurumu::OyunModlari
            | OyunDurumu::Rehber
            | OyunDurumu::Ozellestirme
            | OyunDurumu::Ayarlar => MuzikKategorisi::Lobi,
            OyunDurumu::Market | OyunDurumu::Fuzyon | OyunDurumu::SlotSecimi => MuzikKategorisi::Market,
            OyunDurumu::OyunBitti => MuzikKategorisi::Olum,
            OyunDurumu::HaritaHazirlaniyor
            | OyunDurumu::Oynuyor
            | OyunDurumu::Duraklatildi => {
                if boss_canli {
                    if dalga >= 10 || oyun_modu == OyunModu::BossHucumu {
                        MuzikKategorisi::MegaBoss
                    } else {
                        MuzikKategorisi::Boss
                    }
                } else if dalga_aktif {
                    MuzikKategorisi::Savas
                } else {
                    MuzikKategorisi::RaundBitis
                }
            }
        };
        ses.guncelle(dt, hedef_muzik);

        let mouse_ekran = rl.get_mouse_position();
        let mouse_dunya = rl.get_screen_to_world2D(mouse_ekran, kam);
        let pulse_slow = ((global_zaman * 2.0).sin() + 1.0) * 0.5;
        let mut durum_degisti = false;

        match durum {
            OyunDurumu::IntroVideo => {
                let video_bitti = intro_video.guncelle(dt);
                let gecildi = rl.is_key_pressed(KeyboardKey::KEY_SPACE)
                    || rl.is_key_pressed(KeyboardKey::KEY_ENTER)
                    || rl.is_key_pressed(KeyboardKey::KEY_ESCAPE)
                    || rl.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT);

                if video_bitti || gecildi {
                    intro_video.durdur();
                    intro_glitch_t = 0.0;
                    intro_bam_caldi = false;
                    durum = OyunDurumu::IntroBeyazGlitch;
                    durum_degisti = true;
                }
            }

            OyunDurumu::IntroBeyazGlitch => {
                intro_glitch_t += dt;
                if intro_glitch_t >= 1.15 && !intro_bam_caldi {
                    intro_bam_caldi = true;
                    ses.cal_patlama();
                }
                if intro_glitch_t >= 1.85 {
                    demir_gecis_t = 0.0;
                    demir_carpti = false;
                    durum = OyunDurumu::IntroDemirKapanis;
                    durum_degisti = true;
                }
            }

            OyunDurumu::IntroDemirKapanis => {
                demir_gecis_t += dt * 1.45;
                if demir_gecis_t >= 0.65 && !demir_carpti {
                    demir_carpti = true;
                    ses.cal_patlama();
                    ekran_flas_renk = NEON_SARI;
                    ekran_flas_alfa = 0.42;
                    demir_kivilcim_patlat(&mut intro_kivilcimlar, genislik, yukseklik, 190, &mut rng);
                }
                if demir_gecis_t >= 1.55 {
                    intro_ilerleme = 0.0;
                    durum = OyunDurumu::IntroYukleme;
                    durum_degisti = true;
                }
            }

            OyunDurumu::IntroYukleme => {
                intro_ilerleme = (intro_ilerleme + dt * 0.72).min(1.0);
                if rl.is_key_pressed(KeyboardKey::KEY_SPACE)
                    || rl.is_key_pressed(KeyboardKey::KEY_ENTER)
                {
                    intro_ilerleme = 1.0;
                }
                if intro_ilerleme >= 1.0 {
                    ses.cal_tik();
                    durum = OyunDurumu::Lobi;
                    durum_degisti = true;
                }
            }

            OyunDurumu::HaritaHazirlaniyor => {
                harita_yukleme_ilerleme += dt * 0.75;
                if harita_yukleme_ilerleme >= 1.0 {
                    harita_yukleme_ilerleme = 1.0;
                    harita_olustur(
                        &mut engeller,
                        &mut kan_lekeleri,
                        &mut yanik_izleri,
                        &mut asit_havuzlari,
                        &mut bombalar,
                        &mut sok_dalgalari,
                        &mut kovanlar,
                        &mut yildirimlar,
                        &mut lazer_izleri,
                        &mut isik_sutunlari,
                        &mut ruzgar_cizgileri,
                        &mut portallar,
                        &mut rng,
                    );
                    if yuklemeden_oyuna {
                        guvenli_yukle(
                            &kayit_dosyasi,
                            &mut p,
                            &mut dalga,
                            &mut toplam_oldurme,
                            &mut oyun_modu,
                            &market_silahlari,
                        );
                    }
                    mod_baslangic_uygula(&mut p, oyun_modu);
                    p.poz = Vector2::new(0.0, 50.0);
                    kam.target = p.poz;
                    bolunme_animasyonu = 0.01;
                    kombo = 0;
                    kombo_sure = 0.0;
                    kabus_zamanlayici = 24.0;
                    durum = OyunDurumu::Oynuyor;
                    durum_degisti = true;
                    dalga_aktif = oyun_modu == OyunModu::SonsuzKabus;
                    dalga_gecis_baslik = format!("DALGA {}", dalga);
                    dalga_gecis_alt = if dalga_aktif {
                        "SONSUZ KABUS BASLADI!".to_string()
                    } else {
                        "[B] MARKET   |   [V] FUZYON   |   [ENTER] DALGAYI BASLAT".to_string()
                    };
                    dalga_gecis_renk = oyun_modu.renk();
                    dalga_gecis_sure = dalga_gecis_max;
                    if dalga_aktif {
                        dogacak_zombi = 14;
                    }
                    isik_sutunu_ekle(&mut isik_sutunlari, p.poz, 95.0, oyun_modu.renk(), 0.95);
                    sok_dalgasi_ekle(&mut sok_dalgalari, p.poz, 360.0, 10.0, oyun_modu.renk(), 0.65);
                    ses.cal_levelup();
                }
            }

            OyunDurumu::Oynuyor => {
                if rl.is_key_pressed(KeyboardKey::KEY_ESCAPE) {
                    durum = OyunDurumu::Duraklatildi;
                    durum_degisti = true;
                } else if rl.is_key_pressed(KeyboardKey::KEY_B) {
                    durum = OyunDurumu::Market;
                    durum_degisti = true;
                    ses.cal_tik();
                } else if rl.is_key_pressed(KeyboardKey::KEY_V) {
                    durum = OyunDurumu::Fuzyon;
                    durum_degisti = true;
                    ses.cal_tik();
                }

                if !durum_degisti {
                    if bolunme_animasyonu > 0.0 && bolunme_animasyonu < 1.0 {
                        bolunme_animasyonu = (bolunme_animasyonu + dt * 2.4).min(1.0);
                    }

                    if hitstop > 0.0 {
                        hitstop = (hitstop - dt).max(0.0);
                    }
                    let sim_dt = if hitstop > 0.0 { dt * 0.12 } else { dt };

                    p.silah_tepmesi = lerp(p.silah_tepmesi, 0.0, dt * 16.0);
                    p.nefes_fazi += sim_dt * 3.2;
                    if p.namlu_parlama > 0.0 {
                        p.namlu_parlama = (p.namlu_parlama - dt).max(0.0);
                    }
                    if p.hasar_flas > 0.0 {
                        p.hasar_flas = (p.hasar_flas - dt * 4.5).max(0.0);
                    }
                    if p.yavaslama_sure > 0.0 {
                        p.yavaslama_sure = (p.yavaslama_sure - sim_dt).max(0.0);
                    }

                    if kombo_sure > 0.0 {
                        kombo_sure -= dt;
                        if kombo_sure <= 0.0 {
                            kombo = 0;
                        }
                    }
                    if kombo_scale > 1.0 {
                        kombo_scale = lerp(kombo_scale, 1.0, dt * 10.0);
                    }

                    for havuz in &mut asit_havuzlari {
                        havuz.omur -= sim_dt;
                        if p.poz.distance_to(havuz.poz) < havuz.yaricap + 16.0 {
                            p.can -= sim_dt * 11.0;
                            p.hasar_flas = (p.hasar_flas + sim_dt * 2.0).min(0.85);
                        }
                    }
                    asit_havuzlari.retain(|h| h.omur > 0.0);

                    if oyun_modu == OyunModu::ZehirliSavas {
                        let zehir_hasari = if dalga_aktif { 3.0 } else { 1.0 };
                        p.can -= sim_dt * zehir_hasari;
                    }

                    if (global_zaman % 0.08) < dt && ayar_yuksek_kalite {
                        let ofset = Vector2::new(
                            rng.gen_range(-950.0..950.0),
                            rng.gen_range(-650.0..650.0),
                        );
                        let ortam_renk = match oyun_modu {
                            OyunModu::ZehirliSavas => ZEHIR_YESILI.alpha(0.55),
                            OyunModu::KaosModu => NEON_TURUNCU.alpha(0.5),
                            OyunModu::BossHucumu => NEON_KIRMIZI.alpha(0.5),
                            OyunModu::TekAtis => NEON_SARI.alpha(0.45),
                            OyunModu::SonsuzKabus => NEON_MOR.alpha(0.55),
                            OyunModu::Klasik => NEON_MAVI.alpha(0.28),
                        };
                        partikuller.push(Parcacik {
                            poz: p.poz + ofset,
                            hiz: Vector2::new(rng.gen_range(-22.0..22.0), rng.gen_range(-45.0..-12.0)),
                            omur: 1.5,
                            max_omur: 1.5,
                            boyut: rng.gen_range(2.5..7.5),
                            renk: ortam_renk,
                            surtunme: 0.99,
                            rotasyon: rng.gen_range(0.0..360.0),
                            rotasyon_hizi: 35.0,
                            sekil: ParcacikSekli::Kare,
                        });
                    }

                    if rl.is_key_pressed(KeyboardKey::KEY_F5) {
                        guvenli_kaydet(&kayit_dosyasi, &p, dalga, toplam_oldurme, oyun_modu);
                        yazilar.push(Yazi {
                            poz: p.poz,
                            metin: "KAYDEDILDI".to_string(),
                            omur: 2.0,
                            renk: NEON_YESIL,
                            boyut: 30,
                        });
                    }

                    if ayar_sarsinti && sarsinti > 0.0 {
                        sarsinti = lerp(sarsinti, 0.0, dt * 6.5);
                    } else {
                        sarsinti = 0.0;
                    }
                    if crosshair_scale > 1.0 {
                        crosshair_scale = lerp(crosshair_scale, 1.0, dt * 10.0);
                    }

                    let hedef_kam = p.poz
                        + (mouse_ekran - Vector2::new(genislik as f32 / 2.0, yukseklik as f32 / 2.0)) * 0.3
                        + Vector2::new(
                            (rng.gen::<f32>() - 0.5) * sarsinti,
                            (rng.gen::<f32>() - 0.5) * sarsinti,
                        );
                    kam.target = kam.target.lerp(hedef_kam, 0.09);
                    kam.offset = Vector2::new(genislik as f32 / 2.0, yukseklik as f32 / 2.0);

                    for e in &mut engeller {
                        if p.poz.distance_to(e.poz) > 3000.0 {
                            let angle = rng.gen::<f32>() * std::f32::consts::TAU;
                            e.poz = p.poz + Vector2::new(angle.cos(), angle.sin()) * 2500.0;
                        }
                    }

                    let mut giris = Vector2::zero();
                    if rl.is_key_down(KeyboardKey::KEY_W) { giris.y -= 1.0; }
                    if rl.is_key_down(KeyboardKey::KEY_S) { giris.y += 1.0; }
                    if rl.is_key_down(KeyboardKey::KEY_A) { giris.x -= 1.0; }
                    if rl.is_key_down(KeyboardKey::KEY_D) { giris.x += 1.0; }

                    p.kosuyor = rl.is_key_down(KeyboardKey::KEY_LEFT_SHIFT) && p.stamina > 0.0 && giris.length() > 0.0;
                    let mod_hiz_ek = if oyun_modu == OyunModu::TekAtis || oyun_modu == OyunModu::KaosModu {
                        1.5
                    } else {
                        0.0
                    };
                    let mut anlik_hiz = p.hiz + mod_hiz_ek + (p.hiz_seviyesi as f32 * 0.45);
                    if p.yavaslama_sure > 0.0 {
                        anlik_hiz *= 0.65;
                    }

                    if p.kosuyor {
                        anlik_hiz *= 1.58;
                        p.stamina -= sim_dt * 22.0;
                        p.stamina_regen_cd = 0.85;
                        if (global_zaman % 0.05) < dt && ayar_yuksek_kalite {
                            let yon_n = giris.normalized();
                            partikuller.push(Parcacik {
                                poz: p.poz + (yon_n * -24.0),
                                boyut: rng.gen_range(7.0..15.0),
                                renk: p.glow_rengi.alpha(0.55),
                                omur: 0.36,
                                max_omur: 0.36,
                                hiz: yon_n * -75.0,
                                surtunme: 0.88,
                                rotasyon: rng.gen_range(0.0..360.0),
                                rotasyon_hizi: 200.0,
                                sekil: ParcacikSekli::Duman,
                            });
                            let yan_n = Vector2::new(-yon_n.y, yon_n.x);
                            ruzgar_cizgileri.push(RuzgarCizgisi {
                                poz: p.poz + yan_n * rng.gen_range(-34.0..34.0) - yon_n * 18.0,
                                yon: -yon_n,
                                uzunluk: rng.gen_range(40.0..85.0),
                                renk: p.glow_rengi,
                                omur: 0.22,
                                max_omur: 0.22,
                            });
                        }
                    } else if p.stamina_regen_cd > 0.0 {
                        p.stamina_regen_cd -= sim_dt;
                    } else if p.stamina < p.max_stamina {
                        p.stamina += sim_dt * 30.0;
                    }

                    if giris.length() > 0.0 {
                        let yon_norm = giris.normalized();
                        let hiz_carpani = if p.ulti_aktif { 1.32 } else { 1.0 };
                        let hareket = yon_norm * (anlik_hiz * hiz_carpani * (sim_dt * 60.0));
                        p.poz += hareket;
                        p.yurume_fazi += sim_dt * if p.kosuyor { 17.0 } else { 11.0 };

                        engeller_carpisma_coz(&mut p.poz, 24.0, &engeller);

                        p.adim_sayaci -= sim_dt;
                        if p.adim_sayaci <= 0.0 {
                            ses.cal_yurume();
                            p.adim_sayaci = if p.kosuyor { 0.3 } else { 0.5 };
                        }
                    } else {
                        p.yurume_fazi += sim_dt * 2.0;
                        engeller_carpisma_coz(&mut p.poz, 24.0, &engeller);
                    }

                    let cd_carpani = if oyun_modu == OyunModu::KaosModu { 0.55 } else { 1.0 };

                    // DASH
                    if p.dash_cd > 0.0 { p.dash_cd -= sim_dt; }
                    if rl.is_key_pressed(KeyboardKey::KEY_SPACE) && p.dash_cd <= 0.0 && giris.length() > 0.0 {
                        let eski_dash_poz = p.poz;
                        let yon_norm = giris.normalized();
                        let adimlar = 14;
                        let adim_mesafe = 380.0 / adimlar as f32;
                        for _ in 0..adimlar {
                            p.poz += yon_norm * adim_mesafe;
                            engeller_carpisma_coz(&mut p.poz, 24.0, &engeller);
                        }
                        p.dash_cd = 1.0 * cd_carpani;

                        sok_dalgasi_ekle(&mut sok_dalgalari, eski_dash_poz, 150.0, 6.0, NEON_MAVI, 0.35);
                        sok_dalgasi_ekle(&mut sok_dalgalari, p.poz, 230.0, 8.0, NEON_MAVI, 0.45);
                        yildirim_olustur(eski_dash_poz, p.poz, NEON_MAVI, 5.0, &mut yildirimlar, &mut rng);
                        lazer_iz_ekle(&mut lazer_izleri, eski_dash_poz, p.poz, NEON_MAVI, 14.0, 0.32);
                        efekt_patlamasi(p.poz, NEON_MAVI, 36, &mut partikuller, &mut rng);
                        sarsinti = 16.0;
                        ekran_flas_renk = NEON_MAVI;
                        ekran_flas_alfa = 0.18;
                    }

                    if rl.is_key_pressed(KeyboardKey::KEY_ONE) { p.aktif_slot = 0; slot_degisim_efekti(&p, &mut yazilar); ses.cal_tik(); }
                    if rl.is_key_pressed(KeyboardKey::KEY_TWO) { p.aktif_slot = 1; slot_degisim_efekti(&p, &mut yazilar); ses.cal_tik(); }
                    if rl.is_key_pressed(KeyboardKey::KEY_THREE) { p.aktif_slot = 2; slot_degisim_efekti(&p, &mut yazilar); ses.cal_tik(); }

                    // HAVA SALDIRISI
                    if p.hava_saldirisi_cd > 0.0 { p.hava_saldirisi_cd -= sim_dt; }
                    if rl.is_key_pressed(KeyboardKey::KEY_E) && p.hava_saldirisi_cd <= 0.0 {
                        p.hava_saldirisi_cd = 14.0 * cd_carpani;
                        sok_dalgasi_ekle(&mut sok_dalgalari, mouse_dunya, 340.0, 8.0, NEON_TURUNCU, 0.65);
                        isik_sutunu_ekle(&mut isik_sutunlari, mouse_dunya, 140.0, NEON_TURUNCU, 0.8);
                        for i in 0..18 {
                            mermiler.push(Mermi {
                                poz: mouse_dunya + Vector2::new(rng.gen_range(-290.0..290.0), rng.gen_range(-290.0..290.0)),
                                baslangic_poz: mouse_dunya,
                                yon: Vector2::new(0.0, 1.0),
                                hiz: 0.0,
                                hasar: 340,
                                renk: NEON_TURUNCU,
                                omur: 0.4 + (i as f32 * 0.08),
                                kritik: false,
                                patlayici: true,
                                ozel: MermiOzel::Patlayici,
                                aktif: true,
                                kuyruk: [Vector2::zero(); 12],
                                kuyruk_len: 0,
                            });
                        }
                        yazilar.push(Yazi {
                            poz: p.poz,
                            metin: "HAVA SALDIRISI!".to_string(),
                            omur: 2.0,
                            renk: NEON_TURUNCU,
                            boyut: 38,
                        });
                    }

                    // OVERDRIVE / ULTI MODU
                    if p.ulti_aktif {
                        p.ulti_enerji -= sim_dt * 14.0;
                        if p.ulti_enerji <= 0.0 {
                            p.ulti_aktif = false;
                        }
                        if (global_zaman % 0.04) < dt && ayar_yuksek_kalite {
                            partikuller.push(Parcacik {
                                poz: p.poz + Vector2::new(rng.gen_range(-38.0..38.0), rng.gen_range(-38.0..38.0)),
                                hiz: Vector2::new(rng.gen_range(-95.0..95.0), rng.gen_range(-95.0..95.0)),
                                omur: 0.45,
                                max_omur: 0.45,
                                boyut: rng.gen_range(8.0..17.0),
                                renk: NEON_SARI,
                                surtunme: 0.9,
                                rotasyon: rng.gen_range(0.0..360.0),
                                rotasyon_hizi: 260.0,
                                sekil: ParcacikSekli::Kivilcim,
                            });
                        }
                        if (global_zaman % 0.12) < dt {
                            let aci = rng.gen::<f32>() * std::f32::consts::TAU;
                            let hedef = p.poz + Vector2::new(aci.cos(), aci.sin()) * rng.gen_range(75.0..145.0);
                            yildirim_olustur(p.poz, hedef, NEON_SARI, 3.0, &mut yildirimlar, &mut rng);
                        }
                    } else if rl.is_key_pressed(KeyboardKey::KEY_F) && p.ulti_enerji >= 100.0 {
                        p.ulti_aktif = true;
                        isik_sutunu_ekle(&mut isik_sutunlari, p.poz, 160.0, NEON_SARI, 1.1);
                        patlama_bam_gum(
                            p.poz,
                            NEON_SARI,
                            NEON_TURUNCU,
                            95,
                            400.0,
                            &mut partikuller,
                            &mut sok_dalgalari,
                            &mut yanik_izleri,
                            &mut ekran_flas_renk,
                            &mut ekran_flas_alfa,
                            &mut sarsinti,
                            &mut rng,
                        );
                        hitstop = 0.035;
                        yazilar.push(Yazi {
                            poz: p.poz,
                            metin: "MOD: YOK EDICI!".to_string(),
                            omur: 2.2,
                            renk: NEON_SARI,
                            boyut: 44,
                        });
                        ses.cal_levelup();
                    }

                    // EL BOMBASI
                    if p.bomba_cd > 0.0 { p.bomba_cd -= sim_dt; }
                    if rl.is_key_pressed(KeyboardKey::KEY_G) && p.bomba_cd <= 0.0 {
                        p.bomba_cd = 9.0 * cd_carpani;
                        bombalar.push(Bomba {
                            poz: p.poz,
                            hedef: mouse_dunya,
                            zamanlayici: 3.5,
                            aktif: true,
                        });
                        yazilar.push(Yazi {
                            poz: p.poz,
                            metin: "BOMBA BIRAKILDI (3.5s)".to_string(),
                            omur: 2.0,
                            renk: Color::WHITE,
                            boyut: 22,
                        });
                    }

                    for bomb in &mut bombalar {
                        bomb.poz = bomb.poz.lerp(bomb.hedef, sim_dt * 5.0);
                        bomb.zamanlayici -= sim_dt;
                        if bomb.zamanlayici <= 0.0 {
                            bomb.aktif = false;
                            ses.cal_patlama();
                            isik_sutunu_ekle(&mut isik_sutunlari, bomb.poz, 130.0, NEON_TURUNCU, 0.7);
                            patlama_bam_gum(
                                bomb.poz,
                                NEON_TURUNCU,
                                NEON_KIRMIZI,
                                180,
                                450.0,
                                &mut partikuller,
                                &mut sok_dalgalari,
                                &mut yanik_izleri,
                                &mut ekran_flas_renk,
                                &mut ekran_flas_alfa,
                                &mut sarsinti,
                                &mut rng,
                            );
                            hitstop = 0.038;

                            for z in &mut zombiler {
                                if z.poz.distance_to(bomb.poz) < 420.0 {
                                    z.can -= 1100.0;
                                    z.vurulma_efekti = 0.16;
                                    yildirim_olustur(bomb.poz, z.poz, NEON_TURUNCU, 3.2, &mut yildirimlar, &mut rng);
                                    hasar_yazilari.push(UcanYazi {
                                        poz: z.poz,
                                        metin: "1100!".to_string(),
                                        omur: 1.1,
                                        max_omur: 1.1,
                                        renk: NEON_TURUNCU,
                                        hiz_x: rng.gen_range(-1.2..1.2),
                                        hiz_y: 4.5,
                                        boyut: 44,
                                    });
                                    if z.can <= 0.0 {
                                        let odul_carpani = if oyun_modu == OyunModu::KaosModu { 2 } else { 1 };
                                        p.para += 25 * odul_carpani;
                                        toplam_oldurme += 1;
                                        kombo_arttir(&mut kombo, &mut kombo_sure, &mut kombo_scale, z.poz, &mut sok_dalgalari, &mut yazilar);
                                        if oyun_modu == OyunModu::ZehirliSavas {
                                            p.can = (p.can + 10.0).min(p.max_can);
                                        }
                                        kan_lekeleri.push(KanLekesi {
                                            poz: z.poz,
                                            boyut: z.boyut_base * 2.2,
                                            renk: KAN_RENGI,
                                        });
                                    }
                                }
                            }
                        }
                    }
                    bombalar.retain(|b| b.aktif);

                    // GERÇEKÇİ ATEŞ ETME & NAMLU PARTİKÜLLERİ
                    if p.atis_zaman > 0.0 { p.atis_zaman -= sim_dt; }
                    if p.ulti_aktif { p.atis_zaman -= sim_dt * 0.45; }

                    let eldeki = &p.envanter[p.aktif_slot];
                    let ates = eldeki.hasar > 0
                        && if eldeki.otomatik {
                            rl.is_mouse_button_down(MouseButton::MOUSE_BUTTON_LEFT)
                        } else {
                            rl.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT)
                        };

                    if ates && p.atis_zaman <= 0.0 {
                        let eldeki_hasar = eldeki.hasar;
                        let eldeki_atis_hizi = eldeki.atis_hizi;
                        let eldeki_mermi_sayisi = eldeki.mermi_sayisi;
                        let eldeki_dagilma = eldeki.dagilma;
                        let eldeki_mermi_rengi = eldeki.mermi_rengi;
                        let eldeki_ozel = eldeki.ozel;

                        let fark = mouse_dunya - p.poz;
                        let ana_yon = if fark.length() > 0.001 {
                            fark.normalized()
                        } else {
                            Vector2::new(1.0, 0.0)
                        };
                        let yan_yon = Vector2::new(-ana_yon.y, ana_yon.x);
                        let namlu_ucu = p.poz + ana_yon * 60.0 + yan_yon * 12.0;

                        let mod_hasar_carpani = if oyun_modu == OyunModu::TekAtis { 6 } else { 1 };
                        let kritik_sans = if oyun_modu == OyunModu::KaosModu { 42 } else { 22 };

                        for _ in 0..eldeki_mermi_sayisi {
                            let sapma = (rng.gen::<f32>() - 0.5) * eldeki_dagilma * 50.0;
                            let mermi_yon = donder(ana_yon, sapma);
                            mermiler.push(Mermi {
                                poz: namlu_ucu,
                                baslangic_poz: namlu_ucu,
                                yon: mermi_yon,
                                hiz: if eldeki_ozel == MermiOzel::Delici { 68.0 } else { 52.0 },
                                hasar: (eldeki_hasar + (p.hasar_seviyesi * 8)) * mod_hasar_carpani,
                                renk: eldeki_mermi_rengi,
                                omur: if eldeki_ozel == MermiOzel::Alev { 0.52 } else { 1.5 },
                                kritik: rng.gen_range(0..100) < kritik_sans,
                                patlayici: false,
                                ozel: eldeki_ozel,
                                aktif: true,
                                kuyruk: [namlu_ucu; 12],
                                kuyruk_len: 1,
                            });
                        }

                        kovanlar.push(Kovan {
                            poz: p.poz + ana_yon * 22.0 + yan_yon * 15.0,
                            hiz: yan_yon * rng.gen_range(110.0..195.0) - ana_yon * rng.gen_range(25.0..85.0),
                            rotasyon: rng.gen_range(0.0..360.0),
                            rotasyon_hizi: rng.gen_range(-820.0..820.0),
                            omur: 2.4,
                        });

                        gercekci_namlu_efekti(
                            namlu_ucu,
                            ana_yon,
                            eldeki_mermi_rengi,
                            eldeki_mermi_sayisi,
                            &mut partikuller,
                            &mut rng,
                        );
                        sok_dalgasi_ekle(&mut sok_dalgalari, namlu_ucu, 48.0, 2.8, eldeki_mermi_rengi, 0.14);

                        p.silah_tepmesi = (p.silah_tepmesi + 14.0).min(21.0);
                        p.namlu_parlama = 0.075;
                        ses.cal_ates();
                        p.atis_zaman = eldeki_atis_hizi;
                        kam.target -= ana_yon * 13.0;
                        sarsinti = (sarsinti + 6.5).min(22.0);
                        crosshair_scale = 1.75;
                    }

                    // DALGA BAŞLATMA & SONSUZ KABUS AKIŞI
                    if oyun_modu == OyunModu::SonsuzKabus {
                        dalga_aktif = true;
                        kabus_zamanlayici -= sim_dt;
                        if kabus_zamanlayici <= 0.0 {
                            dalga += 1;
                            kabus_zamanlayici = 24.0;
                            dogacak_zombi += 12 + (dalga * 5);
                            p.para += 250;
                            sok_dalgasi_ekle(&mut sok_dalgalari, p.poz, 420.0, 10.0, NEON_MOR, 0.65);
                            isik_sutunu_ekle(&mut isik_sutunlari, p.poz, 110.0, NEON_MOR, 0.85);
                            dalga_gecis_baslik = format!("KABUS DALGA {}", dalga);
                            dalga_gecis_alt = "SURU GUCLENDI - HAYATTA KAL!".to_string();
                            dalga_gecis_renk = NEON_MOR;
                            dalga_gecis_sure = dalga_gecis_max;
                        }
                    } else if !dalga_aktif && rl.is_key_pressed(KeyboardKey::KEY_ENTER) {
                        dalga_aktif = true;
                        dogacak_zombi = match oyun_modu {
                            OyunModu::BossHucumu => 3 + (dalga / 2),
                            OyunModu::KaosModu => 18 + (dalga * 7),
                            _ => 10 + (dalga * 5),
                        };
                        sok_dalgasi_ekle(&mut sok_dalgalari, p.poz, 360.0, 8.0, NEON_KIRMIZI, 0.55);
                        isik_sutunu_ekle(&mut isik_sutunlari, p.poz, 100.0, NEON_KIRMIZI, 0.75);
                        dalga_gecis_baslik = format!("DALGA {} BASLADI", dalga);
                        dalga_gecis_alt = "[B] MARKET   |   [V] FUZYON   |   HAYATTA KAL!".to_string();
                        dalga_gecis_renk = NEON_KIRMIZI;
                        dalga_gecis_sure = dalga_gecis_max;
                        yazilar.push(Yazi {
                            poz: p.poz - Vector2::new(80.0, 60.0),
                            metin: format!("DALGA {} BASLADI!", dalga),
                            omur: 2.0,
                            renk: NEON_SARI,
                            boyut: 42,
                        });
                    }

                    if dalga_aktif {
                        if dogacak_zombi > 0 {
                            spawn_timer -= sim_dt;
                            if spawn_timer <= 0.0 {
                                let mut sp;
                                loop {
                                    let aci = rng.gen::<f32>() * std::f32::consts::TAU;
                                    sp = p.poz + Vector2::new(aci.cos(), aci.sin()) * 1450.0;
                                    if sp.distance_to(Vector2::zero()) >= 650.0 {
                                        break;
                                    }
                                }

                                let mut tip = ZombiTipi::Normal;
                                let mut can = 50.0 + (dalga as f32 * 18.0);
                                let mut hiz = rng.gen_range(4.2..6.8);
                                let mut boyut = 22.0;
                                let mut renk = NEON_KIRMIZI;
                                let r = rng.gen_range(0..100);

                                if oyun_modu == OyunModu::BossHucumu {
                                    if dogacak_zombi == 1 {
                                        tip = ZombiTipi::Boss;
                                        can *= 32.0;
                                        hiz = 3.4;
                                        boyut = 85.0;
                                        renk = NEON_YESIL;
                                        isik_sutunu_ekle(&mut isik_sutunlari, sp, 160.0, NEON_YESIL, 1.1);
                                        sok_dalgasi_ekle(&mut sok_dalgalari, sp, 520.0, 12.0, NEON_YESIL, 0.9);
                                        ekran_flas_renk = NEON_YESIL;
                                        ekran_flas_alfa = 0.25;
                                        sarsinti = 45.0;
                                    } else {
                                        tip = ZombiTipi::Mutant;
                                        can *= 9.0;
                                        hiz = 4.2;
                                        boyut = 55.0;
                                        renk = NEON_TURUNCU;
                                    }
                                } else if dalga % 5 == 0 && dogacak_zombi == 1 {
                                    tip = ZombiTipi::Boss;
                                    can *= 42.0;
                                    hiz = 3.2;
                                    boyut = 85.0;
                                    renk = NEON_YESIL;
                                    isik_sutunu_ekle(&mut isik_sutunlari, sp, 160.0, NEON_YESIL, 1.1);
                                    sok_dalgasi_ekle(&mut sok_dalgalari, sp, 520.0, 12.0, NEON_YESIL, 0.9);
                                    ekran_flas_renk = NEON_YESIL;
                                    ekran_flas_alfa = 0.25;
                                    sarsinti = 50.0;
                                } else if (dalga >= 2 || oyun_modu == OyunModu::KaosModu) && r < 20 {
                                    tip = ZombiTipi::Kosucu;
                                    hiz = 10.8;
                                    renk = NEON_MOR;
                                    boyut = 18.0;
                                    can *= 0.75;
                                } else if (dalga >= 2 || oyun_modu == OyunModu::ZehirliSavas) && r >= 20 && r < 31 {
                                    tip = ZombiTipi::Zehirli;
                                    hiz = 4.8;
                                    renk = ZEHIR_YESILI;
                                    boyut = 24.0;
                                    can *= 1.25;
                                } else if (dalga >= 3 || oyun_modu == OyunModu::KaosModu) && r >= 31 && r < 41 {
                                    tip = ZombiTipi::Buzul;
                                    hiz = 4.6;
                                    renk = NEON_BUZ;
                                    boyut = 25.0;
                                    can *= 1.35;
                                } else if dalga >= 3 && r >= 41 && r < 50 {
                                    tip = ZombiTipi::Sifaci;
                                    hiz = 4.3;
                                    renk = NEON_YESIL;
                                    boyut = 24.0;
                                    can *= 1.3;
                                } else if (dalga >= 3 || oyun_modu == OyunModu::KaosModu) && r > 82 {
                                    tip = ZombiTipi::Tank;
                                    hiz = 2.6;
                                    renk = Color::new(150, 50, 50, 255);
                                    boyut = 38.0;
                                    can *= 6.5;
                                } else if dalga >= 4 && r > 50 && r < 60 {
                                    tip = ZombiTipi::Hayalet;
                                    hiz = 6.2;
                                    renk = Color::new(200, 200, 255, 110);
                                    boyut = 22.0;
                                    can *= 0.95;
                                } else if (dalga >= 5 || oyun_modu == OyunModu::KaosModu) && r > 91 {
                                    tip = ZombiTipi::Kamikaze;
                                    hiz = 9.0;
                                    renk = NEON_TURUNCU;
                                    boyut = 20.0;
                                    can *= 0.55;
                                } else if dalga >= 8 && r == 65 {
                                    tip = ZombiTipi::Mutant;
                                    hiz = 3.8;
                                    renk = NEON_YESIL;
                                    boyut = 62.0;
                                    can *= 13.0;
                                }

                                portallar.push(SpawnPortal {
                                    poz: sp,
                                    yaricap: boyut * 2.4,
                                    renk,
                                    omur: 0.8,
                                    max_omur: 0.8,
                                });

                                zombiler.push(Zombi {
                                    poz: sp,
                                    can,
                                    max_can: can,
                                    hiz,
                                    boyut_base: boyut,
                                    renk,
                                    vurulma_efekti: 0.0,
                                    anim_fazi: rng.gen_range(0.0..std::f32::consts::TAU),
                                    tip,
                                    trail: [sp; 10],
                                    trail_len: 1,
                                    yavaslama_sure: 0.0,
                                    ozel_cd: rng.gen_range(0.7..2.0),
                                });
                                ses.cal_zombi();
                                dogacak_zombi -= 1;
                                let temel_spawn = (0.65 - (dalga as f32 * 0.035)).max(0.08);
                                spawn_timer = if oyun_modu == OyunModu::KaosModu {
                                    temel_spawn * 0.65
                                } else {
                                    temel_spawn
                                };
                            }
                        } else if zombiler.is_empty() && oyun_modu != OyunModu::SonsuzKabus {
                            dalga_aktif = false;
                            dalga += 1;
                            let dalga_odul = if oyun_modu == OyunModu::BossHucumu {
                                900
                            } else if oyun_modu == OyunModu::KaosModu {
                                650
                            } else {
                                400
                            };
                            p.para += dalga_odul;
                            p.can = (p.can + 30.0).min(p.max_can);
                            guvenli_kaydet(&kayit_dosyasi, &p, dalga, toplam_oldurme, oyun_modu);
                            sok_dalgasi_ekle(&mut sok_dalgalari, p.poz, 520.0, 10.0, NEON_YESIL, 0.75);
                            isik_sutunu_ekle(&mut isik_sutunlari, p.poz, 120.0, NEON_YESIL, 0.9);
                            ekran_flas_renk = NEON_YESIL;
                            ekran_flas_alfa = 0.22;
                            dalga_gecis_baslik = format!("DALGA {} TEMIZLENDI!", dalga - 1);
                            dalga_gecis_alt = format!("+{} TL  |  +30 CAN  |  [ENTER] YENI DALGA", dalga_odul);
                            dalga_gecis_renk = NEON_YESIL;
                            dalga_gecis_sure = dalga_gecis_max;
                            kutular.push(Kutu {
                                poz: p.poz + Vector2::new(rng.gen_range(-350.0..350.0), rng.gen_range(-350.0..350.0)),
                                omur: 120.0,
                            });
                            ses.cal_levelup();
                        }
                    }

                    // MERMİLER & ÖZEL SİLAH EFEKTLERİ
                    let mut zincir_hedefler: Vec<(Vector2, i32, Color)> = Vec::new();
                    let mut patlama_noktalari: Vec<(Vector2, i32, Color)> = Vec::new();

                    for b in &mut mermiler {
                        if b.patlayici {
                            b.omur -= sim_dt;
                            if b.omur <= 0.0 {
                                b.aktif = false;
                                ses.cal_patlama();
                                patlama_bam_gum(
                                    b.poz,
                                    NEON_TURUNCU,
                                    NEON_SARI,
                                    75,
                                    310.0,
                                    &mut partikuller,
                                    &mut sok_dalgalari,
                                    &mut yanik_izleri,
                                    &mut ekran_flas_renk,
                                    &mut ekran_flas_alfa,
                                    &mut sarsinti,
                                    &mut rng,
                                );
                                for z in &mut zombiler {
                                    if z.poz.distance_to(b.poz) < 290.0 {
                                        z.can -= b.hasar as f32;
                                        z.vurulma_efekti = 0.14;
                                        hasar_yazilari.push(UcanYazi {
                                            poz: z.poz,
                                            metin: b.hasar.to_string(),
                                            omur: 1.0,
                                            max_omur: 1.0,
                                            renk: NEON_TURUNCU,
                                            hiz_x: rng.gen_range(-1.0..1.0),
                                            hiz_y: 2.8,
                                            boyut: 30,
                                        });
                                    }
                                }
                            }
                            continue;
                        }

                        b.poz += b.yon * (b.hiz * (sim_dt * 60.0));
                        b.omur -= sim_dt;
                        if b.kuyruk_len < 12 {
                            b.kuyruk[b.kuyruk_len] = b.poz;
                            b.kuyruk_len += 1;
                        } else {
                            b.kuyruk.copy_within(1..12, 0);
                            b.kuyruk[11] = b.poz;
                        }

                        if ayar_yuksek_kalite && rng.gen_bool(0.35) {
                            partikuller.push(Parcacik {
                                poz: b.poz,
                                hiz: Vector2::new(rng.gen_range(-1.8..1.8), rng.gen_range(-1.8..1.8)),
                                omur: 0.16,
                                max_omur: 0.16,
                                boyut: if b.ozel == MermiOzel::Alev { rng.gen_range(9.0..16.0) } else { rng.gen_range(2.5..5.0) },
                                renk: if b.ozel == MermiOzel::Alev {
                                    if rng.gen_bool(0.5) { NEON_TURUNCU } else { NEON_SARI }
                                } else if b.ozel == MermiOzel::Buzul {
                                    NEON_BUZ.alpha(0.75)
                                } else {
                                    Color::new(190, 200, 215, 70)
                                },
                                surtunme: 0.90,
                                rotasyon: rng.gen_range(0.0..360.0),
                                rotasyon_hizi: 140.0,
                                sekil: ParcacikSekli::Duman,
                            });
                        }

                        // Engellere mermi çarpması
                        let mut engele_carpti = false;
                        for e in &engeller {
                            if Rectangle::new(e.poz.x, e.poz.y, e.genislik, e.yukseklik).check_collision_point_rec(b.poz) {
                                engele_carpti = true;
                                break;
                            }
                        }

                        if engele_carpti {
                            b.aktif = false;
                            if b.ozel == MermiOzel::Delici {
                                lazer_iz_ekle(&mut lazer_izleri, b.baslangic_poz, b.poz, b.renk, 8.0, 0.28);
                            }
                            if b.ozel == MermiOzel::Patlayici {
                                patlama_noktalari.push((b.poz, b.hasar, b.renk));
                            }
                            efekt_patlamasi(b.poz, NEON_SARI, 10, &mut partikuller, &mut rng);
                            efekt_patlamasi(b.poz, Color::new(150, 155, 165, 160), 6, &mut partikuller, &mut rng);
                            sok_dalgasi_ekle(&mut sok_dalgalari, b.poz, 38.0, 2.5, b.renk, 0.16);
                            continue;
                        }

                        for z in &mut zombiler {
                            let hit_r = z.boyut_base + 18.0;
                            let dx = b.poz.x - z.poz.x;
                            let dy = b.poz.y - z.poz.y;
                            if z.can > 0.0 && (dx * dx + dy * dy) < (hit_r * hit_r) {
                                let hasar = if b.kritik { b.hasar * 2 } else { b.hasar };
                                z.can -= hasar as f32;
                                z.vurulma_efekti = 0.14;

                                if b.ozel != MermiOzel::Delici {
                                    b.omur = 0.0;
                                } else {
                                    lazer_iz_ekle(&mut lazer_izleri, b.baslangic_poz, z.poz, b.renk, 7.0, 0.24);
                                }

                                if b.ozel == MermiOzel::Patlayici {
                                    patlama_noktalari.push((b.poz, hasar, b.renk));
                                    b.omur = 0.0;
                                } else if b.ozel == MermiOzel::Yildirim {
                                    zincir_hedefler.push((z.poz, hasar / 2, b.renk));
                                } else if b.ozel == MermiOzel::Buzul {
                                    z.yavaslama_sure = 3.2;
                                    efekt_patlamasi(z.poz, NEON_BUZ, 18, &mut partikuller, &mut rng);
                                    sok_dalgasi_ekle(&mut sok_dalgalari, z.poz, z.boyut_base * 2.8, 4.0, NEON_BUZ, 0.26);
                                }

                                let itme_gucu = if z.tip == ZombiTipi::Boss || z.tip == ZombiTipi::Tank {
                                    4.0
                                } else {
                                    16.0
                                };
                                z.poz += b.yon * itme_gucu;

                                efekt_patlamasi(b.poz, b.renk, if b.kritik { 22 } else { 12 }, &mut partikuller, &mut rng);
                                sarsinti = (sarsinti + if b.kritik { 5.0 } else { 2.0 }).min(22.0);

                                if b.kritik {
                                    sok_dalgasi_ekle(&mut sok_dalgalari, z.poz, 92.0, 4.5, NEON_SARI, 0.25);
                                    yildirim_olustur(
                                        b.poz,
                                        z.poz + Vector2::new(rng.gen_range(-32.0..32.0), rng.gen_range(-32.0..32.0)),
                                        NEON_SARI,
                                        3.2,
                                        &mut yildirimlar,
                                        &mut rng,
                                    );
                                }

                                hasar_yazilari.push(UcanYazi {
                                    poz: z.poz,
                                    metin: if b.kritik {
                                        format!("{}!", hasar)
                                    } else {
                                        hasar.to_string()
                                    },
                                    omur: 0.85,
                                    max_omur: 0.85,
                                    renk: if b.ozel == MermiOzel::Buzul {
                                        NEON_BUZ
                                    } else if b.kritik {
                                        NEON_SARI
                                    } else {
                                        Color::WHITE
                                    },
                                    hiz_x: rng.gen_range(-1.4..1.4),
                                    hiz_y: 4.0,
                                    boyut: if b.kritik { 42 } else { 23 },
                                });

                                if ayar_bol_kan {
                                    if kan_lekeleri.len() >= 900 {
                                        kan_lekeleri.swap_remove(rng.gen_range(0..kan_lekeleri.len()));
                                    }
                                    kan_lekeleri.push(KanLekesi {
                                        poz: z.poz,
                                        boyut: z.boyut_base * rng.gen_range(0.8..1.5),
                                        renk: KAN_RENGI,
                                    });
                                }

                                if z.can <= 0.0 {
                                    zombi_olum_odulleri(
                                        z,
                                        &mut p,
                                        oyun_modu,
                                        &mut toplam_oldurme,
                                        &mut kombo,
                                        &mut kombo_sure,
                                        &mut kombo_scale,
                                        &mut sok_dalgalari,
                                        &mut isik_sutunlari,
                                        &mut yazilar,
                                        &mut hasar_yazilari,
                                        &mut partikuller,
                                        &mut yanik_izleri,
                                        &mut ekran_flas_renk,
                                        &mut ekran_flas_alfa,
                                        &mut sarsinti,
                                        &mut hitstop,
                                        &mut ses,
                                        &mut rng,
                                    );
                                } else if rng.gen_range(0..100) < 8 {
                                    ses.cal_zombi();
                                }
                                if b.ozel != MermiOzel::Delici {
                                    break;
                                }
                            }
                        }
                    }

                    // Zincirleme Yıldırım Silahı İşlemi
                    for (kaynak_poz, zincir_hasar, renk) in zincir_hedefler {
                        let mut sicrama = 0;
                        for z in &mut zombiler {
                            if sicrama >= 3 {
                                break;
                            }
                            let d_mes = z.poz.distance_to(kaynak_poz);
                            if z.can > 0.0 && d_mes > 5.0 && d_mes < 260.0 {
                                z.can -= zincir_hasar as f32;
                                z.vurulma_efekti = 0.12;
                                yildirim_olustur(kaynak_poz, z.poz, renk, 3.8, &mut yildirimlar, &mut rng);
                                sok_dalgasi_ekle(&mut sok_dalgalari, z.poz, 65.0, 3.0, renk, 0.22);
                                hasar_yazilari.push(UcanYazi {
                                    poz: z.poz,
                                    metin: format!("{}Z", zincir_hasar),
                                    omur: 0.75,
                                    max_omur: 0.75,
                                    renk,
                                    hiz_x: rng.gen_range(-1.0..1.0),
                                    hiz_y: 3.5,
                                    boyut: 26,
                                });
                                if z.can <= 0.0 {
                                    zombi_olum_odulleri(
                                        z,
                                        &mut p,
                                        oyun_modu,
                                        &mut toplam_oldurme,
                                        &mut kombo,
                                        &mut kombo_sure,
                                        &mut kombo_scale,
                                        &mut sok_dalgalari,
                                        &mut isik_sutunlari,
                                        &mut yazilar,
                                        &mut hasar_yazilari,
                                        &mut partikuller,
                                        &mut yanik_izleri,
                                        &mut ekran_flas_renk,
                                        &mut ekran_flas_alfa,
                                        &mut sarsinti,
                                        &mut hitstop,
                                        &mut ses,
                                        &mut rng,
                                    );
                                }
                                sicrama += 1;
                            }
                        }
                    }

                    // Patlayıcı Mermi Silahı İşlemi
                    for (pat_poz, pat_hasar, renk) in patlama_noktalari {
                        ses.cal_patlama();
                        patlama_bam_gum(
                            pat_poz,
                            renk,
                            NEON_SARI,
                            65,
                            230.0,
                            &mut partikuller,
                            &mut sok_dalgalari,
                            &mut yanik_izleri,
                            &mut ekran_flas_renk,
                            &mut ekran_flas_alfa,
                            &mut sarsinti,
                            &mut rng,
                        );
                        for z in &mut zombiler {
                            if z.can > 0.0 && z.poz.distance_to(pat_poz) < 210.0 {
                                z.can -= pat_hasar as f32;
                                z.vurulma_efekti = 0.14;
                                if z.can <= 0.0 {
                                    zombi_olum_odulleri(
                                        z,
                                        &mut p,
                                        oyun_modu,
                                        &mut toplam_oldurme,
                                        &mut kombo,
                                        &mut kombo_sure,
                                        &mut kombo_scale,
                                        &mut sok_dalgalari,
                                        &mut isik_sutunlari,
                                        &mut yazilar,
                                        &mut hasar_yazilari,
                                        &mut partikuller,
                                        &mut yanik_izleri,
                                        &mut ekran_flas_renk,
                                        &mut ekran_flas_alfa,
                                        &mut sarsinti,
                                        &mut hitstop,
                                        &mut ses,
                                        &mut rng,
                                    );
                                }
                            }
                        }
                    }

                    // ZOMBİ HAREKETLERİ & GERÇEKÇİ ENGEL ÇARPIŞMASI
                    let mut sifa_noktalari: Vec<Vector2> = Vec::new();
                    for i in 0..zombiler.len() {
                        let mesafe = zombiler[i].poz.distance_to(p.poz);
                        if mesafe > 1800.0 {
                            let aci = rng.gen::<f32>() * std::f32::consts::TAU;
                            zombiler[i].poz = p.poz + Vector2::new(aci.cos(), aci.sin()) * 1000.0;
                        }

                        if zombiler[i].yavaslama_sure > 0.0 {
                            zombiler[i].yavaslama_sure = (zombiler[i].yavaslama_sure - sim_dt).max(0.0);
                        }
                        let yavas_carpan = if zombiler[i].yavaslama_sure > 0.0 { 0.45 } else { 1.0 };

                        let hiz_for_anim = zombiler[i].hiz * yavas_carpan;
                        zombiler[i].anim_fazi += sim_dt * (2.6 + hiz_for_anim * 0.5);

                        zombiler[i].ozel_cd -= sim_dt;
                        if zombiler[i].ozel_cd <= 0.0 {
                            match zombiler[i].tip {
                                ZombiTipi::Zehirli => {
                                    zombiler[i].ozel_cd = 1.8;
                                    if asit_havuzlari.len() >= 60 {
                                        asit_havuzlari.swap_remove(0);
                                    }
                                    asit_havuzlari.push(AsitHavuzu {
                                        poz: zombiler[i].poz,
                                        yaricap: 48.0,
                                        omur: 5.5,
                                        max_omur: 5.5,
                                    });
                                }
                                ZombiTipi::Sifaci => {
                                    zombiler[i].ozel_cd = 2.6;
                                    let spoz = zombiler[i].poz;
                                    sifa_noktalari.push(spoz);
                                    sok_dalgasi_ekle(&mut sok_dalgalari, spoz, 190.0, 5.0, NEON_YESIL, 0.45);
                                    efekt_patlamasi(spoz, NEON_YESIL, 16, &mut partikuller, &mut rng);
                                }
                                _ => {}
                            }
                        }

                        if mesafe > 45.0 {
                            let yon = (p.poz - zombiler[i].poz).normalized();
                            zombiler[i].poz += yon * (hiz_for_anim * (sim_dt * 60.0));
                        }

                        if zombiler[i].tip != ZombiTipi::Hayalet {
                            let z_r = zombiler[i].boyut_base * 0.88;
                            engeller_carpisma_coz(&mut zombiler[i].poz, z_r, &engeller);
                        }

                        if mesafe < 35.0 {
                            let itme = (zombiler[i].poz - p.poz).normalized() * 2.5;
                            zombiler[i].poz += itme;
                        }

                        if zombiler[i].vurulma_efekti > 0.0 {
                            zombiler[i].vurulma_efekti -= sim_dt;
                        }

                        if zombiler[i].tip == ZombiTipi::Kosucu {
                            let pos = zombiler[i].poz;
                            let len = zombiler[i].trail_len;
                            if len < 10 {
                                zombiler[i].trail[len] = pos;
                                zombiler[i].trail_len += 1;
                            } else {
                                zombiler[i].trail.copy_within(1..10, 0);
                                zombiler[i].trail[9] = pos;
                            }
                        }

                        if mesafe < zombiler[i].boyut_base + 44.0 {
                            let dalga_carpan = 1.0 + (dalga as f32 - 1.0) * 0.04;
                            let hasar_oran = match zombiler[i].tip {
                                ZombiTipi::Boss => 45.0,
                                ZombiTipi::Mutant => 38.0,
                                ZombiTipi::Tank => 32.0,
                                ZombiTipi::Kosucu => 24.0,
                                ZombiTipi::Hayalet => 22.0,
                                ZombiTipi::Zehirli => 24.0,
                                ZombiTipi::Buzul => 24.0,
                                ZombiTipi::Sifaci => 16.0,
                                _ => 20.0,
                            } * dalga_carpan;

                            p.can -= sim_dt * hasar_oran;
                            p.hasar_flas = (p.hasar_flas + sim_dt * 3.0).min(1.0);
                            sarsinti = 7.0;

                            if zombiler[i].tip == ZombiTipi::Buzul {
                                p.yavaslama_sure = 1.6;
                            }

                            if zombiler[i].tip == ZombiTipi::Kamikaze {
                                zombiler[i].can = 0.0;
                                let zpos = zombiler[i].poz;
                                ses.cal_patlama();
                                patlama_bam_gum(
                                    zpos,
                                    NEON_TURUNCU,
                                    NEON_KIRMIZI,
                                    90,
                                    260.0,
                                    &mut partikuller,
                                    &mut sok_dalgalari,
                                    &mut yanik_izleri,
                                    &mut ekran_flas_renk,
                                    &mut ekran_flas_alfa,
                                    &mut sarsinti,
                                    &mut rng,
                                );
                                p.can -= 30.0;
                                p.hasar_flas = 1.0;
                            }
                        }
                    }

                    for sifa_poz in sifa_noktalari {
                        for z in &mut zombiler {
                            if z.can > 0.0 && z.poz.distance_to(sifa_poz) < 190.0 {
                                let iyilesme = (z.max_can * 0.12).clamp(14.0, 80.0);
                                z.can = (z.can + iyilesme).min(z.max_can);
                            }
                        }
                    }

                    for k in &mut kutular {
                        if p.poz.distance_to(k.poz) < 60.0 {
                            k.omur = -1.0;
                            p.para += 250;
                            p.can = (p.can + 65.0).min(p.max_can);
                            isik_sutunu_ekle(&mut isik_sutunlari, k.poz, 90.0, NEON_YESIL, 0.7);
                            sok_dalgasi_ekle(&mut sok_dalgalari, k.poz, 220.0, 6.0, NEON_YESIL, 0.45);
                            yazilar.push(Yazi {
                                poz: k.poz,
                                metin: "MUHIMMAT KUTUSU (+250 TL)".to_string(),
                                omur: 2.0,
                                renk: NEON_YESIL,
                                boyut: 34,
                            });
                            efekt_patlamasi(k.poz, NEON_YESIL, 55, &mut partikuller, &mut rng);
                            ses.cal_levelup();
                        }
                    }

                    mermiler.retain(|x| x.omur > 0.0 && x.aktif);
                    zombiler.retain(|x| x.can > 0.0);
                    kutular.retain(|x| x.omur > 0.0);

                    let mut pi = 0;
                    while pi < partikuller.len() {
                        let hiz = partikuller[pi].hiz;
                        let surtunme = partikuller[pi].surtunme;
                        let rot_hizi = partikuller[pi].rotasyon_hizi;
                        let duman_mi = partikuller[pi].sekil == ParcacikSekli::Duman;
                        partikuller[pi].poz += hiz * (sim_dt * 60.0);
                        partikuller[pi].hiz *= surtunme;
                        partikuller[pi].omur -= sim_dt;
                        if duman_mi {
                            partikuller[pi].boyut *= 1.025;
                        } else {
                            partikuller[pi].boyut *= 0.93;
                        }
                        partikuller[pi].rotasyon += rot_hizi * sim_dt;
                        if partikuller[pi].omur <= 0.0 {
                            partikuller.swap_remove(pi);
                        } else {
                            pi += 1;
                        }
                    }
                    if partikuller.len() > 1800 {
                        let fazlalik = partikuller.len() - 1800;
                        partikuller.drain(0..fazlalik);
                    }

                    for sd in &mut sok_dalgalari {
                        sd.omur -= sim_dt;
                        let oran = 1.0 - (sd.omur / sd.max_omur).clamp(0.0, 1.0);
                        let yumusak = 1.0 - (1.0 - oran).powi(3);
                        sd.yaricap = lerp(8.0, sd.max_yaricap, yumusak);
                    }
                    sok_dalgalari.retain(|x| x.omur > 0.0);

                    for kv in &mut kovanlar {
                        kv.poz += kv.hiz * sim_dt;
                        kv.hiz *= 0.86;
                        kv.rotasyon += kv.rotasyon_hizi * sim_dt;
                        kv.rotasyon_hizi *= 0.88;
                        kv.omur -= sim_dt;
                    }
                    kovanlar.retain(|x| x.omur > 0.0);
                    if kovanlar.len() > 140 {
                        let fazlalik = kovanlar.len() - 140;
                        kovanlar.drain(0..fazlalik);
                    }

                    for yl in &mut yildirimlar {
                        yl.omur -= sim_dt;
                    }
                    yildirimlar.retain(|x| x.omur > 0.0);

                    for lz in &mut lazer_izleri {
                        lz.omur -= sim_dt;
                    }
                    lazer_izleri.retain(|x| x.omur > 0.0);

                    for st in &mut isik_sutunlari {
                        st.omur -= sim_dt;
                    }
                    isik_sutunlari.retain(|x| x.omur > 0.0);

                    for rz in &mut ruzgar_cizgileri {
                        rz.poz += rz.yon * (420.0 * sim_dt);
                        rz.omur -= sim_dt;
                    }
                    ruzgar_cizgileri.retain(|x| x.omur > 0.0);

                    for pr in &mut portallar {
                        pr.omur -= sim_dt;
                    }
                    portallar.retain(|x| x.omur > 0.0);

                    for y in &mut yazilar {
                        y.poz.y -= 1.8 * (sim_dt * 60.0);
                        y.omur -= sim_dt;
                    }
                    yazilar.retain(|x| x.omur > 0.0);

                    for y in &mut hasar_yazilari {
                        y.poz.x += y.hiz_x * (sim_dt * 60.0);
                        y.poz.y -= y.hiz_y * (sim_dt * 60.0);
                        y.hiz_y *= 0.96;
                        y.omur -= sim_dt;
                    }
                    hasar_yazilari.retain(|x| x.omur > 0.0);

                    if p.can <= 0.0 {
                        p.can = 0.0;
                        ekran_flas_renk = NEON_KIRMIZI;
                        ekran_flas_alfa = 0.55;
                        durum = OyunDurumu::OyunBitti;
                        durum_degisti = true;
                    }
                }
            }

            _ => {}
        }

        // --- ÇİZİM VE MENÜ ETKİLEŞİMLERİ ---
        let mut d = rl.begin_drawing(&thread);
        let aktif_arka_plan = if durum == OyunDurumu::Oynuyor || durum == OyunDurumu::Duraklatildi {
            match oyun_modu {
                OyunModu::ZehirliSavas => RENK_ZEHIR_ARKAPLAN,
                OyunModu::KaosModu | OyunModu::BossHucumu => RENK_KAOS_ARKAPLAN,
                OyunModu::SonsuzKabus => RENK_KABUS_ARKAPLAN,
                _ => RENK_ARKAPLAN,
            }
        } else {
            RENK_ARKAPLAN
        };
        d.clear_background(aktif_arka_plan);

        match durum {
            OyunDurumu::IntroVideo => {
                d.clear_background(Color::BLACK);
                if let Some(tex) = &intro_video.doku {
                    let src = Rectangle::new(0.0, 0.0, intro_video.genislik as f32, intro_video.yukseklik as f32);
                    let dst = Rectangle::new(0.0, 0.0, genislik as f32, yukseklik as f32);
                    d.draw_texture_pro(tex, src, dst, Vector2::zero(), 0.0, Color::WHITE);
                }
                d.draw_text(
                    "[SPACE / ENTER] GEC",
                    genislik - 245,
                    yukseklik - 38,
                    18,
                    Color::WHITE.alpha(0.65),
                );
            }

            OyunDurumu::IntroBeyazGlitch => {
                ciz_intro_beyaz_glitch(&mut d, genislik, yukseklik, intro_glitch_t, global_zaman, &mut rng);
            }

            OyunDurumu::IntroDemirKapanis => {
                ciz_lobi_efektleri(&mut d, &lobi_parcaciklari, global_zaman, genislik, yukseklik);
                draw_scanlines(&mut d, genislik, yukseklik);
                d.draw_circle_gradient(
                    genislik / 2,
                    yukseklik / 2,
                    550.0,
                    Color::new(50, 0, 10, 255),
                    RENK_ARKAPLAN,
                );
                ciz_teknolojik_yazi(&mut d, "TDA_45 SUNAR", genislik / 2 - 145, yukseklik / 2 + 40, 24, NEON_MAVI);
                ciz_teknolojik_yazi(&mut d, "NIGHT SURVIVOR REMASTER", genislik / 2 - 340, yukseklik / 2 + 80, 46, NIGHT_RED);

                let kapanma = if demir_gecis_t < 0.65 {
                    let u = (demir_gecis_t / 0.65).clamp(0.0, 1.0);
                    u * u
                } else if demir_gecis_t < 0.95 {
                    1.0
                } else {
                    let u = ((demir_gecis_t - 0.95) / 0.60).clamp(0.0, 1.0);
                    1.0 - (1.0 - (1.0 - u).powi(3))
                };

                let parlama = if demir_gecis_t >= 0.65 && demir_gecis_t < 0.90 {
                    1.0 - ((demir_gecis_t - 0.65) / 0.25)
                } else {
                    0.0
                };

                ciz_demir_plakalar(&mut d, genislik, yukseklik, kapanma, parlama);

                for kp in &intro_kivilcimlar {
                    let alfa = (kp.omur / kp.max_omur.max(0.01)).clamp(0.0, 1.0);
                    d.draw_line_ex(
                        kp.poz,
                        kp.poz - kp.hiz * 0.035,
                        kp.boyut * 0.7,
                        kp.renk.alpha(alfa),
                    );
                    d.draw_circle_v(kp.poz, kp.boyut * 0.55, Color::WHITE.alpha(alfa));
                }

                if ekran_flas_alfa > 0.005 {
                    d.draw_rectangle(0, 0, genislik, yukseklik, ekran_flas_renk.alpha(ekran_flas_alfa));
                }
            }

            OyunDurumu::IntroYukleme => {
                ciz_lobi_efektleri(&mut d, &lobi_parcaciklari, global_zaman, genislik, yukseklik);
                draw_scanlines(&mut d, genislik, yukseklik);
                d.draw_circle_gradient(
                    genislik / 2,
                    yukseklik / 2,
                    550.0,
                    Color::new(50, 0, 10, 255),
                    RENK_ARKAPLAN,
                );

                let cx = genislik as f32 / 2.0;
                let cy = yukseklik as f32 / 2.0 - 60.0;
                let aci1 = global_zaman * 180.0;
                let aci2 = -global_zaman * 260.0;
                let aci3 = global_zaman * 95.0;
                d.draw_ring(Vector2::new(cx, cy), 78.0, 82.0, aci3, aci3 + 140.0, 32, NEON_SARI.alpha(0.7));
                d.draw_ring(Vector2::new(cx, cy), 62.0, 68.0, aci1, aci1 + 240.0, 32, NIGHT_RED);
                d.draw_ring(Vector2::new(cx, cy), 45.0, 50.0, aci2, aci2 + 200.0, 32, NEON_MAVI);

                ciz_teknolojik_yazi(&mut d, "TDA_45 SUNAR", genislik / 2 - 145, yukseklik / 2 + 40, 24, NEON_MAVI);
                ciz_teknolojik_yazi(&mut d, "NIGHT SURVIVOR REMASTER", genislik / 2 - 340, yukseklik / 2 + 80, 46, NIGHT_RED);

                let bar_w = 500;
                let bar_x = (genislik - bar_w) / 2;
                let bar_y = yukseklik / 2 + 160;
                d.draw_rectangle(bar_x, bar_y, bar_w, 16, Color::new(20, 20, 35, 255));
                d.draw_rectangle(bar_x, bar_y, (bar_w as f32 * intro_ilerleme) as i32, 16, NIGHT_RED);
                d.draw_rectangle_lines(bar_x, bar_y, bar_w, 16, NEON_MAVI);

                let yuzde = (intro_ilerleme * 100.0) as i32;
                d.draw_text(
                    &format!("SISTEM BASLATILIYOR... %{}", yuzde),
                    bar_x,
                    bar_y + 26,
                    18,
                    Color::LIGHTGRAY,
                );
            }

            OyunDurumu::HaritaHazirlaniyor => {
                ciz_lobi_efektleri(&mut d, &lobi_parcaciklari, global_zaman, genislik, yukseklik);
                draw_scanlines(&mut d, genislik, yukseklik);
                let cx = genislik as f32 / 2.0;
                let cy = yukseklik as f32 / 2.0 - 40.0;

                let start_angle = global_zaman * 320.0;
                d.draw_ring(
                    Vector2::new(cx, cy),
                    48.0,
                    56.0,
                    start_angle,
                    start_angle + 270.0,
                    36,
                    NIGHT_RED,
                );
                d.draw_ring(
                    Vector2::new(cx, cy),
                    34.0,
                    39.0,
                    -start_angle * 1.3,
                    -start_angle * 1.3 + 180.0,
                    24,
                    oyun_modu.renk(),
                );

                let durum_metni = if harita_yukleme_ilerleme < 0.35 {
                    "ARAZI VE ENGELLER OLUSTURULUYOR..."
                } else if harita_yukleme_ilerleme < 0.75 {
                    "CEPHANELIK VE DALGA ALGORITMASI YUKLENIYOR..."
                } else {
                    "40 SILAH VE HUD SENKRONIZE EDILIYOR..."
                };

                ciz_teknolojik_yazi(&mut d, "HARITA HAZIRLANIYOR", genislik / 2 - 220, yukseklik / 2 + 45, 36, Color::WHITE);
                d.draw_text(durum_metni, genislik / 2 - 240, yukseklik / 2 + 95, 20, oyun_modu.renk());

                let bar_w = 460;
                let bar_x = (genislik - bar_w) / 2;
                let bar_y = yukseklik / 2 + 135;
                d.draw_rectangle(bar_x, bar_y, bar_w, 12, Color::new(25, 25, 40, 255));
                d.draw_rectangle(bar_x, bar_y, (bar_w as f32 * harita_yukleme_ilerleme) as i32, 12, NEON_YESIL);
                d.draw_rectangle_lines(bar_x, bar_y, bar_w, 12, Color::GRAY);
            }

            OyunDurumu::Lobi => {
                draw_scanlines(&mut d, genislik, yukseklik);
                d.draw_circle_gradient(genislik / 2, yukseklik / 2, 720.0, Color::new(0, 30, 60, 255), RENK_ARKAPLAN);
                ciz_lobi_efektleri(&mut d, &lobi_parcaciklari, global_zaman, genislik, yukseklik);

                let baslik_salinim = (global_zaman * 2.5).sin() * 4.0;
                ciz_teknolojik_yazi(&mut d, "NIGHT SURVIVOR", genislik / 2 - 420, 110 + baslik_salinim as i32, 95, NEON_MAVI);
                d.draw_text("REMASTER EDITION — WAVE HUD", genislik / 2 + 40, 210 + baslik_salinim as i32, 24, NIGHT_RED);

                d.draw_text(
                    &format!("SECILI MOD: {}", oyun_modu.ad()),
                    genislik / 2 - 175,
                    252,
                    22,
                    oyun_modu.renk(),
                );

                let kayit_var = kayit_dosyasi.exists();
                let bx = genislik as f32 / 2.0 - 160.0;
                let by = yukseklik as f32 / 2.0 - 110.0;

                if !durum_degisti && ciz_buton(&mut d, Rectangle::new(20.0, 20.0, 150.0, 50.0), "REHBER", NEON_MOR, mouse_ekran, &ses) {
                    durum = OyunDurumu::Rehber;
                    durum_degisti = true;
                } else {
                    ciz_buton_gorsel(&mut d, Rectangle::new(20.0, 20.0, 150.0, 50.0), "REHBER", NEON_MOR, mouse_ekran);
                }

                if !durum_degisti && ciz_buton(&mut d, Rectangle::new(bx, by, 320.0, 58.0), "SAVASA GIR", NEON_YESIL, mouse_ekran, &ses) {
                    let (bg, bc, be, bgl) = (p.govde_rengi, p.canta_rengi, p.goz_rengi, p.glow_rengi);
                    p = Oyuncu::yeni(Vector2::new(0.0, 50.0));
                    p.govde_rengi = bg;
                    p.canta_rengi = bc;
                    p.goz_rengi = be;
                    p.glow_rengi = bgl;
                    dalga = 1;
                    toplam_oldurme = 0;
                    zombiler.clear();
                    asit_havuzlari.clear();
                    kutular.clear();
                    mermiler.clear();
                    yuklemeden_oyuna = false;
                    harita_yukleme_ilerleme = 0.0;
                    durum = OyunDurumu::HaritaHazirlaniyor;
                    durum_degisti = true;
                } else {
                    ciz_buton_gorsel(&mut d, Rectangle::new(bx, by, 320.0, 58.0), "SAVASA GIR", NEON_YESIL, mouse_ekran);
                }

                if !durum_degisti && ciz_buton(&mut d, Rectangle::new(bx, by + 72.0, 320.0, 58.0), "OYUN MODU", NEON_TURUNCU, mouse_ekran, &ses) {
                    durum = OyunDurumu::OyunModlari;
                    durum_degisti = true;
                } else {
                    ciz_buton_gorsel(&mut d, Rectangle::new(bx, by + 72.0, 320.0, 58.0), "OYUN MODU", NEON_TURUNCU, mouse_ekran);
                }

                let kayit_renk = if kayit_var { NEON_MAVI } else { Color::DARKGRAY };
                if !durum_degisti && ciz_buton(&mut d, Rectangle::new(bx, by + 144.0, 320.0, 58.0), "KAYIT YUKLE", kayit_renk, mouse_ekran, &ses) {
                    if kayit_var {
                        zombiler.clear();
                        asit_havuzlari.clear();
                        kutular.clear();
                        mermiler.clear();
                        yuklemeden_oyuna = true;
                        harita_yukleme_ilerleme = 0.0;
                        durum = OyunDurumu::HaritaHazirlaniyor;
                        durum_degisti = true;
                    }
                } else {
                    ciz_buton_gorsel(&mut d, Rectangle::new(bx, by + 144.0, 320.0, 58.0), "KAYIT YUKLE", kayit_renk, mouse_ekran);
                }

                if !durum_degisti && ciz_buton(&mut d, Rectangle::new(bx, by + 216.0, 320.0, 58.0), "OZELLESTIR", NEON_SARI, mouse_ekran, &ses) {
                    if kayit_var {
                        guvenli_yukle(&kayit_dosyasi, &mut p, &mut dalga, &mut toplam_oldurme, &mut oyun_modu, &market_silahlari);
                    }
                    durum = OyunDurumu::Ozellestirme;
                    durum_degisti = true;
                } else {
                    ciz_buton_gorsel(&mut d, Rectangle::new(bx, by + 216.0, 320.0, 58.0), "OZELLESTIR", NEON_SARI, mouse_ekran);
                }

                if !durum_degisti && ciz_buton(&mut d, Rectangle::new(bx, by + 288.0, 320.0, 58.0), "CIKIS", NEON_KIRMIZI, mouse_ekran, &ses) {
                    std::process::exit(0);
                } else {
                    ciz_buton_gorsel(&mut d, Rectangle::new(bx, by + 288.0, 320.0, 58.0), "CIKIS", NEON_KIRMIZI, mouse_ekran);
                }

                if !durum_degisti && ciz_buton(&mut d, Rectangle::new(genislik as f32 - 70.0, 20.0, 50.0, 50.0), "S", NEON_MAVI, mouse_ekran, &ses) {
                    durum = OyunDurumu::Ayarlar;
                    durum_degisti = true;
                } else {
                    ciz_buton_gorsel(&mut d, Rectangle::new(genislik as f32 - 70.0, 20.0, 50.0, 50.0), "S", NEON_MAVI, mouse_ekran);
                }
            }

            OyunDurumu::OyunModlari => {
                ciz_lobi_efektleri(&mut d, &lobi_parcaciklari, global_zaman, genislik, yukseklik);
                draw_scanlines(&mut d, genislik, yukseklik);
                d.draw_rectangle(0, 0, genislik, yukseklik, Color::new(8, 12, 22, 225));
                ciz_teknolojik_yazi(&mut d, "OYUN MODU SECIMI (6 MOD)", 60, 35, 46, NEON_TURUNCU);
                d.draw_text("Oynamak istedigin operasyon turunu sec:", 60, 90, 20, Color::LIGHTGRAY);

                let mod_kartlari: [(OyunModu, &str, &str, &str); 6] = [
                    (
                        OyunModu::Klasik,
                        "KLASIK HAYATTA KALMA",
                        "Dengeli dalga savunmasi.",
                        "Istedigin zaman [B] ile Marketi acabilirsin.",
                    ),
                    (
                        OyunModu::ZehirliSavas,
                        "ZEHIRLI SAVAS",
                        "Toksik atmosfer canini azaltir!",
                        "Zombi oldurdukce can yenilersin.",
                    ),
                    (
                        OyunModu::KaosModu,
                        "KAOS & PATLAMA",
                        "2x Para/XP ve bol aksiyon!",
                        "%42 Kritik sansi, %45 hizli yetenekler.",
                    ),
                    (
                        OyunModu::BossHucumu,
                        "BOSS HUCUMU",
                        "Her dalgada dev Boss ve Mutantlar!",
                        "Yuksek dalga odulleri ve agir catisma.",
                    ),
                    (
                        OyunModu::TekAtis,
                        "TEK ATIS OLUM",
                        "6x DEV HASAR ama sadece 40 CAN!",
                        "Yuksek hasar ve hizli refleks modu.",
                    ),
                    (
                        OyunModu::SonsuzKabus,
                        "SONSUZ KABUS",
                        "Bekleme yok, durmayan suruler!",
                        "24 sn'de bir yeni dalga gelir.",
                    ),
                ];

                let kart_w = ((genislik as f32 - 180.0) / 3.0).clamp(320.0, 440.0);
                let kart_h = 205.0;
                let bas_x = (genislik as f32 - (kart_w * 3.0 + 60.0)) / 2.0;
                let bas_y = 135.0;

                for (idx, (mod_tip, baslik, satir1, satir2)) in mod_kartlari.iter().enumerate() {
                    let sutun = (idx % 3) as f32;
                    let satir = (idx / 3) as f32;
                    let kx = bas_x + sutun * (kart_w + 30.0);
                    let ky = bas_y + satir * (kart_h + 26.0);
                    let kart = Rectangle::new(kx, ky, kart_w, kart_h);
                    let secili = oyun_modu == *mod_tip;
                    let hover = kart.check_collision_point_rec(mouse_ekran);
                    let renk = mod_tip.renk();

                    d.draw_rectangle_rec(
                        kart,
                        if secili {
                            renk.alpha(0.24)
                        } else if hover {
                            Color::new(28, 34, 52, 255)
                        } else {
                            Color::new(16, 20, 32, 255)
                        },
                    );
                    d.draw_rectangle_lines_ex(kart, if secili { 4.0 } else { 2.0 }, renk);
                    ciz_teknolojik_yazi(&mut d, baslik, kx as i32 + 18, ky as i32 + 18, 22, renk);
                    d.draw_text(satir1, kx as i32 + 18, ky as i32 + 62, 17, Color::WHITE);
                    d.draw_text(satir2, kx as i32 + 18, ky as i32 + 92, 16, Color::LIGHTGRAY);

                    if secili {
                        d.draw_text("[ AKTIF MOD ]", kx as i32 + 18, ky as i32 + 162, 20, NEON_YESIL);
                    } else if hover {
                        d.draw_text("SECMEK ICIN TIKLA", kx as i32 + 18, ky as i32 + 164, 16, renk);
                    }

                    if !durum_degisti && hover && d.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT) {
                        oyun_modu = *mod_tip;
                        ses.cal_tik();
                    }
                }

                let btn_geri = Rectangle::new(genislik as f32 / 2.0 - 150.0, yukseklik as f32 - 90.0, 300.0, 56.0);
                if !durum_degisti
                    && (ciz_buton(&mut d, btn_geri, "ONAYLA & DON", NEON_YESIL, mouse_ekran, &ses)
                        || d.is_key_pressed(KeyboardKey::KEY_ESCAPE))
                {
                    durum = OyunDurumu::Lobi;
                } else {
                    ciz_buton_gorsel(&mut d, btn_geri, "ONAYLA & DON", NEON_YESIL, mouse_ekran);
                }
            }

            OyunDurumu::Rehber => {
                draw_scanlines(&mut d, genislik, yukseklik);
                d.draw_rectangle(0, 0, genislik, yukseklik, Color::new(10, 15, 30, 240));
                ciz_teknolojik_yazi(&mut d, "OYUN REHBERI", 100, 50, 50, NEON_SARI);
                let (rx, ry) = (100, 140);
                d.draw_text("- KONU: Zombi istilasindan kurtul ve en yuksek dalgaya ulas.", rx, ry, 20, Color::WHITE);
                d.draw_text("- W, A, S, D: Hareket Et | SHIFT: Kos | SPACE: Atil (Dash)", rx, ry + 36, 20, NEON_MAVI);
                d.draw_text("- SOL TIK: Ates Et | 1, 2, 3: Silah Degistir", rx, ry + 72, 20, NEON_KIRMIZI);
                d.draw_text("- [B]: Marketi Ac (Her zaman erisilebilir!)", rx, ry + 108, 20, NEON_SARI);
                d.draw_text("- [V]: Silah Fuzyonlama Merkezini Ac", rx, ry + 144, 20, NEON_PEMBE);
                d.draw_text("- G: El Bombasi | E: Hava Saldirisi | F: Overdrive Modu", rx, ry + 180, 20, NEON_TURUNCU);
                d.draw_text("- ZOMBILER: Zehirli (Asit Havuzu), Sifaci (Alan Iyilestirme), Buzul (Yavaslatma)", rx, ry + 225, 19, NEON_YESIL);
                d.draw_text("- EKONOMI: Kombo yaparak daha fazla para kazan!", rx, ry + 265, 20, NEON_MOR);

                let btn_anladim = Rectangle::new(genislik as f32 - 250.0, yukseklik as f32 - 100.0, 200.0, 50.0);
                if !durum_degisti
                    && (ciz_buton(&mut d, btn_anladim, "ANLADIM", NEON_YESIL, mouse_ekran, &ses)
                        || d.is_key_pressed(KeyboardKey::KEY_ESCAPE))
                {
                    durum = OyunDurumu::Lobi;
                } else {
                    ciz_buton_gorsel(&mut d, btn_anladim, "ANLADIM", NEON_YESIL, mouse_ekran);
                }
            }

            OyunDurumu::Ayarlar => {
                draw_scanlines(&mut d, genislik, yukseklik);
                d.draw_rectangle(0, 0, genislik, yukseklik, Color::new(10, 15, 30, 240));
                ciz_teknolojik_yazi(&mut d, "SISTEM AYARLARI", 100, 50, 50, NEON_SARI);

                d.draw_text(&format!("MUZIK SESI: {}%", (ses.muzik_ses * 100.0) as i32), genislik / 2 - 150, 170, 20, NEON_MAVI);
                if ciz_buton(&mut d, Rectangle::new(genislik as f32 / 2.0 - 150.0, 200.0, 50.0, 50.0), "-", NEON_KIRMIZI, mouse_ekran, &ses) {
                    ses.muzik_ses = (ses.muzik_ses - 0.1).max(0.0);
                }
                if ciz_buton(&mut d, Rectangle::new(genislik as f32 / 2.0 + 100.0, 200.0, 50.0, 50.0), "+", NEON_YESIL, mouse_ekran, &ses) {
                    ses.muzik_ses = (ses.muzik_ses + 0.1).min(1.0);
                }
                d.draw_rectangle(genislik / 2 - 90, 215, (180.0 * ses.muzik_ses) as i32, 20, NEON_MAVI);
                d.draw_rectangle_lines(genislik / 2 - 90, 215, 180, 20, Color::GRAY);

                d.draw_text(&format!("EFEKT SESI: {}%", (ses.efekt_ses * 100.0) as i32), genislik / 2 - 150, 270, 20, NEON_MAVI);
                if ciz_buton(&mut d, Rectangle::new(genislik as f32 / 2.0 - 150.0, 300.0, 50.0, 50.0), "-", NEON_KIRMIZI, mouse_ekran, &ses) {
                    ses.efekt_ses = (ses.efekt_ses - 0.1).max(0.0);
                }
                if ciz_buton(&mut d, Rectangle::new(genislik as f32 / 2.0 + 100.0, 300.0, 50.0, 50.0), "+", NEON_YESIL, mouse_ekran, &ses) {
                    ses.efekt_ses = (ses.efekt_ses + 0.1).min(1.0);
                }
                d.draw_rectangle(genislik / 2 - 90, 315, (180.0 * ses.efekt_ses) as i32, 20, NEON_MAVI);
                d.draw_rectangle_lines(genislik / 2 - 90, 315, 180, 20, Color::GRAY);

                if ciz_buton(&mut d, Rectangle::new(genislik as f32 / 2.0 - 150.0, 390.0, 300.0, 50.0), &format!("FPS GOSTER: {}", if ayar_fps_goster { "ACIK" } else { "KAPALI" }), NEON_MOR, mouse_ekran, &ses) {
                    ayar_fps_goster = !ayar_fps_goster;
                }
                if ciz_buton(&mut d, Rectangle::new(genislik as f32 / 2.0 - 150.0, 460.0, 300.0, 50.0), "VERILERI SIFIRLA", NEON_KIRMIZI, mouse_ekran, &ses) {
                    let _ = fs::remove_file(&kayit_dosyasi);
                }

                let btn_geri = Rectangle::new(genislik as f32 / 2.0 - 100.0, yukseklik as f32 - 100.0, 200.0, 50.0);
                if !durum_degisti
                    && (ciz_buton(&mut d, btn_geri, "GERI DON", Color::WHITE, mouse_ekran, &ses)
                        || d.is_key_pressed(KeyboardKey::KEY_ESCAPE))
                {
                    durum = OyunDurumu::Lobi;
                } else {
                    ciz_buton_gorsel(&mut d, btn_geri, "GERI DON", Color::WHITE, mouse_ekran);
                }
                d.draw_text("YAPIMCI: Tda_45", 20, yukseklik - 40, 20, Color::GRAY);
            }

            OyunDurumu::Ozellestirme => {
                draw_scanlines(&mut d, genislik, yukseklik);
                d.draw_rectangle_gradient_v(0, 0, genislik, yukseklik, Color::new(10, 20, 40, 255), RENK_ARKAPLAN);
                ciz_teknolojik_yazi(&mut d, "KARAKTER TASARIMI", 50, 50, 50, NEON_SARI);
                let (preview_x, preview_y) = (450, yukseklik / 2);
                d.draw_circle_gradient(preview_x, preview_y, 220.0, Color::new(0, 100, 255, 55), Color::new(0, 0, 0, 0));
                d.draw_ring(
                    Vector2::new(preview_x as f32, preview_y as f32),
                    155.0,
                    162.0,
                    global_zaman * 90.0,
                    global_zaman * 90.0 + 260.0,
                    36,
                    p.glow_rengi.alpha(0.6),
                );
                p.yurume_fazi = global_zaman * 3.0;
                p.nefes_fazi = global_zaman * 3.2;
                ciz_oyuncu_sekli(&mut d, Vector2::new(preview_x as f32, preview_y as f32), &p, mouse_ekran, 3.2, global_zaman, &player_texture);

                let menu_x = genislik / 2 + 80;
                draw_palet(&mut d, "ZIRH RENGI", menu_x, 120, &mut p.govde_rengi, mouse_ekran, &ses);
                draw_palet(&mut d, "EKIPMAN RENGI", menu_x, 270, &mut p.canta_rengi, mouse_ekran, &ses);
                draw_palet(&mut d, "VIZOR RENGI", menu_x, 420, &mut p.goz_rengi, mouse_ekran, &ses);
                draw_palet(&mut d, "NEON RENGI", menu_x, 570, &mut p.glow_rengi, mouse_ekran, &ses);

                let btn_kaydet = Rectangle::new(genislik as f32 - 320.0, yukseklik as f32 - 100.0, 280.0, 60.0);
                if !durum_degisti
                    && (ciz_buton(&mut d, btn_kaydet, "KAYDET & CIK", NEON_YESIL, mouse_ekran, &ses)
                        || d.is_key_pressed(KeyboardKey::KEY_ESCAPE))
                {
                    guvenli_kaydet(&kayit_dosyasi, &p, dalga, toplam_oldurme, oyun_modu);
                    durum = OyunDurumu::Lobi;
                } else {
                    ciz_buton_gorsel(&mut d, btn_kaydet, "KAYDET & CIK", NEON_YESIL, mouse_ekran);
                }
            }

            OyunDurumu::Oynuyor => {
                ciz_oyun_dunyasi(
                    &mut d,
                    kam,
                    genislik,
                    yukseklik,
                    ayar_bol_kan,
                    oyun_modu,
                    &kan_lekeleri,
                    &yanik_izleri,
                    &asit_havuzlari,
                    &engeller,
                    &kutular,
                    &portallar,
                    &zombiler,
                    &p,
                    mouse_dunya,
                    global_zaman,
                    &player_texture,
                    &mermiler,
                    &kovanlar,
                    &sok_dalgalari,
                    &yildirimlar,
                    &lazer_izleri,
                    &isik_sutunlari,
                    &ruzgar_cizgileri,
                    &partikuller,
                    &bombalar,
                    &yazilar,
                    &hasar_yazilari,
                );

                if ekran_flas_alfa > 0.005 {
                    d.draw_rectangle(0, 0, genislik, yukseklik, ekran_flas_renk.alpha(ekran_flas_alfa));
                }

                if dalga_gecis_sure > 0.0 {
                    dalga_gecis_sure = (dalga_gecis_sure - dt).max(0.0);
                }

                draw_crosshair(&mut d, mouse_ekran, crosshair_scale, NEON_MAVI);
                draw_vignette(&mut d, genislik, yukseklik, p.can / p.max_can, pulse_slow, oyun_modu);
                ciz_minimap(&mut d, genislik - 230, 30, &p, &zombiler, &kutular);

                if kombo >= 2 {
                    let kombo_x = genislik - 235;
                    let kombo_y = 250;
                    let kombo_renk = if kombo >= 15 {
                        NEON_SARI
                    } else if kombo >= 8 {
                        NEON_TURUNCU
                    } else if kombo >= 4 {
                        NEON_MOR
                    } else {
                        NEON_MAVI
                    };
                    let unvan = if kombo >= 20 {
                        "TANRISAL!"
                    } else if kombo >= 12 {
                        "DURDURULAMAZ!"
                    } else if kombo >= 6 {
                        "KATLIAM!"
                    } else {
                        "SERI!"
                    };
                    let boyut = (34.0 * kombo_scale) as i32;
                    ciz_teknolojik_yazi(
                        &mut d,
                        &format!("{}x KOMBO", kombo),
                        kombo_x,
                        kombo_y,
                        boyut,
                        kombo_renk,
                    );
                    d.draw_text(unvan, kombo_x, kombo_y + boyut + 2, 18, Color::WHITE);
                }

                let bar_y = yukseklik - 150;
                let bar_x = 30;
                ciz_teknolojik_bar(&mut d, bar_x, bar_y, 350, 28, p.can / p.max_can, NEON_KIRMIZI, &format!("CAN: {}/{}", p.can as i32, p.max_can as i32));
                ciz_teknolojik_bar(&mut d, bar_x, bar_y + 36, 350, 20, p.stamina / p.max_stamina, NEON_MAVI, &format!("GUC: {}%", p.stamina as i32));
                ciz_teknolojik_bar(&mut d, bar_x, bar_y + 64, 350, 20, p.ulti_enerji / 100.0, NEON_SARI, &format!("ULTI: {}%", p.ulti_enerji as i32));
                ciz_teknolojik_bar(&mut d, bar_x, bar_y + 92, 350, 18, p.xp / p.max_xp, NEON_MOR, &format!("SEVIYE {}", p.level));
                d.draw_text(&format!("{} TL", p.para), bar_x + 370, bar_y + 10, 50, NEON_YESIL);

                if p.yavaslama_sure > 0.0 {
                    d.draw_text(
                        &format!("BUZ YAVASLATMASI: {:.1}s", p.yavaslama_sure),
                        bar_x,
                        bar_y - 58,
                        20,
                        NEON_BUZ,
                    );
                }

                if ayar_fps_goster {
                    d.draw_text(&format!("{} FPS", d.get_fps()), 20, 125, 20, NEON_YESIL);
                }

                if oyun_modu == OyunModu::SonsuzKabus {
                    d.draw_text(&format!("KABUS DALGA: {}", dalga), 20, 20, 40, NEON_MOR);
                    d.draw_text(
                        &format!("SONRAKI SURU: {:.1}s | AKTIF: {} | [B] MARKET", kabus_zamanlayici, zombiler.len()),
                        20,
                        62,
                        20,
                        Color::LIGHTGRAY,
                    );
                } else if dalga_aktif {
                    d.draw_text(&format!("DALGA: {}", dalga), 20, 20, 40, NEON_SARI);
                    d.draw_text(&format!("KALAN: {} | [B] MARKET | [V] FUZYON", zombiler.len() as i32 + dogacak_zombi), 20, 62, 20, Color::LIGHTGRAY);
                } else if (global_zaman % 1.0) < 0.7 {
                    d.draw_text("ROUND TAMAMLANDI!", 20, 20, 38, NEON_YESIL);
                    d.draw_text("[B] MARKET   |   [V] FUZYON   |   [ENTER] YENI DALGA", 20, 64, 20, Color::WHITE);
                }

                d.draw_text(&format!("MOD: {}", oyun_modu.ad()), 20, 95, 19, oyun_modu.renk());

                if fuzyon_eslesmesi_bul(&p.envanter).is_some() && (global_zaman * 4.5).sin() > -0.2 {
                    ciz_teknolojik_yazi(
                        &mut d,
                        "[V] FUZYON HAZIR!",
                        genislik - 350,
                        bar_y - 24,
                        22,
                        NEON_PEMBE,
                    );
                }

                for i in 0..3 {
                    let sx = genislik - 350 + (i as i32 * 110);
                    let slot_c = if p.aktif_slot == i { NEON_YESIL } else { Color::new(60, 60, 70, 200) };
                    d.draw_rectangle_lines_ex(Rectangle::new(sx as f32, (bar_y + 10) as f32, 90.0, 90.0), 3.0, slot_c);
                    if p.aktif_slot == i {
                        d.draw_rectangle(sx, bar_y + 10, 90, 90, NEON_YESIL.alpha(0.15));
                    }
                    d.draw_text(&(i + 1).to_string(), sx + 10, bar_y + 20, 25, slot_c);
                    if p.envanter[i].hasar > 0 {
                        let kisa_isim: String = p.envanter[i].isim.chars().take(9).collect();
                        d.draw_text(&kisa_isim, sx + 10, bar_y + 52, 14, p.envanter[i].get_color());
                        if p.envanter[i].fuzyon_seviyesi > 0 {
                            d.draw_text(
                                &format!("+{}", p.envanter[i].fuzyon_seviyesi),
                                sx + 54,
                                bar_y + 20,
                                20,
                                NEON_PEMBE,
                            );
                        }
                    } else {
                        d.draw_text("BOS", sx + 20, bar_y + 55, 15, Color::GRAY);
                    }
                }

                let mut boss_sira = 0;
                for z in &zombiler {
                    if z.tip == ZombiTipi::Boss || z.tip == ZombiTipi::Mutant {
                        let bw = 640;
                        let bx = (genislik - bw) / 2;
                        let by = 42 + (boss_sira * 54);
                        let baslik = if z.tip == ZombiTipi::Boss && dalga >= 10 {
                            "MEGA MUTANT LIDERI"
                        } else if z.tip == ZombiTipi::Boss {
                            "MUTANT LIDERI"
                        } else {
                            "ELIT MUTANT"
                        };
                        ciz_efektli_boss_bari(&mut d, bx, by, bw, 34, z, baslik, global_zaman);
                        boss_sira += 1;
                    }
                }

                if dalga_gecis_sure > 0.0 {
                    ciz_dalga_gecisi(
                        &mut d,
                        genislik,
                        yukseklik,
                        dalga_gecis_sure,
                        dalga_gecis_max,
                        &dalga_gecis_baslik,
                        &dalga_gecis_alt,
                        dalga_gecis_renk,
                        global_zaman,
                    );
                }

                if p.bomba_cd > 0.0 {
                    d.draw_text(&format!("BOMBA: {:.1}s", p.bomba_cd), bar_x, bar_y - 30, 20, Color::GRAY);
                } else {
                    d.draw_text("[G] BOMBA HAZIR", bar_x, bar_y - 30, 20, NEON_TURUNCU);
                }

                if bolunme_animasyonu < 1.0 {
                    let t = 1.0 - (1.0 - bolunme_animasyonu).powi(3);
                    let yari_yukseklik = yukseklik as f32 / 2.0;
                    let kayma = yari_yukseklik * t;

                    let ust_y = -kayma;
                    d.draw_rectangle(0, ust_y as i32, genislik, yari_yukseklik as i32, Color::new(5, 5, 10, 255));
                    d.draw_line_ex(
                        Vector2::new(0.0, ust_y + yari_yukseklik),
                        Vector2::new(genislik as f32, ust_y + yari_yukseklik),
                        4.0,
                        NIGHT_RED,
                    );

                    let alt_y = yari_yukseklik + kayma;
                    d.draw_rectangle(0, alt_y as i32, genislik, yari_yukseklik as i32 + 2, Color::new(5, 5, 10, 255));
                    d.draw_line_ex(
                        Vector2::new(0.0, alt_y),
                        Vector2::new(genislik as f32, alt_y),
                        4.0,
                        NIGHT_RED,
                    );
                }
            }

            OyunDurumu::Duraklatildi => {
                ciz_oyun_dunyasi(
                    &mut d,
                    kam,
                    genislik,
                    yukseklik,
                    ayar_bol_kan,
                    oyun_modu,
                    &kan_lekeleri,
                    &yanik_izleri,
                    &asit_havuzlari,
                    &engeller,
                    &kutular,
                    &portallar,
                    &zombiler,
                    &p,
                    mouse_dunya,
                    global_zaman,
                    &player_texture,
                    &mermiler,
                    &kovanlar,
                    &sok_dalgalari,
                    &yildirimlar,
                    &lazer_izleri,
                    &isik_sutunlari,
                    &ruzgar_cizgileri,
                    &partikuller,
                    &bombalar,
                    &yazilar,
                    &hasar_yazilari,
                );
                d.draw_rectangle(0, 0, genislik, yukseklik, Color::new(0, 0, 0, 200));
                ciz_teknolojik_yazi(&mut d, "OYUN DURDURULDU", genislik / 2 - 220, yukseklik / 2 - 50, 60, NEON_SARI);
                d.draw_text("[ESC] DEVAM ET", genislik / 2 - 100, yukseklik / 2 + 30, 25, Color::WHITE);
                d.draw_text("[Q] KAYDET & CIK", genislik / 2 - 110, yukseklik / 2 + 70, 25, NEON_KIRMIZI);

                if !durum_degisti {
                    if d.is_key_pressed(KeyboardKey::KEY_ESCAPE) {
                        durum = OyunDurumu::Oynuyor;
                    } else if d.is_key_pressed(KeyboardKey::KEY_Q) {
                        guvenli_kaydet(&kayit_dosyasi, &p, dalga, toplam_oldurme, oyun_modu);
                        durum = OyunDurumu::Lobi;
                    }
                }
            }

            OyunDurumu::OyunBitti => {
                ciz_lobi_efektleri(&mut d, &lobi_parcaciklari, global_zaman, genislik, yukseklik);
                draw_scanlines(&mut d, genislik, yukseklik);
                d.draw_rectangle(0, 0, genislik, yukseklik, NEON_KIRMIZI.alpha(0.35));
                ciz_teknolojik_yazi(&mut d, "OPERASYON BASARISIZ", genislik / 2 - 400, yukseklik / 2 - 150, 75, NEON_KIRMIZI);
                d.draw_text(&format!("TOPLAM LES: {}", toplam_oldurme), genislik / 2 - 150, yukseklik / 2 - 50, 40, NEON_YESIL);

                if !durum_degisti
                    && ciz_buton(&mut d, Rectangle::new(genislik as f32 / 2.0 - 150.0, yukseklik as f32 / 2.0 + 50.0, 300.0, 60.0), "TEKRAR DENE", NEON_YESIL, mouse_ekran, &ses)
                {
                    let (c1, c2, c3, c4) = (p.govde_rengi, p.canta_rengi, p.goz_rengi, p.glow_rengi);
                    p = Oyuncu::yeni(Vector2::new(0.0, 50.0));
                    p.govde_rengi = c1;
                    p.canta_rengi = c2;
                    p.goz_rengi = c3;
                    p.glow_rengi = c4;
                    dalga = 1;
                    toplam_oldurme = 0;
                    zombiler.clear();
                    asit_havuzlari.clear();
                    kutular.clear();
                    mermiler.clear();
                    kan_lekeleri.clear();
                    yanik_izleri.clear();
                    bombalar.clear();
                    yuklemeden_oyuna = false;
                    harita_yukleme_ilerleme = 0.0;
                    durum = OyunDurumu::HaritaHazirlaniyor;
                } else if !durum_degisti
                    && ciz_buton(&mut d, Rectangle::new(genislik as f32 / 2.0 - 150.0, yukseklik as f32 / 2.0 + 130.0, 300.0, 60.0), "LOBIYE DON", Color::WHITE, mouse_ekran, &ses)
                {
                    durum = OyunDurumu::Lobi;
                }
            }

            OyunDurumu::Fuzyon => {
                draw_scanlines(&mut d, genislik, yukseklik);
                d.draw_rectangle(0, 0, genislik, yukseklik, Color::new(12, 8, 22, 245));
                ciz_teknolojik_yazi(&mut d, "SILAH FUZYONLAMA MERKEZI", 60, 35, 48, NEON_PEMBE);
                d.draw_text(
                    "Envanterindeki ayni isim ve ayni seviyedeki 2 silahi birlestirerek (+1, +2...) guclendir!",
                    60,
                    92,
                    20,
                    Color::LIGHTGRAY,
                );

                let slot_w = 340.0;
                let slot_h = 210.0;
                let bas_x = (genislik as f32 - (slot_w * 3.0 + 60.0)) / 2.0;
                let bas_y = 160.0;
                let eslesme = fuzyon_eslesmesi_bul(&p.envanter);

                for idx in 0..3 {
                    let sx = bas_x + idx as f32 * (slot_w + 30.0);
                    let rec = Rectangle::new(sx, bas_y, slot_w, slot_h);
                    let eslesti = match eslesme {
                        Some((a, b)) => idx == a || idx == b,
                        None => false,
                    };
                    let cerceve = if eslesti {
                        NEON_PEMBE
                    } else if p.envanter[idx].hasar > 0 {
                        p.envanter[idx].get_color()
                    } else {
                        Color::DARKGRAY
                    };

                    d.draw_rectangle_rec(
                        rec,
                        if eslesti {
                            NEON_PEMBE.alpha(0.16)
                        } else {
                            Color::new(20, 22, 34, 255)
                        },
                    );
                    d.draw_rectangle_lines_ex(rec, if eslesti { 3.5 } else { 2.0 }, cerceve);
                    d.draw_text(&format!("SLOT {}", idx + 1), sx as i32 + 18, bas_y as i32 + 16, 20, Color::GRAY);

                    if p.envanter[idx].hasar > 0 {
                        ciz_teknolojik_yazi(
                            &mut d,
                            &p.envanter[idx].gorunen_isim(),
                            sx as i32 + 18,
                            bas_y as i32 + 52,
                            24,
                            p.envanter[idx].get_color(),
                        );
                        d.draw_text(
                            &format!("HASAR: {}", p.envanter[idx].hasar),
                            sx as i32 + 18,
                            bas_y as i32 + 95,
                            19,
                            Color::WHITE,
                        );
                        d.draw_text(
                            &format!("ATIS HIZI: {:.3}s", p.envanter[idx].atis_hizi),
                            sx as i32 + 18,
                            bas_y as i32 + 125,
                            19,
                            NEON_MAVI,
                        );
                        d.draw_text(
                            &format!("MERMI SAYISI: {}", p.envanter[idx].mermi_sayisi),
                            sx as i32 + 18,
                            bas_y as i32 + 155,
                            19,
                            NEON_SARI,
                        );
                    } else {
                        d.draw_text("BOS SLOT", sx as i32 + 105, bas_y as i32 + 95, 24, Color::DARKGRAY);
                    }
                }

                let panel_y = 415.0;
                if let Some((slot_a, slot_b)) = eslesme {
                    let mut onizleme = p.envanter[slot_a].clone();
                    onizleme.fuzyon_yukselt();

                    ciz_teknolojik_yazi(
                        &mut d,
                        &format!(
                            "ESLESME BULUNDU: SLOT {} + SLOT {}  ->  {}",
                            slot_a + 1,
                            slot_b + 1,
                            onizleme.gorunen_isim()
                        ),
                        bas_x as i32,
                        panel_y as i32,
                        26,
                        NEON_YESIL,
                    );
                    d.draw_text(
                        &format!(
                            "YENI STATLAR:  HASAR {} (+60%)  |  HIZ {:.3}s (%14 HIZLI)  |  MERMI {}",
                            onizleme.hasar, onizleme.atis_hizi, onizleme.mermi_sayisi
                        ),
                        bas_x as i32,
                        panel_y as i32 + 40,
                        20,
                        NEON_SARI,
                    );

                    let btn_fuzyon = Rectangle::new(genislik as f32 / 2.0 - 180.0, panel_y + 95.0, 360.0, 64.0);
                    if !durum_degisti
                        && (ciz_buton(&mut d, btn_fuzyon, "FUZYONLA (UCRETSIZ)", NEON_PEMBE, mouse_ekran, &ses)
                            || d.is_key_pressed(KeyboardKey::KEY_ENTER)
                            || d.is_key_pressed(KeyboardKey::KEY_SPACE))
                    {
                        p.envanter[slot_a].fuzyon_yukselt();
                        p.envanter[slot_b] = Silah::bos();
                        p.aktif_slot = slot_a;
                        ses.cal_levelup();
                        yazilar.push(Yazi {
                            poz: p.poz - Vector2::new(70.0, 50.0),
                            metin: format!("FUZYON: {}!", p.envanter[slot_a].gorunen_isim()),
                            omur: 2.4,
                            renk: NEON_PEMBE,
                            boyut: 36,
                        });
                    } else {
                        ciz_buton_gorsel(&mut d, btn_fuzyon, "FUZYONLA (UCRETSIZ)", NEON_PEMBE, mouse_ekran);
                    }
                } else {
                    ciz_teknolojik_yazi(
                        &mut d,
                        "FUZYON ICIN UYGUN ESLESME YOK!",
                        bas_x as i32,
                        panel_y as i32 + 10,
                        28,
                        NEON_KIRMIZI,
                    );
                    d.draw_text(
                        "Marketten ayni silahtan 2 adet alip farkli slotlara koydugunda burada birlestirebilirsin.",
                        bas_x as i32,
                        panel_y as i32 + 52,
                        20,
                        Color::LIGHTGRAY,
                    );
                }

                let btn_market = Rectangle::new(60.0, yukseklik as f32 - 80.0, 240.0, 50.0);
                if !durum_degisti && ciz_buton(&mut d, btn_market, "[B] MARKETE GIT", NEON_SARI, mouse_ekran, &ses) {
                    durum = OyunDurumu::Market;
                    durum_degisti = true;
                } else {
                    ciz_buton_gorsel(&mut d, btn_market, "[B] MARKETE GIT", NEON_SARI, mouse_ekran);
                }

                let btn_don = Rectangle::new(genislik as f32 - 300.0, yukseklik as f32 - 80.0, 240.0, 50.0);
                if !durum_degisti
                    && (ciz_buton(&mut d, btn_don, "[V / ESC] DON", NEON_YESIL, mouse_ekran, &ses)
                        || d.is_key_pressed(KeyboardKey::KEY_V)
                        || d.is_key_pressed(KeyboardKey::KEY_ESCAPE))
                {
                    durum = OyunDurumu::Oynuyor;
                } else {
                    ciz_buton_gorsel(&mut d, btn_don, "[V / ESC] DON", NEON_YESIL, mouse_ekran);
                }
            }

            OyunDurumu::Market | OyunDurumu::SlotSecimi => {
                draw_scanlines(&mut d, genislik, yukseklik);
                d.draw_rectangle(0, 0, genislik, yukseklik, Color::new(10, 10, 20, 240));
                ciz_teknolojik_yazi(&mut d, "CEPHANELIK (40 SILAH)", 60, 35, 52, NEON_SARI);
                d.draw_text(&format!("BAKIYE: {} TL", p.para), genislik - 420, 45, 38, NEON_YESIL);

                d.draw_text(&format!("[Z] HASAR ARTTIR (+8) ({})", p.hasar_seviyesi), 60, 105, 19, Color::WHITE);
                let hasar_tik = ciz_buton(&mut d, Rectangle::new(60.0, 132.0, 220.0, 36.0), "GELISTIR (500 TL)", if p.para >= 500 { NEON_MAVI } else { Color::GRAY }, mouse_ekran, &ses);
                if (hasar_tik || (durum == OyunDurumu::Market && d.is_key_pressed(KeyboardKey::KEY_Z))) && p.para >= 500 {
                    p.para -= 500;
                    p.hasar_seviyesi += 1;
                    ses.cal_levelup();
                }

                d.draw_text(&format!("[X] HIZ ARTTIR (+0.45) ({})", p.hiz_seviyesi), 320, 105, 19, Color::WHITE);
                let hiz_tik = ciz_buton(&mut d, Rectangle::new(320.0, 132.0, 220.0, 36.0), "GELISTIR (350 TL)", if p.para >= 350 { NEON_MAVI } else { Color::GRAY }, mouse_ekran, &ses);
                if (hiz_tik || (durum == OyunDurumu::Market && d.is_key_pressed(KeyboardKey::KEY_X))) && p.para >= 350 {
                    p.para -= 350;
                    p.hiz_seviyesi += 1;
                    ses.cal_levelup();
                }

                d.draw_text("[C] ILK YARDIM (+60 CAN)", 580, 105, 19, Color::WHITE);
                let can_tik = ciz_buton(&mut d, Rectangle::new(580.0, 132.0, 220.0, 36.0), "IYILESTIR (200 TL)", if p.para >= 200 { NEON_YESIL } else { Color::GRAY }, mouse_ekran, &ses);
                if (can_tik || (durum == OyunDurumu::Market && d.is_key_pressed(KeyboardKey::KEY_C))) && p.para >= 200 {
                    p.para -= 200;
                    p.can = (p.can + 60.0).min(p.max_can);
                    ses.cal_levelup();
                }

                let fuzyon_var = fuzyon_eslesmesi_bul(&p.envanter).is_some();
                d.draw_text(
                    if fuzyon_var { "[V] ESLESME HAZIR!" } else { "[V] SILAH BIRLESTIR" },
                    840,
                    105,
                    19,
                    if fuzyon_var { NEON_PEMBE } else { Color::LIGHTGRAY },
                );
                let fuzyon_btn = Rectangle::new(840.0, 132.0, 250.0, 36.0);
                if !durum_degisti
                    && (ciz_buton(
                        &mut d,
                        fuzyon_btn,
                        "FUZYON MERKEZI",
                        if fuzyon_var { NEON_PEMBE } else { NEON_MOR },
                        mouse_ekran,
                        &ses,
                    ) || (durum == OyunDurumu::Market && d.is_key_pressed(KeyboardKey::KEY_V)))
                {
                    durum = OyunDurumu::Fuzyon;
                    durum_degisti = true;
                } else {
                    ciz_buton_gorsel(
                        &mut d,
                        fuzyon_btn,
                        "FUZYON MERKEZI",
                        if fuzyon_var { NEON_PEMBE } else { NEON_MOR },
                        mouse_ekran,
                    );
                }

                if durum == OyunDurumu::Market {
                    let sayfa_basina = 10;
                    let toplam_sayfa = (market_silahlari.len() + sayfa_basina - 1) / sayfa_basina;
                    if market_sayfa >= toplam_sayfa {
                        market_sayfa = 0;
                    }

                    if !durum_degisti {
                        if d.is_key_pressed(KeyboardKey::KEY_LEFT) && market_sayfa > 0 {
                            market_sayfa -= 1;
                            ses.cal_tik();
                        } else if d.is_key_pressed(KeyboardKey::KEY_RIGHT) && market_sayfa + 1 < toplam_sayfa {
                            market_sayfa += 1;
                            ses.cal_tik();
                        }
                    }

                    let bas_indeks = market_sayfa * sayfa_basina;
                    let bit_indeks = (bas_indeks + sayfa_basina).min(market_silahlari.len());

                    let kart_w = ((genislik as f32 - 200.0) / 5.0).clamp(210.0, 270.0);
                    let kart_h = 152.0;
                    let aralik_x = 20.0;
                    let aralik_y = 20.0;
                    let bas_x = (genislik as f32 - (kart_w * 5.0 + aralik_x * 4.0)) / 2.0;
                    let bas_y = 195.0;

                    for (yerel_i, s) in market_silahlari[bas_indeks..bit_indeks].iter().enumerate() {
                        let sutun = (yerel_i % 5) as f32;
                        let satir = (yerel_i / 5) as f32;
                        let kutu = Rectangle::new(
                            bas_x + sutun * (kart_w + aralik_x),
                            bas_y + satir * (kart_h + aralik_y),
                            kart_w,
                            kart_h,
                        );
                        let hover = kutu.check_collision_point_rec(mouse_ekran);
                        let border_col = s.get_color();
                        d.draw_rectangle_rec(
                            kutu,
                            if hover {
                                Color::new(40, 42, 65, 255)
                            } else {
                                Color::new(22, 24, 36, 255)
                            },
                        );
                        d.draw_rectangle_lines_ex(kutu, if hover { 3.5 } else { 2.0 }, border_col);
                        d.draw_text(&s.isim, kutu.x as i32 + 12, kutu.y as i32 + 12, 20, border_col);
                        d.draw_text(
                            &format!("HASAR: {} | HIZ: {:.2}s", s.hasar, s.atis_hizi),
                            kutu.x as i32 + 12,
                            kutu.y as i32 + 44,
                            15,
                            Color::LIGHTGRAY,
                        );
                        let ozellik = if !s.ozel.etiket().is_empty() {
                            s.ozel.etiket()
                        } else if s.mermi_sayisi > 1 {
                            "[COKLU SACMA]"
                        } else if s.otomatik {
                            "[OTOMATIK]"
                        } else {
                            "[TEKLI]"
                        };
                        d.draw_text(ozellik, kutu.x as i32 + 12, kutu.y as i32 + 68, 14, NEON_MAVI);
                        d.draw_text(&format!("{} TL", s.fiyat), kutu.x as i32 + 12, kutu.y as i32 + 112, 23, NEON_SARI);

                        if !durum_degisti && hover && d.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT) && p.para >= s.fiyat {
                            secilen_silah = s.clone();
                            durum = OyunDurumu::SlotSecimi;
                            durum_degisti = true;
                            ses.cal_tik();
                        }
                    }

                    let nav_y = bas_y + (kart_h + aralik_y) * 2.0 + 14.0;
                    let btn_w = 56.0;
                    let btn_h = 46.0;
                    let gap = 12.0;
                    let toplam_nav_w = (toplam_sayfa as f32 + 2.0) * btn_w + (toplam_sayfa as f32 + 1.0) * gap;
                    let nav_x = (genislik as f32 - toplam_nav_w) / 2.0;

                    let sol_renk = if market_sayfa > 0 { NEON_MAVI } else { Color::DARKGRAY };
                    let sol_rec = Rectangle::new(nav_x, nav_y, btn_w, btn_h);
                    if !durum_degisti && ciz_buton(&mut d, sol_rec, "<", sol_renk, mouse_ekran, &ses) && market_sayfa > 0 {
                        market_sayfa -= 1;
                    } else {
                        ciz_buton_gorsel(&mut d, sol_rec, "<", sol_renk, mouse_ekran);
                    }

                    for p_idx in 0..toplam_sayfa {
                        let px = nav_x + ((p_idx + 1) as f32) * (btn_w + gap);
                        let p_rec = Rectangle::new(px, nav_y, btn_w, btn_h);
                        let aktif_mi = market_sayfa == p_idx;
                        let p_renk = if aktif_mi { NEON_SARI } else { Color::LIGHTGRAY };
                        if aktif_mi {
                            d.draw_rectangle_rec(p_rec, NEON_SARI.alpha(0.22));
                        }
                        if !durum_degisti
                            && ciz_buton(&mut d, p_rec, &(p_idx + 1).to_string(), p_renk, mouse_ekran, &ses)
                        {
                            market_sayfa = p_idx;
                        } else {
                            ciz_buton_gorsel(&mut d, p_rec, &(p_idx + 1).to_string(), p_renk, mouse_ekran);
                        }
                    }

                    let sag_x = nav_x + ((toplam_sayfa + 1) as f32) * (btn_w + gap);
                    let sag_renk = if market_sayfa + 1 < toplam_sayfa { NEON_MAVI } else { Color::DARKGRAY };
                    let sag_rec = Rectangle::new(sag_x, nav_y, btn_w, btn_h);
                    if !durum_degisti
                        && ciz_buton(&mut d, sag_rec, ">", sag_renk, mouse_ekran, &ses)
                        && market_sayfa + 1 < toplam_sayfa
                    {
                        market_sayfa += 1;
                    } else {
                        ciz_buton_gorsel(&mut d, sag_rec, ">", sag_renk, mouse_ekran);
                    }

                    d.draw_text(
                        &format!("SAYFA {} / {}", market_sayfa + 1, toplam_sayfa),
                        (sag_x + btn_w + 22.0) as i32,
                        (nav_y + 13.0) as i32,
                        20,
                        NEON_MAVI,
                    );

                    d.draw_text("[B] veya [ESC] OYUNA DON", 60, yukseklik - 45, 22, Color::LIGHTGRAY);
                    if !durum_degisti && (d.is_key_pressed(KeyboardKey::KEY_B) || d.is_key_pressed(KeyboardKey::KEY_ESCAPE)) {
                        durum = OyunDurumu::Oynuyor;
                    }
                } else {
                    d.draw_rectangle(0, 0, genislik, yukseklik, Color::new(0, 0, 0, 230));
                    let (box_w, box_h) = (600, 500);
                    let (box_x, box_y) = ((genislik - box_w) / 2, (yukseklik - box_h) / 2);
                    d.draw_rectangle(box_x, box_y, box_w, box_h, Color::new(30, 30, 45, 255));
                    d.draw_rectangle_lines_ex(Rectangle::new(box_x as f32, box_y as f32, box_w as f32, box_h as f32), 4.0, NEON_MAVI);
                    ciz_teknolojik_yazi(&mut d, "SILAH KUSAN", box_x + 160, box_y + 40, 45, Color::WHITE);
                    d.draw_text(&secilen_silah.isim, box_x + 190, box_y + 100, 30, secilen_silah.get_color());

                    let slot_keys = [KeyboardKey::KEY_ONE, KeyboardKey::KEY_TWO, KeyboardKey::KEY_THREE];
                    for slot_idx in 0..3 {
                        let btn_y = box_y + 170 + (slot_idx as i32 * 80);
                        let mevcut_yazi = if p.envanter[slot_idx].hasar > 0 {
                            format!("[{}] {}", slot_idx + 1, p.envanter[slot_idx].gorunen_isim())
                        } else {
                            format!("[{}] SLOT {} (BOS)", slot_idx + 1, slot_idx + 1)
                        };
                        let tiklandi = ciz_buton(
                            &mut d,
                            Rectangle::new((box_x + 110) as f32, btn_y as f32, 380.0, 60.0),
                            &mevcut_yazi,
                            NEON_YESIL,
                            mouse_ekran,
                            &ses,
                        );
                        if !durum_degisti && (tiklandi || d.is_key_pressed(slot_keys[slot_idx])) {
                            p.envanter[slot_idx] = secilen_silah.clone();
                            p.para -= secilen_silah.fiyat;
                            durum = OyunDurumu::Market;
                            durum_degisti = true;
                            ses.cal_levelup();
                        }
                    }

                    d.draw_text("[ESC] IPTAL", box_x + 230, box_y + 430, 25, Color::GRAY);
                    if !durum_degisti && d.is_key_pressed(KeyboardKey::KEY_ESCAPE) {
                        durum = OyunDurumu::Market;
                    }
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn zombi_olum_odulleri(
    z: &Zombi,
    p: &mut Oyuncu,
    oyun_modu: OyunModu,
    toplam_oldurme: &mut i32,
    kombo: &mut i32,
    kombo_sure: &mut f32,
    kombo_scale: &mut f32,
    sok_dalgalari: &mut Vec<SokDalgasi>,
    isik_sutunlari: &mut Vec<IsikSutunu>,
    yazilar: &mut Vec<Yazi>,
    hasar_yazilari: &mut Vec<UcanYazi>,
    partikuller: &mut Vec<Parcacik>,
    yanik_izleri: &mut Vec<YanikIzi>,
    ekran_flas_renk: &mut Color,
    ekran_flas_alfa: &mut f32,
    sarsinti: &mut f32,
    hitstop: &mut f32,
    ses: &mut SesMotoru,
    rng: &mut impl Rng,
) {
    let is_boss = z.tip == ZombiTipi::Boss || z.tip == ZombiTipi::Mutant;
    let odul_carpani = if oyun_modu == OyunModu::KaosModu { 2 } else { 1 };
    let kombo_bonusu = (*kombo / 5).min(3);
    let temel_para = if z.tip == ZombiTipi::Boss {
        450
    } else if z.boyut_base > 25.0 {
        110
    } else {
        28
    };
    p.para += (temel_para + kombo_bonusu * 8) * odul_carpani;
    p.xp += (if z.tip == ZombiTipi::Tank { 55.0 } else { 24.0 }) * odul_carpani as f32;
    *toplam_oldurme += 1;
    kombo_arttir(kombo, kombo_sure, kombo_scale, z.poz, sok_dalgalari, yazilar);

    if oyun_modu == OyunModu::ZehirliSavas {
        let can_kazanci = match z.tip {
            ZombiTipi::Boss => 60.0,
            ZombiTipi::Mutant | ZombiTipi::Tank => 24.0,
            _ => 12.0,
        };
        p.can = (p.can + can_kazanci).min(p.max_can);
        hasar_yazilari.push(UcanYazi {
            poz: p.poz - Vector2::new(0.0, 35.0),
            metin: format!("+{} CAN", can_kazanci as i32),
            omur: 0.9,
            max_omur: 0.9,
            renk: ZEHIR_YESILI,
            hiz_x: 0.0,
            hiz_y: 2.5,
            boyut: 24,
        });
        efekt_patlamasi(p.poz, ZEHIR_YESILI, 12, partikuller, rng);
    }

    if p.xp >= p.max_xp {
        p.level += 1;
        p.xp -= p.max_xp;
        p.max_xp *= 1.22;
        p.can = (p.can + 50.0).min(p.max_can);
        isik_sutunu_ekle(isik_sutunlari, p.poz, 140.0, NEON_SARI, 1.0);
        sok_dalgasi_ekle(sok_dalgalari, p.poz, 380.0, 9.0, NEON_SARI, 0.65);
        *ekran_flas_renk = NEON_SARI;
        *ekran_flas_alfa = 0.25;
        yazilar.push(Yazi {
            poz: p.poz,
            metin: "SEVIYE ATLADIN!".to_string(),
            omur: 3.0,
            renk: NEON_SARI,
            boyut: 52,
        });
        efekt_patlamasi(p.poz, NEON_SARI, 120, partikuller, rng);
        *sarsinti = 24.0;
        ses.cal_levelup();
    }

    p.ulti_enerji = (p.ulti_enerji + 10.0).min(100.0);

    if is_boss {
        isik_sutunu_ekle(isik_sutunlari, z.poz, 180.0, NEON_YESIL, 1.2);
        patlama_bam_gum(
            z.poz,
            NEON_YESIL,
            NEON_SARI,
            200,
            580.0,
            partikuller,
            sok_dalgalari,
            yanik_izleri,
            ekran_flas_renk,
            ekran_flas_alfa,
            sarsinti,
            rng,
        );
        *hitstop = 0.045;
    } else {
        efekt_patlamasi(z.poz, z.renk, 38, partikuller, rng);
        sok_dalgasi_ekle(sok_dalgalari, z.poz, z.boyut_base * 3.8, 4.8, z.renk, 0.34);
    }

    if z.tip == ZombiTipi::Kamikaze {
        ses.cal_patlama();
        patlama_bam_gum(
            z.poz,
            NEON_TURUNCU,
            NEON_KIRMIZI,
            95,
            270.0,
            partikuller,
            sok_dalgalari,
            yanik_izleri,
            ekran_flas_renk,
            ekran_flas_alfa,
            sarsinti,
            rng,
        );
        if p.poz.distance_to(z.poz) < 200.0 {
            p.can -= 30.0;
            p.hasar_flas = 1.0;
        }
    }
}

fn mod_baslangic_uygula(p: &mut Oyuncu, oyun_modu: OyunModu) {
    match oyun_modu {
        OyunModu::TekAtis => {
            p.max_can = 40.0;
            p.can = 40.0;
        }
        OyunModu::BossHucumu => {
            p.para = p.para.max(2500);
        }
        OyunModu::KaosModu => {
            p.para = p.para.max(2200);
        }
        _ => {}
    }
}

fn ciz_gercekci_engel(d: &mut impl RaylibDraw, e: &Engel, vurgu_renk: Color) {
    let r = Rectangle::new(e.poz.x, e.poz.y, e.genislik, e.yukseklik);

    d.draw_rectangle(
        (e.poz.x + 10.0) as i32,
        (e.poz.y + 12.0) as i32,
        e.genislik as i32,
        e.yukseklik as i32,
        Color::new(0, 0, 0, 145),
    );

    match e.tip {
        EngelTipi::BetonBlok => {
            d.draw_rectangle_rec(r, Color::new(34, 38, 48, 255));
            let ic = Rectangle::new(e.poz.x + 8.0, e.poz.y + 8.0, e.genislik - 16.0, e.yukseklik - 16.0);
            d.draw_rectangle_rec(ic, Color::new(48, 54, 68, 255));
            d.draw_rectangle_lines_ex(ic, 1.5, Color::new(82, 92, 112, 200));

            let serit_y = (e.poz.y + e.yukseklik - 10.0) as i32;
            let mut sx = (e.poz.x + 8.0) as i32;
            let mut sari = true;
            while sx < (e.poz.x + e.genislik - 14.0) as i32 {
                let gen = 14.min((e.poz.x + e.genislik - 8.0) as i32 - sx);
                d.draw_rectangle(
                    sx,
                    serit_y,
                    gen,
                    5,
                    if sari { NEON_SARI.alpha(0.75) } else { Color::new(20, 20, 25, 255) },
                );
                sari = !sari;
                sx += 14;
            }
        }

        EngelTipi::Konteyner => {
            d.draw_rectangle_rec(r, Color::new(24, 34, 46, 255));
            let ic = Rectangle::new(e.poz.x + 6.0, e.poz.y + 6.0, e.genislik - 12.0, e.yukseklik - 12.0);
            d.draw_rectangle_rec(ic, Color::new(32, 46, 62, 255));

            if e.genislik >= e.yukseklik {
                let mut x = (e.poz.x + 16.0) as i32;
                while x < (e.poz.x + e.genislik - 12.0) as i32 {
                    d.draw_line(x, (e.poz.y + 8.0) as i32, x, (e.poz.y + e.yukseklik - 8.0) as i32, Color::new(18, 26, 36, 230));
                    d.draw_line(x + 2, (e.poz.y + 8.0) as i32, x + 2, (e.poz.y + e.yukseklik - 8.0) as i32, Color::new(62, 82, 106, 170));
                    x += 18;
                }
            } else {
                let mut y = (e.poz.y + 16.0) as i32;
                while y < (e.poz.y + e.yukseklik - 12.0) as i32 {
                    d.draw_line((e.poz.x + 8.0) as i32, y, (e.poz.x + e.genislik - 8.0) as i32, y, Color::new(18, 26, 36, 230));
                    d.draw_line((e.poz.x + 8.0) as i32, y + 2, (e.poz.x + e.genislik - 8.0) as i32, y + 2, Color::new(62, 82, 106, 170));
                    y += 18;
                }
            }
        }

        EngelTipi::Jenerator => {
            d.draw_rectangle_rec(r, Color::new(20, 24, 34, 255));
            let ic = Rectangle::new(e.poz.x + 10.0, e.poz.y + 10.0, e.genislik - 20.0, e.yukseklik - 20.0);
            d.draw_rectangle_rec(ic, Color::new(28, 34, 48, 255));
            let merkez = Vector2::new(e.poz.x + e.genislik * 0.5, e.poz.y + e.yukseklik * 0.5);
            let cekirdek_r = (e.genislik.min(e.yukseklik) * 0.24).clamp(12.0, 32.0);
            d.draw_circle_v(merkez, cekirdek_r + 4.0, Color::new(14, 16, 22, 255));
            d.draw_circle_v(merkez, cekirdek_r, vurgu_renk.alpha(0.55));
            d.draw_circle_lines(merkez.x as i32, merkez.y as i32, cekirdek_r + 4.0, vurgu_renk);
        }

        EngelTipi::DuvarBarikat => {
            d.draw_rectangle_rec(r, Color::new(38, 34, 36, 255));
            let ic = Rectangle::new(e.poz.x + 7.0, e.poz.y + 7.0, e.genislik - 14.0, e.yukseklik - 14.0);
            d.draw_rectangle_rec(ic, Color::new(54, 48, 52, 255));
            d.draw_line_ex(
                Vector2::new(e.poz.x + 10.0, e.poz.y + 10.0),
                Vector2::new(e.poz.x + e.genislik - 10.0, e.poz.y + e.yukseklik - 10.0),
                3.0,
                Color::new(28, 25, 28, 220),
            );
            d.draw_line_ex(
                Vector2::new(e.poz.x + e.genislik - 10.0, e.poz.y + 10.0),
                Vector2::new(e.poz.x + 10.0, e.poz.y + e.yukseklik - 10.0),
                3.0,
                Color::new(28, 25, 28, 220),
            );
        }
    }

    d.draw_rectangle_lines_ex(r, 2.5, vurgu_renk.alpha(0.55));
    let percin_renk = Color::new(130, 142, 165, 220);
    d.draw_circle((e.poz.x + 7.0) as i32, (e.poz.y + 7.0) as i32, 2.8, percin_renk);
    d.draw_circle((e.poz.x + e.genislik - 7.0) as i32, (e.poz.y + 7.0) as i32, 2.8, percin_renk);
    d.draw_circle((e.poz.x + 7.0) as i32, (e.poz.y + e.yukseklik - 7.0) as i32, 2.8, percin_renk);
    d.draw_circle((e.poz.x + e.genislik - 7.0) as i32, (e.poz.y + e.yukseklik - 7.0) as i32, 2.8, percin_renk);
}

#[allow(clippy::too_many_arguments)]
fn ciz_oyun_dunyasi(
    d: &mut RaylibDrawHandle,
    kam: Camera2D,
    genislik: i32,
    yukseklik: i32,
    ayar_bol_kan: bool,
    oyun_modu: OyunModu,
    kan_lekeleri: &[KanLekesi],
    yanik_izleri: &[YanikIzi],
    asit_havuzlari: &[AsitHavuzu],
    engeller: &[Engel],
    kutular: &[Kutu],
    portallar: &[SpawnPortal],
    zombiler: &[Zombi],
    p: &Oyuncu,
    mouse_dunya: Vector2,
    global_zaman: f32,
    player_texture: &Option<Texture2D>,
    mermiler: &[Mermi],
    kovanlar: &[Kovan],
    sok_dalgalari: &[SokDalgasi],
    yildirimlar: &[YildirimArki],
    lazer_izleri: &[LazerIz],
    isik_sutunlari: &[IsikSutunu],
    ruzgar_cizgileri: &[RuzgarCizgisi],
    partikuller: &[Parcacik],
    bombalar: &[Bomba],
    yazilar: &[Yazi],
    hasar_yazilari: &[UcanYazi],
) {
    let mut d2 = d.begin_mode2D(kam);
    let grid = 150.0;
    let grid_x = (kam.target.x / grid).floor() * grid - genislik as f32;
    let grid_y = (kam.target.y / grid).floor() * grid - yukseklik as f32;
    let izgara_rengi = match oyun_modu {
        OyunModu::ZehirliSavas => ZEHIR_IZGARA,
        OyunModu::KaosModu | OyunModu::BossHucumu => KAOS_IZGARA,
        OyunModu::SonsuzKabus => KABUS_IZGARA,
        _ => RENK_IZGARA,
    };

    let mut x = grid_x;
    while x < grid_x + genislik as f32 * 2.0 {
        d2.draw_line_v(Vector2::new(x, grid_y), Vector2::new(x, grid_y + yukseklik as f32 * 2.0), izgara_rengi);
        x += grid;
    }
    let mut y = grid_y;
    while y < grid_y + yukseklik as f32 * 2.0 {
        d2.draw_line_v(Vector2::new(grid_x, y), Vector2::new(grid_x + genislik as f32 * 2.0, y), izgara_rengi);
        y += grid;
    }

    for iz in yanik_izleri {
        d2.draw_circle_v(iz.poz, iz.yaricap, Color::new(5, 5, 8, (iz.alfa * 190.0) as u8));
        d2.draw_circle_lines(
            iz.poz.x as i32,
            iz.poz.y as i32,
            iz.yaricap * 0.72,
            NEON_TURUNCU.alpha(iz.alfa * 0.25),
        );
    }

    if ayar_bol_kan {
        for k in kan_lekeleri {
            d2.draw_circle_v(k.poz, k.boyut, k.renk);
        }
    }

    for havuz in asit_havuzlari {
        let alfa = (havuz.omur / havuz.max_omur).clamp(0.0, 1.0);
        let nabiz = 1.0 + (global_zaman * 5.0 + havuz.poz.x * 0.05).sin() * 0.06;
        let r = havuz.yaricap * nabiz;
        d2.draw_circle_gradient(
            havuz.poz.x as i32,
            havuz.poz.y as i32,
            r * 1.15,
            ZEHIR_YESILI.alpha(alfa * 0.42),
            ZEHIR_YESILI.alpha(0.0),
        );
        d2.draw_circle_v(havuz.poz, r * 0.85, Color::new(30, 180, 30, (alfa * 135.0) as u8));
        d2.draw_circle_lines(
            havuz.poz.x as i32,
            havuz.poz.y as i32,
            r * 0.85,
            ZEHIR_YESILI.alpha(alfa * 0.85),
        );
    }

    for kv in kovanlar {
        let alfa = (kv.omur / 2.4).clamp(0.0, 1.0);
        let rec = Rectangle::new(kv.poz.x, kv.poz.y, 7.5, 3.4);
        d2.draw_rectangle_pro(rec, Vector2::new(3.75, 1.7), kv.rotasyon, NEON_SARI.alpha(alfa));
    }

    for pr in portallar {
        let oran = (pr.omur / pr.max_omur).clamp(0.0, 1.0);
        let aci = global_zaman * 420.0;
        let r = pr.yaricap * oran;
        d2.draw_circle_gradient(
            pr.poz.x as i32,
            pr.poz.y as i32,
            r * 1.2,
            pr.renk.alpha(oran * 0.45),
            pr.renk.alpha(0.0),
        );
        d2.draw_ring(pr.poz, r * 0.7, r, aci, aci + 250.0, 24, pr.renk.alpha(oran));
        d2.draw_ring(pr.poz, r * 0.35, r * 0.55, -aci * 1.4, -aci * 1.4 + 210.0, 20, Color::WHITE.alpha(oran * 0.8));
    }

    let engel_cerceve = oyun_modu.renk();
    for e in engeller {
        ciz_gercekci_engel(&mut d2, e, engel_cerceve);
    }

    for k in kutular {
        draw_glow_poly(&mut d2, k.poz, 4, 35.0, global_zaman * 90.0, NEON_YESIL);
    }

    for z in zombiler {
        ciz_zombi_sekli(&mut d2, z, p.poz, global_zaman);
    }

    for rz in ruzgar_cizgileri {
        let alfa = (rz.omur / rz.max_omur).clamp(0.0, 1.0);
        d2.draw_line_ex(rz.poz, rz.poz + rz.yon * rz.uzunluk, 2.5, rz.renk.alpha(alfa * 0.75));
    }

    ciz_oyuncu_sekli(&mut d2, p.poz, p, mouse_dunya, 1.0, global_zaman, player_texture);
    if p.yavaslama_sure > 0.0 {
        draw_glow_circle_lines(&mut d2, p.poz, 50.0, NEON_BUZ);
    }
    if p.ulti_aktif {
        draw_glow_circle_lines(&mut d2, p.poz, 60.0 + (global_zaman * 18.0).sin() * 5.0, NEON_SARI);
        d2.draw_ring(p.poz, 72.0, 76.0, global_zaman * 240.0, global_zaman * 240.0 + 210.0, 24, NEON_TURUNCU);
    }

    for st in isik_sutunlari {
        let alfa = (st.omur / st.max_omur).clamp(0.0, 1.0);
        let w = st.genislik * alfa;
        d2.draw_rectangle(
            (st.poz.x - w * 0.5) as i32,
            (st.poz.y - 1600.0) as i32,
            w as i32,
            1600,
            st.renk.alpha(alfa * 0.35),
        );
        d2.draw_rectangle(
            (st.poz.x - w * 0.2) as i32,
            (st.poz.y - 1600.0) as i32,
            (w * 0.4) as i32,
            1600,
            Color::WHITE.alpha(alfa * 0.55),
        );
        d2.draw_circle_gradient(st.poz.x as i32, st.poz.y as i32, w * 1.4, st.renk.alpha(alfa * 0.7), st.renk.alpha(0.0));
    }

    for lz in lazer_izleri {
        let alfa = (lz.omur / lz.max_omur).clamp(0.0, 1.0);
        d2.draw_line_ex(lz.baslangic, lz.bitis, lz.kalinlik * 2.4 * alfa, lz.renk.alpha(alfa * 0.4));
        d2.draw_line_ex(lz.baslangic, lz.bitis, lz.kalinlik * alfa, Color::WHITE.alpha(alfa));
    }

    for b in mermiler {
        if b.patlayici {
            draw_glow_circle(&mut d2, b.poz, 50.0, NEON_TURUNCU, 2);
            d2.draw_circle_lines(b.poz.x as i32, b.poz.y as i32, 25.0 + (global_zaman * 30.0).sin() * 5.0, NEON_TURUNCU);
        } else {
            let k_len = b.kuyruk_len;
            if k_len > 1 {
                for i in 0..(k_len - 1) {
                    let alpha = (i + 1) as f32 / k_len as f32;
                    d2.draw_line_ex(b.kuyruk[i], b.kuyruk[i + 1], (i + 1) as f32 * 1.8, b.renk.alpha(alpha));
                }
            }
            d2.draw_line_ex(b.poz, b.poz - b.yon * 36.0, 6.5, b.renk);
            d2.draw_circle_v(b.poz, 6.5, Color::WHITE);
        }
    }

    for sd in sok_dalgalari {
        let alfa = (sd.omur / sd.max_omur).clamp(0.0, 1.0);
        let ic = (sd.yaricap - sd.kalinlik * (0.4 + alfa * 0.6)).max(0.0);
        d2.draw_ring(sd.poz, ic, sd.yaricap, 0.0, 360.0, 48, sd.renk.alpha(alfa * 0.85));
        d2.draw_ring(
            sd.poz,
            (ic * 0.72).max(0.0),
            (sd.yaricap * 0.75).max(1.0),
            0.0,
            360.0,
            36,
            Color::WHITE.alpha(alfa * 0.45),
        );
    }

    for yl in yildirimlar {
        let alfa = (yl.omur / yl.max_omur).clamp(0.0, 1.0);
        for w in yl.noktalar.windows(2) {
            d2.draw_line_ex(w[0], w[1], yl.kalinlik * 2.2, yl.renk.alpha(alfa * 0.35));
            d2.draw_line_ex(w[0], w[1], yl.kalinlik, Color::WHITE.alpha(alfa));
        }
    }

    for pt in partikuller {
        let alfa = (pt.omur / pt.max_omur.max(0.01)).clamp(0.0, 1.0);
        match pt.sekil {
            ParcacikSekli::Kivilcim => {
                d2.draw_line_ex(
                    pt.poz,
                    pt.poz - pt.hiz * 0.45,
                    (pt.boyut * 0.45).max(1.5),
                    pt.renk.alpha(alfa),
                );
                d2.draw_circle_v(pt.poz, pt.boyut * 0.38, Color::WHITE.alpha(alfa * 0.85));
            }
            ParcacikSekli::Duman => {
                d2.draw_circle_v(pt.poz, pt.boyut, pt.renk.alpha(alfa * 0.45));
            }
            ParcacikSekli::Kare => {
                d2.draw_poly(pt.poz, 4, pt.boyut, pt.rotasyon, pt.renk.alpha(alfa));
            }
        }
    }

    for bomb in bombalar {
        let col = if (global_zaman % 0.2) < 0.1 { NEON_KIRMIZI } else { Color::WHITE };
        d2.draw_circle_v(bomb.poz, 11.0, col);
        d2.draw_circle_lines(bomb.poz.x as i32, bomb.poz.y as i32, 16.0 + (global_zaman * 24.0).sin() * 4.0, NEON_KIRMIZI);
        d2.draw_text(&format!("{:.1}", bomb.zamanlayici), bomb.poz.x as i32 - 10, bomb.poz.y as i32 - 25, 20, Color::WHITE);
    }

    for y in yazilar {
        d2.draw_text(&y.metin, y.poz.x as i32, y.poz.y as i32, y.boyut, y.renk);
    }
    for y in hasar_yazilari {
        let alpha = (y.omur / y.max_omur).clamp(0.0, 1.0);
        let pop = 1.0 + (1.0 - alpha).min(0.25) * 0.8;
        ciz_teknolojik_yazi(
            &mut d2,
            &y.metin,
            y.poz.x as i32,
            y.poz.y as i32,
            (y.boyut as f32 * pop) as i32,
            y.renk.alpha(alpha),
        );
    }
}

fn ciz_govde_kan_lekeleri(d: &mut impl RaylibDraw, merkez: Vector2, yaricap: f32, rot_rad: f32, can_orani: f32) {
    let hasar_orani = (1.0 - can_orani.clamp(0.0, 1.0)).clamp(0.0, 1.0);
    if hasar_orani <= 0.04 {
        return;
    }

    let leke_sayisi = ((hasar_orani * (KAN_LEKE_NOKTALARI.len() as f32 + 1.0)).ceil() as usize)
        .min(KAN_LEKE_NOKTALARI.len());

    let r = lerp(205.0, 72.0, hasar_orani) as u8;
    let g = lerp(18.0, 0.0, hasar_orani) as u8;
    let b = lerp(28.0, 6.0, hasar_orani) as u8;
    let alfa = lerp(135.0, 248.0, hasar_orani) as u8;
    let dis_leke_rengi = Color::new(r, g, b, alfa);
    let ic_leke_rengi = Color::new(
        (r as f32 * 0.52) as u8,
        0,
        (b as f32 * 0.45) as u8,
        (alfa as u16 + 15).min(255) as u8,
    );

    let cos_a = rot_rad.cos();
    let sin_a = rot_rad.sin();
    let boyut_carpani = 0.72 + hasar_orani * 0.62;

    for &(dx, dy, baz_r) in KAN_LEKE_NOKTALARI.iter().take(leke_sayisi) {
        let rx = (dx * cos_a - dy * sin_a) * yaricap;
        let ry = (dx * sin_a + dy * cos_a) * yaricap;
        let p = Vector2::new(merkez.x + rx, merkez.y + ry);
        let lr = (yaricap * baz_r * boyut_carpani).min(yaricap * 0.44);

        d.draw_circle_v(p, lr, dis_leke_rengi);
        d.draw_circle_v(p + Vector2::new(lr * 0.12, lr * 0.12), lr * 0.58, ic_leke_rengi);

        if hasar_orani > 0.55 {
            let u1 = Vector2::new(p.x - lr * 0.65, p.y - lr * 0.35);
            let u2 = Vector2::new(p.x + lr * 0.65, p.y + lr * 0.40);
            d.draw_line_ex(u1, u2, (yaricap * 0.045).max(1.5), Color::new(35, 0, 4, alfa));
        }
    }
}

fn ciz_oyuncu_sekli(
    d: &mut impl RaylibDraw,
    poz: Vector2,
    p: &Oyuncu,
    hedef_poz: Vector2,
    scale: f32,
    global_zaman: f32,
    tex: &Option<Texture2D>,
) {
    let diff = hedef_poz - poz;
    let rot_rad = diff.y.atan2(diff.x);
    let rot_deg = rot_rad.to_degrees();
    let cos_a = rot_rad.cos();
    let sin_a = rot_rad.sin();
    let forward = Vector2::new(cos_a, sin_a);
    let right = Vector2::new(-sin_a, cos_a);

    let nefes = p.nefes_fazi.sin() * 1.4 * scale;
    let yurume_salinim = p.yurume_fazi.sin() * 6.5 * scale;
    let govde_egim = (p.yurume_fazi * 0.5).cos() * 2.2 * scale;
    let vurulma_sarsinti = if p.hasar_flas > 0.01 {
        Vector2::new(
            (global_zaman * 95.0).sin() * 4.5 * p.hasar_flas,
            (global_zaman * 110.0).cos() * 4.5 * p.hasar_flas,
        )
    } else {
        Vector2::zero()
    };
    let c_poz = poz + right * govde_egim + vurulma_sarsinti;

    if let Some(t) = tex {
        let w = t.width as f32 * scale;
        let h = t.height as f32 * scale;
        d.draw_texture_pro(
            t,
            Rectangle::new(0.0, 0.0, t.width as f32, t.height as f32),
            Rectangle::new(c_poz.x, c_poz.y, w, h),
            Vector2::new(w / 2.0, h / 2.0),
            rot_deg,
            Color::WHITE,
        );
        return;
    }

    d.draw_circle_v(c_poz + Vector2::new(5.0, 7.0) * scale, (31.0 * scale) + nefes * 0.5, Color::new(0, 0, 0, 145));

    let sol_ayak = c_poz + forward * (yurume_salinim * 1.25) - right * (13.0 * scale);
    let sag_ayak = c_poz - forward * (yurume_salinim * 1.25) + right * (13.0 * scale);
    d.draw_circle_v(sol_ayak, 7.5 * scale, Color::new(22, 26, 36, 255));
    d.draw_circle_v(sag_ayak, 7.5 * scale, Color::new(22, 26, 36, 255));

    draw_glow_circle(d, c_poz, 35.0 * scale + nefes, p.glow_rengi, 2);

    let canta_merkez = c_poz - forward * (22.0 * scale);
    let canta_rec = Rectangle::new(canta_merkez.x, canta_merkez.y, 14.0 * scale, 28.0 * scale);
    d.draw_rectangle_pro(canta_rec, Vector2::new(7.0 * scale, 14.0 * scale), rot_deg, p.canta_rengi);
    d.draw_rectangle_pro(
        Rectangle::new(canta_merkez.x, canta_merkez.y, 6.0 * scale, 22.0 * scale),
        Vector2::new(3.0 * scale, 11.0 * scale),
        rot_deg,
        p.glow_rengi.alpha(0.6),
    );

    let sol_omuz = c_poz - right * (22.0 * scale) + forward * (yurume_salinim * 0.45);
    let sag_omuz = c_poz + right * (22.0 * scale) - forward * (yurume_salinim * 0.45);
    d.draw_circle_v(sol_omuz, 9.5 * scale, p.canta_rengi);
    d.draw_circle_v(sag_omuz, 9.5 * scale, p.canta_rengi);

    let govde_r = 25.0 * scale + nefes;
    let govde_ana = if p.hasar_flas > 0.05 {
        Color::new(
            lerp(p.govde_rengi.r as f32, 255.0, p.hasar_flas) as u8,
            lerp(p.govde_rengi.g as f32, 30.0, p.hasar_flas) as u8,
            lerp(p.govde_rengi.b as f32, 30.0, p.hasar_flas) as u8,
            255,
        )
    } else {
        p.govde_rengi
    };
    d.draw_circle_v(c_poz, govde_r, govde_ana);
    d.draw_circle_lines(c_poz.x as i32, c_poz.y as i32, govde_r, p.glow_rengi);
    ciz_govde_kan_lekeleri(d, c_poz, govde_r * 0.94, rot_rad, p.can / p.max_can);

    let vizor_merkez = c_poz + forward * (13.0 * scale);
    let vizor_rec = Rectangle::new(vizor_merkez.x, vizor_merkez.y, 13.0 * scale, 26.0 * scale);
    d.draw_rectangle_pro(vizor_rec, Vector2::new(6.5 * scale, 13.0 * scale), rot_deg, p.goz_rengi);
    d.draw_rectangle_pro(
        Rectangle::new(
            (c_poz + forward * (15.0 * scale)).x,
            (c_poz + forward * (15.0 * scale)).y,
            5.0 * scale,
            18.0 * scale,
        ),
        Vector2::new(2.5 * scale, 9.0 * scale),
        rot_deg,
        Color::WHITE.alpha(0.75),
    );

    let eldeki = &p.envanter[p.aktif_slot];
    if eldeki.hasar > 0 {
        let tepme_ofset = p.silah_tepmesi * scale;
        let silah_uzunluk = (38.0 * scale - tepme_ofset).max(20.0 * scale);
        let silah_merkez = c_poz + forward * (22.0 * scale - tepme_ofset * 0.5) + right * (12.0 * scale);
        let silah_rec = Rectangle::new(silah_merkez.x, silah_merkez.y, silah_uzunluk, 8.5 * scale);
        d.draw_rectangle_pro(silah_rec, Vector2::new(silah_uzunluk * 0.35, 4.25 * scale), rot_deg, Color::new(25, 28, 36, 255));
        d.draw_rectangle_pro(
            Rectangle::new(silah_merkez.x, silah_merkez.y, silah_uzunluk * 0.85, 2.5 * scale),
            Vector2::new(silah_uzunluk * 0.3, 1.25 * scale),
            rot_deg,
            eldeki.mermi_rengi,
        );

        let tutus_el = c_poz + forward * (25.0 * scale - tepme_ofset * 0.5) + right * (6.0 * scale);
        d.draw_circle_v(tutus_el, 5.5 * scale, p.canta_rengi);

        if p.namlu_parlama > 0.0 {
            let namlu_ucu = c_poz + forward * (44.0 * scale - tepme_ofset) + right * (12.0 * scale);
            let parlama_oran = (p.namlu_parlama / 0.075).clamp(0.0, 1.0);
            let alev_uzunluk = 36.0 * parlama_oran * scale;
            let alev_genislik = 14.0 * parlama_oran * scale;

            let uc_nokta = namlu_ucu + forward * alev_uzunluk;
            let sol_kanat = namlu_ucu + forward * (alev_uzunluk * 0.25) - right * alev_genislik;
            let sag_kanat = namlu_ucu + forward * (alev_uzunluk * 0.25) + right * alev_genislik;
            d.draw_triangle(namlu_ucu, sol_kanat, uc_nokta, eldeki.mermi_rengi.alpha(0.85));
            d.draw_triangle(namlu_ucu, uc_nokta, sag_kanat, eldeki.mermi_rengi.alpha(0.85));

            d.draw_circle_v(namlu_ucu, 12.0 * parlama_oran * scale, NEON_SARI.alpha(0.9));
            d.draw_circle_v(namlu_ucu, 6.5 * parlama_oran * scale, Color::WHITE);
        }
    }
}

fn ciz_zombi_sekli(d: &mut impl RaylibDraw, z: &Zombi, oyuncu_poz: Vector2, global_zaman: f32) {
    let diff = oyuncu_poz - z.poz;
    let rot_rad = diff.y.atan2(diff.x);
    let rot_deg = rot_rad.to_degrees();
    let cos_a = rot_rad.cos();
    let sin_a = rot_rad.sin();
    let forward = Vector2::new(cos_a, sin_a);
    let right = Vector2::new(-sin_a, cos_a);

    let yavas = z.yavaslama_sure > 0.0;
    let r = z.boyut_base;
    let sallanma = z.anim_fazi.sin() * (r * 0.16);
    let nefes_esne = 1.0 + (z.anim_fazi * 1.6).cos() * 0.06;
    let vurulma_titreme = if z.vurulma_efekti > 0.0 {
        Vector2::new(
            (global_zaman * 120.0).sin() * 4.5,
            (global_zaman * 135.0).cos() * 4.5,
        )
    } else {
        Vector2::zero()
    };

    let ana_renk = if z.vurulma_efekti > 0.0 {
        Color::WHITE
    } else if yavas {
        NEON_BUZ
    } else {
        z.renk
    };
    let cizim_poz = z.poz + right * (sallanma * 0.35) + vurulma_titreme;
    let cizim_r = r * nefes_esne;

    if z.tip == ZombiTipi::Kosucu && z.trail_len > 1 {
        for i in 0..(z.trail_len - 1) {
            let alpha = (i + 1) as f32 / z.trail_len as f32;
            d.draw_line_ex(z.trail[i], z.trail[i + 1], (i + 1) as f32 * 2.0, NEON_MOR.alpha(alpha * 0.55));
        }
    }

    if z.tip == ZombiTipi::Hayalet {
        let hayalet_alfa = 0.38 + ((global_zaman * 6.0 + z.anim_fazi).sin() + 1.0) * 0.16;
        draw_glow_circle(d, cizim_poz, cizim_r * 1.4, NEON_MAVI.alpha(hayalet_alfa), 2);
        d.draw_circle_v(cizim_poz, cizim_r, ana_renk.alpha(hayalet_alfa));
        d.draw_circle_lines(cizim_poz.x as i32, cizim_poz.y as i32, cizim_r * 1.15, NEON_MAVI.alpha(hayalet_alfa));
    } else {
        d.draw_circle_v(cizim_poz + Vector2::new(4.0, 6.0), cizim_r * 1.05, Color::new(0, 0, 0, 125));
        draw_glow_circle(d, cizim_poz, cizim_r * 1.35, ana_renk.alpha(0.6), 2);

        let kol_uzunluk = cizim_r * 1.15;
        let kol_kalinlik = (cizim_r * 0.28).max(4.0);
        let sol_kol_bas = cizim_poz - right * (cizim_r * 0.72);
        let sag_kol_bas = cizim_poz + right * (cizim_r * 0.72);
        let sol_kol_uc = sol_kol_bas + forward * (kol_uzunluk + sallanma * 0.5) - right * (cizim_r * 0.12);
        let sag_kol_uc = sag_kol_bas + forward * (kol_uzunluk - sallanma * 0.5) + right * (cizim_r * 0.12);
        let koyu_kol = Color::new(
            (ana_renk.r as f32 * 0.7) as u8,
            (ana_renk.g as f32 * 0.7) as u8,
            (ana_renk.b as f32 * 0.7) as u8,
            255,
        );
        d.draw_line_ex(sol_kol_bas, sol_kol_uc, kol_kalinlik, koyu_kol);
        d.draw_line_ex(sag_kol_bas, sag_kol_uc, kol_kalinlik, koyu_kol);
        d.draw_circle_v(sol_kol_uc, kol_kalinlik * 0.55, Color::new(220, 40, 40, 220));
        d.draw_circle_v(sag_kol_uc, kol_kalinlik * 0.55, Color::new(220, 40, 40, 220));

        match z.tip {
            ZombiTipi::Tank => {
                d.draw_poly(cizim_poz, 8, cizim_r * 1.12, rot_deg + 22.5, Color::new(35, 25, 30, 255));
                d.draw_poly(cizim_poz, 8, cizim_r * 0.96, rot_deg + 22.5, ana_renk);
                d.draw_poly_lines_ex(cizim_poz, 8, cizim_r * 1.12, rot_deg + 22.5, 3.0, NEON_KIRMIZI);
            }
            ZombiTipi::Boss | ZombiTipi::Mutant => {
                d.draw_poly(cizim_poz, 6, cizim_r * 1.15, rot_deg, Color::new(20, 35, 20, 255));
                d.draw_circle_v(cizim_poz, cizim_r * 0.95, ana_renk);
                let diken_sayisi = if z.tip == ZombiTipi::Boss { 8 } else { 5 };
                for k in 0..diken_sayisi {
                    let a = rot_rad + (k as f32 * std::f32::consts::TAU / diken_sayisi as f32) + global_zaman * 1.5;
                    let d_yon = Vector2::new(a.cos(), a.sin());
                    let p1 = cizim_poz + d_yon * (cizim_r * 0.9);
                    let p2 = cizim_poz + d_yon * (cizim_r * 1.32);
                    d.draw_line_ex(p1, p2, (cizim_r * 0.14).max(5.0), NEON_SARI);
                }
            }
            ZombiTipi::Kamikaze => {
                d.draw_circle_v(cizim_poz, cizim_r, ana_renk);
                let cekirdek = ((global_zaman * 26.0).sin() + 1.0) * 0.5;
                d.draw_circle_v(cizim_poz, cizim_r * (0.45 + cekirdek * 0.35), NEON_SARI);
                d.draw_circle_lines(cizim_poz.x as i32, cizim_poz.y as i32, cizim_r * 1.18, NEON_KIRMIZI);
            }
            ZombiTipi::Zehirli => {
                d.draw_circle_v(cizim_poz, cizim_r, ana_renk);
                d.draw_circle_v(cizim_poz - forward * (cizim_r * 0.25), cizim_r * 0.45, Color::new(150, 255, 80, 230));
                d.draw_circle_lines(cizim_poz.x as i32, cizim_poz.y as i32, cizim_r * 1.15, ZEHIR_YESILI);
            }
            ZombiTipi::Sifaci => {
                d.draw_circle_v(cizim_poz, cizim_r, ana_renk);
                let arti_uzun = cizim_r * 0.65;
                let arti_kalin = (cizim_r * 0.24).max(3.5);
                d.draw_line_ex(cizim_poz - forward * arti_uzun, cizim_poz + forward * arti_uzun, arti_kalin, Color::WHITE);
                d.draw_line_ex(cizim_poz - right * arti_uzun, cizim_poz + right * arti_uzun, arti_kalin, Color::WHITE);
                d.draw_circle_lines(cizim_poz.x as i32, cizim_poz.y as i32, cizim_r * 1.25, NEON_YESIL);
            }
            ZombiTipi::Buzul => {
                d.draw_poly(cizim_poz, 6, cizim_r * 1.08, rot_deg + 30.0, Color::new(60, 170, 230, 255));
                d.draw_poly(cizim_poz, 6, cizim_r * 0.85, rot_deg + 30.0, NEON_BUZ);
                d.draw_poly_lines_ex(cizim_poz, 6, cizim_r * 1.12, rot_deg + 30.0, 2.5, Color::WHITE);
            }
            _ => {
                d.draw_circle_v(cizim_poz, cizim_r, ana_renk);
                d.draw_circle_lines(cizim_poz.x as i32, cizim_poz.y as i32, cizim_r, Color::new(20, 10, 15, 180));
            }
        }

        ciz_govde_kan_lekeleri(d, cizim_poz, cizim_r * 0.92, rot_rad, z.can / z.max_can.max(1.0));
    }

    let goz_boyut = (cizim_r * 0.22).max(2.6);
    let goz_ileri = cizim_poz + forward * (cizim_r * 0.45);
    let sol_goz = goz_ileri - right * (cizim_r * 0.34);
    let sag_goz = goz_ileri + right * (cizim_r * 0.34);
    let goz_rengi = match z.tip {
        ZombiTipi::Boss | ZombiTipi::Mutant => NEON_KIRMIZI,
        ZombiTipi::Kosucu => NEON_MAVI,
        ZombiTipi::Zehirli => ZEHIR_YESILI,
        ZombiTipi::Sifaci => Color::WHITE,
        ZombiTipi::Buzul => NEON_BUZ,
        _ => NEON_SARI,
    };
    d.draw_circle_v(sol_goz, goz_boyut, goz_rengi);
    d.draw_circle_v(sag_goz, goz_boyut, goz_rengi);

    if z.can < z.max_can && z.tip != ZombiTipi::Boss {
        let bar_w = cizim_r * 2.2;
        d.draw_rectangle((cizim_poz.x - bar_w / 2.0) as i32, (cizim_poz.y - cizim_r - 16.0) as i32, bar_w as i32, 6, Color::BLACK);
        d.draw_rectangle(
            (cizim_poz.x - bar_w / 2.0) as i32,
            (cizim_poz.y - cizim_r - 16.0) as i32,
            (bar_w * (z.can / z.max_can).max(0.0)) as i32,
            6,
            NEON_KIRMIZI,
        );
    }
}

fn ciz_efektli_boss_bari(
    d: &mut RaylibDrawHandle,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    z: &Zombi,
    baslik: &str,
    global_zaman: f32,
) {
    let oran = (z.can / z.max_can).clamp(0.0, 1.0);
    let vuruldu = z.vurulma_efekti > 0.0;
    let nabiz = ((global_zaman * 7.0).sin() + 1.0) * 0.5;

    let j_x = if vuruldu { ((global_zaman * 140.0).sin() * 4.0) as i32 } else { 0 };
    let j_y = if vuruldu { ((global_zaman * 170.0).cos() * 3.0) as i32 } else { 0 };
    let bx = x + j_x;
    let by = y + j_y;

    let aura_rengi = if vuruldu {
        Color::WHITE.alpha(0.55)
    } else if oran < 0.3 {
        NEON_KIRMIZI.alpha(0.35 + nabiz * 0.35)
    } else {
        NEON_YESIL.alpha(0.30 + nabiz * 0.25)
    };
    d.draw_rectangle(bx - 10, by - 26, w + 20, h + 36, aura_rengi);
    d.draw_rectangle(bx - 4, by - 22, w + 8, h + 28, Color::new(10, 10, 16, 235));

    let sol_renk = if vuruldu {
        Color::WHITE
    } else if oran < 0.3 {
        NIGHT_RED
    } else {
        NEON_KIRMIZI
    };
    let sag_renk = if vuruldu {
        NEON_SARI
    } else if oran < 0.3 {
        NEON_TURUNCU
    } else {
        NEON_YESIL
    };

    let doluluk_w = (w as f32 * oran) as i32;
    if doluluk_w > 0 {
        d.draw_rectangle_gradient_h(bx, by, doluluk_w, h, sol_renk, sag_renk);

        let tarama_x = bx + (((global_zaman * 320.0) as i32) % w.max(1));
        if tarama_x < bx + doluluk_w {
            let parilti_w = 24.min((bx + doluluk_w) - tarama_x);
            d.draw_rectangle(tarama_x, by, parilti_w, h, Color::WHITE.alpha(0.35));
        }

        d.draw_rectangle(bx + doluluk_w - 3, by - 2, 5, h + 4, Color::WHITE);
    }

    for i in 1..10 {
        let seg_x = bx + (w * i) / 10;
        d.draw_line(seg_x, by, seg_x, by + h, Color::new(0, 0, 0, 160));
    }

    let cerceve_renk = if vuruldu {
        Color::WHITE
    } else if oran < 0.3 {
        NEON_KIRMIZI
    } else {
        NEON_SARI
    };
    d.draw_rectangle_lines_ex(
        Rectangle::new(bx as f32, by as f32, w as f32, h as f32),
        3.0,
        cerceve_renk,
    );

    let k = 10;
    d.draw_line_ex(Vector2::new((bx - 6) as f32, (by - 4) as f32), Vector2::new((bx + k) as f32, (by - 4) as f32), 3.0, cerceve_renk);
    d.draw_line_ex(Vector2::new((bx + w - k) as f32, (by - 4) as f32), Vector2::new((bx + w + 6) as f32, (by - 4) as f32), 3.0, cerceve_renk);

    ciz_teknolojik_yazi(d, baslik, bx + 6, by - 22, 18, cerceve_renk);
    let can_metni = format!("{} / {} HP  (%{})", z.can.max(0.0) as i32, z.max_can as i32, (oran * 100.0) as i32);
    let tw = d.measure_text(&can_metni, 18);
    d.draw_text(&can_metni, bx + (w - tw) / 2, by + (h - 18) / 2, 18, Color::WHITE);
}

fn ciz_dalga_gecisi(
    d: &mut RaylibDrawHandle,
    genislik: i32,
    yukseklik: i32,
    kalan_sure: f32,
    toplam_sure: f32,
    baslik: &str,
    alt_metin: &str,
    renk: Color,
    global_zaman: f32,
) {
    let gecen = toplam_sure - kalan_sure;
    let alfa = if gecen < 0.35 {
        (gecen / 0.35).clamp(0.0, 1.0)
    } else if kalan_sure < 0.55 {
        (kalan_sure / 0.55).clamp(0.0, 1.0)
    } else {
        1.0
    };

    let acilma = (gecen / 0.30).clamp(0.0, 1.0);
    let yumusak = 1.0 - (1.0 - acilma).powi(3);
    let banner_y = yukseklik / 2 - 190;
    let banner_h = 112;
    let banner_w = (genislik as f32 * yumusak) as i32;
    let banner_x = (genislik - banner_w) / 2;

    d.draw_rectangle(banner_x, banner_y, banner_w, banner_h, Color::new(8, 10, 18, (215.0 * alfa) as u8));
    d.draw_rectangle_gradient_h(
        banner_x,
        banner_y,
        banner_w / 2,
        banner_h,
        renk.alpha(0.28 * alfa),
        Color::new(0, 0, 0, 0),
    );
    d.draw_rectangle_gradient_h(
        banner_x + banner_w / 2,
        banner_y,
        banner_w / 2,
        banner_h,
        Color::new(0, 0, 0, 0),
        renk.alpha(0.28 * alfa),
    );

    d.draw_line_ex(
        Vector2::new(banner_x as f32, banner_y as f32),
        Vector2::new((banner_x + banner_w) as f32, banner_y as f32),
        3.5,
        renk.alpha(alfa),
    );
    d.draw_line_ex(
        Vector2::new(banner_x as f32, (banner_y + banner_h) as f32),
        Vector2::new((banner_x + banner_w) as f32, (banner_y + banner_h) as f32),
        3.5,
        renk.alpha(alfa),
    );

    if yumusak > 0.45 {
        let kayma = ((1.0 - yumusak) * 60.0) as i32;
        let baslik_boyut = 52;
        let bw = d.measure_text(baslik, baslik_boyut);
        let bx = (genislik - bw) / 2 - kayma;
        let by = banner_y + 16;

        let parlama = ((global_zaman * 10.0).sin() + 1.0) * 0.5;
        ciz_teknolojik_yazi(
            d,
            baslik,
            bx,
            by,
            baslik_boyut,
            if parlama > 0.75 { Color::WHITE.alpha(alfa) } else { renk.alpha(alfa) },
        );

        let aw = d.measure_text(alt_metin, 22);
        let ax = (genislik - aw) / 2 + kayma;
        d.draw_text(alt_metin, ax, by + 60, 22, Color::WHITE.alpha(alfa * 0.92));
    }
}

fn ciz_lobi_efektleri(d: &mut RaylibDrawHandle, parcaciklar: &[LobiParcacik], global_zaman: f32, genislik: i32, yukseklik: i32) {
    let adim = 120;
    let kayma = ((global_zaman * 28.0) as i32) % adim;
    let mut x = -adim + kayma;
    while x < genislik + adim {
        d.draw_line(x, 0, x, yukseklik, Color::new(0, 180, 255, 16));
        x += adim;
    }
    let mut y = -adim + kayma;
    while y < yukseklik + adim {
        d.draw_line(0, y, genislik, y, Color::new(230, 0, 40, 14));
        y += adim;
    }

    for lp in parcaciklar {
        let nabiz = 0.45 + ((global_zaman * 3.0 + lp.poz.x * 0.02).sin() + 1.0) * 0.25;
        d.draw_circle_v(lp.poz, lp.boyut * 2.2, lp.renk.alpha(nabiz * 0.25));
        d.draw_circle_v(lp.poz, lp.boyut, lp.renk.alpha(nabiz));
    }
}

fn sok_dalgasi_ekle(
    sok_dalgalari: &mut Vec<SokDalgasi>,
    poz: Vector2,
    max_yaricap: f32,
    kalinlik: f32,
    renk: Color,
    omur: f32,
) {
    if sok_dalgalari.len() >= 80 {
        sok_dalgalari.swap_remove(0);
    }
    sok_dalgalari.push(SokDalgasi {
        poz,
        yaricap: 8.0,
        max_yaricap,
        kalinlik,
        renk,
        omur,
        max_omur: omur,
    });
}

fn lazer_iz_ekle(
    lazer_izleri: &mut Vec<LazerIz>,
    baslangic: Vector2,
    bitis: Vector2,
    renk: Color,
    kalinlik: f32,
    omur: f32,
) {
    if lazer_izleri.len() >= 48 {
        lazer_izleri.swap_remove(0);
    }
    lazer_izleri.push(LazerIz {
        baslangic,
        bitis,
        renk,
        kalinlik,
        omur,
        max_omur: omur,
    });
}

fn isik_sutunu_ekle(
    isik_sutunlari: &mut Vec<IsikSutunu>,
    poz: Vector2,
    genislik: f32,
    renk: Color,
    omur: f32,
) {
    if isik_sutunlari.len() >= 24 {
        isik_sutunlari.swap_remove(0);
    }
    isik_sutunlari.push(IsikSutunu {
        poz,
        genislik,
        renk,
        omur,
        max_omur: omur,
    });
}

fn yildirim_olustur(
    baslangic: Vector2,
    bitis: Vector2,
    renk: Color,
    kalinlik: f32,
    yildirimlar: &mut Vec<YildirimArki>,
    rng: &mut impl Rng,
) {
    if yildirimlar.len() >= 60 {
        yildirimlar.swap_remove(0);
    }
    let fark = bitis - baslangic;
    let mesafe = fark.length().max(1.0);
    let dik = Vector2::new(-fark.y / mesafe, fark.x / mesafe);
    let sapma_genlik = (mesafe * 0.14).clamp(12.0, 48.0);

    let mut noktalar = [baslangic; 7];
    noktalar[6] = bitis;
    for i in 1..6 {
        let t = i as f32 / 6.0;
        let ofset = rng.gen_range(-sapma_genlik..sapma_genlik);
        noktalar[i] = baslangic.lerp(bitis, t) + dik * ofset;
    }

    yildirimlar.push(YildirimArki {
        noktalar,
        renk,
        omur: 0.24,
        max_omur: 0.24,
        kalinlik,
    });
}

fn kombo_arttir(
    kombo: &mut i32,
    kombo_sure: &mut f32,
    kombo_scale: &mut f32,
    poz: Vector2,
    sok_dalgalari: &mut Vec<SokDalgasi>,
    yazilar: &mut Vec<Yazi>,
) {
    *kombo += 1;
    *kombo_sure = 3.8;
    *kombo_scale = 1.65;

    if *kombo == 5 || *kombo == 10 || *kombo == 20 || *kombo == 30 {
        let renk = if *kombo >= 20 { NEON_SARI } else { NEON_MAVI };
        sok_dalgasi_ekle(sok_dalgalari, poz, 240.0, 7.0, renk, 0.5);
        yazilar.push(Yazi {
            poz: poz - Vector2::new(45.0, 35.0),
            metin: format!("{}x SERI!", *kombo),
            omur: 1.5,
            renk,
            boyut: 32,
        });
    }
}

fn gercekci_namlu_efekti(
    poz: Vector2,
    yon: Vector2,
    renk: Color,
    mermi_sayisi: i32,
    partikuller: &mut Vec<Parcacik>,
    rng: &mut impl Rng,
) {
    let taban_aci = yon.y.atan2(yon.x);
    let kivilcim_adet = (8 + mermi_sayisi * 3).min(24) as usize;

    for _ in 0..kivilcim_adet {
        let sapma = rng.gen_range(-0.42..0.42);
        let aci = taban_aci + sapma;
        let hiz = rng.gen_range(9.0..24.0);
        let omur = rng.gen_range(0.08..0.20);
        let k_renk = if rng.gen_bool(0.45) {
            NEON_SARI
        } else if rng.gen_bool(0.5) {
            NEON_TURUNCU
        } else {
            renk
        };
        partikuller.push(Parcacik {
            poz,
            hiz: Vector2::new(aci.cos() * hiz, aci.sin() * hiz),
            omur,
            max_omur: omur,
            boyut: rng.gen_range(3.0..6.5),
            renk: k_renk,
            surtunme: 0.85,
            rotasyon: aci.to_degrees(),
            rotasyon_hizi: 0.0,
            sekil: ParcacikSekli::Kivilcim,
        });
    }

    for _ in 0..5 {
        let sapma = rng.gen_range(-0.65..0.65);
        let aci = taban_aci + sapma;
        let hiz = rng.gen_range(2.0..6.5);
        let omur = rng.gen_range(0.28..0.52);
        partikuller.push(Parcacik {
            poz: poz + yon * rng.gen_range(2.0..12.0),
            hiz: Vector2::new(aci.cos() * hiz, aci.sin() * hiz),
            omur,
            max_omur: omur,
            boyut: rng.gen_range(6.0..12.0),
            renk: Color::new(165, 175, 190, 125),
            surtunme: 0.90,
            rotasyon: rng.gen_range(0.0..360.0),
            rotasyon_hizi: rng.gen_range(-90.0..90.0),
            sekil: ParcacikSekli::Duman,
        });
    }
}

#[allow(clippy::too_many_arguments)]
fn patlama_bam_gum(
    poz: Vector2,
    ana_renk: Color,
    ikincil_renk: Color,
    adet: usize,
    yaricap: f32,
    partikuller: &mut Vec<Parcacik>,
    sok_dalgalari: &mut Vec<SokDalgasi>,
    yanik_izleri: &mut Vec<YanikIzi>,
    ekran_flas_renk: &mut Color,
    ekran_flas_alfa: &mut f32,
    sarsinti: &mut f32,
    rng: &mut impl Rng,
) {
    sok_dalgasi_ekle(sok_dalgalari, poz, yaricap * 1.15, 13.0, Color::WHITE, 0.34);
    sok_dalgasi_ekle(sok_dalgalari, poz, yaricap * 0.92, 9.0, ana_renk, 0.48);
    sok_dalgasi_ekle(sok_dalgalari, poz, yaricap * 0.65, 6.0, ikincil_renk, 0.62);

    if yanik_izleri.len() >= 128 {
        yanik_izleri.swap_remove(0);
    }
    yanik_izleri.push(YanikIzi {
        poz,
        yaricap: yaricap * 0.36,
        alfa: 0.9,
    });

    *ekran_flas_renk = ana_renk;
    *ekran_flas_alfa = (*ekran_flas_alfa + 0.24).min(0.42);
    *sarsinti = (*sarsinti + 26.0).min(55.0);

    let kivilcim_adet = (adet * 2) / 3;
    let duman_adet = adet / 3;

    for _ in 0..kivilcim_adet {
        let a = rng.gen::<f32>() * std::f32::consts::TAU;
        let s = rng.gen_range(7.0..34.0);
        let omur = rng.gen_range(0.30..0.75);
        let renk = if rng.gen_bool(0.35) {
            Color::WHITE
        } else if rng.gen_bool(0.55) {
            ana_renk
        } else {
            ikincil_renk
        };
        partikuller.push(Parcacik {
            poz,
            hiz: Vector2::new(a.cos() * s, a.sin() * s),
            omur,
            max_omur: omur,
            boyut: rng.gen_range(5.0..15.0),
            renk,
            surtunme: 0.91,
            rotasyon: rng.gen_range(0.0..360.0),
            rotasyon_hizi: rng.gen_range(-420.0..420.0),
            sekil: ParcacikSekli::Kivilcim,
        });
    }

    for _ in 0..duman_adet {
        let a = rng.gen::<f32>() * std::f32::consts::TAU;
        let s = rng.gen_range(1.5..8.0);
        let omur = rng.gen_range(0.55..1.15);
        partikuller.push(Parcacik {
            poz: poz + Vector2::new(rng.gen_range(-20.0..20.0), rng.gen_range(-20.0..20.0)),
            hiz: Vector2::new(a.cos() * s, a.sin() * s),
            omur,
            max_omur: omur,
            boyut: rng.gen_range(14.0..28.0),
            renk: Color::new(40, 42, 50, 175),
            surtunme: 0.93,
            rotasyon: rng.gen_range(0.0..360.0),
            rotasyon_hizi: rng.gen_range(-80.0..80.0),
            sekil: ParcacikSekli::Duman,
        });
    }
}

fn ciz_teknolojik_yazi(d: &mut impl RaylibDraw, metin: &str, x: i32, y: i32, boyut: i32, renk: Color) {
    d.draw_text(metin, x + 2, y + 2, boyut, Color::BLACK);
    d.draw_text(metin, x, y, boyut, renk);
}

fn ciz_buton_gorsel(d: &mut RaylibDrawHandle, rec: Rectangle, metin: &str, renk: Color, mouse: Vector2) {
    let hover = rec.check_collision_point_rec(mouse);
    let fill = if hover { renk.alpha(0.25) } else { Color::new(20, 20, 30, 200) };
    d.draw_rectangle_rec(rec, fill);
    d.draw_rectangle_lines_ex(rec, 2.0, renk);
    let k = 8.0;
    d.draw_line_ex(Vector2::new(rec.x, rec.y), Vector2::new(rec.x + k, rec.y), 4.0, Color::WHITE);
    d.draw_line_ex(Vector2::new(rec.x + rec.width, rec.y + rec.height), Vector2::new(rec.x + rec.width - k, rec.y + rec.height), 4.0, Color::WHITE);
    let tw = d.measure_text(metin, 20);
    d.draw_text(metin, (rec.x + (rec.width - tw as f32) / 2.0) as i32, (rec.y + (rec.height - 20.0) / 2.0) as i32, 20, if hover { Color::WHITE } else { renk });
}

fn ciz_buton(d: &mut RaylibDrawHandle, rec: Rectangle, metin: &str, renk: Color, mouse: Vector2, ses: &SesMotoru) -> bool {
    ciz_buton_gorsel(d, rec, metin, renk, mouse);
    let hover = rec.check_collision_point_rec(mouse);
    if hover && d.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT) {
        ses.cal_tik();
        return true;
    }
    false
}

fn ciz_teknolojik_bar(d: &mut RaylibDrawHandle, x: i32, y: i32, w: i32, h: i32, oran: f32, renk: Color, yazi: &str) {
    let clamped = oran.clamp(0.0, 1.0);
    d.draw_rectangle(x, y, w, h, Color::new(16, 18, 28, 225));
    d.draw_rectangle(x, y, (w as f32 * clamped) as i32, h, renk);
    d.draw_rectangle_lines(x, y, w, h, renk.alpha(0.85));

    // Metni barın tam içinde (dikey ortalı) çiz
    let font_size = (h - 6).clamp(11, 18);
    let text_y = y + (h - font_size) / 2;
    d.draw_text(yazi, x + 11, text_y + 1, font_size, Color::BLACK);
    d.draw_text(yazi, x + 10, text_y, font_size, Color::WHITE);
}

fn draw_scanlines(d: &mut RaylibDrawHandle, w: i32, h: i32) {
    let mut y = 0;
    while y < h {
        d.draw_line(0, y, w, y, Color::new(0, 0, 0, 50));
        y += 4;
    }
}

fn draw_vignette(d: &mut RaylibDrawHandle, w: i32, h: i32, can_oran: f32, pulse: f32, oyun_modu: OyunModu) {
    if can_oran < 0.35 {
        let a = (0.35 - can_oran) * 2.0 * pulse;
        d.draw_rectangle_gradient_h(0, 0, 100, h, NEON_KIRMIZI.alpha(a), Color::new(0, 0, 0, 0));
        d.draw_rectangle_gradient_h(w - 100, 0, 100, h, Color::new(0, 0, 0, 0), NEON_KIRMIZI.alpha(a));
    } else if oyun_modu == OyunModu::ZehirliSavas {
        d.draw_rectangle_gradient_h(0, 0, 75, h, ZEHIR_YESILI.alpha(0.16), Color::new(0, 0, 0, 0));
        d.draw_rectangle_gradient_h(w - 75, 0, 75, h, Color::new(0, 0, 0, 0), ZEHIR_YESILI.alpha(0.16));
    }
}

fn draw_crosshair(d: &mut RaylibDrawHandle, poz: Vector2, scale: f32, renk: Color) {
    let r = 10.0 * scale;
    d.draw_circle_lines(poz.x as i32, poz.y as i32, r, renk);
    d.draw_line_ex(Vector2::new(poz.x - r - 5.0, poz.y), Vector2::new(poz.x - r + 5.0, poz.y), 2.0, Color::WHITE);
    d.draw_line_ex(Vector2::new(poz.x + r - 5.0, poz.y), Vector2::new(poz.x + r + 5.0, poz.y), 2.0, Color::WHITE);
    d.draw_line_ex(Vector2::new(poz.x, poz.y - r - 5.0), Vector2::new(poz.x, poz.y - r + 5.0), 2.0, Color::WHITE);
    d.draw_line_ex(Vector2::new(poz.x, poz.y + r - 5.0), Vector2::new(poz.x, poz.y + r + 5.0), 2.0, Color::WHITE);
}

fn ciz_minimap(
    d: &mut RaylibDrawHandle,
    x: i32,
    y: i32,
    p: &Oyuncu,
    zombiler: &[Zombi],
    kutular: &[Kutu],
) {
    let size = 200;
    d.draw_rectangle(x, y, size, size, Color::new(0, 0, 0, 200));
    d.draw_rectangle_lines(x, y, size, size, NEON_MAVI);
    let (cx, cy) = (x + size / 2, y + size / 2);
    let scale = 0.05;

    d.draw_circle(cx, cy, 4.0, NEON_YESIL);
    for z in zombiler {
        let zx = cx + ((z.poz.x - p.poz.x) * scale) as i32;
        let zy = cy + ((z.poz.y - p.poz.y) * scale) as i32;
        if zx > x && zx < x + size && zy > y && zy < y + size {
            d.draw_circle(zx, zy, if z.boyut_base > 30.0 { 5.0 } else { 2.0 }, z.renk);
        }
    }
    for k in kutular {
        let kx = cx + ((k.poz.x - p.poz.x) * scale) as i32;
        let ky = cy + ((k.poz.y - p.poz.y) * scale) as i32;
        if kx > x && kx < x + size && ky > y && ky < y + size {
            d.draw_rectangle(kx - 2, ky - 2, 4, 4, NEON_SARI);
        }
    }
}

fn draw_palet(d: &mut RaylibDrawHandle, baslik: &str, x: i32, y: i32, secili: &mut Color, mouse: Vector2, ses: &SesMotoru) {
    d.draw_text(baslik, x, y, 22, Color::WHITE);
    for (i, c) in RENK_PALETI.iter().enumerate() {
        let bx = x + (i as i32 * 55);
        let r = Rectangle::new(bx as f32, (y + 35) as f32, 45.0, 45.0);
        d.draw_rectangle_rec(r, *c);
        if secili.r == c.r && secili.g == c.g && secili.b == c.b {
            d.draw_rectangle_lines_ex(Rectangle::new(r.x - 3.0, r.y - 3.0, r.width + 6.0, r.height + 6.0), 3.0, Color::WHITE);
        }
        if r.check_collision_point_rec(mouse) && d.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT) {
            *secili = *c;
            ses.cal_tik();
        }
    }
}

fn draw_glow_circle(d: &mut impl RaylibDraw, p: Vector2, r: f32, c: Color, katman: i32) {
    for i in 0..katman {
        let f = 1.0 - (i as f32 / katman as f32);
        d.draw_circle_v(p, r * (1.0 + i as f32 * 0.25), c.alpha(0.3 * f));
    }
}

fn draw_glow_circle_lines(d: &mut impl RaylibDraw, p: Vector2, r: f32, c: Color) {
    d.draw_circle_lines(p.x as i32, p.y as i32, r, c);
    d.draw_circle_lines(p.x as i32, p.y as i32, r + 2.0, c.alpha(0.5));
}

fn draw_glow_poly(d: &mut impl RaylibDraw, p: Vector2, kenar: i32, r: f32, rot: f32, c: Color) {
    d.draw_poly(p, kenar, r, rot, c);
    d.draw_poly_lines(p, kenar, r + 5.0, rot, c.alpha(0.5));
}

fn efekt_patlamasi(p: Vector2, c: Color, adet: usize, list: &mut Vec<Parcacik>, rng: &mut impl Rng) {
    for _ in 0..adet {
        let a = rng.gen::<f32>() * std::f32::consts::TAU;
        let s = rng.gen_range(2.5..24.0);
        let omur = rng.gen_range(0.28..0.68);
        list.push(Parcacik {
            poz: p,
            hiz: Vector2::new(a.cos() * s, a.sin() * s),
            omur,
            max_omur: omur,
            boyut: rng.gen_range(4.0..12.0),
            renk: if rng.gen_bool(0.22) { Color::WHITE } else { c },
            surtunme: 0.90,
            rotasyon: rng.gen_range(0.0..360.0),
            rotasyon_hizi: rng.gen_range(-360.0..360.0),
            sekil: if rng.gen_bool(0.65) { ParcacikSekli::Kivilcim } else { ParcacikSekli::Kare },
        });
    }
}

fn slot_degisim_efekti(p: &Oyuncu, yazilar: &mut Vec<Yazi>) {
    yazilar.push(Yazi {
        poz: p.poz,
        metin: p.envanter[p.aktif_slot].gorunen_isim(),
        omur: 1.0,
        renk: Color::WHITE,
        boyut: 24,
    });
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn donder(v: Vector2, derece: f32) -> Vector2 {
    let rad = derece * PI / 180.0;
    Vector2::new(v.x * rad.cos() - v.y * rad.sin(), v.x * rad.sin() + v.y * rad.cos())
}

#[allow(clippy::too_many_arguments)]
fn harita_olustur(
    engeller: &mut Vec<Engel>,
    kan: &mut Vec<KanLekesi>,
    yaniklar: &mut Vec<YanikIzi>,
    asitler: &mut Vec<AsitHavuzu>,
    bombalar: &mut Vec<Bomba>,
    soklar: &mut Vec<SokDalgasi>,
    kovanlar: &mut Vec<Kovan>,
    yildirimlar: &mut Vec<YildirimArki>,
    lazerler: &mut Vec<LazerIz>,
    sutunlar: &mut Vec<IsikSutunu>,
    ruzgarlar: &mut Vec<RuzgarCizgisi>,
    portallar: &mut Vec<SpawnPortal>,
    rng: &mut impl Rng,
) {
    engeller.clear();
    kan.clear();
    yaniklar.clear();
    asitler.clear();
    bombalar.clear();
    soklar.clear();
    kovanlar.clear();
    yildirimlar.clear();
    lazerler.clear();
    sutunlar.clear();
    ruzgarlar.clear();
    portallar.clear();

    for _ in 0..32 {
        let mut x: f32;
        let mut y: f32;
        loop {
            x = rng.gen_range(-2800.0..2800.0);
            y = rng.gen_range(-2800.0..2800.0);
            if x.hypot(y) >= 340.0 {
                break;
            }
        }
        let tip = match rng.gen_range(0..4) {
            0 => EngelTipi::BetonBlok,
            1 => EngelTipi::Konteyner,
            2 => EngelTipi::Jenerator,
            _ => EngelTipi::DuvarBarikat,
        };
        let (genislik, yukseklik) = match tip {
            EngelTipi::Konteyner => {
                if rng.gen_bool(0.5) {
                    (rng.gen_range(160.0..240.0), rng.gen_range(75.0..105.0))
                } else {
                    (rng.gen_range(75.0..105.0), rng.gen_range(160.0..240.0))
                }
            }
            EngelTipi::DuvarBarikat => {
                if rng.gen_bool(0.5) {
                    (rng.gen_range(150.0..220.0), rng.gen_range(46.0..66.0))
                } else {
                    (rng.gen_range(46.0..66.0), rng.gen_range(150.0..220.0))
                }
            }
            _ => (rng.gen_range(95.0..165.0), rng.gen_range(95.0..165.0)),
        };
        engeller.push(Engel {
            poz: Vector2::new(x, y),
            genislik,
            yukseklik,
            tip,
        });
    }
}

fn kayit_yolu_al() -> PathBuf {
    let base = dirs::data_local_dir().unwrap_or_else(|| PathBuf::from("."));
    let dir = base.join("NightSurvivorRust");
    let _ = fs::create_dir_all(&dir);
    dir.join("save_data.json")
}

fn guvenli_kaydet(path: &Path, p: &Oyuncu, d: i32, k: i32, oyun_modu: OyunModu) {
    let data = KayitVerisi {
        dalga: d,
        para: p.para,
        can: p.can,
        level: p.level,
        xp: p.xp,
        hasar_seviyesi: p.hasar_seviyesi,
        hiz_seviyesi: p.hiz_seviyesi,
        govde: [p.govde_rengi.r, p.govde_rengi.g, p.govde_rengi.b],
        canta: [p.canta_rengi.r, p.canta_rengi.g, p.canta_rengi.b],
        goz: [p.goz_rengi.r, p.goz_rengi.g, p.goz_rengi.b],
        glow: [p.glow_rengi.r, p.glow_rengi.g, p.glow_rengi.b],
        kill: k,
        silahlar: [
            p.envanter[0].isim.clone(),
            p.envanter[1].isim.clone(),
            p.envanter[2].isim.clone(),
        ],
        fuzyon_seviyeleri: [
            p.envanter[0].fuzyon_seviyesi,
            p.envanter[1].fuzyon_seviyesi,
            p.envanter[2].fuzyon_seviyesi,
        ],
        oyun_modu,
    };
    if let Ok(json) = serde_json::to_string_pretty(&data) {
        let _ = fs::write(path, json);
    }
}

fn guvenli_yukle(
    path: &Path,
    p: &mut Oyuncu,
    d: &mut i32,
    k: &mut i32,
    oyun_modu: &mut OyunModu,
    list: &[Silah],
) {
    if let Ok(icerik) = fs::read_to_string(path) {
        if let Ok(data) = serde_json::from_str::<KayitVerisi>(&icerik) {
            *d = data.dalga;
            p.para = data.para;
            p.can = data.can.max(50.0);
            p.level = data.level;
            p.xp = data.xp;
            p.hasar_seviyesi = data.hasar_seviyesi;
            p.hiz_seviyesi = data.hiz_seviyesi;
            *k = data.kill;
            *oyun_modu = data.oyun_modu;
            p.govde_rengi = Color::new(data.govde[0], data.govde[1], data.govde[2], 255);
            p.canta_rengi = Color::new(data.canta[0], data.canta[1], data.canta[2], 255);
            p.goz_rengi = Color::new(data.goz[0], data.goz[1], data.goz[2], 255);
            p.glow_rengi = Color::new(data.glow[0], data.glow[1], data.glow[2], 255);
            for i in 0..3 {
                if let Some(bulunan) = list.iter().find(|s| s.isim == data.silahlar[i]) {
                    let mut yuklenen_silah = bulunan.clone();
                    for _ in 0..data.fuzyon_seviyeleri[i] {
                        yuklenen_silah.fuzyon_yukselt();
                    }
                    p.envanter[i] = yuklenen_silah;
                }
            }
        }
    }
}

fn silah_listesi_olustur() -> Vec<Silah> {
    let mut l = Vec::new();
    let s = |n: &str, h: i32, r: f32, m: i32, d: f32, p: i32, rar: Nadirlik, c: Color, a: bool, ozel: MermiOzel| Silah {
        isim: n.to_string(),
        hasar: h,
        atis_hizi: r,
        mermi_sayisi: m,
        dagilma: d,
        fiyat: p,
        seviye: rar,
        mermi_rengi: c,
        otomatik: a,
        ozel,
        fuzyon_seviyesi: 0,
    };

    // --- SAYFA 1: YAYGIN & NADİR (1-10) ---
    l.push(s("GLOCK-18", 32, 0.17, 1, 0.05, 180, Nadirlik::Yaygin, Color::YELLOW, false, MermiOzel::Normal));
    l.push(s("DESERT EAGLE", 95, 0.42, 1, 0.02, 550, Nadirlik::Nadir, Color::ORANGE, false, MermiOzel::Normal));
    l.push(s("UZI PRO", 26, 0.075, 1, 0.14, 700, Nadirlik::Nadir, NEON_YESIL, true, MermiOzel::Normal));
    l.push(s("MP5-SD", 34, 0.085, 1, 0.08, 1000, Nadirlik::Nadir, NEON_YESIL, true, MermiOzel::Normal));
    l.push(s("POMPALI", 28, 0.72, 7, 0.24, 1250, Nadirlik::Nadir, Color::RED, false, MermiOzel::Normal));
    l.push(s("AK-47", 52, 0.105, 1, 0.10, 1750, Nadirlik::Epik, NEON_TURUNCU, true, MermiOzel::Normal));
    l.push(s("M4A1-S", 46, 0.082, 1, 0.05, 2000, Nadirlik::Epik, NEON_MAVI, true, MermiOzel::Normal));
    l.push(s("P90 TR", 36, 0.055, 1, 0.12, 2300, Nadirlik::Epik, NEON_MAVI, true, MermiOzel::Normal));
    l.push(s("SCAR-H", 78, 0.13, 1, 0.04, 2700, Nadirlik::Epik, NEON_SARI, true, MermiOzel::Normal));
    l.push(s("AA-12 OTO", 34, 0.25, 9, 0.30, 3200, Nadirlik::Epik, NEON_KIRMIZI, true, MermiOzel::Normal));

    // --- SAYFA 2: EPİK & ÖZEL EFEKTLİ SİLAHLAR (11-20) ---
    l.push(s("AWP KESKIN", 480, 1.0, 1, 0.001, 3600, Nadirlik::Efsanevi, NEON_YESIL, false, MermiOzel::Delici));
    l.push(s("KRISS VECTOR", 38, 0.036, 1, 0.14, 4000, Nadirlik::Epik, NEON_MAVI, true, MermiOzel::Normal));
    l.push(s("ALEV MAKINESI", 20, 0.025, 3, 0.26, 4400, Nadirlik::Efsanevi, NEON_TURUNCU, true, MermiOzel::Alev));
    l.push(s("BUZ TOPU", 58, 0.14, 2, 0.12, 4800, Nadirlik::Efsanevi, NEON_BUZ, true, MermiOzel::Buzul));
    l.push(s("TESLA BOBINI", 68, 0.16, 1, 0.05, 5300, Nadirlik::Efsanevi, NEON_MAVI, true, MermiOzel::Yildirim));
    l.push(s("M249 SAW", 55, 0.06, 1, 0.16, 5800, Nadirlik::Efsanevi, NEON_SARI, true, MermiOzel::Normal));
    l.push(s("BARRETT .50", 780, 1.15, 1, 0.001, 6400, Nadirlik::Efsanevi, NEON_KIRMIZI, false, MermiOzel::Delici));
    l.push(s("BOMBA ATAR", 220, 0.52, 1, 0.08, 7000, Nadirlik::Efsanevi, NEON_TURUNCU, false, MermiOzel::Patlayici));
    l.push(s("PLAZMA TUFENGI", 125, 0.13, 1, 0.02, 7600, Nadirlik::Efsanevi, NEON_MOR, true, MermiOzel::Normal));
    l.push(s("MINIGUN", 48, 0.026, 2, 0.22, 8400, Nadirlik::Efsanevi, NEON_TURUNCU, true, MermiOzel::Normal));

    // --- SAYFA 3: EFSANEVİ & AĞIR SİLAHLAR (21-30) ---
    l.push(s("RAILGUN", 1150, 0.85, 1, 0.0, 9200, Nadirlik::Ilahi, NEON_MAVI, false, MermiOzel::Delici));
    l.push(s("EJDER NEFESI", 46, 0.22, 12, 0.34, 10000, Nadirlik::Ilahi, NEON_TURUNCU, true, MermiOzel::Alev));
    l.push(s("YILDIRIM YAYI", 175, 0.18, 3, 0.09, 10800, Nadirlik::Ilahi, NEON_SARI, true, MermiOzel::Yildirim));
    l.push(s("BUZUL FIRTINASI", 74, 0.08, 4, 0.18, 11800, Nadirlik::Ilahi, NEON_BUZ, true, MermiOzel::Buzul));
    l.push(s("ROKETATAR RPG", 520, 0.68, 1, 0.04, 12800, Nadirlik::Ilahi, NEON_KIRMIZI, false, MermiOzel::Patlayici));
    l.push(s("LAZER TARAMALI", 88, 0.036, 1, 0.03, 14000, Nadirlik::Ilahi, NEON_KIRMIZI, true, MermiOzel::Delici));
    l.push(s("KAOS TOPU", 155, 0.15, 5, 0.26, 15500, Nadirlik::Ilahi, NEON_MOR, true, MermiOzel::Patlayici));
    l.push(s("ZEUS MIZRAGI", 360, 0.24, 2, 0.03, 17000, Nadirlik::Ilahi, NEON_SARI, true, MermiOzel::Yildirim));
    l.push(s("CEHENNEM ATESI", 52, 0.022, 5, 0.30, 18800, Nadirlik::Ilahi, NEON_TURUNCU, true, MermiOzel::Alev));
    l.push(s("KARADELIK TOPU", 660, 0.48, 2, 0.06, 20800, Nadirlik::Ilahi, NEON_MOR, true, MermiOzel::Patlayici));

    // --- SAYFA 4: İLAHİ & TANRISAL SİLAHLAR (31-40) --- (Allah la dalga yok beyler gücünden dolayı...)
    l.push(s("KUANTUM DELICI", 260, 0.06, 3, 0.04, 23000, Nadirlik::Ilahi, NEON_MAVI, true, MermiOzel::Delici));
    l.push(s("MUTLAK SIFIR", 130, 0.045, 6, 0.22, 25500, Nadirlik::Ilahi, NEON_BUZ, true, MermiOzel::Buzul));
    l.push(s("THOR CEKICI", 560, 0.20, 4, 0.12, 28500, Nadirlik::Ilahi, NEON_SARI, true, MermiOzel::Yildirim));
    l.push(s("SUPERNOVA", 400, 0.14, 6, 0.25, 32000, Nadirlik::Ilahi, NEON_TURUNCU, true, MermiOzel::Patlayici));
    l.push(s("HIPER LAZER", 240, 0.025, 2, 0.01, 36000, Nadirlik::Ilahi, NEON_PEMBE, true, MermiOzel::Delici));
    l.push(s("KIYAMET SAATI", 460, 0.10, 8, 0.28, 41000, Nadirlik::Ilahi, NEON_KIRMIZI, true, MermiOzel::Patlayici));
    l.push(s("GALAKSI YOK EDICI", 880, 0.12, 5, 0.15, 47000, Nadirlik::Ilahi, NEON_MOR, true, MermiOzel::Yildirim));
    l.push(s("TANRI PARMAGI", 3200, 0.32, 1, 0.0, 54000, Nadirlik::Ilahi, NEON_SARI, true, MermiOzel::Delici));
    l.push(s("OMEGA KOZMOS", 680, 0.045, 10, 0.32, 62000, Nadirlik::Ilahi, NEON_MAVI, true, MermiOzel::Patlayici));
    l.push(s("SONSUZLUK KILICI", 1450, 0.028, 12, 0.26, 75000, Nadirlik::Ilahi, NEON_SARI, true, MermiOzel::Yildirim));

    l
}