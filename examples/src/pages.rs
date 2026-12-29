use praxis_examples::deduction::{SHEET, applies, draw};
use praxis_scene::Surface;

fn main() {
    praxis_islands::run(Vec::leak(vec![Surface {
        name: "deduction",
        sheet: SHEET,
        applies,
        draw: |context| Ok(draw(context)),
    }]));
}
