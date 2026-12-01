/// Pasta de dados própria do fork dentro do perfil do usuário.
pub const APP_DIR_NAME: &str = "MultiAlt Unlocked";
/// Pasta usada pelo MultiAlt original. Os arquivos compatíveis são copiados
/// uma única vez para a pasta do fork, sem apagar nem sobrescrever a origem.
pub const LEGACY_APP_DIR_NAME: &str = "Roblox Account Manager";
/// Identificador Tauri antigo. O diretório app_local_data_dir muda quando
/// o identificador muda; estes dados também precisam acompanhar o fork.
pub const LEGACY_TAURI_APP_IDENTIFIER: &str = "com.luanmacea.roblox-account-manager";
pub const TAURI_APP_IDENTIFIER: &str = "org.multialt.unlocked";
/// Arquivo vazio ao lado do executável que força o modo portátil (dados na
/// própria pasta do exe, como nas versões antigas).
pub const PORTABLE_MARKER: &str = "portable.txt";
/// Sobrescreve a pasta de dados (usado nos testes e por quem quer pasta própria).
pub const DATA_DIR_ENV: &str = "RAM_DATA_DIR";

/// Arquivos e pastas que pertencem ao usuário e migram junto com ele.
pub const DATA_FILES: &[&str] = &[
    "AccountData.json",
    // A chave que abre o vault sem senha. Tem que viajar **junto** com o
    // `AccountData.json` na migração de pasta e no backup: um vault cifrado sem
    // a chave dele é um vault perdido. O custo é honesto e está na doc — o zip
    // de backup passa a carregar a chave, então o que protege um backup vazado
    // é o embrulho do aparelho, não o DPAPI (que só abre no perfil de origem).
    "AccountData.key",
    "RAMSettings.ini",
    "RAMTheme.ini",
    "RAMThemePresets.json",
    "RAMScripts.json",
    "RAMAvatars.json",
    // Favoritos (com os links dos servidores VIP), jogos e servidores recentes.
    // Moravam só no `localStorage` do WebView e ficavam fora do backup.
    "RAMGameLists.json",
    // Presets de launch (contas → jogo/servidor) e os horários deles.
    "RAMLaunchPresets.json",
    // Gravações (sequências de teclas, cliques e esperas) e qual vale para quem.
    "RAMRecordings.json",
    // Histórico de sessões por conta (uma linha JSON por evento, 90 dias).
    "RAMSessionHistory.jsonl",
    // Resumo diário e estatísticas do status do Discord.
    "RAMDiscordStats.json",
    "AccountControlData.json",
];
/// Diretórios permitidos dentro dos backups/restores do usuário. Não inclua
/// aqui `backups/` nem `exports/`: isso permitiria restaurar um ZIP dentro
/// do próprio catálogo de ZIPs.
pub const DATA_DIRS: &[&str] = &["RAMThemeFonts", "python"];

/// Diretórios copiados ao migrar o perfil para uma identidade de aplicativo
/// nova. Backups e exports são preservados, mas não viram alvos de restauração.
pub const PROFILE_MIGRATION_DIRS: &[&str] = &[
    "RAMThemeFonts",
    "python",
    "backups",
    "exports",
];

/// Pasta do executável (onde as versões antigas guardavam tudo).
pub fn exe_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|p| p.to_path_buf()))
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_default())
}

/// `%LOCALAPPDATA%\\MultiAlt Unlocked` no Windows (mesma raiz que o
/// catálogo de versões e os backups de isolamento já usam), o equivalente
/// em cada outro SO, ou `None` quando a variável não existe.
pub fn app_data_root() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);

    #[cfg(target_os = "macos")]
    let base = std::env::var_os("HOME")
        .map(|home| PathBuf::from(home).join("Library").join("Application Support"));

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local").join("share")));

    base.map(|base| base.join(APP_DIR_NAME))
}

/// Caminho de dados do MultiAlt original, usado apenas como origem de migração.
pub fn legacy_app_data_root() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);

    #[cfg(target_os = "macos")]
    let base = std::env::var_os("HOME")
        .map(|home| PathBuf::from(home).join("Library").join("Application Support"));

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local").join("share")));

    base.map(|base| base.join(LEGACY_APP_DIR_NAME))
}

