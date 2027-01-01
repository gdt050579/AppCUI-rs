//! The 244 emoji between U+1F90C and U+1F9FF.
//!
//! The window keeps its own list (symbol, name, category and color for each emoji) and
//! serves it to the list box through `on_items_requested`. Each item has a check box,
//! a large icon (the emoji itself) and a description of 1, 2 or 3 lines.
//!
//! The terminal must use a font that can draw emoji.

use appcui::prelude::*;
use std::ops::Range;

#[derive(Copy, Clone, PartialEq, Eq)]
enum Category {
    Faces,
    Hearts,
    Hands,
    Body,
    People,
    Animals,
    Food,
    Activities,
    Clothing,
    Objects,
    Components,
}

impl Category {
    fn name(&self) -> &'static str {
        match self {
            Category::Faces => "Faces",
            Category::Hearts => "Hearts",
            Category::Hands => "Hands",
            Category::Body => "Body",
            Category::People => "People",
            Category::Animals => "Animals & nature",
            Category::Food => "Food & drink",
            Category::Activities => "Activities",
            Category::Clothing => "Clothing",
            Category::Objects => "Objects",
            Category::Components => "Emoji components",
        }
    }

    // `None` means the normal text color of the list
    fn color(&self) -> Option<Color> {
        match self {
            Category::Faces => Some(Color::Yellow),
            Category::Hearts => Some(Color::Red),
            Category::Hands => Some(Color::Olive),
            Category::Body => Some(Color::Silver),
            Category::People => Some(Color::Aqua),
            Category::Animals => Some(Color::Green),
            Category::Food => Some(Color::Pink),
            Category::Activities => Some(Color::Blue),
            Category::Clothing => Some(Color::Teal),
            Category::Objects => None,
            Category::Components => Some(Color::Gray),
        }
    }
}

struct Emoji {
    symbol: char,
    name: &'static str,
    category: Category,
}

