use yew::{function_component, html, Html, Properties};

#[derive(Properties, PartialEq)]
pub struct PieChartProps {
    pub data: Vec<(String, f64)>,
}

#[function_component(PieChart)]
pub fn pie_chart(PieChartProps { data }: &PieChartProps) -> Html {
    //let data = vec![("#777", 10.0), ("#DE5B49",20.0)];
    let sum: f64 = data.iter().map(|(_, value)| value).sum();
    let mut bg_value = String::default();
    let mut thau = 0.0;
    for (index, (color, value)) in data.iter().enumerate() {
        let angle = value * 360.0 / sum;
        if index > 0 {
            bg_value.push_str(",");
        }
        bg_value.push_str(&format!("{} {:.1}deg {:.1}deg", color, thau, thau + angle));
        thau += angle;
    }
    html! {
        <div style={format!("margin:5px;width:170px;height:170px;border-radius: 50%;background-image:conic-gradient({bg_value})")}></div>
    }
}
