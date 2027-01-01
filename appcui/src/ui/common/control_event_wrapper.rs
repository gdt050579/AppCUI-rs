use textfield::TextField;

use super::traits::{Control, CustomEvents, EventProcessStatus};
use crate::prelude::colorpicker::events::ColorPickerEvents;
use crate::prelude::keyselector::events::KeySelectorEvents;
use crate::prelude::{
    bufferview, colorpicker, combobox, datepicker, dropdownlist, keyselector, listbox, listview, numericselector, richtextfield, selector, textfield,
    threestatebox, togglebutton, GenericSelectorEvents, PathFinderEvents, RuntimeManager, ThreeStateBoxEvents,
};
use crate::system::Handle;

use crate::ui::{MarkdownComposer, markdown_composer};
use crate::ui::{
    accordion, accordion::events::AccordionEvents, button, button::events::ButtonEvents, charpicker, charpicker::events::CharPickerEvents, checkbox,
    checkbox::events::CheckBoxEvents, combobox::events::ComboBoxEvents, datepicker::events::DatePickerEvents,
    dropdownlist::events::GenericDropDownListEvents, graphview, graphview::events::GenericGraphViewEvents, listbox::events::ListBoxEvents,
    bufferview::events::GenericBufferViewEvents, listview::events::GenericListViewEvents, markdown, markdown::events::MarkdownEvents,
    numericselector::events::GenericNumericSelectorEvents,
    password, password::events::PasswordEvents, radiobox, radiobox::events::RadioBoxEvents, rating, rating::events::RatingEvents, tab, tab::events::TabEvents,
    richtextfield::events::RichTextFieldEvents, textfield::events::TextFieldEvents, treeview::events::GenericTreeViewEvents,
    timepicker, timepicker::events::TimePickerEvents, hyperlink, hyperlink::events::HyperLinkEvents,
    vbarchart, 
    vbarchart::events::GenericVBarChartEvents,
    hbarchart,
    hbarchart::events::GenericHBarChartEvents,
    piechart,
    piechart::events::PieChartEvents,
    linechart,
    linechart::events::GenericLineChartEvents,
    usagechart,
    usagechart::events::UsageChartEvents,
    heatmap,
    heatmap::events::GenericHeatMapEvents,
    vstackedbarchart,
    hstackedbarchart,
    vstackedbarchart::events::GenericVStackedBarChartEvents,
    hstackedbarchart::events::GenericHStackedBarChartEvents,
    hslider, hslider::events::GenericHSliderEvents, pathfinder, treeview, markdown_composer::events::MarkdownComposerEvents,
    propertygrid, propertygrid::events::PropertyGridEvents,
    virtuallistbox, virtuallistbox::events::VirtualListBoxEvents,
};

#[derive(Copy, Clone)]
pub(crate) struct CustomEventData {
    pub(crate) class_hash: u64,
    pub(crate) event_id: u32,
}

pub(crate) enum ControlEventData {
    Custom(CustomEventData),
    Button(button::events::EventData),
    CheckBox(checkbox::events::EventData),
    RadioBox(radiobox::events::EventData),
    Rating(rating::events::EventData),
    ToggleButton(togglebutton::events::EventData),
    ThreeStateBox(threestatebox::events::EventData),
    ColorPicker(colorpicker::events::EventData),
    CharPicker(charpicker::events::EventData),
    Password(password::events::EventData),
    KeySelector(keyselector::events::EventData),
    TextField(textfield::events::EventData),
    MarkdownComposer(markdown_composer::events::EventData),
    RichTextField(textfield::events::EventData),
    Selector(selector::events::EventData),
    ComboBox(combobox::events::EventData),
    DropDownList(dropdownlist::events::EventData),
    NumericSelector(numericselector::events::EventData),
    DatePicker(datepicker::events::EventData),
    ListBox(listbox::events::EventData),
    ListView(listview::events::EventData),
    BufferView(bufferview::events::EventData),
    PathFinder(pathfinder::events::EventData),
    TreeView(treeview::events::EventData),
    Markdown(markdown::events::EventData),
    Accordion(accordion::events::EventData),
    Tab(tab::events::EventData),
    TimePicker(timepicker::events::EventData),
    GraphView(graphview::events::EventData),
    HyperLink(hyperlink::events::EventData),
    HSliderEvents(hslider::events::EventData),
    VBarChart(vbarchart::events::EventData),
    HBarChart(hbarchart::events::EventData),
    PieChart(piechart::events::EventData),
    LineChart(linechart::events::EventData),
    UsageChart(usagechart::events::EventData),
    HeatMap(heatmap::events::EventData),
    VStackedBarChart(vstackedbarchart::events::EventData),
    HStackedBarChart(hstackedbarchart::events::EventData),
    PropertyGrid(propertygrid::events::EventData),
    VirtualListBox(virtuallistbox::events::EventData),
}

