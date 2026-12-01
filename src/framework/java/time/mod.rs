use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::java::lang::core_impl as java_core;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkFieldContext, MethodSpec, StaticFieldSpec,
    StaticFieldValue, ACC_ABSTRACT, ACC_ENUM, ACC_FINAL, ACC_INTERFACE, ACC_PUBLIC,
};

const INSTANT_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "now",
        proto: "()Ljava/time/Instant;",
        handler: instant_now,
    },
    MethodSpec {
        name: "ofEpochMilli",
        proto: "(J)Ljava/time/Instant;",
        handler: instant_of_epoch_milli,
    },
    MethodSpec {
        name: "ofEpochSecond",
        proto: "(J)Ljava/time/Instant;",
        handler: instant_of_epoch_second,
    },
    MethodSpec {
        name: "ofEpochSecond",
        proto: "(JJ)Ljava/time/Instant;",
        handler: instant_of_epoch_second_nano,
    },
    MethodSpec {
        name: "toEpochMilli",
        proto: "()J",
        handler: instant_to_epoch_milli,
    },
    MethodSpec {
        name: "getEpochSecond",
        proto: "()J",
        handler: instant_get_epoch_second,
    },
    MethodSpec {
        name: "getNano",
        proto: "()I",
        handler: instant_get_nano,
    },
    MethodSpec {
        name: "atZone",
        proto: "(Ljava/time/ZoneId;)Ljava/time/ZonedDateTime;",
        handler: instant_at_zone,
    },
];

const ZONE_ID_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "of",
        proto: "(Ljava/lang/String;)Ljava/time/ZoneId;",
        handler: zone_id_of,
    },
    MethodSpec {
        name: "systemDefault",
        proto: "()Ljava/time/ZoneId;",
        handler: zone_id_system_default,
    },
    MethodSpec {
        name: "getId",
        proto: "()Ljava/lang/String;",
        handler: zone_id_get_id,
    },
    MethodSpec {
        name: "getRules",
        proto: "()Ljava/time/zone/ZoneRules;",
        handler: zone_id_get_rules,
    },
];

const ZONE_OFFSET_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "getTotalSeconds",
        proto: "()I",
        handler: zone_offset_get_total_seconds,
    },
    MethodSpec {
        name: "ofTotalSeconds",
        proto: "(I)Ljava/time/ZoneOffset;",
        handler: zone_offset_of_total_seconds,
    },
];

const ZONE_RULES_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "isFixedOffset",
        proto: "()Z",
        handler: zone_rules_is_fixed_offset,
    },
    MethodSpec {
        name: "getOffset",
        proto: "(Ljava/time/Instant;)Ljava/time/ZoneOffset;",
        handler: zone_rules_get_offset,
    },
];

const LOCAL_DATE_TIME_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "ofInstant",
        proto: "(Ljava/time/Instant;Ljava/time/ZoneId;)Ljava/time/LocalDateTime;",
        handler: ldt_of_instant,
    },
    MethodSpec {
        name: "atZone",
        proto: "(Ljava/time/ZoneId;)Ljava/time/ZonedDateTime;",
        handler: ldt_at_zone,
    },
    MethodSpec {
        name: "toLocalDate",
        proto: "()Ljava/time/LocalDate;",
        handler: ldt_to_local_date,
    },
    MethodSpec {
        name: "toLocalTime",
        proto: "()Ljava/time/LocalTime;",
        handler: ldt_to_local_time,
    },
    MethodSpec {
        name: "toEpochSecond",
        proto: "(Ljava/time/ZoneOffset;)J",
        handler: ldt_to_epoch_second,
    },
    MethodSpec {
        name: "getYear",
        proto: "()I",
        handler: ldt_component,
    },
    MethodSpec {
        name: "getMonthValue",
        proto: "()I",
        handler: ldt_component,
    },
    MethodSpec {
        name: "getDayOfMonth",
        proto: "()I",
        handler: ldt_component,
    },
    MethodSpec {
        name: "getHour",
        proto: "()I",
        handler: ldt_component,
    },
    MethodSpec {
        name: "getMinute",
        proto: "()I",
        handler: ldt_component,
    },
    MethodSpec {
        name: "getSecond",
        proto: "()I",
        handler: ldt_component,
    },
    MethodSpec {
        name: "getNano",
        proto: "()I",
        handler: ldt_component,
    },
];

