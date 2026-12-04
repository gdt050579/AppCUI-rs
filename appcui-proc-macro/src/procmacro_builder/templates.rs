pub(crate) static IMPORTS: &str = "
use $(ROOT)::prelude::*;
";

pub(crate) static IMPORTS_INTERNAL: &str = "
use crate::utils::*;
use crate::ui::common::*;
";

pub(crate) static MODAL_WINDOW_METHODS: &str = "
impl$(TEMPLATE_TYPE) ModalWindowMethods<$(MODAL_RESULT_TYPE)> for $(STRUCT_NAME)$(TEMPLATE_DEF) {
    fn show(self) -> Option<$(MODAL_RESULT_TYPE)> {
        ModalWindow::show(self)
    }

    fn exit_with(&mut self, result: $(MODAL_RESULT_TYPE)) {
        self.base.exit_with(result);
    }

    fn exit(&mut self) {
        self.base.exit();
    }
    
    fn close(&mut self) {
        self.base.exit();
    }
}
";

pub(crate) static DEREF_TRAIT: &str = "
impl$(TEMPLATE_TYPE) std::ops::Deref for $(STRUCT_NAME)$(TEMPLATE_DEF) {
    type Target = $(BASE);
    fn deref(&self) -> &Self::Target { return &self.base; }
}
impl$(TEMPLATE_TYPE) std::ops::DerefMut for $(STRUCT_NAME)$(TEMPLATE_DEF) {
    fn deref_mut(&mut self) -> &mut Self::Target { return &mut self.base; }
}
";

pub(crate) static ON_PAINT_TRAIT: &str = "
impl$(TEMPLATE_TYPE) OnPaint for $(STRUCT_NAME)$(TEMPLATE_DEF) {
    fn on_paint(&self, surface: &mut Surface, theme: &Theme)  { self.base.on_paint(surface, theme); }
}
";

pub(crate) static ON_KEY_PRESSED_TRAIT: &str = "
impl$(TEMPLATE_TYPE) OnKeyPressed for $(STRUCT_NAME)$(TEMPLATE_DEF) {
    fn on_key_pressed(&mut self, key: Key, character: char)->EventProcessStatus { return self.base.on_key_pressed(key, character); }
}
";

pub(crate) static ON_MOUSE_EVENT_TRAIT: &str = "
impl$(TEMPLATE_TYPE) OnMouseEvent for $(STRUCT_NAME)$(TEMPLATE_DEF) {
    fn on_mouse_event(&mut self, event: &MouseEvent)->EventProcessStatus { return self.base.on_mouse_event(event); }
}
";

pub(crate) static ON_SIBLING_SELECTED: &str = "
impl$(TEMPLATE_TYPE) OnSiblingSelected for $(STRUCT_NAME)$(TEMPLATE_DEF) {
    fn on_sibling_selected(&mut self, handle: Handle<()>)  { self.base.on_sibling_selected(handle); }
}
";

pub(crate) static ON_DEFAULT_ACTION_TRAIT: &str = "
impl$(TEMPLATE_TYPE) OnDefaultAction for $(STRUCT_NAME)$(TEMPLATE_DEF) {
    fn on_default_action(&mut self){ self.base.on_default_action(); }
}
";

pub(crate) static ON_RESIZE_TRAIT: &str = "
impl$(TEMPLATE_TYPE) OnResize for $(STRUCT_NAME)$(TEMPLATE_DEF) {
    fn on_resize(&mut self, old: Size, new: Size)  { self.base.on_resize(old, new); }
}
";

pub(crate) static ON_FOCUS_TRAIT: &str = "
impl$(TEMPLATE_TYPE) OnFocus for $(STRUCT_NAME)$(TEMPLATE_DEF) {
    fn on_focus(&mut self)  { self.base.on_focus(); }
    fn on_lose_focus(&mut self)  { self.base.on_lose_focus(); }
}
";

pub(crate) static ON_EXPAND_TRAIT: &str = "
impl$(TEMPLATE_TYPE) OnExpand for $(STRUCT_NAME)$(TEMPLATE_DEF) {
    fn on_expand(&mut self, direction: ExpandedDirection) { self.base.on_expand(direction); }
    fn on_pack(&mut self) { self.base.on_pack(); }
}
";

pub(crate) static ON_THEME_CHANGED_TRAIT: &str = "
impl$(TEMPLATE_TYPE) OnThemeChanged for $(STRUCT_NAME)$(TEMPLATE_DEF) {
    fn on_theme_changed(&mut self, theme: &Theme)  { self.base.on_theme_changed(theme); }
}
";

pub(crate) static ON_WINDOW_REGISTERED_TRAIT: &str = "
impl$(TEMPLATE_TYPE) OnWindowRegistered for $(STRUCT_NAME)$(TEMPLATE_DEF) {
    fn on_registered(&mut self)  { self.base.on_registered(); }
}
";

pub(crate) static COMMANDS_TEMPLATE: &str = "
    #[repr(u32)]
    #[derive(Copy,Clone,Eq,PartialEq,Debug)]
    pub enum Commands {
        $(COMMANDS_IDS)
    }
    impl CommandID for Commands {}
    impl TryFrom<u32> for Commands {
        type Error = ();

        fn try_from(value: u32) -> Result<Self, Self::Error> {
            match value {
                $(U32_TO_COMMANDS)
                _ => Err(())
            }
        }
    }
    impl From<Commands> for u32 {
        fn from(value: Commands)->u32 {
            match value {
                $(COMMANDS_TO_U32)
            }
        }
    }

