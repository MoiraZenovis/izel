use crate::pass::Pass;
use izel_mir::optim::Tco;
use izel_mir::MirBody;

pub struct TcoPass;

impl Pass<MirBody> for TcoPass {
    fn name(&self) -> &str {
        "tco"
    }

    fn run(&self, ir: &mut MirBody) -> bool {
        Tco::run_changed(ir)
    }
}
