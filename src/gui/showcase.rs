//! Bajo el mosaico, cuando no hay filtro ni búsqueda: un esquema de cómo se conectan las
//! apps alrededor de iureDesk y un carrusel con las capturas de la suite (iureDesk de
//! protagonista).

use super::theme::{self, pal};
use super::view::{caps_label, flat_button, paint_badge, two_tone, Badge};
use super::{LauncherApp, Selected, Shots};
use crate::catalog::APPS;
use eframe::egui::{
    self, pos2, vec2, Align2, Color32, CornerRadius, FontId, Rect, Sense, Stroke, StrokeKind, Ui,
};
use std::f32::consts::{PI, TAU};
use std::time::{Duration, Instant};

/// La app del centro.
const HUB: &str = "iuredesk";
/// Qué hace iureDesk con cada una (ver `iuredesk/crates/integrations`), en el orden del esquema.
const LINKS: &[(&str, &str)] = &[
    ("iurefficient", "Cuenta, documentos y CRM"),
    ("iureditor", "Abrir y editar textos"),
    ("iuretranscribe", "Grabar y transcribir"),
    ("iurevoz", "Dictado y voz"),
    ("iureocr", "Texto de escaneados"),
    ("iuredav", "Adjuntos como enlace"),
    ("iurefiles", "Archivos de este equipo"),
    ("iureproject", "Planes en «Hoy»"),
];
/// Segundos que se queda cada captura.
const SLIDE: Duration = Duration::from_secs(6);
/// Capturas de cada app que no es iureDesk.
const PER_APP: usize = 2;

/// Nombre de un nodo del esquema: una app o la cuenta de Iurefficient.
fn node_name(id: &str) -> &'static str {
    match super::app_name(id) {
        "" => "Iurefficient",
        name => name,
    }
}

fn app_index(id: &str) -> Option<usize> {
    APPS.iter().position(|a| a.id == id)
}

fn header(ui: &mut Ui, n: usize, title: &str, right: &str) {
    ui.add_space(26.0);
    ui.horizontal(|ui| {
        caps_label(ui, &format!("{n:02} / {title}"), 11.0, pal().muted);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            caps_label(ui, right, 11.0, pal().faint);
        });
    });
    ui.add_space(10.0);
}

impl LauncherApp {
    /// Esquema y carrusel; `n` es el número de la última sección del mosaico.
    pub(super) fn showcase(&mut self, ui: &mut Ui, n: usize) {
        self.links_section(ui, n + 1);
        self.carousel_section(ui, n + 2);
    }

    /// Capturas del carrusel: (id de la app, índice). Las de iureDesk intercaladas con las de
    /// las demás, para que aparezca una de cada dos veces.
    fn slides(&self) -> Vec<(&'static str, usize)> {
        let count = |id: &str| match self.shots.get(id) {
            Some(Shots::Ready(v)) => v.len(),
            _ => 0,
        };
        let hub: Vec<_> = (0..count(HUB)).map(|k| (HUB, k)).collect();
        let mut others = Vec::new();
        for k in 0..PER_APP {
            for app in APPS.iter().filter(|a| a.id != HUB) {
                if k < count(app.id) {
                    others.push((app.id, k));
                }
            }
        }
        let mut out = Vec::new();
        for j in 0..hub.len().max(others.len()) {
            out.extend(hub.get(j));
            out.extend(others.get(j));
        }
        out
    }

