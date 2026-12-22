use flat_string::FlatString;

use crate::prelude::*;
use crate::system::Handle;

use super::Item;
use super::ListItem;
use super::TreeDataManager;

struct TestData {
    text: String,
}
impl TestData {
    pub fn new(text: &str) -> Self {
        Self { text: text.to_string() }
    }
    pub fn value(&self) -> &str {
        &self.text
    }
}
impl ListItem for TestData {
    fn render_method(&'_ self, column_index: u16) -> Option<super::RenderMethod<'_>> {
        match column_index {
            0 => Some(super::RenderMethod::Text(self.text.as_str())),
            _ => None,
        }
    }

    fn columns_count() -> u16 {
        1
    }
    fn column(_: u16) -> crate::prelude::Column {
        crate::prelude::Column::new("", 50, crate::prelude::TextAlignment::Left)
    }
        
    fn matches(&self, text: &str) -> bool {
        self.text.contains(text)
    }
    
}

#[derive(ListItem)]
struct Course {
    #[Column(name = "&Name", width = 30)]
    name: String,
    #[Column(name = "&Relevance", width = 15)]
    relevance: u32,
    #[Column(name = "&Credits", width = 15)]
    credits: u32,
}
impl Course {
    fn new(name: &str, relevance: u32, credits: u32) -> Self {
        Self {
            name: name.to_string(),
            relevance,
            credits,
        }
    }
    fn populate_with_courses(tv: &mut TreeView<Course>) {
        tv.add(Course::new("John", 20, 10));
        let h2 = tv.add(Course::new("Alice", 21, 11));
        let h2_2 = tv.add_to_parent(Course::new("Math", 1, 9), h2);
        tv.add_to_parent(Course::new("Advance Calculus", 2, 8), h2_2);
        tv.add_to_parent(Course::new("Geometry", 1, 6), h2_2);
        tv.add_to_parent(Course::new("Logic", 3, 9), h2_2);

        let h3 = tv.add_to_parent(Course::new("English", 2, 7), h2);
        let h3_1 = tv.add_to_parent(Course::new("Grammar", 1, 8), h3);
        tv.add_to_parent(Course::new("Syntax", 1, 9), h3_1);
        tv.add_to_parent(Course::new("Semantics", 2, 8), h3_1);
        tv.add_to_parent(Course::new("Literature", 2, 9), h3);
        let h3_3 = tv.add_to_parent(Course::new("Poetry", 3, 10), h3);
        let h4_3 = tv.add_to_parent(Course::new("Haiku", 1, 10), h3_3);
        tv.add_to_parent(Course::new("v1", 2, 9), h4_3);
        tv.add_to_parent(Course::new("v2", 3, 5), h4_3);

        tv.add_to_parent(Course::new("Sonnet", 2, 9), h3_3);

        let h2_3 = tv.add_to_parent(Course::new("AI", 1, 10), h2);
        tv.add_to_parent(Course::new("Neural Networks", 2, 8), h2_3);
        tv.add_to_parent(Course::new("Deep Learning", 3, 9), h2_3);

        tv.add(Course::new("Bob", 22, 12));
    }
    fn populate_with_courses_batch(tv: &mut TreeView<Course>) {
        tv.add_batch(|tv| {
            Course::populate_with_courses(tv);
        });
    }
    fn populate_with_icons(tv: &mut TreeView<Course>) {
        let h_math = tv.add_item(Item::new(Course::new("Math", 20, 10), false, None, ['M', 'M']));
        let h_geom = tv.add_item_to_parent(Item::new(Course::new("Geometry", 2, 5), false, None, ['G', 'G']), h_math);
        tv.add_item_to_parent(Item::new(Course::new("1-0-1", 4, 3), false, None, ['1', '1']), h_geom);
        tv.add_item_to_parent(Item::new(Course::new("2-0-2", 8, 2), false, None, ['2', '2']), h_geom);
        let h_calculus = tv.add_item_to_parent(Item::new(Course::new("Calculus", 4, 3), false, None, ['C', 'C']), h_math);
        tv.add_item_to_parent(Item::new(Course::new("Simple", 4, 3), false, None, ['S', 'S']), h_calculus);
        let h_adv = tv.add_item_to_parent(Item::new(Course::new("Advanced", 8, 2), false, None, ['A', 'A']), h_calculus);
        tv.add_item_to_parent(Item::new(Course::new("1-0-1", 4, 3), false, None, ['1', '1']), h_adv);
        tv.add_item_to_parent(Item::new(Course::new("2-0-2", 8, 2), false, None, ['2', '2']), h_adv);
        let h_logic = tv.add_item_to_parent(Item::new(Course::new("Logic", 4, 3), false, None, ['L', 'L']), h_math);
        tv.add_item_to_parent(Item::new(Course::new("Boolean", 8, 8), false, None, ['B', 'B']), h_logic);
        tv.add_item_to_parent(Item::new(Course::new("Prop", 8, 8), false, None, ['P', 'P']), h_logic);
    }
}

#[test]
fn check_tree_manager_test_root() {
    let mut tm = TreeDataManager::<TestData>::with_capacity(10);
    assert!(tm.roots().is_empty());
    let h1 = tm.add(Item::from(TestData::new("Item 1")), Handle::None);
    let h2 = tm.add(Item::from(TestData::new("Item 2")), Handle::None);
    assert_eq!(tm.roots().len(), 2);
    assert_eq!(tm.roots()[0], h1);
    assert_eq!(tm.roots()[1], h2);
    assert_eq!(tm.get(h1).unwrap().value().value(), "Item 1");
    assert_eq!(tm.get(h2).unwrap().value().value(), "Item 2");
    tm.delete(h1);
    assert_eq!(tm.roots().len(), 1);
    assert_eq!(tm.roots()[0], h2);
    tm.delete(h2);
    assert!(tm.roots().is_empty());
}

#[test]
fn check_tree_manager_chldren() {
    let mut tm = TreeDataManager::<TestData>::with_capacity(10);
    assert!(tm.roots().is_empty());
    let h1 = tm.add(Item::from(TestData::new("1")), Handle::None);
    let h2 = tm.add(Item::from(TestData::new("2")), Handle::None);
    assert_eq!(tm.roots().len(), 2);
    assert_eq!(tm.roots()[0], h1);
    assert_eq!(tm.roots()[1], h2);
    for i in 0..10 {
        tm.add(Item::from(TestData::new(&format!("1.{i}"))), h1);
    }
    for i in 0..20 {
        tm.add(Item::from(TestData::new(&format!("2.{i}"))), h2);
    }
    assert_eq!(tm.free_list().len(), 0);
    for (i, h) in tm.get(h1).unwrap().children.iter().enumerate() {
        assert_eq!(tm.get(*h).unwrap().value().value(), &format!("1.{i}"));
    }
    for (i, h) in tm.get(h2).unwrap().children.iter().enumerate() {
        assert_eq!(tm.get(*h).unwrap().value().value(), &format!("2.{i}"));
    }
    assert_eq!(tm.get(h1).unwrap().children.len(), 10);
    assert_eq!(tm.get(h2).unwrap().children.len(), 20);

    tm.delete_children(h1);
    assert_eq!(tm.free_list().len(), 10);
    assert_eq!(tm.get(h1).unwrap().children.len(), 0);
    tm.delete(h2);
    assert_eq!(tm.free_list().len(), 31);
    assert_eq!(tm.roots().len(), 1);
    assert_eq!(tm.roots()[0], h1);
}

#[test]
fn check_tree_manager_delete_middle_child() {
    let mut tm = TreeDataManager::<TestData>::with_capacity(10);
    assert!(tm.roots().is_empty());
    let h1 = tm.add(Item::from(TestData::new("1")), Handle::None);
    let h2 = tm.add(Item::from(TestData::new("2")), Handle::None);
    let h3 = tm.add(Item::from(TestData::new("3")), Handle::None);
    assert_eq!(tm.roots().len(), 3);
    assert_eq!(tm.roots()[0], h1);
    assert_eq!(tm.roots()[1], h2);
    assert_eq!(tm.roots()[2], h3);

    tm.delete(h2);
    assert_eq!(tm.roots().len(), 2);
    assert_eq!(tm.roots()[0], h1);
    assert_eq!(tm.roots()[1], h3);

    assert_eq!(tm.free_list().len(), 1);
}

#[test]
fn check_init() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state ')
        Screen.Assert(0x754C65468149AA5)  
        Keyboard.Press(Ctrl+Right)
        Keyboard.Press(Right,6)    
        Screen.Paint('2. Name column increase by 6 characters')
        Screen.Assert(0x4D937071C0592AFF)  
        Keyboard.Press(Down,10)
        Screen.Paint('3. Cursors on: Literature')
        Screen.Assert(0xEBF7B023783A3585)  
    ";
    App::new().size(Size::new(60, 25)).debug_script(script).window(|| {
        let mut w = window!("Test,d:f,flags: Sizeable");
        let mut tv = TreeView::new(layout!("d:f"), treeview::Flags::ScrollBars | treeview::Flags::SearchBar);
        Course::populate_with_courses(&mut tv);
        w.add(tv);
        w
    }).run().unwrap();
}

#[test]
fn check_init_with_macro() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state ')
        Screen.Assert(0x754C65468149AA5)  
        Keyboard.Press(Ctrl+Right)
        Keyboard.Press(Right,6)    
        Screen.Paint('2. Name column increase by 6 characters')
        Screen.Assert(0x4D937071C0592AFF)  
        Keyboard.Press(Down,10)
        Screen.Paint('3. Cursors on: Literature')
        Screen.Assert(0xEBF7B023783A3585)  
    ";
    App::new().size(Size::new(60, 25)).debug_script(script).window(|| {
        let mut w = window!("Test,d:f,flags: Sizeable");
        let mut tv = treeview!("type:Course,d:f,flags: ScrollBars+SearchBar");
        Course::populate_with_courses(&mut tv);
        w.add(tv);
        w
    }).run().unwrap();
}

#[test]
fn check_key_movement_left_right() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')
        Screen.Assert(0x461AC404AD7793D0) 
        Keyboard.Press(Right,3) 
        Screen.Paint('2. Scroll to right (+3 position)')
        Screen.Assert(0x54D5076D51FBEB36) 
        Keyboard.Press(Right,10)
        Screen.Paint('3. Scroll to right (+10 position)')
        Screen.Assert(0x90A1F3104F8A79EB) 
        Keyboard.Press(Right,100)
        Screen.Paint('4. Scroll to max right')
        Screen.Assert(0x7A388F4BD11BAFA2) 
        Keyboard.Press(Left,10)
        Screen.Paint('5. Scroll to left (-10 positions)')
        Screen.Assert(0x96B04C8EA9FDCB3B) 
        Keyboard.Press(Left,100)
        Screen.Paint('6. Scroll to initial state')
        Screen.Assert(0x461AC404AD7793D0) 
    ";
    App::new().size(Size::new(40, 12)).debug_script(script).window(|| {
        let mut w = window!("Test,d:f,flags: Sizeable");
        let mut tv = TreeView::new(layout!("d:f"), treeview::Flags::ScrollBars | treeview::Flags::SearchBar);
        Course::populate_with_courses(&mut tv);
        w.add(tv);
        w
    }).run().unwrap();
}

