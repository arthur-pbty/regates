//! Graphiques SVG générés côté serveur (aucune bibliothèque, aucun style en ligne).
//!
//! Les places sont en pourcentage de la largeur et de la hauteur : le dessin s'étire avec l'écran, le texte garde sa taille.
//! Chaque texte porte la largeur de graphique à partir de laquelle il tient sans en toucher un autre (classes `d d…`, voir `.graphe .d`).
//! Même méthode que SailStats et DevStats.

use crate::model::ClassementAnnee;
use crate::pages::composants::{milliers_l, ordinal_l};
use crate::Langue;
use maud::{html, Markup, PreEscaped};

/// Hauteur utile du graphique le plus bas et du plus haut (px), voir `.graphe` : 180 et 340 px moins les marges du haut et du bas.
const HAUTEURS: [f64; 2] = [122.0, 282.0];
/// Marges à gauche et à droite du dessin, bordures comprises (px).
const MARGES: f64 = 88.0;
/// Largeur d'un caractère de 12 px (px), chiffres et police à chasse fixe.
const CARACTERE: f64 = 7.2;
/// Largeurs de graphique où des textes apparaissent (px) : les mêmes que dans la feuille de styles.
const PALIERS: [u32; 15] = [290, 310, 325, 340, 360, 400, 440, 500, 540, 590, 680, 740, 860, 1000, 1200];
/// Le graphique le plus étroit (téléphone de 320 px).
const ETROIT: f64 = 256.0;

/// Texte d'un graphique : son point d'attache (parts de la largeur et de la hauteur), son décalage vers le bas et la place qu'il prend à gauche et à droite (px).
#[derive(Clone, Copy)]
struct Texte {
    x: f64,
    y: f64,
    dy: f64,
    gauche: f64,
    droite: f64,
}

impl Texte {
    fn centre(x: f64, y: f64, texte: &str) -> Self {
        let demi = texte.chars().count() as f64 * CARACTERE / 2.0;
        Texte { x, y, dy: 0.0, gauche: demi, droite: demi }
    }

    /// Deux textes sont-ils sur la même ligne, quelle que soit la hauteur du graphique ?
    fn meme_ligne(&self, autre: &Texte) -> bool {
        let [a, b] = HAUTEURS.map(|h| (self.y - autre.y) * h + self.dy - autre.dy);
        a.min(b) < 14.0 && a.max(b) > -14.0
    }
}

/// Largeur utile (px) à partir de laquelle chaque texte ne touche ni un texte plus important, ni le cadre. `textes` va du plus important au moins important.
fn largeurs(textes: &[Texte]) -> Vec<f64> {
    let part = |px: f64, part: f64| if px <= 0.0 { 0.0 } else { px / part.max(1e-6) };
    textes
        .iter()
        .enumerate()
        .map(|(i, t)| {
            let voisins = textes[..i].iter().filter(|v| v.meme_ligne(t)).map(|v| {
                let (a, b) = if v.x < t.x { (v, t) } else { (t, v) };
                part(a.droite + b.gauche + 5.0, b.x - a.x)
            });
            // à gauche, la marge est prise par les places de l'échelle
            let cadre = part(t.gauche - 5.0, t.x).max(part(t.droite - 18.0, 1.0 - t.x));
            voisins.fold(cadre, f64::max)
        })
        .collect()
}

/// Classe qui n'affiche un texte qu'à partir de la largeur utile `l`. Rien s'il ne tient jamais.
fn palier(l: f64) -> Option<String> {
    let l = l + MARGES;
    if l <= ETROIT {
        return Some(String::new());
    }
    // au-delà de 860 px, le texte passe de 12 à 14 px
    let l = if l > 740.0 { l * 14.0 / 12.0 } else { l };
    PALIERS.iter().find(|p| l <= **p as f64).map(|p| format!(" d d{p}"))
}

