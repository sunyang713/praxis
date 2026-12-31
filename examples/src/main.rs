
fn main() -> std::process::ExitCode {
    praxis::wui::main(
        &std::env::args().skip(1).collect::<Vec<String>>(),
        |folder| {
            if folder.join("render").is_file() {
                std::io::BufRead::lines(std::io::BufReader::new(
                    std::fs::File::open(folder.join("render")).unwrap(),
                ))
                .map(|line| line.unwrap())
                .collect()
            } else {
                Vec::new()
            }
        },
        |path, text| std::fs::write(path, text).unwrap(),
        &[
            praxis_examples::deduction::VIEW,
            praxis_examples::score::VIEW,
            praxis_examples::terrain::VIEW,
            praxis_examples::elimination::VIEW,
            praxis_examples::airframe::VIEW,
            praxis_examples::dispatch::VIEW,
            praxis_examples::approach::VIEW,
            praxis_examples::seating::VIEW,
        ],
        &[],
    )
}