#[test]
fn check_key_movement_up_down() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state ')
        Screen.Assert(0xB43934B962A84918) 
        Keyboard.Press(Down,3) 
        Screen.Paint('2. Focus on Advance Calculus')
        Screen.Assert(0x84D046006246A1DB) 
        Keyboard.Press(Down,2)
        Screen.Paint('3. Focus on Logic')
        Screen.Assert(0xAB83685BE65F2050) 
        Keyboard.Press(Down)
        Screen.Paint('4. Focus on English')
        Screen.Assert(0x4C56B11AB66903F7) 
        Keyboard.Press(Down,3)
        Screen.Paint('5. Focus on Semantic')
        Screen.Assert(0x85CDF875454B8881) 
        Keyboard.Press(Down,300)
        Screen.Paint('6. Last element: Focus on Bob')
        Screen.Assert(0xC27C2E646E71DB79) 
        Keyboard.Press(Up,2)
        Screen.Paint('7. Focus on Neural Network')
        Screen.Assert(0xE0578657B45848C1) 
        Keyboard.Press(Up,4)
        Screen.Paint('8. Focus on v2, last view element is Bob')
        Screen.Assert(0x4ABAE32EA5027079) 
        Keyboard.Press(Up,400)
        Screen.Paint('9.Back to initial state')
        Screen.Assert(0xB43934B962A84918) 
    ";
    App::new().size(Size::new(40, 10)).debug_script(script).window(|| {
        let mut w = window!("Test,d:f,flags: Sizeable");
        let mut tv = TreeView::new(layout!("d:f"), treeview::Flags::ScrollBars | treeview::Flags::SearchBar);
        Course::populate_with_courses(&mut tv);
        w.add(tv);
        w
    }).run().unwrap();
}

#[test]
fn check_key_movement_pageup_pagedown() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state ')
        Screen.Assert(0xB43934B962A84918) 
        Keyboard.Press(PageDown)
        Screen.Paint('2. Focus on Grammar')
        Screen.Assert(0x4677CEAFEDD4405D) 
        Keyboard.Press(PageDown)
        Screen.Paint('3. Focus on v2')
        Screen.Assert(0x6A918816F85C4198) 
        Keyboard.Press(PageDown)
        Screen.Paint('4. Focus on Bob')
        Screen.Assert(0xC27C2E646E71DB79) 
        Keyboard.Press(PageDown)
        Screen.Paint('5. Focus remains on Bob')
        Screen.Assert(0xC27C2E646E71DB79) 
        Keyboard.Press(PageUp)
        Screen.Paint('6. Focus on Haiku')
        Screen.Assert(0xBB62323FB39A99A7) 
        Keyboard.Press(PageUp)
        Screen.Paint('7. Focus on Logic')
        Screen.Assert(0xB46529F8F791A898) 
        Keyboard.Press(PageUp)
        Screen.Paint('8. Back to initial state')
        Screen.Assert(0xB43934B962A84918) 
        Keyboard.Press(End)
        Screen.Paint('9. Focus on BOB (last state)')
        Screen.Assert(0xC27C2E646E71DB79) 
        Keyboard.Press(Home)
        Screen.Paint('10. Back to initial state')
        Screen.Assert(0xB43934B962A84918) 
    ";
    App::new().size(Size::new(40, 10)).debug_script(script).window(|| {
        let mut w = window!("Test,d:f,flags: Sizeable");
        let mut tv = TreeView::new(layout!("d:f"), treeview::Flags::ScrollBars | treeview::Flags::SearchBar);
        Course::populate_with_courses(&mut tv);
        w.add(tv);
        w
    }).run().unwrap();
}

#[test]
fn check_key_movement_scroll_up_down() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state ')
        Screen.Assert(0xB43934B962A84918) 
        Keyboard.Press(Ctrl+Alt+Down)
        Screen.Paint('2. Scroll starts with Alice')
        Screen.Assert(0x369BEDE4869DDF36) 
        Keyboard.Press(Ctrl+Alt+Down,5)
        Screen.Paint('3. Scroll starts with English')
        Screen.Assert(0x34D177D1FF0AD4CA) 
        Keyboard.Press(Down)
        Screen.Paint('4. Scroll starts with Alice, focus on Alice')
        Screen.Assert(0xAA3869BE66A2218E) 
        Keyboard.Press(Ctrl+Alt+Down,7)
        Screen.Paint('5. Scroll starts with Syntax')
        Screen.Assert(0x8D4E28A201B257DF) 
        Keyboard.Press(Ctrl+Alt+Down,100)
        Screen.Paint('6. Scroll starts with v1, last visible item is Bob')
        Screen.Assert(0x8989B7D7CEA6D066) 
        Keyboard.Press(Ctrl+Alt+Up,10)
        Screen.Paint('7. Scroll starts with Advance Calculus')
        Screen.Assert(0x3CBDDECEEEA2BEF6) 
        Keyboard.Press(Ctrl+Alt+Up)
        Screen.Paint('8. Scroll starts with Math')
        Screen.Assert(0x6110677A6E4D7487) 
        Keyboard.Press(Ctrl+Alt+Up,10)
        Screen.Paint('9. Scroll starts with John, Selected item is Alice')
        Screen.Assert(0xA3A7B2F7F66BA9AC) 
    ";
    App::new().size(Size::new(40, 10)).debug_script(script).window(|| {
        let mut w = window!("Test,d:f,flags: Sizeable");
        let mut tv = TreeView::new(layout!("d:f"), treeview::Flags::ScrollBars | treeview::Flags::SearchBar);
        Course::populate_with_courses(&mut tv);
        w.add(tv);
        w
    }).run().unwrap();
}

#[test]
fn check_column_sort() {
    let script = "
        { screen.visible = false }
        Keyboard.Press(Down,3)
        Screen.Paint('1. Initial state (focus on Advance Calculus)')
        Screen.Assert(0xEB97DB5992DF3F85) 
        Keyboard.Press(Ctrl+N)
        Screen.Paint('2. Sort by name (ascendent)')
        Screen.Assert(0x35EDBA55B7A7C9CB) 
        Keyboard.Press(Ctrl+N)
        Screen.Paint('3. Sort by name (descendent)')
        Screen.Assert(0xE3C543AB79E3E38C) 
        Keyboard.Press(Ctrl+R)
        Screen.Paint('4. Sort by relevance (ascendent)')
        Screen.Assert(0xE86218F3A4195C13) 
        Keyboard.Press(Ctrl+R)
        Screen.Paint('5. Sort by relevance (descendent)')
        Screen.Assert(0xDEBE625515EF7278) 
    ";
    App::new().size(Size::new(60, 25)).debug_script(script).window(|| {
        let mut w = window!("Test,d:f,flags: Sizeable");
        let mut tv = TreeView::new(layout!("d:f"), treeview::Flags::ScrollBars | treeview::Flags::SearchBar);
        Course::populate_with_courses(&mut tv);
        w.add(tv);
        w
    }).run().unwrap();
}

#[test]
fn check_column_sort_by_mouse() {
    let script = "
        { screen.visible = false }
        Keyboard.Press(Down,3)
        Screen.Paint('1. Initial state (focus on Advance Calculus)')
        Screen.Assert(0xEB97DB5992DF3F85) 
        Mouse.Click(10,1,left)
        Screen.Paint('2. Sort by name (ascendent)')
        Screen.Assert(0x58B4BE1D9E03E25F) 
        Mouse.Click(10,1,left)
        Screen.Paint('3. Sort by name (descendent)')
        Screen.Assert(0xC4F3642B25FBC9F8) 
        Mouse.Click(40,1,left)
        Screen.Paint('4. Sort by relevance (ascendent)')
        Screen.Assert(0x3E3BBCEC77D1EA72) 
        Mouse.Click(40,1,left)
        Screen.Paint('5. Sort by relevance (descendent)')
        Screen.Assert(0xCB769FD963C7F0DD) 
    ";
    App::new().size(Size::new(60, 25)).debug_script(script).window(|| {
        let mut w = window!("Test,d:f,flags: Sizeable");
        let mut tv = TreeView::new(layout!("d:f"), treeview::Flags::ScrollBars | treeview::Flags::SearchBar);
        Course::populate_with_courses_batch(&mut tv);
        w.add(tv);
        w
    }).run().unwrap();
}

#[test]
fn check_key_movement_up_down_without_header() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state ')
        Screen.Assert(0xDF48D35D7AEBD3B6) 
        Keyboard.Press(Down,3) 
        Screen.Paint('2. Focus on Advance Calculus')
        Screen.Assert(0x3725D55464171ADD) 
        Keyboard.Press(Down,2)
        Screen.Paint('3. Focus on Logic')
        Screen.Assert(0x7684D00A6F3535A6) 
        Keyboard.Press(Down)
        Screen.Paint('4. Focus on English')
        Screen.Assert(0x79BF7AF04C1EEDC9) 
        Keyboard.Press(Down,3)
        Screen.Paint('5. Focus on Semantic')
        Screen.Assert(0x238E1F8AA368BB82) 
        Keyboard.Press(Down,300)
        Screen.Paint('6. Last element: Focus on Bob')
        Screen.Assert(0xE3FEA7288EC382B6) 
        Keyboard.Press(Up,2)
        Screen.Paint('7. Focus on Neural Network')
        Screen.Assert(0x3BCC08D73E174E8E) 
        Keyboard.Press(Up,4)
        Screen.Paint('8. Focus on v1, last view element is Bob')
        Screen.Assert(0x75A257EB67E95A0E) 
        Keyboard.Press(Up,400)
        Screen.Paint('9.Back to initial state')
        Screen.Assert(0xDF48D35D7AEBD3B6) 
    ";
    App::new().size(Size::new(40, 10)).debug_script(script).window(|| {
        let mut w = window!("Test,d:f,flags: Sizeable");
        let mut tv = TreeView::new(layout!("d:f"), treeview::Flags::ScrollBars | treeview::Flags::HideHeader);
        Course::populate_with_courses(&mut tv);
        w.add(tv);
        w
    }).run().unwrap();
}

#[test]
fn check_key_mouse_does_not_work_on_columns_on_hide_header_flag() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state ')
        Screen.Assert(0xDF48D35D7AEBD3B6) 
        Keyboard.Press(Down,3) 
        Screen.Paint('2. Focus on Advance Calculus')
        Screen.Assert(0x3725D55464171ADD) 
        Mouse.Move(5,1)
        Screen.Paint('3. Nothing changes')
        Screen.Assert(0x3725D55464171ADD) 
        Mouse.Click(5,1,left)
        Screen.Paint('4. John is selected (NO sort by name happens)')
        Screen.Assert(0xDF48D35D7AEBD3B6) 
    ";
    App::new().size(Size::new(40, 10)).debug_script(script).window(|| {
        let mut w = window!("Test,d:f,flags: Sizeable");
        let mut tv = TreeView::new(layout!("d:f"), treeview::Flags::ScrollBars | treeview::Flags::HideHeader);
        Course::populate_with_courses(&mut tv);
        w.add(tv);
        w
    }).run().unwrap();
}

#[test]
fn check_hover_over_fold_button() {
    let script = "
        { screen.visible = false }
        Keyboard.Press(Down,3)
        Screen.Paint('1. Initial state (focus on Advance Calculus)')
        Screen.Assert(0x7265C73AC95890D9) 
        Mouse.Move(2,3)
        Screen.Paint('2. Hover over Alice [-] button')
        Screen.Assert(0x21DB0D48AF84A8FF) 
        Mouse.Move(14,9)
        Screen.Paint('3. Hover over Grammer [-] button')
        Screen.Assert(0xDB9B92DC20777933) 
        Keyboard.Press(Right,10)
        Screen.Paint('4. Change scroll X (nothing should be hovered)')
        Screen.Assert(0x351C7A95B324BD1C) 
        Keyboard.Press(Ctrl+Alt+Down,4)
        Screen.Paint('5. Change scroll Y (nothing should be hovered)')
        Screen.Assert(0x7120D733E0AACA30) 
        Mouse.Move(16,10)
        Screen.Paint('6. Hover over Grammer [-] Haiku')
        Screen.Assert(0x5891B0DD550D20CA) 
        Mouse.Move(4,4)
        Screen.Paint('7. Hover over Grammer [-] English')
        Screen.Assert(0x75A6E85CF8407EAE) 
    ";
    App::new().size(Size::new(60, 15)).debug_script(script).window(|| {
        let mut w = window!("Test,d:f,flags: Sizeable");
        let mut tv = TreeView::new(layout!("d:f"), treeview::Flags::ScrollBars | treeview::Flags::SearchBar);
        Course::populate_with_courses_batch(&mut tv);
        w.add(tv);
        w
    }).run().unwrap();
}

