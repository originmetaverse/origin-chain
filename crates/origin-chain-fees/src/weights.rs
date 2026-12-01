// SPDX-License-Identifier: Apache-2.0
// Origin Chain — Pilar 4 · Charon
//
// ATENCION AL LEER ESTOS NUMEROS: un weight es una LATENCIA, y una latencia sin
// el hardware y el perfil de potencia que la produjeron no se puede reproducir.
// La cabecera dice HOSTNAME y CPU: creele a eso y a nada mas. Un weight medido
// en un portatil y cobrado en un Pi 5 es mispricing estructural, solo que
// invisible. Los numeros CANONICOS de mainnet salen del banco de referencia
// (Pi 5, governor y aislamiento declarados), no de la maquina de quien compila.

// L-20 · MEDIDA LIMPIA, SIN SANTUARIO · FIRMA DE LAURHA (request:d8e196371ab391d8, 2026-12-01).
//   CyberDeckRP1, Raspberry Pi 5, kernel 6.18.34+rpt-rpi-2712; núcleo 3 por taskset,
//   sin aislamiento del kernel, governor ondemand a 2,4 GHz, throttled 0x0, 55-60 °C.
//   Cinco tandas aceptadas de seis intentos. Tiempo ajeno en el núcleo 3: 0,0-0,1 %.
//   gitea-runner: tomó la tarea 5966 a las 00:23:49, tras la tanda 1; el intento 2 se
//   descartó por procesos de las tareas 5966 y 5967 (6 muestras de 1 s).
//   Ningún proceso suyo salvo el demonio durante las tandas aceptadas ni en las cinco
//   muestras previas, una cada 2 s. El vigía no ve el trabajo dentro del demonio.
//   El journal no muestra nuevas tareas entre las 00:24:05 y las 00:40 (tandas 2 a 5).
//   Charon midió por delegación de Laurha; frame-omni-bencher 0.15.0, 50 pasos, 20 repeticiones.
//   WASM de banco 851e0a6: 3250d6468ead50fcb4674cda9fcb04abbbd2ba3854c2835466d129c66d250328.
//   SHA256SUMS 2c462bb66607508ee5e837c347be1c9d74a57de27c7c0791b2fa517a885f8c01 (65/65).
//   fundidos/origin_chain_fees.rs: a4d8d3b949da3705614cd3cbe56ad19e540f25370b21f4780a6e52809b13523f.
//   set_tier_profile fue el control: 23,148 µs aquí y 23,111 µs en el certificado de Laurha en
//   santuario del 24-oct (spec 16, main 3cd1068, evidencia d930c5e1…). Es el mismo código, así que
//   cobra el máximo de los dos, como manda scripts/bench/ensamblar-pesos.py: 23,148 µs (Charon, 1-dic).
//   Los cuatro métodos nuevos reproducen el máximo de las cinco tandas. El tiempo
//   incluye ambas consultas del contador; DbWeight suma las tres claves distintas.
//   El setter ejecuta el cambio y el evento; su peso incluye 5 lecturas y 3 escrituras.

//! Weights AUTOGENERADOS para `origin_chain_fees` — NO editar a mano.
//!
//! Regenerar: `scripts/bench/regen-weights.sh` (ver ese script para el
//! procedimiento completo y el hardware al que hay que creerle).
//!
//! GENERADO POR SUBSTRATE BENCHMARK CLI VERSION 51.0.0
//! FECHA: 2026-12-01, STEPS: `50`, REPEAT: `20`
//! HOSTNAME: `CyberDeckRP1`, CPU: `<UNKNOWN>`
//! WASM-EXECUTION: `Compiled`, DB CACHE: 1024

// Comando ejecutado:
// /home/davidherran/.cargo/bin/frame-omni-bencher
// v1
// benchmark
// pallet
// --runtime
// /home/davidherran/charon/bench/l20/l20-banco-pi5/origin_chain_runtime_spec25_851e0a6_bench.compact.compressed.wasm
// --genesis-builder-preset
// development
// --pallet
// origin_chain_fees
// --extrinsic
// 
// --steps
// 50
// --repeat
// 20
// --template
// /home/davidherran/charon/bench/origin-weights-template.hbs
// --header
// /home/davidherran/charon/bench/HEADER.txt
// --json-file
// /home/davidherran/charon/bench/salidas/spec25-l20-20261201-002328/intentos/i1/origin_chain_fees.json
// --output
// /home/davidherran/charon/bench/salidas/spec25-l20-20261201-002328/intentos/i1/origin_chain_fees.rs

