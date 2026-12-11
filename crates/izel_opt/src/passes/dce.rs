use crate::pass::Pass;
use izel_mir::optim::Dce;
use izel_mir::MirBody;

pub struct DcePass;

impl Pass<MirBody> for DcePass {
    fn name(&self) -> &str {
        "dce"
    }

    fn run(&self, ir: &mut MirBody) -> bool {
        Dce::run_changed(ir)
    }
}