pub(crate) struct ControlEvent {
    pub(crate) emitter: Handle<()>,
    pub(crate) receiver: Handle<()>,
    pub(crate) data: ControlEventData,
}

impl ControlEvent {
    pub(crate) fn invoke(&self, receiver: &mut dyn Control) -> EventProcessStatus {
        match &self.data {
            ControlEventData::Button(_) => ButtonEvents::on_pressed(receiver, self.emitter.cast()),
            ControlEventData::CheckBox(data) => CheckBoxEvents::on_status_changed(receiver, self.emitter.cast(), data.checked),
            ControlEventData::RadioBox(_) => RadioBoxEvents::on_selected(receiver, self.emitter.cast()),
            ControlEventData::Rating(data) => RatingEvents::on_value_changed(receiver, self.emitter.cast(), data.value),
            ControlEventData::ToggleButton(data) => {
                togglebutton::events::ToggleButtonEvents::on_selection_changed(receiver, self.emitter.cast(), data.status)
            }
            ControlEventData::ColorPicker(data) => ColorPickerEvents::on_color_changed(receiver, self.emitter.cast(), data.color),
            ControlEventData::ThreeStateBox(data) => ThreeStateBoxEvents::on_status_changed(receiver, self.emitter.cast(), data.state),
            ControlEventData::Password(data) => {
                if data.accept {
                    PasswordEvents::on_accept(receiver, self.emitter.cast())
                } else {
                    PasswordEvents::on_cancel(receiver, self.emitter.cast())
                }
            }
            ControlEventData::KeySelector(data) => KeySelectorEvents::on_key_changed(receiver, self.emitter.cast(), data.new_key, data.old_key),
            ControlEventData::TextField(data) => {
                let h: Handle<TextField> = self.emitter.cast();
                match data.evtype {
                    textfield::events::TextFieldEventsType::OnValidate => {
                        if let Some(tf) = RuntimeManager::get().get_control(h) {
                            TextFieldEvents::on_validate(receiver, self.emitter.cast(), tf.text())
                        } else {
                            EventProcessStatus::Ignored
                        }
                    }
                    textfield::events::TextFieldEventsType::OnTextChanged => TextFieldEvents::on_text_changed(receiver, self.emitter.cast()),
                }
            }
            ControlEventData::MarkdownComposer(data) => {
                let h: Handle<MarkdownComposer> = self.emitter.cast();
                match data.evtype {
                    markdown_composer::events::MarkdownComposerEventsType::OnValidate => {
                        if let Some(tf) = RuntimeManager::get().get_control(h) {
                            MarkdownComposerEvents::on_validate(receiver, self.emitter.cast(), tf.text())
                        } else {
                            EventProcessStatus::Ignored
                        }
                    }
                    markdown_composer::events::MarkdownComposerEventsType::OnTextChanged => MarkdownComposerEvents::on_text_changed(receiver, self.emitter.cast()),
                }
            }
            ControlEventData::RichTextField(data) => {
                let h: Handle<richtextfield::RichTextField> = self.emitter.cast();
                match data.evtype {
                    textfield::events::TextFieldEventsType::OnValidate => {
                        if let Some(rtf) = RuntimeManager::get().get_control(h) {
                            RichTextFieldEvents::on_validate(receiver, self.emitter.cast(), rtf.text())
                        } else {
                            EventProcessStatus::Ignored
                        }
                    }
                    textfield::events::TextFieldEventsType::OnTextChanged => {
                        RichTextFieldEvents::on_text_changed(receiver, self.emitter.cast())
                    }
                }
            }
            ControlEventData::Custom(data) => CustomEvents::on_event(receiver, self.emitter.cast(), data.class_hash, data.event_id),
            ControlEventData::Selector(data) => GenericSelectorEvents::on_selection_changed(receiver, self.emitter.cast(), data.type_id),
            ControlEventData::ComboBox(_) => ComboBoxEvents::on_selection_changed(receiver, self.emitter.cast()),
            ControlEventData::DropDownList(data) => GenericDropDownListEvents::on_selection_changed(receiver, self.emitter.cast(), data.type_id),
            ControlEventData::NumericSelector(data) => GenericNumericSelectorEvents::on_value_changed(receiver, self.emitter.cast(), data.type_id),
            ControlEventData::DatePicker(data) => DatePickerEvents::on_date_changed(receiver, self.emitter.cast(), data.date),
            ControlEventData::ListBox(data) => match data.event_type {
                listbox::events::ListBoxEventTypes::CurrentItemChanged => {
                    ListBoxEvents::on_current_item_changed(receiver, self.emitter.cast(), data.index)
                }
                listbox::events::ListBoxEventTypes::ItemChecked => {
                    ListBoxEvents::on_item_checked(receiver, self.emitter.cast(), data.index, data.checked)
                }
            },
            ControlEventData::ListView(data) => match data.event_type {
                listview::events::ListViewEventTypes::CurrentItemChanged => {
                    GenericListViewEvents::on_current_item_changed(receiver, self.emitter.cast(), data.type_id)
                }
                listview::events::ListViewEventTypes::GroupFoldedOrUnfolded(group, collapsed) => {
                    if collapsed {
                        GenericListViewEvents::on_group_collapsed(receiver, self.emitter.cast(), data.type_id, group)
                    } else {
                        GenericListViewEvents::on_group_expanded(receiver, self.emitter.cast(), data.type_id, group)
                    }
                }
                listview::events::ListViewEventTypes::SelectionChanged => {
                    GenericListViewEvents::on_selection_changed(receiver, self.emitter.cast(), data.type_id)
                }
                listview::events::ListViewEventTypes::ItemAction(index) => {
                    GenericListViewEvents::on_item_action(receiver, self.emitter.cast(), data.type_id, index)
                }
            },
            ControlEventData::BufferView(data) => match data.event_type {
                bufferview::events::BufferViewEventTypes::CurrentPosChanged => {
                    GenericBufferViewEvents::on_current_pos_changed(receiver, self.emitter.cast(), data.type_id)
                }
                bufferview::events::BufferViewEventTypes::SelectionChanged => {
                    GenericBufferViewEvents::on_selection_changed(receiver, self.emitter.cast(), data.type_id)
                }
            },
            ControlEventData::PathFinder(_) => PathFinderEvents::on_path_updated(receiver, self.emitter.cast()),
            ControlEventData::TreeView(data) => match data.event_type {
                treeview::events::TreeViewEventTypes::CurrentItemChanged(item_handle) => {
                    GenericTreeViewEvents::on_current_item_changed(receiver, self.emitter.cast(), data.type_id, item_handle)
                }
                treeview::events::TreeViewEventTypes::ItemCollapsed(item_handle, recursive) => {
                    GenericTreeViewEvents::on_item_collapsed(receiver, self.emitter.cast(), data.type_id, item_handle, recursive)
                }
                treeview::events::TreeViewEventTypes::ItemExpanded(item_handle, recursive) => {
                    GenericTreeViewEvents::on_item_expanded(receiver, self.emitter.cast(), data.type_id, item_handle, recursive)
                }
                treeview::events::TreeViewEventTypes::ItemAction(item_handle) => {
                    GenericTreeViewEvents::on_item_action(receiver, self.emitter.cast(), data.type_id, item_handle)
                }
                treeview::events::TreeViewEventTypes::SelectionChanged => {
                    GenericTreeViewEvents::on_selection_changed(receiver, self.emitter.cast(), data.type_id)
                }
            },
            ControlEventData::Markdown(data) => match &data.event_type {
                markdown::events::Data::BackEvent => MarkdownEvents::on_backspace_navigation(receiver, self.emitter.cast()),
                markdown::events::Data::LinkClickEvent(link) => MarkdownEvents::on_external_link(receiver, self.emitter.cast(), link),
            },
            ControlEventData::Accordion(data) => {
                AccordionEvents::on_panel_changed(receiver, self.emitter.cast(), data.new_panel_index, data.old_panel_index)
            }
            ControlEventData::Tab(data) => TabEvents::on_tab_changed(receiver, self.emitter.cast(), data.new_tab_index, data.old_tab_index),
            ControlEventData::CharPicker(data) => {
                CharPickerEvents::on_char_changed(receiver, self.emitter.cast(), if data.code as u32 > 0 { Some(data.code) } else { None })
            }
            ControlEventData::TimePicker(data) => TimePickerEvents::on_time_changed(receiver, self.emitter.cast(), data.time),
            ControlEventData::GraphView(data) => match data.event_type {
                graphview::events::GraphViewEventTypes::CurrentNodeChanged => {
                    GenericGraphViewEvents::on_current_node_changed(receiver, self.emitter.cast(), data.type_id)
                }
                graphview::events::GraphViewEventTypes::NodeAction(index) => {
                    GenericGraphViewEvents::on_node_action(receiver, self.emitter.cast(), data.type_id, index)
                }
                graphview::events::GraphViewEventTypes::RequestNewNode(p) => {
                    GenericGraphViewEvents::on_request_new_node(receiver, self.emitter.cast(), data.type_id, p)
                }
                graphview::events::GraphViewEventTypes::RequestNewEdge(from, to) => {
                    GenericGraphViewEvents::on_request_new_edge(receiver, self.emitter.cast(), data.type_id, from, to)
                }
                graphview::events::GraphViewEventTypes::SelectionChanged => {
                    GenericGraphViewEvents::on_selection_changed(receiver, self.emitter.cast(), data.type_id)
                }
            },
            ControlEventData::HyperLink(_) => HyperLinkEvents::on_open(receiver, self.emitter.cast()),
            ControlEventData::HSliderEvents(data) => GenericHSliderEvents::on_value_changed(receiver, self.emitter.cast(), data.type_id),
            ControlEventData::VBarChart(data) => match data.event_type {
                vbarchart::events::EventType::BarSelected(bar_index) => {
                    GenericVBarChartEvents::on_bar_selected(receiver, self.emitter.cast(), data.type_id, bar_index)
                }
                vbarchart::events::EventType::ClearSelection => {
                    GenericVBarChartEvents::on_clear_selection(receiver, self.emitter.cast(), data.type_id)
                }
            },
            ControlEventData::HBarChart(data) => match data.event_type {
                hbarchart::events::EventType::BarSelected(bar_index) => {
                    GenericHBarChartEvents::on_bar_selected(receiver, self.emitter.cast(), data.type_id, bar_index)
                }
                hbarchart::events::EventType::ClearSelection => {
                    GenericHBarChartEvents::on_clear_selection(receiver, self.emitter.cast(), data.type_id)
                }
            },
            ControlEventData::PieChart(data) => match data.event_type {
                piechart::events::EventType::SliceSelected(index) => PieChartEvents::on_slice_selected(receiver, self.emitter.cast(), index),
                piechart::events::EventType::ClearSelection => PieChartEvents::on_clear_selection(receiver, self.emitter.cast()),
            },
            ControlEventData::LineChart(data) => match data.event_type {
                linechart::events::EventType::PointSelected { series_index, point_index } => {
                    GenericLineChartEvents::on_point_selected(receiver, self.emitter.cast(), data.type_id, series_index, point_index)
                }
                linechart::events::EventType::ClearSelection => {
                    GenericLineChartEvents::on_clear_selection(receiver, self.emitter.cast(), data.type_id)
                }
            },
            ControlEventData::UsageChart(data) => match data.index {
                Some(index) => UsageChartEvents::on_usage_segment_selected(receiver, self.emitter.cast(), index as usize),
                None => UsageChartEvents::on_clear_selection(receiver, self.emitter.cast()),
            },
            ControlEventData::HeatMap(data) => match data.event_type {
                heatmap::events::EventType::CellSelected { row, column } => {
                    GenericHeatMapEvents::on_cell_selected(receiver, self.emitter.cast(), data.type_id, row, column)
                }
                heatmap::events::EventType::ClearSelection => GenericHeatMapEvents::on_clear_selection(receiver, self.emitter.cast(), data.type_id),
            },
            ControlEventData::VStackedBarChart(data) => match data.event_type {
                vstackedbarchart::events::EventType::ClearSelection => {
                    GenericVStackedBarChartEvents::on_clear_selection(receiver, self.emitter.cast(), data.type_id)
                }
                vstackedbarchart::events::EventType::StackSelected(index) => {
                    GenericVStackedBarChartEvents::on_stack_selected(receiver, self.emitter.cast(), data.type_id, index)
                }
                vstackedbarchart::events::EventType::CellSelected { stack_index, cell_index } => {
                    GenericVStackedBarChartEvents::on_cell_selected(receiver, self.emitter.cast(), data.type_id, stack_index, cell_index)
                }
            },
            ControlEventData::HStackedBarChart(data) => match data.event_type {
                hstackedbarchart::events::EventType::ClearSelection => {
                    GenericHStackedBarChartEvents::on_clear_selection(receiver, self.emitter.cast(), data.type_id)
                }
                hstackedbarchart::events::EventType::StackSelected(index) => {
                    GenericHStackedBarChartEvents::on_stack_selected(receiver, self.emitter.cast(), data.type_id, index)
                }
                hstackedbarchart::events::EventType::CellSelected { stack_index, cell_index } => {
                    GenericHStackedBarChartEvents::on_cell_selected(receiver, self.emitter.cast(), data.type_id, stack_index, cell_index)
                }
            },
            ControlEventData::PropertyGrid(data) => match data.event_type {
                propertygrid::events::PropertyGridEventTypes::PropertyChanged(id) => {
                    PropertyGridEvents::on_property_changed(receiver, self.emitter.cast(), id)
                }
                propertygrid::events::PropertyGridEventTypes::PropertySelected(id) => {
                    PropertyGridEvents::on_property_selected(receiver, self.emitter.cast(), id)
                }
                propertygrid::events::PropertyGridEventTypes::ObjectChanged => {
                    PropertyGridEvents::on_object_changed(receiver, self.emitter.cast())
                }
                propertygrid::events::PropertyGridEventTypes::PropertyError(id) => {
                    let h: Handle<propertygrid::PropertyGrid> = self.emitter.cast();
                    if let Some(grid) = RuntimeManager::get().get_control(h) {
                        PropertyGridEvents::on_property_update_error(receiver, self.emitter.cast(), id, grid.error())
                    } else {
                        EventProcessStatus::Ignored
                    }
                }
            },
            ControlEventData::VirtualListBox(data) => match data.event_type {
                virtuallistbox::events::VirtualListBoxEventTypes::ItemsRequested => {
                    VirtualListBoxEvents::on_items_requested(receiver, self.emitter.cast(), data.index..data.end);
                    EventProcessStatus::Processed
                }
                virtuallistbox::events::VirtualListBoxEventTypes::CurrentItemChanged => {
                    VirtualListBoxEvents::on_current_item_changed(receiver, self.emitter.cast(), data.index)
                }
                virtuallistbox::events::VirtualListBoxEventTypes::ItemChecked => {
                    VirtualListBoxEvents::on_item_checked(receiver, self.emitter.cast(), data.index, data.checked)
                }
                virtuallistbox::events::VirtualListBoxEventTypes::AllItemsChecked => {
                    VirtualListBoxEvents::on_all_items_checked(receiver, self.emitter.cast(), data.checked)
                }
                virtuallistbox::events::VirtualListBoxEventTypes::ItemAction => {
                    VirtualListBoxEvents::on_item_action(receiver, self.emitter.cast(), data.index)
                }
            },
        }
    }
}
