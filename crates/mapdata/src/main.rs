//! `oxilog-mapdata <wejście.geojson> <wyjście.bin>`: zob. README.md.

use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let [_, input, output] = args.as_slice() else {
        eprintln!("użycie: oxilog-mapdata <ne_110m_admin_0_countries.geojson> <world-110m.bin>");
        return ExitCode::FAILURE;
    };
    let result = std::fs::read_to_string(input)
        .map_err(|e| format!("{input}: {e}"))
        .and_then(|json| oxilog_mapdata::from_geojson(&json))
        .and_then(|m| {
            let bytes = m.encode();
            std::fs::write(output, &bytes).map_err(|e| format!("{output}: {e}"))?;
            Ok((m, bytes.len()))
        });
    match result {
        Ok((m, size)) => {
            println!(
                "{output}: {} pierścieni, {} punktów, {} trójkątów, {size} B",
                m.rings.len(),
                m.points.len(),
                m.indices.len() / 3
            );
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("błąd: {e}");
            ExitCode::FAILURE
        }
    }
}