#[test]
fn check_fold_button_with_mouse() {
    let script = "
        { screen.visible = false }
        Keyboard.Press(Down,3)
        Screen.Paint('1. Initial state (focus on Advance Calculus)')
        Screen.Assert(0x7265C73AC95890D9) 
        Mouse.Move(2,3)
        Screen.Paint('2. Hover over Alice [-] button')
        Screen.Assert(0x21DB0D48AF84A8FF) 
        Mouse.Click(2,3,left)
        Screen.Paint('3. Alice is collapsed [+]')
        Screen.Assert(0x30313469FD320C65) 
        Mouse.Click(2,3,left)
        Screen.Paint('4. Alice is expanded [-]')
        Screen.Assert(0x9B48A3C26FEC3EDA) 
        Mouse.Click(14,9,left)
        Screen.Paint('5. Grammar is collapse [+]')
        Screen.Assert(0x508A56E0D23C18F6) 
        Mouse.Click(2,3,left)
        Screen.Paint('6. Alice is collapsed [+]')
        Screen.Assert(0x30313469FD320C65) 
        Mouse.Click(2,3,left)
        Screen.Paint('7. Alice is expanded [-] (and grammer is collapsed)')
        Screen.Assert(0x48543562D4D9E092) 
        Keyboard.Press(Right,15)
        Screen.Paint('8. Scroll right characters to the right')
        Screen.Assert(0x5EFDABDA00591910) 
        Mouse.Click(4,8,left)
        Screen.Paint('9. English is collapsed [+]')
        Screen.Assert(0x2BF6024818A131A7) 
    ";
    App::new().size(Size::new(60, 15)).debug_script(script).window(|| {
        let mut w = window!("Test,d:f,flags: Sizeable");
        let mut tv = TreeView::new(layout!("d:f"), treeview::Flags::ScrollBars | treeview::Flags::SearchBar);
        Course::populate_with_courses_batch(&mut tv);
        w.add(tv);
        w
    }).run().unwrap();
}

#[test]
fn check_fold_using_space() {
    let script = "
        { screen.visible = false }
        Keyboard.Press(Down,2)
        Screen.Paint('1. Initial state (focus on Math)')
        Screen.Assert(0x2D9B66CBE781DDFE) 
        Keyboard.Press(Space)
        Screen.Paint('2. Math is collapsed [+]')
        Screen.Assert(0x4C84D0C161FAA53E) 
        Keyboard.Press(Space)
        Screen.Paint('3. Math is expanded [+]')
        Screen.Assert(0x2D9B66CBE781DDFE) 
        Keyboard.Press(Down,5)
        Keyboard.Press(Space)
        Screen.Paint('4. Grammar is now collapsed [+]')
        Screen.Assert(0x250802DA587A60A1) 
        Keyboard.Press(Up)
        Keyboard.Press(Space)
        Screen.Paint('5. Englosh is now collapsed [+]')
        Screen.Assert(0x408F23B73C4E37C6) 
    ";
    App::new().size(Size::new(60, 15)).debug_script(script).window(|| {
        let mut w = window!("Test,d:f,flags: Sizeable");
        let mut tv = TreeView::new(layout!("d:f"), treeview::Flags::ScrollBars | treeview::Flags::SearchBar);
        Course::populate_with_courses_batch(&mut tv);
        w.add(tv);
        w
    }).run().unwrap();
}

#[test]
fn check_inactive() {
    let script = "
        { screen.visible = false }
        Keyboard.Press(Down,3)
        Screen.Paint('1. Initial state (no focus because it is inactive)')
        Screen.Assert(0x674C02FC96FC3BC9) 
    ";
    App::new().size(Size::new(60, 15)).debug_script(script).window(|| {
        let mut w = window!("Test,d:f,flags: Sizeable");
        let mut tv = TreeView::new(layout!("d:f"), treeview::Flags::ScrollBars | treeview::Flags::NoSelection);
        tv.set_enabled(false);
        Course::populate_with_courses_batch(&mut tv);
        w.add(tv);
        w
    }).run().unwrap();
}

#[test]
fn check_filter() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')
        Screen.Assert(0xF4F13809AFE2629) 
        Keyboard.TypeText('ai')
        Screen.Paint('2. filter based on <ai> text - cursor on Haiku')
        Screen.Assert(0x6D6BDBD3081248C1) 
        Keyboard.Press(Enter)
        Screen.Paint('3. Move to next item with <ai> -> AI')
        Screen.Assert(0xE19B5FD646D31CCA) 
        Keyboard.Press(Enter)
        Screen.Paint('4. Back on Haiku')
        Screen.Assert(0x6D6BDBD3081248C1) 
        Mouse.Click(10,13,left)
        Screen.Paint('5. Click outside the list (nothing happens)')
        Screen.Assert(0x6D6BDBD3081248C1) 
    ";
    App::new().size(Size::new(60, 15)).debug_script(script).window(|| {
        let mut w = window!("Test,d:f,flags: Sizeable");
        let mut tv = TreeView::new(layout!("d:f"), treeview::Flags::ScrollBars | treeview::Flags::SearchBar);
        Course::populate_with_courses_batch(&mut tv);
        w.add(tv);
        w
    }).run().unwrap();
}

#[test]
fn check_column_resize() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')
        Screen.Assert(0x754C65468149AA5) 
        Keyboard.Press(Ctrl+Right)
        Screen.Paint('2. First resize column selected')
        Screen.Assert(0x15A3000A16F00EAF) 
        Keyboard.Press(Left,10)
        Screen.Paint('3. Minimize first column by 10 characters')
        Screen.Assert(0x9DE0D61EB6DDDB47) 
        Keyboard.Press(Ctrl+Right)
        Screen.Paint('4. Seconds resize column selected')
        Screen.Assert(0xB4DC3AF051686A8F) 
        Keyboard.Press(Right,10)
        Screen.Paint('5. Increase seconds column by 10 characters')
        Screen.Assert(0x32AB02708F5CE014) 
        Mouse.DoubleClick(21,1,left)
        Screen.Paint('6. Autoresze column 1')
        Screen.Assert(0x8C7B09FCFA339E6E) 
        Keyboard.Press(Escape)
        Keyboard.Press(Right,100)
        Screen.Paint('7. Scroll to last column')
        Screen.Assert(0x4FC46C5F91982D49) 
        Mouse.DoubleClick(58,1,left)
        Screen.Paint('8. Autoresze column 3')
        Screen.Assert(0x9BF79D529343665A) 
    ";
    App::new().size(Size::new(60, 25)).debug_script(script).window(|| {
        let mut w = window!("Test,d:f,flags: Sizeable");
        let mut tv = TreeView::new(layout!("d:f"), treeview::Flags::ScrollBars | treeview::Flags::SearchBar);
        Course::populate_with_courses_batch(&mut tv);
        w.add(tv);
        w
    }).run().unwrap();
}

#[test]
fn check_mouse_wheel() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')
        Screen.Assert(0xC0FE26FDDDC694DF) 
        Mouse.Scroll(20,5,down,1)
        Screen.Paint('2. Scroll starst with Alice')
        Screen.Assert(0xB3B90D215AD057EF) 
        Mouse.Scroll(20,5,right,10)
        Screen.Paint('3. Scroll on right')
        Screen.Assert(0xAE208272BB8A18D8) 
        Mouse.Scroll(20,5,down,4)
        Screen.Paint('4. Scroll starts with Logic')
        Screen.Assert(0x734C6A359873E7A9) 
        Mouse.Scroll(20,5,left,2)
        Screen.Paint('5. Scroll to left 5 positions')
        Screen.Assert(0x79B339256DF9AC29) 
        Mouse.Scroll(20,5,up,2)
        Screen.Paint('6. Scroll is not on Advance Calculus')
        Screen.Assert(0x5D9406DE9A1F664E) 
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(|| {
        let mut w = window!("Test,d:f,flags: Sizeable");
        let mut tv = TreeView::new(layout!("d:f"), treeview::Flags::ScrollBars | treeview::Flags::SearchBar);
        Course::populate_with_courses_batch(&mut tv);
        w.add(tv);
        w
    }).run().unwrap();
}

#[test]
fn check_small_icons() {
    let script = "
        { screen.visible = false }
        Mouse.Drag(31,1,40,1)
        Screen.Paint('1. Initial state')
        Screen.Assert(0x463764FFB7A47293) 
        Mouse.Click(19,8,left)
        Screen.Paint('2. Advanced is folded [+]')
        Screen.Assert(0x4CDB8F4C685DFC7C) 
    ";
    App::new().size(Size::new(60, 20)).debug_script(script).window(|| {
        let mut w = window!("Test,d:f,flags: Sizeable");
        let mut tv = TreeView::new(layout!("d:f"), treeview::Flags::ScrollBars | treeview::Flags::SmallIcons);
        Course::populate_with_icons(&mut tv);
        w.add(tv);
        w
    }).run().unwrap();
}

#[test]
fn check_larger_icons() {
    let script = "
        { screen.visible = false }
        Mouse.Drag(31,1,40,1)
        Screen.Paint('1. Initial state')
        Screen.Assert(0xED408410B85B1EE1) 
        Mouse.Click(21,8,left)
        Screen.Paint('2. Advanced is folded [+]')
        Screen.Assert(0x25A50B0D5E4C7061) 
    ";
    App::new().size(Size::new(60, 20)).debug_script(script).window(|| {
        let mut w = window!("Test,d:f,flags: Sizeable");
        let mut tv = TreeView::new(layout!("d:f"), treeview::Flags::ScrollBars | treeview::Flags::LargeIcons);
        Course::populate_with_icons(&mut tv);
        w.add(tv);
        w
    }).run().unwrap();
}

#[test]
fn check_change_item_event() {
    #[Window(events = TreeViewEvents<Course>, internal: true)]
    struct MyWin {}
    impl MyWin {
        fn new() -> Self {
            let mut w = MyWin {
                base: window!("Test,d:f,flags: Sizeable"),
            };
            let mut tv = TreeView::new(layout!("d:f"), treeview::Flags::None);
            Course::populate_with_icons(&mut tv);
            w.add(tv);
            w
        }
    }
    impl TreeViewEvents<Course> for MyWin {
        fn on_current_item_changed(&mut self, handle: Handle<TreeView<Course>>, item_handle: Handle<treeview::Item<Course>>) -> EventProcessStatus {
            if let Some(tv) = self.control(handle) {
                if let Some(item) = tv.item(item_handle) {
                    let s: FlatString<32> = FlatString::from_str(item.value().name.as_str());
                    self.set_title(&s);
                }
            }
            EventProcessStatus::Processed
        }
    }
    let script = "
        { screen.visible = false }
        Mouse.Drag(31,1,40,1)
        Screen.Paint('1. Initial state')
        Screen.Assert(0x9797BA2144E8815E) 
        Keyboard.Press(Down)
        Screen.Paint('2. Focus on Geometry, windows title: Geometry ')
        Screen.Assert(0xD5A2BDB1F85A1FE2) 
        Keyboard.Press(End)
        Screen.Paint('3. Focus on Prop, windows title: Prop ')
        Screen.Assert(0x988BC5D85727D801) 
        Mouse.Click(30,8,left)
        Screen.Paint('4. Focus on Advanced, windows title: Advanced ')
        Screen.Assert(0xEFD5EED5912A30EA) 
        Mouse.Click(30,8,left)
        Screen.Paint('5. Nothing changes')
        Screen.Assert(0xEFD5EED5912A30EA) 
    ";
    App::new().size(Size::new(60, 20)).debug_script(script).window(MyWin::new).run().unwrap();
}

