use std::rc::Rc;

use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_PUBLIC};

// cite: libcore File.java#File
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[FrameworkClassSpec {
    descriptor: "Ljava/io/File;",
    superclass: Some("Ljava/lang/Object;"),
    interfaces: &["Ljava/io/Serializable;", "Ljava/lang/Comparable;"],
    modifiers: ACC_PUBLIC,
    new_instance: None,
    enum_constants: &[],
    static_fields: &[
        // cite: libcore File.java#separator, pathSeparator
        crate::framework::StaticFieldSpec {
            name: "separator",
            type_descriptor: "Ljava/lang/String;",
            value: crate::framework::StaticFieldValue::Str("/"),
        },
        crate::framework::StaticFieldSpec {
            name: "pathSeparator",
            type_descriptor: "Ljava/lang/String;",
            value: crate::framework::StaticFieldValue::Str(":"),
        },
    ],
    instance_fields: &[],
    methods: &[
        // cite: libcore File.java#File
        MethodSpec {
            name: "<init>",
            proto: "(Ljava/io/File;Ljava/lang/String;)V",
            handler: init_parent_child,
        },
        MethodSpec {
            name: "<init>",
            proto: "(Ljava/lang/String;Ljava/lang/String;)V",
            handler: init_two_paths,
        },
        MethodSpec {
            name: "<init>",
            proto: "(Ljava/lang/String;)V",
            handler: init_path,
        },
        // cite: libcore File.java#getParentFile, getName, getAbsoluteFile, getAbsolutePath, getCanonicalFile, getPath
        MethodSpec {
            name: "getParentFile",
            proto: "()Ljava/io/File;",
            handler: get_parent_file,
        },
        MethodSpec {
            name: "getName",
            proto: "()Ljava/lang/String;",
            handler: get_name,
        },
        MethodSpec {
            name: "getAbsoluteFile",
            proto: "()Ljava/io/File;",
            handler: get_absolute_file,
        },
        MethodSpec {
            name: "getAbsolutePath",
            proto: "()Ljava/lang/String;",
            handler: get_absolute_path,
        },
        MethodSpec {
            name: "getCanonicalFile",
            proto: "()Ljava/io/File;",
            handler: get_canonical_file,
        },
        MethodSpec {
            name: "getPath",
            proto: "()Ljava/lang/String;",
            handler: get_path,
        },
        // cite: libcore File.java#mkdir, mkdirs, isDirectory, isFile, isHidden, exists
        MethodSpec {
            name: "mkdir",
            proto: "()Z",
            handler: mkdir,
        },
        MethodSpec {
            name: "mkdirs",
            proto: "()Z",
            handler: mkdirs,
        },
        MethodSpec {
            name: "isDirectory",
            proto: "()Z",
            handler: is_directory,
        },
        MethodSpec {
            name: "isFile",
            proto: "()Z",
            handler: is_file,
        },
        MethodSpec {
            name: "isHidden",
            proto: "()Z",
            handler: is_hidden,
        },
        MethodSpec {
            name: "exists",
            proto: "()Z",
            handler: exists,
        },
        // cite: libcore File.java#listFiles, lastModified, length, delete, createNewFile, renameTo, canRead, canWrite
        MethodSpec {
            name: "listFiles",
            proto: "()[Ljava/io/File;",
            handler: list_files,
        },
        MethodSpec {
            name: "listFiles",
            proto: "(Ljava/io/FileFilter;)[Ljava/io/File;",
            handler: list_files_with_filter,
        },
        MethodSpec {
            name: "lastModified",
            proto: "()J",
            handler: last_modified,
        },
        MethodSpec {
            name: "length",
            proto: "()J",
            handler: length,
        },
        MethodSpec {
            name: "delete",
            proto: "()Z",
            handler: delete,
        },
        MethodSpec {
            name: "createNewFile",
            proto: "()Z",
            handler: create_new_file,
        },
        MethodSpec {
            name: "renameTo",
            proto: "(Ljava/io/File;)Z",
            handler: rename_to,
        },
        MethodSpec {
            name: "canRead",
            proto: "()Z",
            handler: can_read,
        },
        MethodSpec {
            name: "canWrite",
            proto: "()Z",
            handler: can_write,
        },
    ],
}];

fn init_parent_child(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .initialize_file_from_parent_and_child(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn init_two_paths(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .initialize_file_from_two_paths(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn init_path(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .initialize_file_from_path(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn get_parent_file(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .file_get_parent_file(invocation)
        .map(DexExecutionResult::Value))
}

fn get_name(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .file_get_name(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::String(Rc::from(value)))))
}

fn get_absolute_file(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .file_get_absolute_file(invocation)
        .map(DexExecutionResult::Value))
}

fn get_absolute_path(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .file_get_absolute_path(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::String(Rc::from(value)))))
}

fn get_canonical_file(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call.program().file_get_canonical_file(invocation))
}

fn get_path(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .file_get_path(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::String(Rc::from(value)))))
}

fn mkdir(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .file_mkdir(invocation)
        .map(DexExecutionResult::Int))
}

fn mkdirs(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .file_mkdirs(invocation)
        .map(DexExecutionResult::Int))
}

fn is_directory(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .file_is_directory(invocation)
        .map(DexExecutionResult::Int))
}

fn is_file(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .file_is_file(invocation)
        .map(DexExecutionResult::Int))
}

fn is_hidden(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .file_is_hidden(invocation)
        .map(DexExecutionResult::Int))
}

fn exists(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .file_exists(invocation)
        .map(DexExecutionResult::Int))
}

fn list_files(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .file_list_files(invocation)
        .map(DexExecutionResult::Value))
}

fn list_files_with_filter(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let value = call
        .program()
        .file_list_files_with_filter(invocation, call.depth())?;
    Ok(Some(DexExecutionResult::Value(value)))
}

fn last_modified(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .file_last_modified(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::Long(value))))
}

fn length(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .file_length(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::Long(value))))
}

fn delete(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .file_delete(invocation)
        .map(DexExecutionResult::Int))
}

fn create_new_file(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .file_create_new_file(invocation)
        .map(DexExecutionResult::Int))
}

fn rename_to(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .file_rename_to(invocation)
        .map(DexExecutionResult::Int))
}

fn can_read(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .file_can_access(invocation, false)
        .map(DexExecutionResult::Int))
}

fn can_write(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .file_can_access(invocation, true)
        .map(DexExecutionResult::Int))
}
