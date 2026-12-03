use appcui::prelude::*;

const COLORS: [Color; 5] = [Color::Red, Color::Green, Color::Aqua, Color::Yellow, Color::Magenta];

fn main() -> Result<(), appcui::system::Error> {
    App::new()
        .window(|| {
            let mut win = window!("'Horizontal stacked bars',a:c,w:74,h:20");
            let mut chart = HStackedBarChart::<i32>::new(
                layout!("d:f"),
                hstackedbarchart::Flags::ScrollBars | hstackedbarchart::Flags::ShowZeroLineOnXAxis | hstackedbarchart::Flags::DimBarsOnSelection,
            );
            chart.set_default_bar_height(1);
            chart.set_default_bar_spacing(1);
            chart.set_yaxis_label_mode(hstackedbarchart::YAxisLabelMode::StackLabels);
            let months = [
                ("Jan", [12, 5, 3, 4, -3]),
                ("Feb", [25, 8, 6, 3, 0]),
                ("Mar", [8, 4, 6, 2, -6]),
                ("Apr", [10, 4, 30, 5, -2]),
                ("May", [14, 2, 9, 4, 0]),
                ("Jun", [16, 3, 14, 3, -8]),
                ("Jul", [10, 2, 12, 2, -4]),
                ("Aug", [19, 1, 8, 4, 0]),
                ("Sep", [15, 5, 17, 5, -5]),
                ("Oct", [11, 2, 16, 6, -1]),
                ("Nov", [18, 1, 10, 4, 0]),
                ("Dec", [20, 2, 9, 2, -7]),
            ];
            for (name, values) in months {
                let bars = values
                    .iter()
                    .zip(COLORS)
                    .map(|(value, color)| StackBarBuilder::new(*value).attr(CharAttribute::with_fore_color(color)).build());
                chart.add_stack(BarsStackBuilder::new().label(name).bars(bars).build());
            }
            win.add(chart);
            win
        })
        .run()
}
