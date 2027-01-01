# NAMS C/C++ Modding Guide

Write NAMS plugins in C11 or C++17 against a single header: `include/nams_c_sdk.h`.

## API surface

- **Host services:** queried through `bridge->get_service(id, version)` using the `NAMS_SERVICE_ID_*` and `NAMS_SERVICE_VERSION_*` constants in `include/nams_c_sdk.h`.
- **Callbacks:** registered on `NamsModuleCallbacks` during initialization.
- **SDK helpers:** accessed through `bridge->sdk`.

See `include/nams_c_sdk.h` for all available structs, constants, services, callbacks, and helper tables.

`bridge->plugin_name` uses your mod's `id` from `mod.toml`, so multiple C/C++ mods can coexist without colliding on owner-keyed services.

## Mod folder layout

Put these files in the same folder under `nams/mods/<your_mod>/`:

```text
nams/mods/<your_mod>/
  mod.toml
  shim.toml
  nams_c_shim.dll
  my_c_mod.dll
```

`mod.toml`:

```toml
id = "my_c_mod"
display_name = "My C Mod"
version = "0.1.0"
author = "You"
plugin = "nams_c_shim.dll"
```

`shim.toml`:

```toml
module = "my_c_mod.dll"
```

Give your compiled module DLL a unique filename (such as `<mod_id>.dll`) so it never collides with other mods.

Multiple C/C++ mods work side by side: the first loaded `nams_c_shim.dll` scans every enabled mod folder in `nams/mods/` that contains a `shim.toml` (respecting `disabled_mods.toml`, `mod_load_order.toml`, and `nams_min_version`) and gives each module its own `mod_id`, `plugin_name`, `mod_dir`, and `config_dir`. Extra copies of `nams_c_shim.dll` bundled in other mods are safely skipped. You can also install `nams_c_shim.dll` once in a shared mod folder (`nams/mods/nams_c_shim/`) and omit `nams_c_shim.dll` and `plugin = ...` from individual C/C++ mods.

Only a plain filename ending in `.dll` in the same folder is accepted in `shim.toml`.

## Entry point

Include `include/nams_c_sdk.h` and export `nams_module_init`:

```c
#include "nams_c_sdk.h"

NAMS_EXPORT bool nams_module_init(const NamsBridge *bridge, NamsModuleCallbacks *callbacks) {
    if (bridge == NULL || callbacks == NULL) {
        return false;
    }
    if (bridge->size < sizeof(NamsBridge) || bridge->bridge_version != NAMS_C_SDK_BRIDGE_VERSION) {
        return false;
    }
    if (callbacks->size < sizeof(NamsModuleCallbacks)) {
        return false;
    }

    callbacks->size = (uint32_t)sizeof(*callbacks);
    callbacks->bridge_version = NAMS_C_SDK_BRIDGE_VERSION;
    /* assign callbacks you need */
    return true;
}
```

The `bridge` pointer stays valid for the lifetime of the process, so you can store it in a global. Always check `bridge->get_service(...) != NULL` before calling a service.

## Compiling your module

With Clang (C11):

```powershell
clang -std=c11 -shared -O2 -Iinclude my_mod.c -o my_mod.dll
```

With Clang (C++17):

```powershell
clang++ -std=c++17 -shared -O2 -Iinclude my_mod.cpp -o my_mod.dll
```

With MSVC:

```powershell
cl /LD /O2 /Iinclude my_mod.c /Fe:my_mod.dll
```

## Example

See [example/example_module.c](example/example_module.c) for a minimal module that registers a Ruby function via `ScriptApi` and uses services alongside `bridge->sdk`.

## Rebuilding `nams_c_shim.dll` (optional)

Prebuilt binaries ship with releases. To rebuild the shim itself from source:

```powershell
cargo build --release --manifest-path public/c_shim/Cargo.toml
```
