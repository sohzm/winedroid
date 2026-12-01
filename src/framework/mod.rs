pub(crate) mod android;
pub(crate) mod androidx;
pub(crate) mod call;
pub(crate) mod java;
pub(crate) mod javax;
pub(crate) mod org;
pub(crate) mod state;
pub(crate) mod sun;

use std::sync::OnceLock;

use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::fxhash::FxHashMap;

pub(crate) use call::{FrameworkCall, FrameworkFieldContext};

pub(crate) const ACC_PUBLIC: u32 = 0x0001;
pub(crate) const ACC_STATIC: u32 = 0x0008;
pub(crate) const ACC_FINAL: u32 = 0x0010;
pub(crate) const ACC_INTERFACE: u32 = 0x0200;
pub(crate) const ACC_ABSTRACT: u32 = 0x0400;
// cite: art modifiers.h#kAccEnum
pub(crate) const ACC_ENUM: u32 = 0x4000;

#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FrameworkNewInstanceKind {
    Abstract,
    MissingZeroArgumentConstructor,
    PublicZeroArgumentConstructor,
}

pub(crate) type FrameworkMethodFn =
    fn(&mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>>;

pub(crate) type StaticFieldGetterFn = fn(&FrameworkFieldContext<'_>) -> Option<DexValue>;

pub(crate) type InstanceFieldGetterFn =
    fn(&FrameworkFieldContext<'_>, &DexValue) -> Option<DexValue>;

#[allow(dead_code)]
#[derive(Clone, Copy)]
pub(crate) enum StaticFieldValue {
    Int(i32),
    Long(i64),
    Float(f32),
    Double(f64),
    Str(&'static str),
    Null,
    Dynamic(StaticFieldGetterFn),
}

#[derive(Clone, Copy)]
pub(crate) struct StaticFieldSpec {
    pub(crate) name: &'static str,
    pub(crate) type_descriptor: &'static str,
    pub(crate) value: StaticFieldValue,
}

#[derive(Clone, Copy)]
pub(crate) struct InstanceFieldSpec {
    pub(crate) name: &'static str,
    pub(crate) type_descriptor: &'static str,
    pub(crate) default: InstanceFieldGetterFn,
    pub(crate) writable: bool,
}

#[derive(Clone, Copy)]
pub(crate) struct MethodSpec {
    pub(crate) name: &'static str,
    pub(crate) proto: &'static str,
    pub(crate) handler: FrameworkMethodFn,
}

#[derive(Clone, Copy)]
pub(crate) struct FrameworkClassSpec {
    pub(crate) descriptor: &'static str,
    pub(crate) superclass: Option<&'static str>,
    pub(crate) interfaces: &'static [&'static str],
    pub(crate) modifiers: u32,
    pub(crate) new_instance: Option<FrameworkNewInstanceKind>,
    pub(crate) enum_constants: &'static [&'static str],
    pub(crate) static_fields: &'static [StaticFieldSpec],
    pub(crate) instance_fields: &'static [InstanceFieldSpec],
    pub(crate) methods: &'static [MethodSpec],
}

pub(crate) struct FrameworkRegistry {
    classes: FxHashMap<&'static str, &'static FrameworkClassSpec>,
    methods: FxHashMap<(&'static str, &'static str, &'static str), FrameworkMethodFn>,
    static_fields: FxHashMap<(&'static str, &'static str, &'static str), StaticFieldValue>,
    instance_fields: FxHashMap<(&'static str, &'static str, &'static str), InstanceFieldSpec>,
}

impl FrameworkRegistry {
    pub(crate) fn global() -> &'static Self {
        static REGISTRY: OnceLock<FrameworkRegistry> = OnceLock::new();
        REGISTRY.get_or_init(|| {
            Self::build_from_packages(&[
                android::ALL_CLASS_GROUPS,
                androidx::ALL_CLASS_GROUPS,
                java::ALL_CLASS_GROUPS,
                javax::ALL_CLASS_GROUPS,
                org::ALL_CLASS_GROUPS,
                sun::ALL_CLASS_GROUPS,
            ])
        })
    }

    pub(crate) fn build_from_packages(packages: &[&[&'static [FrameworkClassSpec]]]) -> Self {
        let mut groups = Vec::new();
        for pkg in packages {
            groups.extend_from_slice(pkg);
        }
        Self::build(&groups)
    }

    pub(crate) fn build(groups: &[&'static [FrameworkClassSpec]]) -> Self {
        let mut classes = FxHashMap::default();
        let mut methods = FxHashMap::default();
        let mut static_fields = FxHashMap::default();
        let mut instance_fields = FxHashMap::default();

        for group in groups {
            for spec in *group {
                assert!(
                    classes.insert(spec.descriptor, spec).is_none(),
                    "duplicate FrameworkClassSpec registration for {}",
                    spec.descriptor
                );
                for field in spec.static_fields {
                    assert!(
                        static_fields
                            .insert(
                                (spec.descriptor, field.name, field.type_descriptor),
                                field.value
                            )
                            .is_none(),
                        "duplicate StaticFieldSpec registration for {}.{}",
                        spec.descriptor,
                        field.name
                    );
                }
                for field in spec.instance_fields {
                    assert!(
                        instance_fields
                            .insert((spec.descriptor, field.name, field.type_descriptor), *field)
                            .is_none(),
                        "duplicate InstanceFieldSpec registration for {}.{}",
                        spec.descriptor,
                        field.name
                    );
                }
                for method in spec.methods {
                    assert!(
                        methods
                            .insert((spec.descriptor, method.name, method.proto), method.handler)
                            .is_none(),
                        "duplicate MethodSpec registration for {}.{}{}",
                        spec.descriptor,
                        method.name,
                        method.proto
                    );
                }
            }
        }

        Self {
            classes,
            methods,
            static_fields,
            instance_fields,
        }
    }

    #[inline]
    pub(crate) fn class(&self, descriptor: &str) -> Option<&'static FrameworkClassSpec> {
        self.classes.get(descriptor).copied()
    }

    #[inline]
    pub(crate) fn is_framework_class(&self, descriptor: &str) -> bool {
        self.classes.contains_key(descriptor)
    }

    #[inline]
    pub(crate) fn direct_interfaces(&self, descriptor: &str) -> Option<&'static [&'static str]> {
        Some(self.class(descriptor)?.interfaces)
    }

    #[inline]
    pub(crate) fn is_interface(&self, descriptor: &str) -> bool {
        self.class(descriptor)
            .is_some_and(|spec| spec.modifiers & ACC_INTERFACE != 0)
    }

    #[inline]
    pub(crate) fn modifiers(&self, descriptor: &str) -> Option<u32> {
        Some(self.class(descriptor)?.modifiers)
    }

    #[inline]
    pub(crate) fn new_instance_kind(&self, descriptor: &str) -> Option<FrameworkNewInstanceKind> {
        let spec = self.class(descriptor)?;
        if spec.modifiers & (ACC_INTERFACE | ACC_ABSTRACT) != 0 {
            return Some(FrameworkNewInstanceKind::Abstract);
        }
        spec.new_instance
    }

    #[inline]
    pub(crate) fn enum_constants(&self, descriptor: &str) -> Option<&'static [&'static str]> {
        let constants = self.class(descriptor)?.enum_constants;
        (!constants.is_empty()).then_some(constants)
    }

    #[inline]
    pub(crate) fn method(
        &self,
        class_descriptor: &str,
        name: &str,
        proto: &str,
    ) -> Option<FrameworkMethodFn> {
        self.methods.get(&(class_descriptor, name, proto)).copied()
    }

    /// Resolves a method the way virtual dispatch would, walking the
    /// receiver's framework superclass and interface chain and reporting which
    /// type declared the handler.
    pub(crate) fn method_in_class_hierarchy(
        &self,
        class_descriptor: &str,
        name: &str,
        proto: &str,
    ) -> Option<(&'static str, FrameworkMethodFn)> {
        let mut pending: Vec<&str> = vec![class_descriptor];
        let mut visited: Vec<&str> = Vec::new();
        let mut remaining = 256;
        while let Some(descriptor) = pending.pop() {
            if remaining == 0 || visited.contains(&descriptor) {
                return None;
            }
            remaining -= 1;
            visited.push(descriptor);
            if let Some(handler) = self.method(descriptor, name, proto) {
                let declaring = self.classes.get(descriptor)?.descriptor;
                return Some((declaring, handler));
            }
            if let Some(spec) = self.class(descriptor) {
                // Superclasses take precedence over interfaces.
                for interface in spec.interfaces.iter().rev() {
                    pending.push(interface);
                }
                if let Some(superclass) = spec.superclass {
                    pending.push(superclass);
                }
            }
        }
        None
    }

    #[inline]
    pub(crate) fn static_field(
        &self,
        class_descriptor: &str,
        name: &str,
        type_descriptor: &str,
    ) -> Option<StaticFieldValue> {
        self.static_fields
            .get(&(class_descriptor, name, type_descriptor))
            .copied()
    }

    #[inline]
    pub(crate) fn instance_field(
        &self,
        class_descriptor: &str,
        name: &str,
        type_descriptor: &str,
    ) -> Option<InstanceFieldSpec> {
        self.instance_fields
            .get(&(class_descriptor, name, type_descriptor))
            .copied()
    }

    #[cfg(test)]
    pub(crate) fn all_classes(&self) -> impl Iterator<Item = &'static FrameworkClassSpec> + '_ {
        self.classes.values().copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn framework_registry_builds_without_duplicates_or_broken_hierarchy() {
        let registry = FrameworkRegistry::global();
        for spec in registry.all_classes() {
            if let Some(superclass) = spec.superclass {
                assert!(
                    registry.is_framework_class(superclass),
                    "superclass {superclass} of {} is not registered",
                    spec.descriptor
                );
            }
            for interface in spec.interfaces {
                assert!(
                    registry.is_framework_class(interface),
                    "interface {interface} of {} is not registered",
                    spec.descriptor
                );
            }
        }
    }

    // cite: frameworks-base SpannableString.java#SpannableString
    // cite: frameworks-base StaticLayout.java#StaticLayout
    // cite: frameworks-base BoringLayout.java#BoringLayout, Metrics
    // cite: frameworks-base TextPaint.java#TextPaint
    // cite: frameworks-base ForegroundColorSpan.java#ForegroundColorSpan
    #[test]
    fn android_text_pilot_classes_expose_complete_aosp_hierarchy() {
        let program = crate::dex_run::DexProgram::new_empty_for_test();

        let spannable = program.fw_alloc_object("Landroid/text/SpannableString;");
        assert!(program.fw_value_matches_type(&spannable, "Landroid/text/SpannableStringInternal;"));
        assert!(program.fw_value_matches_type(&spannable, "Landroid/text/Spannable;"));
        assert!(program.fw_value_matches_type(&spannable, "Landroid/text/Spanned;"));
        assert!(program.fw_value_matches_type(&spannable, "Landroid/text/GetChars;"));
        assert!(program.fw_value_matches_type(&spannable, "Ljava/lang/CharSequence;"));

        let static_layout = program.fw_alloc_object("Landroid/text/StaticLayout;");
        assert!(program.fw_value_matches_type(&static_layout, "Landroid/text/Layout;"));
        assert!(program.fw_value_matches_type(&static_layout, "Ljava/lang/Object;"));

        let boring = program.fw_alloc_object("Landroid/text/BoringLayout;");
        assert!(program.fw_value_matches_type(&boring, "Landroid/text/Layout;"));
        assert!(
            program.fw_value_matches_type(&boring, "Landroid/text/TextUtils$EllipsizeCallback;")
        );

        let metrics = program.fw_alloc_object("Landroid/text/BoringLayout$Metrics;");
        assert!(program.fw_value_matches_type(&metrics, "Landroid/graphics/Paint$FontMetricsInt;"));

        let paint = program.fw_alloc_object("Landroid/text/TextPaint;");
        assert!(program.fw_value_matches_type(&paint, "Landroid/graphics/Paint;"));

        let fg = program.fw_alloc_object("Landroid/text/style/ForegroundColorSpan;");
        assert!(program.fw_value_matches_type(&fg, "Landroid/text/style/CharacterStyle;"));
        assert!(program.fw_value_matches_type(&fg, "Landroid/text/style/UpdateAppearance;"));
        assert!(program.fw_value_matches_type(&fg, "Landroid/text/ParcelableSpan;"));
        assert!(program.fw_value_matches_type(&fg, "Landroid/os/Parcelable;"));
    }

    // cite: frameworks-base Matrix.java#Matrix, reset, setTranslate, preTranslate, postTranslate, setValues, getValues
    // cite: frameworks-base Canvas.java#Canvas, translate, rotate, concat, drawRenderNode
    // cite: frameworks-base RenderNode.java#hasDisplayList, discardDisplayList, getUniqueId
    #[test]
    fn fast_builtins_android_graphics_methods_match_framework_registry() {
        let registry = FrameworkRegistry::global();
        let fast_android_methods = [
            ("Landroid/graphics/Canvas;", "<init>", "()V"),
            ("Landroid/graphics/Canvas;", "translate", "(FF)V"),
            ("Landroid/graphics/Canvas;", "rotate", "(F)V"),
            (
                "Landroid/graphics/Canvas;",
                "concat",
                "(Landroid/graphics/Matrix;)V",
            ),
            (
                "Landroid/graphics/Canvas;",
                "drawRenderNode",
                "(Landroid/graphics/RenderNode;)V",
            ),
            ("Landroid/graphics/Matrix;", "<init>", "()V"),
            ("Landroid/graphics/Matrix;", "reset", "()V"),
            ("Landroid/graphics/Matrix;", "setTranslate", "(FF)V"),
            ("Landroid/graphics/Matrix;", "preTranslate", "(FF)Z"),
            ("Landroid/graphics/Matrix;", "postTranslate", "(FF)Z"),
            ("Landroid/graphics/Matrix;", "setValues", "([F)V"),
            ("Landroid/graphics/Matrix;", "getValues", "([F)V"),
            ("Landroid/graphics/RenderNode;", "hasDisplayList", "()Z"),
            ("Landroid/graphics/RenderNode;", "discardDisplayList", "()V"),
            ("Landroid/graphics/RenderNode;", "getUniqueId", "()J"),
        ];
        for (class, name, proto) in fast_android_methods {
            assert!(
                registry.method(class, name, proto).is_some(),
                "fast_builtins Android method {class}->{name}{proto} is missing from FrameworkRegistry"
            );
        }
    }

    // cite: frameworks-base RecordingCanvas.java#RecordingCanvas
    // cite: frameworks-base RippleDrawable.java#RippleDrawable
    // cite: frameworks-base EditText.java#EditText
    // cite: frameworks-base ImageButton.java#ImageButton
    // cite: frameworks-base SQLiteCursor.java#SQLiteCursor
    #[test]
    fn migrated_framework_clusters_expose_complete_aosp_hierarchies() {
        let program = crate::dex_run::DexProgram::new_empty_for_test();

        let recording = program.fw_alloc_object("Landroid/graphics/RecordingCanvas;");
        assert!(program.fw_value_matches_type(&recording, "Landroid/graphics/BaseRecordingCanvas;"));
        assert!(program.fw_value_matches_type(&recording, "Landroid/graphics/Canvas;"));
        assert!(program.fw_value_matches_type(&recording, "Landroid/graphics/BaseCanvas;"));

        let ripple = program.fw_alloc_object("Landroid/graphics/drawable/RippleDrawable;");
        assert!(program.fw_value_matches_type(&ripple, "Landroid/graphics/drawable/LayerDrawable;"));
        assert!(program.fw_value_matches_type(&ripple, "Landroid/graphics/drawable/Drawable;"));
        assert!(
            program.fw_value_matches_type(&ripple, "Landroid/graphics/drawable/Drawable$Callback;")
        );

        let edit = program.fw_alloc_object("Landroid/widget/EditText;");
        assert!(program.fw_value_matches_type(&edit, "Landroid/widget/TextView;"));
        assert!(program.fw_value_matches_type(&edit, "Landroid/view/View;"));
        assert!(program
            .fw_value_matches_type(&edit, "Landroid/view/ViewTreeObserver$OnPreDrawListener;"));

        let image_button = program.fw_alloc_object("Landroid/widget/ImageButton;");
        assert!(program.fw_value_matches_type(&image_button, "Landroid/widget/ImageView;"));
        assert!(program.fw_value_matches_type(&image_button, "Landroid/view/View;"));

        let cursor = program.fw_alloc_object("Landroid/database/sqlite/SQLiteCursor;");
        assert!(program.fw_value_matches_type(&cursor, "Landroid/database/AbstractWindowedCursor;"));
        assert!(program.fw_value_matches_type(&cursor, "Landroid/database/AbstractCursor;"));
        assert!(program.fw_value_matches_type(&cursor, "Landroid/database/CrossProcessCursor;"));
        assert!(program.fw_value_matches_type(&cursor, "Landroid/database/Cursor;"));
        assert!(program.fw_value_matches_type(&cursor, "Ljava/io/Closeable;"));
    }
}
