// Copyright (C) 2024-2026 Tristan Stoltz / Luminous Dynamics
// SPDX-License-Identifier: AGPL-3.0-or-later
//! Network session — ties transport, authority, and state sync together.
//!
//! The game loop calls `session.tick()` each frame, which:
//! 1. Polls the transport for incoming messages
//! 2. Applies received physics state to remote bodies
//! 3. Sends local authority bodies' state to peers
//! 4. Handles authority claim/release messages

use std::collections::HashMap;

use crate::authority::SpatialAuthority;
use crate::config::NetworkConfig;
use crate::peer::{PeerId, PeerState};
use crate::transport::{
    decode_entity_authority_frame, encode_entity_authority_frame, AuthorityMessage,
    BodyStateUpdate, Channel, EntityAuthorityEnvelope, PhysicsSync, Transport, TransportEvent,
    ENTITY_AUTHORITY_FRAME_MAGIC, ENTITY_AUTHORITY_PROTOCOL_VERSION,
    MAX_ENTITY_AUTHORITY_FRAME_BYTES,
};

/// An entity-authority envelope received from a transport peer.
///
/// The sender is transport metadata, not a verified cryptographic identity.
/// The caller must authenticate the envelope and its receipt before applying it.
#[derive(Debug, Clone)]
pub struct RemoteEntityAuthorityMessage {
    pub sender: PeerId,
    pub envelope: EntityAuthorityEnvelope,
}

/// A multiplayer network session.
pub struct NetworkSession<T: Transport> {
    /// The underlying transport (WebRTC, loopback, etc.).
    pub transport: T,
    /// Network configuration.
    pub config: NetworkConfig,
    /// Spatial authority system.
    pub authority: SpatialAuthority,
    /// Known peers.
    pub peers: HashMap<PeerId, PeerState>,
    /// Current tick.
    pub tick: u64,
    /// Received physics updates from remote peers (consumed by game loop).
    pub incoming_physics: Vec<PhysicsSync>,
    /// Received legacy BodyHandle authority messages (consumed by game loop).
    pub incoming_authority: Vec<AuthorityMessage>,
    /// Received versioned NetId authority envelopes (still untrusted).
    pub incoming_entity_authority: Vec<RemoteEntityAuthorityMessage>,
    /// Cumulative count of malformed, unsupported or invalid entity-authority frames.
    pub rejected_entity_authority_frames: u64,
}

impl<T: Transport> NetworkSession<T> {
    /// Create a new session with the given transport and config.
    pub fn new(transport: T, config: NetworkConfig) -> Self {
        let local_id = transport.local_peer_id();
        Self {
            transport,
            config,
            authority: SpatialAuthority::new(local_id, 100.0),
            peers: HashMap::new(),
            tick: 0,
            incoming_physics: Vec::new(),
            incoming_authority: Vec::new(),
            incoming_entity_authority: Vec::new(),
            rejected_entity_authority_frames: 0,
        }
    }

    /// Join a room and start peer discovery.
    pub fn join(&mut self, room_id: &str) -> Result<(), String> {
        self.transport.connect(room_id)
    }

    /// Leave the session.
    pub fn leave(&mut self) {
        self.transport.disconnect();
        self.peers.clear();
    }