const ZONED_DATE_TIME_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "getYear",
        proto: "()I",
        handler: zdt_component,
    },
    MethodSpec {
        name: "getMonthValue",
        proto: "()I",
        handler: zdt_component,
    },
    MethodSpec {
        name: "getDayOfMonth",
        proto: "()I",
        handler: zdt_component,
    },
    MethodSpec {
        name: "getHour",
        proto: "()I",
        handler: zdt_component,
    },
    MethodSpec {
        name: "getMinute",
        proto: "()I",
        handler: zdt_component,
    },
    MethodSpec {
        name: "getSecond",
        proto: "()I",
        handler: zdt_component,
    },
    MethodSpec {
        name: "getNano",
        proto: "()I",
        handler: zdt_component,
    },
    MethodSpec {
        name: "withDayOfMonth",
        proto: "(I)Ljava/time/ZonedDateTime;",
        handler: zdt_adjusted,
    },
    MethodSpec {
        name: "withMonth",
        proto: "(I)Ljava/time/ZonedDateTime;",
        handler: zdt_adjusted,
    },
    MethodSpec {
        name: "withYear",
        proto: "(I)Ljava/time/ZonedDateTime;",
        handler: zdt_adjusted,
    },
    MethodSpec {
        name: "withHour",
        proto: "(I)Ljava/time/ZonedDateTime;",
        handler: zdt_adjusted,
    },
    MethodSpec {
        name: "withMinute",
        proto: "(I)Ljava/time/ZonedDateTime;",
        handler: zdt_adjusted,
    },
    MethodSpec {
        name: "withSecond",
        proto: "(I)Ljava/time/ZonedDateTime;",
        handler: zdt_adjusted,
    },
    MethodSpec {
        name: "plusDays",
        proto: "(J)Ljava/time/ZonedDateTime;",
        handler: zdt_adjusted,
    },
    MethodSpec {
        name: "minusDays",
        proto: "(J)Ljava/time/ZonedDateTime;",
        handler: zdt_adjusted,
    },
    MethodSpec {
        name: "plusWeeks",
        proto: "(J)Ljava/time/ZonedDateTime;",
        handler: zdt_adjusted,
    },
    MethodSpec {
        name: "minusWeeks",
        proto: "(J)Ljava/time/ZonedDateTime;",
        handler: zdt_adjusted,
    },
    MethodSpec {
        name: "plusMonths",
        proto: "(J)Ljava/time/ZonedDateTime;",
        handler: zdt_adjusted,
    },
    MethodSpec {
        name: "minusMonths",
        proto: "(J)Ljava/time/ZonedDateTime;",
        handler: zdt_adjusted,
    },
    MethodSpec {
        name: "plusYears",
        proto: "(J)Ljava/time/ZonedDateTime;",
        handler: zdt_adjusted,
    },
    MethodSpec {
        name: "minusYears",
        proto: "(J)Ljava/time/ZonedDateTime;",
        handler: zdt_adjusted,
    },
    MethodSpec {
        name: "getDayOfWeek",
        proto: "()Ljava/time/DayOfWeek;",
        handler: zdt_get_day_of_week,
    },
    MethodSpec {
        name: "getMonth",
        proto: "()Ljava/time/Month;",
        handler: zdt_get_month,
    },
    MethodSpec {
        name: "toLocalDate",
        proto: "()Ljava/time/LocalDate;",
        handler: zdt_to_local_date,
    },
    MethodSpec {
        name: "toLocalDateTime",
        proto: "()Ljava/time/LocalDateTime;",
        handler: zdt_to_local_date_time,
    },
    MethodSpec {
        name: "toInstant",
        proto: "()Ljava/time/Instant;",
        handler: zdt_to_instant,
    },
    MethodSpec {
        name: "toEpochSecond",
        proto: "()J",
        handler: zdt_to_epoch_second,
    },
];

