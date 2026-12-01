use super::*;

impl DexProgram {
    pub(crate) fn jni_array_get(&self, array: &DexValue, index: i32) -> Option<DexValue> {
        let vm: &dyn crate::framework::vm::FrameworkVm = self;
        vm.read_array_value(array, index)
    }

    pub(crate) fn jni_array_set(
        &self,
        array: &DexValue,
        index: i32,
        value: &DexValue,
    ) -> Option<()> {
        let vm: &dyn crate::framework::vm::FrameworkVm = self;
        vm.write_array_value(array, index, value.clone());
        Some(())
    }
}
