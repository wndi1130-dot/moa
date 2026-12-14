mod icon_art;
use std::{
    env, fs, io,
    path::PathBuf,
    process::Command,
    time::{Duration, Instant},
};
fn main() -> io::Result<()> {
    println!("cargo:rerun-if-changed=icon_art.rs");
    println!("cargo:rerun-if-changed=build.rs");
    let out = PathBuf::from(env::var_os("OUT_DIR").ok_or(io::ErrorKind::NotFound)?);
    let image = icon_art::png(256)?;
    fs::write(out.join("moa.ico"), icon_art::ico(&image))?;
    fs::write(out.join("moa.png"), image)?;
    fs::write(out.join("moa.rgba"), icon_art::rgba(64))?;
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return Ok(());
    }
    let msvc = env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc");
    let mut cmd = if msvc {
        Command::new("rc.exe")
    } else {
        Command::new("windres.exe")
    };
    let file = if msvc { "moa.res" } else { "moa.o" };
    fs::write(out.join("moa.rc"), "1 ICON \"moa.ico\"\r\n")?;
    if msvc {
        cmd.args(["/nologo", "/fomoa.res", "moa.rc"]);
    } else {
        cmd.args(["-i", "moa.rc", "-o", file, "-O", "coff"]);
    }
    let mut child = cmd.current_dir(&out).spawn()?;
    let start = Instant::now();
    loop {
        if let Some(status) = child.try_wait()? {
            if !status.success() {
                return Err(io::Error::other("아이콘 리소스를 만들지 못했습니다."));
            }
            break;
        }
        if start.elapsed() > Duration::from_secs(25) {
            child.kill()?;
            let _ = child.wait();
            return Err(io::ErrorKind::TimedOut.into());
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    println!(
        "cargo:rustc-link-arg-bin=contest-day={}",
        out.join(file).display()
    );
    Ok(())
}