const LOCAL_DATE_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "of",
        proto: "(III)Ljava/time/LocalDate;",
        handler: local_date_of,
    },
    MethodSpec {
        name: "getYear",
        proto: "()I",
        handler: local_date_dispatch,
    },
    MethodSpec {
        name: "getMonthValue",
        proto: "()I",
        handler: local_date_dispatch,
    },
    MethodSpec {
        name: "getDayOfMonth",
        proto: "()I",
        handler: local_date_dispatch,
    },
    MethodSpec {
        name: "lengthOfMonth",
        proto: "()I",
        handler: local_date_dispatch,
    },
    MethodSpec {
        name: "toEpochDay",
        proto: "()J",
        handler: local_date_dispatch,
    },
    MethodSpec {
        name: "getDayOfWeek",
        proto: "()Ljava/time/DayOfWeek;",
        handler: local_date_dispatch,
    },
    MethodSpec {
        name: "getMonth",
        proto: "()Ljava/time/Month;",
        handler: local_date_dispatch,
    },
    MethodSpec {
        name: "toString",
        proto: "()Ljava/lang/String;",
        handler: local_date_dispatch,
    },
    MethodSpec {
        name: "plusDays",
        proto: "(J)Ljava/time/LocalDate;",
        handler: local_date_dispatch,
    },
    MethodSpec {
        name: "minusDays",
        proto: "(J)Ljava/time/LocalDate;",
        handler: local_date_dispatch,
    },
    MethodSpec {
        name: "plusWeeks",
        proto: "(J)Ljava/time/LocalDate;",
        handler: local_date_dispatch,
    },
    MethodSpec {
        name: "minusWeeks",
        proto: "(J)Ljava/time/LocalDate;",
        handler: local_date_dispatch,
    },
    MethodSpec {
        name: "plusMonths",
        proto: "(J)Ljava/time/LocalDate;",
        handler: local_date_dispatch,
    },
    MethodSpec {
        name: "minusMonths",
        proto: "(J)Ljava/time/LocalDate;",
        handler: local_date_dispatch,
    },
    MethodSpec {
        name: "plusYears",
        proto: "(J)Ljava/time/LocalDate;",
        handler: local_date_dispatch,
    },
    MethodSpec {
        name: "minusYears",
        proto: "(J)Ljava/time/LocalDate;",
        handler: local_date_dispatch,
    },
    MethodSpec {
        name: "withDayOfMonth",
        proto: "(I)Ljava/time/LocalDate;",
        handler: local_date_dispatch,
    },
    MethodSpec {
        name: "withMonth",
        proto: "(I)Ljava/time/LocalDate;",
        handler: local_date_dispatch,
    },
    MethodSpec {
        name: "withYear",
        proto: "(I)Ljava/time/LocalDate;",
        handler: local_date_dispatch,
    },
    MethodSpec {
        name: "isBefore",
        proto: "(Ljava/time/chrono/ChronoLocalDate;)Z",
        handler: local_date_dispatch,
    },
    MethodSpec {
        name: "isAfter",
        proto: "(Ljava/time/chrono/ChronoLocalDate;)Z",
        handler: local_date_dispatch,
    },
    MethodSpec {
        name: "isEqual",
        proto: "(Ljava/time/chrono/ChronoLocalDate;)Z",
        handler: local_date_dispatch,
    },
    MethodSpec {
        name: "compareTo",
        proto: "(Ljava/time/chrono/ChronoLocalDate;)I",
        handler: local_date_dispatch,
    },
    MethodSpec {
        name: "compareTo",
        proto: "(Ljava/lang/Object;)I",
        handler: local_date_dispatch,
    },
    MethodSpec {
        name: "equals",
        proto: "(Ljava/lang/Object;)Z",
        handler: local_date_dispatch,
    },
    MethodSpec {
        name: "atTime",
        proto: "(Ljava/time/LocalTime;)Ljava/time/LocalDateTime;",
        handler: local_date_at_time,
    },
    MethodSpec {
        name: "atStartOfDay",
        proto: "()Ljava/time/LocalDateTime;",
        handler: local_date_at_start_of_day,
    },
];

const LOCAL_TIME_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "of",
        proto: "(II)Ljava/time/LocalTime;",
        handler: local_time_of,
    },
    MethodSpec {
        name: "of",
        proto: "(III)Ljava/time/LocalTime;",
        handler: local_time_of,
    },
    MethodSpec {
        name: "getHour",
        proto: "()I",
        handler: local_time_component,
    },
    MethodSpec {
        name: "getMinute",
        proto: "()I",
        handler: local_time_component,
    },
    MethodSpec {
        name: "getSecond",
        proto: "()I",
        handler: local_time_component,
    },
    MethodSpec {
        name: "getNano",
        proto: "()I",
        handler: local_time_component,
    },
    MethodSpec {
        name: "toSecondOfDay",
        proto: "()I",
        handler: local_time_component,
    },
];

