//! Nodo P2P para la red local (LAN sin Internet).
//!
//! Primera versión: saludo entre nodos y consulta de recursos por TCP.
//! Los mensajes se definen en `proto/nexus.proto` y se codifican con Protocol Buffers.

pub mod mensajes;
pub mod nodo;

pub use mensajes::proto::v1;
pub use nodo::{NodoP2p, ServidorNodo};
