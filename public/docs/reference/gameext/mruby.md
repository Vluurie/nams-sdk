# `nierbindings::gameext::mruby`

_Generated from the comments in the source._

## `nierbindings::gameext::mruby`

Embedded mruby VM values, evaluation, and Ruby bindings.

Source: [mod.rs](../../../../nams/nierbindings/src/gameext/mruby/mod.rs)

| Item | What it does |
| --- | --- |
| `struct JmpBuf` | A `jmp_buf` with the 16-byte alignment `_setjmp` needs. |
| `fn make_nil_value() -> mrb_value` | Ruby `nil`: a false-typed value holding 0. |
| `fn make_int_value(i: i32) -> mrb_value` | A Ruby Integer holding `i`. |
| `fn make_float_value(f: f64) -> mrb_value` | A Ruby Float holding `f`. |
| `fn make_bool_value(b: bool) -> mrb_value` | Ruby `true` or `false`; both hold 1, which keeps `false` apart from `nil`. |
| `fn make_symbol_value(sym: u32) -> mrb_value` | A Ruby Symbol with the symbol id `sym`. |
| `unsafe fn make_obj_value(object: *mut RBasic) -> mrb_value` | The value of a heap object, tagged with the object's own type. Safety: `object` must point at a live mruby object. |
| `unsafe fn make_data_value(data: *mut RData) -> mrb_value` | The value of a data object. Safety: `data` must point at a live mruby data object. |
| `fn make_str_value(text: &str) -> Option<mrb_value>` | A new Ruby String holding a copy of `text`, made in the script Ruby state; `None` before that state exists. |
| `fn get_mrb_state() -> Option<*mut mrb_state>` | The Ruby state the HAP scripts are loaded into and run in, `None` before it exists. |
| `fn get_current_script_id() -> Option<String>` | The name of the Ruby global of the script running right now, `$script` plus its hex id, `None` while none runs. |

### `eval.rs`

Source: [eval.rs](../../../../nams/nierbindings/src/gameext/mruby/eval.rs) (re-exported from `nierbindings::gameext::mruby`)

| Item | What it does |
| --- | --- |
| `const NAMS_SCRIPT_ID` |  |
| `enum MrbError` |  |
| `unsafe fn call_method(state: *mut mrb_state, receiver: &mut mrb_value, method: &CStr, args: &mut [mrb_value]) -> mrb_value` | Calls `method` on `receiver` with `args` and no block, as `mrb_funcall` does. Safety: `state` must be a live mruby state, used on the thread that runs it. |
| `fn eval(cmd: &str) -> Result<mrb_value, MrbError>` | Runs `cmd` as Ruby source through `eval` on the top-level object of the script Ruby state and returns the result; `VmNotReady` before that state exists, `InvalidString` when `cmd` holds a NUL, `RubyException` with `Class: message` when it raises (the exception is cleared). |
| `fn ruby_single_quoted(code: &str) -> String` | `code` as a single-quoted Ruby string literal, with backslashes and single quotes escaped. |
| `fn nams_script_proxy() -> String` | The proxy of the built-in NAMS script, as a Ruby expression. |
| `fn as_script(cmd: &str) -> String` | Ruby source that runs `cmd` with `instance_eval` on the proxy of the built-in NAMS script, reported as file `nams`, line 1. |
| `fn eval_as_script(cmd: &str) -> Result<mrb_value, MrbError>` | Runs `cmd` with `instance_eval` on the proxy of the built-in NAMS script and returns the result; fails as `eval` does. |
| `fn funcall(obj: &mrb_value, method: &CStr, args: &[mrb_value]) -> Result<mrb_value, MrbError>` | Calls `method` on `obj` with `args` and no block in the script Ruby state and returns the result; `VmNotReady` before that state exists, `RubyException` with `Class: message` when it raises (the exception is cleared). |

### `fibers.rs`

Script fiber tables and trigger priority parsing.

Source: [fibers.rs](../../../../nams/nierbindings/src/gameext/mruby/fibers.rs) (re-exported from `nierbindings::gameext::mruby`)