// cite: libcore TemporalAccessor.java#TemporalAccessor
// cite: libcore Temporal.java#Temporal
// cite: libcore TemporalAdjuster.java#TemporalAdjuster
// cite: libcore ChronoLocalDate.java#ChronoLocalDate
// cite: libcore ChronoLocalDateTime.java#ChronoLocalDateTime
// cite: libcore ChronoZonedDateTime.java#ChronoZonedDateTime
// cite: libcore Instant.java#Instant
// cite: libcore ZoneId.java#ZoneId
// cite: libcore ZoneOffset.java#ZoneOffset, UTC, MIN, MAX
// cite: libcore ZoneRules.java#ZoneRules
// cite: libcore LocalDateTime.java#LocalDateTime
// cite: libcore ZonedDateTime.java#ZonedDateTime
// cite: libcore LocalDate.java#LocalDate
// cite: libcore LocalTime.java#LocalTime, MIN, MAX, MIDNIGHT, NOON
// cite: libcore WeekFields.java#WeekFields
// cite: libcore DayOfWeek.java#DayOfWeek, ENUMS
// cite: libcore Month.java#Month, ENUMS
// cite: libcore TextStyle.java#TextStyle
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Ljava/time/temporal/TemporalAccessor;",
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
        descriptor: "Ljava/time/temporal/Temporal;",
        superclass: None,
        interfaces: &["Ljava/time/temporal/TemporalAccessor;"],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/time/temporal/TemporalAdjuster;",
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
        descriptor: "Ljava/time/chrono/ChronoLocalDate;",
        superclass: None,
        interfaces: &[
            "Ljava/time/temporal/Temporal;",
            "Ljava/time/temporal/TemporalAdjuster;",
            "Ljava/lang/Comparable;",
        ],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/time/chrono/ChronoLocalDateTime;",
        superclass: None,
        interfaces: &[
            "Ljava/time/temporal/Temporal;",
            "Ljava/time/temporal/TemporalAdjuster;",
            "Ljava/lang/Comparable;",
        ],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[MethodSpec {
            name: "toEpochSecond",
            proto: "(Ljava/time/ZoneOffset;)J",
            handler: ldt_to_epoch_second,
        }],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/time/chrono/ChronoZonedDateTime;",
        superclass: None,
        interfaces: &["Ljava/time/temporal/Temporal;", "Ljava/lang/Comparable;"],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "toInstant",
                proto: "()Ljava/time/Instant;",
                handler: zdt_to_instant,
            },
            MethodSpec {
                name: "toEpochSecond",
                proto: "()J",
                handler: zdt_to_epoch_second,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/time/Instant;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[
            "Ljava/time/temporal/Temporal;",
            "Ljava/time/temporal/TemporalAdjuster;",
            "Ljava/lang/Comparable;",
            "Ljava/io/Serializable;",
        ],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: INSTANT_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/time/ZoneId;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/io/Serializable;"],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: ZONE_ID_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/time/ZoneOffset;",
        superclass: Some("Ljava/time/ZoneId;"),
        interfaces: &[
            "Ljava/time/temporal/TemporalAccessor;",
            "Ljava/time/temporal/TemporalAdjuster;",
            "Ljava/lang/Comparable;",
            "Ljava/io/Serializable;",
        ],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[
            StaticFieldSpec {
                name: "UTC",
                type_descriptor: "Ljava/time/ZoneOffset;",
                value: StaticFieldValue::Dynamic(zone_offset_utc),
            },
            StaticFieldSpec {
                name: "MIN",
                type_descriptor: "Ljava/time/ZoneOffset;",
                value: StaticFieldValue::Dynamic(zone_offset_min),
            },
            StaticFieldSpec {
                name: "MAX",
                type_descriptor: "Ljava/time/ZoneOffset;",
                value: StaticFieldValue::Dynamic(zone_offset_max),
            },
        ],
        instance_fields: &[],
        methods: ZONE_OFFSET_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/time/zone/ZoneRules;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/io/Serializable;"],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: ZONE_RULES_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/time/LocalDateTime;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[
            "Ljava/time/temporal/Temporal;",
            "Ljava/time/temporal/TemporalAdjuster;",
            "Ljava/time/chrono/ChronoLocalDateTime;",
            "Ljava/io/Serializable;",
        ],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: LOCAL_DATE_TIME_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/time/ZonedDateTime;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[
            "Ljava/time/temporal/Temporal;",
            "Ljava/time/chrono/ChronoZonedDateTime;",
            "Ljava/io/Serializable;",
        ],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: ZONED_DATE_TIME_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/time/LocalDate;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[
            "Ljava/time/temporal/Temporal;",
            "Ljava/time/temporal/TemporalAdjuster;",
            "Ljava/time/chrono/ChronoLocalDate;",
            "Ljava/io/Serializable;",
        ],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: LOCAL_DATE_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/time/LocalTime;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[
            "Ljava/time/temporal/Temporal;",
            "Ljava/time/temporal/TemporalAdjuster;",
            "Ljava/lang/Comparable;",
            "Ljava/io/Serializable;",
        ],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[
            StaticFieldSpec {
                name: "MIN",
                type_descriptor: "Ljava/time/LocalTime;",
                value: StaticFieldValue::Dynamic(local_time_midnight),
            },
            StaticFieldSpec {
                name: "MIDNIGHT",
                type_descriptor: "Ljava/time/LocalTime;",
                value: StaticFieldValue::Dynamic(local_time_midnight),
            },
            StaticFieldSpec {
                name: "NOON",
                type_descriptor: "Ljava/time/LocalTime;",
                value: StaticFieldValue::Dynamic(local_time_noon),
            },
            StaticFieldSpec {
                name: "MAX",
                type_descriptor: "Ljava/time/LocalTime;",
                value: StaticFieldValue::Dynamic(local_time_max),
            },
        ],
        instance_fields: &[],
        methods: LOCAL_TIME_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/time/temporal/WeekFields;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/io/Serializable;"],
        modifiers: ACC_PUBLIC | ACC_FINAL,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "of",
                proto: "(Ljava/util/Locale;)Ljava/time/temporal/WeekFields;",
                handler: week_fields_of,
            },
            MethodSpec {
                name: "getFirstDayOfWeek",
                proto: "()Ljava/time/DayOfWeek;",
                handler: week_fields_first_day,
            },
            MethodSpec {
                name: "getMinimalDaysInFirstWeek",
                proto: "()I",
                handler: week_fields_min_days,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/time/DayOfWeek;",
        superclass: Some("Ljava/lang/Enum;"),
        interfaces: &[
            "Ljava/time/temporal/TemporalAccessor;",
            "Ljava/time/temporal/TemporalAdjuster;",
        ],
        modifiers: ACC_PUBLIC | ACC_FINAL | ACC_ENUM,
        new_instance: None,
        enum_constants: &[
            "MONDAY",
            "TUESDAY",
            "WEDNESDAY",
            "THURSDAY",
            "FRIDAY",
            "SATURDAY",
            "SUNDAY",
        ],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "values",
                proto: "()[Ljava/time/DayOfWeek;",
                handler: day_of_week_values,
            },
            MethodSpec {
                name: "getValue",
                proto: "()I",
                handler: day_of_week_get_value,
            },
            MethodSpec {
                name: "getDisplayName",
                proto: "(Ljava/time/format/TextStyle;Ljava/util/Locale;)Ljava/lang/String;",
                handler: day_of_week_get_display_name,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/time/Month;",
        superclass: Some("Ljava/lang/Enum;"),
        interfaces: &[
            "Ljava/time/temporal/TemporalAccessor;",
            "Ljava/time/temporal/TemporalAdjuster;",
        ],
        modifiers: ACC_PUBLIC | ACC_FINAL | ACC_ENUM,
        new_instance: None,
        enum_constants: &[
            "JANUARY",
            "FEBRUARY",
            "MARCH",
            "APRIL",
            "MAY",
            "JUNE",
            "JULY",
            "AUGUST",
            "SEPTEMBER",
            "OCTOBER",
            "NOVEMBER",
            "DECEMBER",
        ],
        static_fields: &[],
        instance_fields: &[],
        methods: &[
            MethodSpec {
                name: "values",
                proto: "()[Ljava/time/Month;",
                handler: month_values,
            },
            MethodSpec {
                name: "getValue",
                proto: "()I",
                handler: month_get_value,
            },
            MethodSpec {
                name: "getDisplayName",
                proto: "(Ljava/time/format/TextStyle;Ljava/util/Locale;)Ljava/lang/String;",
                handler: month_get_display_name,
            },
        ],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/time/format/TextStyle;",
        superclass: Some("Ljava/lang/Enum;"),
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_FINAL | ACC_ENUM,
        new_instance: None,
        enum_constants: &[
            "FULL",
            "FULL_STANDALONE",
            "SHORT",
            "SHORT_STANDALONE",
            "NARROW",
            "NARROW_STANDALONE",
        ],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
];

