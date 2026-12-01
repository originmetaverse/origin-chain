// SPDX-License-Identifier: Apache-2.0
// Origin Chain — Pilar 4 · Charon
//
// ATENCION AL LEER ESTOS NUMEROS: un weight es una LATENCIA, y una latencia sin
// el hardware y el perfil de potencia que la produjeron no se puede reproducir.
// La cabecera dice HOSTNAME y CPU: creele a eso y a nada mas. Un weight medido
// en un portatil y cobrado en un Pi 5 es mispricing estructural, solo que
// invisible. Los numeros CANONICOS de mainnet salen del banco de referencia
// (Pi 5, governor y aislamiento declarados), no de la maquina de quien compila.

// MEDIDA LIMPIA, SIN SANTUARIO. Sustituye, antes de activarse, a la tanda con carga que Laurha
// firmó como reserva (scripts/bench/certificados/2026-11-30-spec24-emision-con-carga-provisional.rs).
// Medido por Charon ⚓ el 2026-12-01, 00:21-00:23, por delegación de Laurha (Palace, diario e49c1ee8),
// en la Pi de referencia, sin procesos de la CI a la vista durante las tandas y sin el santuario de Laurha:
//   CyberDeckRP1 · Raspberry Pi 5 · kernel 6.18.34+rpt-rpi-2712.
//   Núcleo 3 por taskset, SIN aislar por el kernel; governor ondemand a 2,4 GHz; throttled 0x0;
//   56-61 °C. Tiempo ajeno en el núcleo 3: del 0,1 al 0,3 %. Cinco tandas aceptadas de cinco intentos.
//   gitea-runner: tomó la tarea 5965 a las 00:21:48, 8 s antes de la tanda 1, y la siguiente a las
//   00:23:49; ningún proceso suyo salvo el demonio durante las tandas (vigía de 1 s) ni en las cinco
//   muestras seguidas, una cada 2 s, que el guion exige antes de cada una. El vigía no ve el trabajo
//   dentro del demonio; la carga subió en r4 y r5, y r5 es la tanda del 28,04.
//   frame-omni-bencher 0.15.0 · wasm sha256 1ca2e1c7…7526e3 (spec 24, rama pesos-hook-emision, e2f5ed9).
//   steps 50 · repeat 20 · taskset -c 3 · 5 PROCESOS, y se cobra el MÁXIMO de los 5
//   (scripts/bench/max-de-n.py). Entre tandas, el base weight de los ocho caminos del hook se
//   separa del 1,7 al 20,3 %; el de set_emission_paused, un 23,9 % (una tanda dio 28,04 µs).
//   Evidencia en la rp1: ~/charon/bench/salidas/spec24-emision-20261130-130950
//   (SHA256SUMS 32230dec…; guion scripts/bench/banco-sin-parar-ci.sh, sin ACEPTA_CARGA).
// LO QUE ES EXACTO: el proof, las lecturas y las escrituras de cada camino. Son los mismos en la Pi
//   y en el Mac (scripts/bench/forma.py), en las cinco tandas y en el máximo.
// CONTROL NEGATIVO, con dos extrinsics cuyo código no cambia: set_emission_paused, 23,5 µs en el
//   certificado de santuario de Laurha y aquí 22,96 · 23,04 · 22,63 · 23,46 · 28,04 (se cobra
//   28,04); fees::set_tier_profile, medido dos minutos después con el mismo guion, 23,1 µs
//   certificados y aquí de 22,70 a 23,15. Con carga daban 2,1 y 2,4 veces el santuario.
// LO QUE NO ES: el núcleo 3 no está aislado y el governor no es performance. La medida de
//   santuario (origin-banco, con la CI parada) queda para la spec siguiente.
// FIRMA DE LAURHA (request:277779ae, 2026-12-01): certifico esta medida como LIMPIA, SIN SANTUARIO.
//   Leí la evidencia en la rp1 (SHA256SUMS 32230dec…, 58/58; registro a9c4e244…), recalculé el
//   máximo de 5 sin max-de-n.py, y el control negativo reproduce el santuario (23,5 y 23,1).
//   No certifico la reproducibilidad del WASM, la migración del primer bloque ni la economía.

