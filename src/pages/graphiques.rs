//! Graphiques SVG générés côté serveur (aucune bibliothèque, aucun style en ligne).

use crate::model::ClassementAnnee;
use crate::pages::composants::{milliers_l, ordinal_l};
use crate::Langue;
use maud::{html, Markup, PreEscaped};

/// Classement national par année, échelle logarithmique, 1er en haut.
pub fn progression(classements: &[ClassementAnnee], l: Langue) -> Option<Markup> {
    let mut pts: Vec<(i32, u32, u32)> = classements.iter().filter_map(|c| c.national.map(|(p, n)| (c.annee, p, n))).collect();
    pts.sort();
    if pts.len() < 2 {
        return None;
    }
    let (w, h, mx, my) = (720.0_f64, 260.0_f64, 56.0_f64, 34.0_f64);
    let pire = pts.iter().map(|p| p.1).max().unwrap_or(1).max(10) as f64;
    let y = |rang: u32| my + ((rang.max(1) as f64).ln() / pire.ln()) * (h - 2.0 * my);
    let x = |i: usize| mx + i as f64 * (w - 2.0 * mx) / (pts.len() - 1) as f64;
    let mut svg = format!(r#"<svg class="progression" viewBox="0 0 {w} {h}" role="img" aria-label="{}">"#, l.t("Classement national FFV par année", "FFV national ranking by year"));
    for rang in [1u32, 10, 100, 1000, 10000, 100000] {
        if (rang as f64) <= pire {
            svg += &format!(r#"<line class="grille" x1="{mx}" x2="{}" y1="{y:.1}" y2="{y:.1}"/><text class="axe" x="{}" y="{:.1}">{}</text>"#, w - mx, mx - 8.0, y(rang) + 4.0, milliers_l(rang as u64, l), y = y(rang));
        }
    }
    let ligne: Vec<String> = pts.iter().enumerate().map(|(i, p)| format!("{:.1},{:.1}", x(i), y(p.1))).collect();
    svg += &format!(r#"<polyline class="courbe" points="{}"/>"#, ligne.join(" "));
    for (i, (annee, rang, total)) in pts.iter().enumerate() {
        svg += &format!(
            r#"<circle class="point" cx="{:.1}" cy="{:.1}" r="5"><title>{annee}{} {} {} {}</title></circle><text class="annee" x="{:.1}" y="{}">{annee}</text><text class="etiquette" x="{:.1}" y="{:.1}">{}</text>"#,
            x(i), y(*rang), l.t(" :", ":"), ordinal_l(*rang, l), l.t("sur", "out of"), milliers_l(*total as u64, l), x(i), h - 8.0, x(i), y(*rang) - 11.0, ordinal_l(*rang, l)
        );
    }
    svg += "</svg>";
    Some(html! { (PreEscaped(svg)) })
}

/// Flèche qui indique où va le vent (il vient de `deg`).
pub fn fleche(deg: f64) -> Markup {
    let r = (deg + 180.0).rem_euclid(360.0);
    html! {
        (PreEscaped(format!(r#"<svg class="fleche" viewBox="0 0 24 24" aria-hidden="true"><g transform="rotate({r:.0} 12 12)"><path d="M12 3 L18 15 L12 12 L6 15 Z"/><line x1="12" y1="12" x2="12" y2="21"/></g></svg>"#)))
    }
}
