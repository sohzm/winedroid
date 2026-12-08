pub(crate) mod bridge_impl;
pub(crate) mod impls;

use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, MethodSpec, ACC_ABSTRACT, ACC_FINAL, ACC_INTERFACE,
    ACC_PUBLIC,
};

const PROGRAM_BIND_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "bindString",
        proto: "(ILjava/lang/String;)V",
        handler: program_bind_string,
    },
    MethodSpec {
        name: "bindLong",
        proto: "(IJ)V",
        handler: program_bind_long,
    },
    MethodSpec {
        name: "bindNull",
        proto: "(I)V",
        handler: program_bind_null,
    },
    MethodSpec {
        name: "clearBindings",
        proto: "()V",
        handler: program_clear_bindings,
    },
];

// cite: frameworks-base SQLiteClosable.java#SQLiteClosable, close
// cite: frameworks-base SQLiteCursor.java#SQLiteCursor
// cite: frameworks-base SQLiteCursorDriver.java#SQLiteCursorDriver
// cite: frameworks-base SQLiteDatabase.java#SQLiteDatabase, CursorFactory, execSQL, beginTransaction, beginTransactionNonExclusive, setTransactionSuccessful, endTransaction, inTransaction, insert, delete, isOpen, getVersion, setVersion, setMaxSqlCacheSize, compileStatement, rawQuery, rawQueryWithFactory
// cite: frameworks-base SQLiteOpenHelper.java#SQLiteOpenHelper, getWritableDatabase, getReadableDatabase, setWriteAheadLoggingEnabled, getDatabaseName, close
// cite: frameworks-base SQLiteProgram.java#SQLiteProgram, bindString, bindLong, bindNull, clearBindings
// cite: frameworks-base SQLiteQuery.java#SQLiteQuery
// cite: frameworks-base SQLiteStatement.java#SQLiteStatement, execute, executeInsert
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Landroid/database/sqlite/SQLiteClosable;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/io/Closeable;"],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[MethodSpec {
            name: "close",
            proto: "()V",
            handler: closable_close,
        }],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/database/sqlite/SQLiteCursorDriver;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/database/sqlite/SQLiteCursor;",
        superclass: Some("Landroid/database/AbstractWindowedCursor;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[MethodSpec {
            name: "<init>",
            proto: "(Landroid/database/sqlite/SQLiteCursorDriver;Ljava/lang/String;Landroid/database/sqlite/SQLiteQuery;)V",
            handler: cursor_init,
        }],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/database/sqlite/SQLiteDatabase$CursorFactory;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/database/sqlite/SQLiteDatabase;",
        superclass: Some("Landroid/database/sqlite/SQLiteClosable;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "execSQL",
                proto: "(Ljava/lang/String;)V",
                handler: db_exec_sql,
            },
            MethodSpec {
                name: "execSQL",
                proto: "(Ljava/lang/String;[Ljava/lang/Object;)V",
                handler: db_exec_sql,
            },
            MethodSpec {
                name: "beginTransaction",
                proto: "()V",
                handler: db_begin_transaction,
            },
            MethodSpec {
                name: "beginTransactionNonExclusive",
                proto: "()V",
                handler: db_begin_transaction_non_exclusive,
            },
            MethodSpec {
                name: "setTransactionSuccessful",
                proto: "()V",
                handler: db_set_transaction_successful,
            },
            MethodSpec {
                name: "endTransaction",
                proto: "()V",
                handler: db_end_transaction,
            },
            MethodSpec {
                name: "inTransaction",
                proto: "()Z",
                handler: db_in_transaction,
            },
            MethodSpec {
                name: "insert",
                proto: "(Ljava/lang/String;Ljava/lang/String;Landroid/content/ContentValues;)J",
                handler: db_insert,
            },
            // cite: frameworks-base SQLiteDatabase.java#insertWithOnConflict
            MethodSpec {
                name: "insertWithOnConflict",
                proto: "(Ljava/lang/String;Ljava/lang/String;Landroid/content/ContentValues;I)J",
                handler: db_insert_with_on_conflict,
            },
            MethodSpec {
                name: "delete",
                proto: "(Ljava/lang/String;Ljava/lang/String;[Ljava/lang/String;)I",
                handler: db_delete,
            },
            MethodSpec {
                name: "isOpen",
                proto: "()Z",
                handler: db_is_open,
            },
            MethodSpec {
                name: "getVersion",
                proto: "()I",
                handler: db_get_version,
            },
            MethodSpec {
                name: "setVersion",
                proto: "(I)V",
                handler: db_set_version,
            },
            MethodSpec {
                name: "setMaxSqlCacheSize",
                proto: "(I)V",
                handler: db_set_max_sql_cache_size,
            },
            MethodSpec {
                name: "compileStatement",
                proto: "(Ljava/lang/String;)Landroid/database/sqlite/SQLiteStatement;",
                handler: db_compile_statement,
            },
            MethodSpec {
                name: "rawQuery",
                proto: "(Ljava/lang/String;[Ljava/lang/String;)Landroid/database/Cursor;",
                handler: db_raw_query,
            },
            MethodSpec {
                name: "rawQueryWithFactory",
                proto: "(Landroid/database/sqlite/SQLiteDatabase$CursorFactory;Ljava/lang/String;[Ljava/lang/String;Ljava/lang/String;)Landroid/database/Cursor;",
                handler: db_raw_query_with_factory,
            },
            // cite: frameworks-base SQLiteDatabase.java#query
            MethodSpec {
                name: "query",
                proto: "(Ljava/lang/String;[Ljava/lang/String;Ljava/lang/String;[Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)Landroid/database/Cursor;",
                handler: db_query,
            },
            MethodSpec {
                name: "query",
                proto: "(ZLjava/lang/String;[Ljava/lang/String;Ljava/lang/String;[Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Landroid/os/CancellationSignal;)Landroid/database/Cursor;",
                handler: db_query_distinct,
            },
        ],
    },
    // cite: frameworks-base SQLiteQueryBuilder.java#SQLiteQueryBuilder, setTables, query
    FrameworkClassSpec {
        descriptor: "Landroid/database/sqlite/SQLiteQueryBuilder;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "<init>",
                proto: "()V",
                handler: qb_noop_void,
            },
            MethodSpec {
                name: "setTables",
                proto: "(Ljava/lang/String;)V",
                handler: qb_set_tables,
            },
            MethodSpec {
                name: "query",
                proto: "(Landroid/database/sqlite/SQLiteDatabase;[Ljava/lang/String;Ljava/lang/String;[Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)Landroid/database/Cursor;",
                handler: qb_query,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/database/sqlite/SQLiteOpenHelper;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/lang/AutoCloseable;"],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Ljava/lang/String;Landroid/database/sqlite/SQLiteDatabase$CursorFactory;I)V",
                handler: helper_init_4,
            },
            MethodSpec {
                name: "<init>",
                proto: "(Landroid/content/Context;Ljava/lang/String;Landroid/database/sqlite/SQLiteDatabase$CursorFactory;ILandroid/database/DatabaseErrorHandler;)V",
                handler: helper_init_5,
            },
            MethodSpec {
                name: "getWritableDatabase",
                proto: "()Landroid/database/sqlite/SQLiteDatabase;",
                handler: helper_get_writable_database,
            },
            MethodSpec {
                name: "getReadableDatabase",
                proto: "()Landroid/database/sqlite/SQLiteDatabase;",
                handler: helper_get_writable_database,
            },
            MethodSpec {
                name: "setWriteAheadLoggingEnabled",
                proto: "(Z)V",
                handler: helper_set_wal,
            },
            MethodSpec {
                name: "getDatabaseName",
                proto: "()Ljava/lang/String;",
                handler: helper_get_database_name,
            },
            MethodSpec {
                name: "close",
                proto: "()V",
                handler: helper_close,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Landroid/database/sqlite/SQLiteProgram;",
        superclass: Some("Landroid/database/sqlite/SQLiteClosable;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: PROGRAM_BIND_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Landroid/database/sqlite/SQLiteQuery;",
        superclass: Some("Landroid/database/sqlite/SQLiteProgram;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: PROGRAM_BIND_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Landroid/database/sqlite/SQLiteStatement;",
        superclass: Some("Landroid/database/sqlite/SQLiteProgram;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "bindString",
                proto: "(ILjava/lang/String;)V",
                handler: program_bind_string,
            },
            MethodSpec {
                name: "bindLong",
                proto: "(IJ)V",
                handler: program_bind_long,
            },
            MethodSpec {
                name: "bindNull",
                proto: "(I)V",
                handler: program_bind_null,
            },
            MethodSpec {
                name: "clearBindings",
                proto: "()V",
                handler: program_clear_bindings,
            },
            MethodSpec {
                name: "execute",
                proto: "()V",
                handler: statement_execute,
            },
            MethodSpec {
                name: "executeInsert",
                proto: "()J",
                handler: statement_execute_insert,
            },
            MethodSpec {
                name: "executeUpdateDelete",
                proto: "()I",
                handler: statement_execute_update_delete,
            },
        ],
    },
];

