use std::path::{Path, PathBuf};

/// Transforme une chaîne quelconque en slug sûr pour un nom de fichier.
///
/// - minuscules
/// - trim
/// - caractères non alphanumériques (sauf `-`) remplacés par `-`
/// - tirets en début/fin supprimés
///
/// # Exemple
/// ```
/// # use chronica_lib::utils::text::sanitize;
/// assert_eq!(sanitize("  Mon Super Titre! "), "mon-super-titre");
/// ```
pub fn sanitize(input: &str) -> String {
    input
        .to_lowercase()
        .trim()
        .replace(|c: char| !c.is_alphanumeric() && c != '-', "-")
        .trim_matches('-')
        .to_string()
}

/// Nettoie un titre pour en faire un nom de dossier valide sur le système de fichiers.
///
/// Remplace les caractères interdits par Windows (`/ \ : * ? " < > |`) par `-`,
/// tronque à 64 caractères et retire les points/espaces en début et fin.
/// Retourne `"monde"` si le résultat est vide.
pub fn sanitize_folder_name(title: &str) -> String {
    let cleaned: String = title
        .trim()
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '-',
            _ => c,
        })
        .collect();

    let cleaned = cleaned.trim_matches(|c: char| c == '.' || c.is_whitespace());
    let truncated = cleaned.chars().take(64).collect::<String>();
    if truncated.is_empty() {
        "monde".into()
    } else {
        truncated
    }
}

/// Retourne un chemin de dossier unique sous `parent` basé sur `title`.
///
/// Si le dossier existe déjà, ajoute un suffixe ` (n)` (n = 2, 3, …) jusqu'à
/// trouver un nom disponible.
pub fn unique_dir(parent: &Path, title: &str) -> PathBuf {
    let base = sanitize_folder_name(title);
    let mut candidate = parent.join(&base);
    let mut n = 2;
    while candidate.exists() {
        candidate = parent.join(format!("{base} ({n})"));
        n += 1;
    }
    candidate
}
