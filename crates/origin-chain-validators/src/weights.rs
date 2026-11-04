// SPDX-License-Identifier: Apache-2.0
// Origin Chain — Pilar 4 · Charon
//
// ATENCION AL LEER ESTOS NUMEROS: un weight es una LATENCIA, y una latencia sin
// el hardware y el perfil de potencia que la produjeron no se puede reproducir.
// La cabecera dice HOSTNAME y CPU: creele a eso y a nada mas. Un weight medido
// en un portatil y cobrado en un Pi 5 es mispricing estructural, solo que
// invisible. Los numeros CANONICOS de mainnet salen del banco de referencia
// (Pi 5, governor y aislamiento declarados), no de la maquina de quien compila.

// SPEC 22: LOS 3 PESOS SALEN DEL CERTIFICADO DE LAURHA 🌊 en el banco de referencia de la rp1
// (CyberDeckRP1 · Raspberry Pi 5 · Cortex-A76), 2026-11-04 07:23-07:25 (-0500).
// - Santuario: núcleo 3 aislado, governor performance a 2,4 GHz, CI parada; 62 °C, throttled=0x0.
// - WASM del banco 66568bb7… (rama del spec 22 en c0e9401), steps 50, repeat 20, cinco procesos
//   y el máximo de los 5 (max-de-n.py f4107cc1…).
// - ENSAMBLADO con un solo certificado, el fundido de Laurha: los mismos números, y cada bloque
//   dice de dónde sale. scripts/bench/certificados/2026-11-04-spec22-laurha.rs (sha256
//   357052e5…), con su SHA256SUMS (ec1174b5…) al lado. Comprobarlo:
//     python3 scripts/bench/ensamblar-pesos.py --comprobar \
//       crates/origin-chain-validators/src/weights.rs \
//       scripts/bench/certificados/2026-11-04-spec22-laurha.rs
// - Control negativo del mismo banco: origin_chain_governance, que no cambia del 21 al 22, sale
//   entre 0,997 y 1,012 de su certificado del 21 en el tiempo mínimo, en las 17.
// - Lecturas y escrituras iguales a las del humo de Charon (sin santuario), que no se cobra.

//! Weights AUTOGENERADOS para `origin_chain_validators` — NO editar a mano.
//!
//! Regenerar: `scripts/bench/regen-weights.sh` (ver ese script para el
//! procedimiento completo y el hardware al que hay que creerle).
//!
//! GENERADO POR SUBSTRATE BENCHMARK CLI VERSION 51.0.0
//! FECHA: 2026-11-04, STEPS: `50`, REPEAT: `20`
//! HOSTNAME: `CyberDeckRP1`, CPU: `<UNKNOWN>`
//! WASM-EXECUTION: `Compiled`, DB CACHE: 1024

// Comando ejecutado:
// /home/davidherran/.cargo/bin/frame-omni-bencher
// v1
// benchmark
// pallet
// --runtime
// /home/davidherran/charon/bench-spec22/origin_chain_runtime_spec22_bench.compact.compressed.wasm
// --genesis-builder-preset
// development
// --pallet
// origin_chain_validators
// --extrinsic
// 
// --steps
// 50
// --repeat
// 20
// --template
// /home/davidherran/charon/bench-spec22/origin-weights-template.hbs
// --header
// /home/davidherran/charon/bench-spec22/HEADER.txt
// --output
// /home/davidherran/laurha-work/banco/spec22-20261104-0723/r1/origin_chain_validators.rs

#![cfg_attr(rustfmt, rustfmt_skip)]
#![allow(unused_parens)]
#![allow(unused_imports)]
#![allow(missing_docs)]

use core::marker::PhantomData;
use frame_support::{traits::Get, weights::constants::RocksDbWeight, weights::Weight};

/// Trait de weights para los extrinsics de `origin_chain_validators`.
// MAXIMO DE N = 5 PROCESOS (scripts/bench/max-de-n.py): cada coeficiente
// de tiempo y de proof es el maximo de los N; reads/writes iguales en los N.
// Entradas (sha256[:12]): 40dba75d2a86 a39b4b7388cb eb0d67aeabb3 e76d1e341064 7e71f480b073

