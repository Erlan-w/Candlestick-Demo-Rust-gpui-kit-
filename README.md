# Candlestick Demo (Rust + gpui-kit)

Demo aplikasi desktop Rust untuk menampilkan **chart candlestick** dengan **SMA crossover** dan **tooltip/crosshair** interaktif menggunakan [`gpui-kit`](https://gpui-kit.com/). Proyek ini memakai **data dummy** (hardcoded) dan disiapkan untuk dicompile lewat **GitHub Actions**.

## Fitur

- **Candlestick chart OHLC** (`open`, `high`, `low`, `close`) menggunakan `CandlestickChart`.
- **Tooltip candlestick kustom**: judul tanggal + nilai OHLC + warna nilai mengikuti bullish/bearish.
- **Warna bullish/bearish** mengikuti theme (`success`/`danger`).
- **SMA Crossover**: menghitung SMA5 dan SMA10 dari close price.
- **Deteksi sinyal crossover**: menampilkan `Golden cross` / `Death cross` terakhir pada header.
- **Line chart multi-series**: Close, SMA5, SMA10 dalam satu `LineChart` dengan tooltip/crosshair saat hover.
- **UI panel sederhana**: layout 2 chart + catatan interaksi.
- **CI GitHub Actions**: workflow Windows untuk `cargo check` dan `cargo build --release`.

## Tech Stack

| Komponen | Detail |
|---|---|
| Bahasa | Rust (edition 2021) |
| UI Framework | [GPUI Kit](https://crates.io/crates/gpui-kit) `0.11.0` |
| Chart | `gpui_kit::component::chart::{CandlestickChart, LineChart}` |
| CI | GitHub Actions (`windows-latest`) |

## Struktur Proyek

```text
.
├── .github/
│   └── workflows/
│       └── main.yml        # Workflow CI GitHub Actions
├── .gitignore
├── Cargo.toml              # Dependency dan metadata package
├── README.md               # Dokumentasi proyek
└── src/
    └── main.rs             # Aplikasi utama, data dummy, chart, SMA/crossover
```

## Cara Kerja Aplikasi

### 1. Data Dummy

Data harga dibuat oleh fungsi `sample_candles()`:

- 30 candle dengan label `D01` sampai `D30`.
- Array `close` hardcoded.
- `open`, `high`, `low` diturunkan sederhana dari `close` untuk kebutuhan demo.
- Tidak ada sumber data eksternal/API/file CSV.

### 2. Model Data

```rust
struct Candle { date: String, open: f64, high: f64, low: f64, close: f64 }
struct LinePoint { date: String, value: f64 }
struct SeriesPoint { date: String, close: f64, sma5: f64, sma10: f64 }
```

- `Candle`: data OHLC untuk candlestick chart.
- `LinePoint`: nilai close dan hasil SMA.
- `SeriesPoint`: gabungan Close/SMA5/SMA10 untuk multi-series line chart.

### 3. SMA dan Crossover

- `sma(candles, period)` menghitung Simple Moving Average berbasis close.
  - Untuk indeks awal yang belum cukup `period`, SMA memakai rata-rata data yang tersedia (`i + 1 - period.min(i + 1)`), sehingga chart tetap terisi sejak awal.
- `crossover_note(fast, slow)` mendeteksi persilangan SMA5 vs SMA10:
  - **Golden cross**: selisih sebelumnya `<= 0` lalu sekarang `> 0`.
  - **Death cross**: selisih sebelumnya `>= 0` lalu sekarang `< 0`.
  - Hasil terakhir disimpan dan ditampilkan di header.

> Catatan: Ini logika crossover sederhana untuk demo, bukan sinyal trading produksi.

### 4. Chart & Interaksi

#### Candlestick Chart

- Menggunakan `CandlestickChart::new(self.candles.clone())`.
- Mapping field: `.x()`, `.open()`, `.high()`, `.low()`, `.close()`.
- `.bullish()` / `.bearish()` dari theme.
- `.tick_margin(2)` untuk kepadatan label sumbu X.
- Tooltip kustom:
  - `tooltip_title`: `Date: ...`
  - `tooltip_value`: menampilkan nilai O/H/L/C sesuai baris tooltip.
  - `tooltip_value_color`: hijau/merah sesuai candle bullish/bearish.

#### Line Chart Crossover

- Menggunakan `LineChart` dengan 3 series pada data `SeriesPoint`:
  - `Close` (`chart_1`)
  - `SMA5` (`chart_2`)
  - `SMA10` (`chart_3`)
- Fitur: `.linear()`, `.dot()`, `.y_axis(true)`, `.y_tick_count(4)`, `.grid_dashed(true)`.
- Tooltip menampilkan tanggal dan nilai format `%.2`.
- gpui-kit chart menyediakan hover interaktif (tooltip/crosshair) secara bawaan.

## Prasyarat

### Lokal (Windows direkomendasikan)

- Rust stable (via [rustup](https://rustup.rs/))
- Toolchain MSVC Windows (umumnya dari Visual Studio Build Tools)
- Dependensi sistem yang dibutuhkan GPUI/desktop rendering di Windows

> GPUI/GPUI Kit adalah framework desktop; build lokal membutuhkan environment desktop yang sesuai. CI di repo ini menargetkan `windows-latest`.

## Menjalankan Secara Lokal

```bash
# cek kompilasi
cargo check

# jalankan aplikasi
cargo run

# build release
cargo build --release
```

Binary release akan ada di:

```text
target/release/candlestick-demo.exe
```

## GitHub Actions CI

Workflow: `.github/workflows/main.yml`

- Trigger: `push`, `pull_request`, `workflow_dispatch`.
- Runner: `windows-latest`.
- Langkah:
  1. Checkout repository
  2. Install Rust stable (`dtolnay/rust-toolchain@stable`)
  3. `cargo check --verbose`
  4. `cargo build --release --verbose`

Workflow ini cocok untuk kebutuhan "compile di GitHub" tanpa setup lokal rumit.

## Kustomisasi Cepat

### Ganti data dummy

Edit array `closes` di `sample_candles()` pada `src/main.rs`, atau ganti fungsi tersebut untuk menghasilkan OHLC lain.

### Ubah periode SMA

Di `CandleApp::new()`:

```rust
let sma_fast = sma(&candles, 5);  // ubah ke 7, 9, dst.
let sma_slow = sma(&candles, 10); // ubah ke 20, 21, dst.
```

Pastikan juga label/chart name jika periode diubah.

### Ubah tampilan chart

- Candlestick: `tick_margin`, `bullish/bearish`, tooltip format.
- Line chart: `.linear()/.natural()` (jika tersedia), `.dot()`, `.y_tick_count()`, `.grid_dashed()`, warna series.
- Ukuran panel: `.h(px(360.))` / `.h(px(260.))`.

## Batasan / Catatan

- **Data dummy**: bukan data market realtime.
- **SMA awal**: memakai data tersedia, bukan `None`/gap; ini pilihan demo agar garis selalu tampil.
- **Crossover sederhana**: hanya deteksi persilangan nilai, tanpa filter noise/volume/konfirmasi.
- **Tidak ada persistence/input file**: belum ada load CSV/API.
- **Pengujian visual**: chart GPUI sebaiknya diverifikasi dengan menjalankan app; CI saat ini memvalidasi compile/build.

## Referensi

- GPUI Kit: https://gpui-kit.com/
- Chart docs: https://gpui-kit.com/component/chart
- gpui-kit crate: https://crates.io/crates/gpui-kit
- gpui-component docs: https://docs.rs/gpui-component/latest/gpui_component/
