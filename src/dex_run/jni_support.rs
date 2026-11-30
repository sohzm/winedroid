use super::*;

impl DexProgram {
    pub(crate) fn jni_array_get(&self, array: &DexValue, index: i32) -> Option<DexValue> {
        self.read_array_value(array, index)
    }

    pub(crate) fn jni_array_set(
        &self,
        array: &DexValue,
        index: i32,
        value: &DexValue,
    ) -> Option<()> {
        self.write_array_value(array, index, value.clone());
        Some(())
    }
}
