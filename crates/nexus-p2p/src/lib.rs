//! Nodo P2P para la red local (LAN sin Internet).
//!
//! Primera versión: saludo entre nodos y consulta de recursos por TCP, y
//! descubrimiento de equipos por difusión UDP. Los mensajes se definen en
//! `proto/nexus.proto` y se codifican con Protocol Buffers.

pub mod descubrimiento;
pub mod mensajes;
pub mod nodo;

pub use descubrimiento::{Anuncio, Descubrimiento};
pub use mensajes::proto::v1;
pub use nodo::{NodoP2p, ServidorNodo};
