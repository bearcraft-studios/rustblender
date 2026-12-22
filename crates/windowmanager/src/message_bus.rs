// SPDX-FileCopyrightText: 2017 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/windowmanager/message_bus/intern/wm_message_bus.cc and
// wm_message_bus_rna.cc (v5.3.1).

//! The message bus: who wants to know when a property changes. Regions subscribe each time they are
//! drawn, to what they showed.
//!
//! Not ported: static messages and the changes of an ID's address (`WM_msg_id_update`, which persistent
//! subscribers live through): no data moves here.

use std::collections::HashMap;
use std::hash::Hash;

/// `wmMsgParams_RNA`: a property (or all of them) of some data, or of all data of a type. `T` and `P`
/// name types and properties, `D` data.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RnaMessage<T, P, D> {
    pub owner: Option<D>,
    pub type_: T,
    pub data: Option<D>,
    pub prop: Option<P>,
}

/// `wmMsgSubscribeValueLink`: a subscriber, what it wants done and whether it was told something.
type Link<O, N> = (O, N, bool);

/// `wmMsgSubscribeKey`: when it was made among the others, and its subscribers.
type Key<O, N> = (usize, Vec<Link<O, N>>);

/// `wmMsgBus`, for subscribers `O` (the owner) with what they want done, `N`.
#[derive(Debug)]
pub struct MsgBus<T, P, D, O, N> {
    /// The subscribers of each key, tagged when it was published.
    messages: HashMap<RnaMessage<T, P, D>, Key<O, N>>,
    /// How many keys there were, for their order.
    made: usize,
    messages_tag_count: usize,
}

impl<T, P, D, O, N> Default for MsgBus<T, P, D, O, N> {
    fn default() -> Self {
        MsgBus { messages: HashMap::new(), made: 0, messages_tag_count: 0 }
    }
}

impl<T, P, D, O, N> MsgBus<T, P, D, O, N>
where
    T: Copy + Eq + Hash,
    P: Copy + Eq + Hash,
    D: Copy + Eq + Hash,
    O: Copy + Eq,
    N: Copy + Eq,
{
    /// `WM_msg_subscribe_rna_params`. The same subscriber is there once.
    pub fn subscribe(&mut self, key: RnaMessage<T, P, D>, owner: O, notify: N) {
        let links = &mut self
            .messages
            .entry(key)
            .or_insert_with(|| {
                self.made += 1;
                (self.made, Vec::new())
            })
            .1;
        if !links.iter().any(|(o, n, _)| (*o, *n) == (owner, notify)) {
            links.push((owner, notify, false));
        }
    }

    /// `WM_msgbus_clear_by_owner`.
    pub fn clear_by_owner(&mut self, owner: O) {
        self.retain(|o| *o != owner);
    }

    /// Keeps the subscribers of some owners.
    pub fn retain(&mut self, keep: impl Fn(&O) -> bool) {
        let tagged = &mut self.messages_tag_count;
        self.messages.retain(|_, (_, links)| {
            links.retain(|(o, _, tag)| {
                let stays = keep(o);
                *tagged -= usize::from(!stays && *tag);
                stays
            });
            !links.is_empty()
        });
    }

    /// `WM_msg_publish_with_key`.
    fn publish_with_key(&mut self, key: &RnaMessage<T, P, D>) {
        for (_, _, tag) in self.messages.get_mut(key).into_iter().flat_map(|k| &mut k.1).filter(|l| !l.2) {
            *tag = true;
            self.messages_tag_count += 1;
        }
    }

    /// `WM_msg_publish_rna_params`: tells those that follow this property of this data, all of this
    /// data's, this property of any data and any property of the type.
    pub fn publish(&mut self, key: RnaMessage<T, P, D>) {
        self.publish_with_key(&key);
        if key.owner.is_some() || key.data.is_some() {
            if key.prop.is_some() {
                self.publish_with_key(&RnaMessage { prop: None, ..key });
            }
            let any = RnaMessage { owner: None, data: None, ..key };
            self.publish_with_key(&any);
            if key.prop.is_some() {
                self.publish_with_key(&RnaMessage { prop: None, ..any });
            }
        }
    }

    /// `WM_msgbus_handle`: the subscribers that were told something since the last time, in the order of
    /// their keys.
    pub fn handle(&mut self) -> Vec<(O, N)> {
        if std::mem::take(&mut self.messages_tag_count) == 0 {
            return Vec::new();
        }
        let mut keys: Vec<&mut Key<O, N>> = self.messages.values_mut().filter(|k| k.1.iter().any(|l| l.2)).collect();
        keys.sort_unstable_by_key(|k| k.0);
        let links = keys.into_iter().flat_map(|k| &mut k.1);
        links.filter_map(|(o, n, tag)| std::mem::take(tag).then_some((*o, *n))).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    type Bus = MsgBus<u8, u8, u8, u8, char>;

    fn key(owner: Option<u8>, type_: u8, prop: Option<u8>) -> RnaMessage<u8, u8, u8> {
        RnaMessage { owner, type_, data: owner, prop }
    }

    #[test]
    fn a_message_reaches_the_four_kinds_of_subscribers_once() {
        let mut bus = Bus::default();
        let keys = [key(Some(1), 7, Some(3)), key(Some(1), 7, None), key(None, 7, Some(3)), key(None, 7, None)];
        let others = [key(Some(2), 7, Some(3)), key(None, 7, Some(4)), key(None, 8, None)];
        for (n, k) in keys.into_iter().chain(others).enumerate() {
            bus.subscribe(k, n as u8, 'd');
            bus.subscribe(k, n as u8, 'd');
        }
        bus.publish(key(Some(1), 7, Some(3)));
        bus.publish(key(Some(1), 7, Some(3)));
        let mut told = bus.handle();
        told.sort_unstable();
        assert_eq!(told, [(0, 'd'), (1, 'd'), (2, 'd'), (3, 'd')]);
        assert!(bus.handle().is_empty());
        // One that is gone isn't told, also when it was tagged.
        bus.publish(key(Some(1), 7, Some(3)));
        bus.clear_by_owner(2);
        assert_eq!(bus.handle().len(), 3);
    }
}
