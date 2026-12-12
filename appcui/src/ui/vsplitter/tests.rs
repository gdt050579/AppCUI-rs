use crate::prelude::*;

#[test]
fn check_create() {
    let script = "
        { screen.visible = false }
        // ┌─ Left ─────────────┐
        // ┌─ Right ────────────┐
        Screen.Paint('Initial state')   
        Screen.Assert(0xD1DEEDEB85046D1)
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(|| {
        let mut w = window!("Test,a:c,w:51,h:10,flags: Sizeable");
        let mut vs = VSplitter::new(0.5, layout!("d:f"), vsplitter::ResizeBehavior::PreserveAspectRatio, vsplitter::Flags::None);
        vs.add(vsplitter::Panel::Left, panel!("Left,l:1,r:1,t:1,b:1"));
        vs.add(vsplitter::Panel::Right, panel!("Right,l:1,r:1,t:1,b:1"));
        w.add(vs);
        w
    }).run().unwrap();
}

#[test]
fn check_create_procmacro() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state')   
        Screen.Assert(0xD1DEEDEB85046D1)
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(|| {
        let mut w = window!("Test,a:c,w:51,h:10,flags: Sizeable");
        let mut vs = vsplitter!("50%,d:f");
        vs.add(vsplitter::Panel::Left, panel!("Left,l:1,r:1,t:1,b:1"));
        vs.add(vsplitter::Panel::Right, panel!("Right,l:1,r:1,t:1,b:1"));
        w.add(vs);
        w
    }).run().unwrap();
}

#[test]
fn check_keyboard_movement() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state')   
        Screen.Assert(0xE2548C89F72469D9)
        Keyboard.Press(Ctrl+Alt+Left)
        Screen.Paint('2. Left panel smaller by 1')   
        Screen.Assert(0x3A5186CCBBF6BF3D)
        Keyboard.Press(Ctrl+Alt+Right)
        Screen.Paint('3. Back to original state')   
        Screen.Assert(0xE2548C89F72469D9)
        Keyboard.Press(Ctrl+Alt+Left,100)
        Screen.Paint('4. Left most')   
        Screen.Assert(0xB617F953476DE6E2)
        Keyboard.Press(Ctrl+Alt+Right,100)
        Screen.Paint('5. Right most')   
        Screen.Assert(0x1E6CE665E12C30FE)
        Keyboard.Press(Ctrl+Alt+Shift+Left)
        Screen.Paint('6. Left most')   
        Screen.Assert(0xB617F953476DE6E2)
        Keyboard.Press(Ctrl+Alt+Shift+Right)
        Screen.Paint('7. Right most')   
        Screen.Assert(0x1E6CE665E12C30FE)
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(|| {
        let mut w = window!("Test,a:c,w:50,h:10,flags: Sizeable");
        let mut vs = VSplitter::new(24, layout!("d:f"), vsplitter::ResizeBehavior::PreserveAspectRatio, vsplitter::Flags::None);
        vs.set_min_width(vsplitter::Panel::Left, 5);
        vs.set_min_width(vsplitter::Panel::Right, 5);
        vs.add(vsplitter::Panel::Left, panel!("Left,l:1,r:1,t:1,b:1"));
        vs.add(vsplitter::Panel::Right, panel!("Right,l:1,r:1,t:1,b:1"));
        w.add(vs);
        w
    }).run().unwrap();
}

#[test]
fn check_keyboard_movement_with_procmacro() {
    let script = "
        { screen.visible = false }
        Screen.Paint('Initial state')   
        Screen.Assert(0xE2548C89F72469D9)
        Keyboard.Press(Ctrl+Alt+Left)
        Screen.Paint('2. Left panel smaller by 1')   
        Screen.Assert(0x3A5186CCBBF6BF3D)
        Keyboard.Press(Ctrl+Alt+Right)
        Screen.Paint('3. Back to original state')   
        Screen.Assert(0xE2548C89F72469D9)
        Keyboard.Press(Ctrl+Alt+Left,100)
        Screen.Paint('4. Left most')   
        Screen.Assert(0xB617F953476DE6E2)
        Keyboard.Press(Ctrl+Alt+Right,100)
        Screen.Paint('5. Right most')   
        Screen.Assert(0x1E6CE665E12C30FE)
        Keyboard.Press(Ctrl+Alt+Shift+Left)
        Screen.Paint('6. Left most')   
        Screen.Assert(0xB617F953476DE6E2)
        Keyboard.Press(Ctrl+Alt+Shift+Right)
        Screen.Paint('7. Right most')   
        Screen.Assert(0x1E6CE665E12C30FE)
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(|| {
        let mut w = window!("Test,a:c,w:50,h:10,flags: Sizeable");
        let mut vs = vsplitter!("pos:24,d:f,mlw:5,min-right-width:5");
        vs.add(vsplitter::Panel::Left, panel!("Left,l:1,r:1,t:1,b:1"));
        vs.add(vsplitter::Panel::Right, panel!("Right,l:1,r:1,t:1,b:1"));
        w.add(vs);
        w
    }).run().unwrap();
}