#[test]
fn check_change_item_event_change() {
    #[Window(events = TreeViewEvents<Course>, internal: true)]
    struct MyWin {
        counter: u32,
    }
    impl MyWin {
        fn new() -> Self {
            let mut w = MyWin {
                base: window!("Test,d:f,flags: Sizeable"),
                counter: 0,
            };
            let mut tv = TreeView::new(layout!("d:f"), treeview::Flags::None);
            Course::populate_with_icons(&mut tv);
            w.add(tv);
            w
        }
    }
    impl TreeViewEvents<Course> for MyWin {
        fn on_current_item_changed(&mut self, handle: Handle<TreeView<Course>>, item_handle: Handle<treeview::Item<Course>>) -> EventProcessStatus {
            self.counter += 1;
            let c = self.counter;
            if let Some(tv) = self.control_mut(handle) {
                if let Some(item) = tv.item_mut(item_handle) {
                    item.value_mut().name.push_str(format!("{c},").as_str());
                }
            }
            EventProcessStatus::Processed
        }
    }
    let script = "
        { screen.visible = false }
        Mouse.Drag(31,1,40,1)
        Screen.Paint('1. Initial state')
        Screen.Assert(0x9797BA2144E8815E) 
        Keyboard.Press(Down)
        Screen.Paint('2. Focus on Geometry, new name: Geometry1,') ')
        Screen.Assert(0x65491C2002F10483) 
        Keyboard.Press(End)
        Screen.Paint('3. Focus on Prop, new name: Prop2,')
        Screen.Assert(0xA6D85A0961EC73A1) 
        Mouse.Click(30,8,left)
        Screen.Paint('4. Focus on Advanced, new name: Advanced3,')
        Screen.Assert(0x7E4D5CAFD1D987CE) 
        Mouse.Click(30,8,left)
        Screen.Paint('5. Nothing changes')
        Screen.Assert(0x7E4D5CAFD1D987CE) 
        Keyboard.Press(Up,5)
        Screen.Paint('6. Focus on Geometry, new name: Geometry1,8, and [Simple4,] [Calculus5,] [2-0-26,] [1-0-17,]')
        Screen.Assert(0xFB14BB51038A327A) 
    ";
    App::new().size(Size::new(60, 20)).debug_script(script).window(MyWin::new).run().unwrap();
}

#[test]
fn check_on_item_action_event() {
    #[Window(events = TreeViewEvents<Course>, internal: true)]
    struct MyWin {}
    impl MyWin {
        fn new() -> Self {
            let mut w = MyWin {
                base: window!("Test,d:f,flags: Sizeable"),
            };
            let mut tv = TreeView::new(layout!("d:f"), treeview::Flags::None);
            Course::populate_with_icons(&mut tv);
            w.add(tv);
            w
        }
    }
    impl TreeViewEvents<Course> for MyWin {
        fn on_item_action(&mut self, handle: Handle<TreeView<Course>>, item_handle: Handle<treeview::Item<Course>>) -> EventProcessStatus {
            if let Some(tv) = self.control(handle) {
                if let Some(item) = tv.item(item_handle) {
                    let s: FlatString<32> = FlatString::from_str(item.value().name.as_str());
                    self.set_title(&s);
                }
            }
            EventProcessStatus::Processed
        }
    }
    let script = "
        { screen.visible = false }
        Mouse.Drag(31,1,40,1)
        Screen.Paint('1. Initial state')
        Screen.Assert(0x9797BA2144E8815E) 
        Keyboard.Press(Down)
        Keyboard.Press(Enter)
        Screen.Paint('2. Focus on Geometry, windows title: Geometry ')
        Screen.Assert(0xD5A2BDB1F85A1FE2) 
        Keyboard.Press(End)
        Screen.Paint('3. Focus on Prop, windows title: Geometry ')
        Screen.Assert(0xF62E72ECDCF31E36) 
        Keyboard.Press(Enter)
        Screen.Paint('4. Focus on Prop, windows title: Prop ')
        Screen.Assert(0x988BC5D85727D801) 
        Mouse.DoubleClick(30,8,left)
        Screen.Paint('5. Focus on Advanced, windows title: Advanced ')
        Screen.Assert(0xEFD5EED5912A30EA) 
        Mouse.Click(30,6,left)
        Screen.Paint('6. Focus on Calculus, windows title: Advanced')
        Screen.Assert(0xBA98FC217CA536FE) 
    ";
    App::new().size(Size::new(60, 20)).debug_script(script).window(MyWin::new).run().unwrap();
}

#[test]
fn check_on_item_colapse_expanded() {
    #[Window(events = TreeViewEvents<Course>, internal: true)]
    struct MyWin {}
    impl MyWin {
        fn new() -> Self {
            let mut w = MyWin {
                base: window!("Test,d:f,flags: Sizeable"),
            };
            let mut tv = TreeView::new(layout!("d:f"), treeview::Flags::None);
            Course::populate_with_icons(&mut tv);
            w.add(tv);
            w
        }
    }
    impl TreeViewEvents<Course> for MyWin {
        fn on_item_collapsed(
            &mut self,
            handle: Handle<TreeView<Course>>,
            item_handle: Handle<treeview::Item<Course>>,
            _: bool,
        ) -> EventProcessStatus {
            if let Some(tv) = self.control(handle) {
                if let Some(item) = tv.item(item_handle) {
                    let s: FlatString<32> = FlatString::from_str(item.value().name.as_str());
                    self.set_title(format!("CLP: {}", s).as_str());
                }
            }
            EventProcessStatus::Processed
        }

        fn on_item_expanded(&mut self, handle: Handle<TreeView<Course>>, item_handle: Handle<treeview::Item<Course>>, _: bool) -> EventProcessStatus {
            if let Some(tv) = self.control(handle) {
                if let Some(item) = tv.item(item_handle) {
                    let s: FlatString<32> = FlatString::from_str(item.value().name.as_str());
                    self.set_title(format!("EXP: {}", s).as_str());
                }
            }
            EventProcessStatus::Processed
        }
    }
    let script = "
        { screen.visible = false }
        Mouse.Drag(31,1,40,1)
        Screen.Paint('1. Initial state')
        Screen.Assert(0x9797BA2144E8815E) 
        Keyboard.Press(Space)
        Screen.Paint('2. Math collapsed')
        Screen.Assert(0xED587153AFDDF179)         
        Keyboard.Press(Space)
        Screen.Paint('3. Math Expanded')
        Screen.Assert(0xAE04F8FC3C9970B0)   
        Mouse.Click(7,6,left)      
        Screen.Paint('4. Collapse Calculus')
        Screen.Assert(0xB22991CB13229E05)   
        Mouse.Click(7,6,left)      
        Screen.Paint('5. Expands Calculus')
        Screen.Assert(0xFFF9FB0BF9B3C7F5)   
    ";
    App::new().size(Size::new(60, 20)).debug_script(script).window(MyWin::new).run().unwrap();
}

#[test]
fn check_on_item_dynamic_colapse_expanded() {
    #[Window(events = TreeViewEvents<TestData>, internal: true)]
    struct MyWin {
        count: u32,
    }
    impl MyWin {
        fn new() -> Self {
            let mut w = MyWin {
                base: window!("Test,d:f,flags: Sizeable"),
                count: 0,
            };
            let mut tv = TreeView::new(layout!("d:f"), treeview::Flags::None);
            tv.add_item(treeview::Item::expandable(TestData::new("Root"), false));
            w.add(tv);
            w
        }
    }
    impl TreeViewEvents<TestData> for MyWin {
        fn on_item_collapsed(
            &mut self,
            handle: Handle<TreeView<TestData>>,
            item_handle: Handle<treeview::Item<TestData>>,
            _: bool,
        ) -> EventProcessStatus {
            if let Some(tv) = self.control_mut(handle) {
                tv.delete_item_children(item_handle);
            }
            EventProcessStatus::Processed
        }

        fn on_item_expanded(
            &mut self,
            handle: Handle<TreeView<TestData>>,
            item_handle: Handle<treeview::Item<TestData>>,
            _: bool,
        ) -> EventProcessStatus {
            let mut c = self.count;
            self.count += 3;
            if let Some(tv) = self.control_mut(handle) {
                for _ in 0..3 {
                    c += 1;
                    let item = treeview::Item::expandable(TestData::new(format!("Item {c}").as_str()), true);
                    tv.add_item_to_parent(item, item_handle);
                }
            }
            EventProcessStatus::Processed
        }
    }
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')
        Screen.Assert(0x1C291EE6B3316985)   
        Keyboard.Press(Space,2)
        Screen.Paint('2. Root has [1,2,3]')
        Screen.Assert(0xB8572D4F123DE46E)   
        Keyboard.Press(Down,2)
        Keyboard.Press(Space)
        Screen.Paint('3. Item 2 has [4,5,6]')
        Screen.Assert(0x1132F01163CD9041)   
        Keyboard.Press(Down,1)
        Keyboard.Press(Space)
        Screen.Paint('4. Item 4 has [7,8,9]')
        Screen.Assert(0x6E11F38A6C816AFE)   
        Keyboard.Press(Down,2)
        Keyboard.Press(Space)
        Screen.Paint('5. Item 8 has [10,11,12]')
        Screen.Assert(0xE2CB37B127653FAF)   
        Mouse.Click(8,4,left)
        Screen.Paint('6. Item 2 collapsed')
        Screen.Assert(0xEA5B053EC01EC531)   
        Mouse.Click(8,4,left)
        Screen.Paint('7. Item 2 expanded [13,14,15]')
        Screen.Assert(0x174C3A2DE2587A19)   
    ";
    App::new().size(Size::new(60, 20)).debug_script(script).window(MyWin::new).run().unwrap();
}

#[test]
fn check_delete_item() {
    #[Window(events = TreeViewEvents<Course>+CommandBarEvents, commands: Delete, internal: true)]
    struct MyWin {
        tv: Handle<TreeView<Course>>,
    }
    impl MyWin {
        fn new() -> Self {
            let mut w = MyWin {
                base: window!("Test,x:0,y:0,w:100%,h:19,flags: Sizeable"),
                tv: Handle::None,
            };
            let mut tv = TreeView::new(layout!("d:f"), treeview::Flags::None);
            Course::populate_with_icons(&mut tv);
            w.tv = w.add(tv);
            w
        }
    }
    impl TreeViewEvents<Course> for MyWin {
        fn on_current_item_changed(&mut self, handle: Handle<TreeView<Course>>, item_handle: Handle<treeview::Item<Course>>) -> EventProcessStatus {
            if let Some(tv) = self.control(handle) {
                if let Some(item) = tv.item(item_handle) {
                    let s: FlatString<32> = FlatString::from_str(item.value().name.as_str());
                    self.set_title(format!("Current: {}", s).as_str());
                }
            }
            EventProcessStatus::Processed
        }
    }
    impl CommandBarEvents for MyWin {
        fn on_update_commandbar(&self, commandbar: &mut CommandBar) {
            commandbar.set(key!("Delete"), "Delete", mywin::Commands::Delete);
        }

        fn on_event(&mut self, command_id: mywin::Commands) {
            if command_id == mywin::Commands::Delete {
                let h = self.tv;
                if let Some(tv) = self.control_mut(h) {
                    if let Some(current) = tv.current_item_handle() {
                        tv.delete_item(current);
                    }
                }
            }
        }
    }
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')
        Screen.Assert(0x4C82513A69DE59BB)  
        Keyboard.Press(Down,4)
        Screen.Paint('2. Now on Calculus (title is Calculus)')
        Screen.Assert(0x66D6BBEC6238BD47)  
        Keyboard.Press(Delete)
        Screen.Paint('3. Calculus deleted, now on Logic (title is Logic)')
        Screen.Assert(0xD15CDF09517B60C2)  
        Keyboard.Press(Delete)
        Screen.Paint('4. Logic deleted, now on 2-0-2 (title is 2-0-2)')
        Screen.Assert(0x5287C4F19F3FFD3C)  
        Keyboard.Press(Up,2)
        Keyboard.Press(Delete)
        Screen.Paint('5. Geometry deleted, now on Math (title is Math)')
        Screen.Assert(0xEA032D83E92961D4)  
        Keyboard.Press(Delete)
        Screen.Paint('6. Math deleted, no more items (title remains Math)')
        Screen.Assert(0xBB7F61AA35475FAC)  
    ";
    App::new().size(Size::new(60, 20)).debug_script(script).command_bar().window(MyWin::new).run().unwrap();
}