fn local_data_dir_base() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);

    #[cfg(target_os = "macos")]
    let base = std::env::var_os("HOME")
        .map(|home| PathBuf::from(home).join("Library").join("Application Support"));

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local").join("share")));

    base
}

/// app_local_data_dir novo do fork, calculado antes de criar a janela Tauri.
pub fn app_local_data_root() -> Option<PathBuf> {
    local_data_dir_base().map(|base| base.join(TAURI_APP_IDENTIFIER))
}

/// app_local_data_dir usado pelo identificador do MultiAlt original.
pub fn legacy_tauri_app_local_data_root() -> Option<PathBuf> {
    local_data_dir_base().map(|base| base.join(LEGACY_TAURI_APP_IDENTIFIER))
}

/// Decide a pasta de dados. Separada da leitura do ambiente para poder ser
/// testada: precedência é variável de ambiente → modo portátil → perfil do
/// usuário → pasta do exe (último recurso, quando não há perfil).
fn decide_data_dir(
    env_override: Option<PathBuf>,
    portable: bool,
    app_root: Option<PathBuf>,
    exe_dir: PathBuf,
) -> PathBuf {
    if let Some(dir) = env_override.filter(|d| !d.as_os_str().is_empty()) {
        return dir;
    }
    if portable {
        return exe_dir;
    }
    app_root.unwrap_or(exe_dir)
}

/// Copia itens nomeados sem sobrescrever arquivos existentes no destino.
/// Diretórios são mesclados, permitindo retomar migrações parciais.
fn migrate_named_data_items(from: &Path, to: &Path, file_names: &[&str], directory_names: &[&str]) -> Vec<String> {
    let mut migrated = Vec::new();
    if from == to || !from.exists() || std::fs::create_dir_all(to).is_err() {
        return migrated;
    }
    for name in file_names {
        let source = from.join(name);
        let target = to.join(name);
        if source.is_file() {
            match copy_file_without_overwrite(&source, &target) {
                Ok(true) => migrated.push((*name).to_string()),
                Ok(false) => {}
                Err(error) => eprintln!(
                    "Aviso: não foi possível migrar {}: {}",
                    source.display(),
                    error
                ),
            }
        }
    }
    for name in directory_names {
        let source = from.join(name);
        let target = to.join(name);
        if source.is_dir() && copy_dir_recursive(&source, &target).is_ok_and(|count| count > 0) {
            migrated.push((*name).to_string());
        }
    }
    migrated
}

pub fn migrate_data_files(from: &Path, to: &Path) -> Vec<String> {
    migrate_named_data_items(from, to, DATA_FILES, PROFILE_MIGRATION_DIRS)
}

/// Catálogo de versões e backups de isolamento ficam fora da pasta principal.
pub fn migrate_legacy_auxiliary_data() -> Vec<String> {
    let (Some(from), Some(to)) = (legacy_app_data_root(), app_data_root()) else {
        return Vec::new();
    };
    migrate_named_data_items(&from, &to, &["RAMVersions.json"], &["RobloxVersions", "IsolationBackup"])
}

/// Copia o diretório local inteiro do antigo bundle identifier para o novo.
/// A origem é mantida e arquivos já presentes no destino não são sobrescritos.
pub fn migrate_legacy_tauri_app_local_data_dir(to: &Path) {
    use std::collections::HashSet;
    use std::sync::{Mutex, OnceLock};
    static MIGRATED: OnceLock<Mutex<HashSet<PathBuf>>> = OnceLock::new();
    let migrated = MIGRATED.get_or_init(|| Mutex::new(HashSet::new()));
    let mut completed = migrated.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if completed.contains(to) { return; }
    let Some(from) = legacy_tauri_app_local_data_root() else {
        completed.insert(to.to_path_buf());
        return;
    };
    if from == to || !from.exists() {
        completed.insert(to.to_path_buf());
        return;
    }
    match copy_dir_recursive(&from, to) {
        Ok(count) => {
            completed.insert(to.to_path_buf());
            if count > 0 {
                eprintln!("Dados locais do aplicativo migrados: {} arquivo(s)", count);
            }
        }
        Err(error) => {
            eprintln!("Aviso: migração de dados locais incompleta: {}", error);
        }
    }
}

