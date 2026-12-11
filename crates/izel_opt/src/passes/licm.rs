use crate::pass::Pass;
use izel_mir::optim::Licm;
use izel_mir::MirBody;

pub struct LicmPass;

impl Pass<MirBody> for LicmPass {
    fn name(&self) -> &str {
        "licm"
    }

    fn run(&self, ir: &mut MirBody) -> bool {
        Licm::run_changed(ir)
    }
}
