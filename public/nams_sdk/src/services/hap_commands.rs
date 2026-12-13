use nierbindings::abi::Abi;
use nierbindings::gameext::hap_command::{HapCommand, HapCommandTarget};

#[repr(C)]
#[derive(Clone, Abi)]
pub struct HapCommandsApi {
    #[doc(hidden)]
    pub size: u32,
    #[doc(hidden)]
    pub register_fn: unsafe extern "C" fn(
        receiver: *const u8,
        receiver_len: usize,
        method: *const u8,
        method_len: usize,
        handler: *const (),
    ) -> bool,
}

impl HapCommandsApi {
    /// Submits a method for its declared receiver type to the NAMS host.
    ///
    /// Declare the receiver and handler with `hap_command!`. Register the declaration in your
    /// plugin's init callback, which you select with `options.set_on_init(init)`.
    ///
    /// ```no_run
    /// use nams_sdk::services::host_services;
    /// use nierbindings::bindings::cModel::Behavior::BAB::Pl0000::Pl0000;
    /// use nierbindings::gameext::threads::PluginLoad;
    /// use nierbindings::hap_command;
    /// use tracing::info;
    ///
    /// hap_command!(Pl0000, exampleHello, fn example_hello(player: &mut Pl0000) {
    ///     info!("exampleHello at {:?}", player.get_pos());
    /// });
    ///
    /// fn init(_load: &mut PluginLoad) {
    ///     host_services().hap_commands.register(exampleHello);
    /// }
    /// ```
    ///
    /// A HAP script calls `player().exampleHello`. A `SendCommand` action uses the label
    /// `Pl0000.exampleHello` with a PUID that resolves to a compatible player object.
    /// To add a method to another supported receiver, declare that type in the macro and
    /// take it as the handler's mutable argument.
    pub fn register<T: HapCommandTarget>(&self, command: HapCommand<T>) -> bool {
        let receiver = T::CLASS;
        let method = command.method();
        // SAFETY: both strings live through the call and the command handler accepts this receiver.
        unsafe {
            (self.register_fn)(
                receiver.as_ptr(),
                receiver.len(),
                method.as_ptr(),
                method.len(),
                command.handler() as *const (),
            )
        }
    }
}