#[test]
fn check_clear() {
    #[Window(events = CommandBarEvents, commands: Clear+Add, internal: true)]
    struct MyWin {
        tv: Handle<TreeView<Course>>,
    }
    impl MyWin {
        fn new() -> Self {
            let mut w = MyWin {
                base: window!("Test,x:0,y:0,w:100%,h:9,flags: Sizeable"),
                tv: Handle::None,
            };
            let mut tv = TreeView::new(layout!("d:f"), treeview::Flags::ScrollBars);
            Course::populate_with_icons(&mut tv);
            w.tv = w.add(tv);
            w
        }
    }
    impl CommandBarEvents for MyWin {
        fn on_update_commandbar(&self, commandbar: &mut CommandBar) {
            commandbar.set(key!("F1"), "Clear", mywin::Commands::Clear);
            commandbar.set(key!("F2"), "Add", mywin::Commands::Add);
        }

        fn on_event(&mut self, command_id: mywin::Commands) {
            let h = self.tv;
            match command_id {
                mywin::Commands::Clear => {
                    if let Some(tv) = self.control_mut(h) {
                        tv.clear();
                        assert_eq!(tv.items_count(), 0);
                    }
                }
                mywin::Commands::Add => {
                    if let Some(tv) = self.control_mut(h) {
                        Course::populate_with_courses_batch(tv);
                    }
                }
            }
        }
    }
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')
        Screen.Assert(0xF39ABDF241CD6DA1)  
        Keyboard.Press(End)
        Screen.Paint('2. Now at end (focus on Prop)') 
        Screen.Assert(0xCFC9DC4133EA1DDB)
        Mouse.Click(10,1,left)
        Mouse.Click(10,1,left)
        Screen.Paint('3. Sort by name (descendent)') 
        Screen.Assert(0xE9CD4715B31F1AE5)
        Keyboard.Press(F2)
        Screen.Paint('4. Add Math root one more time (scroll should change)') 
        Screen.Assert(0xDC67902C4A15F6E9)
        Mouse.Drag(59,2,59,4)
        Screen.Paint('5. Drag srollbar down') 
        Screen.Assert(0x7F6FFC68D93D3C69)
        Mouse.Click(2,3,left)
        Screen.Paint('6. Alice folded') 
        Screen.Assert(0xD2A1B4C7A63107E8)
        Keyboard.Press(Home)
        Keyboard.Press(Space)
        Screen.Paint('7. Math folded') 
        Screen.Assert(0x6E4E2276E101E5CE)
        Keyboard.Press(End)
        Keyboard.Press(Space)
        Screen.Paint('8. Alice expanded') 
        Screen.Assert(0x908E90024D7E599B)
        Keyboard.Press(F1)
        Screen.Paint('9. All items cleared (scrollbars should be disabled)') 
        Screen.Assert(0xC91809CA90AC8ADF)
        Keyboard.Press(F2)
        Screen.Paint('10. Repopulate (scroll bars should be enabled)') 
        Screen.Assert(0xB3B4C273E84B43EA)
        Mouse.Drag(59,2,59,6)
        Screen.Paint('11. Scroll to the end') 
        Screen.Assert(0x520D93E7092CDBE9)
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).command_bar().window(MyWin::new).run().unwrap();
}

#[test]
fn check_collapse_expand_via_methods() {
    #[Window(events = CommandBarEvents, commands: Collapse+Expand, internal: true)]
    struct MyWin {
        tv: Handle<TreeView<Course>>,
    }
    impl MyWin {
        fn new() -> Self {
            let mut w = MyWin {
                base: window!("Test,x:0,y:0,w:100%,h:9,flags: Sizeable"),
                tv: Handle::None,
            };
            let mut tv = TreeView::new(layout!("d:f"), treeview::Flags::ScrollBars);
            Course::populate_with_courses(&mut tv);
            w.tv = w.add(tv);
            w
        }
    }
    impl CommandBarEvents for MyWin {
        fn on_update_commandbar(&self, commandbar: &mut CommandBar) {
            commandbar.set(key!("F1"), "Expand", mywin::Commands::Expand);
            commandbar.set(key!("F2"), "Collapse", mywin::Commands::Collapse);
        }

        fn on_event(&mut self, command_id: mywin::Commands) {
            let h = self.tv;
            match command_id {
                mywin::Commands::Expand => {
                    if let Some(tv) = self.control_mut(h) {
                        if let Some(ci) = tv.current_item_handle() {
                            tv.expand_item(ci, false);
                        }
                    }
                }
                mywin::Commands::Collapse => {
                    if let Some(tv) = self.control_mut(h) {
                        if let Some(ci) = tv.current_item_handle() {
                            tv.collapse_item(ci, false);
                        }
                    }
                }
            }
        }
    }
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')
        Screen.Assert(0x3C07A73059F403C8)  
        Keyboard.Press(Down)
        Keyboard.Press(F2)
        Screen.Paint('2. Alice is collapsed')
        Screen.Assert(0x886AA1E9B0BB0A4C)  
        Keyboard.Press(F2)
        Screen.Paint('3. Nothing changes')
        Screen.Assert(0x886AA1E9B0BB0A4C)  
        Keyboard.Press(F1)
        Screen.Paint('4. Alice is expanded')
        Screen.Assert(0xD8BC7870BC98F71C)  
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).command_bar().window(MyWin::new).run().unwrap();
}

#[test]
fn check_expand_collapese_recursively() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')
        Screen.Assert(0xA413FE97269933E0) 
        Keyboard.Press(Ctrl+Space)
        Screen.Paint('2. Math collapsed recusivelly')
        Screen.Assert(0xAB4CC479A2C48A4F) 
        Keyboard.Press(Space)
        Screen.Paint('3. Math expanded (Geometry, Calculus and Logic are collapsed)')
        Screen.Assert(0x262090A713F7BCFD) 
        Keyboard.Press(Down,2)
        Screen.Paint('4. Focus on calculus')
        Screen.Assert(0xF892BEA47C253AD) 
        Keyboard.Press(Ctrl+Space)
        Screen.Paint('5. Expand recursively Calculus')
        Screen.Assert(0x4DF25F1D06E1F137) 
        Keyboard.SetModifiers(Ctrl)
        Mouse.Click(2,2,left)
        Keyboard.SetModifiers(None)
        Screen.Paint('6. Math recusivelly collapse via mouse')
        Screen.Assert(0xFC357E031BEC5A60) 
        Keyboard.Press(Space)
        Screen.Paint('7. Math expanded (Geometry, Calculus and Logic are collapsed)')
        Screen.Assert(0x98F8001FACD5814A) 
    ";
    App::new().size(Size::new(60, 20)).debug_script(script).window(|| {
        let mut w = window!("Test,d:f,flags: Sizeable");
        let mut tv = TreeView::new(layout!("d:f"), treeview::Flags::ScrollBars);
        Course::populate_with_icons(&mut tv);
        w.add(tv);
        w
    }).run().unwrap();
}

#[test]
fn check_on_item_dynamic_colapse_expanded_recursively() {
    #[Window(events = TreeViewEvents<TestData>, internal: true)]
    struct MyWin {
        count: u32,
    }
    impl MyWin {
        fn new() -> Self {
            let mut w = MyWin {
                base: window!("Test,d:f,flags: Sizeable"),
                count: 0,
            };
            let mut tv = TreeView::new(layout!("d:f"), treeview::Flags::None);
            tv.add_item(treeview::Item::expandable(TestData::new("Root"), false));
            w.add(tv);
            w
        }
    }
    impl TreeViewEvents<TestData> for MyWin {
        fn on_item_collapsed(
            &mut self,
            handle: Handle<TreeView<TestData>>,
            item_handle: Handle<treeview::Item<TestData>>,
            recursive: bool,
        ) -> EventProcessStatus {
            if recursive {
                self.set_title("Collapsed recursively");
            } else if let Some(tv) = self.control_mut(handle) {
                tv.delete_item_children(item_handle);
            }
            EventProcessStatus::Processed
        }

        fn on_item_expanded(
            &mut self,
            handle: Handle<TreeView<TestData>>,
            item_handle: Handle<treeview::Item<TestData>>,
            recursive: bool,
        ) -> EventProcessStatus {
            let mut c = self.count;
            self.count += 3;
            if recursive {
                self.set_title("Expanded recursively");
            } else if let Some(tv) = self.control_mut(handle) {
                for _ in 0..3 {
                    c += 1;
                    let item = treeview::Item::expandable(TestData::new(format!("Item {c}").as_str()), true);
                    tv.add_item_to_parent(item, item_handle);
                }
            }
            EventProcessStatus::Processed
        }
    }
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')
        Screen.Assert(0x1C291EE6B3316985)   
        Keyboard.Press(Space,2)
        Screen.Paint('2. Root has [1,2,3]')
        Screen.Assert(0xB8572D4F123DE46E)   
        Keyboard.Press(Down,2)
        Keyboard.Press(Space)
        Screen.Paint('3. Item 2 has [4,5,6]')
        Screen.Assert(0x1132F01163CD9041)   
        Keyboard.Press(Down,1)
        Keyboard.Press(Space)
        Screen.Paint('4. Item 4 has [7,8,9]')
        Screen.Assert(0x6E11F38A6C816AFE)   
        Keyboard.Press(Down,2)
        Keyboard.Press(Space)
        Screen.Paint('5. Item 8 has [10,11,12]')
        Screen.Assert(0xE2CB37B127653FAF)   
        Mouse.Click(8,4,left)
        Screen.Paint('6. Item 2 collapsed')
        Screen.Assert(0xEA5B053EC01EC531)   
        Mouse.Click(8,4,left)
        Screen.Paint('7. Item 2 expanded [13,14,15]')
        Screen.Assert(0x174C3A2DE2587A19)   
        Keyboard.Press(Home)
        Keyboard.Press(Ctrl+Space)
        Screen.Paint('8. Collapse all items recursively')
        Screen.Assert(0x380ED262CEBBE322)   
        Keyboard.Press(Ctrl+Space)
        Mouse.Move(0,0)
        Screen.Paint('9. Expand all items recursively')
        Screen.Assert(0xA025143D3B47AB1A)   
    ";
    App::new().size(Size::new(60, 20)).debug_script(script).window(MyWin::new).run().unwrap();
}