";
pub(crate) static COMMANDBAR_EVENTS: &str = "
trait CommandBarEvents {
    fn on_update_commandbar(&self, commandbar: &mut CommandBar);
    fn on_event(&mut self, command_id: $(MOD_NAME)::Commands);
}
impl$(TEMPLATE_TYPE) GenericCommandBarEvents for $(STRUCT_NAME)$(TEMPLATE_DEF) {
    fn on_update_commandbar(&self, commandbar: &mut CommandBar) {
        CommandBarEvents::on_update_commandbar(self, commandbar);
    }
    fn on_event(&mut self, command_id: u32) {
        if let Ok(command) = $(MOD_NAME)::Commands::try_from(command_id) {
            CommandBarEvents::on_event(self, command);
        } else {
            panic!(\"Invalid internal state (can not convert value: {} into $(MOD_NAME)::Commands\",command_id);
        }
    }
}
";
pub(crate) static MENU_EVENTS: &str = "
trait MenuEvents {
    fn on_menu_open(&self, menu: &mut Menu) {}
    fn on_command(&mut self, menu: Handle<Menu>, item: Handle<menu::Command>, command: $(MOD_NAME)::Commands) {}
    fn on_check(&mut self, menu: Handle<Menu>, item: Handle<menu::CheckBox>, command: $(MOD_NAME)::Commands, checked: bool) {}
    fn on_select(&mut self, menu: Handle<Menu>, item: Handle<menu::SingleChoice>, command: $(MOD_NAME)::Commands) {}
}
impl$(TEMPLATE_TYPE) GenericMenuEvents for $(STRUCT_NAME)$(TEMPLATE_DEF) {
    fn on_menu_open(&self, menu: &mut Menu) {
        MenuEvents::on_menu_open(self, menu);
    }
    fn on_command(&mut self, menu: Handle<Menu>, item: Handle<menu::Command>, command_id: u32) {
        if let Ok(command) = $(MOD_NAME)::Commands::try_from(command_id) {
            MenuEvents::on_command(self, menu, item, command);
        } else {
            panic!(\"Invalid internal state (can not convert value: {} into $(MOD_NAME)::Commands\",command_id);
        }
    }
    fn on_check(&mut self, menu: Handle<Menu>, item: Handle<menu::CheckBox>, command_id: u32, checked: bool) {
        if let Ok(command) = $(MOD_NAME)::Commands::try_from(command_id) {
            MenuEvents::on_check(self, menu, item, command, checked);
        } else {
            panic!(\"Invalid internal state (can not convert value: {} into $(MOD_NAME)::Commands\",command_id);
        }
    }
    fn on_select(&mut self, menu: Handle<Menu>, item: Handle<menu::SingleChoice>, command_id: u32) {
        if let Ok(command) = $(MOD_NAME)::Commands::try_from(command_id) {
            MenuEvents::on_select(self, menu, item, command);
        } else {
            panic!(\"Invalid internal state (can not convert value: {} into $(MOD_NAME)::Commands\",command_id);
        }
    }
}
";


pub(crate) static EMIT_EVENTS_TEMPLATE: &str = "
    #[repr(u32)]
    #[derive(Copy,Clone,Eq,PartialEq,Debug)]
    pub enum Events {
        $(EVENTS_IDS)
    }
    impl TryFrom<u32> for Events {
        type Error = ();

        fn try_from(value: u32) -> Result<Self, Self::Error> {
            match value {
                $(U32_TO_EVENTS)
                _ => Err(())
            }
        }
    }
    impl From<Events> for u32 {
        fn from(value: Events)->u32 {
            match value {
                $(EVENTS_TO_U32)
            }
        }
    }

";
pub(crate) static RAISE_EVENTS_TEMPLATE: &str = "
trait RaiseEvents {
    fn raise_event(&self, event: $(MOD_NAME)::Events);
}
impl$(TEMPLATE_TYPE) RaiseEvents for $(STRUCT_NAME)$(TEMPLATE_DEF) {
    fn raise_event(&self, event: $(MOD_NAME)::Events) {
        self.raise_custom_event($(STRUCT_NAME_HASH),u32::from(event));
    }
}
";

pub(crate) static CUSTOM_EVENTS: &str = "
impl$(TEMPLATE_TYPE) CustomEvents for $(STRUCT_NAME)$(TEMPLATE_DEF) {
    fn on_event(&mut self, handle: Handle<()>, class_hash: u64, event_id: u32) -> EventProcessStatus {
        match class_hash {
            $(CUSTOM_EVENT_CLASS_PROXY_CALL)
            _ => EventProcessStatus::Ignored
        }        
    }
}
";

pub(crate) static CUSTOM_EVENT_CONVERTOR: &str = "
if let Ok(event) = $(MOD_NAME)::Events::try_from(event_id) {
    $(STRUC_NAME)Events::on_event(self, unsafe { handle.unsafe_cast() }, event)
} else {
    panic!(\"Invalid internal state (can not convert value: {} into $(MOD_NAME)::Events\",event_id);
}
";

pub(crate) static CUSTOM_TRAIT_DEF: &str = "
trait $(TRAIT_NAME) {
    fn on_event(&mut self, handle: Handle<$(STRUC_NAME)>, event:  $(MOD_NAME)::Events) -> EventProcessStatus;
}
";

pub(crate) static SELECTOR_TRAIT_DEF: &str = "
trait SelectorEvents<T: Copy+Clone+EnumSelector+Eq+'static> {
    fn on_selection_changed(&mut self, handle: Handle<Selector<T>>, value: Option<T>) -> EventProcessStatus;
}
impl$(TEMPLATE_TYPE) GenericSelectorEvents for $(STRUCT_NAME)$(TEMPLATE_DEF) {
    fn on_selection_changed(&mut self, handle: Handle<()>, type_id: std::any::TypeId) -> EventProcessStatus {
        $(TYPE_ID_TRANSLATION_FOR_SELECTOR)
        return EventProcessStatus::Ignored;
    }
}
";
pub(crate) static SELECT_ON_SELECTION_CHANGE_DEF: &str = "
if std::any::TypeId::of::<$(TYPE)>() == type_id {
    let h: Handle<Selector<$(TYPE)>> = unsafe { handle.unsafe_cast() };
    if let Some(obj) = self.control(h) {
        let value = obj.try_value();
        return SelectorEvents::<$(TYPE)>::on_selection_changed(self, h, value);
    }
    return EventProcessStatus::Ignored;
}
";

pub(crate) static DROPDOWNLIST_TRAIT_DEF: &str = "
trait DropDownListEvents<T: DropDownListType+'static> {
    fn on_selection_changed(&mut self, handle: Handle<DropDownList<T>>) -> EventProcessStatus;
}
impl$(TEMPLATE_TYPE) GenericDropDownListEvents for $(STRUCT_NAME)$(TEMPLATE_DEF) {
    fn on_selection_changed(&mut self, handle: Handle<()>, type_id: std::any::TypeId) -> EventProcessStatus {
        $(TYPE_ID_TRANSLATION_FOR_DROPDOWNLIST)
        return EventProcessStatus::Ignored;
    }
}
";
pub(crate) static SELECT_ON_DROPDOWNLIST_CHANGE_DEF: &str = "
if std::any::TypeId::of::<$(TYPE)>() == type_id {
    let h: Handle<DropDownList<$(TYPE)>> = unsafe { handle.unsafe_cast() };
    return DropDownListEvents::<$(TYPE)>::on_selection_changed(self, h);
}
";

pub(crate) static NUMERIC_SELECTOR_TRAIT_DEF: &str = "
trait NumericSelectorEvents<T: Number+'static> {
    fn on_value_changed(&mut self, handle: Handle<NumericSelector<T>>, value: T) -> EventProcessStatus;
}
impl$(TEMPLATE_TYPE) GenericNumericSelectorEvents for $(STRUCT_NAME)$(TEMPLATE_DEF) {
    fn on_value_changed(&mut self, handle: Handle<()>, type_id: std::any::TypeId) -> EventProcessStatus {
        $(TYPE_ID_TRANSLATION_FOR_NUMERIC_SELECTOR)
        return EventProcessStatus::Ignored;
    }
}
";
pub(crate) static NUMERIC_SELECT_ON_VALUE_CHANGE_DEF: &str = "
if std::any::TypeId::of::<$(TYPE)>() == type_id {
    let h: Handle<NumericSelector<$(TYPE)>> = unsafe { handle.unsafe_cast() };
    if let Some(obj) = self.control(h) {
        let value = obj.value();
        return NumericSelectorEvents::<$(TYPE)>::on_value_changed(self, h, value);
    }
    return EventProcessStatus::Ignored;
}
";


pub(crate) static HSLIDER_SELECTOR_TRAIT_DEF: &str = "
trait HSliderEvents<T: Number+'static> {
    fn on_value_changed(&mut self, handle: Handle<HSlider<T>>, value: T) -> EventProcessStatus;
}
impl$(TEMPLATE_TYPE) GenericHSliderEvents for $(STRUCT_NAME)$(TEMPLATE_DEF) {
    fn on_value_changed(&mut self, handle: Handle<()>, type_id: std::any::TypeId) -> EventProcessStatus {
        $(TYPE_ID_TRANSLATION_FOR_HSLIDER)
        return EventProcessStatus::Ignored;
    }
}
";
pub(crate) static HSLIDER_SELECT_ON_VALUE_CHANGE_DEF: &str = "
if std::any::TypeId::of::<$(TYPE)>() == type_id {
    let h: Handle<HSlider<$(TYPE)>> = unsafe { handle.unsafe_cast() };
    if let Some(obj) = self.control(h) {
        let value = obj.value();
        return HSliderEvents::<$(TYPE)>::on_value_changed(self, h, value);
    }
    return EventProcessStatus::Ignored;
}
";

pub(crate) static VBARCHART_TRAIT_DEF: &str = "
trait VBarChartEvents<T: Number+'static> {
    fn on_bar_selected(&mut self, handle: Handle<VBarChart<T>>, index: u32) -> EventProcessStatus;
    fn on_clear_selection(&mut self, handle: Handle<VBarChart<T>>) -> EventProcessStatus;
}
impl$(TEMPLATE_TYPE) GenericVBarChartEvents for $(STRUCT_NAME)$(TEMPLATE_DEF) {
    fn on_bar_selected(&mut self, handle: Handle<()>, type_id: std::any::TypeId, index: u32) -> EventProcessStatus {
        $(TYPE_ID_TRANSLATION_FOR_VBARCHART_ON_BAR_SELECTED)
        return EventProcessStatus::Ignored;
    }
    fn on_clear_selection(&mut self, handle: Handle<()>, type_id: std::any::TypeId) -> EventProcessStatus {
        $(TYPE_ID_TRANSLATION_FOR_VBARCHART_ON_CLEAR_SELECTION)
        return EventProcessStatus::Ignored;
    }
}
";

