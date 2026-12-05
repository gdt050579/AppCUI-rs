//! Helpers that wrap a [`crate::system::FrameApp`] or [`crate::system::InputApp`]
//! in a [`crate::ui::Desktop`] so it can run as the application desktop.

/// Implements `Deref`/`DerefMut` to [`crate::ui::Desktop`] and empty default
/// impls of the usual control and event traits for a desktop wrapper.
///
/// Used by [`crate::system::FrameAppBuilder`] and [`crate::system::InputAppBuilder`].
/// `$wrapper` is a generic struct with a `base: Desktop` field. The parameters
/// and where clause are the wrapper's own. A single type parameter can be
/// written as `impl_app_desktop_methods!(AppDesktop, FrameApp)`, which means
/// `AppDesktop<T> where T: FrameApp`.
///
/// The empty trait impls satisfy the desktop control surface (buttons, menus,
/// app bar, and similar) with default no-op handlers. The wrapper still
/// implements paint, input, resize, and timer logic separately.
///
/// # Examples
///
/// ```rust, ignore
/// impl_app_desktop_methods!(AppDesktop, FrameApp);
/// impl_app_desktop_methods!(AppDesktop<D, S> where D: SharedData, S: SceneType);
/// ```
#[macro_export]
macro_rules! impl_app_desktop_methods {
    ($wrapper:ident, $bound:path) => {
        $crate::impl_app_desktop_methods!($wrapper<T> where T: $bound);
    };
    ($wrapper:ident < $($param:ident),+ > where $($bounds:tt)*) => {
        impl<$($param),+> std::ops::Deref for $wrapper<$($param),+>
        where
            $($bounds)*
        {
            type Target = Desktop;
            #[inline(always)]
            fn deref(&self) -> &Self::Target {
                &self.base
            }
        }

        impl<$($param),+> std::ops::DerefMut for $wrapper<$($param),+>
        where
            $($bounds)*
        {
            #[inline(always)]
            fn deref_mut(&mut self) -> &mut Self::Target {
                &mut self.base
            }
        }
        $crate::impl_app_desktop_methods!(@empty $wrapper < $($param),+ > where { $($bounds)* };
            Control,
            DesktopControl,
            OnWindowRegistered,
            OnDefaultAction,
            OnFocus,
            OnExpand,
            OnSiblingSelected,
            OnThemeChanged,
            ButtonEvents,
            CheckBoxEvents,
            WindowEvents,
            GenericCommandBarEvents,
            GenericMenuEvents,
            ToolBarEvents,
            ColorPickerEvents,
            ThreeStateBoxEvents,
            RadioBoxEvents,
            PasswordEvents,
            KeySelectorEvents,
            TextFieldEvents,
            MarkdownComposerEvents,
            CustomEvents,
            GenericSelectorEvents,
            ComboBoxEvents,
            GenericDropDownListEvents,
            GenericNumericSelectorEvents,
            DatePickerEvents,
            ListBoxEvents,
            GenericListViewEvents,
            ToggleButtonEvents,
            PathFinderEvents,
            GenericTreeViewEvents,
            MarkdownEvents,
            GenericBackgroundTaskEvents,
            AccordionEvents,
            TabEvents,
            CharPickerEvents,
            GenericGraphViewEvents,
            AppBarEvents,
            TimePickerEvents,
            RichTextFieldEvents,
            GenericBufferViewEvents,
            HyperLinkEvents,
            GenericHSliderEvents,
            GenericVBarChartEvents,
            GenericHBarChartEvents,
            PieChartEvents,
            GenericLineChartEvents,
            UsageChartEvents,
            GenericHeatMapEvents,
            GenericVStackedBarChartEvents,
            GenericHStackedBarChartEvents,
        );
    };
    (@empty $wrapper:ident < $($param:ident),+ > where { $($bounds:tt)* }; $($trait_name:path),* $(,)?) => {
        $crate::impl_app_desktop_methods!(@impls $wrapper < $($param),+ > where { $($bounds)* }; $($trait_name),*);
    };
    (@impls $wrapper:ident < $($param:ident),+ > where { $($bounds:tt)* };) => {};
    (@impls $wrapper:ident < $($param:ident),+ > where { $($bounds:tt)* }; $trait_name:path $(, $rest:path)* $(,)?) => {
        impl<$($param),+> $trait_name for $wrapper<$($param),+>
        where
            $($bounds)*
        {}
        $crate::impl_app_desktop_methods!(@impls $wrapper < $($param),+ > where { $($bounds)* }; $($rest),*);
    };
}

pub(crate) use impl_app_desktop_methods;