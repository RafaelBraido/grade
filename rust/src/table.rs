use calamine::{open_workbook_auto, Reader};
use rust_xlsxwriter::Workbook;
use std::path::Path;

type Res<T> = Result<T, Box<dyn std::error::Error>>;

/// Tabela compacta: todo o texto num único buffer, um offset final (u32) por célula.
pub struct Table {
    data: String,
    ends: Vec<u32>,
    pub cols: usize,
    pub rows: usize, // linhas de dados (sem cabeçalho)
    pub headers: Vec<String>,
}

impl Table {
    fn new(headers: Vec<String>) -> Table {
        let cols = headers.len().max(1);
        Table { data: String::new(), ends: Vec::new(), cols, rows: 0, headers }
    }

    /// Acrescenta uma linha; campos faltando viram vazios, sobrando são ignorados.
    fn push_row<'a>(&mut self, fields: impl Iterator<Item = &'a str>) {
        let mut it = fields;
        for _ in 0..self.cols {
            if let Some(f) = it.next() {
                self.data.push_str(f);
            }
            self.ends.push(self.data.len() as u32);
        }
        self.rows += 1;
    }

    fn finish(mut self) -> Table {
        self.data.shrink_to_fit();
        self.ends.shrink_to_fit();
        self
    }

    /// Abre `.csv` ou `.xlsx`/`.xlsm`/`.xls`/`.ods` conforme a extensão.
    pub fn load(path: &Path) -> Res<Table> {
        match ext(path).as_str() {
            "xlsx" | "xlsm" | "xls" | "ods" => Self::load_xlsx(path),
            _ => Self::load_csv(path),
        }
    }

    fn load_csv(path: &Path) -> Res<Table> {
        let mut rdr = csv::ReaderBuilder::new().has_headers(true).flexible(true).from_path(path)?;
        let headers: Vec<String> = rdr.headers()?.iter().map(|s| s.to_string()).collect();
        let mut t = Table::new(headers);
        let mut rec = csv::ByteRecord::new();
        while rdr.read_byte_record(&mut rec)? {
            let owned: Vec<std::borrow::Cow<str>> = rec.iter().map(String::from_utf8_lossy).collect();
            t.push_row(owned.iter().map(|c| c.as_ref()));
        }
        Ok(t.finish())
    }

    /// Lê a primeira planilha; a primeira linha vira cabeçalho.
    fn load_xlsx(path: &Path) -> Res<Table> {
        let mut wb = open_workbook_auto(path)?;
        let range = wb.worksheet_range_at(0).ok_or("arquivo sem planilhas")??;
        let mut rows = range.rows();
        let headers: Vec<String> = match rows.next() {
            Some(h) => h.iter().map(|c| c.to_string()).collect(),
            None => vec![String::new()],
        };
        let mut t = Table::new(headers);
        let mut buf: Vec<String> = Vec::new();
        for row in rows {
            buf.clear();
            buf.extend(row.iter().map(|c| c.to_string()));
            t.push_row(buf.iter().map(|s| s.as_str()));
        }
        Ok(t.finish())
    }

    /// Salva como `.xlsx` (primeira planilha). Textos numéricos viram números.
    /// Usa o modo de memória constante, então funciona com ~1 milhão de linhas.
    pub fn save_xlsx(&self, path: &Path) -> Res<()> {
        if self.rows + 1 > 1_048_576 {
            return Err("o formato xlsx aceita no máximo 1.048.575 linhas de dados".into());
        }
        if self.cols > 16_384 {
            return Err("o formato xlsx aceita no máximo 16.384 colunas".into());
        }
        let mut wb = Workbook::new();
        let ws = wb.add_worksheet_with_constant_memory()?;
        for (c, h) in self.headers.iter().enumerate() {
            ws.write_string(0, c as u16, h)?;
        }
        for r in 0..self.rows {
            for c in 0..self.cols {
                let s = self.cell(r, c);
                if s.is_empty() {
                    continue;
                }
                match as_number(s) {
                    Some(n) => ws.write_number(r as u32 + 1, c as u16, n)?,
                    None => ws.write_string(r as u32 + 1, c as u16, s)?,
                };
            }
        }
        wb.save(path)?;
        Ok(())
    }

    pub fn cell(&self, r: usize, c: usize) -> &str {
        let i = r * self.cols + c;
        let start = if i == 0 { 0 } else { self.ends[i - 1] as usize };
        &self.data[start..self.ends[i] as usize]
    }

    pub fn heap_bytes(&self) -> usize {
        self.data.len() + self.ends.len() * 4
    }
}

pub fn ext(p: &Path) -> String {
    p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default()
}

/// Só vira número se o texto for decimal "limpo": sem zeros à esquerda ("007"),
/// sem "+", sem espaços, finito. Assim códigos e IDs com zeros não são alterados.
fn as_number(s: &str) -> Option<f64> {
    let t = s.strip_prefix('-').unwrap_or(s);
    let b = t.as_bytes();
    if b.is_empty() || !b[0].is_ascii_digit() || t.len() > 15 {
        return None;
    }
    if b[0] == b'0' && b.len() > 1 && b[1] != b'.' {
        return None;
    }
    if !t.bytes().all(|c| c.is_ascii_digit() || c == b'.') || t.matches('.').count() > 1 || t.ends_with('.') {
        return None;
    }
    // Só vira número se o valor reescrito for idêntico ao texto (preserva "12.50").
    s.parse::<f64>().ok().filter(|n| n.is_finite() && n.to_string() == s && !(*n == 0.0 && s.starts_with('-')))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numeros_limpos_viram_numero() {
        assert_eq!(as_number("42"), Some(42.0));
        assert_eq!(as_number("-3.5"), Some(-3.5));
        assert_eq!(as_number("0.25"), Some(0.25));
        assert_eq!(as_number("0"), Some(0.0));
    }

    #[test]
    fn textos_ambiguos_continuam_texto() {
        for s in ["007", "+5", "1e5", " 4", "4.", "1.2.3", "2026-01-05", "abc", "", "12345678901234567890", "12.50", "-0"] {
            assert_eq!(as_number(s), None, "{s}");
        }
    }

    #[test]
    fn ida_e_volta_xlsx() {
        let dir = std::env::temp_dir().join("grade_teste_xlsx");
        std::fs::create_dir_all(&dir).unwrap();
        let csv = dir.join("a.csv");
        std::fs::write(&csv, "id,nome,codigo,valor\n1,Ana,007,10.5\n2,\"Zé, o grande\",,3\n").unwrap();
        let t = Table::load(&csv).unwrap();
        let x = dir.join("a.xlsx");
        t.save_xlsx(&x).unwrap();
        let u = Table::load(&x).unwrap();
        assert_eq!((u.rows, u.cols), (2, 4));
        assert_eq!(u.headers, t.headers);
        for r in 0..2 {
            for c in 0..4 {
                assert_eq!(u.cell(r, c), t.cell(r, c), "célula {r},{c}");
            }
        }
        assert_eq!(u.cell(0, 2), "007");
        assert_eq!(u.cell(1, 1), "Zé, o grande");
    }
}