#![cfg_attr(rustfmt, rustfmt_skip)]
#![allow(unused_parens)]
#![allow(unused_imports)]
#![allow(missing_docs)]

use core::marker::PhantomData;
use frame_support::{traits::Get, weights::constants::RocksDbWeight, weights::Weight};

/// Trait de weights para los extrinsics de `origin_chain_fees`.
// MAXIMO DE N = 5 PROCESOS (scripts/bench/max-de-n.py): cada coeficiente
// de tiempo y de proof es el maximo de los N; reads/writes iguales en los N.
// Entradas (sha256[:12]): ef8b970fa121 ef286991122f 139685e68dbd 5d23d4d8119f c74956ce1de7

pub trait WeightInfo {
	/// Peso de `set_tier_profile` — MEDIDO sobre el WASM, no estimado a mano.
	fn set_tier_profile() -> Weight;
	/// Peso de `set_subsidy_policy` — MEDIDO sobre el WASM, no estimado a mano.
	fn set_subsidy_policy() -> Weight;
	/// Peso de `quota_new_account` — MEDIDO sobre el WASM, no estimado a mano.
	fn quota_new_account() -> Weight;
	/// Peso de `quota_last_gift` — MEDIDO sobre el WASM, no estimado a mano.
	fn quota_last_gift() -> Weight;
	/// Peso de `quota_exhausted` — MEDIDO sobre el WASM, no estimado a mano.
	fn quota_exhausted() -> Weight;
}