fn helper_init_4(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .fw_initialize_sqlite_open_helper(invocation, false)
        .map(|()| DexExecutionResult::Void))
}

fn helper_init_5(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .fw_initialize_sqlite_open_helper(invocation, true)
        .map(|()| DexExecutionResult::Void))
}

fn helper_get_writable_database(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .fw_sqlite_writable_database(invocation)
        .map(DexExecutionResult::Value))
}

fn helper_set_wal(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .fw_sqlite_open_helper_set_wal(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn helper_get_database_name(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .fw_sqlite_open_helper_database_name(invocation)
        .map(DexExecutionResult::Value))
}

fn helper_close(_: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn db_exec_sql(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call.vm().fw_sqlite_database_exec_sql(invocation))
}

fn db_begin_transaction(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call.vm().fw_sqlite_begin_transaction(invocation, true))
}

fn db_begin_transaction_non_exclusive(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call.vm().fw_sqlite_begin_transaction(invocation, false))
}

fn db_set_transaction_successful(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call.vm().fw_sqlite_set_transaction_successful(invocation))
}

fn db_end_transaction(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call.vm().fw_sqlite_end_transaction(invocation))
}

fn db_in_transaction(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .fw_sqlite_in_transaction(invocation)
        .map(DexExecutionResult::Int))
}

