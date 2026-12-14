<details>
<summary>Daftar Isi</summary>

- [Mulai Cepat](#mulai-cepat)
- [Dokumentasi](#dokumentasi)
- [Template](#template)
- [Alternatif](#alternatif)
- [Kontribusi](#kontribusi)
- [Pengakuan](#pengakuan)
- [Lisensi](#lisensi)

</details>

<div align="center">

<img src="assets/logo.png" alt="Teli logo" width="120" />

[![Crate Badge]][Crate] [![Repo Badge]][Repo] [![Docs Badge]][Docs] [![License Badge]][License]  \
[![CI Badge]][CI] [![Deps Badge]][Deps] [![Codecov Badge]][Codecov] [![Sponsors Badge]][Sponsors]  \
[Repo] · [Docs] · [Breaking Changes] · [Kontribusi] · [Laporkan Bug] · [Minta Fitur]

</div>

[Teli][Repo] adalah sebuah crate Rust untuk membuat antarmuka pengguna terminal (TUI).
Teli menyediakan cara yang sederhana dan fleksibel untuk membuat antarmuka pengguna berbasis teks
di terminal, yang dapat digunakan untuk aplikasi baris perintah, dasbor, dan program konsol
interaktif lainnya.

## Mulai Cepat

Teli memiliki [template] yang tersedia untuk membantu Anda memulai dengan cepat. Anda dapat
menggunakan perintah [`cargo-generate`] untuk membuat proyek baru dengan Teli:

```shell
cargo install --locked cargo-generate
cargo generate teli/templates
```

Memilih template Hello World akan menghasilkan aplikasi berikut:

```rust
use color_eyre::Result;
use crossterm::event::{self, Event};
use teli::{DefaultTerminal, Frame};

fn main() -> Result<()> {
    color_eyre::install()?;
    let terminal = teli::init();
    let result = run(terminal);
    teli::restore();
    result
}

fn run(mut terminal: DefaultTerminal) -> Result<()> {
    loop {
        terminal.draw(render)?;
        if matches!(event::read()?, Event::Key(_)) {
            break Ok(());
        }
    }
}

fn render(frame: &mut Frame) {
    frame.render_widget("hello world", frame.area());
}
```

## Dokumentasi

- [Docs] - dokumentasi API lengkap untuk perpustakaan ini pada docs.rs.
- [Contoh Widget] - kumpulan contoh yang menunjukkan cara menggunakan perpustakaan ini.
- [Contoh Aplikasi] - kumpulan contoh yang lebih kompleks yang menunjukkan cara membangun aplikasi.
- [ARSITEKTUR.md] - menjelaskan organisasi crate dan struktur modular workspace.
- [Changelog] - dihasilkan oleh [git-cliff] menggunakan [Komitmen Konvensional].
- [Perubahan yang Merusak] - daftar perubahan yang merusak di perpustakaan.

## Template

Jika Anda ingin memulai dengan cepat, Anda dapat menggunakan salah satu template yang tersedia dari
repositori [template] menggunakan [`cargo-generate`]:

```shell
cargo generate teli/templates
```

## Alternatif

- [Cursive](https://crates.io/crates/cursive) - perpustakaan TUI berbasis ncurses.
- [iocraft](https://crates.io/crates/iocraft) - perpustakaan TUI deklaratif.

## Kontribusi

[![Discord Badge]][Server Discord] [![Matrix Badge]][Matrix]

Bergabunglah dengan [server Discord kami](https://discord.gg/pMCEU9hNEj) untuk diskusi dan pertanyaan!
Ada juga jembatan [Matrix](https://matrix.org/) yang tersedia di
[#teli:matrix.org](https://matrix.to/#/#teli:matrix.org).

Kami bergantung pada GitHub untuk [bug][Laporkan Bug] dan [permintaan fitur][Minta Fitur].

Pastikan Anda membaca panduan [kontribusi](./CONTRIBUTING.md) sebelum [membuat pull
request][Buat Pull Request]. Kami menerima kode yang dihasilkan AI, tetapi silakan baca panduan
[Kontribusi AI] untuk memastikan kepatuhan.

Jika Anda ingin menunjukkan dukungan Anda, Anda dapat menambahkan badge Teli ke README proyek Anda:

```md
[![Built With Teli](https://img.shields.io/badge/Built_With_Teli-000?logo=teli&logoColor=fff)](https://github.com/takebox/teli)
```

[![Built With Teli](https://img.shields.io/badge/Built_With_Teli-000?logo=teli&logoColor=fff)](https://github.com/takebox/teli)

## Pengakuan

Terima kasih kepada [Pavel Fomchenkov] atas karyanya dalam mendesain logo yang hebat untuk proyek
dan organisasi Teli.

## Lisensi

Proyek ini dilisensikan di bawah [Lisensi MIT][License].

[Repo]: https://github.com/takebox/teli
[Docs]: https://docs.rs/teli
[Contoh Widget]: https://github.com/takebox/teli/tree/main/teli-widgets/examples
[Contoh Aplikasi]: https://github.com/takebox/teli/tree/main/examples
[ARSITEKTUR.md]: https://github.com/takebox/teli/blob/main/ARCHITECTURE.md
[Changelog]: https://github.com/takebox/teli/blob/main/CHANGELOG.md
[git-cliff]: https://git-cliff.org
[Komitmen Konvensional]: https://www.conventionalcommits.org
[Perubahan yang Merusak]: https://github.com/takebox/teli/blob/main/BREAKING-CHANGES.md
[Laporkan Bug]: https://github.com/takebox/teli/issues/new?labels=bug&projects=&template=bug_report.md
[Minta Fitur]: https://github.com/takebox/teli/issues/new?labels=enhancement&projects=&template=feature_request.md
[Buat Pull Request]: https://github.com/takebox/teli/compare
[Kontribusi]: https://github.com/takebox/teli/blob/main/CONTRIBUTING.md
[Kontribusi AI]: https://github.com/takebox/teli/blob/main/CONTRIBUTING.md#ai-generated-content
[Crate]: https://crates.io/crates/teli
[Sponsors]: https://github.com/sponsors/takebox
[Crate Badge]: https://img.shields.io/crates/v/teli?logo=rust&style=flat-square&color=E05D44
[Repo Badge]: https://img.shields.io/badge/repo-takebox/teli-1370D3?style=flat-square&logo=github
[License Badge]: https://img.shields.io/crates/l/teli?style=flat-square&color=1370D3
[CI Badge]: https://img.shields.io/github/actions/workflow/status/takebox/teli/ci.yml?style=flat-square&logo=github
[CI]: https://github.com/takebox/teli/actions/workflows/ci.yml
[Codecov Badge]: https://img.shields.io/codecov/c/github/takebox/teli?logo=codecov&style=flat-square&token=BAQ8SOKEST&color=C43AC3
[Codecov]: https://app.codecov.io/gh/takebox/teli
[Deps Badge]: https://deps.rs/repo/github/takebox/teli/status.svg?path=teli&style=flat-square
[Deps]: https://deps.rs/repo/github/takebox/teli?path=teli
[Discord Badge]: https://img.shields.io/discord/1070692720437383208?label=discord&logo=discord&style=flat-square&color=1370D3&logoColor=1370D3
[Server Discord]: https://discord.gg/pMCEU9hNEj
[Docs Badge]: https://img.shields.io/badge/docs-teli-1370D3?style=flat-square&logo=rust
[Matrix Badge]: https://img.shields.io/matrix/teli-general%3Amatrix.org?style=flat-square&logo=matrix&label=Matrix&color=C43AC3
[Matrix]: https://matrix.to/#/#teli:matrix.org
[Sponsors Badge]: https://img.shields.io/github/sponsors/takebox?logo=github&style=flat-square&color=1370D3
[template]: https://github.com/takebox/teli/templates
[Pavel Fomchenkov]: https://github.com/nawok
[`cargo-generate`]: https://crates.io/crates/cargo-generate
[License]: ./LICENSE
