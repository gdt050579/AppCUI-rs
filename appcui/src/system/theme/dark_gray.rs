use super::structures::*;
use crate::{controlattr, graphics::*, ui::common::ControlCharAttributesState};
use appcui_proc_macro::*;

pub(crate) fn new() -> Theme {
    Theme {
        accordion: AccordionTheme {
            text: controlattr!("black,gray", "w,gray", "black,silver", "gray,?", "black,white"),
            hotkey: controlattr!("w,gray", "black,gray", "black,silver", "gray,?", "black,white"),
        },
        desktop: DesktopTheme {
            character: char!("' ',gray,black"),
        },
        text: TextTheme {
            normal: charattr!("black"),
            hot_key: charattr!("dr"),
            inactive: charattr!("silver"),
            error: charattr!("black"),
            warning: charattr!("black"),
            hovered: charattr!("y"),
            focused: charattr!("black"),
            highlighted: charattr!("white"),
            enphasized_1: charattr!("white"),
            enphasized_2: charattr!("white"),
            enphasized_3: charattr!("white"),
        },
        symbol: SymbolTheme {
            inactive: charattr!("silver"),
            hovered: charattr!("black,white"),
            pressed: charattr!("black,silver"),
            checked: charattr!("black"),
            unchecked: charattr!("black"),
            unknown: charattr!("black"),
            arrows: charattr!("black"),
            close: charattr!("black"),
            maximized: charattr!("black"),
            resize: charattr!("black"),
        },
        tooltip: ToolTipTheme {
            text: charattr!("black,white"),
            arrow: charattr!("white,black"),
        },
        menu: MenuTheme {
            text: controlattr!("black,w", "black,w", "black,silver", "gray,w", "black,silver"),
            hotkey: controlattr!("gray,w,flags: Underline", "black,w", "black,silver", "gray,w", "black,silver"),
            shortcut: controlattr!("gray,w,flags: Underline", "black,w", "black,silver", "gray,w", "black,silver"),
            symbol: controlattr!("gray,w,flags: Underline", "black,w", "black,silver", "gray,w", "black,silver"),
        },
        parent_menu: MenuTheme {
            text: controlattr!("black,silver", "black,silver", "black,gray", "gray,silver", "w,gray"),
            hotkey: controlattr!("black,silver", "black,silver", "black,gray", "gray,silver", "w,gray"),
            shortcut: controlattr!("black,silver", "black,silver", "black,gray", "gray,silver", "w,gray"),
            symbol: controlattr!("black,silver", "black,silver", "black,gray", "gray,silver", "w,gray"),
        },
        window: WindowTheme {
            normal: charattr!("black,gray"),
            inactive: charattr!("black,black"),
            error: charattr!("black,gray"),
            warning: charattr!("black,gray"),
            info: charattr!("black,gray"),
            bar: WindowBar {
                focus: charattr!("black,w"),
                normal: charattr!("black,gray"),
                resizing: charattr!("black,silver"),
                close_button: charattr!("red,transparent"),
                maximize_button: charattr!("black,transparent"),
                tag: charattr!("silver,transparent"),
                hotkey: charattr!("dr,transparent"),
            },
        },
        border: controlattr!("black", "black", "black", "gray", "black,silver"),
        lines: controlattr!("black", "black", "w", "gray", "black,silver"),
        button: ButtonTheme {
            regular: RegularButtonTheme {
                text: controlattr!("black,silver", "black,w", "black,w", "gray,black", "black,silver"),
                hotkey: controlattr!("white,silver", "black,w", "black,w", "gray,black", "white,silver"),
                shadow: charattr!("black"),
            },
            framed: FrameButtonTheme {
                text: controlattr!("black", "white", "y", "silver", "black"),
                hotkey: controlattr!("dr,flags: underline", "y,flags: underline", "black,flags: underline", "silver,flags: underline", "dr,flags: underline"),
                dark_margin: charattr!("black"),
                light_margin: charattr!("silver"),
                border: controlattr!("black", "white", "y", "silver", "black"),
            },
        },
        tab: TabTheme {
            text: controlattr!("black,gray", "w,gray", "black,white", "gray,?", "black,silver"),
            hotkey: controlattr!("w,gray", "black,gray", "black,white", "gray,?", "w,silver"),
        },
        scrollbar: ScrollBarTheme {
            arrow: controlattr!("black,silver", "black,silver", "w,silver", "gray", "black,white"),
            bar: controlattr!("black,silver", "black,silver", "w,silver", "gray", "w,silver"),
            position: controlattr!("black,silver", "black,silver", "w,silver", "gray", "black,white"),
        },
        searchbar: SearchBarTheme {
            normal: charattr!("silver,black"),
            focused: charattr!("w,black"),
            count: charattr!("gray,black"),
        },
        editor: controlattr!("silver,black", "w,black", "w,black", "gray", "black,silver"),
        list_current_item: ListCurentItemTheme {
            focus: charattr!("black,w"),
            over_inactive: charattr!("gray,w"),
            over_selection: charattr!("silver,w"),
            normal: charattr!("y"),
            selected: charattr!("?,black"),
            icon: charattr!("white"),
        },
        header: HeaderTheme {
            text: controlattr!("black,silver", "black,silver", "black,white", "gray", "black,silver"),
            hotkey: controlattr!(
                "w,silver,flags: Underline",
                "w,silver,flags: Underline",
                "w,silver,flags: Underline",
                "gray",
                "w,silver,flags: Underline"
            ),
            symbol: controlattr!("black,silver", "black,silver", "black,white", "gray", "black,silver"),
        },
        toggle_button: ToggleButtonTheme {
            selected: controlattr!("black", "black,silver", "black,w", "gray", "w,black"),
            unselected: controlattr!("silver", "silver,black", "black,w", "gray", "w,black"),
        },
        markdown: MarkdownTheme {
            text: charattr!("black"),
            bold: charattr!("black, flags: Bold"),
            italic: charattr!("black, flags: Italic"),
            link: charattr!("white, gray, flags: Underline"),
            code: charattr!("red, black"),
            code_block: charattr!("red, black"),
            h1: charattr!("darkred, gray"),
            h2: charattr!("darkred, gray"),
            h3: charattr!("darkred, gray"),
            ordered_list: charattr!("black"),
            unordered_list: charattr!("black"),
            table: charattr!("black"),
            table_header: charattr!("black, flags: Bold"),
        },
        progressbar: ProgressBarTheme {
            background: Color::Black,
            progress: Color::Gray,
            text: Color::White,
        },
        hyperlink: controlattr!("aqua,flags:Underline", "w,flags:Underline", "y,flags:Underline", "gray", "black,white,flags:Underline"),
        slider: SliderTheme {
            before_line: charattr!("silver"),
            after_line: charattr!("black"),
            marker: controlattr!("silver", "w", "w", "black", "w"),
            marker_border: controlattr!("silver", "w", "w", "black", "w"),
            cap: charattr!("silver"),
        },
        chart: ChartTheme {
            background: charattr!("silver,black"),
            axis: charattr!("white,black"),
            label: charattr!("silver,black"),
            grid: charattr!("gray,black"),
            bar: [charattr!("white,black"), charattr!("yellow,black"), charattr!("gray,black"), charattr!("silver,black")],
            inactive: charattr!("gray,black"),
            selection_border: charattr!("yellow,black"),
            hover: charattr!("black,white"),
        },
    }
}
