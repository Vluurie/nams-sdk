# Third-Party Notices

The NAMS SDK is licensed under the GNU General Public License v3.0 only (see `LICENSE`).
It incorporates code, tables, and interface bindings derived from or interoperable with the
following third-party open-source projects, and depends on third-party Rust crates from crates.io.

---

## 1. AMD `win-libm`

- **Location:** `nams/nierbindings/src/gameext/math/crt_math.rs`
- **License:** MIT License
- **Copyright:** Copyright (c) 2002-2019 Advanced Micro Devices, Inc.

```text
MIT License

Copyright (c) 2002-2019 Advanced Micro Devices, Inc.

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

---

## 2. mruby

- **Location:** `nams/nierbindings/src/gameext/mruby/` and `mruby` C ABI struct/function-pointer bindings in `nams/nierbindings/src/bindings/`
- **License:** MIT License
- **Copyright:** Copyright (c) mruby developers

```text
Copyright (c) mruby developers

Permission is hereby granted, free of charge, to any person obtaining a copy of
this software and associated documentation files (the "Software"), to deal in
the Software without restriction, including without limitation the rights to
use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies
of the Software, and to permit persons to whom the Software is furnished to do
so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

---

## 3. zlib

- **Location:** `zlib` C ABI struct and function-pointer bindings in `nams/nierbindings/src/bindings/`
- **License:** zlib License
- **Copyright:** Copyright (C) 1995-2024 Jean-loup Gailly and Mark Adler

```text
Copyright (C) 1995-2024 Jean-loup Gailly and Mark Adler

This software is provided 'as-is', without any express or implied
warranty.  In no event will the authors be held liable for any damages
arising from the use of this software.

Permission is granted to anyone to use this software for any purpose,
including commercial applications, and to alter it and redistribute it
freely, subject to the following restrictions:

1. The origin of this software must not be misrepresented; you must not
   claim that you wrote the original software. If you use this software
   in a product, an acknowledgment in the product documentation would be
   appreciated but is not required.
2. Altered source versions must be plainly marked as such, and must not be
   misrepresented as being the original software.
3. This notice may not be removed or altered from any source distribution.
```

---

## 4. Rust crates.io Dependencies

The SDK workspace crates (`nams_sdk`, `nams_sdk_derive`, `nierbindings`, and `bindings_enums`)
declare the following direct third-party dependencies from [crates.io](https://crates.io/). Each
crate (along with its transitive dependencies) is fetched by Cargo at build time and remains
governed by its own license terms:

| Crate | License | Used by | Repository |
| --- | --- | --- | --- |
| `arc-swap` | `MIT OR Apache-2.0` | `nams_sdk`, `nierbindings` | <https://github.com/vorner/arc-swap> |
| `bytemuck` | `Zlib OR Apache-2.0 OR MIT` | `nierbindings` | <https://github.com/Lokathor/bytemuck> |
| `crossbeam-queue` | `MIT OR Apache-2.0` | `nierbindings` | <https://github.com/crossbeam-rs/crossbeam> |
| `ctor` | `Apache-2.0 OR MIT` | `nams_sdk` | <https://github.com/mmastrac/linktime> |
| `encoding_rs` | `(Apache-2.0 OR MIT) AND BSD-3-Clause` | `nierbindings` | <https://github.com/hsivonen/encoding_rs> |
| `inventory` | `MIT OR Apache-2.0` | `nierbindings` | <https://github.com/dtolnay/inventory> |
| `proc-macro2` | `MIT OR Apache-2.0` | `nams_sdk_derive` | <https://github.com/dtolnay/proc-macro2> |
| `quote` | `MIT OR Apache-2.0` | `nams_sdk_derive` | <https://github.com/dtolnay/quote> |
| `serde` | `MIT OR Apache-2.0` | `nierbindings`, `bindings_enums` | <https://github.com/serde-rs/serde> |
| `syn` | `MIT OR Apache-2.0` | `nams_sdk_derive` | <https://github.com/dtolnay/syn> |
| `tracing` | `MIT` | `nams_sdk`, `nierbindings` | <https://github.com/tokio-rs/tracing> |
| `windows` | `MIT OR Apache-2.0` | `nams_sdk`, `nierbindings` | <https://github.com/microsoft/windows-rs> |
