use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_PUBLIC};

// cite: frameworks-base StatFs.java#StatFs
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[FrameworkClassSpec {
    descriptor: "Landroid/os/StatFs;",
    superclass: Some("Ljava/lang/Object;"),
    interfaces: &[],
    modifiers: ACC_PUBLIC,
    new_instance: None,
    enum_constants: &[],
    static_fields: &[],
    instance_fields: &[],
    methods: &[
        // cite: frameworks-base StatFs.java#StatFs
        MethodSpec {
            name: "<init>",
            proto: "(Ljava/lang/String;)V",
            handler: init,
        },
        // cite: frameworks-base StatFs.java#getBlockSizeLong
        MethodSpec {
            name: "getBlockSizeLong",
            proto: "()J",
            handler: get_block_size_long,
        },
        // cite: frameworks-base StatFs.java#getBlockCountLong
        MethodSpec {
            name: "getBlockCountLong",
            proto: "()J",
            handler: get_block_count_long,
        },
        // cite: frameworks-base StatFs.java#getFreeBlocksLong
        MethodSpec {
            name: "getFreeBlocksLong",
            proto: "()J",
            handler: get_free_blocks_long,
        },
        // cite: frameworks-base StatFs.java#getFreeBytes
        MethodSpec {
            name: "getFreeBytes",
            proto: "()J",
            handler: get_free_bytes,
        },
        // cite: frameworks-base StatFs.java#getAvailableBlocksLong
        MethodSpec {
            name: "getAvailableBlocksLong",
            proto: "()J",
            handler: get_available_blocks_long,
        },
        // cite: frameworks-base StatFs.java#getAvailableBytes
        MethodSpec {
            name: "getAvailableBytes",
            proto: "()J",
            handler: get_available_bytes,
        },
        // cite: frameworks-base StatFs.java#getTotalBytes
        MethodSpec {
            name: "getTotalBytes",
            proto: "()J",
            handler: get_total_bytes,
        },
    ],
}];

fn init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call.vm().initialize_stat_fs(invocation))
}

fn get_block_size_long(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .stat_fs_block_size(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::Long(value))))
}

fn get_block_count_long(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .stat_fs_block_count(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::Long(value))))
}

fn get_free_blocks_long(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .stat_fs_free_blocks(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::Long(value))))
}

fn get_free_bytes(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .stat_fs_free_bytes(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::Long(value))))
}

fn get_available_blocks_long(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .stat_fs_available_blocks(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::Long(value))))
}

fn get_available_bytes(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .stat_fs_available_bytes(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::Long(value))))
}

fn get_total_bytes(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .stat_fs_total_bytes(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::Long(value))))
}