/// Copia um arquivo inteiro para um temporário no mesmo diretório e só então
/// publica o destino com rename. Uma cópia interrompida nunca deixa um
/// arquivo parcial que seria confundido com uma migração concluída.
fn copy_file_without_overwrite(from: &Path, to: &Path) -> std::io::Result<bool> {
    if to.exists() {
        return Ok(false);
    }
    // Open the source before creating anything in the destination. A
    // missing/inaccessible source must not leave an empty destination tree.
    let mut source = std::fs::File::open(from)?;
    let parent = to.parent().ok_or_else(|| {
        std::io::Error::new(std::io::ErrorKind::InvalidInput, "destination has no parent directory")
    })?;
    std::fs::create_dir_all(parent)?;
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let temporary = parent.join(format!(
        ".multi-alt-migration-{}-{}.tmp",
        std::process::id(),
        nonce
    ));
    let mut destination = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary)?;

    let copied = std::io::copy(&mut source, &mut destination)
        .and_then(|_| destination.sync_all());
    drop(destination);
    if let Err(error) = copied {
        let _ = std::fs::remove_file(&temporary);
        return Err(error);
    }

    if to.exists() {
        let _ = std::fs::remove_file(&temporary);
        return Ok(false);
    }
    match std::fs::rename(&temporary, to) {
        Ok(()) => Ok(true),
        Err(_error) if to.exists() => {
            let _ = std::fs::remove_file(&temporary);
            Ok(false)
        }
        Err(error) => {
            let _ = std::fs::remove_file(&temporary);
            Err(error)
        }
    }
}

/// Mescla diretórios recursivamente e copia somente arquivos ausentes.
fn copy_dir_recursive(from: &Path, to: &Path) -> std::io::Result<usize> {
    std::fs::create_dir_all(to)?;
    let mut copied = 0usize;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let source = entry.path();
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copied += copy_dir_recursive(&source, &target)?;
        } else if copy_file_without_overwrite(&source, &target)? {
            copied += 1;
        }
    }
    Ok(copied)
}
/// Pasta onde o app lê e grava os dados do usuário, resolvida uma vez por
/// processo (com a migração da pasta do exe feita junto, na primeira vez).
pub fn get_runtime_data_dir() -> PathBuf {
    static RESOLVED: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    RESOLVED
        .get_or_init(|| {
            let exe = exe_dir();
            let portable = exe.join(PORTABLE_MARKER).exists();
            let dir = decide_data_dir(
                std::env::var_os(DATA_DIR_ENV).map(PathBuf::from),
                portable,
                app_data_root(),
                exe.clone(),
            );
            let _ = std::fs::create_dir_all(&dir);
            let mut migrated = migrate_data_files(&exe, &dir);

            // Importa os arquivos suportados da instalação original para a
            // pasta isolada do fork. A origem nunca é apagada e arquivos que
            // já existam no destino nunca são sobrescritos.
            if !portable {
                if let Some(legacy_root) = legacy_app_data_root() {
                    migrated.extend(
                        migrate_data_files(&legacy_root, &dir)
                            .into_iter()
                            .map(|name| name + " (legacy app data)"),
                    );
                }
            }
            migrated.extend(
                migrate_legacy_auxiliary_data()
                    .into_iter()
                    .map(|name| name + " (legacy auxiliary data)"),
            );

            if !migrated.is_empty() {
                eprintln!(
                    "Dados migrados para {}: {}",
                    dir.display(),
                    migrated.join(", ")
                );
            }
            dir
        })
        .clone()
}

pub fn get_settings_path() -> PathBuf {
    get_runtime_data_dir().join("RAMSettings.ini")
}

pub fn get_theme_path() -> PathBuf {
    get_runtime_data_dir().join("RAMTheme.ini")
}

pub fn get_theme_presets_path() -> PathBuf {
    get_runtime_data_dir().join("RAMThemePresets.json")
}

/// Mora aqui, e não em `data/scripts.rs`, porque aquele arquivo é montado
/// isolado pelo teste de integração `security_regression_scripts_store` e não
/// pode referenciar outros módulos do crate.
pub fn get_scripts_path() -> PathBuf {
    get_runtime_data_dir().join("RAMScripts.json")
}

