use std::path::Path;

/// Tabela compacta: todo o texto num único buffer, um offset final (u32) por célula.
pub struct Table {
    data: String,
    ends: Vec<u32>,
    pub cols: usize,
    pub rows: usize, // linhas de dados (sem cabeçalho)
    pub headers: Vec<String>,
}

impl Table {
    pub fn load(path: &Path) -> Result<Table, Box<dyn std::error::Error>> {
        let mut rdr = csv::ReaderBuilder::new().has_headers(true).flexible(true).from_path(path)?;
        let headers: Vec<String> = rdr.headers()?.iter().map(|s| s.to_string()).collect();
        let cols = headers.len().max(1);
        let mut data = String::new();
        let mut ends: Vec<u32> = Vec::new();
        let mut rec = csv::ByteRecord::new();
        let mut rows = 0usize;
        while rdr.read_byte_record(&mut rec)? {
            for c in 0..cols {
                if let Some(f) = rec.get(c) {
                    data.push_str(&String::from_utf8_lossy(f));
                }
                ends.push(data.len() as u32);
            }
            rows += 1;
        }
        data.shrink_to_fit();
        ends.shrink_to_fit();
        Ok(Table { data, ends, cols, rows, headers })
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
