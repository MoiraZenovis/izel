use crate::pass::Pass;
use izel_mir::optim::Inline;
use izel_mir::MirBody;

pub struct InlinePass;

impl Pass<MirBody> for InlinePass {
    fn name(&self) -> &str {
        "inline"
    }

    fn run(&self, ir: &mut MirBody) -> bool {
        Inline::run_changed(ir)
    }
}
