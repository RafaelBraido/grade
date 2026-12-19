mod table;
use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Sense, Vec2};
use std::path::PathBuf;
use std::time::Instant;
use table::Table;

const ROW_H: f32 = 24.0;
const HEAD_H: f32 = 28.0;
const GUTTER_W: f32 = 60.0;
const COL_W: f32 = 140.0;

// Paleta provisória (própria, não copiada de nenhum projeto)
const BG: Color32 = Color32::from_rgb(24, 26, 31);
const BG_ALT: Color32 = Color32::from_rgb(28, 30, 36);
const HEAD_BG: Color32 = Color32::from_rgb(32, 35, 42);
const LINE: Color32 = Color32::from_rgb(44, 48, 57);
const TEXT: Color32 = Color32::from_rgb(214, 218, 226);
const TEXT_DIM: Color32 = Color32::from_rgb(128, 134, 148);
const SEL_FILL: Color32 = Color32::from_rgba_premultiplied(40, 70, 120, 90);
const SEL_EDGE: Color32 = Color32::from_rgb(92, 150, 235);

struct App {
    table: Option<Table>,
    path: Option<PathBuf>,
    load_ms: f64,
    frame_ms: f64,
    cur: (usize, usize),
    anchor: (usize, usize),
    scroll_to_cur: bool,
    err: Option<String>,
    msg: Option<String>,
}

impl App {
    fn open(&mut self, p: PathBuf) {
        let t0 = Instant::now();
        match Table::load(&p) {
            Ok(t) => {
                self.load_ms = t0.elapsed().as_secs_f64() * 1000.0;
                self.table = Some(t);
                self.path = Some(p);
                self.cur = (0, 0);
                self.anchor = (0, 0);
                self.err = None;
            }
            Err(e) => self.err = Some(e.to_string()),
        }
    }
}

impl App {
    /// Ctrl+S: grava um .xlsx ao lado do arquivo aberto (nunca sobrescreve o original).
    fn save(&mut self) {
        let (Some(t), Some(p)) = (&self.table, &self.path) else { return };
        let stem = p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "planilha".into());
        let nome = if table::ext(p) == "xlsx" { format!("{stem}-salvo.xlsx") } else { format!("{stem}.xlsx") };
        let out = p.with_file_name(nome);
        let t0 = Instant::now();
        match t.save_xlsx(&out) {
            Ok(()) => {
                self.err = None;
                self.msg = Some(format!("salvo em {} ({:.0} ms)", out.display(), t0.elapsed().as_secs_f64() * 1000.0));
            }
            Err(e) => { self.msg = None; self.err = Some(e.to_string()); }
        }
    }
}

fn rss_mb() -> f64 {
    memory_stats::memory_stats().map(|m| m.physical_mem as f64 / 1048576.0).unwrap_or(0.0)
}

