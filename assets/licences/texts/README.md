# Standard licence texts

For a package in the program that joins no licence file (the egui family, accesskit, objc2, `clipboard-win`…), the licence record takes the standard text of its licence, after "Copyright (c)" and the authors the package declares. MIT is preferred when the package leaves the choice.

| File | Licence | Where it comes from |
|---|---|---|
| `MIT.txt` | MIT | `LICENSE-MIT` of the package `serde` 1.0.229, as it is |
| `Apache-2.0.txt` | Apache-2.0 | `LICENSE-APACHE` of the package `serde` 1.0.229, as it is |
| `BSL-1.0.txt` | Boost Software License 1.0 | `LICENSE` of the package `error-code` 3.4.0, as it is (same author as `clipboard-win`) |
| `MPL-2.0.txt` | Mozilla Public License 2.0 | `LICENSE.txt` of the package `option-ext` 0.2.0, as it is |

`MPL-2.0.txt` also serves a package that joins only the MPL's short notice, without its text: `serialport` ("This Source Code Form is subject to the terms of the Mozilla Public License…"). The record then adds the whole text.

The record itself is in the folder above, made by `tests/licences.rs`: see [Dependencies and licences](../../../docs/development.md#dependencies-and-licences).