pub(crate) static VBARCHART_ON_BAR_SELECTED_DEF: &str = "
if std::any::TypeId::of::<$(TYPE)>() == type_id {
    let h: Handle<VBarChart<$(TYPE)>> = unsafe { handle.unsafe_cast() };
    if self.control(h).is_some() {
        return VBarChartEvents::<$(TYPE)>::on_bar_selected(self, h, index);
    }
    return EventProcessStatus::Ignored;
}
";

pub(crate) static VBARCHART_ON_CLEAR_SELECTION_DEF: &str = "
if std::any::TypeId::of::<$(TYPE)>() == type_id {
    let h: Handle<VBarChart<$(TYPE)>> = unsafe { handle.unsafe_cast() };
    if self.control(h).is_some() {
        return VBarChartEvents::<$(TYPE)>::on_clear_selection(self, h);
    }
    return EventProcessStatus::Ignored;
}
";

pub(crate) static HBARCHART_TRAIT_DEF: &str = "
trait HBarChartEvents<T: Number+'static> {
    fn on_bar_selected(&mut self, handle: Handle<HBarChart<T>>, index: u32) -> EventProcessStatus;
    fn on_clear_selection(&mut self, handle: Handle<HBarChart<T>>) -> EventProcessStatus;
}
impl$(TEMPLATE_TYPE) GenericHBarChartEvents for $(STRUCT_NAME)$(TEMPLATE_DEF) {
    fn on_bar_selected(&mut self, handle: Handle<()>, type_id: std::any::TypeId, index: u32) -> EventProcessStatus {
        $(TYPE_ID_TRANSLATION_FOR_HBARCHART_ON_BAR_SELECTED)
        return EventProcessStatus::Ignored;
    }
    fn on_clear_selection(&mut self, handle: Handle<()>, type_id: std::any::TypeId) -> EventProcessStatus {
        $(TYPE_ID_TRANSLATION_FOR_HBARCHART_ON_CLEAR_SELECTION)
        return EventProcessStatus::Ignored;
    }
}
";