#[test]
fn check_mouse_buttons() {
    let script = "
        { screen.visible = false }        
        Screen.Paint('Initial state')   
        Screen.Assert(0xE2548C89F72469D9)
        Mouse.Click(30,2,left)
        Screen.Paint('2. Left most')   
        Screen.Assert(0xB617F953476DE6E2)
        Mouse.Click(11,3,left)
        Screen.Paint('3. Right most')   
        Screen.Assert(0x1E6CE665E12C30FE)
        Mouse.Click(48,2,left)
        Screen.Paint('4. Left most')   
        Screen.Assert(0xB617F953476DE6E2)
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(|| {
        let mut w = window!("Test,a:c,w:50,h:10,flags: Sizeable");
        let mut vs = VSplitter::new(24, layout!("d:f"), vsplitter::ResizeBehavior::PreserveAspectRatio, vsplitter::Flags::None);
        vs.set_min_width(vsplitter::Panel::Left, 5);
        vs.set_min_width(vsplitter::Panel::Right, 5);
        vs.add(vsplitter::Panel::Left, panel!("Left,l:1,r:1,t:1,b:1"));
        vs.add(vsplitter::Panel::Right, panel!("Right,l:1,r:1,t:1,b:1"));
        w.add(vs);
        w
    }).run().unwrap();
}

#[test]
fn check_mouse_movement() {
    let script = "
        { screen.visible = false }        
        Screen.Paint('Initial state')   
        Screen.Assert(0xE2548C89F72469D9)
        Mouse.Move(30,2)
        Screen.Paint('2. Left Button Hovered')   
        Screen.Assert(0x1904C6CB28C38017)
        Mouse.Move(30,3)
        Screen.Paint('3. Right Button Hovered')   
        Screen.Assert(0xC28A2015A90E8933)
        Mouse.Move(30,5)
        Screen.Paint('4. Splitter bar hovered')   
        Screen.Assert(0x16A315627F3D6011)
        Mouse.Drag(30,5,25,5)
        Screen.Paint('5. Splitter bar moved')   
        Screen.Assert(0xE4252AD91821669D)
        Mouse.Press(25,5,left)
        Screen.Paint('6. Splitter bar pressed')   
        Screen.Assert(0xC2F66E9DABD4BB05)
        Mouse.Move(35,5)
        Screen.Paint('7. Splitter bar pressed (right)')   
        Screen.Assert(0xBB6A43024EE639B5)
        Mouse.Release(35,5,left)
        Screen.Paint('8. Splitter bar hovered')   
        Screen.Assert(0x101F59917065395D)
        Mouse.Move(30,5)
        Screen.Paint('9. Splitter bar not-hovered')   
        Screen.Assert(0x550B43D780CCCBDD)
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(|| {
        let mut w = window!("Test,a:c,w:50,h:10,flags: Sizeable");
        let mut vs = VSplitter::new(24, layout!("d:f"), vsplitter::ResizeBehavior::PreserveAspectRatio, vsplitter::Flags::None);
        vs.set_min_width(vsplitter::Panel::Left, 5);
        vs.set_min_width(vsplitter::Panel::Right, 5);
        vs.add(vsplitter::Panel::Left, panel!("Left,l:1,r:1,t:1,b:1"));
        vs.add(vsplitter::Panel::Right, panel!("Right,l:1,r:1,t:1,b:1"));
        w.add(vs);
        w
    }).run().unwrap();
}