pub trait WeightInfo {
	/// Peso de `add_validator` — MEDIDO sobre el WASM, no estimado a mano.
	fn add_validator() -> Weight;
	/// Peso de `remove_validator` — MEDIDO sobre el WASM, no estimado a mano.
	fn remove_validator() -> Weight;
	/// Peso de `forzar_rotacion` — MEDIDO sobre el WASM, no estimado a mano.
	fn forzar_rotacion() -> Weight;
}

/// Weights parametrizados por el `DbWeight` real del runtime.
pub struct SubstrateWeight<T>(PhantomData<T>);
impl<T: frame_system::Config> WeightInfo for SubstrateWeight<T> {
	/// Storage: `Validators::Validators` (r:1 w:1)
	/// Proof: `Validators::Validators` (`max_values`: Some(1), `max_size`: Some(1025), added: 1520, mode: `MaxEncodedLen`)
	/// Storage: `Session::NextKeys` (r:1 w:0)
	/// Proof: `Session::NextKeys` (`max_values`: None, `max_size`: None, mode: `Measured`)
	/// Storage: `System::Number` (r:1 w:0)
	/// Proof: `System::Number` (`max_values`: Some(1), `max_size`: Some(4), added: 499, mode: `MaxEncodedLen`)
	/// Storage: `System::ExecutionPhase` (r:1 w:0)
	/// Proof: `System::ExecutionPhase` (`max_values`: Some(1), `max_size`: Some(5), added: 500, mode: `MaxEncodedLen`)
	/// Storage: `System::EventCount` (r:1 w:1)
	/// Proof: `System::EventCount` (`max_values`: Some(1), `max_size`: Some(4), added: 499, mode: `MaxEncodedLen`)
	/// Storage: `System::Events` (r:1 w:1)
	/// Proof: `System::Events` (`max_values`: Some(1), `max_size`: None, mode: `Measured`)
	/// Storage: `Validators::CambioPendiente` (r:0 w:1)
	/// Proof: `Validators::CambioPendiente` (`max_values`: Some(1), `max_size`: Some(1), added: 496, mode: `MaxEncodedLen`)
	fn add_validator() -> Weight {
		// Proof size en bytes:
		//  Medido:    `1793`
		//  Estimado:  `5258`
		// Máximo por coeficiente de: 2026-11-04-spec22-laurha.
		Weight::from_parts(60_574_000, 0)
			.saturating_add(Weight::from_parts(0, 5_258))
			.saturating_add(T::DbWeight::get().reads(6_u64))
			.saturating_add(T::DbWeight::get().writes(4_u64))
	}
	/// Storage: `Validators::Validators` (r:1 w:1)
	/// Proof: `Validators::Validators` (`max_values`: Some(1), `max_size`: Some(1025), added: 1520, mode: `MaxEncodedLen`)
	/// Storage: `Session::NextKeys` (r:31 w:0)
	/// Proof: `Session::NextKeys` (`max_values`: None, `max_size`: None, mode: `Measured`)
	/// Storage: `System::Number` (r:1 w:0)
	/// Proof: `System::Number` (`max_values`: Some(1), `max_size`: Some(4), added: 499, mode: `MaxEncodedLen`)
	/// Storage: `System::ExecutionPhase` (r:1 w:0)
	/// Proof: `System::ExecutionPhase` (`max_values`: Some(1), `max_size`: Some(5), added: 500, mode: `MaxEncodedLen`)
	/// Storage: `System::EventCount` (r:1 w:1)
	/// Proof: `System::EventCount` (`max_values`: Some(1), `max_size`: Some(4), added: 499, mode: `MaxEncodedLen`)
	/// Storage: `System::Events` (r:1 w:1)
	/// Proof: `System::Events` (`max_values`: Some(1), `max_size`: None, mode: `Measured`)
	/// Storage: `Validators::CambioPendiente` (r:0 w:1)
	/// Proof: `Validators::CambioPendiente` (`max_values`: Some(1), `max_size`: Some(1), added: 496, mode: `MaxEncodedLen`)
	fn remove_validator() -> Weight {
		// Proof size en bytes:
		//  Medido:    `3732`
		//  Estimado:  `81447`
		// Máximo por coeficiente de: 2026-11-04-spec22-laurha.
		Weight::from_parts(263_093_000, 0)
			.saturating_add(Weight::from_parts(0, 81_447))
			.saturating_add(T::DbWeight::get().reads(36_u64))
			.saturating_add(T::DbWeight::get().writes(4_u64))
	}
	/// Storage: `System::Number` (r:1 w:0)
	/// Proof: `System::Number` (`max_values`: Some(1), `max_size`: Some(4), added: 499, mode: `MaxEncodedLen`)
	/// Storage: `Grandpa::PendingChange` (r:1 w:0)
	/// Proof: `Grandpa::PendingChange` (`max_values`: Some(1), `max_size`: Some(1294), added: 1789, mode: `MaxEncodedLen`)
	/// Storage: `Grandpa::Stalled` (r:1 w:0)
	/// Proof: `Grandpa::Stalled` (`max_values`: Some(1), `max_size`: Some(8), added: 503, mode: `MaxEncodedLen`)
	/// Storage: `Grandpa::NextForced` (r:1 w:0)
	/// Proof: `Grandpa::NextForced` (`max_values`: Some(1), `max_size`: Some(4), added: 499, mode: `MaxEncodedLen`)
	/// Storage: `Session::QueuedKeys` (r:1 w:0)
	/// Proof: `Session::QueuedKeys` (`max_values`: Some(1), `max_size`: None, mode: `Measured`)
	/// Storage: `System::ExecutionPhase` (r:1 w:0)
	/// Proof: `System::ExecutionPhase` (`max_values`: Some(1), `max_size`: Some(5), added: 500, mode: `MaxEncodedLen`)
	/// Storage: `System::EventCount` (r:1 w:1)
	/// Proof: `System::EventCount` (`max_values`: Some(1), `max_size`: Some(4), added: 499, mode: `MaxEncodedLen`)
	/// Storage: `System::Events` (r:1 w:1)
	/// Proof: `System::Events` (`max_values`: Some(1), `max_size`: None, mode: `Measured`)
	/// Storage: `Validators::RotacionForzadaEn` (r:0 w:1)
	/// Proof: `Validators::RotacionForzadaEn` (`max_values`: Some(1), `max_size`: Some(4), added: 499, mode: `MaxEncodedLen`)
	fn forzar_rotacion() -> Weight {
		// Proof size en bytes:
		//  Medido:    `527`
		//  Estimado:  `2779`
		// Máximo por coeficiente de: 2026-11-04-spec22-laurha.
		Weight::from_parts(52_481_000, 0)
			.saturating_add(Weight::from_parts(0, 2_779))
			.saturating_add(T::DbWeight::get().reads(8_u64))
			.saturating_add(T::DbWeight::get().writes(3_u64))
	}
}

/// Impl para mocks y tests — `RocksDbWeight` directo, sin necesitar `T`.
impl WeightInfo for () {
	fn add_validator() -> Weight {
		Weight::from_parts(60_574_000, 0)
			.saturating_add(Weight::from_parts(0, 5_258))
			.saturating_add(RocksDbWeight::get().reads(6_u64))
			.saturating_add(RocksDbWeight::get().writes(4_u64))
	}
	fn remove_validator() -> Weight {
		Weight::from_parts(263_093_000, 0)
			.saturating_add(Weight::from_parts(0, 81_447))
			.saturating_add(RocksDbWeight::get().reads(36_u64))
			.saturating_add(RocksDbWeight::get().writes(4_u64))
	}
	fn forzar_rotacion() -> Weight {
		Weight::from_parts(52_481_000, 0)
			.saturating_add(Weight::from_parts(0, 2_779))
			.saturating_add(RocksDbWeight::get().reads(8_u64))
			.saturating_add(RocksDbWeight::get().writes(3_u64))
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
			("add_validator", <() as WeightInfo>::add_validator()),
			("remove_validator", <() as WeightInfo>::remove_validator()),
			("forzar_rotacion", <() as WeightInfo>::forzar_rotacion()),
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