pub(crate) static HBARCHART_ON_BAR_SELECTED_DEF: &str = "
if std::any::TypeId::of::<$(TYPE)>() == type_id {
    let h: Handle<HBarChart<$(TYPE)>> = unsafe { handle.unsafe_cast() };
    if self.control(h).is_some() {
        return HBarChartEvents::<$(TYPE)>::on_bar_selected(self, h, index);
    }
    return EventProcessStatus::Ignored;
}
";

pub(crate) static HBARCHART_ON_CLEAR_SELECTION_DEF: &str = "
if std::any::TypeId::of::<$(TYPE)>() == type_id {
    let h: Handle<HBarChart<$(TYPE)>> = unsafe { handle.unsafe_cast() };
    if self.control(h).is_some() {
        return HBarChartEvents::<$(TYPE)>::on_clear_selection(self, h);
    }
    return EventProcessStatus::Ignored;
}
";

pub(crate) static LINECHART_TRAIT_DEF: &str = "
trait LineChartEvents<T: Number+'static> {
    fn on_point_selected(&mut self, handle: Handle<LineChart<T>>, series_index: u32, point_index: u32) -> EventProcessStatus;
    fn on_clear_selection(&mut self, handle: Handle<LineChart<T>>) -> EventProcessStatus;
}
impl$(TEMPLATE_TYPE) GenericLineChartEvents for $(STRUCT_NAME)$(TEMPLATE_DEF) {
    fn on_point_selected(&mut self, handle: Handle<()>, type_id: std::any::TypeId, series_index: u32, point_index: u32) -> EventProcessStatus {
        $(TYPE_ID_TRANSLATION_FOR_LINECHART_ON_POINT_SELECTED)
        return EventProcessStatus::Ignored;
    }
    fn on_clear_selection(&mut self, handle: Handle<()>, type_id: std::any::TypeId) -> EventProcessStatus {
        $(TYPE_ID_TRANSLATION_FOR_LINECHART_ON_CLEAR_SELECTION)
        return EventProcessStatus::Ignored;
    }
}
";

pub(crate) static LINECHART_ON_POINT_SELECTED_DEF: &str = "
if std::any::TypeId::of::<$(TYPE)>() == type_id {
    let h: Handle<LineChart<$(TYPE)>> = unsafe { handle.unsafe_cast() };
    if self.control(h).is_some() {
        return LineChartEvents::<$(TYPE)>::on_point_selected(self, h, series_index, point_index);
    }
    return EventProcessStatus::Ignored;
}
";

pub(crate) static LINECHART_ON_CLEAR_SELECTION_DEF: &str = "
if std::any::TypeId::of::<$(TYPE)>() == type_id {
    let h: Handle<LineChart<$(TYPE)>> = unsafe { handle.unsafe_cast() };
    if self.control(h).is_some() {
        return LineChartEvents::<$(TYPE)>::on_clear_selection(self, h);
    }
    return EventProcessStatus::Ignored;
}
";

pub(crate) static HEATMAP_TRAIT_DEF: &str = "
trait HeatMapEvents<T: Number+'static> {
    fn on_cell_selected(&mut self, handle: Handle<HeatMap<T>>, row: u32, column: u32) -> EventProcessStatus;
    fn on_clear_selection(&mut self, handle: Handle<HeatMap<T>>) -> EventProcessStatus;
}
impl$(TEMPLATE_TYPE) GenericHeatMapEvents for $(STRUCT_NAME)$(TEMPLATE_DEF) {
    fn on_cell_selected(&mut self, handle: Handle<()>, type_id: std::any::TypeId, row: u32, column: u32) -> EventProcessStatus {
        $(TYPE_ID_TRANSLATION_FOR_HEATMAP_ON_CELL_SELECTED)
        return EventProcessStatus::Ignored;
    }
    fn on_clear_selection(&mut self, handle: Handle<()>, type_id: std::any::TypeId) -> EventProcessStatus {
        $(TYPE_ID_TRANSLATION_FOR_HEATMAP_ON_CLEAR_SELECTION)
        return EventProcessStatus::Ignored;
    }
}
";

pub(crate) static HEATMAP_ON_CELL_SELECTED_DEF: &str = "
if std::any::TypeId::of::<$(TYPE)>() == type_id {
    let h: Handle<HeatMap<$(TYPE)>> = unsafe { handle.unsafe_cast() };
    if self.control(h).is_some() {
        return HeatMapEvents::<$(TYPE)>::on_cell_selected(self, h, row, column);
    }
    return EventProcessStatus::Ignored;
}
";

pub(crate) static HEATMAP_ON_CLEAR_SELECTION_DEF: &str = "
if std::any::TypeId::of::<$(TYPE)>() == type_id {
    let h: Handle<HeatMap<$(TYPE)>> = unsafe { handle.unsafe_cast() };
    if self.control(h).is_some() {
        return HeatMapEvents::<$(TYPE)>::on_clear_selection(self, h);
    }
    return EventProcessStatus::Ignored;
}
";

pub(crate) static VSTACKEDBARCHART_TRAIT_DEF: &str = "
trait VStackedBarChartEvents<T: Number+'static> {
    fn on_clear_selection(&mut self, handle: Handle<VStackedBarChart<T>>) -> EventProcessStatus;
    fn on_stack_selected(&mut self, handle: Handle<VStackedBarChart<T>>, index: u32) -> EventProcessStatus;
    fn on_cell_selected(&mut self, handle: Handle<VStackedBarChart<T>>, stack_index: u32, cell_index: u32) -> EventProcessStatus;
}
impl$(TEMPLATE_TYPE) GenericVStackedBarChartEvents for $(STRUCT_NAME)$(TEMPLATE_DEF) {
    fn on_clear_selection(&mut self, handle: Handle<()>, type_id: std::any::TypeId) -> EventProcessStatus {
        $(TYPE_ID_TRANSLATION_FOR_VSTACKEDBARCHART_ON_CLEAR_SELECTION)
        return EventProcessStatus::Ignored;
    }
    fn on_stack_selected(&mut self, handle: Handle<()>, type_id: std::any::TypeId, index: u32) -> EventProcessStatus {
        $(TYPE_ID_TRANSLATION_FOR_VSTACKEDBARCHART_ON_STACK_SELECTED)
        return EventProcessStatus::Ignored;
    }
    fn on_cell_selected(&mut self, handle: Handle<()>, type_id: std::any::TypeId, stack_index: u32, cell_index: u32) -> EventProcessStatus {
        $(TYPE_ID_TRANSLATION_FOR_VSTACKEDBARCHART_ON_CELL_SELECTED)
        return EventProcessStatus::Ignored;
    }
}
";