// the names are the official Unicode character names
const EMOJIS: &[Emoji] = &[
    Emoji { symbol: '\u{1F90C}', name: "Pinched Fingers", category: Category::Hands },
    Emoji { symbol: '\u{1F90D}', name: "White Heart", category: Category::Hearts },
    Emoji { symbol: '\u{1F90E}', name: "Brown Heart", category: Category::Hearts },
    Emoji { symbol: '\u{1F90F}', name: "Pinching Hand", category: Category::Hands },
    Emoji { symbol: '\u{1F910}', name: "Zipper-Mouth Face", category: Category::Faces },
    Emoji { symbol: '\u{1F911}', name: "Money-Mouth Face", category: Category::Faces },
    Emoji { symbol: '\u{1F912}', name: "Face with Thermometer", category: Category::Faces },
    Emoji { symbol: '\u{1F913}', name: "Nerd Face", category: Category::Faces },
    Emoji { symbol: '\u{1F914}', name: "Thinking Face", category: Category::Faces },
    Emoji { symbol: '\u{1F915}', name: "Face with Head-Bandage", category: Category::Faces },
    Emoji { symbol: '\u{1F916}', name: "Robot Face", category: Category::Faces },
    Emoji { symbol: '\u{1F917}', name: "Hugging Face", category: Category::Faces },
    Emoji { symbol: '\u{1F918}', name: "Sign of the Horns", category: Category::Hands },
    Emoji { symbol: '\u{1F919}', name: "Call Me Hand", category: Category::Hands },
    Emoji { symbol: '\u{1F91A}', name: "Raised Back of Hand", category: Category::Hands },
    Emoji { symbol: '\u{1F91B}', name: "Left-Facing Fist", category: Category::Hands },
    Emoji { symbol: '\u{1F91C}', name: "Right-Facing Fist", category: Category::Hands },
    Emoji { symbol: '\u{1F91D}', name: "Handshake", category: Category::Hands },
    Emoji { symbol: '\u{1F91E}', name: "Hand with Index and Middle Fingers Crossed", category: Category::Hands },
    Emoji { symbol: '\u{1F91F}', name: "I Love You Hand Sign", category: Category::Hands },
    Emoji { symbol: '\u{1F920}', name: "Face with Cowboy Hat", category: Category::Faces },
    Emoji { symbol: '\u{1F921}', name: "Clown Face", category: Category::Faces },
    Emoji { symbol: '\u{1F922}', name: "Nauseated Face", category: Category::Faces },
    Emoji { symbol: '\u{1F923}', name: "Rolling on the Floor Laughing", category: Category::Faces },
    Emoji { symbol: '\u{1F924}', name: "Drooling Face", category: Category::Faces },
    Emoji { symbol: '\u{1F925}', name: "Lying Face", category: Category::Faces },
    Emoji { symbol: '\u{1F926}', name: "Face Palm", category: Category::Faces },
    Emoji { symbol: '\u{1F927}', name: "Sneezing Face", category: Category::Faces },
    Emoji { symbol: '\u{1F928}', name: "Face with One Eyebrow Raised", category: Category::Faces },
    Emoji { symbol: '\u{1F929}', name: "Grinning Face with Star Eyes", category: Category::Faces },
    Emoji { symbol: '\u{1F92A}', name: "Grinning Face with One Large and One Small Eye", category: Category::Faces },
    Emoji { symbol: '\u{1F92B}', name: "Face with Finger Covering Closed Lips", category: Category::Faces },
    Emoji { symbol: '\u{1F92C}', name: "Serious Face with Symbols Covering Mouth", category: Category::Faces },
    Emoji { symbol: '\u{1F92D}', name: "Smiling Face with Smiling Eyes and Hand Covering Mouth", category: Category::Faces },
    Emoji { symbol: '\u{1F92E}', name: "Face with Open Mouth Vomiting", category: Category::Faces },
    Emoji { symbol: '\u{1F92F}', name: "Shocked Face with Exploding Head", category: Category::Faces },
    Emoji { symbol: '\u{1F930}', name: "Pregnant Woman", category: Category::People },
    Emoji { symbol: '\u{1F931}', name: "Breast-Feeding", category: Category::People },
    Emoji { symbol: '\u{1F932}', name: "Palms Up Together", category: Category::Hands },
    Emoji { symbol: '\u{1F933}', name: "Selfie", category: Category::Hands },
    Emoji { symbol: '\u{1F934}', name: "Prince", category: Category::People },
    Emoji { symbol: '\u{1F935}', name: "Man in Tuxedo", category: Category::People },
    Emoji { symbol: '\u{1F936}', name: "Mother Christmas", category: Category::People },
    Emoji { symbol: '\u{1F937}', name: "Shrug", category: Category::People },
    Emoji { symbol: '\u{1F938}', name: "Person Doing Cartwheel", category: Category::Activities },
    Emoji { symbol: '\u{1F939}', name: "Juggling", category: Category::Activities },
    Emoji { symbol: '\u{1F93A}', name: "Fencer", category: Category::Activities },
    Emoji { symbol: '\u{1F93B}', name: "Modern Pentathlon", category: Category::Activities },
    Emoji { symbol: '\u{1F93C}', name: "Wrestlers", category: Category::Activities },
    Emoji { symbol: '\u{1F93D}', name: "Water Polo", category: Category::Activities },
    Emoji { symbol: '\u{1F93E}', name: "Handball", category: Category::Activities },
    Emoji { symbol: '\u{1F93F}', name: "Diving Mask", category: Category::Activities },
    Emoji { symbol: '\u{1F940}', name: "Wilted Flower", category: Category::Animals },
    Emoji { symbol: '\u{1F941}', name: "Drum with Drumsticks", category: Category::Activities },
    Emoji { symbol: '\u{1F942}', name: "Clinking Glasses", category: Category::Food },
    Emoji { symbol: '\u{1F943}', name: "Tumbler Glass", category: Category::Food },
    Emoji { symbol: '\u{1F944}', name: "Spoon", category: Category::Food },
    Emoji { symbol: '\u{1F945}', name: "Goal Net", category: Category::Activities },
    Emoji { symbol: '\u{1F946}', name: "Rifle", category: Category::Objects },
    Emoji { symbol: '\u{1F947}', name: "First Place Medal", category: Category::Activities },
    Emoji { symbol: '\u{1F948}', name: "Second Place Medal", category: Category::Activities },
    Emoji { symbol: '\u{1F949}', name: "Third Place Medal", category: Category::Activities },
    Emoji { symbol: '\u{1F94A}', name: "Boxing Glove", category: Category::Activities },
    Emoji { symbol: '\u{1F94B}', name: "Martial Arts Uniform", category: Category::Activities },
    Emoji { symbol: '\u{1F94C}', name: "Curling Stone", category: Category::Activities },
    Emoji { symbol: '\u{1F94D}', name: "Lacrosse Stick and Ball", category: Category::Activities },
    Emoji { symbol: '\u{1F94E}', name: "Softball", category: Category::Activities },
    Emoji { symbol: '\u{1F94F}', name: "Flying Disc", category: Category::Activities },
    Emoji { symbol: '\u{1F950}', name: "Croissant", category: Category::Food },
    Emoji { symbol: '\u{1F951}', name: "Avocado", category: Category::Food },
    Emoji { symbol: '\u{1F952}', name: "Cucumber", category: Category::Food },
    Emoji { symbol: '\u{1F953}', name: "Bacon", category: Category::Food },
    Emoji { symbol: '\u{1F954}', name: "Potato", category: Category::Food },
    Emoji { symbol: '\u{1F955}', name: "Carrot", category: Category::Food },
    Emoji { symbol: '\u{1F956}', name: "Baguette Bread", category: Category::Food },
    Emoji { symbol: '\u{1F957}', name: "Green Salad", category: Category::Food },
    Emoji { symbol: '\u{1F958}', name: "Shallow Pan of Food", category: Category::Food },
    Emoji { symbol: '\u{1F959}', name: "Stuffed Flatbread", category: Category::Food },
    Emoji { symbol: '\u{1F95A}', name: "Egg", category: Category::Food },
    Emoji { symbol: '\u{1F95B}', name: "Glass of Milk", category: Category::Food },
    Emoji { symbol: '\u{1F95C}', name: "Peanuts", category: Category::Food },
    Emoji { symbol: '\u{1F95D}', name: "Kiwifruit", category: Category::Food },
    Emoji { symbol: '\u{1F95E}', name: "Pancakes", category: Category::Food },
    Emoji { symbol: '\u{1F95F}', name: "Dumpling", category: Category::Food },
    Emoji { symbol: '\u{1F960}', name: "Fortune Cookie", category: Category::Food },
    Emoji { symbol: '\u{1F961}', name: "Takeout Box", category: Category::Food },
    Emoji { symbol: '\u{1F962}', name: "Chopsticks", category: Category::Food },
    Emoji { symbol: '\u{1F963}', name: "Bowl with Spoon", category: Category::Food },
    Emoji { symbol: '\u{1F964}', name: "Cup with Straw", category: Category::Food },
    Emoji { symbol: '\u{1F965}', name: "Coconut", category: Category::Food },
    Emoji { symbol: '\u{1F966}', name: "Broccoli", category: Category::Food },
    Emoji { symbol: '\u{1F967}', name: "Pie", category: Category::Food },
    Emoji { symbol: '\u{1F968}', name: "Pretzel", category: Category::Food },
    Emoji { symbol: '\u{1F969}', name: "Cut of Meat", category: Category::Food },
    Emoji { symbol: '\u{1F96A}', name: "Sandwich", category: Category::Food },
    Emoji { symbol: '\u{1F96B}', name: "Canned Food", category: Category::Food },
    Emoji { symbol: '\u{1F96C}', name: "Leafy Green", category: Category::Food },
    Emoji { symbol: '\u{1F96D}', name: "Mango", category: Category::Food },
    Emoji { symbol: '\u{1F96E}', name: "Moon Cake", category: Category::Food },
    Emoji { symbol: '\u{1F96F}', name: "Bagel", category: Category::Food },
    Emoji { symbol: '\u{1F970}', name: "Smiling Face with Smiling Eyes and Three Hearts", category: Category::Faces },
    Emoji { symbol: '\u{1F971}', name: "Yawning Face", category: Category::Faces },
    Emoji { symbol: '\u{1F972}', name: "Smiling Face with Tear", category: Category::Faces },
    Emoji { symbol: '\u{1F973}', name: "Face with Party Horn and Party Hat", category: Category::Faces },
    Emoji { symbol: '\u{1F974}', name: "Face with Uneven Eyes and Wavy Mouth", category: Category::Faces },
    Emoji { symbol: '\u{1F975}', name: "Overheated Face", category: Category::Faces },
    Emoji { symbol: '\u{1F976}', name: "Freezing Face", category: Category::Faces },
    Emoji { symbol: '\u{1F977}', name: "Ninja", category: Category::People },
    Emoji { symbol: '\u{1F978}', name: "Disguised Face", category: Category::Faces },
    Emoji { symbol: '\u{1F979}', name: "Face Holding Back Tears", category: Category::Faces },
    Emoji { symbol: '\u{1F97A}', name: "Face with Pleading Eyes", category: Category::Faces },
    Emoji { symbol: '\u{1F97B}', name: "Sari", category: Category::Clothing },
    Emoji { symbol: '\u{1F97C}', name: "Lab Coat", category: Category::Clothing },
    Emoji { symbol: '\u{1F97D}', name: "Goggles", category: Category::Clothing },
    Emoji { symbol: '\u{1F97E}', name: "Hiking Boot", category: Category::Clothing },
    Emoji { symbol: '\u{1F97F}', name: "Flat Shoe", category: Category::Clothing },
    Emoji { symbol: '\u{1F980}', name: "Crab", category: Category::Animals },
    Emoji { symbol: '\u{1F981}', name: "Lion Face", category: Category::Animals },
    Emoji { symbol: '\u{1F982}', name: "Scorpion", category: Category::Animals },
    Emoji { symbol: '\u{1F983}', name: "Turkey", category: Category::Animals },
    Emoji { symbol: '\u{1F984}', name: "Unicorn Face", category: Category::Animals },
    Emoji { symbol: '\u{1F985}', name: "Eagle", category: Category::Animals },
    Emoji { symbol: '\u{1F986}', name: "Duck", category: Category::Animals },
    Emoji { symbol: '\u{1F987}', name: "Bat", category: Category::Animals },
    Emoji { symbol: '\u{1F988}', name: "Shark", category: Category::Animals },
    Emoji { symbol: '\u{1F989}', name: "Owl", category: Category::Animals },
    Emoji { symbol: '\u{1F98A}', name: "Fox Face", category: Category::Animals },
    Emoji { symbol: '\u{1F98B}', name: "Butterfly", category: Category::Animals },
    Emoji { symbol: '\u{1F98C}', name: "Deer", category: Category::Animals },
    Emoji { symbol: '\u{1F98D}', name: "Gorilla", category: Category::Animals },
    Emoji { symbol: '\u{1F98E}', name: "Lizard", category: Category::Animals },
    Emoji { symbol: '\u{1F98F}', name: "Rhinoceros", category: Category::Animals },
    Emoji { symbol: '\u{1F990}', name: "Shrimp", category: Category::Animals },
    Emoji { symbol: '\u{1F991}', name: "Squid", category: Category::Animals },
    Emoji { symbol: '\u{1F992}', name: "Giraffe Face", category: Category::Animals },
    Emoji { symbol: '\u{1F993}', name: "Zebra Face", category: Category::Animals },
    Emoji { symbol: '\u{1F994}', name: "Hedgehog", category: Category::Animals },
    Emoji { symbol: '\u{1F995}', name: "Sauropod", category: Category::Animals },
    Emoji { symbol: '\u{1F996}', name: "T-Rex", category: Category::Animals },
    Emoji { symbol: '\u{1F997}', name: "Cricket", category: Category::Animals },
    Emoji { symbol: '\u{1F998}', name: "Kangaroo", category: Category::Animals },
    Emoji { symbol: '\u{1F999}', name: "Llama", category: Category::Animals },
    Emoji { symbol: '\u{1F99A}', name: "Peacock", category: Category::Animals },
    Emoji { symbol: '\u{1F99B}', name: "Hippopotamus", category: Category::Animals },
    Emoji { symbol: '\u{1F99C}', name: "Parrot", category: Category::Animals },
    Emoji { symbol: '\u{1F99D}', name: "Raccoon", category: Category::Animals },
    Emoji { symbol: '\u{1F99E}', name: "Lobster", category: Category::Animals },
    Emoji { symbol: '\u{1F99F}', name: "Mosquito", category: Category::Animals },
    Emoji { symbol: '\u{1F9A0}', name: "Microbe", category: Category::Animals },
    Emoji { symbol: '\u{1F9A1}', name: "Badger", category: Category::Animals },
    Emoji { symbol: '\u{1F9A2}', name: "Swan", category: Category::Animals },
    Emoji { symbol: '\u{1F9A3}', name: "Mammoth", category: Category::Animals },
    Emoji { symbol: '\u{1F9A4}', name: "Dodo", category: Category::Animals },
    Emoji { symbol: '\u{1F9A5}', name: "Sloth", category: Category::Animals },
    Emoji { symbol: '\u{1F9A6}', name: "Otter", category: Category::Animals },
    Emoji { symbol: '\u{1F9A7}', name: "Orangutan", category: Category::Animals },
    Emoji { symbol: '\u{1F9A8}', name: "Skunk", category: Category::Animals },
    Emoji { symbol: '\u{1F9A9}', name: "Flamingo", category: Category::Animals },
    Emoji { symbol: '\u{1F9AA}', name: "Oyster", category: Category::Animals },
    Emoji { symbol: '\u{1F9AB}', name: "Beaver", category: Category::Animals },
    Emoji { symbol: '\u{1F9AC}', name: "Bison", category: Category::Animals },
    Emoji { symbol: '\u{1F9AD}', name: "Seal", category: Category::Animals },
    Emoji { symbol: '\u{1F9AE}', name: "Guide Dog", category: Category::Animals },
    Emoji { symbol: '\u{1F9AF}', name: "Probing Cane", category: Category::Objects },
    Emoji { symbol: '\u{1F9B0}', name: "Emoji Component Red Hair", category: Category::Components },
    Emoji { symbol: '\u{1F9B1}', name: "Emoji Component Curly Hair", category: Category::Components },
    Emoji { symbol: '\u{1F9B2}', name: "Emoji Component Bald", category: Category::Components },
    Emoji { symbol: '\u{1F9B3}', name: "Emoji Component White Hair", category: Category::Components },
    Emoji { symbol: '\u{1F9B4}', name: "Bone", category: Category::Body },
    Emoji { symbol: '\u{1F9B5}', name: "Leg", category: Category::Body },
    Emoji { symbol: '\u{1F9B6}', name: "Foot", category: Category::Body },
    Emoji { symbol: '\u{1F9B7}', name: "Tooth", category: Category::Body },
    Emoji { symbol: '\u{1F9B8}', name: "Superhero", category: Category::People },
    Emoji { symbol: '\u{1F9B9}', name: "Supervillain", category: Category::People },
    Emoji { symbol: '\u{1F9BA}', name: "Safety Vest", category: Category::Clothing },
    Emoji { symbol: '\u{1F9BB}', name: "Ear with Hearing Aid", category: Category::Body },
    Emoji { symbol: '\u{1F9BC}', name: "Motorized Wheelchair", category: Category::Objects },
    Emoji { symbol: '\u{1F9BD}', name: "Manual Wheelchair", category: Category::Objects },
    Emoji { symbol: '\u{1F9BE}', name: "Mechanical Arm", category: Category::Body },
    Emoji { symbol: '\u{1F9BF}', name: "Mechanical Leg", category: Category::Body },
    Emoji { symbol: '\u{1F9C0}', name: "Cheese Wedge", category: Category::Food },
    Emoji { symbol: '\u{1F9C1}', name: "Cupcake", category: Category::Food },
    Emoji { symbol: '\u{1F9C2}', name: "Salt Shaker", category: Category::Food },
    Emoji { symbol: '\u{1F9C3}', name: "Beverage Box", category: Category::Food },
    Emoji { symbol: '\u{1F9C4}', name: "Garlic", category: Category::Food },
    Emoji { symbol: '\u{1F9C5}', name: "Onion", category: Category::Food },
    Emoji { symbol: '\u{1F9C6}', name: "Falafel", category: Category::Food },
    Emoji { symbol: '\u{1F9C7}', name: "Waffle", category: Category::Food },
    Emoji { symbol: '\u{1F9C8}', name: "Butter", category: Category::Food },
    Emoji { symbol: '\u{1F9C9}', name: "Mate Drink", category: Category::Food },
    Emoji { symbol: '\u{1F9CA}', name: "Ice Cube", category: Category::Food },
    Emoji { symbol: '\u{1F9CB}', name: "Bubble Tea", category: Category::Food },
    Emoji { symbol: '\u{1F9CC}', name: "Troll", category: Category::People },
    Emoji { symbol: '\u{1F9CD}', name: "Standing Person", category: Category::People },
    Emoji { symbol: '\u{1F9CE}', name: "Kneeling Person", category: Category::People },
    Emoji { symbol: '\u{1F9CF}', name: "Deaf Person", category: Category::People },
    Emoji { symbol: '\u{1F9D0}', name: "Face with Monocle", category: Category::Faces },
    Emoji { symbol: '\u{1F9D1}', name: "Adult", category: Category::People },
    Emoji { symbol: '\u{1F9D2}', name: "Child", category: Category::People },
    Emoji { symbol: '\u{1F9D3}', name: "Older Adult", category: Category::People },
    Emoji { symbol: '\u{1F9D4}', name: "Bearded Person", category: Category::People },
    Emoji { symbol: '\u{1F9D5}', name: "Person with Headscarf", category: Category::People },
    Emoji { symbol: '\u{1F9D6}', name: "Person in Steamy Room", category: Category::People },
    Emoji { symbol: '\u{1F9D7}', name: "Person Climbing", category: Category::People },
    Emoji { symbol: '\u{1F9D8}', name: "Person in Lotus Position", category: Category::People },
    Emoji { symbol: '\u{1F9D9}', name: "Mage", category: Category::People },
    Emoji { symbol: '\u{1F9DA}', name: "Fairy", category: Category::People },
    Emoji { symbol: '\u{1F9DB}', name: "Vampire", category: Category::People },
    Emoji { symbol: '\u{1F9DC}', name: "Merperson", category: Category::People },
    Emoji { symbol: '\u{1F9DD}', name: "Elf", category: Category::People },
    Emoji { symbol: '\u{1F9DE}', name: "Genie", category: Category::People },
    Emoji { symbol: '\u{1F9DF}', name: "Zombie", category: Category::People },
    Emoji { symbol: '\u{1F9E0}', name: "Brain", category: Category::Body },
    Emoji { symbol: '\u{1F9E1}', name: "Orange Heart", category: Category::Hearts },
    Emoji { symbol: '\u{1F9E2}', name: "Billed Cap", category: Category::Clothing },
    Emoji { symbol: '\u{1F9E3}', name: "Scarf", category: Category::Clothing },
    Emoji { symbol: '\u{1F9E4}', name: "Gloves", category: Category::Clothing },
    Emoji { symbol: '\u{1F9E5}', name: "Coat", category: Category::Clothing },
    Emoji { symbol: '\u{1F9E6}', name: "Socks", category: Category::Clothing },
    Emoji { symbol: '\u{1F9E7}', name: "Red Gift Envelope", category: Category::Objects },
    Emoji { symbol: '\u{1F9E8}', name: "Firecracker", category: Category::Activities },
    Emoji { symbol: '\u{1F9E9}', name: "Jigsaw Puzzle Piece", category: Category::Activities },
    Emoji { symbol: '\u{1F9EA}', name: "Test Tube", category: Category::Objects },
    Emoji { symbol: '\u{1F9EB}', name: "Petri Dish", category: Category::Objects },
    Emoji { symbol: '\u{1F9EC}', name: "DNA Double Helix", category: Category::Objects },
    Emoji { symbol: '\u{1F9ED}', name: "Compass", category: Category::Objects },
    Emoji { symbol: '\u{1F9EE}', name: "Abacus", category: Category::Objects },
    Emoji { symbol: '\u{1F9EF}', name: "Fire Extinguisher", category: Category::Objects },
    Emoji { symbol: '\u{1F9F0}', name: "Toolbox", category: Category::Objects },
    Emoji { symbol: '\u{1F9F1}', name: "Brick", category: Category::Objects },
    Emoji { symbol: '\u{1F9F2}', name: "Magnet", category: Category::Objects },
    Emoji { symbol: '\u{1F9F3}', name: "Luggage", category: Category::Objects },
    Emoji { symbol: '\u{1F9F4}', name: "Lotion Bottle", category: Category::Objects },
    Emoji { symbol: '\u{1F9F5}', name: "Spool of Thread", category: Category::Objects },
    Emoji { symbol: '\u{1F9F6}', name: "Ball of Yarn", category: Category::Objects },
    Emoji { symbol: '\u{1F9F7}', name: "Safety Pin", category: Category::Objects },
    Emoji { symbol: '\u{1F9F8}', name: "Teddy Bear", category: Category::Activities },
    Emoji { symbol: '\u{1F9F9}', name: "Broom", category: Category::Objects },
    Emoji { symbol: '\u{1F9FA}', name: "Basket", category: Category::Objects },
    Emoji { symbol: '\u{1F9FB}', name: "Roll of Paper", category: Category::Objects },
    Emoji { symbol: '\u{1F9FC}', name: "Bar of Soap", category: Category::Objects },
    Emoji { symbol: '\u{1F9FD}', name: "Sponge", category: Category::Objects },
    Emoji { symbol: '\u{1F9FE}', name: "Receipt", category: Category::Objects },
    Emoji { symbol: '\u{1F9FF}', name: "Nazar Amulet", category: Category::Objects },
];

