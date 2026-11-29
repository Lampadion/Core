//! `cargo xtask web-dev` и `web-dist`: разработка и сборка веб-сайта.
use std::{fs, process::Command};

use crate::util::{dx, workspace_root, Res};

const WEB_APP_DIR: &str = "apps/lampadion-website";
const WEB_PACKAGE: &str = "lampadion-website";
const WEB_PROFILE: &str = "web-release";
const WEB_PUBLIC_DIR: &str = "target/dx/lampadion-website/release/web/public";

// Конфиг и шаблон лежат в самом крейте сайта.
const ABOUT_CONFIG: &str = "apps/lampadion-website/about.toml";
const ABOUT_TEMPLATE: &str = "about.hbs";
const ABOUT_MANIFEST: &str = "apps/lampadion-website/Cargo.toml";
const LICENSES_FILE: &str = "licenses.html";


pub fn help() -> String {
    "cargo xtask web-dev [аргументы dx]\n\
     \n\
     Запускает `dx serve --web` для apps/lampadion-website.\n\
     \n\
     cargo xtask web-dist [аргументы dx]\n\
     \n\
     Собирает статическую версию сайта (`dx bundle --web`, профиль web-release).\n\
     Дополнительные аргументы передаются в dx как есть."
        .into()
}

/// Запускает Dioxus CLI для разработки Website.
pub fn dev(args: impl Iterator<Item = String>) -> Res<()> {
    let app_dir = workspace_root()?.join(WEB_APP_DIR);
    dx(&app_dir, &["serve", "--web", "--package", WEB_PACKAGE], args)
}

/// Собирает статическую версию Website.
pub fn dist(args: impl Iterator<Item = String>) -> Res<()> {
    let root = workspace_root()?;

    // Имена wasm и js содержат хэш содержимого, поэтому без очистки
    // старые версии остаются рядом с новыми.
    let public = root.join(WEB_PUBLIC_DIR);
    if public.exists() {
        fs::remove_dir_all(&public)?;
    }

    let app_dir = root.join(WEB_APP_DIR);
    dx(
        &app_dir,
        &["bundle", "--web", "--package", WEB_PACKAGE, "--profile", WEB_PROFILE],
        args,
    )?;

    generate_licenses()
}

/// Генерирует страницу со сторонними лицензиями прямо в dist сайта.
fn generate_licenses() -> Res<()> {
    let root = workspace_root()?;
    let public = root.join(WEB_PUBLIC_DIR);

    // dx мог положить результат в другое место или не создать public.
    if !public.is_dir() {
        return Err(format!("нет каталога {}: dx bundle не создал dist", public.display()).into());
    }

    let out = public.join(LICENSES_FILE);
    let status = Command::new("cargo")
        .current_dir(&root)
        .args(["about", "generate"])
        .args(["--manifest-path", ABOUT_MANIFEST])
        .args(["--config", ABOUT_CONFIG])
        .arg("--output-file")
        .arg(&out)
        .arg(ABOUT_TEMPLATE)
        .status()
        .map_err(|e| format!("не удалось запустить cargo-about (cargo install cargo-about): {e}"))?;

    if !status.success() {
        return Err(format!("cargo about завершился с кодом {status}").into());
    }

    println!("Лицензии записаны в {}", out.display());
    Ok(())
}