fn zone_offset_utc(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(std::rc::Rc::from(
        "Ljava/time/ZoneOffset;:0",
    )))
}
fn zone_offset_min(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(std::rc::Rc::from(
        "Ljava/time/ZoneOffset;:-64800",
    )))
}
fn zone_offset_max(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(std::rc::Rc::from(
        "Ljava/time/ZoneOffset;:64800",
    )))
}

fn local_time_midnight(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(std::rc::Rc::from(
        "Ljava/time/LocalTime;:0:0",
    )))
}
fn local_time_noon(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(std::rc::Rc::from(
        "Ljava/time/LocalTime;:43200:0",
    )))
}
fn local_time_max(_ctx: &FrameworkFieldContext<'_>) -> Option<DexValue> {
    Some(DexValue::Reference(std::rc::Rc::from(
        "Ljava/time/LocalTime;:86399:999999999",
    )))
}

fn instant_now(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Value(call.vm().instant_now())))
}

fn instant_of_epoch_milli(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .instant_of_epoch_milli(invocation)
        .map(DexExecutionResult::Value))
}

fn instant_of_epoch_second(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .instant_of_epoch_second(invocation, false)
        .map(DexExecutionResult::Value))
}

fn instant_of_epoch_second_nano(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .instant_of_epoch_second(invocation, true)
        .map(DexExecutionResult::Value))
}