#[test]
fn check_collapse_expand_all() {
    #[Window(events = CommandBarEvents, commands: Collapse+Expand, internal: true)]
    struct MyWin {
        tv: Handle<TreeView<Course>>,
    }
    impl MyWin {
        fn new() -> Self {
            let mut w = MyWin {
                base: window!("Test,x:0,y:0,w:100%,h:14,flags: Sizeable"),
                tv: Handle::None,
            };
            let mut tv = TreeView::new(layout!("d:f"), treeview::Flags::ScrollBars);
            Course::populate_with_courses(&mut tv);
            Course::populate_with_icons(&mut tv);
            w.tv = w.add(tv);
            w
        }
    }
    impl CommandBarEvents for MyWin {
        fn on_update_commandbar(&self, commandbar: &mut CommandBar) {
            commandbar.set(key!("F1"), "Expand All", mywin::Commands::Expand);
            commandbar.set(key!("F2"), "Collapse All", mywin::Commands::Collapse);
        }

        fn on_event(&mut self, command_id: mywin::Commands) {
            let h = self.tv;
            match command_id {
                mywin::Commands::Expand => {
                    if let Some(tv) = self.control_mut(h) {
                        tv.expand_all();
                    }
                }
                mywin::Commands::Collapse => {
                    if let Some(tv) = self.control_mut(h) {
                        tv.collapse_all();
                    }
                }
            }
        }
    }
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')
        Screen.Assert(0xE3CD5451472DA03)   
        Keyboard.Press(Down,5)
        Screen.Paint('2. Focus on Logic')
        Screen.Assert(0x37B34412BC8022A0)   
        Keyboard.Press(Enter)
        Screen.Paint('3. Focus remains on Logic (nothing changes)')
        Screen.Assert(0x37B34412BC8022A0)   
        Keyboard.Press(F2)
        Screen.Paint('4. All are collapsed (focus on John - frst item)')
        Screen.Assert(0xC7DBD23B6C6012A9) 
        Keyboard.Press(End)  
        Screen.Paint('5. Focus on Math')
        Screen.Assert(0x8EE5E33FB7640F3E) 
        Keyboard.Press(F1)
        Screen.Paint('6. All expanded - focus remains on Math')
        Screen.Assert(0x8ED2AE204A4A6BC8) 
        Keyboard.Press(Up,9)
        Screen.Paint('7. Focus on Poetry')
        Screen.Assert(0x8627294D8EE52D97) 
        Keyboard.Press(Space)
        Screen.Paint('8. Poetry is collapsed')
        Screen.Assert(0xC759DEC33E4A2ACE) 
        Keyboard.Press(F1)
        Screen.Paint('9. All expanded - focus remains on Poetry')
        Screen.Assert(0x8627294D8EE52D97) 
        Keyboard.Press(Down,8)
        Screen.Paint('10. Focus on Bob')
        Screen.Assert(0xA9D4D4CD3578E9D0) 
        Keyboard.Press(F2)
        Screen.Paint('11. All Collapsed, focus remains on Bob')
        Screen.Assert(0xB8884896FE4B8E7A) 
        Keyboard.Press(Space)
        Screen.Paint('12. Nothing changes, focus remains on Bob')
        Screen.Assert(0xB8884896FE4B8E7A) 
        Keyboard.Press(Ctrl+Space)
        Screen.Paint('13. Nothing changes, focus remains on Bob')
        Screen.Assert(0xB8884896FE4B8E7A) 
        Keyboard.Press(F1)
        Screen.Paint('14. All expanded, focus remains on Bob')
        Screen.Assert(0xC0124799876E1227) 
    ";
    App::new().size(Size::new(60, 15)).debug_script(script).command_bar().window(MyWin::new).run().unwrap();
}

#[test]
fn check_empty_list() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')
        Screen.Assert(0x19F65FEDF374B26D) 
        Keyboard.Press(Ctrl+Space,10)
        Keyboard.Press(Enter,3)
        Keyboard.Press(Space,2)
        Keyboard.Press(Up,6)
        Keyboard.Press(Down,10)
        Keyboard.Press(Home,3)
        Keyboard.Press(End,4)
        Keyboard.Press(PageUp,2)
        Keyboard.Press(PageDown,10)
        Screen.Paint('2. Nothing changes')
        Screen.Assert(0x19F65FEDF374B26D) 
    ";
    App::new().size(Size::new(60, 20)).debug_script(script).window(|| {
        let mut w = window!("Test,d:f,flags: Sizeable");
        let mut tv: TreeView<Course> = TreeView::new(layout!("d:f"), treeview::Flags::ScrollBars);
        tv.expand_all();
        tv.collapse_all();
        w.add(tv);
        w
    }).run().unwrap();
}

#[test]
fn check_one_frozen_column() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')
        Screen.Assert(0x61B848596D19D4D) 
        Keyboard.Press(Right,5)
        Screen.Paint('2. Scroll moves to the right')
        Screen.Assert(0x229C61771736CD27) 
        Keyboard.Press(Right,100)
        Screen.Paint('3. Scroll moved all to the right')
        Screen.Assert(0x401079D106484A0B) 
        Keyboard.Press(Ctrl+Right)
        Screen.Paint('4. Column Name is selected')
        Screen.Assert(0x8638011FD716034D) 
        Keyboard.Press(Left,15)
        Screen.Paint('5. Column Name is resized')
        Screen.Assert(0xF8D1DA1E409DF562) 
        Keyboard.Press(Escape)
        Mouse.Drag(32,1,20,1)
        Screen.Paint('6. Column Relevance is resized')
        Screen.Assert(0x6BFECFDC37AE5CCD) 
    ";
    App::new().size(Size::new(40, 20)).debug_script(script).window(|| {
        let mut w = window!("Test,d:f,flags: Sizeable");
        let mut tv = TreeView::new(layout!("d:f"), treeview::Flags::ScrollBars);
        Course::populate_with_courses_batch(&mut tv);
        tv.set_frozen_columns(1);
        w.add(tv);
        w
    }).run().unwrap();
}

#[test]
fn check_two_frozen_column() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')
        Screen.Assert(0x5F49F5B181B9F399) 
        Keyboard.Press(Right,2)
        Screen.Paint('2. Scroll moves to the right')
        Screen.Assert(0x88831AE7C3E22B9F) 
        Keyboard.Press(Right,100)
        Screen.Paint('3. Scroll moved all to the right')
        Screen.Assert(0x2F9298FA1F7FF6F7) 
        Keyboard.Press(Ctrl+Right)
        Screen.Paint('4. Column Name is selected')
        Screen.Assert(0xCC4B4A373D184A39) 
        Keyboard.Press(Left,15)
        Screen.Paint('5. Column Name is resized')
        Screen.Assert(0x489EAD8458087834) 
        Keyboard.Press(Escape)
        Mouse.Drag(32,1,20,1)
        Screen.Paint('6. Column Relevance is resized')
        Screen.Assert(0xF6E6088E113B29B5) 
    ";
    App::new().size(Size::new(60, 20)).debug_script(script).window(|| {
        let mut w = window!("Test,d:f,flags: Sizeable");
        let mut tv = TreeView::new(layout!("d:f"), treeview::Flags::ScrollBars);
        Course::populate_with_courses_batch(&mut tv);
        tv.set_frozen_columns(2);
        w.add(tv);
        w
    }).run().unwrap();
}

#[test]
fn check_select_simple() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')
        Screen.Assert(0x5F49F5B181B9F399) 
        Keyboard.Press(Down,2)
        Keyboard.Press(Insert,3)
        Keyboard.Press(Down,3)
        Keyboard.Press(Insert,2)
        Screen.Paint('2. Scroll moves to the right')
        Screen.Assert(0xF8B90A2A2D5A7519) 
        Keyboard.Press(Down,2)
        Keyboard.Press(Shift+Down,1)
        Screen.Paint('3. Extra selection')
        Screen.Assert(0xE964A4478E6F3309) 
        Keyboard.Press(Shift+Home)
        Screen.Paint('4. Select up to first item')
        Screen.Assert(0xC817F820407B4279) 
        Keyboard.Press(Shift+End)
        Screen.Paint('5. All are unselected')
        Screen.Assert(0x3232D386D828F71F) 
        Keyboard.Press(Shift+PageUp,9)
        Screen.Paint('6. All are selected (except alice and math)')
        Screen.Assert(0x18F4163A2D4EBE21) 
        Keyboard.Press(Shift+PageDown)
        Screen.Paint('7. Deselect some items (focus on neural networks)')
        Screen.Assert(0xD09A4C4043F4FDAC) 
    ";
    App::new().size(Size::new(60, 20)).debug_script(script).window(|| {
        let mut w = window!("Test,d:f,flags: Sizeable");
        let mut tv = TreeView::new(layout!("d:f"), treeview::Flags::ScrollBars);
        Course::populate_with_courses_batch(&mut tv);
        tv.set_frozen_columns(2);
        w.add(tv);
        w
    }).run().unwrap();
}

#[test]
fn check_no_select_flags() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')
        Screen.Assert(0x5F49F5B181B9F399) 
        Keyboard.Press(Down,2)
        Keyboard.Press(Insert,3)
        Keyboard.Press(Down,3)
        Keyboard.Press(Insert,2)
        Screen.Paint('2. Scroll moves to the right')
        Screen.Assert(0xD35D2CBD94995F11) 
        Keyboard.Press(Down,2)
        Keyboard.Press(Shift+Down,1)
        Screen.Paint('3. Extra selection')
        Screen.Assert(0x7A3E4CFDFA0B4C39) 
        Keyboard.Press(Shift+Home)
        Screen.Paint('4. Select up to first item')
        Screen.Assert(0x5F49F5B181B9F399) 
        Keyboard.Press(Shift+End)
        Screen.Paint('5. All are unselected')
        Screen.Assert(0x3232D386D828F71F) 
        Keyboard.Press(Shift+PageUp,9)
        Screen.Paint('6. All are selected (except alice and math)')
        Screen.Assert(0x5F49F5B181B9F399) 
        Keyboard.Press(Shift+PageDown)
        Keyboard.Press(Shift+Up)
        Keyboard.Press(Shift+Down)
        Screen.Paint('7. Deselect some items (focus on neural networks)')
        Screen.Assert(0xD09A4C4043F4FDAC) 
    ";
    App::new().size(Size::new(60, 20)).debug_script(script).window(|| {
        let mut w = window!("Test,d:f,flags: Sizeable");
        let mut tv = TreeView::new(layout!("d:f"), treeview::Flags::ScrollBars | treeview::Flags::NoSelection);
        Course::populate_with_courses_batch(&mut tv);
        tv.set_frozen_columns(2);
        w.add(tv);
        w
    }).run().unwrap();
}