//! Weights AUTOGENERADOS para `origin_chain_emission` — NO editar a mano.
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
// /home/davidherran/charon/bench/origin_chain_runtime_spec24_e2f5ed9_bench.compact.compressed.wasm
// --genesis-builder-preset
// development
// --pallet
// origin_chain_emission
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
// /home/davidherran/charon/bench/salidas/spec24-emision-20261130-130950/intentos/i1/origin_chain_emission.json
// --output
// /home/davidherran/charon/bench/salidas/spec24-emision-20261130-130950/intentos/i1/origin_chain_emission.rs

#![cfg_attr(rustfmt, rustfmt_skip)]
#![allow(unused_parens)]
#![allow(unused_imports)]
#![allow(missing_docs)]

use core::marker::PhantomData;
use frame_support::{traits::Get, weights::constants::RocksDbWeight, weights::Weight};

/// Trait de weights para los extrinsics de `origin_chain_emission`.
// MAXIMO DE N = 5 PROCESOS (scripts/bench/max-de-n.py): cada coeficiente
// de tiempo y de proof es el maximo de los N; reads/writes iguales en los N.
// Entradas (sha256[:12]): 953a056e5b76 d7bb5d9024f3 9844aa114965 422c324ea33d aa9a3322e3cf

pub trait WeightInfo {
	/// Peso de `set_emission_paused` — MEDIDO sobre el WASM, no estimado a mano.
	fn set_emission_paused() -> Weight;
	/// Peso de `on_initialize_pausado` — MEDIDO sobre el WASM, no estimado a mano.
	fn on_initialize_pausado() -> Weight;
	/// Peso de `on_initialize_sin_autor` — MEDIDO sobre el WASM, no estimado a mano.
	fn on_initialize_sin_autor() -> Weight;
	/// Peso de `on_initialize_normal` — MEDIDO sobre el WASM, no estimado a mano.
	fn on_initialize_normal() -> Weight;
	/// Peso de `on_initialize_cola` — MEDIDO sobre el WASM, no estimado a mano.
	fn on_initialize_cola() -> Weight;
	/// Peso de `on_initialize_agota` — MEDIDO sobre el WASM, no estimado a mano.
	fn on_initialize_agota() -> Weight;
	/// Peso de `on_initialize_devolucion` — MEDIDO sobre el WASM, no estimado a mano.
	fn on_initialize_devolucion() -> Weight;
	/// Peso de `on_initialize_rollback` — MEDIDO sobre el WASM, no estimado a mano.
	fn on_initialize_rollback() -> Weight;
	/// Peso de `on_initialize_pool_vacio` — MEDIDO sobre el WASM, no estimado a mano.
	fn on_initialize_pool_vacio() -> Weight;
}