    /// Process one tick of networking.
    ///
    /// Call this once per game tick. It:
    /// 1. Polls transport for events
    /// 2. Handles peer connect/disconnect
    /// 3. Deserializes incoming physics and authority messages
    /// 4. Clears stale data from previous tick
    pub fn tick(&mut self) {
        self.tick += 1;
        self.incoming_physics.clear();
        self.incoming_authority.clear();
        self.incoming_entity_authority.clear();

        let events = self.transport.poll();
        for event in events {
            match event {
                TransportEvent::PeerConnected(peer_id) => {
                    let peer = PeerState::remote(peer_id, format!("Peer-{}", peer_id.0), 0);
                    self.peers.insert(peer_id, peer);
                }
                TransportEvent::PeerDisconnected(peer_id) => {
                    self.peers.remove(&peer_id);
                }
                TransportEvent::Message(msg) => {
                    // Update last-seen
                    if let Some(peer) = self.peers.get_mut(&msg.from) {
                        peer.mark_seen(self.tick);
                    }

                    match msg.channel {
                        Channel::Unreliable => {
                            // Physics state update
                            if let Ok(sync) = rmp_serde::from_slice::<PhysicsSync>(&msg.data) {
                                self.incoming_physics.push(sync);
                            }
                        }
                        Channel::Reliable => {
                            // New NetId authority frames have an explicit magic prefix so
                            // they cannot be confused with legacy BodyHandle authority enums.
                            if msg.data.starts_with(ENTITY_AUTHORITY_FRAME_MAGIC) {
                                if msg.data.len() > MAX_ENTITY_AUTHORITY_FRAME_BYTES {
                                    self.rejected_entity_authority_frames = self
                                        .rejected_entity_authority_frames
                                        .saturating_add(1);
                                    continue;
                                }
                                match decode_entity_authority_frame(&msg.data) {
                                    Ok(Some(envelope))
                                        if envelope.protocol_version
                                            == ENTITY_AUTHORITY_PROTOCOL_VERSION
                                            && envelope.world_id != [0; 16] =>
                                    {
                                        self.incoming_entity_authority
                                            .push(RemoteEntityAuthorityMessage {
                                                sender: msg.from,
                                                envelope,
                                            });
                                    }
                                    _ => {
                                        self.rejected_entity_authority_frames = self
                                            .rejected_entity_authority_frames
                                            .saturating_add(1);
                                    }
                                }
                            } else if let Ok(auth) =
                                rmp_serde::from_slice::<AuthorityMessage>(&msg.data)
                            {
                                self.incoming_authority.push(auth);
                            }
                        }
                    }
                }
                TransportEvent::SignalingConnected => {}
                TransportEvent::SignalingDisconnected => {}
                TransportEvent::Error(e) => {
                    // Log but don't crash — graceful degradation
                    #[cfg(feature = "logging")]
                    eprintln!("[symtropy-net] Transport error: {e}");
                    let _ = e;
                }
            }
        }

        // Expire stale peers
        let timeout =
            self.config.authority_timeout_ms / (1000 / self.config.send_rate_hz as u64).max(1);
        let stale: Vec<PeerId> = self
            .peers
            .iter()
            .filter(|(_, p)| !p.is_alive(self.tick, timeout))
            .map(|(id, _)| *id)
            .collect();
        for id in stale {
            self.peers.remove(&id);
        }
    }

    /// Send local physics state to all peers.
    ///
    /// Call after computing physics for bodies the local peer has authority over.
    pub fn send_physics(&mut self, bodies: Vec<BodyStateUpdate>) {
        if bodies.is_empty() || self.transport.peer_count() == 0 {
            return;
        }

        let sync = PhysicsSync {
            tick: self.tick,
            authority: self.transport.local_peer_id().0,
            bodies,
        };

        if let Ok(data) = rmp_serde::to_vec(&sync) {
            let _ = self.transport.broadcast(Channel::Unreliable, &data);
        }
    }

    /// Send a legacy BodyHandle authority message to all peers.
    pub fn send_authority(&mut self, msg: &AuthorityMessage) {
        if let Ok(data) = rmp_serde::to_vec(msg) {
            let _ = self.transport.broadcast(Channel::Reliable, &data);
        }
    }

    /// Send a versioned NetId authority envelope to all peers.
    ///
    /// This only frames and transports the message. It does not sign it or
    /// establish that its sender/receipt is trusted.
    pub fn send_entity_authority(
        &mut self,
        envelope: &EntityAuthorityEnvelope,
    ) -> Result<(), String> {
        if envelope.protocol_version != ENTITY_AUTHORITY_PROTOCOL_VERSION {
            return Err(format!(
                "Unsupported entity-authority protocol version: {}",
                envelope.protocol_version
            ));
        }
        if envelope.world_id == [0; 16] {
            return Err("Entity-authority world ID must be non-zero".to_string());
        }
        let frame =
            encode_entity_authority_frame(envelope).map_err(|error| error.to_string())?;
        self.transport.broadcast(Channel::Reliable, &frame)
    }