/// Avatares salvos da aba de avatares gratuitos.
pub fn get_avatars_path() -> PathBuf {
    get_runtime_data_dir().join("RAMAvatars.json")
}

/// Favoritos, jogos recentes e servidores recentes (`data/game_lists.rs`).
pub fn get_game_lists_path() -> PathBuf {
    get_runtime_data_dir().join("RAMGameLists.json")
}

/// Presets de launch (`data/launch_presets.rs`).
pub fn get_launch_presets_path() -> PathBuf {
    get_runtime_data_dir().join("RAMLaunchPresets.json")
}

/// Gravações (`data/recordings.rs`).
pub fn get_recordings_path() -> PathBuf {
    get_runtime_data_dir().join(crate::data::recordings::RECORDINGS_FILE_NAME)
}

/// Histórico de sessões (`data/session_history.rs`).
pub fn get_session_history_path() -> PathBuf {
    get_runtime_data_dir().join(crate::data::session_history::SESSION_HISTORY_FILE_NAME)
}

/// Pasta de trabalho da automação Python (docs/features/python-automation.md).
pub fn get_python_workspace_dir() -> PathBuf {
    get_runtime_data_dir().join("python")
}

pub fn get_theme_fonts_dir() -> PathBuf {
    get_runtime_data_dir().join("RAMThemeFonts")
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeFontAssetImportResult {
    pub file: String,
    pub suggested_family: String,
}

fn sanitize_font_family_from_path(path: &Path) -> String {
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Custom Font")
        .trim();
    if stem.is_empty() {
        return "Custom Font".to_string();
    }
    stem.to_string()
}

fn is_allowed_font_ext(ext: &str) -> bool {
    matches!(ext, "ttf" | "otf" | "woff" | "woff2")
}

fn to_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}


#[cfg(test)]
mod settings_paths_tests {
    use super::*;

