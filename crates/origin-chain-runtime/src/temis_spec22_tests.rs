//! Pruebas adversariales de Temis sobre el runtime real de la spec 22.
//! Comprueban transiciones de storage y handlers; no simulan nodos ni votos GRANDPA.

use crate::{opaque::SessionKeys, Runtime as R, RuntimeCall, RuntimeOrigin};
use frame_support::{assert_noop, assert_ok, traits::Hooks};
use origin_chain_validators::Finalidad;
use sp_runtime::traits::{Dispatchable, Header as _};

type Session = pallet_session::Pallet<R>;
type Validators = origin_chain_validators::Pallet<R>;
type System = frame_system::Pallet<R>;

fn estado() -> sp_io::TestExternalities {
    let json =
        crate::genesis_config_presets::get_preset(&sp_genesis_builder::DEV_RUNTIME_PRESET.into())
            .expect("preset de desarrollo");
    let mut ext = sp_io::TestExternalities::new_empty();
    ext.execute_with(|| {
        frame_support::genesis_builder_helper::build_state::<crate::RuntimeGenesisConfig>(json)
            .expect("génesis válido");
        System::set_block_number(1);
    });
    ext
}

fn candidato(i: u8) -> (crate::ChainAccountId, SessionKeys) {
    // Sólo datos públicos sintéticos: no se generan ni se leen llaves privadas.
    let who = crate::ChainAccountId::new([i; 32]);
    let keys = SessionKeys {
        aura: sp_core::sr25519::Public::from_raw([i; 32]).into(),
        grandpa: sp_core::ed25519::Public::from_raw([i; 32]).into(),
    };
    assert_ok!(crate::Balances::force_set_balance(
        RuntimeOrigin::root(),
        sp_runtime::MultiAddress::Id(who.clone()),
        100 * crate::Ogc::ONE,
    ));
    assert_ok!(Session::set_keys(
        RuntimeOrigin::signed(who.clone()),
        keys.clone(),
        vec![],
    ));
    (who, keys)
}

fn bloque(n: u32) {
    System::set_block_number(n);
    <Session as Hooks<u32>>::on_initialize(n);
    <Validators as Hooks<u32>>::on_initialize(n);
    <pallet_grandpa::Pallet<R> as Hooks<u32>>::on_finalize(n);
}

#[test]
fn temis_spec22_secuencias_de_altas_bajas_rotaciones_y_stalled() {
    use sp_core::ByteArray;
    let periodo = crate::configs::SessionPeriod::get();
    let mut cobertura = [0u32; 6];
    for semilla in 1..=32u64 {
        estado().execute_with(|| {
            let alice = Session::validators()[0].clone();
            let mut candidatos = vec![(
                alice.clone(),
                pallet_session::NextKeys::<R>::get(&alice).unwrap(),
            )];
            candidatos.extend((8..=11).map(candidato));
            let mut rng = semilla;
            let mut n = periodo - 64;
            System::set_block_number(n);
            for paso in 0..128 {
                // LCG reproducible: ninguna dependencia nueva ni aleatoriedad externa.
                rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
                let op = ((rng >> 32) % 6) as usize;
                let who = candidatos[((rng >> 40) % candidatos.len() as u64) as usize]
                    .0
                    .clone();
                cobertura[op] += 1;
                match op {
                    0 => {
                        let r = Validators::add_validator(RuntimeOrigin::root(), who.clone());
                        let existe = origin_chain_validators::Validators::<R>::get().contains(&who);
                        assert!(existe, "un alta aceptada o repetida conserva la cuenta");
                        if let Err(e) = r {
                            assert_eq!(
                                e,
                                origin_chain_validators::Error::<R>::AlreadyValidator.into()
                            );
                        }
                    }
                    1 => {
                        let antes = origin_chain_validators::Validators::<R>::get();
                        let r = Validators::remove_validator(RuntimeOrigin::root(), who);
                        if r.is_err() {
                            assert_eq!(origin_chain_validators::Validators::<R>::get(), antes);
                        }
                    }
                    2 => {
                        let ocupada = crate::configs::FinalidadDeGrandpa::ocupada(n);
                        let r = Validators::forzar_rotacion(RuntimeOrigin::root());
                        assert_eq!(r.is_err(), ocupada);
                    }
                    3 => {
                        assert_ok!(pallet_grandpa::Pallet::<R>::note_stalled(
                            RuntimeOrigin::root(),
                            2,
                            n.saturating_sub(1),
                        ));
                    }
                    4 => {
                        // Rechazo real del origen, con conservación del conjunto.
                        assert_noop!(
                            Validators::add_validator(RuntimeOrigin::signed(who.clone()), who),
                            sp_runtime::DispatchError::BadOrigin
                        );
                    }
                    _ => {}
                }
                // No saltar bloques: GRANDPA aplica el cambio exactamente en scheduled_at+delay.
                n += 1;
                let cola = pallet_session::QueuedKeys::<R>::get();
                let indice = pallet_session::CurrentIndex::<R>::get();
                let ocupada = crate::configs::FinalidadDeGrandpa::ocupada(n);
                bloque(n);
                if ocupada {
                    assert_eq!(
                        pallet_session::CurrentIndex::<R>::get(),
                        indice,
                        "no rota con finalidad ocupada: semilla={semilla} paso={paso}"
                    );
                }
                assert!(
                    !Session::validators().is_empty(),
                    "semilla={semilla} paso={paso}"
                );
                assert!(!pallet_session::QueuedKeys::<R>::get().is_empty());
                if pallet_session::CurrentIndex::<R>::get() != indice {
                    let aura: Vec<_> = pallet_aura::Authorities::<R>::get()
                        .iter()
                        .map(|k| k.to_raw_vec())
                        .collect();
                    assert_eq!(
                        aura,
                        cola.iter()
                            .map(|(_, k)| k.aura.to_raw_vec())
                            .collect::<Vec<_>>()
                    );
                }
                // Un cambio forzado puede dejar GRANDPA pendiente durante dos bloques.
                // Cuando no hay pendiente, ambos handlers deben coincidir en sus llaves.
                if !pallet_grandpa::PendingChange::<R>::exists() {
                    let esperadas: Vec<_> = Session::validators()
                        .iter()
                        .map(|a| {
                            candidatos
                                .iter()
                                .find(|(who, _)| who == a)
                                .unwrap()
                                .1
                                .grandpa
                                .to_raw_vec()
                        })
                        .collect();
                    let grandpa: Vec<_> = pallet_grandpa::Authorities::<R>::get()
                        .iter()
                        .map(|(k, _)| k.to_raw_vec())
                        .collect();
                    assert_eq!(grandpa, esperadas, "semilla={semilla} paso={paso}");
                }
            }
            // Drenar la petición pendiente y dos rotaciones: converge al conjunto deseado.
            for _ in 0..16 {
                if !crate::configs::FinalidadDeGrandpa::ocupada(n) {
                    assert_ok!(Validators::forzar_rotacion(RuntimeOrigin::root()));
                }
                n += 1;
                bloque(n);
            }
            assert_eq!(
                Session::validators(),
                origin_chain_validators::Validators::<R>::get().into_inner()
            );
        });
    }
    assert!(cobertura.iter().all(|n| *n > 0), "{cobertura:?}");
    println!("32 semillas × 128 pasos; operaciones por clase: {cobertura:?}");
}

