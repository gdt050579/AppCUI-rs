use appcui::graphics::Size;

#[derive(Clone)]
pub(crate) struct Params {
    pub(crate) times: u32,
    pub(crate) filter: String,
    pub(crate) screen_size: Size,
    pub(crate) show_screen: bool,
    pub(crate) elements_count: u32,
    pub(crate) output_file: Option<String>,
    pub(crate) backend: Option<appcui::backend::Type>,
    pub(crate) use_terminal_screen_size: bool,
}
impl Params {
    pub(crate) fn new(args: &[String]) -> Result<Self, String> {
        let mut me = Self {
            times: 10,
            filter: String::new(),
            screen_size: Size::new(180, 60),
            show_screen: false,
            elements_count: 50,
            output_file: None,
            backend: None,
            use_terminal_screen_size: false,
        };
        let mut index = 1; // first argument is the command
        while index < args.len() {
            let arg = args[index].as_str();
            match arg {
                "--times" => {
                    me.times = Self::parse_times(args, index + 1)?;
                    index += 2;
                }
                "--filter" => {
                    me.filter = Self::parse_filter(args, index + 1)?;
                    index += 2;
                }
                "--screen-size" => {
                    me.screen_size = Self::parse_screen_size(args, index + 1)?;
                    index += 2;
                }
                "--show-screen" => {
                    me.show_screen = true;
                    index += 1;
                }
                "--elements-count" => {
                    me.elements_count = Self::parse_elements_count(args, index + 1)?;
                    index += 2;
                }
                "--output-file" => {
                    me.output_file = Some(Self::parse_output_file(args, index + 1)?);
                    index += 2;
                }
                "--backend" => {
                    me.backend = Some(Self::parse_backend(args, index + 1)?);
                    index += 2;
                }
                "--use-terminal-screen-size" => {
                    me.use_terminal_screen_size = true;
                    index += 1;
                }
                _ => {
                    return Err(format!("Unknown argument: {}", arg));
                }
            }
        }

        Ok(me)
    }
    fn parse_times(arg: &[String], index: usize) -> Result<u32, String> {
        if index >= arg.len() {
            return Err("Missing argument for --times".to_string());
        }
        let value = arg[index].parse::<u32>().map_err(|e| e.to_string())?;
        if value == 0 {
            return Err("Times must be greater than 0".to_string());
        }
        Ok(value)
    }
    fn parse_filter(arg: &[String], index: usize) -> Result<String, String> {
        if index >= arg.len() {
            return Err("Missing argument for --filter".to_string());
        }
        Ok(arg[index].clone())
    }
    fn parse_screen_size(arg: &[String], index: usize) -> Result<Size, String> {
        if index >= arg.len() {
            return Err("Missing argument for --screen-size".to_string());
        }
        if arg[index].contains('x') {
            let (w, h) = arg[index].split_once('x').unwrap();
            let width = w.parse::<u32>().map_err(|e| e.to_string())?;
            let height = h.parse::<u32>().map_err(|e| e.to_string())?;
            if (width == 0) || (height == 0) || (width > 1000) || (height > 1000) {
                return Err("Screen size (width or height) must be between 1 and 1000".to_string());
            }
            Ok(Size::new(width, height))
        } else {
            Err("Screen size must be in the format WIDTHxHEIGHT (e.g. 180x60)".to_string())
        }
    }
    fn parse_elements_count(arg: &[String], index: usize) -> Result<u32, String> {
        if index >= arg.len() {
            return Err("Missing argument for --elements-count".to_string());
        }
        let value = arg[index].parse::<u32>().map_err(|e| e.to_string())?;
        if value == 0 {
            return Err("Elements count must be greater than 0".to_string());
        }
        Ok(value)
    }
    fn parse_output_file(arg: &[String], index: usize) -> Result<String, String> {
        if index >= arg.len() {
            return Err("Missing argument for --output-file".to_string());
        }
        Ok(arg[index].clone())
    }
    fn parse_backend(arg: &[String], index: usize) -> Result<appcui::backend::Type, String> {
        if index >= arg.len() {
            return Err("Missing argument for --backend".to_string());
        }
        match arg[index].as_str() {
            #[cfg(target_os = "windows")]
            "windows-console" => Ok(appcui::backend::Type::WindowsConsole),
            #[cfg(target_os = "windows")]
            "windows-vt" => Ok(appcui::backend::Type::WindowsVT),
            #[cfg(target_family = "unix")]
            "termios" => Ok(appcui::backend::Type::Termios),
            // #[cfg(target_os = "linux")]
            // "ncurses" => Ok(appcui::backend::Type::Ncurses),
            "crossterm" => Ok(appcui::backend::Type::CrossTerm),
            _ => Err(format!("Unknown backend: {}", arg[index])),
        }
    }
}
