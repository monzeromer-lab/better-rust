# DOC-02 Choose names that say something

Level: Should
Checked by: `clippy::module_name_repetitions`

`Manager`, `Service` and `Factory` add length without meaning. Name the thing for what it is, such as `Bookings`. Let the module path do its share: `booking::Id`, not `booking::BookingId`. Avoid abbreviations an outsider wouldn't know.

Sources:
- Microsoft M-WEASEL-WORDS: [Names are free of weasel words](https://microsoft.github.io/rust-guidelines/guidelines/universal/index.html#M-WEASEL-WORDS)
- Microsoft M-SHORT-NAMES: [Names of items are short](https://microsoft.github.io/rust-guidelines/guidelines/universal/index.html#M-SHORT-NAMES)
- Google: [Avoid abbreviations](https://google.github.io/styleguide/rustguide.html#avoid-abbreviations)
