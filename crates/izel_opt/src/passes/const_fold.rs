use crate::pass::Pass;
use izel_mir::optim::ConstFold;
use izel_mir::MirBody;

pub struct ConstFoldPass;

impl Pass<MirBody> for ConstFoldPass {
    fn name(&self) -> &str {
        "const_fold"
    }

    fn run(&self, ir: &mut MirBody) -> bool {
        ConstFold::run_changed(ir)
    }
}
