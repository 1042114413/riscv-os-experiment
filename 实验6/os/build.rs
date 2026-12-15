use std::{
    fs,
    io::{self, Write},
    path::Path,
};

fn main() -> io::Result<()> {
    let dir = "../user/target/riscv64gc-unknown-none-elf/release";
    println!("cargo:rerun-if-changed=src/linker.ld");
    println!("cargo:rerun-if-changed=../user/src/bin");
    let mut apps: Vec<String> = fs::read_dir("../user/src/bin")?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("rs"))
        .map(|p| p.file_stem().unwrap().to_str().unwrap().to_owned())
        .collect();
    apps.sort();
    assert!(!apps.is_empty() && apps.len() <= 16);
    let mut f = fs::File::create("src/link_app.S")?;
    writeln!(
        f,
        ".section .data\n.balign 8\n.global _num_app\n_num_app:\n.quad {}",
        apps.len()
    )?;
    for i in 0..apps.len() {
        writeln!(f, ".quad app_{0}_start, app_{0}_end", i)?;
    }
    for (i, app) in apps.iter().enumerate() {
        let bin = format!("{}/{}", dir, app);
        println!("cargo:rerun-if-changed={}", bin);
        assert!(Path::new(&bin).is_file(), "Build user apps first: {}", bin);
        writeln!(
            f,
            ".balign 8\napp_{0}_start:\n.incbin \"{1}\"\napp_{0}_end:",
            i, bin
        )?;
    }
    Ok(())
}
