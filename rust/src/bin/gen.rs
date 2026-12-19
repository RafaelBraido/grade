use std::io::{BufWriter, Write};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.len() < 3 {
        eprintln!("uso: gen <linhas> <saida.csv>");
        return;
    }
    let n: u64 = a[1].parse().expect("linhas");
    let mut w = BufWriter::new(std::fs::File::create(&a[2]).expect("criar arquivo"));
    writeln!(w, "id,nome,cidade,valor,data,ativo,nota,pontos").unwrap();
    let nomes = ["Ana", "Bruno", "Carla", "Diego", "Elisa", "Fábio", "Gabi", "Hugo"];
    let cidades = ["São Paulo", "Recife", "Curitiba", "Manaus", "Porto Alegre", "Belém"];
    let mut s: u64 = 88172645463325252;
    for i in 0..n {
        s ^= s << 13; s ^= s >> 7; s ^= s << 17;
        writeln!(
            w, "{},{},{},{}.{:02},2026-{:02}-{:02},{},\"nota {} de teste\",{}",
            i + 1, nomes[(s % 8) as usize], cidades[((s >> 8) % 6) as usize],
            (s >> 16) % 100000, (s >> 40) % 100, 1 + (s >> 20) % 12, 1 + (s >> 25) % 28,
            if s & 1 == 0 { "sim" } else { "não" }, i, (s >> 30) % 1000
        ).unwrap();
    }
}