| Item | What it does |
| --- | --- |
| `fn parse_hap_state_value(input: &str) -> Option<i32>` | Parses a leading signed decimal or `0x`-prefixed hexadecimal number into an `i32`. |
| `fn trigger_channel(trigger: &str) -> &str` | Channel prefix of a script trigger name before the first underscore. |
| `fn parse_trigger_priority(trigger: &str) -> i32` | Priority parsed from the suffix after the first underscore of a trigger name, or `0`. |
| `fn EventFiber::priority(&self) -> i32` | Priority value assigned to this fiber. |
| `fn EventFiber::trigger(&self, token: &impl CanTouchEntities) -> Option<HashedStr>` | Owned reference to this fiber's full trigger name, or `None` when unset. |
| `fn EventFiber::trigger_crc(&self, token: &impl CanTouchEntities) -> u32` | CRC-32 hash of this fiber's full trigger name, or `0` when unset. |
| `fn EventFiber::clear_value(&mut self)` | Clears the Ruby fiber value stored on this entry to `nil`. |
| `unsafe fn EventFiber::destroy(&mut self)` | Releases the trigger name and frees this fiber allocation. Safety: `self` must be a live heap-allocated `EventFiber` no longer referenced by any fiber table. |
| `fn MrubyFiberTable::auto_fibers_blocked(_token: &impl CanTouchEntities) -> bool` | Whether `auto`-channel fiber creation is currently blocked. |
| `fn MrubyFiberTable::for_each_mut<T: CanTouchEntities>(token: &mut T, mut f: impl FnMut(&mut Self, &T) -> ControlFlow<()>) -> ControlFlow<()>` | Visits every active fiber table in the intrusive list, stopping early on `ControlFlow::Break`. |
| `fn MrubyFiberTable::find_fiber_index(&self, channel_crc: u32) -> Option<usize>` | Index of the entry keyed by `channel_crc`, if present. |
| `fn MrubyFiberTable::fiber_at(&self, index: usize) -> Option<&EventFiber>` | Active fiber at `index`, if within bounds and non-null. |
| `fn MrubyFiberTable::fiber(&self, channel: &str) -> Option<&EventFiber>` | Active fiber registered for `channel`, if present. |
| `fn MrubyFiberTable::evict_fiber_at(&mut self, index: usize, token: &impl CanTouchEntities) -> bool` | Removes and frees the fiber at `index` and releases its Ruby keep entry. |

### `game_wrappers.rs`

Source: [game_wrappers.rs](../../../../nams/nierbindings/src/gameext/mruby/game_wrappers.rs) (re-exported from `nierbindings::gameext::mruby`)

| Item | What it does |
| --- | --- |
| `fn sysmess_ex(text: &str) -> Result<(), MrbError>` | Runs the script command `sysmess_ex("text")` on the proxy of the built-in NAMS script, with backslashes, quotes and line breaks in `text` escaped and NUL bytes dropped; fails as `eval` does. |
| `fn fadein(time: i32) -> Result<(), MrbError>` | Runs the script command `fadein(time)` on the top-level Ruby object; fails as `eval` does. |
| `fn fadeout(time: i32) -> Result<(), MrbError>` | Runs the script command `fadeout(time)` on the top-level Ruby object; fails as `eval` does. |
| `fn whitein(time: i32) -> Result<(), MrbError>` | Runs the script command `whitein(time)` on the top-level Ruby object; fails as `eval` does. |
| `fn whiteout(time: i32) -> Result<(), MrbError>` | Runs the script command `whiteout(time)` on the top-level Ruby object; fails as `eval` does. |
| `fn window_puts(typ: PromptType, text: &str) -> Result<(), MrbError>` | Runs the script command `window_puts(typ, "text")` with `typ` as its number on the top-level Ruby object, with backslashes, quotes and line breaks in `text` escaped and NUL bytes dropped; fails as `eval` does. |
| `fn window_cls(typ: PromptType) -> Result<(), MrbError>` | Runs the script command `window_cls(typ)` with `typ` as its number on the top-level Ruby object; fails as `eval` does. |
| `fn window_close(typ: PromptType) -> Result<(), MrbError>` | Runs the script command `window_close(typ)` with `typ` as its number on the top-level Ruby object; fails as `eval` does. |
| `fn end_talk() -> Result<(), MrbError>` | Runs the script command `end_talk()` on the top-level Ruby object; fails as `eval` does. |
| `fn open_shop(shop_name: &str) -> Result<(), MrbError>` | Runs the script command `shop("shop_name")` on the top-level Ruby object, with backslashes, quotes and line breaks escaped and NUL bytes dropped; fails as `eval` does. |
| `fn call_bgm(bgm_name: &str) -> Result<(), MrbError>` | Runs the script command `call_bgm("bgm_name")` on the top-level Ruby object, with backslashes, quotes and line breaks escaped and NUL bytes dropped; fails as `eval` does. |
| `fn clear_scene_state() -> Result<(), MrbError>` | Runs the script command `clear_scene_state()` on the top-level Ruby object, clearing all active scene states; fails as `eval` does. |
| `fn reset_scene_state(scene_state: &str) -> Result<(), MrbError>` | Runs the script command `reset_scene_state("scene_state")` on the top-level Ruby object, with backslashes, quotes and line breaks escaped and NUL bytes dropped; fails as `eval` does. |
| `fn buy(price: i32) -> Result<(), MrbError>` | Runs the script command `buy(price)` on the proxy of the built-in NAMS script; fails as `eval` does. |
| `fn call_se(se_name: &str) -> Result<(), MrbError>` | Runs the script command `call_se("se_name")` on the top-level Ruby object, with backslashes, quotes and line breaks escaped and NUL bytes dropped; fails as `eval` does. |
| `fn scene_state_active(scene_state: &str) -> Result<bool, MrbError>` | Checks whether `scene_state` is active through `scene_state?("scene_state")` on the top-level Ruby object; returns `InvalidString` if empty or containing characters outside ASCII alphanumeric, `_`, `/`, or `-`, and otherwise fails as `eval` does. |