pub(crate) static VSTACKEDBARCHART_ON_CLEAR_SELECTION_DEF: &str = "
if std::any::TypeId::of::<$(TYPE)>() == type_id {
    let h: Handle<VStackedBarChart<$(TYPE)>> = unsafe { handle.unsafe_cast() };
    if self.control(h).is_some() {
        return VStackedBarChartEvents::<$(TYPE)>::on_clear_selection(self, h);
    }
    return EventProcessStatus::Ignored;
}
";

pub(crate) static VSTACKEDBARCHART_ON_STACK_SELECTED_DEF: &str = "
if std::any::TypeId::of::<$(TYPE)>() == type_id {
    let h: Handle<VStackedBarChart<$(TYPE)>> = unsafe { handle.unsafe_cast() };
    if self.control(h).is_some() {
        return VStackedBarChartEvents::<$(TYPE)>::on_stack_selected(self, h, index);
    }
    return EventProcessStatus::Ignored;
}
";

pub(crate) static VSTACKEDBARCHART_ON_CELL_SELECTED_DEF: &str = "
if std::any::TypeId::of::<$(TYPE)>() == type_id {
    let h: Handle<VStackedBarChart<$(TYPE)>> = unsafe { handle.unsafe_cast() };
    if self.control(h).is_some() {
        return VStackedBarChartEvents::<$(TYPE)>::on_cell_selected(self, h, stack_index, cell_index);
    }
    return EventProcessStatus::Ignored;
}
";

pub(crate) static HSTACKEDBARCHART_TRAIT_DEF: &str = "
trait HStackedBarChartEvents<T: Number+'static> {
    fn on_clear_selection(&mut self, handle: Handle<HStackedBarChart<T>>) -> EventProcessStatus;
    fn on_stack_selected(&mut self, handle: Handle<HStackedBarChart<T>>, index: u32) -> EventProcessStatus;
    fn on_cell_selected(&mut self, handle: Handle<HStackedBarChart<T>>, stack_index: u32, cell_index: u32) -> EventProcessStatus;
}
impl$(TEMPLATE_TYPE) GenericHStackedBarChartEvents for $(STRUCT_NAME)$(TEMPLATE_DEF) {
    fn on_clear_selection(&mut self, handle: Handle<()>, type_id: std::any::TypeId) -> EventProcessStatus {
        $(TYPE_ID_TRANSLATION_FOR_HSTACKEDBARCHART_ON_CLEAR_SELECTION)
        return EventProcessStatus::Ignored;
    }
    fn on_stack_selected(&mut self, handle: Handle<()>, type_id: std::any::TypeId, index: u32) -> EventProcessStatus {
        $(TYPE_ID_TRANSLATION_FOR_HSTACKEDBARCHART_ON_STACK_SELECTED)
        return EventProcessStatus::Ignored;
    }
    fn on_cell_selected(&mut self, handle: Handle<()>, type_id: std::any::TypeId, stack_index: u32, cell_index: u32) -> EventProcessStatus {
        $(TYPE_ID_TRANSLATION_FOR_HSTACKEDBARCHART_ON_CELL_SELECTED)
        return EventProcessStatus::Ignored;
    }
}
";

pub(crate) static HSTACKEDBARCHART_ON_CLEAR_SELECTION_DEF: &str = "
if std::any::TypeId::of::<$(TYPE)>() == type_id {
    let h: Handle<HStackedBarChart<$(TYPE)>> = unsafe { handle.unsafe_cast() };
    if self.control(h).is_some() {
        return HStackedBarChartEvents::<$(TYPE)>::on_clear_selection(self, h);
    }
    return EventProcessStatus::Ignored;
}
";

pub(crate) static HSTACKEDBARCHART_ON_STACK_SELECTED_DEF: &str = "
if std::any::TypeId::of::<$(TYPE)>() == type_id {
    let h: Handle<HStackedBarChart<$(TYPE)>> = unsafe { handle.unsafe_cast() };
    if self.control(h).is_some() {
        return HStackedBarChartEvents::<$(TYPE)>::on_stack_selected(self, h, index);
    }
    return EventProcessStatus::Ignored;
}
";

pub(crate) static HSTACKEDBARCHART_ON_CELL_SELECTED_DEF: &str = "
if std::any::TypeId::of::<$(TYPE)>() == type_id {
    let h: Handle<HStackedBarChart<$(TYPE)>> = unsafe { handle.unsafe_cast() };
    if self.control(h).is_some() {
        return HStackedBarChartEvents::<$(TYPE)>::on_cell_selected(self, h, stack_index, cell_index);
    }
    return EventProcessStatus::Ignored;
}
";

pub(crate) static LISTVIEW_ON_CURRENT_ITEM_CHANGED_DEF: &str = "
if std::any::TypeId::of::<$(TYPE)>() == type_id {
    let h: Handle<ListView<$(TYPE)>> = unsafe { handle.unsafe_cast() };
    return ListViewEvents::<$(TYPE)>::on_current_item_changed(self, h);
}
";

pub(crate) static LISTVIEW_ON_GROUP_EXPANDED_DEF: &str = "
if std::any::TypeId::of::<$(TYPE)>() == type_id {
    let h: Handle<ListView<$(TYPE)>> = unsafe { handle.unsafe_cast() };
    return ListViewEvents::<$(TYPE)>::on_group_expanded(self, h, group);
}
";

pub(crate) static LISTVIEW_ON_GROUP_COLLAPSED_DEF: &str = "
if std::any::TypeId::of::<$(TYPE)>() == type_id {
    let h: Handle<ListView<$(TYPE)>> = unsafe { handle.unsafe_cast() };
    return ListViewEvents::<$(TYPE)>::on_group_collapsed(self, h, group);
}
";