/// Classement national par année, échelle logarithmique, 1er en haut.
pub fn progression(classements: &[ClassementAnnee], l: Langue) -> Option<Markup> {
    let mut pts: Vec<(i32, u32, u32)> = classements.iter().filter_map(|c| c.national.map(|(p, n)| (c.annee, p, n))).collect();
    pts.sort();
    if pts.len() < 2 {
        return None;
    }
    let dernier = pts.len() - 1;
    let pire = pts.iter().map(|p| p.1).max().unwrap_or(1).max(10) as f64;
    // le plus mauvais classement reste au-dessus des années : son texte tient dessous
    let y = |rang: u32| 0.85 * (rang.max(1) as f64).ln() / pire.ln();
    let x = |i: usize| i as f64 / dernier as f64;
    let mut svg = format!(r#"<svg class="graphe graphe-courbe" role="img" aria-label="{}">"#, l.t("Classement national FFV par année", "FFV national ranking by year"));
    for rang in [1u32, 10, 100, 1000, 10000, 100000] {
        if (rang as f64) <= pire {
            svg += &format!(r#"<line class="grille" x1="0" x2="100%" y1="{y:.2}%" y2="{y:.2}%"/><text class="axe" x="0" y="{y:.2}%" dx="-12" dy="4">{}</text>"#, milliers_l(rang as u64, l), y = y(rang) * 100.0);
        }
    }
    for (i, p) in pts.windows(2).enumerate() {
        svg += &format!(r#"<line class="courbe" x1="{:.2}%" y1="{:.2}%" x2="{:.2}%" y2="{:.2}%"/>"#, x(i) * 100.0, y(p[0].1) * 100.0, x(i + 1) * 100.0, y(p[1].1) * 100.0);
    }
    for (i, (annee, rang, total)) in pts.iter().enumerate() {
        svg += &format!(
            r#"<circle class="point" cx="{:.2}%" cy="{:.2}%" r="5"><title>{annee}{} {} {} {}</title></circle>"#,
            x(i) * 100.0, y(*rang) * 100.0, l.t(" :", ":"), ordinal_l(*rang, l), l.t("sur", "out of"), milliers_l(*total as u64, l)
        );
    }
    // Le texte d'un point se place du côté où la courbe ne passe pas ; aux deux bouts, il reste dans le cadre.
    let mut textes: Vec<(Texte, &str, String)> = pts.iter().enumerate().map(|(i, &(_, rang, _))| {
        let r = y(rang);
        let plus_haut = |v: Option<&(i32, u32, u32)>| v.is_some_and(|v| y(v.1) < r - 0.02);
        let (avant, apres) = (i > 0 && plus_haut(pts.get(i - 1)), plus_haut(pts.get(i + 1)));
        let dessous = (avant && apres) || (i == 0 && apres) || (i == dernier && avant);
        let texte = ordinal_l(rang, l);
        let c = Texte { dy: if dessous { 21.0 } else { -11.0 }, ..Texte::centre(x(i), r, &texte) };
        let large = c.gauche + c.droite;
        let (debut, fin) = (Texte { gauche: 5.0, droite: large - 5.0, ..c }, Texte { gauche: large - 5.0, droite: 5.0, ..c });
        match (avant, apres) {
            _ if i == 0 => (debut, " debut", texte),
            _ if i == dernier => (fin, " fin", texte),
            (true, false) => (debut, " debut", texte),
            (false, true) => (fin, " fin", texte),
            _ => (c, "", texte),
        }
    }).collect();
    // les meilleures années d'abord, puis les plus récentes
    textes.sort_by(|a, b| a.0.y.total_cmp(&b.0.y).then(b.0.x.total_cmp(&a.0.x)));
    for ((t, bout, texte), l) in textes.iter().zip(largeurs(&textes.iter().map(|t| t.0).collect::<Vec<_>>())) {
        if let Some(classe) = palier(l) {
            let dx = match *bout { " debut" => -5, " fin" => 5, _ => 0 };
            svg += &format!(r#"<text class="etiquette-point{bout}{classe}" x="{:.2}%" y="{:.2}%" dx="{dx}" dy="{}">{texte}</text>"#, t.x * 100.0, t.y * 100.0, t.dy);
        }
    }
    // Années : quand la place manque, il en reste une sur deux, puis sur quatre, en partant de la dernière.
    for (i, (annee, ..)) in pts.iter().enumerate() {
        let pas = [8, 4, 2, 1].into_iter().find(|p| (dernier - i).is_multiple_of(*p)).unwrap_or(1);
        if let Some(classe) = palier(if dernier < pas { 0.0 } else { (4.0 * CARACTERE + 3.0) * dernier as f64 / pas as f64 }) {
            svg += &format!(r#"<text class="etiquette{classe}" x="{:.2}%" y="100%" dy="20">{annee}</text>"#, x(i) * 100.0);
        }
    }
    svg += "</svg>";
    Some(html! { figure.figure { (PreEscaped(svg)) } })
}

/// Flèche qui indique où va le vent (il vient de `deg`).
pub fn fleche(deg: f64) -> Markup {
    let r = (deg + 180.0).rem_euclid(360.0);
    html! {
        (PreEscaped(format!(r#"<svg class="fleche" viewBox="0 0 24 24" aria-hidden="true"><g transform="rotate({r:.0} 12 12)"><path d="M12 3 L18 15 L12 12 L6 15 Z"/><line x1="12" y1="12" x2="12" y2="21"/></g></svg>"#)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    type Place = (String, f64, f64, f64, f64, String);

    /// (classe, x, y, dx, dy, texte) de chaque texte d'un graphique.
    fn textes(svg: &str) -> Vec<Place> {
        svg.split("<text ").skip(1).map(|t| {
            let (attributs, reste) = t.split_once('>').unwrap();
            let lit = |nom: &str| attributs.split_once(&format!(r#"{nom}=""#)).map(|v| v.1.split('"').next().unwrap().to_string()).unwrap_or_default();
            let n = |nom: &str| lit(nom).trim_end_matches('%').parse().unwrap_or(0.0);
            (lit("class"), n(" x") / 100.0, n(" y") / 100.0, n("dx"), n("dy"), reste.split('<').next().unwrap().to_string())
        }).collect()
    }

    /// Marge de gauche d'un graphique large de `l` px, voir `.graphe`.
    fn gauche(l: f64) -> f64 {
        if l >= 860.0 { 76.0 } else { 64.0 }
    }

    /// Textes affichés dans un graphique large de `l` px (ce que fait la feuille de styles), avec leur boîte (gauche, droite, haut, bas) en px.
    fn affiches(textes: &[Place], l: f64) -> Vec<(String, [f64; 4])> {
        let (utile, corps, haut) = (l - gauche(l) - 24.0, if l >= 860.0 { 14.0 } else { 12.0 }, (l * 0.35).clamp(180.0, 340.0) - 58.0);
        let visible = |classe: &str| classe.split(' ').find_map(|c| c.strip_prefix('d').and_then(|n| n.parse::<f64>().ok())).is_none_or(|p| l >= p);
        textes.iter().filter(|t| visible(&t.0)).map(|(classe, x, y, dx, dy, texte)| {
            let large = texte.chars().count() as f64 * corps * 0.6;
            let part = if classe.contains("axe") || classe.contains(" fin") { 1.0 } else if classe.contains(" debut") { 0.0 } else { 0.5 };
            let gauche = x * utile + dx - large * part;
            let bas = y * haut + dy;
            (texte.clone(), [gauche, gauche + large, bas - corps * 0.75, bas])
        }).collect()
    }

    fn classements(rangs: &[u32]) -> Vec<ClassementAnnee> {
        rangs.iter().enumerate().map(|(i, r)| ClassementAnnee { annee: 2027 - rangs.len() as i32 + i as i32, national: Some((*r, 12000)), par_bateau: vec![] }).collect()
    }

    #[test]
    fn progression_sans_textes_superposes() {
        let mut g = 7u32;
        let mut hasard = |max: u32| { g = g.wrapping_mul(1_103_515_245).wrapping_add(12345); (g >> 8) % max + 1 };
        let mut cas: Vec<Vec<u32>> = vec![vec![10603, 772, 153, 334, 378, 673, 94, 979]];
        for n in [2, 3, 5, 8, 12, 20] {
            for max in [9, 900, 9000, 60000, 400000] {
                cas.push((0..n).map(|_| hasard(max)).collect());
            }
        }
        for langue in [Langue::Fr, Langue::En] {
            for rangs in &cas {
                let tous = textes(&progression(&classements(rangs), langue).unwrap().into_string());
                for l in (256..460).step_by(4).chain((460..1300).step_by(20)).map(f64::from) {
                    let v = affiches(&tous, l);
                    for (i, (a, ra)) in v.iter().enumerate() {
                        assert!(ra[0] > -gauche(l) && ra[1] < l - gauche(l), "« {a} » sort du cadre à {l} px : {ra:?}");
                        for (b, rb) in &v[i + 1..] {
                            assert!(ra[1] <= rb[0] || rb[1] <= ra[0] || ra[3] <= rb[2] || rb[3] <= ra[2], "{rangs:?} : « {a} » touche « {b} » à {l} px : {ra:?} {rb:?}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn progression_sur_telephone() {
        let tous = textes(&progression(&classements(&[10603, 772, 153, 334, 378, 673, 94, 979]), Langue::Fr).unwrap().into_string());
        let vus: Vec<String> = affiches(&tous, 326.0).into_iter().map(|t| t.0).collect();
        for t in ["94e", "153e", "772e", "2026", "2020", "10\u{202f}000", "1"] {
            assert!(vus.contains(&t.to_string()), "{t} manque à 390 px : {vus:?}");
        }
        assert_eq!(affiches(&tous, 1200.0).len(), tous.len());
        assert!(progression(&classements(&[12]), Langue::Fr).is_none());
    }
}
