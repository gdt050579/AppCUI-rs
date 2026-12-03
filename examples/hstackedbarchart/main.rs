use appcui::prelude::*;

fn main() -> Result<(), appcui::system::Error> {
    App::new()
        .window(|| {
            let mut win = window!("'Horizontal stacked bars',a:c,w:74,h:20");
            win.add(hstackedbarchart!(
                "i32,
                 d:f,
                 flags: ScrollBars+ShowZeroLineOnXAxis+DimBarsOnSelection,
                 dbh: 1,
                 dbs: 1,
                 ylabels: StackLabels,
                 stacks: [
                    {Jan, bars: [{12, attr: red}, {5, attr: green}, {3, attr: aqua}, {4, attr: yellow}, {-3, attr: magenta}]},
                    {Feb, bars: [{25, attr: red}, {8, attr: green}, {6, attr: aqua}, {3, attr: yellow}, {0, attr: magenta}]},
                    {Mar, bars: [{8, attr: red}, {4, attr: green}, {6, attr: aqua}, {2, attr: yellow}, {-6, attr: magenta}]},
                    {Apr, bars: [{10, attr: red}, {4, attr: green}, {30, attr: aqua}, {5, attr: yellow}, {-2, attr: magenta}]},
                    {May, bars: [{14, attr: red}, {2, attr: green}, {9, attr: aqua}, {4, attr: yellow}, {0, attr: magenta}]},
                    {Jun, bars: [{16, attr: red}, {3, attr: green}, {14, attr: aqua}, {3, attr: yellow}, {-8, attr: magenta}]},
                    {Jul, bars: [{10, attr: red}, {2, attr: green}, {12, attr: aqua}, {2, attr: yellow}, {-4, attr: magenta}]},
                    {Aug, bars: [{19, attr: red}, {1, attr: green}, {8, attr: aqua}, {4, attr: yellow}, {0, attr: magenta}]},
                    {Sep, bars: [{15, attr: red}, {5, attr: green}, {17, attr: aqua}, {5, attr: yellow}, {-5, attr: magenta}]},
                    {Oct, bars: [{11, attr: red}, {2, attr: green}, {16, attr: aqua}, {6, attr: yellow}, {-1, attr: magenta}]},
                    {Nov, bars: [{18, attr: red}, {1, attr: green}, {10, attr: aqua}, {4, attr: yellow}, {0, attr: magenta}]},
                    {Dec, bars: [{20, attr: red}, {2, attr: green}, {9, attr: aqua}, {2, attr: yellow}, {-7, attr: magenta}]}
                ]"
            ));
            win
        })
        .run()
}