#[test]
fn check_select_and_count_method() {
    #[Window(events = TreeViewEvents<Course>+CommandBarEvents, commands: Delete+Add, internal: true)]
    struct MyWin {
        tv: Handle<TreeView<Course>>,
        idx: u32,
    }
    impl MyWin {
        fn new() -> Self {
            let mut w = MyWin {
                base: window!("Test,x:0,y:0,w:100%,h:19,flags: Sizeable"),
                tv: Handle::None,
                idx: 0,
            };
            let mut tv = TreeView::new(layout!("d:f"), treeview::Flags::None);
            Course::populate_with_icons(&mut tv);
            w.tv = w.add(tv);
            w
        }
        fn update_title(&mut self) {
            if let Some(tv) = self.control(self.tv) {
                let s = tv.selected_items_count();
                let c = tv.items_count();
                self.set_title(format!("{s}/{c}").as_str());
            }
        }
    }
    impl TreeViewEvents<Course> for MyWin {
        fn on_selection_changed(&mut self, _: Handle<TreeView<Course>>) -> EventProcessStatus {
            self.update_title();
            EventProcessStatus::Processed
        }
    }
    impl CommandBarEvents for MyWin {
        fn on_update_commandbar(&self, commandbar: &mut CommandBar) {
            commandbar.set(key!("Delete"), "Delete", mywin::Commands::Delete);
            commandbar.set(key!("F2"), "Add", mywin::Commands::Add);
        }

        fn on_event(&mut self, command_id: mywin::Commands) {
            if command_id == mywin::Commands::Delete {
                let h = self.tv;
                if let Some(tv) = self.control_mut(h) {
                    if let Some(current) = tv.current_item_handle() {
                        tv.delete_item(current);
                    }
                }
            }
            if command_id == mywin::Commands::Add {
                let h = self.tv;
                self.idx += 1;
                let idx = self.idx;
                if let Some(tv) = self.control_mut(h) {
                    if let Some(current) = tv.current_item_handle() {
                        tv.add_to_parent(Course::new(format!("Item {idx}").as_str(), (idx * 7) % 3 + 1, (idx * 11) % 5 + 1), current);
                    }
                }
            }
            self.update_title();
        }
    }
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')
        Screen.Assert(0xAEAA3DABC248E1B2)   
        Keyboard.Press(Down,2)
        Keyboard.Press(Insert,2)
        Screen.Paint('2. 2 items selected (title is 2/12)')
        Screen.Assert(0x9D99E2DCDCF9D60E)   
        Keyboard.Press(Down,1)
        Keyboard.Press(F2,2)
        Screen.Paint('3. Add two items (title is 2/14)')
        Screen.Assert(0x19FE6D873CA8EAFF)   
        Keyboard.Press(Up,4)
        Screen.Paint('4. Focus on Geometry')
        Screen.Assert(0xD9C106F4F677DB8B) 
        Keyboard.Press(Delete)  
        Screen.Paint('5. Geometry & children deleted (title is 0/11)')
        Screen.Assert(0x941141B75AD8B648) 
        Keyboard.Press(Shift+End)  
        Screen.Paint('6. All items except math are deleted (title is 10/11)')
        Screen.Assert(0x18963B824BA085C2) 
        Keyboard.Press(Home)
        Keyboard.Press(Down)
        Keyboard.Press(Delete)
        Screen.Paint('7. Calculus deleted (title is 3/4)')
        Screen.Assert(0xE3F39B3A8E9747A1) 
        Keyboard.Press(F2,5)
        Screen.Paint('8. 5 more items added (title is 3/9)')
        Screen.Assert(0xA07B0363852EA940)
        Keyboard.Press(Home)
        Keyboard.Press(Delete) 
        Screen.Paint('9. All items deleted (title is 0/0)')
        Screen.Assert(0xB00A3EEB83CDB655)
    ";
    App::new().size(Size::new(60, 20)).debug_script(script).command_bar().window(MyWin::new).run().unwrap();
}

#[test]
fn check_custom_filter() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state ')
        Screen.Assert(0xEADD865DD9FCA8DB) 
        Keyboard.TypeText('A')
        Screen.Paint('2. Filter by capital A')
        Screen.Assert(0xFB0494D034757861) 
    ";
    App::new().size(Size::new(60, 14)).debug_script(script).window(|| {
        let mut w = window!("Test,d:f,flags: Sizeable");
        let mut tv = treeview!("TestData,d:f,flags: [ScrollBars,SearchBar,CustomFilter]");
        let h = tv.add(TestData::new("Alice"));
        tv.add_to_parent(TestData::new("Andra"), h);
        tv.add_to_parent(TestData::new("Boby"), h);
        tv.add_to_parent(TestData::new("Charlie"), h);
        let h = tv.add(TestData::new("Bob"));
        tv.add_to_parent(TestData::new("Andra"), h);
        let h2 = tv.add_to_parent(TestData::new("John"), h);
        tv.add_to_parent(TestData::new("Andrei"), h2);
        tv.add_to_parent(TestData::new("Dragos"), h2);
        tv.add_to_parent(TestData::new("Alex"), h2);
        tv.add_to_parent(TestData::new("Zig"), h);
        tv.add(TestData::new("Charlie"));
        w.add(tv);
        w
    }).run().unwrap();
}

#[test]
fn check_select_via_api() {
    #[Window(events = CommandBarEvents, commands: Select+UnSelect, internal: true)]
    struct MyWin {
        tv: Handle<TreeView<Course>>,
    }
    impl MyWin {
        fn new() -> Self {
            let mut w = MyWin {
                base: window!("Test,x:0,y:0,w:100%,h:9,flags: Sizeable"),
                tv: Handle::None,
            };
            let mut tv = TreeView::new(layout!("d:f"), treeview::Flags::ScrollBars);
            Course::populate_with_icons(&mut tv);
            w.tv = w.add(tv);
            w
        }
    }
    impl CommandBarEvents for MyWin {
        fn on_update_commandbar(&self, commandbar: &mut CommandBar) {
            commandbar.set(key!("F1"), "Select", mywin::Commands::Select);
            commandbar.set(key!("F2"), "UnSelect", mywin::Commands::UnSelect);
        }

        fn on_event(&mut self, command_id: mywin::Commands) {
            let h = self.tv;
            match command_id {
                mywin::Commands::Select => {
                    if let Some(tv) = self.control_mut(h) {
                        let h = tv.current_item_handle().unwrap();
                        tv.select_item(h, true);
                    }
                }
                mywin::Commands::UnSelect => {
                    if let Some(tv) = self.control_mut(h) {
                        let h = tv.current_item_handle().unwrap();
                        tv.select_item(h, false);
                    }
                }
            }
        }
    }
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')
        Screen.Assert(0x5739A3BC6CC006A6)  
        Keyboard.Press(F1)
        Keyboard.Press(Down,2)
        Screen.Paint('2. Math selected, cursor on 1-0-1')
        Screen.Assert(0x89A533FD367B6271)  
        Keyboard.Press(F1)
        Keyboard.Press(Down,2)
        Screen.Paint('3. 1-0-1 selected, cursor on Calculus')
        Screen.Assert(0xDA4BD0416BB5B712)  
        Keyboard.Press(Home)
        Keyboard.Press(F2)
        Keyboard.Press(Down)
        Screen.Paint('4. Math un-selected, cursor on Geometry')
        Screen.Assert(0xD0BBAFFE2855880E)  
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).command_bar().window(MyWin::new).run().unwrap();
}

#[test]
fn check_current_item_via_api() {
    #[Window(events = CommandBarEvents, commands: Read+Change, internal: true)]
    struct MyWin {
        tv: Handle<TreeView<Course>>,
    }
    impl MyWin {
        fn new() -> Self {
            let mut w = MyWin {
                base: window!("Test,x:0,y:0,w:100%,h:9,flags: Sizeable"),
                tv: Handle::None,
            };
            let mut tv = TreeView::new(layout!("d:f"), treeview::Flags::ScrollBars);
            assert!(tv.current_item().is_none());
            assert!(tv.current_item_mut().is_none());
            assert!(tv.current_item_handle().is_none());
            Course::populate_with_icons(&mut tv);
            w.tv = w.add(tv);
            w
        }
    }
    impl CommandBarEvents for MyWin {
        fn on_update_commandbar(&self, commandbar: &mut CommandBar) {
            commandbar.set(key!("F1"), "Read", mywin::Commands::Read);
            commandbar.set(key!("F2"), "Change", mywin::Commands::Change);
        }

        fn on_event(&mut self, command_id: mywin::Commands) {
            let h = self.tv;
            match command_id {
                mywin::Commands::Read => {
                    let name = self.control(h).map(|tv| tv.current_item().unwrap()).map(|ci| ci.value().name.as_str()).unwrap_or("").to_string();
                    self.set_title(&name);
                }
                mywin::Commands::Change => {
                    if let Some(tv) = self.control_mut(h) {
                        if let Some(ci) = tv.current_item_mut() {
                            ci.value_mut().name.push_str("+++");
                        }
                    }
                }
            }
        }
    }
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')
        Screen.Assert(0x738FE94E03821DA9)  
        Keyboard.Press(F1)
        Keyboard.Press(Down,2)
        Screen.Paint('2. Math read, cursor on 1-0-1')
        Screen.Assert(0x37A0968C6A0B4AEC)  
        Keyboard.Press(F1)
        Keyboard.Press(Down,2)
        Screen.Paint('3. 1-0-1 read, cursor on Calculus')
        Screen.Assert(0xBC4B861ED2D010BC)  
        Keyboard.Press(Home)
        Keyboard.Press(F2)
        Keyboard.Press(Down)
        Screen.Paint('4. Math changed, cursor on Geometry')
        Screen.Assert(0x8F097B0F69B5F894)  
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).command_bar().window(MyWin::new).run().unwrap();
}

#[test]
fn check_root_access_via_api() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state ')
        Screen.Assert(0xD10327941CB68014) 
    ";
    App::new().size(Size::new(60, 14)).debug_script(script).window(|| {
        let mut w = window!("Test,d:f,flags: Sizeable");
        let mut tv = treeview!("TestData,d:f,flags: [ScrollBars,SearchBar,CustomFilter]");
        assert!(tv.current_item().is_none());
        let h = tv.add(TestData::new("Alice"));
        tv.add_to_parent(TestData::new("Andra"), h);
        tv.add_to_parent(TestData::new("Boby"), h);
        tv.add_to_parent(TestData::new("Charlie"), h);
        let h = tv.add(TestData::new("Bob"));
        tv.add_to_parent(TestData::new("Andra"), h);
        let h2 = tv.add_to_parent(TestData::new("John"), h);
        tv.add_to_parent(TestData::new("Andrei"), h2);
        tv.add_to_parent(TestData::new("Dragos"), h2);
        tv.add_to_parent(TestData::new("Alex"), h2);
        tv.add_to_parent(TestData::new("Zig"), h);
        tv.add(TestData::new("Charlie"));
        let r = tv.root_items();
        assert_eq!(r.len(), 3);
        assert_eq!(tv.item(r[0]).unwrap().value().text, "Alice");
        assert_eq!(tv.item(r[1]).unwrap().value().text, "Bob");
        assert_eq!(tv.item(r[2]).unwrap().value().text, "Charlie");
        assert_eq!(tv.root_item(0).unwrap().value().text, "Alice");
        assert_eq!(tv.root_item(1).unwrap().value().text, "Bob");
        assert_eq!(tv.root_item(2).unwrap().value().text, "Charlie");
        assert!(tv.root_item(3).is_none());
        tv.root_item_mut(0).unwrap().value_mut().text.push_str("+++");
        assert_eq!(tv.root_item(0).unwrap().value().text, "Alice+++");
        assert!(tv.root_item_mut(3).is_none());

        w.add(tv);
        w
    }).run().unwrap();
}

#[test]
fn check_mouse_select() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state ')
        Screen.Assert(0xEADD865DD9FCA8DB) 
        Mouse.Drag(12,3,12,9)
        Screen.Paint('2. Andra to Andrei are selected ')
        Screen.Assert(0x7A781EBC066F183B) 
        Mouse.Drag(12,4,12,6)
        Screen.Paint('3. Boby to Bob are unselected')
        Screen.Assert(0xF2D9830739E10B0F)  
    ";
    App::new().size(Size::new(60, 14)).debug_script(script).window(|| {
        let mut w = window!("Test,d:f,flags: Sizeable");
        let mut tv = treeview!("TestData,d:f,flags: [ScrollBars,SearchBar,CustomFilter]");
        let h = tv.add(TestData::new("Alice"));
        tv.add_to_parent(TestData::new("Andra"), h);
        tv.add_to_parent(TestData::new("Boby"), h);
        tv.add_to_parent(TestData::new("Charlie"), h);
        let h = tv.add(TestData::new("Bob"));
        tv.add_to_parent(TestData::new("Andra"), h);
        let h2 = tv.add_to_parent(TestData::new("John"), h);
        tv.add_to_parent(TestData::new("Andrei"), h2);
        tv.add_to_parent(TestData::new("Dragos"), h2);
        tv.add_to_parent(TestData::new("Alex"), h2);
        tv.add_to_parent(TestData::new("Zig"), h);
        tv.add(TestData::new("Charlie"));
        w.add(tv);
        w
    }).run().unwrap();
}

