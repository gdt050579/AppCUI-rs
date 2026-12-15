use appcui::prelude::*;

fn main() -> Result<(), appcui::system::Error> {
    App::new()
        .window(|| {
            let mut win = window!("'Vertical bars',a:c,w:50,h:20");
            win.add(vbarchart!(
                "i32,d:f,dbw:5,dbs:2,xlabels:BarLabels,flags:ShowZeroLineOnYAxis,values:[
                    {12,label:Jan},
                    {25,label:Feb},
                    {8,label:Mar},
                    {30,label:Apr},
                    {18,label:May}
                ]"
            ));
            win
        })
        .run()
}