    fn exe_dir() -> PathBuf {
        std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|p| p.to_path_buf()))
            .expect("the test binary has a parent directory")
    }

    fn temp_dir(name: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("ram-paths-{name}-{nanos}"));
        std::fs::create_dir_all(&dir).expect("temp dir");
        dir
    }

    #[test]
    fn the_runtime_data_dir_is_absolute_and_stable() {
        let dir = get_runtime_data_dir();
        assert!(dir.is_absolute(), "{}", dir.display());
        assert_eq!(get_runtime_data_dir(), dir, "resolvida uma vez por processo");
    }

    #[test]
    fn every_settings_path_lives_in_the_runtime_data_dir() {
        let cases = [
            (get_settings_path(), "RAMSettings.ini"),
            (get_scripts_path(), "RAMScripts.json"),
            (get_avatars_path(), "RAMAvatars.json"),
            (get_game_lists_path(), "RAMGameLists.json"),
            (get_launch_presets_path(), "RAMLaunchPresets.json"),
            (get_recordings_path(), "RAMRecordings.json"),
            (get_session_history_path(), "RAMSessionHistory.jsonl"),
            (get_theme_path(), "RAMTheme.ini"),
            (get_theme_presets_path(), "RAMThemePresets.json"),
            (get_theme_fonts_dir(), "RAMThemeFonts"),
            (get_python_workspace_dir(), "python"),
        ];
        for (path, expected) in cases {
            assert_eq!(path.file_name().and_then(|n| n.to_str()), Some(expected));
            assert_eq!(path.parent(), Some(get_runtime_data_dir().as_path()));
        }
    }

    // ---- escolha da pasta de dados ------------------------------------------------

    #[test]
    fn the_env_override_wins_over_everything() {
        let dir = decide_data_dir(
            Some(PathBuf::from("D:/custom")),
            true,
            Some(PathBuf::from("C:/users/x/AppData/Local/RAM")),
            PathBuf::from("C:/app"),
        );
        assert_eq!(dir, PathBuf::from("D:/custom"));
    }

    #[test]
    fn an_empty_env_override_is_ignored() {
        let dir = decide_data_dir(
            Some(PathBuf::new()),
            false,
            Some(PathBuf::from("C:/profile/RAM")),
            PathBuf::from("C:/app"),
        );
        assert_eq!(dir, PathBuf::from("C:/profile/RAM"));
    }

    #[test]
    fn the_portable_marker_keeps_the_data_next_to_the_executable() {
        let dir = decide_data_dir(
            None,
            true,
            Some(PathBuf::from("C:/profile/RAM")),
            PathBuf::from("C:/app"),
        );
        assert_eq!(dir, PathBuf::from("C:/app"));
    }

    #[test]
    fn without_a_marker_the_data_goes_to_the_user_profile() {
        let dir = decide_data_dir(
            None,
            false,
            Some(PathBuf::from("C:/profile/RAM")),
            PathBuf::from("C:/app"),
        );
        assert_eq!(dir, PathBuf::from("C:/profile/RAM"));
    }

    #[test]
    fn without_a_user_profile_it_falls_back_to_the_executable_directory() {
        let dir = decide_data_dir(None, false, None, PathBuf::from("C:/app"));
        assert_eq!(dir, PathBuf::from("C:/app"));
    }

    #[test]
    fn the_app_data_root_ends_with_the_app_folder_name() {
        if let Some(root) = app_data_root() {
            assert_eq!(root.file_name().and_then(|n| n.to_str()), Some(APP_DIR_NAME));
            assert!(root.is_absolute(), "{}", root.display());
        }
    }

    #[test]
    fn the_legacy_app_data_root_uses_the_original_folder_name() {
        if let Some(root) = legacy_app_data_root() {
            assert_eq!(root.file_name().and_then(|n| n.to_str()), Some(LEGACY_APP_DIR_NAME));
            assert_ne!(root, app_data_root().unwrap_or_default());
        }
    }

    #[test]
    fn the_app_local_data_root_uses_the_fork_bundle_identifier() {
        if let Some(root) = app_local_data_root() {
            assert_eq!(root.file_name().and_then(|n| n.to_str()), Some(TAURI_APP_IDENTIFIER));
        }
    }

    #[test]
    fn the_legacy_tauri_data_root_uses_the_original_bundle_identifier() {
        if let Some(root) = legacy_tauri_app_local_data_root() {
            assert_eq!(root.file_name().and_then(|n| n.to_str()), Some(LEGACY_TAURI_APP_IDENTIFIER));
        }
    }

    // ---- migração ------------------------------------------------------------------

    #[test]
    fn migration_copies_the_user_files_and_keeps_the_originals() {
        let from = temp_dir("mig-from");
        let to = temp_dir("mig-to");
        std::fs::write(from.join("AccountData.json"), b"[]").unwrap();
        std::fs::write(from.join("RAMSettings.ini"), b"[General]\n").unwrap();
        std::fs::write(from.join("RAMDiscordStats.json"), b"{}").unwrap();
        std::fs::create_dir_all(from.join("RAMThemeFonts").join("sub")).unwrap();
        std::fs::write(from.join("RAMThemeFonts").join("sub").join("a.ttf"), b"font").unwrap();

        let migrated = migrate_data_files(&from, &to);

        assert!(migrated.contains(&"AccountData.json".to_string()));
        assert!(migrated.contains(&"RAMSettings.ini".to_string()));
        assert!(migrated.contains(&"RAMDiscordStats.json".to_string()));
        assert!(migrated.contains(&"RAMThemeFonts".to_string()));
        assert_eq!(std::fs::read(to.join("AccountData.json")).unwrap(), b"[]");
        assert_eq!(std::fs::read(to.join("RAMDiscordStats.json")).unwrap(), b"{}");
        assert_eq!(
            std::fs::read(to.join("RAMThemeFonts").join("sub").join("a.ttf")).unwrap(),
            b"font"
        );
        // O original continua lá: voltar para uma versão antiga do app não perde nada.
        assert!(from.join("AccountData.json").exists());

        let _ = std::fs::remove_dir_all(&from);
        let _ = std::fs::remove_dir_all(&to);
    }

    #[test]
    fn migration_never_overwrites_what_is_already_in_the_destination() {
        let from = temp_dir("mig-keep-from");
        let to = temp_dir("mig-keep-to");
        std::fs::write(from.join("AccountData.json"), b"old").unwrap();
        std::fs::write(to.join("AccountData.json"), b"current").unwrap();

        let migrated = migrate_data_files(&from, &to);

        assert!(migrated.is_empty());
        assert_eq!(std::fs::read(to.join("AccountData.json")).unwrap(), b"current");

        let _ = std::fs::remove_dir_all(&from);
        let _ = std::fs::remove_dir_all(&to);
    }

    #[test]
    fn profile_migration_dirs_do_not_expand_the_backup_restore_allowlist() {
        assert!(PROFILE_MIGRATION_DIRS.contains(&"backups"));
        assert!(PROFILE_MIGRATION_DIRS.contains(&"exports"));
        assert!(!DATA_DIRS.contains(&"backups"));
        assert!(!DATA_DIRS.contains(&"exports"));
    }

    #[test]
    fn directory_migration_merges_without_overwriting_existing_files() {
        let from = temp_dir("merge-from");
        let to = temp_dir("merge-to");
        std::fs::create_dir_all(from.join("python").join("scripts")).unwrap();
        std::fs::create_dir_all(to.join("python").join("scripts")).unwrap();
        std::fs::create_dir_all(from.join("backups")).unwrap();
        std::fs::create_dir_all(from.join("exports")).unwrap();
        std::fs::write(from.join("python").join("scripts").join("existing.py"), b"legacy").unwrap();
        std::fs::write(from.join("python").join("scripts").join("new.py"), b"new").unwrap();
        std::fs::write(from.join("backups").join("backup.zip"), b"backup-archive").unwrap();
        std::fs::write(from.join("exports").join("accounts.json"), b"encrypted-export").unwrap();
        std::fs::write(to.join("python").join("scripts").join("existing.py"), b"current").unwrap();
        let migrated = migrate_data_files(&from, &to);
        assert!(migrated.contains(&"python".to_string()));
        assert!(migrated.contains(&"backups".to_string()));
        assert!(migrated.contains(&"exports".to_string()));
        assert_eq!(std::fs::read(to.join("python").join("scripts").join("existing.py")).unwrap(), b"current");
        assert_eq!(std::fs::read(to.join("python").join("scripts").join("new.py")).unwrap(), b"new");
        assert_eq!(std::fs::read(to.join("backups").join("backup.zip")).unwrap(), b"backup-archive");
        assert_eq!(std::fs::read(to.join("exports").join("accounts.json")).unwrap(), b"encrypted-export");
        assert!(from.join("python").join("scripts").join("new.py").exists());
        assert!(from.join("backups").join("backup.zip").exists());
        assert!(from.join("exports").join("accounts.json").exists());
        let _ = std::fs::remove_dir_all(&from);
        let _ = std::fs::remove_dir_all(&to);
    }

    #[test]
    fn failed_file_migration_leaves_no_partial_destination_or_temp_file() {
        let dir = temp_dir("copy-failure");
        let source = dir.join("missing-source.bin");
        let destination = dir.join("target").join("copied.bin");

        assert!(copy_file_without_overwrite(&source, &destination).is_err());
        assert!(!destination.exists());
        let target_dir = destination.parent().unwrap();
        assert!(!target_dir.exists());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn auxiliary_migration_copies_versions_and_isolation_without_overwriting() {
        let from = temp_dir("aux-from");
        let to = temp_dir("aux-to");
        std::fs::write(from.join("RAMVersions.json"), b"legacy-catalog").unwrap();
        std::fs::create_dir_all(from.join("RobloxVersions").join("channel")).unwrap();
        std::fs::write(from.join("RobloxVersions").join("channel").join("version.txt"), b"installed").unwrap();
        std::fs::create_dir_all(from.join("IsolationBackup").join("Scripts")).unwrap();
        std::fs::write(from.join("IsolationBackup").join("Scripts").join("restore.ps1"), b"script").unwrap();
        std::fs::create_dir_all(to.join("RobloxVersions").join("channel")).unwrap();
        std::fs::write(to.join("RobloxVersions").join("channel").join("version.txt"), b"current").unwrap();
        let migrated = migrate_named_data_items(&from, &to, &["RAMVersions.json"], &["RobloxVersions", "IsolationBackup"]);
        assert!(migrated.contains(&"RAMVersions.json".to_string()));
        assert!(migrated.contains(&"IsolationBackup".to_string()));
        assert_eq!(std::fs::read(to.join("RAMVersions.json")).unwrap(), b"legacy-catalog");
        assert_eq!(std::fs::read(to.join("RobloxVersions").join("channel").join("version.txt")).unwrap(), b"current");
        assert_eq!(std::fs::read(to.join("IsolationBackup").join("Scripts").join("restore.ps1")).unwrap(), b"script");
        let _ = std::fs::remove_dir_all(&from);
        let _ = std::fs::remove_dir_all(&to);
    }

    #[test]
    fn migration_is_a_noop_when_the_source_is_the_destination() {
        let dir = temp_dir("mig-same");
        std::fs::write(dir.join("AccountData.json"), b"[]").unwrap();

        assert!(migrate_data_files(&dir, &dir).is_empty());
        assert_eq!(std::fs::read(dir.join("AccountData.json")).unwrap(), b"[]");

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn migration_of_a_missing_source_does_nothing() {
        let to = temp_dir("mig-missing-to");
        let missing = to.join("nao-existe");

        assert!(migrate_data_files(&missing, &to).is_empty());

        let _ = std::fs::remove_dir_all(&to);
    }

    #[test]
    fn the_settings_paths_are_all_distinct() {
        let all = [
            get_settings_path(),
            get_theme_path(),
            get_theme_presets_path(),
            get_theme_fonts_dir(),
        ];
        let mut unique = all.to_vec();
        unique.sort();
        unique.dedup();
        assert_eq!(unique.len(), all.len());
    }

    // ---- font helpers -------------------------------------------------------------

    #[test]
    fn is_allowed_font_ext_accepts_only_the_four_lowercase_web_font_extensions() {
        for ext in ["ttf", "otf", "woff", "woff2"] {
            assert!(is_allowed_font_ext(ext), "{ext} should be allowed");
        }
        for ext in ["", "TTF", "WOFF2", "eot", "ttc", "json", "exe", "ttf2", ".ttf"] {
            assert!(!is_allowed_font_ext(ext), "{ext:?} should be rejected");
        }
    }

    #[test]
    fn sanitize_font_family_from_path_uses_the_trimmed_file_stem() {
        assert_eq!(
            sanitize_font_family_from_path(Path::new("C:\\fonts\\My Font.ttf")),
            "My Font"
        );
        assert_eq!(
            sanitize_font_family_from_path(Path::new("/usr/share/fonts/Inter-Regular.otf")),
            "Inter-Regular"
        );
        // Only the last extension is stripped.
        assert_eq!(
            sanitize_font_family_from_path(Path::new("Family.Bold.woff2")),
            "Family.Bold"
        );
        assert_eq!(sanitize_font_family_from_path(Path::new("NoExtension")), "NoExtension");
    }

    #[test]
    fn sanitize_font_family_from_path_falls_back_to_custom_font() {
        assert_eq!(sanitize_font_family_from_path(Path::new("")), "Custom Font");
        assert_eq!(sanitize_font_family_from_path(Path::new("   .ttf")), "Custom Font");
        assert_eq!(sanitize_font_family_from_path(Path::new("..")), "Custom Font");
    }

    #[test]
    fn to_hex_encodes_bytes_as_lowercase_pairs() {
        assert_eq!(to_hex(&[]), "");
        assert_eq!(to_hex(&[0x00]), "00");
        assert_eq!(to_hex(&[0x0f]), "0f");
        assert_eq!(to_hex(&[0xff]), "ff");
        assert_eq!(to_hex(&[0xde, 0xad, 0xbe, 0xef]), "deadbeef");
        assert_eq!(to_hex(&[0x01, 0x23, 0x45, 0x67, 0x89, 0xab, 0xcd, 0xef]), "0123456789abcdef");

        let all: Vec<u8> = (0u8..=255).collect();
        let hex = to_hex(&all);
        assert_eq!(hex.len(), 512);
        assert!(hex.chars().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()));
    }

    #[test]
    fn the_font_import_result_serializes_its_fields_verbatim() {
        let result = ThemeFontAssetImportResult {
            file: "abc123.ttf".to_string(),
            suggested_family: "My Font".to_string(),
        };
        let json = serde_json::to_value(&result).unwrap();
        assert_eq!(json["file"], "abc123.ttf");
        assert_eq!(
            json["suggested_family"], "My Font",
            "no rename_all: the frontend sees snake_case here"
        );
    }
}