#[test]
fn check_resize_preseve_aspect_ratio_with_percentage() {
    let script = "
        { screen.visible = false }        
        Screen.Paint('1. Initial state')   
        Screen.Assert(0xFC29EDD7475CF785)
        Mouse.Drag(29,9,35,9)
        Screen.Paint('2. Resize - shoule be equal')   
        Screen.Assert(0x864A27821D05F7C1)
        Mouse.Drag(35,9,55,9)
        Screen.Paint('3. Resize - shoule be equal')   
        Screen.Assert(0x916704C680DF8EB9)
        Mouse.Drag(55,9,12,9)
        Screen.Paint('4. Resize - shoule be equal')   
        Screen.Assert(0x218360470FDB6C4B)
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(|| {
        let mut w = window!("Test,x:0,y:0,w:30,h:10,flags: Sizeable");
        let mut vs = VSplitter::new(0.5, layout!("d:f"), vsplitter::ResizeBehavior::PreserveAspectRatio, vsplitter::Flags::None);
        vs.add(vsplitter::Panel::Left, panel!("Left,l:1,r:1,t:1,b:1"));
        vs.add(vsplitter::Panel::Right, panel!("Right,l:1,r:1,t:1,b:1"));
        w.add(vs);
        w
    }).run().unwrap();
}

#[test]
fn check_resize_preseve_aspect_ratio_with_absolute() {
    let script = "
        { screen.visible = false }        
        Screen.Paint('1. Initial state')   
        Screen.Assert(0x83B50620086A8781)
        Mouse.Drag(29,9,35,9)
        Screen.Paint('2. Resize - shoule be equal')   
        Screen.Assert(0x48B702D658DEFE95)
        Mouse.Drag(35,9,55,9)
        Screen.Paint('3. Resize - shoule be equal')   
        Screen.Assert(0x82D6CA2ABD8EF32D)
        Mouse.Drag(55,9,12,9)
        Screen.Paint('4. Resize - shoule be equal')   
        Screen.Assert(0x218360470FDB6C4B)
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(|| {
        let mut w = window!("Test,x:0,y:0,w:30,h:10,flags: Sizeable");
        let mut vs = VSplitter::new(14, layout!("d:f"), vsplitter::ResizeBehavior::PreserveAspectRatio, vsplitter::Flags::None);
        vs.add(vsplitter::Panel::Left, panel!("Left,l:1,r:1,t:1,b:1"));
        vs.add(vsplitter::Panel::Right, panel!("Right,l:1,r:1,t:1,b:1"));
        w.add(vs);
        w
    }).run().unwrap();
}

#[test]
fn check_resize_preseve_left_width_with_absolute() {
    let script = "
        { screen.visible = false }   
        Screen.Paint('1. Initial state')   
        Screen.Assert(0xEA732DB4A58A4F60)
        Mouse.Drag(29,9,35,9)
        Screen.Paint('2. Resize - spliter shoudl be on y:11')   
        Screen.Assert(0x971EF480BA94C0E0)
        Mouse.Drag(35,9,55,9)
        Screen.Paint('3. Resize - spliter shoudl be on y:11')   
        Screen.Assert(0x45C466224BE23FA8)
        Mouse.Drag(55,9,12,9)
        Screen.Paint('4. Resize - spliter shoudl be on y:11')   
        Screen.Assert(0xE49947996A26F3D9)
        Mouse.Drag(12,9,20,9)
        Screen.Paint('5. Resize - spliter shoudl be on y:11')   
        Screen.Assert(0x3F47B23499481913)
        Keyboard.Press(Ctrl+Alt+Right,3)
        Screen.Paint('6. Resize - spliter should be on y:14')   
        Screen.Assert(0xE1E8086CBBE66296)
        Mouse.Drag(20,9,40,9)
        Screen.Paint('7. Resize - spliter shoudl be on y:14')   
        Screen.Assert(0x8A597962CAAECEBD)
        Mouse.Drag(40,9,18,9)
        Screen.Paint('8. Resize - spliter shoudl be on y:14')   
        Screen.Assert(0x21CB7D3B26848632)
        Mouse.Drag(18,9,10,9)
        Screen.Paint('9. Resize - spliter shoudl be on y:10 (no space to be 14)')   
        Screen.Assert(0x1657F4D7630FA1E3)
        Mouse.Drag(10,9,40,9)
        Screen.Paint('10. Resize - spliter shoudl be on y:14 (again)')   
        Screen.Assert(0x8A597962CAAECEBD)        
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(|| {
        let mut w = window!("Test,x:0,y:0,w:30,h:10,flags: Sizeable");
        let mut vs = VSplitter::new(10, layout!("d:f"), vsplitter::ResizeBehavior::PreserveLeftPanelSize, vsplitter::Flags::None);
        vs.add(vsplitter::Panel::Left, panel!("Left,l:1,r:1,t:1,b:1"));
        vs.add(vsplitter::Panel::Right, panel!("Right,l:1,r:1,t:1,b:1"));
        w.add(vs);
        w
    }).run().unwrap();
}