pub(crate) static LISTVIEW_ON_SELECTION_CHANGED_DEF: &str = "
if std::any::TypeId::of::<$(TYPE)>() == type_id {
    let h: Handle<ListView<$(TYPE)>> = unsafe { handle.unsafe_cast() };
    return ListViewEvents::<$(TYPE)>::on_selection_changed(self, h);
}
";

pub(crate) static LISTVIEW_ON_ITEM_ACTION_DEF: &str = "
if std::any::TypeId::of::<$(TYPE)>() == type_id {
    let h: Handle<ListView<$(TYPE)>> = unsafe { handle.unsafe_cast() };
    return ListViewEvents::<$(TYPE)>::on_item_action(self, h, index);
}
";

pub(crate) static LISTVIEW_TRAIT_DEF: &str = "
trait ListViewEvents<T: listview::ListItem+'static> {
    fn on_current_item_changed(&mut self, handle: Handle<ListView<T>>) -> EventProcessStatus {
        EventProcessStatus::Ignored
    }
    fn on_group_collapsed(&mut self, handle: Handle<ListView<T>>, group: listview::Group) -> EventProcessStatus {
        EventProcessStatus::Ignored
    }
    fn on_group_expanded(&mut self, handle: Handle<ListView<T>>, group: listview::Group) -> EventProcessStatus {
        EventProcessStatus::Ignored
    }
    fn on_selection_changed(&mut self, handle: Handle<ListView<T>>) -> EventProcessStatus {
        EventProcessStatus::Ignored
    }
    fn on_item_action(&mut self, handle: Handle<ListView<T>>, item_index: usize) -> EventProcessStatus {
        EventProcessStatus::Ignored
    }
}
impl$(TEMPLATE_TYPE) GenericListViewEvents for $(STRUCT_NAME)$(TEMPLATE_DEF) {

    fn on_current_item_changed(&mut self, handle: Handle<()>, type_id: std::any::TypeId) -> EventProcessStatus {
        $(TYPE_ID_TRANSLATION_FOR_LISTVIEW_ON_CURRENT_ITEM_CHANGED)
        return EventProcessStatus::Ignored;
    }

    fn on_group_collapsed(&mut self, handle: Handle<()>, type_id: std::any::TypeId, group: listview::Group) -> EventProcessStatus {
        $(TYPE_ID_TRANSLATION_FOR_LISTVIEW_ON_GROUP_COLLAPSED)
        return EventProcessStatus::Ignored;
    }

    fn on_group_expanded(&mut self, handle: Handle<()>, type_id: std::any::TypeId, group: listview::Group) -> EventProcessStatus {
        $(TYPE_ID_TRANSLATION_FOR_LISTVIEW_ON_GROUP_EXPANDED)
        return EventProcessStatus::Ignored;
    }
    
    fn on_selection_changed(&mut self, handle: Handle<()>, type_id: std::any::TypeId) -> EventProcessStatus {
        $(TYPE_ID_TRANSLATION_FOR_LISTVIEW_ON_SELECTION_CHANGED)
        return EventProcessStatus::Ignored;
    }

    fn on_item_action(&mut self, handle: Handle<()>, type_id: std::any::TypeId, index: usize) -> EventProcessStatus {
        $(TYPE_ID_TRANSLATION_FOR_LISTVIEW_ON_ITEM_ACTION)
        return EventProcessStatus::Ignored;
    }    

}
";


pub(crate) static BUFFERVIEW_ON_CURRENT_POS_CHANGED_DEF: &str = "
if std::any::TypeId::of::<$(TYPE)>() == type_id {
    let h: Handle<BufferView<$(TYPE)>> = unsafe { handle.unsafe_cast() };
    return BufferViewEvents::<$(TYPE)>::on_current_pos_changed(self, h);
}
";

pub(crate) static BUFFERVIEW_ON_SELECTION_CHANGED_DEF: &str = "
if std::any::TypeId::of::<$(TYPE)>() == type_id {
    let h: Handle<BufferView<$(TYPE)>> = unsafe { handle.unsafe_cast() };
    return BufferViewEvents::<$(TYPE)>::on_selection_changed(self, h);
}
";

pub(crate) static BUFFERVIEW_TRAIT_DEF: &str = "
trait BufferViewEvents<T: bufferview::BufferAccess+'static> {
    fn on_current_pos_changed(&mut self, handle: Handle<BufferView<T>>) -> EventProcessStatus {
        EventProcessStatus::Ignored
    }
    fn on_selection_changed(&mut self, handle: Handle<BufferView<T>>) -> EventProcessStatus {
        EventProcessStatus::Ignored
    }
}
impl$(TEMPLATE_TYPE) GenericBufferViewEvents for $(STRUCT_NAME)$(TEMPLATE_DEF) {

    fn on_current_pos_changed(&mut self, handle: Handle<()>, type_id: std::any::TypeId) -> EventProcessStatus {
        $(TYPE_ID_TRANSLATION_FOR_BUFFERVIEW_ON_CURRENT_POS_CHANGED)
        return EventProcessStatus::Ignored;
    }

    fn on_selection_changed(&mut self, handle: Handle<()>, type_id: std::any::TypeId) -> EventProcessStatus {
        $(TYPE_ID_TRANSLATION_FOR_BUFFERVIEW_ON_SELECTION_CHANGED)
        return EventProcessStatus::Ignored;
    }

}
";


pub(crate) static GRAPHVIEW_ON_CURRENT_NODE_CHANGED_DEF: &str = "
if std::any::TypeId::of::<$(TYPE)>() == type_id {
    let h: Handle<GraphView<$(TYPE)>> = unsafe { handle.unsafe_cast() };
    return GraphViewEvents::<$(TYPE)>::on_current_node_changed(self, h);
}
";

pub(crate) static GRAPHVIEW_ON_NODE_ACTION_DEF: &str = "
if std::any::TypeId::of::<$(TYPE)>() == type_id {
    let h: Handle<GraphView<$(TYPE)>> = unsafe { handle.unsafe_cast() };
    return GraphViewEvents::<$(TYPE)>::on_node_action(self, h, index);
}
";