### `macros.rs`

Source: [macros.rs](../../../../nams/nierbindings/src/gameext/mruby/macros.rs) (re-exported from `nierbindings::gameext::mruby`)

| Item | What it does |
| --- | --- |
| `macro ruby_fn!` |  |
| `macro ruby_module!` |  |
| `macro ruby_class_methods!` |  |

### `object.rs`

Source: [object.rs](../../../../nams/nierbindings/src/gameext/mruby/object.rs) (re-exported from `nierbindings::gameext::mruby`)

| Item | What it does |
| --- | --- |
| `type MrbGetArgs` | `mrb_get_args` with its variadic tail, which the bindings cannot express. |
| `fn RBasic::tt(&self) -> mrb_vtype` | The object's type tag (the `tt:8` bitfield). |
| `fn RBasic::flags(&self) -> u32` | The object's flag bits (the `flags:21` bitfield). |
| `fn get_args() -> MrbGetArgs` | The game's `mrb_get_args`, typed with its variadic tail. |
| `unsafe fn string_bytes(value: &mrb_value) -> Option<&[u8]>` | The bytes of a Ruby string value, embedded or on the heap; `None` for any other value. Safety: `value` must be a value of `state`'s VM; the bytes stay valid while the string is alive. |
| `unsafe fn symbol_name<'a>(state: *mut mrb_state, sym: u32) -> Option<&'a [u8]>` | The name of symbol `sym` in `state`'s symbol table. Safety: `state` must be a live mruby state. |
| `unsafe fn new_string(state: *mut mrb_state, bytes: &[u8]) -> mrb_value` | A new Ruby string holding a copy of `bytes`. Safety: `state` must be a live mruby state, used on the thread that runs it. |
| `unsafe fn class_defined(state: *mut mrb_state, name: &CStr) -> bool` | Whether `Object` or one of its ancestors defines the constant `name`. Safety: `state` must be a live mruby state, used on the thread that runs it. |
| `unsafe fn class_get(state: *mut mrb_state, name: &CStr) -> *mut RClass` | The class `name` under `Object`; raises a Ruby `NameError` when it does not exist. Safety: `state` must be a live mruby state, used on the thread that runs it. |
| `unsafe fn define_ruby_module(state: *mut mrb_state, name: &CStr) -> *mut RClass` | The top-level module `name`, created when it does not exist yet. Safety: `state` must be a live mruby state, used on the thread that runs it. |
| `unsafe fn define_method(state: *mut mrb_state, class: *mut RClass, name: &CStr, func: mrb_func_t)` | Defines the instance method `name` of `class`. Safety: `state` must be a live mruby state, used on the thread that runs it, and `class` one of its classes or modules. |
| `unsafe fn define_module_function(state: *mut mrb_state, module: *mut RClass, name: &CStr, func: mrb_func_t)` | Defines `name` both as a method of `module` itself and as an instance method. Safety: `state` must be a live mruby state, used on the thread that runs it, and `module` one of its modules. |
| `unsafe fn for_each_object(state: *mut mrb_state, mut visit: impl FnMut(*mut RBasic))` | Calls `visit` with every object slot of the GC heap, free slots included. Safety: `state` must be a live mruby state, used on the thread that runs it. |
| `unsafe fn singleton_class(state: *mut mrb_state, value: &mrb_value) -> mrb_value` | The singleton class of `value`. Safety: `state` must be a live mruby state, used on the thread that runs it. Raises a Ruby `TypeError` for a fixnum, symbol or float. |
| `unsafe fn const_get(state: *mut mrb_state, module: &mrb_value, sym: u32) -> mrb_value` | The constant `sym` of `module` or of one of its ancestors; calls `const_missing` when none defines it. Safety: `state` must be a live mruby state, used on the thread that runs it. Raises a Ruby `TypeError` when `module` is no class or module. |
| `unsafe fn ary_ref(state: *mut mrb_state, ary: &mrb_value, index: i32) -> mrb_value` | Element `index` of the array `ary`, counted from the end when negative; nil when out of range. Safety: `ary` must be an array value of `state`. |
| `unsafe fn intern_string(out: &mut HashedString, value: &mrb_value) -> bool` | Sets `out` to the Ruby string `value` and releases the string `out` held; false when `value` is no string. Safety: `value` must be a live value of an mruby state. |
| `fn script_language() -> i32` | The index scripts read from a message array: 0 Japanese, 1 English, 2 French, 3 Italian, 4 German, 5 Spanish; the 2026 build adds 6 Korean, 7 Traditional Chinese, 8 Simplified Chinese. |

