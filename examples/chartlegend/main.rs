use appcui::prelude::*;

fn main() -> Result<(), appcui::system::Error> {
    App::new()
        .window(|| {
            let mut win = window!("'Chart legend',a:c,w:50,h:14");
            // the first three entries have the same automatic colors as the segments of the chart
            win.add(usagechart!("x:1,y:1,w:46,h:1,segments:[{50,CPU},{30,GPU},{20,RAM}]"));
            win.add(chartlegend!(
                "x:1,y:3,w:46,h:1,entries:[
                    {CPU, description: 'Processor usage'},
                    {GPU, description: 'Graphics card usage'},
                    {RAM, description: 'Memory usage'}
                ]"
            ));
            win.add(chartlegend!("x:1,y:5,w:46,h:2,arrangement:Grid(3),entries:[Jan,Feb,Mar,Apr,May,Jun]"));
            win.add(chartlegend!(
                "x:1,y:8,w:46,h:3,arrangement:Column,text-color:yellow,entries:[
                    {Duck, marker: '🦆'},
                    {Horse, marker: '🐎'},
                    {January, marker: '▒▒', color: aqua}
                ]"
            ));
            win
        })
        .run()
}
