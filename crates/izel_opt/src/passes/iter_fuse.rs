use crate::pass::Pass;
use izel_mir::optim::PipelineFusion;
use izel_mir::MirBody;

pub struct IterFusePass;

impl Pass<MirBody> for IterFusePass {
    fn name(&self) -> &str {
        "iter_fuse"
    }

    fn run(&self, ir: &mut MirBody) -> bool {
        PipelineFusion::run_changed(ir)
    }
}
