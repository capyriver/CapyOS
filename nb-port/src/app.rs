// Application edition and local development diagnostics.
pub fn ed_name(e: i32) -> &'static str { match e { 2 => "Ultra", 1 => "Pro", _ => "Free" } }

fn app_log(m: &str) {
    unsafe { if gDev == 0 { return; } }
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(std::env::temp_dir().join("capyos_dev.log")) {
        let _ = writeln!(f, "{:?} {}", std::time::SystemTime::now(), m);
    }
}