/// Weights parametrizados por el `DbWeight` real del runtime.
pub struct SubstrateWeight<T>(PhantomData<T>);
impl<T: frame_system::Config> WeightInfo for SubstrateWeight<T> {
	/// Storage: `Emission::EmissionPaused` (r:1 w:1)
	/// Proof: `Emission::EmissionPaused` (`max_values`: Some(1), `max_size`: Some(1), added: 496, mode: `MaxEncodedLen`)
	/// Storage: `System::Number` (r:1 w:0)
	/// Proof: `System::Number` (`max_values`: Some(1), `max_size`: Some(4), added: 499, mode: `MaxEncodedLen`)
	/// Storage: `System::ExecutionPhase` (r:1 w:0)
	/// Proof: `System::ExecutionPhase` (`max_values`: Some(1), `max_size`: Some(5), added: 500, mode: `MaxEncodedLen`)
	/// Storage: `System::EventCount` (r:1 w:1)
	/// Proof: `System::EventCount` (`max_values`: Some(1), `max_size`: Some(4), added: 499, mode: `MaxEncodedLen`)
	/// Storage: `System::Events` (r:1 w:1)
	/// Proof: `System::Events` (`max_values`: Some(1), `max_size`: None, mode: `Measured`)
	fn set_emission_paused() -> Weight {
		// Proof size en bytes:
		//  Medido:    `62`
		//  Estimado:  `1547`
		// Tiempo minimo de ejecucion: 22_074_000 picosegundos.
		Weight::from_parts(28_037_000, 0)
			.saturating_add(Weight::from_parts(0, 1547))
			.saturating_add(T::DbWeight::get().reads(5_u64))
			.saturating_add(T::DbWeight::get().writes(3_u64))
	}
	/// Storage: `Emission::EmissionPaused` (r:1 w:0)
	/// Proof: `Emission::EmissionPaused` (`max_values`: Some(1), `max_size`: Some(1), added: 496, mode: `MaxEncodedLen`)
	fn on_initialize_pausado() -> Weight {
		// Proof size en bytes:
		//  Medido:    `66`
		//  Estimado:  `1486`
		// Tiempo minimo de ejecucion: 8_055_000 picosegundos.
		Weight::from_parts(9_408_000, 0)
			.saturating_add(Weight::from_parts(0, 1486))
			.saturating_add(T::DbWeight::get().reads(1_u64))
	}
	/// Storage: `Emission::EmissionPaused` (r:1 w:0)
	/// Proof: `Emission::EmissionPaused` (`max_values`: Some(1), `max_size`: Some(1), added: 496, mode: `MaxEncodedLen`)
	/// Storage: `System::Digest` (r:1 w:0)
	/// Proof: `System::Digest` (`max_values`: Some(1), `max_size`: None, mode: `Measured`)
	fn on_initialize_sin_autor() -> Weight {
		// Proof size en bytes:
		//  Medido:    `42`
		//  Estimado:  `1527`
		// Tiempo minimo de ejecucion: 7_185_000 picosegundos.
		Weight::from_parts(8_777_000, 0)
			.saturating_add(Weight::from_parts(0, 1527))
			.saturating_add(T::DbWeight::get().reads(2_u64))
	}
	/// Storage: `Emission::EmissionPaused` (r:1 w:0)
	/// Proof: `Emission::EmissionPaused` (`max_values`: Some(1), `max_size`: Some(1), added: 496, mode: `MaxEncodedLen`)
	/// Storage: `System::Digest` (r:1 w:0)
	/// Proof: `System::Digest` (`max_values`: Some(1), `max_size`: None, mode: `Measured`)
	/// Storage: `Aura::Authorities` (r:1 w:0)
	/// Proof: `Aura::Authorities` (`max_values`: Some(1), `max_size`: Some(1025), added: 1520, mode: `MaxEncodedLen`)
	/// Storage: `Session::Validators` (r:1 w:0)
	/// Proof: `Session::Validators` (`max_values`: Some(1), `max_size`: None, mode: `Measured`)
	/// Storage: `System::Account` (r:4 w:4)
	/// Proof: `System::Account` (`max_values`: None, `max_size`: Some(128), added: 2603, mode: `MaxEncodedLen`)
	/// Storage: `Balances::TotalIssuance` (r:1 w:0)
	/// Proof: `Balances::TotalIssuance` (`max_values`: Some(1), `max_size`: Some(16), added: 511, mode: `MaxEncodedLen`)
	/// Storage: `System::Number` (r:1 w:0)
	/// Proof: `System::Number` (`max_values`: Some(1), `max_size`: Some(4), added: 499, mode: `MaxEncodedLen`)
	/// Storage: `System::ExecutionPhase` (r:1 w:0)
	/// Proof: `System::ExecutionPhase` (`max_values`: Some(1), `max_size`: Some(5), added: 500, mode: `MaxEncodedLen`)
	/// Storage: `System::EventCount` (r:1 w:1)
	/// Proof: `System::EventCount` (`max_values`: Some(1), `max_size`: Some(4), added: 499, mode: `MaxEncodedLen`)
	/// Storage: `System::Events` (r:1 w:1)
	/// Proof: `System::Events` (`max_values`: Some(1), `max_size`: None, mode: `Measured`)
	/// Storage: `Emission::TotalEmitted` (r:1 w:1)
	/// Proof: `Emission::TotalEmitted` (`max_values`: Some(1), `max_size`: Some(16), added: 511, mode: `MaxEncodedLen`)
	fn on_initialize_normal() -> Weight {
		// Proof size en bytes:
		//  Medido:    `1621`
		//  Estimado:  `11402`
		// Tiempo minimo de ejecucion: 205_333_000 picosegundos.
		Weight::from_parts(226_519_000, 0)
			.saturating_add(Weight::from_parts(0, 11402))
			.saturating_add(T::DbWeight::get().reads(14_u64))
			.saturating_add(T::DbWeight::get().writes(7_u64))
	}
	/// Storage: `Emission::EmissionPaused` (r:1 w:0)
	/// Proof: `Emission::EmissionPaused` (`max_values`: Some(1), `max_size`: Some(1), added: 496, mode: `MaxEncodedLen`)
	/// Storage: `System::Digest` (r:1 w:0)
	/// Proof: `System::Digest` (`max_values`: Some(1), `max_size`: None, mode: `Measured`)
	/// Storage: `Aura::Authorities` (r:1 w:0)
	/// Proof: `Aura::Authorities` (`max_values`: Some(1), `max_size`: Some(1025), added: 1520, mode: `MaxEncodedLen`)
	/// Storage: `Session::Validators` (r:1 w:0)
	/// Proof: `Session::Validators` (`max_values`: Some(1), `max_size`: None, mode: `Measured`)
	/// Storage: `System::Account` (r:4 w:4)
	/// Proof: `System::Account` (`max_values`: None, `max_size`: Some(128), added: 2603, mode: `MaxEncodedLen`)
	/// Storage: `Balances::TotalIssuance` (r:1 w:0)
	/// Proof: `Balances::TotalIssuance` (`max_values`: Some(1), `max_size`: Some(16), added: 511, mode: `MaxEncodedLen`)
	/// Storage: `System::Number` (r:1 w:0)
	/// Proof: `System::Number` (`max_values`: Some(1), `max_size`: Some(4), added: 499, mode: `MaxEncodedLen`)
	/// Storage: `System::ExecutionPhase` (r:1 w:0)
	/// Proof: `System::ExecutionPhase` (`max_values`: Some(1), `max_size`: Some(5), added: 500, mode: `MaxEncodedLen`)
	/// Storage: `System::EventCount` (r:1 w:1)
	/// Proof: `System::EventCount` (`max_values`: Some(1), `max_size`: Some(4), added: 499, mode: `MaxEncodedLen`)
	/// Storage: `System::Events` (r:1 w:1)
	/// Proof: `System::Events` (`max_values`: Some(1), `max_size`: None, mode: `Measured`)
	/// Storage: `Emission::TotalEmitted` (r:1 w:1)
	/// Proof: `Emission::TotalEmitted` (`max_values`: Some(1), `max_size`: Some(16), added: 511, mode: `MaxEncodedLen`)
	fn on_initialize_cola() -> Weight {
		// Proof size en bytes:
		//  Medido:    `1621`
		//  Estimado:  `11402`
		// Tiempo minimo de ejecucion: 204_685_000 picosegundos.
		Weight::from_parts(235_611_000, 0)
			.saturating_add(Weight::from_parts(0, 11402))
			.saturating_add(T::DbWeight::get().reads(14_u64))
			.saturating_add(T::DbWeight::get().writes(7_u64))
	}
	/// Storage: `Emission::EmissionPaused` (r:1 w:0)
	/// Proof: `Emission::EmissionPaused` (`max_values`: Some(1), `max_size`: Some(1), added: 496, mode: `MaxEncodedLen`)
	/// Storage: `System::Digest` (r:1 w:0)
	/// Proof: `System::Digest` (`max_values`: Some(1), `max_size`: None, mode: `Measured`)
	/// Storage: `Aura::Authorities` (r:1 w:0)
	/// Proof: `Aura::Authorities` (`max_values`: Some(1), `max_size`: Some(1025), added: 1520, mode: `MaxEncodedLen`)
	/// Storage: `Session::Validators` (r:1 w:0)
	/// Proof: `Session::Validators` (`max_values`: Some(1), `max_size`: None, mode: `Measured`)
	/// Storage: `System::Account` (r:4 w:4)
	/// Proof: `System::Account` (`max_values`: None, `max_size`: Some(128), added: 2603, mode: `MaxEncodedLen`)
	/// Storage: `Balances::TotalIssuance` (r:1 w:0)
	/// Proof: `Balances::TotalIssuance` (`max_values`: Some(1), `max_size`: Some(16), added: 511, mode: `MaxEncodedLen`)
	/// Storage: `System::Number` (r:1 w:0)
	/// Proof: `System::Number` (`max_values`: Some(1), `max_size`: Some(4), added: 499, mode: `MaxEncodedLen`)
	/// Storage: `System::ExecutionPhase` (r:1 w:0)
	/// Proof: `System::ExecutionPhase` (`max_values`: Some(1), `max_size`: Some(5), added: 500, mode: `MaxEncodedLen`)
	/// Storage: `System::EventCount` (r:1 w:1)
	/// Proof: `System::EventCount` (`max_values`: Some(1), `max_size`: Some(4), added: 499, mode: `MaxEncodedLen`)
	/// Storage: `System::Events` (r:1 w:1)
	/// Proof: `System::Events` (`max_values`: Some(1), `max_size`: None, mode: `Measured`)
	/// Storage: `Emission::TotalEmitted` (r:1 w:1)
	/// Proof: `Emission::TotalEmitted` (`max_values`: Some(1), `max_size`: Some(16), added: 511, mode: `MaxEncodedLen`)
	/// Storage: `Emission::DepletionAnnounced` (r:1 w:1)
	/// Proof: `Emission::DepletionAnnounced` (`max_values`: Some(1), `max_size`: Some(1), added: 496, mode: `MaxEncodedLen`)
	fn on_initialize_agota() -> Weight {
		// Proof size en bytes:
		//  Medido:    `1621`
		//  Estimado:  `11402`
		// Tiempo minimo de ejecucion: 218_000_000 picosegundos.
		Weight::from_parts(241_297_000, 0)
			.saturating_add(Weight::from_parts(0, 11402))
			.saturating_add(T::DbWeight::get().reads(15_u64))
			.saturating_add(T::DbWeight::get().writes(8_u64))
	}
	/// Storage: `Emission::EmissionPaused` (r:1 w:0)
	/// Proof: `Emission::EmissionPaused` (`max_values`: Some(1), `max_size`: Some(1), added: 496, mode: `MaxEncodedLen`)
	/// Storage: `System::Digest` (r:1 w:0)
	/// Proof: `System::Digest` (`max_values`: Some(1), `max_size`: None, mode: `Measured`)
	/// Storage: `Aura::Authorities` (r:1 w:0)
	/// Proof: `Aura::Authorities` (`max_values`: Some(1), `max_size`: Some(1025), added: 1520, mode: `MaxEncodedLen`)
	/// Storage: `Session::Validators` (r:1 w:0)
	/// Proof: `Session::Validators` (`max_values`: Some(1), `max_size`: None, mode: `Measured`)
	/// Storage: `System::Account` (r:4 w:2)
	/// Proof: `System::Account` (`max_values`: None, `max_size`: Some(128), added: 2603, mode: `MaxEncodedLen`)
	/// Storage: `Balances::TotalIssuance` (r:1 w:0)
	/// Proof: `Balances::TotalIssuance` (`max_values`: Some(1), `max_size`: Some(16), added: 511, mode: `MaxEncodedLen`)
	/// Storage: `System::Number` (r:1 w:0)
	/// Proof: `System::Number` (`max_values`: Some(1), `max_size`: Some(4), added: 499, mode: `MaxEncodedLen`)
	/// Storage: `System::ExecutionPhase` (r:1 w:0)
	/// Proof: `System::ExecutionPhase` (`max_values`: Some(1), `max_size`: Some(5), added: 500, mode: `MaxEncodedLen`)
	/// Storage: `System::EventCount` (r:1 w:1)
	/// Proof: `System::EventCount` (`max_values`: Some(1), `max_size`: Some(4), added: 499, mode: `MaxEncodedLen`)
	/// Storage: `System::Events` (r:1 w:1)
	/// Proof: `System::Events` (`max_values`: Some(1), `max_size`: None, mode: `Measured`)
	/// Storage: `Emission::TotalEmitted` (r:1 w:1)
	/// Proof: `Emission::TotalEmitted` (`max_values`: Some(1), `max_size`: Some(16), added: 511, mode: `MaxEncodedLen`)
	/// Storage: `Emission::DepletionAnnounced` (r:1 w:1)
	/// Proof: `Emission::DepletionAnnounced` (`max_values`: Some(1), `max_size`: Some(1), added: 496, mode: `MaxEncodedLen`)
	fn on_initialize_devolucion() -> Weight {
		// Proof size en bytes:
		//  Medido:    `1621`
		//  Estimado:  `11402`
		// Tiempo minimo de ejecucion: 189_352_000 picosegundos.
		Weight::from_parts(216_667_000, 0)
			.saturating_add(Weight::from_parts(0, 11402))
			.saturating_add(T::DbWeight::get().reads(15_u64))
			.saturating_add(T::DbWeight::get().writes(6_u64))
	}
	/// Storage: `Emission::EmissionPaused` (r:1 w:0)
	/// Proof: `Emission::EmissionPaused` (`max_values`: Some(1), `max_size`: Some(1), added: 496, mode: `MaxEncodedLen`)
	/// Storage: `System::Digest` (r:1 w:0)
	/// Proof: `System::Digest` (`max_values`: Some(1), `max_size`: None, mode: `Measured`)
	/// Storage: `Aura::Authorities` (r:1 w:0)
	/// Proof: `Aura::Authorities` (`max_values`: Some(1), `max_size`: Some(1025), added: 1520, mode: `MaxEncodedLen`)
	/// Storage: `Session::Validators` (r:1 w:0)
	/// Proof: `Session::Validators` (`max_values`: Some(1), `max_size`: None, mode: `Measured`)
	/// Storage: `System::Account` (r:4 w:0)
	/// Proof: `System::Account` (`max_values`: None, `max_size`: Some(128), added: 2603, mode: `MaxEncodedLen`)
	/// Storage: `Balances::TotalIssuance` (r:1 w:0)
	/// Proof: `Balances::TotalIssuance` (`max_values`: Some(1), `max_size`: Some(16), added: 511, mode: `MaxEncodedLen`)
	/// Storage: `System::Number` (r:1 w:0)
	/// Proof: `System::Number` (`max_values`: Some(1), `max_size`: Some(4), added: 499, mode: `MaxEncodedLen`)
	/// Storage: `System::ExecutionPhase` (r:1 w:0)
	/// Proof: `System::ExecutionPhase` (`max_values`: Some(1), `max_size`: Some(5), added: 500, mode: `MaxEncodedLen`)
	/// Storage: `System::EventCount` (r:1 w:1)
	/// Proof: `System::EventCount` (`max_values`: Some(1), `max_size`: Some(4), added: 499, mode: `MaxEncodedLen`)
	/// Storage: `System::Events` (r:1 w:1)
	/// Proof: `System::Events` (`max_values`: Some(1), `max_size`: None, mode: `Measured`)
	/// Storage: `Emission::DepletionAnnounced` (r:1 w:1)
	/// Proof: `Emission::DepletionAnnounced` (`max_values`: Some(1), `max_size`: Some(1), added: 496, mode: `MaxEncodedLen`)
	/// Storage: `Emission::TotalEmitted` (r:1 w:0)
	/// Proof: `Emission::TotalEmitted` (`max_values`: Some(1), `max_size`: Some(16), added: 511, mode: `MaxEncodedLen`)
	fn on_initialize_rollback() -> Weight {
		// Proof size en bytes:
		//  Medido:    `1621`
		//  Estimado:  `11402`
		// Tiempo minimo de ejecucion: 162_648_000 picosegundos.
		Weight::from_parts(177_018_000, 0)
			.saturating_add(Weight::from_parts(0, 11402))
			.saturating_add(T::DbWeight::get().reads(15_u64))
			.saturating_add(T::DbWeight::get().writes(3_u64))
	}
	/// Storage: `Emission::EmissionPaused` (r:1 w:0)
	/// Proof: `Emission::EmissionPaused` (`max_values`: Some(1), `max_size`: Some(1), added: 496, mode: `MaxEncodedLen`)
	/// Storage: `System::Digest` (r:1 w:0)
	/// Proof: `System::Digest` (`max_values`: Some(1), `max_size`: None, mode: `Measured`)
	/// Storage: `Aura::Authorities` (r:1 w:0)
	/// Proof: `Aura::Authorities` (`max_values`: Some(1), `max_size`: Some(1025), added: 1520, mode: `MaxEncodedLen`)
	/// Storage: `Session::Validators` (r:1 w:0)
	/// Proof: `Session::Validators` (`max_values`: Some(1), `max_size`: None, mode: `Measured`)
	/// Storage: `System::Account` (r:1 w:0)
	/// Proof: `System::Account` (`max_values`: None, `max_size`: Some(128), added: 2603, mode: `MaxEncodedLen`)
	/// Storage: `Emission::DepletionAnnounced` (r:1 w:1)
	/// Proof: `Emission::DepletionAnnounced` (`max_values`: Some(1), `max_size`: Some(1), added: 496, mode: `MaxEncodedLen`)
	/// Storage: `Emission::TotalEmitted` (r:1 w:0)
	/// Proof: `Emission::TotalEmitted` (`max_values`: Some(1), `max_size`: Some(16), added: 511, mode: `MaxEncodedLen`)
	/// Storage: `System::Number` (r:1 w:0)
	/// Proof: `System::Number` (`max_values`: Some(1), `max_size`: Some(4), added: 499, mode: `MaxEncodedLen`)
	/// Storage: `System::ExecutionPhase` (r:1 w:0)
	/// Proof: `System::ExecutionPhase` (`max_values`: Some(1), `max_size`: Some(5), added: 500, mode: `MaxEncodedLen`)
	/// Storage: `System::EventCount` (r:1 w:1)
	/// Proof: `System::EventCount` (`max_values`: Some(1), `max_size`: Some(4), added: 499, mode: `MaxEncodedLen`)
	/// Storage: `System::Events` (r:1 w:1)
	/// Proof: `System::Events` (`max_values`: Some(1), `max_size`: None, mode: `Measured`)
	fn on_initialize_pool_vacio() -> Weight {
		// Proof size en bytes:
		//  Medido:    `1372`
		//  Estimado:  `3593`
		// Tiempo minimo de ejecucion: 47_315_000 picosegundos.
		Weight::from_parts(48_796_000, 0)
			.saturating_add(Weight::from_parts(0, 3593))
			.saturating_add(T::DbWeight::get().reads(11_u64))
			.saturating_add(T::DbWeight::get().writes(3_u64))
	}
}