pub(crate) static GRAPHVIEW_ON_REQUEST_NEW_NODE_DEF: &str = "
if std::any::TypeId::of::<$(TYPE)>() == type_id {
    let h: Handle<GraphView<$(TYPE)>> = unsafe { handle.unsafe_cast() };
    return GraphViewEvents::<$(TYPE)>::on_request_new_node(self, h, point);
}
";

pub(crate) static GRAPHVIEW_ON_REQUEST_NEW_EDGE_DEF: &str = "
if std::any::TypeId::of::<$(TYPE)>() == type_id {
    let h: Handle<GraphView<$(TYPE)>> = unsafe { handle.unsafe_cast() };
    return GraphViewEvents::<$(TYPE)>::on_request_new_edge(self, h, from, to);
}
";

pub(crate) static GRAPHVIEW_ON_SELECTION_CHANGED_DEF: &str = "
if std::any::TypeId::of::<$(TYPE)>() == type_id {
    let h: Handle<GraphView<$(TYPE)>> = unsafe { handle.unsafe_cast() };
    return GraphViewEvents::<$(TYPE)>::on_selection_changed(self, h);
}
";

pub(crate) static GRAPHVIEW_TRAIT_DEF: &str = "
trait GraphViewEvents<T: graphview::GraphNode+'static> {
    fn on_current_node_changed(&mut self, handle: Handle<GraphView<T>>) -> EventProcessStatus {
        EventProcessStatus::Ignored
    }
    fn on_node_action(&mut self, handle: Handle<GraphView<T>>, item_index: usize) -> EventProcessStatus {
        EventProcessStatus::Ignored
    }
    fn on_request_new_node(&mut self, handle: Handle<GraphView<T>>, point: Point) -> EventProcessStatus {
        EventProcessStatus::Ignored
    }    
    fn on_request_new_edge(&mut self, handle: Handle<GraphView<T>>, from: u32, to: u32) -> EventProcessStatus {
        EventProcessStatus::Ignored
    }
    fn on_selection_changed(&mut self, handle: Handle<GraphView<T>>) -> EventProcessStatus {
        EventProcessStatus::Ignored
    }
}
impl$(TEMPLATE_TYPE) GenericGraphViewEvents for $(STRUCT_NAME)$(TEMPLATE_DEF) {

    fn on_current_node_changed(&mut self, handle: Handle<()>, type_id: std::any::TypeId) -> EventProcessStatus {
        $(TYPE_ID_TRANSLATION_FOR_GRAPHVIEW_ON_CURRENT_NODE_CHANGED)
        return EventProcessStatus::Ignored;
    }

    fn on_node_action(&mut self, handle: Handle<()>, type_id: std::any::TypeId, index: usize) -> EventProcessStatus {
        $(TYPE_ID_TRANSLATION_FOR_GRAPHVIEW_ON_NODE_ACTION)
        return EventProcessStatus::Ignored;
    }    

    fn on_request_new_node(&mut self, handle: Handle<()>, type_id: std::any::TypeId, point: Point) -> EventProcessStatus {
        $(TYPE_ID_TRANSLATION_FOR_GRAPHVIEW_ON_REQUEST_NEW_NODE)
        return EventProcessStatus::Ignored;
    }    

    fn on_request_new_edge(&mut self, handle: Handle<()>, type_id: std::any::TypeId, from: u32, to: u32) -> EventProcessStatus {
        $(TYPE_ID_TRANSLATION_FOR_GRAPHVIEW_ON_REQUEST_NEW_EDGE)
        return EventProcessStatus::Ignored;
    }    

    fn on_selection_changed(&mut self, handle: Handle<()>, type_id: std::any::TypeId) -> EventProcessStatus {
        $(TYPE_ID_TRANSLATION_FOR_GRAPHVIEW_ON_SELECTION_CHANGED)
        return EventProcessStatus::Ignored;
    }
}
";

















pub(crate) static TREEVIEW_ON_CURRENT_ITEM_CHANGED_DEF: &str = "
if std::any::TypeId::of::<$(TYPE)>() == type_id {
    let h: Handle<TreeView<$(TYPE)>> = unsafe { handle.unsafe_cast() };
    let i: Handle<treeview::Item<$(TYPE)>> = unsafe { item_handle.unsafe_cast() };
    return TreeViewEvents::<$(TYPE)>::on_current_item_changed(self, h, i);
}
";

pub(crate) static TREEVIEW_ON_ITEM_EXPANDED_DEF: &str = "
if std::any::TypeId::of::<$(TYPE)>() == type_id {
    let h: Handle<TreeView<$(TYPE)>> = unsafe { handle.unsafe_cast() };
    let i: Handle<treeview::Item<$(TYPE)>> = unsafe { item_handle.unsafe_cast() };
    return TreeViewEvents::<$(TYPE)>::on_item_expanded(self, h, i, recursive);
}
";

pub(crate) static TREEVIEW_ON_ITEM_COLLAPSED_DEF: &str = "
if std::any::TypeId::of::<$(TYPE)>() == type_id {
    let h: Handle<TreeView<$(TYPE)>> = unsafe { handle.unsafe_cast() };
    let i: Handle<treeview::Item<$(TYPE)>> = unsafe { item_handle.unsafe_cast() };
    return TreeViewEvents::<$(TYPE)>::on_item_collapsed(self, h, i, recursive);
}
";

pub(crate) static TREEVIEW_ON_SELECTION_CHANGED_DEF: &str = "
if std::any::TypeId::of::<$(TYPE)>() == type_id {
    let h: Handle<TreeView<$(TYPE)>> = unsafe { handle.unsafe_cast() };
    return TreeViewEvents::<$(TYPE)>::on_selection_changed(self, h);
}
";

pub(crate) static TREEVIEW_ON_ITEM_ACTION_DEF: &str = "
if std::any::TypeId::of::<$(TYPE)>() == type_id {
    let h: Handle<TreeView<$(TYPE)>> = unsafe { handle.unsafe_cast() };
    let i: Handle<treeview::Item<$(TYPE)>> = unsafe { item_handle.unsafe_cast() };
    return TreeViewEvents::<$(TYPE)>::on_item_action(self, h, i);
}
";