#[test]
fn check_move_cursor_to() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Cursor should be at last item')
        Screen.Assert(0x85BCA6685DCC2EDA) 
    ";
    App::new().size(Size::new(60, 20)).debug_script(script).window(|| {
        let mut w = window!("Test,d:f,flags: Sizeable");
        let mut tv: TreeView<Course> = TreeView::new(layout!("d:f"), treeview::Flags::ScrollBars);
        Course::populate_with_courses_batch(&mut tv);
        let len = tv.root_items().len();
        let h = tv.root_items()[len - 1];
        tv.move_cursor_to(h);
        w.add(tv);
        w
    }).run().unwrap();
}

#[test]
fn check_merge_borders() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Cursor should be at last item')
        Screen.Assert(0x253A476013BABCA9) 
    ";
    App::new().size(Size::new(60, 20)).debug_script(script).window(|| {
        let mut w = window!("Test,d:f,flags: Sizeable");
        let mut tv: TreeView<Course> = TreeView::new(layout!("d:f"), treeview::Flags::MergeBorders);
        Course::populate_with_courses_batch(&mut tv);
        w.add(tv);
        w
    }).run().unwrap();
}

#[test]
fn check_compact() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial compact state')
        Screen.Assert(0xC3D00DA1BB50E974)
        Keyboard.Press(Down,3)
        Screen.Paint('2. Focus on Advance Calculus')
        Screen.Assert(0x83833ACE8601A8C8)
        Keyboard.Press(Down,10)
        Screen.Paint('3. Focus on Literature')
        Screen.Assert(0xCBD22B53B05B1B04)
    ";
    App::new().size(Size::new(60, 25)).debug_script(script).window(|| {
        let mut w = window!("Test,d:f,flags: Sizeable");
        let mut tv = TreeView::new(layout!("d:f"), treeview::Flags::ScrollBars | treeview::Flags::Compact);
        Course::populate_with_courses(&mut tv);
        w.add(tv);
        w
    }).run().unwrap();
}

#[test]
fn check_compact_with_macro() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial compact state')
        Screen.Assert(0xC3D00DA1BB50E974)
        Keyboard.Press(Down,3)
        Screen.Paint('2. Focus on Advance Calculus')
        Screen.Assert(0x83833ACE8601A8C8)
        Keyboard.Press(Down,10)
        Screen.Paint('3. Focus on Literature')
        Screen.Assert(0xCBD22B53B05B1B04)
    ";
    App::new().size(Size::new(60, 25)).debug_script(script).window(|| {
        let mut w = window!("Test,d:f,flags: Sizeable");
        let mut tv = treeview!("type:Course,d:f,flags: ScrollBars+Compact");
        Course::populate_with_courses(&mut tv);
        w.add(tv);
        w
    }).run().unwrap();
}

#[test]
fn check_compact_small_icons() {
    let script = "
        { screen.visible = false }
        Mouse.Drag(31,1,40,1)
        Screen.Paint('1. Initial compact state with small icons')
        Screen.Assert(0x4DBAB5E184E9EDB8)
        Mouse.Click(11,8,left)
        Screen.Paint('2. Advanced is folded ►')
        Screen.Assert(0x94A793C371974177)
    ";
    App::new().size(Size::new(60, 20)).debug_script(script).window(|| {
        let mut w = window!("Test,d:f,flags: Sizeable");
        let mut tv = TreeView::new(layout!("d:f"), treeview::Flags::ScrollBars | treeview::Flags::SmallIcons | treeview::Flags::Compact);
        Course::populate_with_icons(&mut tv);
        w.add(tv);
        w
    }).run().unwrap();
}

#[test]
fn check_compact_large_icons() {
    let script = "
        { screen.visible = false }
        Mouse.Drag(31,1,40,1)
        Screen.Paint('1. Initial compact state with large icons')
        Screen.Assert(0x3573A3F879A71BCA)
        Mouse.Click(13,8,left)
        Screen.Paint('2. Advanced is folded ►')
        Screen.Assert(0x294ED5770AA37FC2)
    ";
    App::new().size(Size::new(60, 20)).debug_script(script).window(|| {
        let mut w = window!("Test,d:f,flags: Sizeable");
        let mut tv = TreeView::new(layout!("d:f"), treeview::Flags::ScrollBars | treeview::Flags::LargeIcons | treeview::Flags::Compact);
        Course::populate_with_icons(&mut tv);
        w.add(tv);
        w
    }).run().unwrap();
}

#[test]
fn check_compact_hover_and_fold_mouse() {
    let script = "
        { screen.visible = false }
        Keyboard.Press(Down,3)
        Screen.Paint('1. Initial state (focus on Advance Calculus)')
        Screen.Assert(0x4BD2328882899AEB)
        Mouse.Move(1,3)
        Screen.Paint('2. Hover over Alice ▼ button')
        Screen.Assert(0xD432334B4337C60D)
        Mouse.Move(7,9)
        Screen.Paint('3. Hover over Grammar ▼ button')
        Screen.Assert(0xDAEB197386975421)
        Mouse.Click(1,3,left)
        Screen.Paint('4. Alice is collapsed ►')
        Screen.Assert(0x575FEF58256E929D)
        Mouse.Click(1,3,left)
        Screen.Paint('5. Alice is expanded ▼')
        Screen.Assert(0xDC19FE2FEF806180)
        Mouse.Click(7,9,left)
        Screen.Paint('6. Grammar is collapsed ►')
        Screen.Assert(0x943636CFAEFDB00C)
    ";
    App::new().size(Size::new(60, 15)).debug_script(script).window(|| {
        let mut w = window!("Test,d:f,flags: Sizeable");
        let mut tv = TreeView::new(layout!("d:f"), treeview::Flags::ScrollBars | treeview::Flags::Compact);
        Course::populate_with_courses_batch(&mut tv);
        w.add(tv);
        w
    }).run().unwrap();
}

#[test]
fn check_compact_fold_using_space() {
    let script = "
        { screen.visible = false }
        Keyboard.Press(Down,2)
        Screen.Paint('1. Initial state (focus on Math)')
        Screen.Assert(0x6927905A6C6763C0)
        Keyboard.Press(Space)
        Screen.Paint('2. Math is collapsed ►')
        Screen.Assert(0xFB272FEEE7655662)
        Keyboard.Press(Space)
        Screen.Paint('3. Math is expanded ▼')
        Screen.Assert(0x6927905A6C6763C0)
        Keyboard.Press(Down,5)
        Keyboard.Press(Space)
        Screen.Paint('4. Grammar is now collapsed ►')
        Screen.Assert(0x56FCFAF8B9D1A053)
    ";
    App::new().size(Size::new(60, 15)).debug_script(script).window(|| {
        let mut w = window!("Test,d:f,flags: Sizeable");
        let mut tv = TreeView::new(layout!("d:f"), treeview::Flags::ScrollBars | treeview::Flags::Compact);
        Course::populate_with_courses_batch(&mut tv);
        w.add(tv);
        w
    }).run().unwrap();
}

#[test]
fn check_set_compact_mode() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Compact mode enabled through set_compact_mode(true)')
        Screen.Assert(0xC3D00DA1BB50E974)
        Keyboard.Press(Down,3)
        Screen.Paint('2. Focus on Advance Calculus')
        Screen.Assert(0x83833ACE8601A8C8)
    ";
    App::new().size(Size::new(60, 25)).debug_script(script).window(|| {
        let mut w = window!("Test,d:f,flags: Sizeable");
        let mut tv = TreeView::new(layout!("d:f"), treeview::Flags::ScrollBars);
        Course::populate_with_courses(&mut tv);
        tv.set_compact_mode(true);
        w.add(tv);
        w
    }).run().unwrap();
}

#[test]
fn check_unset_compact_mode() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Compact mode disabled through set_compact_mode(false)')
        Screen.Assert(0x53D4AD9C69E158B1)
        Keyboard.Press(Down,3)
        Screen.Paint('2. Focus on Advance Calculus')
        Screen.Assert(0x7710F08FA2A69C11)
    ";
    App::new().size(Size::new(60, 25)).debug_script(script).window(|| {
        let mut w = window!("Test,d:f,flags: Sizeable");
        let mut tv = TreeView::new(layout!("d:f"), treeview::Flags::ScrollBars | treeview::Flags::Compact);
        Course::populate_with_courses(&mut tv);
        tv.set_compact_mode(false);
        w.add(tv);
        w
    }).run().unwrap();
}

#[test]
fn check_compact_mode_checkbox() {
    #[Window(events = CheckBoxEvents, internal: true)]
    struct MyWin {
        cb: Handle<CheckBox>,
        tv: Handle<TreeView<Course>>,
    }
    impl MyWin {
        fn new() -> Self {
            let mut w = MyWin {
                base: window!("Test,d:f,flags: Sizeable"),
                cb: Handle::None,
                tv: Handle::None,
            };
            w.cb = w.add(checkbox!("'Compact mode',x:1,y:0,w:20"));
            let mut tv = TreeView::new(layout!("x:0,y:2,w:58,h:21"), treeview::Flags::ScrollBars);
            Course::populate_with_courses(&mut tv);
            w.tv = w.add(tv);
            w
        }
    }
    impl CheckBoxEvents for MyWin {
        fn on_status_changed(&mut self, handle: Handle<CheckBox>, checked: bool) -> EventProcessStatus {
            if handle == self.cb {
                let tv = self.tv;
                if let Some(tree) = self.control_mut(tv) {
                    tree.set_compact_mode(checked);
                }
                EventProcessStatus::Processed
            } else {
                EventProcessStatus::Ignored
            }
        }
    }
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state (compact mode off)')
        Screen.Assert(0xCF642E050E434DF3)
        Mouse.Click(3,1,left)
        Screen.Paint('2. Compact mode enabled from the checkbox')
        Screen.Assert(0x224F559F2272C2B)
        Mouse.Click(3,1,left)
        Screen.Paint('3. Compact mode disabled from the checkbox')
        Screen.Assert(0x83EDCAC925014507)
    ";
    App::new().size(Size::new(60, 25)).debug_script(script).window(MyWin::new).run().unwrap();
}

#[test]
fn check_compact_fold_recursively() {
    let script = "
        { screen.visible = false }
        Screen.Paint('1. Initial state')
        Screen.Assert(0x433C14479EDF6D6F)
        Keyboard.Press(Ctrl+Space)
        Screen.Paint('2. Math collapsed recursively')
        Screen.Assert(0xC38810D56E43200B)
        Keyboard.Press(Space)
        Screen.Paint('3. Math expanded (Geometry, Calculus and Logic are collapsed)')
        Screen.Assert(0x295875EF25D11BE)
    ";
    App::new().size(Size::new(60, 20)).debug_script(script).window(|| {
        let mut w = window!("Test,d:f,flags: Sizeable");
        let mut tv = TreeView::new(layout!("d:f"), treeview::Flags::ScrollBars | treeview::Flags::Compact);
        Course::populate_with_icons(&mut tv);
        w.add(tv);
        w
    }).run().unwrap();
}