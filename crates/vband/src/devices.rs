//! The machine's audio devices, as PipeWire announces them.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use pipewire::registry::{Listener, Registry};
use vban_common::{Device, DeviceKind};

#[derive(Clone, Default)]
pub struct Devices(Rc<RefCell<BTreeMap<u32, Device>>>);

impl Devices {
    pub fn watch(&self, registry: &Registry) -> Listener {
        let (added, removed) = (self.0.clone(), self.0.clone());
        registry
            .add_listener_local()
            .global(move |global| {
                let Some(props) = global.props else { return };
                let kind = match props.get("media.class") {
                    Some("Audio/Sink") => DeviceKind::Output,
                    Some("Audio/Source" | "Audio/Source/Virtual") => DeviceKind::Input,
                    _ => return,
                };
                let Some(name) = props.get("node.name") else { return };
                // Our own nodes would only create loops.
                if name.starts_with("vban.") {
                    return;
                }
                let description = props.get("node.description").unwrap_or(name);
                added
                    .borrow_mut()
                    .insert(global.id, Device { kind, name: name.into(), description: description.into() });
            })
            .global_remove(move |id| {
                removed.borrow_mut().remove(&id);
            })
            .register()
    }

    pub fn list(&self) -> Vec<Device> {
        let mut list: Vec<Device> = self.0.borrow().values().cloned().collect();
        list.sort_by(|a, b| (a.kind, &a.description).cmp(&(b.kind, &b.description)));
        list
    }
}