/// Weights parametrizados por el `DbWeight` real del runtime.
pub struct SubstrateWeight<T>(PhantomData<T>);
impl<T: frame_system::Config> WeightInfo for SubstrateWeight<T> {
	/// Storage: `System::Number` (r:1 w:0)
	/// Proof: `System::Number` (`max_values`: Some(1), `max_size`: Some(4), added: 499, mode: `MaxEncodedLen`)
	/// Storage: `System::ExecutionPhase` (r:1 w:0)
	/// Proof: `System::ExecutionPhase` (`max_values`: Some(1), `max_size`: Some(5), added: 500, mode: `MaxEncodedLen`)
	/// Storage: `System::EventCount` (r:1 w:1)
	/// Proof: `System::EventCount` (`max_values`: Some(1), `max_size`: Some(4), added: 499, mode: `MaxEncodedLen`)
	/// Storage: `System::Events` (r:1 w:1)
	/// Proof: `System::Events` (`max_values`: Some(1), `max_size`: None, mode: `Measured`)
	/// Storage: `Fees::TierProfiles` (r:0 w:1)
	/// Proof: `Fees::TierProfiles` (`max_values`: None, `max_size`: Some(50), added: 2525, mode: `MaxEncodedLen`)
	fn set_tier_profile() -> Weight {
		// Proof size en bytes:
		//  Medido:    `20`
		//  Estimado:  `1505`
		// Tiempo minimo de ejecucion: 21_574_000 picosegundos.
		Weight::from_parts(23_148_000, 0)
			.saturating_add(Weight::from_parts(0, 1505))
			.saturating_add(T::DbWeight::get().reads(4_u64))
			.saturating_add(T::DbWeight::get().writes(3_u64))
	}
	/// Storage: `Fees::FreeSubsidyPolicy` (r:1 w:1)
	/// Proof: `Fees::FreeSubsidyPolicy` (`max_values`: Some(1), `max_size`: Some(16), added: 511, mode: `MaxEncodedLen`)
	/// Storage: `System::Number` (r:1 w:0)
	/// Proof: `System::Number` (`max_values`: Some(1), `max_size`: Some(4), added: 499, mode: `MaxEncodedLen`)
	/// Storage: `System::ExecutionPhase` (r:1 w:0)
	/// Proof: `System::ExecutionPhase` (`max_values`: Some(1), `max_size`: Some(5), added: 500, mode: `MaxEncodedLen`)
	/// Storage: `System::EventCount` (r:1 w:1)
	/// Proof: `System::EventCount` (`max_values`: Some(1), `max_size`: Some(4), added: 499, mode: `MaxEncodedLen`)
	/// Storage: `System::Events` (r:1 w:1)
	/// Proof: `System::Events` (`max_values`: Some(1), `max_size`: None, mode: `Measured`)
	fn set_subsidy_policy() -> Weight {
		// Proof size en bytes:
		//  Medido:    `169`
		//  Estimado:  `1654`
		// Tiempo minimo de ejecucion: 27_352_000 picosegundos.
		Weight::from_parts(29_241_000, 0)
			.saturating_add(Weight::from_parts(0, 1654))
			.saturating_add(T::DbWeight::get().reads(5_u64))
			.saturating_add(T::DbWeight::get().writes(3_u64))
	}
	/// Storage: `Fees::FreeSubsidyPolicy` (r:1 w:0)
	/// Proof: `Fees::FreeSubsidyPolicy` (`max_values`: Some(1), `max_size`: Some(16), added: 511, mode: `MaxEncodedLen`)
	/// Storage: `System::Number` (r:1 w:0)
	/// Proof: `System::Number` (`max_values`: Some(1), `max_size`: Some(4), added: 499, mode: `MaxEncodedLen`)
	/// Storage: `Fees::FreeSubsidyUsage` (r:1 w:1)
	/// Proof: `Fees::FreeSubsidyUsage` (`max_values`: None, `max_size`: Some(60), added: 2535, mode: `MaxEncodedLen`)
	fn quota_new_account() -> Weight {
		// Proof size en bytes:
		//  Medido:    `116`
		//  Estimado:  `3525`
		// Tiempo minimo de ejecucion: 22_444_000 picosegundos.
		Weight::from_parts(23_426_000, 0)
			.saturating_add(Weight::from_parts(0, 3525))
			.saturating_add(T::DbWeight::get().reads(3_u64))
			.saturating_add(T::DbWeight::get().writes(1_u64))
	}
	/// Storage: `Fees::FreeSubsidyPolicy` (r:1 w:0)
	/// Proof: `Fees::FreeSubsidyPolicy` (`max_values`: Some(1), `max_size`: Some(16), added: 511, mode: `MaxEncodedLen`)
	/// Storage: `System::Number` (r:1 w:0)
	/// Proof: `System::Number` (`max_values`: Some(1), `max_size`: Some(4), added: 499, mode: `MaxEncodedLen`)
	/// Storage: `Fees::FreeSubsidyUsage` (r:1 w:1)
	/// Proof: `Fees::FreeSubsidyUsage` (`max_values`: None, `max_size`: Some(60), added: 2535, mode: `MaxEncodedLen`)
	fn quota_last_gift() -> Weight {
		// Proof size en bytes:
		//  Medido:    `198`
		//  Estimado:  `3525`
		// Tiempo minimo de ejecucion: 26_185_000 picosegundos.
		Weight::from_parts(27_666_000, 0)
			.saturating_add(Weight::from_parts(0, 3525))
			.saturating_add(T::DbWeight::get().reads(3_u64))
			.saturating_add(T::DbWeight::get().writes(1_u64))
	}
	/// Storage: `Fees::FreeSubsidyPolicy` (r:1 w:0)
	/// Proof: `Fees::FreeSubsidyPolicy` (`max_values`: Some(1), `max_size`: Some(16), added: 511, mode: `MaxEncodedLen`)
	/// Storage: `System::Number` (r:1 w:0)
	/// Proof: `System::Number` (`max_values`: Some(1), `max_size`: Some(4), added: 499, mode: `MaxEncodedLen`)
	/// Storage: `Fees::FreeSubsidyUsage` (r:1 w:0)
	/// Proof: `Fees::FreeSubsidyUsage` (`max_values`: None, `max_size`: Some(60), added: 2535, mode: `MaxEncodedLen`)
	fn quota_exhausted() -> Weight {
		// Proof size en bytes:
		//  Medido:    `198`
		//  Estimado:  `3525`
		// Tiempo minimo de ejecucion: 22_833_000 picosegundos.
		Weight::from_parts(33_000_000, 0)
			.saturating_add(Weight::from_parts(0, 3525))
			.saturating_add(T::DbWeight::get().reads(3_u64))
	}
}

