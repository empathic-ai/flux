use bevy_reflect::{FromReflect, Reflect, ReflectRef, structs::Struct, TypeInfo, Typed};
//use tokio::sync::broadcast;
//use tokio::sync::broadcast::Sender;
//use tokio::sync::broadcast::Receiver;
#[cfg(feature = "futures")]
use futures_util::Stream;
//use futures::TryStreamExt;
//use futures_util::stream::BoxStream;
//use futures_util::sink::Drain;

use crate::prelude::*;
use anyhow::Result;
use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::pin::Pin;
use std::sync::{Arc, Mutex, RwLock};
use std::sync::atomic::{AtomicBool, Ordering};
use std::task::{Context, Poll, Waker};
use uuid::Uuid;

#[derive(Clone)]
pub struct Multiplexer {
    channels: Arc<RwLock<HashMap<Id, MultiplexerChannel>>>,
}

#[derive(Default)]
pub struct MultiplexerChannel {
    peer_id: Id,
    // The last event index for this multiplexer channel
    last_ev: usize,
    num_receivers: usize,
    next_receiver_id: usize,
    buffer: Vec<(usize, NetworkEvent, Option<Arc<AtomicBool>>)>,
    wakers: HashMap<usize, Waker>,
}

const MAX_BUFFERED_EVENTS: usize = 1024;

impl MultiplexerChannel {
    pub fn new(peer_id: Id) -> Self {
        Self {
            peer_id,
            ..Default::default()
        }
    }

    pub fn send_ev(&mut self, ev: NetworkEvent) {
        self.send_guarded(ev, None);
    }

    fn send_guarded(&mut self, ev: NetworkEvent, active: Option<Arc<AtomicBool>>) {
        self.last_ev += 1;
        let lock_count = self.num_receivers.max(1);
        self.buffer.push((lock_count, ev, active));
        if self.buffer.len() > MAX_BUFFERED_EVENTS {
            let (_, discarded, _) = self.buffer.remove(0);
            tracing::warn!(
                peer_id = %self.peer_id,
                event = %discarded.get_ev_name(),
                capacity = MAX_BUFFERED_EVENTS,
                "Multiplexer buffer overflow; dropped oldest network event"
            );
        }

        for (_, waker) in self.wakers.drain() {
            waker.wake();
        }
    }

    pub fn recv_ev(&mut self, last_ev: &mut usize) -> Option<NetworkEvent> {
        loop {
            let (event, active) = self.recv_queued(last_ev)?;
            if active.is_none_or(|active| active.load(Ordering::Acquire)) {
                return Some(event);
            }
        }
    }

    fn recv_queued(&mut self, last_ev: &mut usize) -> Option<(NetworkEvent, Option<Arc<AtomicBool>>)> {
        if *last_ev > self.last_ev {
            *last_ev = self.last_ev;
            return None;
        }

        let ev_dif = self.last_ev - *last_ev;

        if ev_dif == 0 {
            return None;
        }

        //info!("Channel receiver count: {}", self.num_receivers.clone());
        //info!("Channel last ev: {}", self.last_ev.clone());
        //info!("Receiver last ev: {}", last_ev.clone());

        //info!("Channel ID: {}", self.peer_id);
        //info!("Channel buffer length: {}", self.buffer.len());
        //for (num_receivers, ev) in &self.buffer {
        //    info!("{}", ev.get_ev_name());
        //}

        if self.buffer.len() < ev_dif {
            *last_ev = self.last_ev - self.buffer.len();
        }

        let ev_index = self.buffer.len() - (self.last_ev - *last_ev);
        let (lock_count, ev, active) = &mut self.buffer[ev_index];

        let ev = ev.clone();
        let active = active.clone();

        *lock_count -= 1;

        if *lock_count == 0 {
            self.buffer.remove(ev_index);
        }

        *last_ev += 1;
        Some((ev, active))
    }
}

pub struct Channel {
    id: Id,
    receiver_id: usize,
    last_ev: usize,
    multiplexer: Multiplexer,
}

