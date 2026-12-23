// Accès Internet derrière un proxy d'entreprise.
// Ordre : proxy saisi dans les Paramètres, puis proxy de Windows (Paramètres > Réseau > Proxy,
// adresse fixe ou script de configuration .pac), puis variables HTTPS_PROXY / HTTP_PROXY.
use std::time::Duration;

/// Client HTTP qui passe par le proxy trouvé, s'il y en a un.
/// Renvoie aussi le proxy utilisé, pour l'afficher en cas d'erreur.
pub fn agent(manual: &str) -> (ureq::Agent, Option<String>) {
    let mut b = ureq::AgentBuilder::new().timeout(Duration::from_secs(15));
    let found = find(manual);
    if let Some(p) = &found {
        if let Ok(px) = ureq::Proxy::new(with_scheme(p)) {
            b = b.proxy(px);
        }
    }
    (b.build(), found)
}

fn find(manual: &str) -> Option<String> {
    let manual = manual.trim();
    if !manual.is_empty() {
        return Some(manual.to_string());
    }
    if let Some(p) = system() {
        return Some(p);
    }
    for var in ["HTTPS_PROXY", "https_proxy", "HTTP_PROXY", "http_proxy"] {
        if let Ok(v) = std::env::var(var) {
            if !v.trim().is_empty() {
                return Some(v.trim().to_string());
            }
        }
    }
    None
}

fn with_scheme(p: &str) -> String {
    if p.contains("://") {
        p.to_string()
    } else {
        format!("http://{p}")
    }
}

/// "proxy:8080" ou "http=proxy:8080;https=proxy2:8443" → le proxy pour https
fn parse_server(s: &str) -> Option<String> {
    let s = s.trim();
    if s.is_empty() {
        return None;
    }
    if !s.contains('=') {
        return Some(s.to_string());
    }
    let parts: Vec<(&str, &str)> = s.split(';').filter_map(|x| x.trim().split_once('=')).collect();
    for want in ["https", "http"] {
        if let Some((_, v)) = parts.iter().find(|(k, _)| k.eq_ignore_ascii_case(want)) {
            return Some(v.trim().to_string());
        }
    }
    parts.first().map(|(_, v)| v.trim().to_string())
}

/// Premier « PROXY hôte:port » d'un script .pac (le proxy principal dans la plupart des réseaux)
fn from_pac_text(text: &str) -> Option<String> {
    let mut rest = text;
    while let Some(i) = rest.find("PROXY") {
        let after = &rest[i + 5..];
        if after.starts_with(|ch: char| ch.is_whitespace()) {
            let cand: String = after
                .trim_start()
                .chars()
                .take_while(|ch| !ch.is_whitespace() && !matches!(ch, ';' | '"' | '\'' | ')' | ','))
                .collect();
            if cand.contains(':') && !cand.contains('+') {
                return Some(cand);
            }
        }
        rest = after;
    }
    None
}

fn fetch_pac(url: &str) -> Option<String> {
    let url = url.trim();
    if let Some(path) = url.strip_prefix("file:///").or_else(|| url.strip_prefix("file://")) {
        return std::fs::read_to_string(path.replace("%20", " ")).ok();
    }
    // le script .pac se télécharge sans proxy, sur le réseau interne
    ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(5))
        .build()
        .get(url)
        .call()
        .ok()?
        .into_string()
        .ok()
}

#[cfg(windows)]
fn system() -> Option<String> {
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;
    let key = RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey("Software\\Microsoft\\Windows\\CurrentVersion\\Internet Settings")
        .ok()?;
    let enabled: u32 = key.get_value("ProxyEnable").unwrap_or(0);
    if enabled == 1 {
        if let Ok(server) = key.get_value::<String, _>("ProxyServer") {
            if let Some(p) = parse_server(&server) {
                return Some(p);
            }
        }
    }
    if let Ok(pac) = key.get_value::<String, _>("AutoConfigURL") {
        if let Some(p) = fetch_pac(&pac).and_then(|t| from_pac_text(&t)) {
            return Some(p);
        }
    }
    // « Détecter automatiquement les paramètres » : script WPAD habituel
    fetch_pac("http://wpad/wpad.dat").and_then(|t| from_pac_text(&t))
}

#[cfg(not(windows))]
fn system() -> Option<String> {
    None
}

/// Message court et lisible à partir d'une erreur réseau
pub fn explain(err: &str, proxy: &Option<String>) -> String {
    let e = err.to_lowercase();
    if e.contains("407") {
        "Le proxy demande une identification que l'application ne sait pas fournir.".into()
    } else if e.contains("dns") && proxy.is_none() {
        "Pas d'accès direct à Internet et aucun proxy trouvé dans Windows.".into()
    } else if e.contains("dns") || e.contains("connect") {
        format!("Le proxy {} ne répond pas.", proxy.as_deref().unwrap_or(""))
    } else if e.contains("timed out") || e.contains("timeout") {
        "Le service météo n'a pas répondu à temps.".into()
    } else {
        "Le service météo n'a pas pu être joint.".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lit_les_formats_de_windows() {
        assert_eq!(parse_server("proxy:8080").as_deref(), Some("proxy:8080"));
        assert_eq!(parse_server("http=a:80;https=b:8443").as_deref(), Some("b:8443"));
        assert_eq!(parse_server("ftp=f:21;http=a:80").as_deref(), Some("a:80"));
    }

    #[test]
    fn lit_un_pac() {
        let pac = r#"function FindProxyForURL(url, host) {
            if (isPlainHostName(host)) return "DIRECT";
            return "PROXY proxy.exemple.fr:8080; PROXY secours:3128; DIRECT";
        }"#;
        assert_eq!(from_pac_text(pac).as_deref(), Some("proxy.exemple.fr:8080"));
        assert_eq!(from_pac_text("return \"DIRECT\";"), None);
    }
}