fn db_insert(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .fw_sqlite_insert_content_values(invocation)
        .map(|row_id| DexExecutionResult::Value(DexValue::Long(row_id))))
}

fn db_delete(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .fw_sqlite_database_delete(invocation)
        .map(DexExecutionResult::Int))
}

fn db_is_open(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .fw_sqlite_database_is_open(invocation)
        .map(|()| DexExecutionResult::Int(1)))
}

fn db_get_version(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .fw_sqlite_database_version(invocation)
        .map(DexExecutionResult::Int))
}

fn db_set_version(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .fw_sqlite_database_set_version(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn db_set_max_sql_cache_size(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .fw_sqlite_database_int_configuration(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn db_compile_statement(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .fw_sqlite_database_compile_statement(invocation)
        .map(DexExecutionResult::Value))
}

fn db_raw_query(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call.vm().fw_sqlite_database_raw_query(invocation))
}

fn db_raw_query_with_factory(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .fw_sqlite_database_raw_query_with_factory(invocation))
}

fn program_bind_string(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .fw_sqlite_program_bind_string(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn program_bind_long(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .fw_sqlite_program_bind_long(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn program_bind_null(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .fw_sqlite_program_bind_null(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn program_clear_bindings(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .fw_sqlite_statement_clear_bindings(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn statement_execute(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call.vm().fw_sqlite_statement_execute(invocation))
}

fn statement_execute_insert(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call.vm().fw_sqlite_statement_execute_insert(invocation))
}

fn statement_execute_update_delete(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    match call.vm().fw_sqlite_statement_execute(invocation) {
        Some(DexExecutionResult::Void) => Ok(Some(DexExecutionResult::Int(1))),
        other => Ok(other),
    }
}

fn cursor_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .fw_sqlite_cursor_constructor(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn closable_close(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .fw_sqlite_closable_close(invocation)
        .map(|()| DexExecutionResult::Void))
}

// cite: frameworks-base SQLiteDatabase.java#query
fn db_query(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 8 || !call.value_is_object_like(&args[0]) {
        return Ok(None);
    }
    let Some(table) = call.vm().string_text(&args[1]) else {
        return Ok(None);
    };
    let columns = match &args[2] {
        DexValue::Null | DexValue::Int(0) => "*".to_owned(),
        arr => {
            if let Some(elems) = call.vm().array_to_vec(arr) {
                let cols: Vec<String> = elems
                    .iter()
                    .filter_map(|v| call.vm().string_text(v))
                    .collect();
                if cols.is_empty() {
                    "*".to_owned()
                } else {
                    cols.join(", ")
                }
            } else {
                "*".to_owned()
            }
        }
    };
    let mut sql = format!("SELECT {columns} FROM {table}");
    if let Some(selection) = call.vm().string_text(&args[3]) {
        if !selection.trim().is_empty() {
            sql.push_str(" WHERE ");
            sql.push_str(&selection);
        }
    }
    if let Some(group_by) = call.vm().string_text(&args[5]) {
        if !group_by.trim().is_empty() {
            sql.push_str(" GROUP BY ");
            sql.push_str(&group_by);
        }
    }
    if let Some(having) = call.vm().string_text(&args[6]) {
        if !having.trim().is_empty() {
            sql.push_str(" HAVING ");
            sql.push_str(&having);
        }
    }
    if let Some(order_by) = call.vm().string_text(&args[7]) {
        if !order_by.trim().is_empty() {
            sql.push_str(" ORDER BY ");
            sql.push_str(&order_by);
        }
    }
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let bridged = crate::dex_interpreter::DexInvocation {
        kind: invocation.kind,
        range: invocation.range,
        method_index: invocation.method_index,
        argument_registers: Default::default(),
        arguments: smallvec::smallvec![
            args[0].clone(),
            DexValue::String(std::rc::Rc::from(sql)),
            args[4].clone(),
        ],
    };
    Ok(call.vm().fw_sqlite_database_raw_query(&bridged))
}

fn qb_noop_void(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn qb_tables_field() -> crate::dex::DexFieldId {
    crate::dex::DexFieldId {
        class_descriptor: "Landroid/database/sqlite/SQLiteQueryBuilder;".to_owned(),
        name: "mTables".to_owned(),
        type_descriptor: "Ljava/lang/String;".to_owned(),
    }
}

// cite: frameworks-base SQLiteQueryBuilder.java#setTables
fn qb_set_tables(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some([receiver, tables]) = call.args() else {
        return Ok(None);
    };
    let (receiver, tables) = (receiver.clone(), tables.clone());
    call.write_field(&receiver, &qb_tables_field(), tables);
    Ok(Some(DexExecutionResult::Void))
}

fn build_select_sql(
    call: &FrameworkCall<'_>,
    distinct: bool,
    table: &str,
    columns_val: &DexValue,
    selection_val: &DexValue,
    group_by_val: &DexValue,
    having_val: &DexValue,
    order_by_val: &DexValue,
    limit_val: Option<&DexValue>,
) -> String {
    let columns = match columns_val {
        DexValue::Null | DexValue::Int(0) => "*".to_owned(),
        arr => {
            if let Some(elems) = call.vm().array_to_vec(arr) {
                let cols: Vec<String> = elems
                    .iter()
                    .filter_map(|v| call.vm().string_text(v))
                    .collect();
                if cols.is_empty() {
                    "*".to_owned()
                } else {
                    cols.join(", ")
                }
            } else {
                "*".to_owned()
            }
        }
    };
    let prefix = if distinct {
        "SELECT DISTINCT "
    } else {
        "SELECT "
    };
    let mut sql = format!("{prefix}{columns} FROM {table}");
    if let Some(selection) = call.vm().string_text(selection_val) {
        if !selection.trim().is_empty() {
            sql.push_str(" WHERE ");
            sql.push_str(&selection);
        }
    }
    if let Some(group_by) = call.vm().string_text(group_by_val) {
        if !group_by.trim().is_empty() {
            sql.push_str(" GROUP BY ");
            sql.push_str(&group_by);
        }
    }
    if let Some(having) = call.vm().string_text(having_val) {
        if !having.trim().is_empty() {
            sql.push_str(" HAVING ");
            sql.push_str(&having);
        }
    }
    if let Some(order_by) = call.vm().string_text(order_by_val) {
        if !order_by.trim().is_empty() {
            sql.push_str(" ORDER BY ");
            sql.push_str(&order_by);
        }
    }
    if let Some(limit_v) = limit_val {
        if let Some(limit) = call.vm().string_text(limit_v) {
            if !limit.trim().is_empty() {
                sql.push_str(" LIMIT ");
                sql.push_str(&limit);
            }
        }
    }
    sql
}

// cite: frameworks-base SQLiteDatabase.java#query
fn db_query_distinct(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 11 || !call.value_is_object_like(&args[0]) {
        return Ok(None);
    }
    let distinct = matches!(args[1], DexValue::Int(v) if v != 0);
    let Some(table) = call.vm().string_text(&args[2]) else {
        return Ok(None);
    };
    let sql = build_select_sql(
        call,
        distinct,
        &table,
        &args[3],
        &args[4],
        &args[6],
        &args[7],
        &args[8],
        Some(&args[9]),
    );
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let bridged = crate::dex_interpreter::DexInvocation {
        kind: invocation.kind,
        range: invocation.range,
        method_index: invocation.method_index,
        argument_registers: Default::default(),
        arguments: smallvec::smallvec![
            args[0].clone(),
            DexValue::String(std::rc::Rc::from(sql)),
            args[5].clone(),
        ],
    };
    Ok(call.vm().fw_sqlite_database_raw_query(&bridged))
}

// cite: frameworks-base SQLiteQueryBuilder.java#query
fn qb_query(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 8
        || !call.value_is_object_like(&args[0])
        || !call.value_is_object_like(&args[1])
    {
        return Ok(None);
    }
    let Some(table) = call
        .read_field(&args[0], &qb_tables_field())
        .and_then(|v| call.vm().string_text(&v))
    else {
        return Ok(Some(DexExecutionResult::Value(DexValue::Null)));
    };
    let sql = build_select_sql(
        call, false, &table, &args[2], &args[3], &args[5], &args[6], &args[7], None,
    );
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let bridged = crate::dex_interpreter::DexInvocation {
        kind: invocation.kind,
        range: invocation.range,
        method_index: invocation.method_index,
        argument_registers: Default::default(),
        arguments: smallvec::smallvec![
            args[1].clone(),
            DexValue::String(std::rc::Rc::from(sql)),
            args[4].clone(),
        ],
    };
    Ok(call.vm().fw_sqlite_database_raw_query(&bridged))
}

// cite: frameworks-base SQLiteDatabase.java#insertWithOnConflict
fn db_insert_with_on_conflict(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(args) = call.args() else {
        return Ok(None);
    };
    if args.len() != 5 {
        return Ok(None);
    }
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let bridged = crate::dex_interpreter::DexInvocation {
        kind: invocation.kind,
        range: invocation.range,
        method_index: invocation.method_index,
        argument_registers: Default::default(),
        arguments: smallvec::smallvec![
            args[0].clone(),
            args[1].clone(),
            args[2].clone(),
            args[3].clone(),
        ],
    };
    Ok(call
        .vm()
        .fw_sqlite_insert_content_values(&bridged)
        .map(|row_id| DexExecutionResult::Value(DexValue::Long(row_id))))
}