#[test]
fn temis_spec22_el_filtro_rechaza_firma_pero_sudo_as_puede_purgar() {
    estado().execute_with(|| {
        let alice = Session::validators()[0].clone();
        let purgar = RuntimeCall::Session(pallet_session::Call::purge_keys {});
        assert_noop!(
            purgar
                .clone()
                .dispatch(RuntimeOrigin::signed(alice.clone())),
            frame_system::Error::<R>::CallFiltered
        );
        assert!(pallet_session::NextKeys::<R>::contains_key(&alice));
        let bypass = RuntimeCall::Sudo(pallet_sudo::Call::sudo_as {
            who: sp_runtime::MultiAddress::Id(alice.clone()),
            call: Box::new(purgar),
        });
        assert_ok!(bypass.dispatch(RuntimeOrigin::signed(alice.clone())));
        assert!(
            !pallet_session::NextKeys::<R>::contains_key(&alice),
            "el filtro no es una frontera contra sudo_as autorizado"
        );
    });
}

#[test]
fn temis_spec22_executive_detecta_upgrade_y_no_repite_migracion() {
    estado().execute_with(|| {
        origin_chain_validators::Validators::<R>::kill();
        let mut anterior = crate::VERSION;
        anterior.spec_version -= 1;
        frame_system::LastRuntimeUpgrade::<R>::put(frame_system::LastRuntimeUpgradeInfo::from(
            anterior,
        ));
        let header = crate::Header::new(
            2,
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        crate::Executive::initialize_block(&header);
        assert_eq!(
            origin_chain_validators::Validators::<R>::get().into_inner(),
            Session::validators()
        );
        assert_eq!(
            frame_system::LastRuntimeUpgrade::<R>::get()
                .unwrap()
                .spec_version
                .0,
            crate::VERSION.spec_version
        );
        let (nuevo, _) = candidato(8);
        assert_ok!(Validators::add_validator(RuntimeOrigin::root(), nuevo));
        let deseado = origin_chain_validators::Validators::<R>::get();
        // Ejecutar otra vez los hooks tampoco debe sobrescribir el cambio aún no activo.
        crate::Executive::execute_on_runtime_upgrade();
        assert_eq!(origin_chain_validators::Validators::<R>::get(), deseado);
        // Centinela: con la misma versión, initialize_block no debe volver a migrar.
        origin_chain_validators::Validators::<R>::kill();
        let header = crate::Header::new(
            3,
            Default::default(),
            Default::default(),
            Default::default(),
            Default::default(),
        );
        crate::Executive::initialize_block(&header);
        assert!(!origin_chain_validators::Validators::<R>::exists());
    });
}

#[test]
fn temis_spec22_cinco_lecturas_se_registran_en_el_peso_del_bloque() {
    use frame_executive::OnInitializeWithWeightRegistration;
    use frame_support::dispatch::DispatchClass;
    use pallet_session::ShouldEndSession;
    estado().execute_with(|| {
        // Peor camino libre: PendingChange ausente, Stalled presente, NextForced
        // alcanzado, cola no vacía y petición de rotar leída porque no toca periodo.
        pallet_grandpa::PendingChange::<R>::kill();
        pallet_grandpa::Stalled::<R>::put((1, 0));
        pallet_grandpa::NextForced::<R>::put(5);
        assert!(!<R as pallet_session::Config>::ShouldEndSession::should_end_session(5));
        let antes = *System::block_weight().get(DispatchClass::Mandatory);
        let peso = <(Validators,) as OnInitializeWithWeightRegistration<R>>::on_initialize_with_weight_registration(5);
        let db = <R as frame_system::Config>::DbWeight::get();
        assert!(db.reads(1).ref_time() > 0);
        assert_eq!(peso, db.reads(5));
        assert_eq!(*System::block_weight().get(DispatchClass::Mandatory), antes.saturating_add(peso));
    });
}
