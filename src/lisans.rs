//! Bilgisayara bağlı parola kontrolü.
//! Doğru parola bir kez girilir; aynı bilgisayarda bir daha sorulmaz.

use std::path::PathBuf;

// PAROLAYI BURADAN DEĞİŞTİR
const PAROLA: &str = "Desenciisa1234";

/// Lisans varsa ya da doğru parola girilirse true döner. Vazgeçilirse false.
pub fn kontrol() -> bool {
    if std::fs::read_to_string(dosya_yolu()).is_ok_and(|s| s.trim() == imza()) {
        return true;
    }
    let mut mesaj = "Parolayı girin:";
    loop {
        match parola_sor(mesaj) {
            None => return false,
            Some(p) if p == PAROLA => break,
            Some(_) => mesaj = "Parola yanlış, tekrar girin:",
        }
    }
    let yol = dosya_yolu();
    if let Some(klasor) = yol.parent() {
        let _ = std::fs::create_dir_all(klasor);
    }
    let _ = std::fs::write(yol, imza());
    true
}

fn gizli_komut(program: &str) -> std::process::Command {
    #[allow(unused_mut)]
    let mut komut = std::process::Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        komut.creation_flags(0x0800_0000); // siyah pencere açılmasın
    }
    komut
}

/// Windows parola penceresi. İptal edilirse ya da açılamazsa None.
fn parola_sor(mesaj: &str) -> Option<String> {
    const PENCERE: &str = r"
[Console]::OutputEncoding = [Text.Encoding]::UTF8
Add-Type -AssemblyName System.Windows.Forms
$f = New-Object Windows.Forms.Form
$f.Text = 'GİZEM YAZILIM'
$f.ClientSize = '320,120'
$f.StartPosition = 'CenterScreen'
$f.FormBorderStyle = 'FixedDialog'
$f.MaximizeBox = $false
$f.TopMost = $true
$l = New-Object Windows.Forms.Label
$l.SetBounds(15,12,290,20)
$l.Text = $env:GIZEM_MESAJ
$t = New-Object Windows.Forms.TextBox
$t.SetBounds(15,38,290,24)
$t.UseSystemPasswordChar = $true
$ok = New-Object Windows.Forms.Button
$ok.SetBounds(140,78,80,28)
$ok.Text = 'Giriş'
$ok.DialogResult = 'OK'
$c = New-Object Windows.Forms.Button
$c.SetBounds(225,78,80,28)
$c.Text = 'Çıkış'
$c.DialogResult = 'Cancel'
$f.Controls.AddRange(@($l,$t,$ok,$c))
$f.AcceptButton = $ok
$f.CancelButton = $c
$f.Add_Shown({ $f.Activate(); $t.Focus() })
if ($f.ShowDialog() -ne 'OK') { exit 1 }
[Console]::Out.Write($t.Text)
";
    let cikti = gizli_komut("powershell")
        .args(["-NoProfile", "-STA", "-Command", PENCERE])
        .env("GIZEM_MESAJ", mesaj)
        .output()
        .ok()?;
    cikti
        .status
        .success()
        .then(|| String::from_utf8_lossy(&cikti.stdout).into_owned())
}

fn dosya_yolu() -> PathBuf {
    let kok = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    kok.join("GizemYazilim").join("lisans.dat")
}

/// Bilgisayar kimliği + parola özeti (FNV-1a). Parola değişirse yeniden sorulur.
fn imza() -> String {
    let veri = format!("{}|{}|GIZEM", bilgisayar_kimligi(), PAROLA);
    let ozet = veri.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3)
    });
    format!("{ozet:016x}")
}

/// Windows'un kurulumda ürettiği MachineGuid değeri.
fn bilgisayar_kimligi() -> String {
    let mut komut = gizli_komut("reg");
    komut.args([
        "query",
        r"HKLM\SOFTWARE\Microsoft\Cryptography",
        "/v",
        "MachineGuid",
        "/reg:64",
    ]);
    komut
        .output()
        .ok()
        .and_then(|c| {
            String::from_utf8_lossy(&c.stdout)
                .lines()
                .find(|l| l.contains("MachineGuid"))
                .and_then(|l| l.split_whitespace().last())
                .map(str::to_owned)
        })
        .unwrap_or_else(|| std::env::var("COMPUTERNAME").unwrap_or_default())
}