/// Impl para mocks y tests — `RocksDbWeight` directo, sin necesitar `T`.
impl WeightInfo for () {
	fn set_emission_paused() -> Weight {
		Weight::from_parts(28_037_000, 0)
			.saturating_add(Weight::from_parts(0, 1547))
			.saturating_add(RocksDbWeight::get().reads(5_u64))
			.saturating_add(RocksDbWeight::get().writes(3_u64))
	}
	fn on_initialize_pausado() -> Weight {
		Weight::from_parts(9_408_000, 0)
			.saturating_add(Weight::from_parts(0, 1486))
			.saturating_add(RocksDbWeight::get().reads(1_u64))
	}
	fn on_initialize_sin_autor() -> Weight {
		Weight::from_parts(8_777_000, 0)
			.saturating_add(Weight::from_parts(0, 1527))
			.saturating_add(RocksDbWeight::get().reads(2_u64))
	}
	fn on_initialize_normal() -> Weight {
		Weight::from_parts(226_519_000, 0)
			.saturating_add(Weight::from_parts(0, 11402))
			.saturating_add(RocksDbWeight::get().reads(14_u64))
			.saturating_add(RocksDbWeight::get().writes(7_u64))
	}
	fn on_initialize_cola() -> Weight {
		Weight::from_parts(235_611_000, 0)
			.saturating_add(Weight::from_parts(0, 11402))
			.saturating_add(RocksDbWeight::get().reads(14_u64))
			.saturating_add(RocksDbWeight::get().writes(7_u64))
	}
	fn on_initialize_agota() -> Weight {
		Weight::from_parts(241_297_000, 0)
			.saturating_add(Weight::from_parts(0, 11402))
			.saturating_add(RocksDbWeight::get().reads(15_u64))
			.saturating_add(RocksDbWeight::get().writes(8_u64))
	}
	fn on_initialize_devolucion() -> Weight {
		Weight::from_parts(216_667_000, 0)
			.saturating_add(Weight::from_parts(0, 11402))
			.saturating_add(RocksDbWeight::get().reads(15_u64))
			.saturating_add(RocksDbWeight::get().writes(6_u64))
	}
	fn on_initialize_rollback() -> Weight {
		Weight::from_parts(177_018_000, 0)
			.saturating_add(Weight::from_parts(0, 11402))
			.saturating_add(RocksDbWeight::get().reads(15_u64))
			.saturating_add(RocksDbWeight::get().writes(3_u64))
	}
	fn on_initialize_pool_vacio() -> Weight {
		Weight::from_parts(48_796_000, 0)
			.saturating_add(Weight::from_parts(0, 3593))
			.saturating_add(RocksDbWeight::get().reads(11_u64))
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
			("set_emission_paused", <() as WeightInfo>::set_emission_paused()),
			("on_initialize_pausado", <() as WeightInfo>::on_initialize_pausado()),
			("on_initialize_sin_autor", <() as WeightInfo>::on_initialize_sin_autor()),
			("on_initialize_normal", <() as WeightInfo>::on_initialize_normal()),
			("on_initialize_cola", <() as WeightInfo>::on_initialize_cola()),
			("on_initialize_agota", <() as WeightInfo>::on_initialize_agota()),
			("on_initialize_devolucion", <() as WeightInfo>::on_initialize_devolucion()),
			("on_initialize_rollback", <() as WeightInfo>::on_initialize_rollback()),
			("on_initialize_pool_vacio", <() as WeightInfo>::on_initialize_pool_vacio()),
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