    fn carousel_section(&mut self, ui: &mut Ui, n: usize) {
        for app in APPS {
            self.load_shots(app.id, app.repo);
        }
        let slides = self.slides();
        header(ui, n, "La suite en imágenes", "");
        if slides.is_empty() {
            let loading = APPS
                .iter()
                .any(|a| matches!(self.shots.get(a.id), Some(Shots::Loading)));
            ui.horizontal(|ui| {
                if loading {
                    ui.spinner();
                }
                let t = if loading {
                    "Cargando capturas…"
                } else {
                    "Sin capturas por ahora."
                };
                ui.label(egui::RichText::new(t).color(pal().faint));
            });
            return;
        }
        let len = slides.len();
        let (mut idx, mut since) = self.carousel;
        idx %= len;

        let w = ui.available_width();
        let h = (w * 0.5).clamp(220.0, 420.0);
        let (rect, resp) = ui.allocate_exact_size(vec2(w, h), Sense::click());
        let hovered = ui.rect_contains_pointer(rect);
        // Avanza solo, salvo con el ratón encima.
        if hovered {
            since = Instant::now();
        } else if since.elapsed() >= SLIDE {
            idx = (idx + 1) % len;
            since = Instant::now();
        }
        ui.ctx()
            .request_repaint_after(SLIDE.saturating_sub(since.elapsed()));

        let (id, k) = slides[idx];
        let Some(Shots::Ready(v)) = self.shots.get(id) else {
            return;
        };
        let Some((caption, tex)) = v.get(k).cloned() else {
            return;
        };
        let app = app_index(id).map(|i| &APPS[i]);
        let accent = app.map_or(pal().info, |a| theme::accent(a.accent));
        let hub = id == HUB;
        let painter = ui.painter_at(rect);
        painter.rect(
            rect,
            CornerRadius::same(6),
            pal().surface,
            Stroke::new(
                if hub { 1.5 } else { 1.0 },
                if hub { accent } else { pal().line },
            ),
            StrokeKind::Inside,
        );

        // Imagen ajustada sobre una barra con el nombre y el pie de foto.
        let bar_h = 40.0;
        let area = Rect::from_min_max(rect.min + vec2(14.0, 14.0), rect.max - vec2(14.0, bar_h));
        let s = tex.size_vec2();
        let scale = (area.width() / s.x).min(area.height() / s.y);
        let img = Rect::from_center_size(area.center(), s * scale);
        egui::Image::new((tex.id(), img.size()))
            .corner_radius(4)
            .paint_at(ui, img);
        painter.rect_stroke(
            img,
            CornerRadius::same(4),
            Stroke::new(1.0, pal().line),
            StrokeKind::Outside,
        );
        let bar = Rect::from_min_max(pos2(rect.left() + 14.0, rect.bottom() - bar_h), rect.max);
        let icon =
            Rect::from_center_size(pos2(bar.left() + 11.0, bar.center().y), vec2(22.0, 22.0));
        self.icons.paint(&painter, icon, id, accent);
        let name = painter.layout_job(two_tone(super::app_name(id), 14.0, accent));
        let name_w = name.size().x;
        painter.galley(
            pos2(icon.right() + 8.0, bar.center().y - name.size().y / 2.0),
            name,
            pal().text,
        );
        let count = painter.text(
            pos2(bar.right() - 14.0, bar.center().y),
            Align2::RIGHT_CENTER,
            format!("{} / {len}", idx + 1),
            FontId::proportional(12.0),
            pal().faint,
        );
        if !caption.is_empty() {
            let left = icon.right() + 8.0 + name_w + 12.0;
            let room = (count.left() - 12.0 - left).max(0.0);
            let mut job = egui::text::LayoutJob::simple_singleline(
                caption,
                FontId::proportional(13.0),
                pal().muted,
            );
            job.wrap = egui::text::TextWrapping::truncate_at_width(room);
            let galley = painter.layout_job(job);
            painter.galley(
                pos2(left, bar.center().y - galley.size().y / 2.0),
                galley,
                pal().muted,
            );
        }

        // Flechas (encima de la imagen: ganan el clic).
        let mut go: i32 = 0;
        if hovered && len > 1 {
            for (dir, x) in [(-1, rect.left() + 30.0), (1, rect.right() - 30.0)] {
                let c = pos2(x, area.center().y);
                let r = Rect::from_center_size(c, vec2(36.0, 36.0));
                let a = ui
                    .interact(r, egui::Id::unique(("carousel-arrow", dir)), Sense::click())
                    .on_hover_cursor(egui::CursorIcon::PointingHand);
                let fill = if a.hovered() {
                    pal().surface_hi
                } else {
                    pal().surface
                };
                painter.circle(c, 18.0, fill, Stroke::new(1.0, pal().line));
                painter.text(
                    c,
                    Align2::CENTER_CENTER,
                    if dir < 0 { "‹" } else { "›" },
                    FontId::proportional(22.0),
                    pal().text,
                );
                if a.clicked() {
                    go = dir;
                }
            }
        }
        if go == 0
            && resp
                .on_hover_cursor(egui::CursorIcon::ZoomIn)
                .on_hover_text("Ver en grande")
                .clicked()
        {
            self.viewer = Some((id, k));
        }

        // Puntos: uno por captura, los de iureDesk con su color.
        ui.add_space(8.0);
        let hub_color = app_index(HUB).map_or(pal().info, |i| theme::accent(APPS[i].accent));
        let gap = 14.0;
        let total = gap * (len as f32 - 1.0);
        let (dots, _) = ui.allocate_exact_size(vec2(w, 14.0), Sense::hover());
        let x0 = dots.center().x - total / 2.0;
        for (j, (sid, _)) in slides.iter().enumerate() {
            let c = pos2(x0 + gap * j as f32, dots.center().y);
            let r = ui
                .interact(
                    Rect::from_center_size(c, vec2(gap, 14.0)),
                    egui::Id::unique(("carousel-dot", j)),
                    Sense::click(),
                )
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text(super::app_name(sid));
            let on = j == idx;
            let color = if *sid == HUB { hub_color } else { pal().faint };
            if on {
                ui.painter().circle_filled(c, 4.5, color);
            } else {
                ui.painter().circle_stroke(c, 3.5, Stroke::new(1.2, color));
            }
            if r.clicked() {
                go = j as i32 - idx as i32;
            }
        }
        if go != 0 {
            idx = (idx as i32 + go).rem_euclid(len as i32) as usize;
            since = Instant::now();
        }
        self.carousel = (idx, since);
    }

