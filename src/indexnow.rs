//! IndexNow : prévient Bing (et les autres moteurs du protocole) des pages modifiées après une collecte.
//! La clé vient de `INDEXNOW_KEY` ; Caddy sert le fichier `/<clé>.txt` qui la prouve. Sans clé, rien n'est envoyé.

use std::time::Duration;

const API: &str = "https://api.indexnow.org/indexnow";
const HOTE: &str = "regates.arthurp.fr";

/// Corps JSON de la requête (au plus 10 000 adresses par envoi, bien au-delà de nos besoins).
pub fn corps(cle: &str, urls: &[String]) -> String {
    serde_json::json!({
        "host": HOTE,
        "key": cle,
        "keyLocation": format!("https://{HOTE}/{cle}.txt"),
        "urlList": urls,
    })
    .to_string()
}

pub async fn envoyer(urls: Vec<String>) {
    let Ok(cle) = std::env::var("INDEXNOW_KEY") else { return };
    if cle.is_empty() || urls.is_empty() {
        return;
    }
    let client = match reqwest::Client::builder().user_agent(crate::http::USER_AGENT).timeout(Duration::from_secs(20)).build() {
        Ok(c) => c,
        Err(e) => return eprintln!("indexnow : {e}"),
    };
    let n = urls.len();
    let r = client.post(API).header("content-type", "application/json; charset=utf-8").body(corps(&cle, &urls)).send().await;
    match r {
        Ok(r) if r.status().is_success() => println!("indexnow : {n} page(s) signalée(s) ({})", r.status()),
        Ok(r) => eprintln!("indexnow : réponse {}", r.status()),
        Err(e) => eprintln!("indexnow : {e}"),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn corps_avec_cle_et_adresses() {
        let c: serde_json::Value = serde_json::from_str(&super::corps("abc", &["https://regates.arthurp.fr/".into()])).unwrap();
        assert_eq!(c["keyLocation"], "https://regates.arthurp.fr/abc.txt");
        assert_eq!(c["urlList"][0], "https://regates.arthurp.fr/");
    }
}