// what is sent to the list box for one item
struct Entry {
    text: String,
    attr: Option<CharAttribute>,
    icon: [char; 2],
}

fn build_entries() -> Vec<Entry> {
    EMOJIS
        .iter()
        .enumerate()
        .map(|(index, emoji)| {
            let mut text = String::from(emoji.name);
            // the descriptions have 1, 2 or 3 lines
            if index % 3 >= 1 {
                text.push_str("\n    Category: ");
                text.push_str(emoji.category.name());
            }
            if index % 3 == 2 {
                let mut buffer = [0u8; 4];
                let utf8: Vec<String> = emoji.symbol.encode_utf8(&mut buffer).bytes().map(|b| format!("{b:02X}")).collect();
                text.push_str(&format!("\n    U+{:X}, UTF-8: {}", emoji.symbol as u32, utf8.join(" ")));
            }
            Entry {
                text,
                attr: emoji.category.color().map(CharAttribute::with_fore_color),
                icon: [emoji.symbol, '\0'],
            }
        })
        .collect()
}

#[Window(events = VirtualListBoxEvents)]
pub(crate) struct Win {
    entries: Vec<Entry>,
    list: Handle<VirtualListBox>,
    log: Handle<ListBox>,
}

impl Win {
    pub(crate) fn new() -> Self {
        let entries = build_entries();
        let mut list = VirtualListBox::new(
            entries.len(),
            layout!("l:0,t:0,b:0,w:65%"),
            virtuallistbox::Flags::ScrollBars | virtuallistbox::Flags::CheckBoxes | virtuallistbox::Flags::LargeIcons | virtuallistbox::Flags::MultiLine,
        );
        list.set_max_item_height(3);
        let mut w = Self {
            base: window!("Title:'Emoji (U+1F90C - U+1F9FF)',a:c,w:90%,h:90%,flags:Sizeable"),
            entries,
            list: Handle::None,
            log: Handle::None,
        };
        w.list = w.add(list);
        let mut p = panel!("caption:'Space = check, Enter = action',l:65%,t:0,r:0,b:0,type: TopBar");
        w.log = p.add(listbox!("d:f,flags: ScrollBars+AutoScroll"));
        w.add(p);
        w
    }