#[test]
fn check_resize_preseve_left_width_with_percentage() {
    let script = "
        { screen.visible = false } 
        Screen.Paint('1. Initial state')   
        Screen.Assert(0xEA732DB4A58A4F60)
        Mouse.Drag(29,9,35,9)
        Screen.Paint('2. Resize - spliter shoudl be on y:11')   
        Screen.Assert(0x971EF480BA94C0E0)
        Mouse.Drag(35,9,55,9)
        Screen.Paint('3. Resize - spliter shoudl be on y:11')   
        Screen.Assert(0x45C466224BE23FA8)
        Mouse.Drag(55,9,12,9)
        Screen.Paint('4. Resize - spliter shoudl be on y:11')   
        Screen.Assert(0xE49947996A26F3D9)
        Mouse.Drag(12,9,20,9)
        Screen.Paint('5. Resize - spliter shoudl be on y:11')   
        Screen.Assert(0x3F47B23499481913)
        Keyboard.Press(Ctrl+Alt+Right,3)
        Screen.Paint('6. Resize - spliter should be on y:14')   
        Screen.Assert(0xE1E8086CBBE66296)
        Mouse.Drag(20,9,40,9)
        Screen.Paint('7. Resize - spliter shoudl be on y:14')   
        Screen.Assert(0x8A597962CAAECEBD)
        Mouse.Drag(40,9,18,9)
        Screen.Paint('8. Resize - spliter shoudl be on y:14')   
        Screen.Assert(0x21CB7D3B26848632)
        Mouse.Drag(18,9,10,9)
        Screen.Paint('9. Resize - spliter shoudl be on y:10 (no space to be 14)')   
        Screen.Assert(0x1657F4D7630FA1E3)
        Mouse.Drag(10,9,40,9)
        Screen.Paint('10. Resize - spliter shoudl be on y:14 (again)')   
        Screen.Assert(0x8A597962CAAECEBD)
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(|| {
        let mut w = window!("Test,x:0,y:0,w:30,h:10,flags: Sizeable");
        let mut vs = VSplitter::new(0.39, layout!("d:f"), vsplitter::ResizeBehavior::PreserveLeftPanelSize, vsplitter::Flags::None);
        vs.add(vsplitter::Panel::Left, panel!("Left,l:1,r:1,t:1,b:1"));
        vs.add(vsplitter::Panel::Right, panel!("Right,l:1,r:1,t:1,b:1"));
        w.add(vs);
        w
    }).run().unwrap();
}

#[test]
fn check_resize_preseve_right_width_with_absolute() {
    let script = "
        { screen.visible = false }   
        Screen.Paint('1. Initial state')   
        Screen.Assert(0x83B50620086A8781)
        Mouse.Drag(29,9,35,9)
        Screen.Paint('2. Resize - spliter shoudl be on y:21')   
        Screen.Assert(0x7234B8AA7BB968E1)
        Mouse.Drag(35,9,55,9)
        Screen.Paint('3. Resize - spliter shoudl be on y:41')   
        Screen.Assert(0x3D4FA1C3B7F1FA59)
        Mouse.Drag(55,9,12,9)
        Screen.Paint('4. Resize - spliter shoudl be on y:1 (no size to fit all)')   
        Screen.Assert(0xCF6BC7E6CC74015F)
        Mouse.Drag(12,9,20,9)
        Screen.Paint('5. Resize - spliter shoudl be on y:6 (now it fits all)')   
        Screen.Assert(0xEA7103FA68F5A792)
        Keyboard.Press(Ctrl+Alt+Right,3)
        Screen.Paint('6. Resize - spliter should be on y:9 (text is R…)')   
        Screen.Assert(0xE6202A06ADD1605D)
        Mouse.Drag(20,9,40,9)
        Screen.Paint('7. Resize - spliter shoudl be on y:29 (text is R…)')   
        Screen.Assert(0xA14CC7CA0646F2)
        Mouse.Drag(40,9,18,9)
        Screen.Paint('8. Resize - spliter shoudl be on y:7 (text is R…)')   
        Screen.Assert(0xE2F190C2883A755)
        Mouse.Drag(18,9,10,9)
        Screen.Paint('9. Resize - spliter shoudl be on y:1 (┌─────┐)')   
        Screen.Assert(0x865FA35240029B3F)
        Mouse.Drag(10,9,40,9)
        Screen.Paint('10. Resize - spliter shoudl be on y:29 (text is R…)')   
        Screen.Assert(0xA14CC7CA0646F2)        
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(|| {
        let mut w = window!("Test,x:0,y:0,w:30,h:10,flags: Sizeable");
        let mut vs = VSplitter::new(14, layout!("d:f"), vsplitter::ResizeBehavior::PreserveRightPanelSize, vsplitter::Flags::None);
        vs.add(vsplitter::Panel::Left, panel!("Left,l:1,r:1,t:1,b:1"));
        vs.add(vsplitter::Panel::Right, panel!("Right,l:1,r:1,t:1,b:1"));
        w.add(vs);
        w
    }).run().unwrap();
}

