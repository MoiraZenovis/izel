use crate::pass::Pass;
use izel_mir::optim::Escape;
use izel_mir::MirBody;

pub struct EscapePass;

impl Pass<MirBody> for EscapePass {
    fn name(&self) -> &str {
        "escape"
    }

    fn run(&self, ir: &mut MirBody) -> bool {
        Escape::run_changed(ir)
    }
}