    fn log(&mut self, text: String) {
        let h = self.log;
        if let Some(log) = self.control_mut(h) {
            log.add(&text);
        }
    }

    fn count_checked(&self) -> usize {
        self.control(self.list).map(|l| l.count_checked()).unwrap_or(0)
    }
}

impl VirtualListBoxEvents for Win {
    fn on_items_requested(&mut self, handle: Handle<VirtualListBox>, interval: Range<usize>) {
        // `control_mut` borrows the whole window, so move the entries out while they are sent
        let entries = std::mem::take(&mut self.entries);
        if let Some(list) = self.control_mut(handle) {
            for index in interval {
                if let Some(entry) = entries.get(index) {
                    list.update_item_with(index, &entry.text, entry.attr, entry.icon);
                }
            }
        }
        self.entries = entries;
    }

    fn on_item_checked(&mut self, _handle: Handle<VirtualListBox>, index: usize, checked: bool) -> EventProcessStatus {
        let emoji = &EMOJIS[index];
        let state = if checked { "checked" } else { "unchecked" };
        let total = self.count_checked();
        // the log is a ListBox, which does not draw wide characters (emoji) correctly yet
        self.log(format!("{}: {} ({} checked)", emoji.name, state, total));
        EventProcessStatus::Processed
    }

    fn on_all_items_checked(&mut self, _handle: Handle<VirtualListBox>, checked: bool) -> EventProcessStatus {
        let state = if checked { "all checked" } else { "all unchecked" };
        let total = self.count_checked();
        self.log(format!("{} ({} checked)", state, total));
        EventProcessStatus::Processed
    }

    fn on_item_action(&mut self, _handle: Handle<VirtualListBox>, index: usize) -> EventProcessStatus {
        let emoji = &EMOJIS[index];
        self.log(format!("{} - {} (U+{:X})", emoji.name, emoji.category.name(), emoji.symbol as u32));
        EventProcessStatus::Processed
    }
}