#[test]
fn check_resize_preseve_right_width_with_percentage() {
    let script = "
        { screen.visible = false }   
        Screen.Paint('1. Initial state')   
        Screen.Assert(0x83B50620086A8781)
        Mouse.Drag(29,9,35,9)
        Screen.Paint('2. Resize - spliter shoudl be on y:21')   
        Screen.Assert(0x7234B8AA7BB968E1)
        Mouse.Drag(35,9,55,9)
        Screen.Paint('3. Resize - spliter shoudl be on y:41')   
        Screen.Assert(0x3D4FA1C3B7F1FA59)
        Mouse.Drag(55,9,12,9)
        Screen.Paint('4. Resize - spliter shoudl be on y:1 (no size to fit all)')   
        Screen.Assert(0xCF6BC7E6CC74015F)
        Mouse.Drag(12,9,20,9)
        Screen.Paint('5. Resize - spliter shoudl be on y:6 (now it fits all)')   
        Screen.Assert(0xEA7103FA68F5A792)
        Keyboard.Press(Ctrl+Alt+Right,3)
        Screen.Paint('6. Resize - spliter should be on y:9 (text is R…)')   
        Screen.Assert(0xE6202A06ADD1605D)
        Mouse.Drag(20,9,40,9)
        Screen.Paint('7. Resize - spliter shoudl be on y:29 (text is R…)')   
        Screen.Assert(0xA14CC7CA0646F2)
        Mouse.Drag(40,9,18,9)
        Screen.Paint('8. Resize - spliter shoudl be on y:7 (text is R…)')   
        Screen.Assert(0xE2F190C2883A755)
        Mouse.Drag(18,9,10,9)
        Screen.Paint('9. Resize - spliter shoudl be on y:1 (┌─────┐)')   
        Screen.Assert(0x865FA35240029B3F)
        Mouse.Drag(10,9,40,9)
        Screen.Paint('10. Resize - spliter shoudl be on y:29 (text is R…)')   
        Screen.Assert(0xA14CC7CA0646F2)        
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(|| {
        let mut w = window!("Test,x:0,y:0,w:30,h:10,flags: Sizeable");
        let mut vs = VSplitter::new(0.55, layout!("d:f"), vsplitter::ResizeBehavior::PreserveRightPanelSize, vsplitter::Flags::None);
        vs.add(vsplitter::Panel::Left, panel!("Left,l:1,r:1,t:1,b:1"));
        vs.add(vsplitter::Panel::Right, panel!("Right,l:1,r:1,t:1,b:1"));
        w.add(vs);
        w
    }).run().unwrap();
}