pub(crate) static TREEVIEW_TRAIT_DEF: &str = "
trait TreeViewEvents<T: treeview::ListItem+'static> {

    fn on_current_item_changed(&mut self, handle: Handle<TreeView<T>>, item_handle: Handle<treeview::Item<T>>) -> EventProcessStatus {
        EventProcessStatus::Ignored
    }
    fn on_item_collapsed(&mut self, handle: Handle<TreeView<T>>, item_handle: Handle<treeview::Item<T>>, recursive: bool) -> EventProcessStatus {
        EventProcessStatus::Ignored
    }
    fn on_item_expanded(&mut self, handle: Handle<TreeView<T>>, item_handle: Handle<treeview::Item<T>>, recursive: bool) -> EventProcessStatus {
        EventProcessStatus::Ignored
    }
    fn on_item_action(&mut self, handle: Handle<TreeView<T>>, item_handle: Handle<treeview::Item<T>>) -> EventProcessStatus {
        EventProcessStatus::Ignored
    }
    fn on_selection_changed(&mut self, handle: Handle<TreeView<T>>) -> EventProcessStatus {
        EventProcessStatus::Ignored
    }
}
impl$(TEMPLATE_TYPE) GenericTreeViewEvents for $(STRUCT_NAME)$(TEMPLATE_DEF) {

    fn on_current_item_changed(&mut self, handle: Handle<()>, type_id: std::any::TypeId, item_handle: Handle<()>) -> EventProcessStatus {
        $(TYPE_ID_TRANSLATION_FOR_TREEVIEW_ON_CURRENT_ITEM_CHANGED)
        EventProcessStatus::Ignored
    }
    fn on_item_collapsed(&mut self, handle: Handle<()>, type_id: std::any::TypeId, item_handle: Handle<()>, recursive: bool) -> EventProcessStatus {
        $(TYPE_ID_TRANSLATION_FOR_TREEVIEW_ON_ITEM_COLLAPSED)
        EventProcessStatus::Ignored
    }
    fn on_item_expanded(&mut self, handle: Handle<()>, type_id: std::any::TypeId, item_handle: Handle<()>, recursive: bool) -> EventProcessStatus {
        $(TYPE_ID_TRANSLATION_FOR_TREEVIEW_ON_ITEM_EXPANDED)
        EventProcessStatus::Ignored
    }
    fn on_selection_changed(&mut self, handle: Handle<()>, type_id: std::any::TypeId) -> EventProcessStatus {
        $(TYPE_ID_TRANSLATION_FOR_TREEVIEW_ON_SELECTION_CHANGED)
        EventProcessStatus::Ignored
    }
    fn on_item_action(&mut self, handle: Handle<()>, type_id: std::any::TypeId, item_handle: Handle<()>) -> EventProcessStatus {
        $(TYPE_ID_TRANSLATION_FOR_TREEVIEW_ON_ITEM_ACTION)
        EventProcessStatus::Ignored
    }
}
";

pub(crate) static BACKGROUNDTASK_ON_UPDATE_DEF: &str = "
if let Some(bt) = self.background_task(unsafe { handle.unsafe_cast() }) {
    if let Some(data_received) = bt.read() {
        return BackgroundTaskEvents::<$(TYPE)>::on_update(self, data_received, &bt);
    }
}
";
pub(crate) static BACKGROUNDTASK_ON_START_DEF: &str = "
if let Some(bt) = self.background_task(unsafe { handle.unsafe_cast() }) {
    return BackgroundTaskEvents::<$(TYPE)>::on_start(self, &bt);
}
";
pub(crate) static BACKGROUNDTASK_ON_FINISH_DEF: &str = "
if let Some(bt) = self.background_task(unsafe { handle.unsafe_cast() }) {
    return BackgroundTaskEvents::<$(TYPE)>::on_finish(self, &bt);
}
";
pub(crate) static BACKGROUNDTASK_ON_QUERY_DEF: &str = "
if let Some(bt) = self.background_task(unsafe { handle.unsafe_cast() }) {
    if let Some(data_received) = bt.read() {
        let response = BackgroundTaskEvents::<$(TYPE)>::on_query(self, data_received, &bt);
        bt.send(response);
        return EventProcessStatus::Processed;
    }
}
";
pub(crate) static BACKGROUNDTASK_TRAIT_DEF: &str = "
trait BackgroundTaskEvents<T: Send+'static, R: Send+'static> {
    fn on_start(&mut self, task: &BackgroundTask<T,R>) -> EventProcessStatus {
        EventProcessStatus::Ignored
    }
    fn on_update(&mut self, value: T, task: &BackgroundTask<T,R>) -> EventProcessStatus {
        EventProcessStatus::Ignored
    }
    fn on_finish(&mut self, task: &BackgroundTask<T,R>) -> EventProcessStatus {
        EventProcessStatus::Ignored
    }
    fn on_query(&mut self, value: T, task: &BackgroundTask<T,R>) -> R;
}
impl$(TEMPLATE_TYPE) GenericBackgroundTaskEvents for $(STRUCT_NAME)$(TEMPLATE_DEF) {

    fn on_start(&mut self, handle: Handle<()>) -> EventProcessStatus {
        $(TYPE_ID_TRANSLATION_FOR_BACKGROUNDTASK_ON_START)
        EventProcessStatus::Ignored
    }
    fn on_update(&mut self, handle: Handle<()>) -> EventProcessStatus {
        $(TYPE_ID_TRANSLATION_FOR_BACKGROUNDTASK_ON_UPDATE)
        EventProcessStatus::Ignored
    }
    fn on_finish(&mut self, handle: Handle<()>) -> EventProcessStatus {
        $(TYPE_ID_TRANSLATION_FOR_BACKGROUNDTASK_ON_FINISH)
        EventProcessStatus::Ignored
    }
    fn on_query(&mut self, handle: Handle<()>) -> EventProcessStatus {
        $(TYPE_ID_TRANSLATION_FOR_BACKGROUNDTASK_ON_QUERY)
        EventProcessStatus::Ignored
    }
}
";