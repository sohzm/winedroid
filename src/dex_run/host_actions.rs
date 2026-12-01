use super::*;

impl DexProgram {
    pub(super) fn take_host_actions(&self) -> Vec<DexHostAction> {
        std::mem::take(&mut self.runtime.framework.app.borrow_mut().host_actions)
    }
}