fn instant_to_epoch_milli(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .instant_to_epoch_milli(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::Long(value))))
}

fn instant_get_epoch_second(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .instant_epoch_second(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::Long(value))))
}

fn instant_get_nano(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .instant_nano(invocation)
        .map(DexExecutionResult::Int))
}

fn instant_at_zone(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore Instant.java#atZone
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .instant_at_zone(invocation)
        .map(DexExecutionResult::Value))
}

fn zone_id_of(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore ZoneId.java#of
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .zone_id_of(invocation)
        .map(DexExecutionResult::Value))
}

fn zone_id_system_default(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore ZoneId.java#systemDefault
    Ok(Some(DexExecutionResult::Value(
        call.vm().zone_id_system_default(),
    )))
}

fn zone_id_get_id(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore ZoneId.java#getId
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .zone_id_get_id(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::String(std::rc::Rc::from(value)))))
}

fn zone_id_get_rules(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore ZoneId.java#getRules
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .zone_id_get_rules(invocation)
        .map(DexExecutionResult::Value))
}

fn zone_offset_get_total_seconds(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    // cite: libcore ZoneOffset.java#getTotalSeconds
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let Some(first) = invocation.arguments.first() else {
        return Ok(None);
    };
    Ok(java_core::zone_offset_total_seconds(first).map(DexExecutionResult::Int))
}

fn zone_offset_of_total_seconds(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    // cite: libcore ZoneOffset.java#ofTotalSeconds
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let Some(DexValue::Int(total_seconds)) = invocation.arguments.first() else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        std::rc::Rc::from(format!("Ljava/time/ZoneOffset;:{total_seconds}")),
    ))))
}

fn zone_rules_is_fixed_offset(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore ZoneRules.java#isFixedOffset
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let Some(rules) = call.vm().zone_rules_data(invocation) else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Int(i32::from(rules.is_fixed()))))
}

fn zone_rules_get_offset(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore ZoneRules.java#getOffset
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let Some(rules) = call.vm().zone_rules_data(invocation) else {
        return Ok(None);
    };
    let Some(arg) = invocation.arguments.get(1) else {
        return Ok(None);
    };
    let Some((epoch_second, _nano)) = call.vm().instant_parts(arg) else {
        return Ok(None);
    };
    let total_seconds = rules.offset_seconds_at(epoch_second);
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        std::rc::Rc::from(format!("Ljava/time/ZoneOffset;:{total_seconds}")),
    ))))
}

fn ldt_of_instant(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore LocalDateTime.java#ofInstant, ofEpochSecond
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .local_date_time_of_instant(invocation)
        .map(DexExecutionResult::Value))
}

fn ldt_at_zone(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore LocalDateTime.java#atZone
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .local_date_time_at_zone(invocation)
        .map(DexExecutionResult::Value))
}

fn ldt_to_local_date(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore LocalDateTime.java#toLocalDate
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if invocation.arguments.len() != 1 {
        return Ok(None);
    }
    let mut components = [0i32; 3];
    for (index, getter) in ["getYear", "getMonthValue", "getDayOfMonth"]
        .iter()
        .enumerate()
    {
        let Some(field) = java_core::local_date_time_component_field(getter) else {
            return Ok(None);
        };
        let Some(DexValue::Int(value)) = call
            .vm()
            .read_stored_instance_field(&invocation.arguments[0], &field)
        else {
            return Ok(None);
        };
        components[index] = value;
    }
    Ok(Some(DexExecutionResult::Value(
        java_core::local_date_reference(components[0], components[1], components[2]),
    )))
}

fn ldt_to_local_time(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore LocalDateTime.java#toLocalTime
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if invocation.arguments.len() != 1 {
        return Ok(None);
    }
    let mut parts = [0i32; 4];
    for (index, getter) in ["getHour", "getMinute", "getSecond", "getNano"]
        .iter()
        .enumerate()
    {
        let Some(field) = java_core::local_date_time_component_field(getter) else {
            return Ok(None);
        };
        let Some(DexValue::Int(value)) = call
            .vm()
            .read_stored_instance_field(&invocation.arguments[0], &field)
        else {
            return Ok(None);
        };
        parts[index] = value;
    }
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        std::rc::Rc::from(format!(
            "Ljava/time/LocalTime;:{}:{}",
            parts[0] * 3600 + parts[1] * 60 + parts[2],
            parts[3]
        )),
    ))))
}