#[test]
fn check_scrollbars() {
    static CNN: &str = "
A Convolutional Neural Network (CNN) is a type of deep learning neural network commonly used for analyzing visual imagery. Here's a breakdown of how a CNN works:
1. Convolutional Layer
Convolution Operation: The primary feature of this layer is the convolution operation, which involves a filter (or kernel) sliding over the input image to produce a feature map. Each filter detects a specific feature such as edges, textures, or colors.
Activation Function: After the convolution operation, an activation function (typically ReLU) is applied to introduce non-linearity into the model.
2. Pooling Layer
Purpose: The pooling layer reduces the spatial dimensions (width and height) of the feature maps, which helps in reducing the computational complexity and also helps in making the detection invariant to small translations in the input image.
Types: The most common pooling operation is max pooling, which takes the maximum value in each patch of the feature map.
3. Stacking Layers
Multiple convolutional and pooling layers are stacked together, allowing the network to learn hierarchical features. Early layers learn low-level features (e.g., edges), while deeper layers learn high-level features (e.g., objects or faces).
    ";
    let script = "
        { screen.visible = false }   
        Screen.Paint('1. Initial state')   
        Screen.Assert(0xACEBB5D97674A67B)
        Mouse.Move(12,9)
        Screen.Paint('2. Focus on horizontal scrollbar button')   
        Screen.Assert(0xBF5BED8F09F85A92)
        Mouse.Move(59,9)
        Screen.Paint('3. Focus on window resize grip')   
        Screen.Assert(0xA83215BE2822661A)
        Mouse.Move(59,8)
        Screen.Paint('4. Focus on vertical scrollbar button down')   
        Screen.Assert(0x484A7B8722FDBE50)
        Mouse.Click(59,8,left)
        Screen.Paint('5. Text scroll down one line')   
        Screen.Assert(0x2E9D6FA2E04D9AE7)
        Mouse.Click(30,9,left)
        Screen.Paint('6. Text scroll to the left')   
        Screen.Assert(0xD318E759299D18DA)
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(|| {
        let mut w = window!("Test,x:0,y:0,w:60,h:10,flags: Sizeable");
        let mut vs = VSplitter::new(5, layout!("d:f"), vsplitter::ResizeBehavior::PreserveRightPanelSize, vsplitter::Flags::None);
        let mut c = canvas!("'80x300',d:f,flags=ScrollBars,lsm:3,tsm:1");
        let s = c.drawing_surface_mut();
        s.write_string(0, 0, CNN, CharAttribute::with_color(Color::White, Color::Black), true);
        vs.add(vsplitter::Panel::Right, c);
        w.add(vs);
        w
    }).run().unwrap();
}


#[test]
fn check_mouse_wheel_and_doubleclicked() {
    let script = "
        { screen.visible = false }
        // ┌─ Left ─────────────┐
        // ┌─ Right ────────────┐
        Screen.Paint('1. Initial state')   
        Screen.Assert(0xD1DEEDEB85046D1)
        Mouse.Scroll(30,8,left,1)
        Screen.Paint('2. Nothing changes')   
        Screen.Assert(0x7DAA05CFF05C4721)
        Mouse.DoubleClick(30,8,left)
        Screen.Paint('3. Nothing changes')   
        Screen.Assert(0x7DAA05CFF05C4721)
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(|| {
        let mut w = window!("Test,a:c,w:51,h:10,flags: Sizeable");
        let mut vs = VSplitter::new(0.5, layout!("d:f"), vsplitter::ResizeBehavior::PreserveAspectRatio, vsplitter::Flags::None);
        vs.add(vsplitter::Panel::Left, panel!("Left,l:1,r:1,t:1,b:1"));
        vs.add(vsplitter::Panel::Right, panel!("Right,l:1,r:1,t:1,b:1"));
        w.add(vs);
        w
    }).run().unwrap();
}

#[test]
fn check_merge_borders() {
    let script = "
        { screen.visible = false }
        // ┌─ Left ─────────────┐
        // ┌─ Right ────────────┐
        Screen.Paint('1.Initial state')   
        Screen.Assert(0xACB83650CE5A2116)
        Mouse.Drag(30,8,40,8);
        Screen.Paint('2.Move to the right')   
        Screen.Assert(0x17D51501F7180D32)
    ";
    App::new().size(Size::new(60, 10)).debug_script(script).window(|| {
        let mut w = window!("Test,a:c,w:51,h:10,flags: Sizeable");
        let mut vs = VSplitter::new(0.5, layout!("d:f"), vsplitter::ResizeBehavior::PreserveAspectRatio, vsplitter::Flags::MergeBorders);
        vs.add(vsplitter::Panel::Left, panel!("Left,l:1,r:1,t:1,b:1"));
        vs.add(vsplitter::Panel::Right, panel!("Right,l:1,r:1,t:1,b:1"));
        w.add(vs);
        w
    }).run().unwrap();
}