/// Impl para mocks y tests — `RocksDbWeight` directo, sin necesitar `T`.
impl WeightInfo for () {
	fn set_tier_profile() -> Weight {
		Weight::from_parts(23_148_000, 0)
			.saturating_add(Weight::from_parts(0, 1505))
			.saturating_add(RocksDbWeight::get().reads(4_u64))
			.saturating_add(RocksDbWeight::get().writes(3_u64))
	}
	fn set_subsidy_policy() -> Weight {
		Weight::from_parts(29_241_000, 0)
			.saturating_add(Weight::from_parts(0, 1654))
			.saturating_add(RocksDbWeight::get().reads(5_u64))
			.saturating_add(RocksDbWeight::get().writes(3_u64))
	}
	fn quota_new_account() -> Weight {
		Weight::from_parts(23_426_000, 0)
			.saturating_add(Weight::from_parts(0, 3525))
			.saturating_add(RocksDbWeight::get().reads(3_u64))
			.saturating_add(RocksDbWeight::get().writes(1_u64))
	}
	fn quota_last_gift() -> Weight {
		Weight::from_parts(27_666_000, 0)
			.saturating_add(Weight::from_parts(0, 3525))
			.saturating_add(RocksDbWeight::get().reads(3_u64))
			.saturating_add(RocksDbWeight::get().writes(1_u64))
	}
	fn quota_exhausted() -> Weight {
		Weight::from_parts(33_000_000, 0)
			.saturating_add(Weight::from_parts(0, 3525))
			.saturating_add(RocksDbWeight::get().reads(3_u64))
	}
}

#[cfg(test)]
mod guard {
	use super::*;

	/// NINGUN EXTRINSIC PUEDE DECLARAR `proof_size = 0`.
	///
	/// El `proof_size` es lo que el block-builder usa para no pasarse del limite
	/// de PoV. Un cero no dice «este extrinsic no toca storage»: dice «miento
	/// sobre lo que va a ocupar la prueba», y con eso entra en un bloque mucho
	/// mas de lo que cabe.
	///
	/// El test nace de un error propio y de la peor clase: la cabecera de los
	/// weights interinos afirmaba que `T::DbWeight` «puebla tanto ref_time como
	/// proof_size … cerrando el hueco». Es falso y se comprueba en la fuente —
	/// `sp_weights::RuntimeDbWeight` solo tiene los campos `read` y `write`, y
	/// `reads(r)` devuelve `Weight::from_parts(read * r, 0)`. Los interinos
	/// arreglaron reads/writes y dejaron el proof_size donde estaba: en 0. La
	/// afirmacion de haberlo cerrado sobrevivio mas de un mes sin que ninguna
	/// lectura la desmintiera; la desmintio una medicion.
	///
	/// Esta lista la GENERA la plantilla a partir de los benchmarks reales, asi
	/// que no puede quedarse corta cuando se anada un extrinsic nuevo.
	#[test]
	fn ningun_weight_declara_proof_size_cero() {
		let casos: &[(&str, Weight)] = &[
			("set_tier_profile", <() as WeightInfo>::set_tier_profile()),
			("set_subsidy_policy", <() as WeightInfo>::set_subsidy_policy()),
			("quota_new_account", <() as WeightInfo>::quota_new_account()),
			("quota_last_gift", <() as WeightInfo>::quota_last_gift()),
			("quota_exhausted", <() as WeightInfo>::quota_exhausted()),
		];
		for (nombre, w) in casos {
			assert!(
				w.proof_size() > 0,
				"`{nombre}` declara proof_size = 0: miente al block-builder sobre el peso PoV"
			);
			assert!(
				w.ref_time() > 0,
				"`{nombre}` declara ref_time = 0: el extrinsic saldria gratis"
			);
		}
	}
}
