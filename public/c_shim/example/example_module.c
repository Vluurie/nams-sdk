#include "../include/nams_c_sdk.h"

#include <stddef.h>
#include <string.h>

static const NamsBridge *g_bridge = NULL;
static const TextApi *g_text = NULL;
static const ScriptApi *g_script = NULL;
static const GraphicsApi *g_graphics = NULL;
static const NativeMenuSettingsApi *g_settings = NULL;
static bool g_caps_logged = false;

static const char SCRIPT_MODULE[] = "ExampleMod";
static const char SCRIPT_FUNC[] = "add";

static void log_msg(uint32_t level, const char *text) {
    if (g_bridge != NULL && g_bridge->log != NULL) {
        g_bridge->log(level, (const uint8_t *)text, strlen(text));
    }
}

static void ruby_add(
    const ScriptValue *args,
    uintptr_t argc,
    uintptr_t arg_stride,
    ScriptValue *out,
    void *user
) {
    int64_t sum = 0;
    uintptr_t i = 0;
    (void)user;
    if (out == NULL || out->size < sizeof(uint32_t)) {
        return;
    }
    if (args != NULL && arg_stride >= sizeof(ScriptValue)) {
        const uint8_t *base = (const uint8_t *)args;
        for (i = 0; i < argc; ++i) {
            const ScriptValue *val = (const ScriptValue *)(base + i * arg_stride);
            if (val->size >= offsetof(ScriptValue, int_) + sizeof(val->int_) &&
                val->kind == ScriptValueKind_Int) {
                sum += val->int_;
            }
        }
    }
    if (out->size >= sizeof(ScriptValue)) {
        memset(out, 0, sizeof(ScriptValue));
        out->size = (uint32_t)sizeof(ScriptValue);
        out->kind = ScriptValueKind_Int;
        out->int_ = sum;
    }
}

static void noop_release(void *user) {
    (void)user;
}

static void on_init(void) {
    static const char id[] = "EXAMPLE_C_MOD_LOADED";
    static const char text[] = "C module initialized";
    if (g_text != NULL && g_text->register_tmd != NULL) {
        g_text->register_tmd(
            (const uint8_t *)id,
            sizeof(id) - 1,
            (const uint8_t *)text,
            sizeof(text) - 1
        );
    }
    if (g_script != NULL && g_script->register_module_function != NULL) {
        const uint8_t *owner = (const uint8_t *)g_bridge->plugin_name;
        uintptr_t owner_len = strlen(g_bridge->plugin_name);
        if (g_script->register_module_function(
                owner,
                owner_len,
                (const uint8_t *)SCRIPT_MODULE,
                sizeof(SCRIPT_MODULE) - 1,
                (const uint8_t *)SCRIPT_FUNC,
                sizeof(SCRIPT_FUNC) - 1,
                2,
                ruby_add,
                noop_release,
                NULL)) {
            log_msg(NAMS_C_LOG_INFO, "Registered Ruby method ExampleMod.add(a, b)");
        }
    }
    if (g_settings != NULL) {
        log_msg(NAMS_C_LOG_INFO, "Native menu settings service available");
    }
}

static void on_frame(void) {
    if (!g_caps_logged && g_graphics != NULL && g_graphics->capabilities != NULL) {
        GraphicsCapabilities caps;
        memset(&caps, 0, sizeof(caps));
        caps.size = (uint32_t)sizeof(caps);
        if (g_graphics->capabilities(&caps)) {
            g_caps_logged = true;
            log_msg(NAMS_C_LOG_INFO, caps.dxr_supported ? "DXR supported" : "DXR unavailable");
        }
    }
}

static void on_death(const DeathEvent *event) {
    if (event != NULL && g_bridge != NULL && g_bridge->sdk != NULL) {
        if (g_bridge->sdk->entities != NULL && g_bridge->sdk->world != NULL) {
            (void)g_bridge->sdk->entities->get_player();
            (void)g_bridge->sdk->world->get_current_room_no();
        }
        log_msg(NAMS_C_LOG_INFO, "Entity death observed");
    }
}

static void on_shutdown(void) {
    if (g_script != NULL && g_script->unregister_module_function != NULL && g_bridge != NULL) {
        const uint8_t *owner = (const uint8_t *)g_bridge->plugin_name;
        uintptr_t owner_len = strlen(g_bridge->plugin_name);
        g_script->unregister_module_function(
            owner,
            owner_len,
            (const uint8_t *)SCRIPT_MODULE,
            sizeof(SCRIPT_MODULE) - 1,
            (const uint8_t *)SCRIPT_FUNC,
            sizeof(SCRIPT_FUNC) - 1
        );
    }
    log_msg(NAMS_C_LOG_INFO, "Example C module shutting down");
}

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
    g_bridge = bridge;
    g_text = (const TextApi *)bridge->get_service(NAMS_SERVICE_ID_TEXT, NAMS_SERVICE_VERSION_TEXT);
    g_script = (const ScriptApi *)bridge->get_service(
        NAMS_SERVICE_ID_SCRIPT,
        NAMS_SERVICE_VERSION_SCRIPT
    );
    g_graphics = (const GraphicsApi *)bridge->get_service(
        NAMS_SERVICE_ID_GRAPHICS,
        NAMS_SERVICE_VERSION_GRAPHICS
    );
    g_settings = (const NativeMenuSettingsApi *)bridge->get_service(
        NAMS_SERVICE_ID_NATIVE_MENU_SETTINGS,
        NAMS_SERVICE_VERSION_NATIVE_MENU_SETTINGS
    );

    callbacks->size = (uint32_t)sizeof(*callbacks);
    callbacks->bridge_version = NAMS_C_SDK_BRIDGE_VERSION;
    callbacks->on_init = on_init;
    callbacks->on_frame = on_frame;
    callbacks->on_death = on_death;
    callbacks->on_shutdown = on_shutdown;
    return true;
}