impl Clone for Channel {
    fn clone(&self) -> Self {
        self.multiplexer.get_channel(self.get_id())
    }
}

// when the streaming body is dropped, this runs
impl Drop for Channel {
    fn drop(&mut self) {
        let mut channels = self.multiplexer.channels.write().unwrap();
        if let Some(ch) = channels.get_mut(&self.id) {
            ch.wakers.remove(&self.receiver_id);
            let first_ev = ch.last_ev - ch.buffer.len() + 1;
            for (index, (remaining, _, _)) in ch.buffer.iter_mut().enumerate() {
                if first_ev + index > self.last_ev && ch.num_receivers > 0 {
                    *remaining -= 1;
                }
            }
            ch.num_receivers -= 1;
            ch.buffer.retain(|(remaining, _, _)| *remaining > 0);
            if ch.num_receivers == 0 {
                for (remaining, _, _) in &mut ch.buffer {
                    *remaining = 1;
                }
            }
            if ch.num_receivers == 0 && ch.buffer.is_empty() {
                channels.remove(&self.id);
            }
        }
    }
}

impl Channel {
    pub fn get_id(&self) -> Id {
        self.id.clone()
    }

    pub fn send_ev<T>(&self, recipient_id: Id, ev: T)
    where
        T: Struct,
    {
        self.multiplexer
            .send(recipient_id, NetworkEvent::new(self.id.clone(), ev));
    }

    pub fn try_recv(&mut self) -> Option<NetworkEvent> {
        let mut channels = self.multiplexer.channels.write().unwrap();

        let mut channel = channels.get_mut(&self.id.clone()).expect(&format!(
            "Failed to get peer event buffer for ID {:#}",
            self.id
        ));

        //dbg!(self.peer_id.clone());
        if let Some(ev) = channel.recv_ev(&mut self.last_ev) {
            return Some(ev);
        }

        None
        /*
        let sender = self.map.read().unwrap().get(&recv_id).unwrap().to_owned();

        let ev = sender.subscribe().try_recv();
        if let Ok(ev) = ev {
            return Some(ev);
        }
        None
        */
    }
}

#[cfg(feature = "futures")]
impl Stream for Channel {
    type Item = NetworkEvent;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        // Acquire the lock on the underlying multiplexer channel.
        let multiplxer = self.multiplexer.clone();
        let mut channels = multiplxer.channels.write().unwrap();
        let ch = channels.get_mut(&self.id).expect(&format!(
            "Failed to get peer event buffer for ID {:#}",
            self.id
        ));

        // First check: try to receive an event.
        //info!("Poll receiving...");
        if let Some(ev) = ch.recv_ev(&mut self.last_ev) {
            return Poll::Ready(Some(ev));
        }

        // No event yet: register the waker.
        ch.wakers.insert(self.receiver_id, cx.waker().clone());

        /*
        // Double-check: an event could have been sent right after the previous check.
        info!("Waker woke up, receiving...");
        if let Some(ev) = ch.recv_ev(self.last_ev) {
            self.last_ev += 1;
            // Clear the waker because we are about to return an event.
            ch.waker = None;
            return Poll::Ready(Some(ev));
        } */

        Poll::Pending
    }
}

