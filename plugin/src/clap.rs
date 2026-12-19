use crate::Harmonizer;
use harmony_engine::Engine;
use nice_plug::wrapper::{
    clap::{
        CLAP_PLUGIN_FACTORY_ID, CLAP_VERSION, PluginDescriptor, Wrapper, clap_host, clap_plugin,
        clap_plugin_descriptor, clap_plugin_entry, clap_plugin_factory,
    },
    setup_logger,
};
use std::{
    ffi::{CStr, c_char, c_void},
    ptr,
    sync::{Arc, LazyLock},
};

#[unsafe(no_mangle)]
#[used]
pub static clap_entry: clap_plugin_entry = clap_plugin_entry {
    clap_version: CLAP_VERSION,
    init: Some(init),
    deinit: Some(deinit),
    get_factory: Some(factory),
};

static FACTORY: clap_plugin_factory = clap_plugin_factory {
    get_plugin_count: Some(count),
    get_plugin_descriptor: Some(descriptor),
    create_plugin: Some(create),
};

static DESCRIPTOR: LazyLock<PluginDescriptor> = LazyLock::new(PluginDescriptor::for_plugin::<Harmonizer>);

extern "C" fn init(_: *const c_char) -> bool {
    setup_logger::<Harmonizer>();
    true
}

extern "C" fn deinit() {}

unsafe extern "C" fn factory(id: *const c_char) -> *const c_void {
    if !id.is_null() && unsafe { CStr::from_ptr(id) } == CLAP_PLUGIN_FACTORY_ID {
        ptr::from_ref(&FACTORY).cast()
    } else {
        ptr::null()
    }
}

extern "C" fn count(_: *const clap_plugin_factory) -> u32 {
    1
}

extern "C" fn descriptor(_: *const clap_plugin_factory, index: u32) -> *const clap_plugin_descriptor {
    if index == 0 { DESCRIPTOR.clap_plugin_descriptor() } else { ptr::null() }
}

#[repr(C)]
struct Instance {
    table: clap_plugin,
    host: *const clap_host,
    wrapper: *const Wrapper<Harmonizer>,
}

impl Instance {
    fn original(&self) -> &clap_plugin {
        unsafe { &*(*self.wrapper).clap_plugin.as_ptr() }
    }
}

unsafe extern "C" fn create(
    _: *const clap_plugin_factory,
    host: *const clap_host,
    id: *const c_char,
) -> *const clap_plugin {
    if host.is_null() || id.is_null() || unsafe { CStr::from_ptr(id) } != DESCRIPTOR.clap_id() {
        return ptr::null();
    }
    let wrapper = Arc::into_raw(unsafe { Wrapper::<Harmonizer>::new(host) });
    let original = unsafe { (*wrapper).clap_plugin.as_ptr() };
    let table = clap_plugin {
        activate: Some(activate),
        get_extension: Some(extension),
        destroy: Some(destroy),
        ..unsafe { *original }
    };
    Box::into_raw(Box::new(Instance { table, host, wrapper })).cast()
}

unsafe extern "C" fn activate(plugin: *const clap_plugin, rate: f64, min: u32, max: u32) -> bool {
    let Some(delay) = Engine::latency_at(rate as f32) else { return false };
    let instance = unsafe { &*plugin.cast::<Instance>() };
    let Some(start) = instance.original().activate else { return false };
    let wrapper = unsafe { &*instance.wrapper };
    wrapper.set_latency_samples(delay as u32);
    unsafe { start(instance.original(), rate, min, max) }
}

unsafe extern "C" fn extension(plugin: *const clap_plugin, id: *const c_char) -> *const c_void {
    if plugin.is_null() || id.is_null() {
        return ptr::null();
    }
    let instance = unsafe { &*plugin.cast::<Instance>() };
    let name = unsafe { CStr::from_ptr(id) };
    if name == c"clap.render" {
        return ptr::null();
    }
    if name == c"clap.gui" {
        let host = unsafe { &*instance.host };
        if host.get_extension.is_none_or(|get| unsafe { get(host, id) }.is_null()) {
            return ptr::null();
        }
    }
    let original = instance.original();
    original.get_extension.map_or(ptr::null(), |get| unsafe { get(original, id) })
}

unsafe extern "C" fn destroy(plugin: *const clap_plugin) {
    let instance = unsafe { Box::from_raw(plugin.cast_mut().cast::<Instance>()) };
    let original = instance.original();
    if let Some(release) = original.destroy {
        unsafe { release(original) };
    }
}