    /// Number of connected peers.
    pub fn peer_count(&self) -> usize {
        self.peers.len()
    }

    /// Whether we're in a multiplayer session.
    pub fn is_multiplayer(&self) -> bool {
        self.transport.peer_count() > 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::loopback::loopback_pair;

    #[test]
    fn session_join_and_tick() {
        let (a_transport, _b_transport) = loopback_pair();
        let config = NetworkConfig::local_test();
        let mut session = NetworkSession::new(a_transport, config);

        session.join("test-room").unwrap();
        session.tick();
        assert_eq!(session.tick, 1);
    }

    #[test]
    fn session_send_receive_physics() {
        let (a_transport, b_transport) = loopback_pair();
        let config = NetworkConfig::local_test();

        let mut session_a = NetworkSession::new(a_transport, config.clone());
        let mut session_b = NetworkSession::new(b_transport, config);

        session_a.join("test").unwrap();
        session_b.join("test").unwrap();

        // A sends physics
        session_a.send_physics(vec![BodyStateUpdate {
            body_id: 1,
            position: [10.0, 20.0, 0.0],
            velocity: [1.0, 0.0, 0.0],
            rotation: [1.0, 0.0, 0.0, 0.0],
            angular_velocity: [0.0, 0.0, 0.0],
        }]);

        // B receives on next tick
        session_b.tick();
        assert_eq!(session_b.incoming_physics.len(), 1);
        assert_eq!(session_b.incoming_physics[0].bodies[0].body_id, 1);
        assert_eq!(session_b.incoming_physics[0].bodies[0].position[0], 10.0);
    }

    #[test]
    fn session_send_receive_entity_authority_envelope() {
        use crate::transport::{EntityAuthorityMessage, ENTITY_AUTHORITY_PROTOCOL_VERSION};
        use symtropy_net_core::epoch_authority::HandoffProposal;
        use symtropy_physics::body::NetId;

        let (a_transport, b_transport) = loopback_pair();
        let config = NetworkConfig::local_test();
        let mut session_a = NetworkSession::new(a_transport, config.clone());
        let mut session_b = NetworkSession::new(b_transport, config);
        session_a.join("world-alpha").unwrap();
        session_b.join("world-alpha").unwrap();

        let envelope = EntityAuthorityEnvelope {
            protocol_version: ENTITY_AUTHORITY_PROTOCOL_VERSION,
            world_id: [0xA5; 16],
            message: EntityAuthorityMessage::Prepare(HandoffProposal {
                handoff_id: [1; 16],
                entity: NetId(9001),
                source_owner: PeerId(0),
                source_epoch: 7,
                source_lease_generation: 40,
                expected_state_version: 3,
                destination_owner: PeerId(1),
                next_epoch: 8,
                state_digest: [9; 32],
            }),
        };

        session_a.send_entity_authority(&envelope).unwrap();
        session_b.tick();

        assert_eq!(session_b.incoming_entity_authority.len(), 1);
        assert_eq!(session_b.incoming_authority.len(), 0);
        assert_eq!(
            session_b.incoming_entity_authority[0].sender,
            PeerId(0)
        );
        assert_eq!(
            session_b.incoming_entity_authority[0].envelope,
            envelope
        );
        // Transport decoding is not a trust decision.
        assert_eq!(session_b.rejected_entity_authority_frames, 0);
    }

    #[test]
    fn session_drops_unsupported_entity_authority_version() {
        use crate::transport::{encode_entity_authority_frame, EntityAuthorityMessage};
        use symtropy_net_core::epoch_authority::HandoffProposal;
        use symtropy_physics::body::NetId;

        let (a_transport, b_transport) = loopback_pair();
        let config = NetworkConfig::local_test();
        let mut session_a = NetworkSession::new(a_transport, config.clone());
        let mut session_b = NetworkSession::new(b_transport, config);
        session_a.join("world-alpha").unwrap();
        session_b.join("world-alpha").unwrap();

        let envelope = EntityAuthorityEnvelope {
            protocol_version: ENTITY_AUTHORITY_PROTOCOL_VERSION + 1,
            world_id: [0xA5; 16],
            message: EntityAuthorityMessage::Prepare(HandoffProposal {
                handoff_id: [2; 16],
                entity: NetId(9002),
                source_owner: PeerId(0),
                source_epoch: 1,
                source_lease_generation: 1,
                expected_state_version: 0,
                destination_owner: PeerId(1),
                next_epoch: 2,
                state_digest: [8; 32],
            }),
        };
        let frame = encode_entity_authority_frame(&envelope).unwrap();
        session_a
            .transport
            .broadcast(Channel::Reliable, &frame)
            .unwrap();
        session_b.tick();

        assert!(session_b.incoming_entity_authority.is_empty());
        assert!(session_b.incoming_authority.is_empty());
        assert_eq!(session_b.rejected_entity_authority_frames, 1);
    }

    #[test]
    fn session_drops_zero_world_and_malformed_entity_authority_frames() {
        use crate::transport::{
            encode_entity_authority_frame, EntityAuthorityMessage, ENTITY_AUTHORITY_FRAME_MAGIC,
            MAX_ENTITY_AUTHORITY_FRAME_BYTES,
        };
        use symtropy_net_core::epoch_authority::HandoffProposal;
        use symtropy_physics::body::NetId;

        let (a_transport, b_transport) = loopback_pair();
        let config = NetworkConfig::local_test();
        let mut session_a = NetworkSession::new(a_transport, config.clone());
        let mut session_b = NetworkSession::new(b_transport, config);
        session_a.join("world-alpha").unwrap();
        session_b.join("world-alpha").unwrap();

        let envelope = EntityAuthorityEnvelope {
            protocol_version: ENTITY_AUTHORITY_PROTOCOL_VERSION,
            world_id: [0; 16],
            message: EntityAuthorityMessage::Prepare(HandoffProposal {
                handoff_id: [3; 16],
                entity: NetId(9003),
                source_owner: PeerId(0),
                source_epoch: 1,
                source_lease_generation: 1,
                expected_state_version: 0,
                destination_owner: PeerId(1),
                next_epoch: 2,
                state_digest: [7; 32],
            }),
        };
        let frame = encode_entity_authority_frame(&envelope).unwrap();
        session_a
            .transport
            .broadcast(Channel::Reliable, &frame)
            .unwrap();
        session_a
            .transport
            .broadcast(Channel::Reliable, b"SYEA-not-a-valid-msgpack-frame")
            .unwrap();
        let mut oversized = ENTITY_AUTHORITY_FRAME_MAGIC.to_vec();
        oversized.resize(MAX_ENTITY_AUTHORITY_FRAME_BYTES + 1, 0);
        session_a
            .transport
            .broadcast(Channel::Reliable, &oversized)
            .unwrap();
        session_b.tick();

        assert!(session_b.incoming_entity_authority.is_empty());
        assert!(session_b.incoming_authority.is_empty());
        assert_eq!(session_b.rejected_entity_authority_frames, 3);
    }

    #[test]
    fn session_send_receive_authority() {
        let (a_transport, b_transport) = loopback_pair();
        let config = NetworkConfig::local_test();

        let mut session_a = NetworkSession::new(a_transport, config.clone());
        let mut session_b = NetworkSession::new(b_transport, config);

        session_a.join("test").unwrap();
        session_b.join("test").unwrap();

        // A claims authority
        session_a.send_authority(&AuthorityMessage::Claim {
            body_ids: vec![1, 2, 3],
            peer_id: 0,
        });

        // B receives
        session_b.tick();
        assert_eq!(session_b.incoming_authority.len(), 1);
        match &session_b.incoming_authority[0] {
            AuthorityMessage::Claim { body_ids, peer_id } => {
                assert_eq!(body_ids, &[1, 2, 3]);
                assert_eq!(*peer_id, 0);
            }
            _ => panic!("Expected Claim"),
        }
    }
}
