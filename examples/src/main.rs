use praxis_examples::deduction::{SHEET, applies, draw};
use praxis_scene::Surface;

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
        Vec::leak(vec![Surface {
            name: "deduction",
            sheet: SHEET,
            applies,
            draw: |context| Ok(draw(context)),
        }]),
        &[],
    )
}