fn ldt_to_epoch_second(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore ChronoLocalDateTime.java#toEpochSecond
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if invocation.arguments.len() != 2 {
        return Ok(None);
    }
    let mut components = [0i32; 7];
    for (index, getter) in [
        "getYear",
        "getMonthValue",
        "getDayOfMonth",
        "getHour",
        "getMinute",
        "getSecond",
        "getNano",
    ]
    .iter()
    .enumerate()
    {
        let Some(field) = java_core::local_date_time_component_field(getter) else {
            return Ok(None);
        };
        let Some(DexValue::Int(value)) = call
            .vm()
            .read_stored_instance_field(&invocation.arguments[0], &field)
        else {
            return Ok(None);
        };
        components[index] = value;
    }
    let Some(offset_arg) = invocation.arguments.get(1) else {
        return Ok(None);
    };
    let Some(offset_seconds) = java_core::zone_offset_total_seconds(offset_arg) else {
        return Ok(None);
    };
    let Some(epoch_day) =
        java_core::epoch_day_from_civil_date(components[0], components[1], components[2])
    else {
        return Ok(None);
    };
    let Some(value) = epoch_day
        .checked_mul(86_400)
        .and_then(|s| {
            s.checked_add(i64::from(
                components[3] * 3600 + components[4] * 60 + components[5],
            ))
        })
        .and_then(|s| s.checked_sub(i64::from(offset_seconds)))
    else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Value(DexValue::Long(value))))
}

fn ldt_component(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(field) = java_core::local_date_time_component_field(&call.method().name) else {
        return Ok(None);
    };
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if invocation.arguments.len() != 1 {
        return Ok(None);
    }
    let Some(DexValue::Int(value)) = call
        .vm()
        .read_stored_instance_field(&invocation.arguments[0], &field)
    else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Int(value)))
}

fn zdt_component(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(component) = java_core::zoned_component_index(&call.method().name) else {
        return Ok(None);
    };
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let Some(components) = call.vm().zoned_date_time_components(invocation) else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Int(components[component])))
}

fn zdt_adjusted(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore ZonedDateTime.java#resolveLocal
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .zoned_date_time_adjusted(invocation, &call.method().name)
        .map(DexExecutionResult::Value))
}

fn zdt_get_day_of_week(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore LocalDate.java#getDayOfWeek
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .zoned_date_time_day_of_week(invocation)
        .map(DexExecutionResult::Value))
}

fn zdt_get_month(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore Month.java#of
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let Some(components) = call.vm().zoned_date_time_components(invocation) else {
        return Ok(None);
    };
    let Some(index) = usize::try_from(components[1])
        .ok()
        .and_then(|month| month.checked_sub(1))
    else {
        return Ok(None);
    };
    let Some(name) = java_core::MONTH_NAMES.get(index) else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        std::rc::Rc::from(format!("Ljava/time/Month;.{name}")),
    ))))
}

fn zdt_to_local_date(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore ZonedDateTime.java#toLocalDate
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let Some(components) = call.vm().zoned_date_time_components(invocation) else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Value(
        java_core::local_date_reference(components[0], components[1], components[2]),
    )))
}

fn zdt_to_local_date_time(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore ZonedDateTime.java#toLocalDateTime
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let Some(components) = call.vm().zoned_date_time_components(invocation) else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .allocate_local_date_time(components)
        .map(DexExecutionResult::Value))
}

fn zdt_to_instant(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore ChronoZonedDateTime.java#toInstant
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .zoned_date_time_to_instant(invocation)
        .map(DexExecutionResult::Value))
}

fn zdt_to_epoch_second(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore ChronoZonedDateTime.java#toEpochSecond
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .zoned_date_time_epoch_second(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::Long(value))))
}

fn local_date_of(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore LocalDate.java#of
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let [DexValue::Int(year), DexValue::Int(month), DexValue::Int(day)] = invocation.arguments[..]
    else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Value(
        java_core::local_date_reference(year, month, day),
    )))
}

fn local_date_dispatch(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(call
        .vm()
        .invoke_local_date_builtin(&call.method().name, call.invocation()))
}