## `nierbindings::gameext::mruby::diagnostics`

Source: [diagnostics.rs](../../../../nams/nierbindings/src/gameext/mruby/diagnostics.rs)

| Item | What it does |
| --- | --- |
| `fn bytes_to_utf8(bytes: &[u8]) -> String` | `bytes` as text: as UTF-8 when they are valid UTF-8, else decoded as Shift-JIS. |
| `unsafe fn cstr_to_utf8(ptr: *const c_char) -> String` | The NUL-terminated string at `ptr` as text, UTF-8 or else Shift-JIS; empty for a null pointer. Safety: `ptr` must be null or point to a valid NUL-terminated C string. |
| `unsafe fn get_exc_message(mrb: *mut mrb_state) -> String` | The `message` of the exception pending in `mrb`; `(unknown)` when none is pending or the message is not a readable string. Safety: `mrb` must be a valid, live `mrb_state` pointer on the owning thread. |
| `unsafe fn get_exc_class_name(mrb: *mut mrb_state) -> String` | The class name of the exception pending in `mrb`, `(unknown)` when none is pending or it has no class name. Safety: `mrb` must be a valid, live `mrb_state` pointer on the owning thread. |
| `unsafe fn get_obj_class_name(mrb: *mut mrb_state, obj: &mrb_value) -> String` | The class name of `obj`, `(unknown)` when it has none. Safety: `mrb` must be a valid, live `mrb_state` pointer on the owning thread and `obj` must belong to it. |
| `unsafe fn get_mruby_callstack(mrb: *mut mrb_state) -> String` | The Ruby call stack of `mrb`, innermost first, as up to 10 numbered `Class.method (file:line)` lines under a `Callstack:` heading; empty when no frame has a method name. Safety: `mrb` must be a valid, live `mrb_state` pointer on the owning thread. |
| `unsafe fn get_exception_message(mrb: *mut mrb_state) -> String` | `Class: message` of the exception pending in `mrb`; `(no exception)` when none is pending, and the message reads `(null)` when it is a string whose bytes cannot be read and `(no message)` when it is no string. Safety: `mrb` must be a valid, live `mrb_state` pointer on the owning thread. |