    /// Esquema: iureDesk en el centro y, alrededor, con qué hace equipo.
    fn links_section(&mut self, ui: &mut Ui, n: usize) {
        header(ui, n, "Cómo se conectan", "Todo pasa por iureDesk");
        let w = ui.available_width();
        let narrow = w < 560.0;
        let h = if narrow { 440.0 } else { 510.0 };
        let (rect, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
        let painter = ui.painter_at(rect);
        painter.rect(
            rect,
            CornerRadius::same(6),
            pal().surface,
            Stroke::new(1.0, pal().line),
            StrokeKind::Inside,
        );
        let center = rect.center() + vec2(0.0, 6.0);
        let label_w = if narrow { 96.0 } else { 160.0 };
        let rx = (w / 2.0 - label_w / 2.0 - 16.0).min(360.0);
        // Arriba cabe el texto del primer nodo; abajo, el de los últimos.
        let ry = h / 2.0 - 82.0;
        let node = if narrow { 38.0 } else { 46.0 };
        let hub_i = app_index(HUB);
        let hub_accent = hub_i.map_or(pal().info, |i| theme::accent(APPS[i].accent));

        let big = if narrow { 64.0 } else { 80.0 };
        let hub_name = painter.layout_job(two_tone(super::app_name(HUB), 17.0, hub_accent));
        // Hasta dónde llega el centro hacia abajo, con su nombre.
        let hub_bottom = big * 0.95 + 6.0 + hub_name.size().y + 4.0;

        let mut open = None;
        let count = LINKS.len();
        for (j, (id, what)) in LINKS.iter().enumerate() {
            let a = -PI / 2.0 + TAU * j as f32 / count as f32;
            let pos = center + vec2(rx * a.cos(), ry * a.sin());
            let i = app_index(id);
            let accent = i.map_or(pal().info, |i| theme::accent(APPS[i].accent));
            // Línea al centro, de su color, y un punto a medio camino.
            let line = Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 110);
            // La del nodo de abajo (con un número par de nodos) sale de debajo del nombre del
            // centro, para no cruzarlo.
            let below = pos.y > center.y && (pos.x - center.x).abs() < 1.0;
            let (from, dot) = if below {
                let edge = pos.y - node * 0.72;
                let from = center.y + hub_bottom;
                (pos2(center.x, from), pos2(center.x, (from + edge) / 2.0))
            } else {
                (center, center + (pos - center) * 0.55)
            };
            painter.line_segment([from, pos], Stroke::new(1.6, line));
            painter.circle_filled(dot, 3.0, accent);

            let icon = Rect::from_center_size(pos, vec2(node, node));
            painter.circle_filled(pos, node * 0.72, pal().surface);
            self.icons.paint(&painter, icon, id, accent);
            let installed = match i {
                Some(i) => self.rows[i].installed.is_some(),
                None => self.account_connected(),
            };
            if installed {
                paint_badge(
                    &painter,
                    icon.right_bottom() - vec2(2.0, 2.0),
                    7.0,
                    Badge::Ok,
                    pal().surface,
                );
            }
            // Nombre y qué hace, centrados; el nodo de arriba los lleva encima para no
            // chocar con el centro.
            let name = painter.layout_job(two_tone(node_name(id), 13.0, accent));
            let what = (!narrow).then(|| {
                // Un solo renglón: si no cabe, se corta con «…».
                let mut job = egui::text::LayoutJob::simple_singleline(
                    what.to_string(),
                    FontId::proportional(11.5),
                    pal().faint,
                );
                job.wrap = egui::text::TextWrapping::truncate_at_width(label_w);
                job.halign = egui::Align::Center;
                painter.layout_job(job)
            });
            let text_h = name.size().y + what.as_ref().map_or(0.0, |g| g.size().y + 1.0);
            let above = j == 0;
            let top = if above {
                icon.top() - 5.0 - text_h
            } else {
                icon.bottom() + 5.0
            };
            let name_h = name.size().y;
            painter.galley(pos2(pos.x - name.size().x / 2.0, top), name, pal().text);
            if let Some(g) = what {
                painter.galley(pos2(pos.x, top + name_h + 1.0), g, pal().faint);
            }
            let hit = Rect::from_min_max(
                pos2(pos.x - label_w / 2.0, top.min(icon.top())),
                pos2(pos.x + label_w / 2.0, (top + text_h).max(icon.bottom())),
            );
            let tip = format!(
                "{} · {}{}",
                node_name(id),
                LINKS[j].1,
                if installed { "" } else { " (sin instalar)" }
            );
            if ui
                .interact(hit, egui::Id::unique(("link", j)), Sense::click())
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text(tip)
                .clicked()
            {
                open = Some(match i {
                    Some(i) => Selected::App(i),
                    None => Selected::Account,
                });
            }
        }

        // El centro: halo, icono grande y nombre.
        let halo =
            Color32::from_rgba_unmultiplied(hub_accent.r(), hub_accent.g(), hub_accent.b(), 34);
        painter.circle_filled(center, big * 0.95, halo);
        painter.circle_stroke(center, big * 0.95, Stroke::new(1.5, hub_accent));
        let icon = Rect::from_center_size(center, vec2(big, big));
        self.icons.paint(&painter, icon, HUB, hub_accent);
        let name_pos = pos2(
            center.x - hub_name.size().x / 2.0,
            center.y + big * 0.95 + 6.0,
        );
        painter.galley(name_pos, hub_name, pal().text);
        if let Some(i) = hub_i {
            let hit = Rect::from_center_size(center, vec2(big * 1.9, big * 1.9));
            if ui
                .interact(hit, egui::Id::unique("link-hub"), Sense::click())
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text(format!("{} · {}", APPS[i].name, APPS[i].description))
                .clicked()
            {
                open = Some(Selected::App(i));
            }
        }
        if let Some(s) = open {
            self.selected = Some(s);
        }

        if let Some(i) = hub_i {
            ui.add_space(10.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    egui::RichText::new(
                        "iureDesk llama a cada app cuando la necesita; las que tienes instaladas \
                         llevan ✓.",
                    )
                    .size(13.0)
                    .color(pal().faint),
                );
                if self.rows[i].installed.is_none()
                    && flat_button(ui, "Conocer iureDesk", Some(hub_accent), vec2(0.0, 28.0))
                        .clicked()
                {
                    self.selected = Some(Selected::App(i));
                }
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Cada app del catálogo, salvo la del centro, tiene su nodo en el esquema (y ninguno sobra).
    #[test]
    fn links_cover_the_catalog() {
        for app in APPS.iter().filter(|a| a.id != HUB) {
            let n = LINKS.iter().filter(|(id, _)| *id == app.id).count();
            assert_eq!(n, 1, "{}", app.id);
        }
        for (id, _) in LINKS {
            assert!(*id == "iurefficient" || app_index(id).is_some(), "{id}");
        }
    }
}