fn local_date_at_time(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore LocalDate.java#atTime
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let Some(first) = invocation.arguments.first() else {
        return Ok(None);
    };
    let Some(second) = invocation.arguments.get(1) else {
        return Ok(None);
    };
    let Some((year, month, day)) = java_core::local_date_parts(first) else {
        return Ok(None);
    };
    let Some((second_of_day, nano)) = java_core::local_time_parts(second) else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .allocate_local_date_time([
            year,
            month,
            day,
            second_of_day / 3600,
            second_of_day / 60 % 60,
            second_of_day % 60,
            nano,
        ])
        .map(DexExecutionResult::Value))
}

fn local_date_at_start_of_day(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore LocalDate.java#atStartOfDay
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let Some(first) = invocation.arguments.first() else {
        return Ok(None);
    };
    let Some((year, month, day)) = java_core::local_date_parts(first) else {
        return Ok(None);
    };
    Ok(call
        .vm()
        .allocate_local_date_time([year, month, day, 0, 0, 0, 0])
        .map(DexExecutionResult::Value))
}

fn local_time_of(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore LocalTime.java#of
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let hour = match invocation.arguments.first() {
        Some(DexValue::Int(value)) => *value,
        _ => return Ok(None),
    };
    let minute = match invocation.arguments.get(1) {
        Some(DexValue::Int(value)) => *value,
        _ => return Ok(None),
    };
    let second = match invocation.arguments.get(2) {
        Some(DexValue::Int(value)) => *value,
        None => 0,
        _ => return Ok(None),
    };
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        std::rc::Rc::from(format!(
            "Ljava/time/LocalTime;:{}:0",
            hour * 3600 + minute * 60 + second
        )),
    ))))
}

fn local_time_component(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore LocalTime.java#getHour, getMinute, getSecond, toSecondOfDay
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let Some(first) = invocation.arguments.first() else {
        return Ok(None);
    };
    let Some((second_of_day, nano)) = java_core::local_time_parts(first) else {
        return Ok(None);
    };
    let value = match call.method().name.as_str() {
        "getHour" => second_of_day / 3600,
        "getMinute" => second_of_day / 60 % 60,
        "getSecond" => second_of_day % 60,
        "getNano" => nano,
        "toSecondOfDay" => second_of_day,
        _ => return Ok(None),
    };
    Ok(Some(DexExecutionResult::Int(value)))
}

fn week_fields_of(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore WeekFields.java#of
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(java_core::week_fields_of_locale(invocation).map(DexExecutionResult::Value))
}

fn week_fields_first_day(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore WeekFields.java#getFirstDayOfWeek
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let Some((first_day, _min_days)) = java_core::week_fields_parts(invocation) else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Value(DexValue::Reference(
        std::rc::Rc::from(format!("Ljava/time/DayOfWeek;.{first_day}")),
    ))))
}

fn week_fields_min_days(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore WeekFields.java#getMinimalDaysInFirstWeek
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let Some((_first_day, min_days)) = java_core::week_fields_parts(invocation) else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Int(min_days)))
}

fn day_of_week_values(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore DayOfWeek.java#ENUMS
    let values = java_core::DAY_OF_WEEK_NAMES
        .iter()
        .map(|name| DexValue::Reference(std::rc::Rc::from(format!("Ljava/time/DayOfWeek;.{name}"))))
        .collect();
    Ok(Some(DexExecutionResult::Value(
        call.vm()
            .allocate_filled_array("[Ljava/time/DayOfWeek;".to_owned(), values),
    )))
}

fn day_of_week_get_value(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore DayOfWeek.java#getValue
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(java_core::day_of_week_value(invocation).map(DexExecutionResult::Int))
}

fn day_of_week_get_display_name(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    // cite: libcore DayOfWeek.java#getDisplayName
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(java_core::day_of_week_display_name(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::String(std::rc::Rc::from(value)))))
}

fn month_values(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore Month.java#ENUMS
    let values = java_core::MONTH_NAMES
        .iter()
        .map(|name| DexValue::Reference(std::rc::Rc::from(format!("Ljava/time/Month;.{name}"))))
        .collect();
    Ok(Some(DexExecutionResult::Value(
        call.vm()
            .allocate_filled_array("[Ljava/time/Month;".to_owned(), values),
    )))
}

fn month_get_value(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore Month.java#getValue
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(java_core::month_value(invocation).map(DexExecutionResult::Int))
}

fn month_get_display_name(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore Month.java#getDisplayName
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(java_core::month_display_name(invocation)
        .map(|value| DexExecutionResult::Value(DexValue::String(std::rc::Rc::from(value)))))
}
