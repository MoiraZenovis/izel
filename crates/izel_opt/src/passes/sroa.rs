use crate::pass::Pass;
use izel_mir::optim::Sroa;
use izel_mir::MirBody;

pub struct SroaPass;

impl Pass<MirBody> for SroaPass {
    fn name(&self) -> &str {
        "sroa"
    }

    fn run(&self, ir: &mut MirBody) -> bool {
        Sroa::run_changed(ir)
    }
}
