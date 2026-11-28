use gpui_kit::component::chart::{CandlestickChart, LineChart};
use gpui_kit::component::*;
use gpui_kit::*;

#[derive(Clone)]
struct Candle {
    date: String,
    open: f64,
    high: f64,
    low: f64,
    close: f64,
}

#[derive(Clone)]
struct LinePoint {
    date: String,
    value: f64,
}

struct CandleApp {
    candles: Vec<Candle>,
    close_line: Vec<LinePoint>,
    sma_fast: Vec<LinePoint>,
    sma_slow: Vec<LinePoint>,
    crossover_note: String,
}

impl CandleApp {
    fn new() -> Self {
        let candles = sample_candles();
        let close_line = candles
            .iter()
            .map(|c| LinePoint {
                date: c.date.clone(),
                value: c.close,
            })
            .collect();
        let sma_fast = sma(&candles, 5);
        let sma_slow = sma(&candles, 10);
        let crossover_note = crossover_note(&sma_fast, &sma_slow);
        Self {
            candles,
            close_line,
            sma_fast,
            sma_slow,
            crossover_note,
        }
    }
}

#[derive(Clone)]
struct SeriesPoint {
    date: String,
    close: f64,
    sma5: f64,
    sma10: f64,
}

impl Render for CandleApp {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let bullish = cx.theme().success;
        let bearish = cx.theme().danger;
        let muted = cx.theme().muted_foreground;
        let fast_color = cx.theme().chart_2;
        let slow_color = cx.theme().chart_3;
        let close_color = cx.theme().chart_1;

        let series: Vec<SeriesPoint> = self
            .close_line
            .iter()
            .enumerate()
            .map(|(i, p)| SeriesPoint {
                date: p.date.clone(),
                close: p.value,
                sma5: self.sma_fast.get(i).map(|x| x.value).unwrap_or(p.value),
                sma10: self.sma_slow.get(i).map(|x| x.value).unwrap_or(p.value),
            })
            .collect();

        div()
            .size_full()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .p_4()
            .v_flex()
            .gap_3()
            .child(
                div()
                    .v_flex()
                    .gap_1()
                    .child(div().text_lg().font_semibold().child("Candlestick + SMA Crossover (dummy data)"))
                    .child(div().text_sm().text_color(muted).child(self.crossover_note.clone())),
            )
            .child(panel(
                "Candlestick",
                cx,
                CandlestickChart::new(self.candles.clone())
                    .x(|d: &Candle| d.date.clone())
                    .open(|d: &Candle| d.open)
                    .high(|d: &Candle| d.high)
                    .low(|d: &Candle| d.low)
                    .close(|d: &Candle| d.close)
                    .bullish(bullish)
                    .bearish(bearish)
                    .tick_margin(2)
                    .tooltip_title(|d: &Candle| format!("Date: {}", d.date).into())
                    .tooltip_value(|d: &Candle, idx, _| {
                        let v = [d.open, d.high, d.low, d.close][idx];
                        format!("{v:.2}").into()
                    })
                    .tooltip_value_color(move |d: &Candle, _, _| {
                        if d.close >= d.open { bullish } else { bearish }
                    }),
            ))
            .child(panel(
                "Close / SMA5 / SMA10 Crossover",
                cx,
                LineChart::new(series)
                    .x(|d: &SeriesPoint| d.date.clone())
                    .y(|d: &SeriesPoint| d.close)
                    .stroke(close_color)
                    .name("Close")
                    .y(|d: &SeriesPoint| d.sma5)
                    .stroke(fast_color)
                    .name("SMA5")
                    .y(|d: &SeriesPoint| d.sma10)
                    .stroke(slow_color)
                    .name("SMA10")
                    .linear()
                    .dot()
                    .tick_margin(2)
                    .y_axis(true)
                    .y_tick_count(4)
                    .grid_dashed(true)
                    .tooltip_title(|d: &SeriesPoint| format!("Date: {}", d.date).into())
                    .tooltip_value(|_, v| format!("{v:.2}").into()),
            ))
            .child(div().text_xs().text_color(muted).child(
                "Hover: tooltip + crosshair. SMA5/SMA10 crossover ditandai di judul atas.",
            ))
    }
}

fn panel(
    title: &str,
    cx: &mut Context<CandleApp>,
    chart: impl IntoElement,
) -> impl IntoElement {
    div()
        .v_flex()
        .gap_2()
        .p_3()
        .border_1()
        .border_color(cx.theme().border)
        .rounded(cx.theme().radius_lg)
        .bg(cx.theme().background)
        .child(div().font_semibold().child(title.to_string()))
        .child(div().flex_1().min_h(px(180.)).child(chart))
}

fn sma(candles: &[Candle], period: usize) -> Vec<LinePoint> {
    candles
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let start = i + 1 - period.min(i + 1);
            let slice = &candles[start..=i];
            let avg = slice.iter().map(|x| x.close).sum::<f64>() / slice.len() as f64;
            LinePoint {
                date: c.date.clone(),
                value: avg,
            }
        })
        .collect()
}

fn crossover_note(fast: &[LinePoint], slow: &[LinePoint]) -> String {
    let mut last = None;
    for i in 1..fast.len().min(slow.len()) {
        let prev = fast[i - 1].value - slow[i - 1].value;
        let now = fast[i].value - slow[i].value;
        if prev <= 0.0 && now > 0.0 {
            last = Some(format!("Golden cross at {}", fast[i].date));
        }
        if prev >= 0.0 && now < 0.0 {
            last = Some(format!("Death cross at {}", fast[i].date));
        }
    }
    last.unwrap_or_else(|| "No crossover detected in sample".into())
}

fn sample_candles() -> Vec<Candle> {
    let closes = [
        102.0, 104.0, 103.0, 105.0, 108.0, 107.0, 109.0, 111.0, 110.0, 112.0,
        115.0, 114.0, 113.0, 111.0, 109.0, 108.0, 106.0, 105.0, 107.0, 109.0,
        111.0, 113.0, 116.0, 118.0, 117.0, 119.0, 121.0, 120.0, 122.0, 124.0,
    ];

    closes
        .iter()
        .enumerate()
        .map(|(i, &close)| {
            let open = close + if i % 3 == 0 { -1.5 } else { 1.0 };
            let high = open.max(close) + 2.0;
            let low = open.min(close) - 2.0;
            Candle {
                date: format!("D{:02}", i + 1),
                open,
                high,
                low,
                close,
            }
        })
        .collect()
}

fn main() {
    gpui_kit::application().run(move |cx| {
        gpui_kit::init(cx);
        let opts = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None,
                size(px(1100.), px(760.)),
                cx,
            ))),
            ..Default::default()
        };
        gpui_kit::open_window(opts, cx, |_, cx| cx.new(|_| CandleApp::new()))
            .expect("failed to open window");
        cx.activate(true);
    });
}