impl eframe::App for App {
    fn ui(&mut self, ui_root: &mut egui::Ui, _f: &mut eframe::Frame) {
        let ctx = ui_root.ctx().clone();
        let ctx = &ctx;
        let t0 = Instant::now();
        if let Some(f) = ctx.input(|i| i.raw.dropped_files.first().cloned()) {
            self.open(f.path().to_path_buf());
        }
        let (rows, cols) = self.table.as_ref().map(|t| (t.rows, t.cols)).unwrap_or((0, 0));

        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::S)) { self.save(); }
        if rows > 0 {
            let (mut dr, mut dc, mut jump_home, mut jump_end) = (0i64, 0i64, false, false);
            let mut shift = false;
            ctx.input(|i| {
                shift = i.modifiers.shift;
                let ctrl = i.modifiers.command;
                if i.key_pressed(egui::Key::ArrowDown) { dr += 1; }
                if i.key_pressed(egui::Key::ArrowUp) { dr -= 1; }
                if i.key_pressed(egui::Key::ArrowRight) { dc += 1; }
                if i.key_pressed(egui::Key::ArrowLeft) { dc -= 1; }
                if i.key_pressed(egui::Key::PageDown) { dr += 30; }
                if i.key_pressed(egui::Key::PageUp) { dr -= 30; }
                if i.key_pressed(egui::Key::Home) { if ctrl { jump_home = true } else { dc = -(cols as i64) } }
                if i.key_pressed(egui::Key::End) { if ctrl { jump_end = true } else { dc = cols as i64 } }
            });
            if dr != 0 || dc != 0 || jump_home || jump_end {
                let (mut r, mut c) = (self.cur.0 as i64 + dr, self.cur.1 as i64 + dc);
                if jump_home { r = 0; c = 0; }
                if jump_end { r = rows as i64 - 1; c = cols as i64 - 1; }
                self.cur = (r.clamp(0, rows as i64 - 1) as usize, c.clamp(0, cols as i64 - 1) as usize);
                if !shift { self.anchor = self.cur; }
                self.scroll_to_cur = true;
            }
        }

        egui::Panel::bottom("status").show(ui_root, |ui| {
            ui.horizontal(|ui| {
                let nome = self.path.as_ref().and_then(|p| p.file_name()).map(|s| s.to_string_lossy().to_string());
                ui.label(nome.unwrap_or_else(|| "Arraste um .csv ou .xlsx para cá  (Ctrl+S salva em .xlsx)".into()));
                if let Some(t) = &self.table {
                    ui.separator();
                    ui.label(format!("{} linhas × {} colunas", t.rows, t.cols));
                    ui.separator();
                    ui.label(format!("abriu em {:.0} ms", self.load_ms));
                    ui.separator();
                    ui.label(format!("dados {:.1} MB", t.heap_bytes() as f64 / 1048576.0));
                    ui.separator();
                    ui.label(format!("processo {:.0} MB", rss_mb()));
                    ui.separator();
                    ui.label(format!("quadro {:.2} ms", self.frame_ms));
                }
                if let Some(m) = &self.msg { ui.separator(); ui.label(m); }
                if let Some(e) = &self.err { ui.colored_label(Color32::LIGHT_RED, e); }
            });
        });

        egui::CentralPanel::default().frame(egui::Frame::NONE.fill(BG)).show(ui_root, |ui| {
            let Some(t) = &self.table else { return };
            if rows == 0 { return; }
            let total = Vec2::new(GUTTER_W + cols as f32 * COL_W, HEAD_H + rows as f32 * ROW_H);
            let mut clicked: Option<(usize, usize, bool)> = None;
            let (cur, anchor, want_scroll) = (self.cur, self.anchor, self.scroll_to_cur);
            egui::ScrollArea::both().auto_shrink(false).show_viewport(ui, |ui, vp| {
                let (rect, resp) = ui.allocate_exact_size(total, Sense::click_and_drag());
                let p = ui.painter_at(ui.clip_rect());
                let o = rect.min;
                let first = ((vp.min.y / ROW_H).floor().max(0.0)) as usize;
                let last = (((vp.max.y / ROW_H).ceil()) as usize + 1).min(rows);
                let c0 = ((vp.min.x / COL_W).floor().max(0.0)) as usize;
                let c1 = (((vp.max.x / COL_W).ceil()) as usize + 1).min(cols);
                let (r_lo, r_hi) = (anchor.0.min(cur.0), anchor.0.max(cur.0));
                let (k_lo, k_hi) = (anchor.1.min(cur.1), anchor.1.max(cur.1));
                let font = FontId::proportional(13.0);
                let cell_rect = |r: usize, c: usize| Rect::from_min_size(
                    Pos2::new(o.x + GUTTER_W + c as f32 * COL_W, o.y + HEAD_H + r as f32 * ROW_H),
                    Vec2::new(COL_W, ROW_H));

                for r in first..last {
                    for c in c0..c1 {
                        let cr = cell_rect(r, c);
                        p.rect_filled(cr, 0.0, if r % 2 == 0 { BG } else { BG_ALT });
                        if r >= r_lo && r <= r_hi && c >= k_lo && c <= k_hi { p.rect_filled(cr, 0.0, SEL_FILL); }
                        p.line_segment([cr.right_top(), cr.right_bottom()], (1.0, LINE));
                        let tp = p.with_clip_rect(cr.intersect(p.clip_rect()));
                        tp.text(Pos2::new(cr.min.x + 8.0, cr.center().y), Align2::LEFT_CENTER, t.cell(r, c), font.clone(), TEXT);
                    }
                }
                let cr = cell_rect(cur.0, cur.1);
                for (a, b) in [(cr.left_top(), cr.right_top()), (cr.right_top(), cr.right_bottom()),
                               (cr.right_bottom(), cr.left_bottom()), (cr.left_bottom(), cr.left_top())] {
                    p.line_segment([a, b], (2.0, SEL_EDGE));
                }
                if want_scroll { ui.scroll_to_rect(cr.expand2(Vec2::new(GUTTER_W, HEAD_H)), None); }

                // números de linha fixos à esquerda
                let gx = o.x + vp.min.x;
                for r in first..last {
                    let y = o.y + HEAD_H + r as f32 * ROW_H;
                    let g = Rect::from_min_size(Pos2::new(gx, y), Vec2::new(GUTTER_W, ROW_H));
                    p.rect_filled(g, 0.0, HEAD_BG);
                    p.text(Pos2::new(g.max.x - 8.0, g.center().y), Align2::RIGHT_CENTER, (r + 1).to_string(), font.clone(),
                        if r >= r_lo && r <= r_hi { TEXT } else { TEXT_DIM });
                }
                // cabeçalho fixo no topo
                let hy = o.y + vp.min.y;
                p.rect_filled(Rect::from_min_size(Pos2::new(gx, hy), Vec2::new(vp.width(), HEAD_H)), 0.0, HEAD_BG);
                for c in c0..c1 {
                    let h = Rect::from_min_size(Pos2::new(o.x + GUTTER_W + c as f32 * COL_W, hy), Vec2::new(COL_W, HEAD_H));
                    p.line_segment([h.right_top(), h.right_bottom()], (1.0, LINE));
                    p.text(Pos2::new(h.min.x + 8.0, h.center().y), Align2::LEFT_CENTER, &t.headers[c],
                        FontId::proportional(12.0), if c >= k_lo && c <= k_hi { TEXT } else { TEXT_DIM });
                }
                p.rect_filled(Rect::from_min_size(Pos2::new(gx, hy), Vec2::new(GUTTER_W, HEAD_H)), 0.0, HEAD_BG);
                p.line_segment([Pos2::new(gx, hy + HEAD_H), Pos2::new(gx + vp.width(), hy + HEAD_H)], (1.0, LINE));

                if resp.clicked() || resp.dragged() {
                    if let Some(pos) = resp.interact_pointer_pos() {
                        let rr = ((pos.y - o.y - HEAD_H) / ROW_H).floor();
                        let cc = ((pos.x - o.x - GUTTER_W) / COL_W).floor();
                        if rr >= 0.0 && cc >= 0.0 {
                            let (rr, cc) = ((rr as usize).min(rows - 1), (cc as usize).min(cols - 1));
                            clicked = Some((rr, cc, resp.drag_started() || resp.clicked()));
                        }
                    }
                }
            });
            self.scroll_to_cur = false;
            if let Some((r, c, start)) = clicked {
                self.cur = (r, c);
                if start && !ctx.input(|i| i.modifiers.shift) { self.anchor = (r, c); }
            }
        });
        self.frame_ms = t0.elapsed().as_secs_f64() * 1000.0;
    }
}

fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().collect();
    if args.len() >= 3 && args[1] == "--bench" {
        let t0 = Instant::now();
        let t = Table::load(&PathBuf::from(&args[2])).expect("carregar");
        println!("linhas={} colunas={} abriu_ms={:.0} dados_MB={:.1} processo_MB={:.0}",
            t.rows, t.cols, t0.elapsed().as_secs_f64() * 1000.0, t.heap_bytes() as f64 / 1048576.0, rss_mb());
        return Ok(());
    }
    if args.len() >= 4 && args[1] == "--convert" {
        let t0 = Instant::now();
        let t = Table::load(&PathBuf::from(&args[2])).expect("carregar");
        let t1 = t0.elapsed().as_secs_f64() * 1000.0;
        t.save_xlsx(&PathBuf::from(&args[3])).expect("salvar");
        println!("leu_ms={:.0} salvou_ms={:.0} linhas={} colunas={} processo_MB={:.0}",
            t1, t0.elapsed().as_secs_f64() * 1000.0 - t1, t.rows, t.cols, rss_mb());
        return Ok(());
    }
    let mut app = App { table: None, path: None, load_ms: 0.0, frame_ms: 0.0, cur: (0, 0), anchor: (0, 0), scroll_to_cur: false, err: None, msg: None };
    if let Some(p) = args.get(1) { app.open(PathBuf::from(p)); }
    eframe::run_native("Grade", eframe::NativeOptions::default(), Box::new(move |cc| {
        cc.egui_ctx.set_visuals(egui::Visuals::dark());
        Ok(Box::new(app))
    }))
}