impl Multiplexer {
    pub fn new() -> Self {
        Self {
            //map: Arc::new(RwLock::new(HashMap::new())),
            channels: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /*
    pub fn add(&mut self, peer_id: String) -> Result<()> {
        //let (tx, _) = broadcast::channel::<NetworkEvent>(10);
        //self.map.write().unwrap().insert(peer_id, tx);
        self.channels.write().unwrap().insert(peer_id, MultiplexerChannel::default());
        Ok(())
    }*/

    pub fn get_channel(&self, peer_id: Id) -> Channel {
        let mut channels = self.channels.write().unwrap();
        let mut channel = channels
            .entry(peer_id.clone())
            .or_insert_with(|| MultiplexerChannel::new(peer_id.clone()));
        let last_ev = if channel.num_receivers == 0 {
            channel.last_ev - channel.buffer.len()
        } else {
            channel.last_ev
        };
        let receiver_id = channel.next_receiver_id;
        channel.next_receiver_id += 1;
        channel.num_receivers += 1;
        //info!("Added receiver for {}.", peer_id);

        // Each receiver keeps its own read position. If the peer rebinds or the
        // channel is re-established after a momentary disconnect, we still need to
        // drain the queued backlog rather than starting at the channel's current
        // global counter.
        Channel {
            last_ev,
            receiver_id,
            id: peer_id,
            multiplexer: self.clone(),
        }
    }

    /*
    // TODO: move into helper function elsewhere
    // Used for checking if type T is a certian variant
    pub fn try_recv<T>(&mut self, peer_id: Uuid) -> Option<NetworkEvent> where T: Typed {
        let mut buffer = self.buffer.write().unwrap();
        let mut buffer = buffer.get_mut(&peer_id).unwrap();
        if let Some(index) = buffer.iter().position(|x| {
            if let ReflectRef::Enum(enum_ref) = x.ev.as_reflect().reflect_ref() {

                let type_registry = TypeRegistry::default();
                if let TypeInfo::Enum(enum_info) = type_registry.get_type_info(enum_ref.type_id()).unwrap() {
                    enum_info.variant_at(index)
                }


                //if let VariantType::Tuple(struct_type) = enum_ref.variant()

                //}
            }

            //DynamicEnum::
            //if let TypeInfo::Enum(enum_info) = type_registry.get_type_info(x.ev.type_id()) {
            //    enum_info.
            //}

            if x.ev.type_id() == T::type_info().type_id() {

            }
            true
        }) {
            vec.remove(index);
        }
        buffer.pop()

    }
    */

    //pub async fn recv(&mut self, recv_id: Uuid) -> Result<NetworkEvent> {
    //    let sender = self.map.read().unwrap().get(&recv_id).unwrap().to_owned();
    //    Ok(sender.subscribe().recv().await?)
    //}

    pub fn send(&self, recipient_id: Id, ev: NetworkEvent) {
        //dbg!(recv_id);
        //let sender = self.map.read().unwrap().get(&recv_id).unwrap()./to_owned();
        //sender.send(ev.clone()).unwrap();

        let mut channels = self.channels.write().unwrap();
        channels
            .entry(recipient_id.clone())
            .or_insert_with(move || MultiplexerChannel::new(recipient_id))
            .send_ev(ev);
    }

    pub fn send_ev<T>(&self, sender_id: Id, receiver_id: Id, ev: T)
    where
        T: Struct,
    {
        self.send(receiver_id, NetworkEvent::new(sender_id, ev));
    }

    /// Queue a local event that is discarded at dequeue if its authority is retired.
    /// Callers must still recheck authority across subsequent asynchronous effects.
    pub fn send_guarded(&self, recipient_id: Id, ev: NetworkEvent, active: Arc<AtomicBool>) {
        self.channels.write().unwrap()
            .entry(recipient_id)
            .or_insert_with(|| MultiplexerChannel::new(recipient_id))
            .send_guarded(ev, Some(active));
    }

    pub async fn recv_ev<T>(&self, receiver_id: Id, sender_id: Id) -> Result<T>
    where
        T: Reflect + FromReflect + Typed,
    {
        let mut rx = self.get_channel(receiver_id);
        loop {
            let network_ev = std::future::poll_fn(|cx| {
                let mut channels = self.channels.write().unwrap();
                let channel = channels.get_mut(&rx.id).unwrap();
                match channel.recv_ev(&mut rx.last_ev) {
                    Some(event) => Poll::Ready(event),
                    None => {
                        channel.wakers.insert(rx.receiver_id, cx.waker().clone());
                        Poll::Pending
                    }
                }
            }).await;
            {
                if network_ev.peer_id == sender_id {
                    if let Some(ev) = network_ev.get_ev::<T>() {
                        return Ok(ev);
                    }

                    /*
                    if let ReflectRef::Enum(enum_ref) = ev.reflect_ref() {
                        let s = enum_ref.field_at(0).unwrap();

                        if let TypeInfo::Struct(_struct_info) = T::type_info()
                        {
                            if _struct_info.type_path() == s.reflect_type_path() {

                                let mut t = T::from_reflect(s).unwrap();

                                //let mut t = T::default();
                                //t.apply(s);

                                return Ok(t);
                            }
                        }
                    }
                    */
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typed_receive_yields_and_wakes_for_matching_event() {
        use std::future::Future;
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::task::Wake;

        struct WakeFlag(AtomicBool);
        impl Wake for WakeFlag {
            fn wake(self: Arc<Self>) {
                self.0.store(true, Ordering::SeqCst);
            }
        }

        let multiplexer = Multiplexer::new();
        let recipient_id = Id::new();
        let sender_id = Id::new();
        let entity_id = Id::new();
        let flag = Arc::new(WakeFlag(AtomicBool::new(false)));
        let waker = Waker::from(flag.clone());
        let mut context = Context::from_waker(&waker);
        let mut receive = std::pin::pin!(multiplexer.recv_ev::<TrackRecordEvent>(recipient_id, sender_id));

        assert!(receive.as_mut().poll(&mut context).is_pending());
        multiplexer.send_ev(Id::new(), recipient_id, TrackRecordEvent { entity_id });
        assert!(flag.0.swap(false, Ordering::SeqCst));
        assert!(receive.as_mut().poll(&mut context).is_pending());
        multiplexer.send_ev(sender_id, recipient_id, TrackRecordEvent { entity_id });
        assert!(flag.0.load(Ordering::SeqCst));
        match receive.as_mut().poll(&mut context) {
            Poll::Ready(Ok(event)) => assert_eq!(event.entity_id, entity_id),
            _ => panic!("expected the matching event"),
        }
    }

    #[test]
    fn cancelling_typed_receive_removes_its_subscription() {
        use std::future::Future;

        let multiplexer = Multiplexer::new();
        let recipient_id = Id::new();
        let sender_id = Id::new();
        let mut context = Context::from_waker(Waker::noop());
        let mut receive = Box::pin(multiplexer.recv_ev::<TrackRecordEvent>(recipient_id, sender_id));
        assert!(receive.as_mut().poll(&mut context).is_pending());
        drop(receive);
        assert!(!multiplexer.channels.read().unwrap().contains_key(&recipient_id));
    }

    #[test]
    fn queued_events_are_not_dropped_before_receiver_registration() {
        let multiplexer = Multiplexer::new();
        let sender_id = Id::new();
        let recipient_id = Id::new();
        let record_id = Id::new();

        multiplexer.send(
            recipient_id.clone(),
            NetworkEvent::new(
                sender_id.clone(),
                TrackRecordEvent {
                    entity_id: record_id.clone(),
                },
            ),
        );

        let mut rx = multiplexer.get_channel(recipient_id.clone());
        let ev = rx
            .try_recv()
            .expect("queued event should still be available");

        assert_eq!(ev.peer_id, sender_id);
        let tracked = ev
            .get_ev::<TrackRecordEvent>()
            .expect("network event payload should deserialize");
        assert_eq!(tracked.entity_id, record_id);
        assert!(rx.try_recv().is_none());
    }

    #[test]
    fn receiver_state_cannot_advance_past_channel_state() {
        let mut channel = MultiplexerChannel::new(Id::new());
        let sender_id = Id::new();
        let record_id = Id::new();

        channel.send_ev(NetworkEvent::new(
            sender_id.clone(),
            TrackRecordEvent {
                entity_id: record_id.clone(),
            },
        ));

        let mut last_ev = 2usize;
        assert!(channel.recv_ev(&mut last_ev).is_none());
        assert_eq!(last_ev, channel.last_ev);
    }
}
