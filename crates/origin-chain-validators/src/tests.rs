use crate::mock::*;
use crate::{CambioPendiente, Error, Event, RotacionForzadaEn, Validators as Conjunto};
use frame_support::{
    assert_noop, assert_ok,
    traits::{BeforeAllRuntimeMigrations, Hooks, OnRuntimeUpgrade},
};
use sp_runtime::DispatchError;

fn conjunto() -> Vec<u64> {
    Conjunto::<Test>::get().into_inner()
}

fn indice() -> u32 {
    pallet_session::CurrentIndex::<Test>::get()
}

#[test]
fn el_genesis_copia_el_conjunto_que_instalo_la_sesion() {
    new_test_ext(vec![1, 2]).execute_with(|| {
        assert_eq!(conjunto(), vec![1, 2]);
        assert_eq!(pallet_session::Validators::<Test>::get(), vec![1, 2]);
        assert_eq!(Activos::get(), vec![1, 2]);
        assert!(!CambioPendiente::<Test>::get());
    });
}

#[test]
fn solo_el_origen_de_gobierno_toca_el_conjunto() {
    new_test_ext(vec![1, 2]).execute_with(|| {
        poner_llaves(4);
        assert_noop!(
            Validators::add_validator(RuntimeOrigin::signed(4), 4),
            DispatchError::BadOrigin
        );
        assert_noop!(
            Validators::remove_validator(RuntimeOrigin::signed(1), 2),
            DispatchError::BadOrigin
        );
        assert_noop!(
            Validators::forzar_rotacion(RuntimeOrigin::signed(1)),
            DispatchError::BadOrigin
        );
    });
}

#[test]
fn no_se_anade_una_cuenta_sin_llaves_de_sesion() {
    // pallet-session descarta en silencio a un validador sin llaves: aceptarlo dejaría un
    // conjunto que dice 3 y valida con 2.
    new_test_ext(vec![1, 2]).execute_with(|| {
        assert_noop!(
            Validators::add_validator(RuntimeOrigin::root(), 4),
            Error::<Test>::SinLlavesDeSesion
        );
        poner_llaves(4);
        assert_ok!(Validators::add_validator(RuntimeOrigin::root(), 4));
        System::assert_last_event(RuntimeEvent::Validators(Event::ValidatorAdded { who: 4 }));
        assert_eq!(conjunto(), vec![1, 2, 4]);
        assert!(CambioPendiente::<Test>::get());
    });
}

#[test]
fn un_validador_nuevo_se_activa_en_la_segunda_rotacion_no_en_la_primera() {
    // La primera rotación ENCOLA el conjunto nuevo y la segunda lo ACTIVA: la regla de
    // pallet-session, medida aquí para que el README diga «de 4 a 8 h» con razón.
    new_test_ext(vec![1, 2]).execute_with(|| {
        poner_llaves(4);
        assert_ok!(Validators::add_validator(RuntimeOrigin::root(), 4));
        run_to_block(5);
        assert_eq!(indice(), 1);
        assert_eq!(
            Activos::get(),
            vec![1, 2],
            "en la primera rotación sólo se encola"
        );
        System::assert_has_event(RuntimeEvent::Validators(Event::ConjuntoEntregado {
            validadores: 3,
        }));
        assert!(
            !CambioPendiente::<Test>::get(),
            "entregado, ya no está pendiente"
        );
        run_to_block(10);
        assert_eq!(indice(), 2);
        assert_eq!(Activos::get(), vec![1, 2, 4]);
        assert_eq!(pallet_session::Validators::<Test>::get(), vec![1, 2, 4]);
    });
}

#[test]
fn sin_cambio_la_sesion_mantiene_su_conjunto_y_no_se_reentrega() {
    new_test_ext(vec![1, 2]).execute_with(|| {
        run_to_block(20);
        assert_eq!(indice(), 4);
        assert_eq!(Activos::get(), vec![1, 2]);
        assert!(!System::events().iter().any(|r| matches!(
            r.event,
            RuntimeEvent::Validators(Event::ConjuntoEntregado { .. })
        )));
    });
}

#[test]
fn si_el_ultimo_pierde_sus_llaves_el_conjunto_se_reentrega_y_el_consenso_lo_ve() {
    // Revisión adversarial del spec 22: pallet-session compara por posición, y si el que se queda
    // sin llaves es el ÚLTIMO, marca `changed = false` y Aura y GRANDPA lo conservan. Al entregar
    // el conjunto con llaves cuando difiere del activo, `changed = true` y el consenso lo quita.
    // (En el runtime `purge_keys` está filtrado; aquí se usa para provocar el caso.)
    new_test_ext(vec![1, 2]).execute_with(|| {
        assert_ok!(Session::purge_keys(RuntimeOrigin::signed(2)));
        run_to_block(5);
        System::assert_has_event(RuntimeEvent::Validators(Event::ConjuntoEntregado {
            validadores: 1,
        }));
        run_to_block(10);
        assert_eq!(pallet_session::Validators::<Test>::get(), vec![1]);
        assert_eq!(Activos::get(), vec![1], "el consenso también lo quitó");
    });
}

#[test]
fn no_se_repite_ni_se_pasa_del_maximo() {
    new_test_ext(vec![1, 2]).execute_with(|| {
        poner_llaves(1);
        assert_noop!(
            Validators::add_validator(RuntimeOrigin::root(), 1),
            Error::<Test>::AlreadyValidator
        );
        for who in 3..=5 {
            poner_llaves(who);
            assert_ok!(Validators::add_validator(RuntimeOrigin::root(), who));
        }
        assert_eq!(conjunto().len(), 5); // MaxValidators del mock
        poner_llaves(6);
        assert_noop!(
            Validators::add_validator(RuntimeOrigin::root(), 6),
            Error::<Test>::TooManyValidators
        );
    });
}

#[test]
fn quitar_respeta_el_minimo_y_se_aplica_en_dos_rotaciones() {
    new_test_ext(vec![1, 2]).execute_with(|| {
        assert_noop!(
            Validators::remove_validator(RuntimeOrigin::root(), 7),
            Error::<Test>::NotValidator
        );
        assert_ok!(Validators::remove_validator(RuntimeOrigin::root(), 2));
        System::assert_last_event(RuntimeEvent::Validators(Event::ValidatorRemoved { who: 2 }));
        assert_eq!(conjunto(), vec![1]);
        assert_noop!(
            Validators::remove_validator(RuntimeOrigin::root(), 1),
            Error::<Test>::TooFewValidators
        );
        run_to_block(5);
        assert_eq!(
            Activos::get(),
            vec![1, 2],
            "primera rotación: sólo se encola"
        );
        run_to_block(10);
        assert_eq!(Activos::get(), vec![1]);
    });
}

#[test]
fn quitar_cuenta_los_que_quedan_con_llaves_no_las_cuentas() {
    // Revisión adversarial: con [1, 2] y el 2 sin llaves, quitar al 1 dejaba un conjunto que la
    // sesión no podía entregar; el 1 seguía validando y el cambio quedaba colgado.
    new_test_ext(vec![1, 2]).execute_with(|| {
        assert_ok!(Session::purge_keys(RuntimeOrigin::signed(2)));
        assert_noop!(
            Validators::remove_validator(RuntimeOrigin::root(), 1),
            Error::<Test>::TooFewValidators
        );
        poner_llaves(2);
        assert_ok!(Validators::remove_validator(RuntimeOrigin::root(), 1));
    });
}

#[test]
fn con_llaves_insuficientes_el_conjunto_se_retiene_y_el_cambio_sigue_pendiente() {
    new_test_ext(vec![1]).execute_with(|| {
        poner_llaves(4);
        assert_ok!(Validators::add_validator(RuntimeOrigin::root(), 4));
        assert_ok!(Session::purge_keys(RuntimeOrigin::signed(1)));
        assert_ok!(Session::purge_keys(RuntimeOrigin::signed(4)));
        run_to_block(5);
        System::assert_has_event(RuntimeEvent::Validators(Event::ConjuntoRetenido {
            con_llaves: 0,
        }));
        assert!(
            CambioPendiente::<Test>::get(),
            "el cambio sigue pendiente para la próxima rotación"
        );
        poner_llaves(4);
        run_to_block(10);
        System::assert_has_event(RuntimeEvent::Validators(Event::ConjuntoEntregado {
            validadores: 1,
        }));
        assert!(!CambioPendiente::<Test>::get());
    });
}

#[test]
fn forzar_rotacion_rota_solo_en_el_bloque_siguiente() {
    new_test_ext(vec![1, 2]).execute_with(|| {
        assert_ok!(Validators::forzar_rotacion(RuntimeOrigin::root()));
        System::assert_last_event(RuntimeEvent::Validators(Event::RotacionAdelantada {
            en: 2,
        }));
        assert_eq!(RotacionForzadaEn::<Test>::get(), Some(2));
        run_to_block(2); // no es múltiplo de 5: rota sólo por la petición
        assert_eq!(indice(), 1);
        assert_eq!(
            RotacionForzadaEn::<Test>::get(),
            None,
            "la rotación borra la petición"
        );
        run_to_block(4);
        assert_eq!(
            indice(),
            1,
            "sin petición, no vuelve a rotar hasta el periodo"
        );
    });
}

#[test]
fn dos_rotaciones_forzadas_aplican_un_cambio_sin_esperar_las_sesiones() {
    new_test_ext(vec![1, 2]).execute_with(|| {
        poner_llaves(4);
        assert_ok!(Validators::add_validator(RuntimeOrigin::root(), 4));
        assert_ok!(Validators::forzar_rotacion(RuntimeOrigin::root()));
        run_to_block(2);
        assert_ok!(Validators::forzar_rotacion(RuntimeOrigin::root()));
        run_to_block(3);
        assert_eq!(indice(), 2);
        assert_eq!(Activos::get(), vec![1, 2, 4]);
    });
}

#[test]
fn con_la_finalidad_ocupada_no_se_fuerza_ni_se_rota_por_periodo() {
    // GRANDPA ignora en silencio un cambio que llega con otro pendiente (ChangePending) o antes
    // de admitir uno forzado (TooSoon); Aura no. Rotar entonces dejaría conjuntos distintos.
    new_test_ext(vec![1, 2]).execute_with(|| {
        FinalidadOcupada::set(true);
        assert_noop!(
            Validators::forzar_rotacion(RuntimeOrigin::root()),
            Error::<Test>::FinalidadOcupada
        );
        run_to_block(5);
        assert_eq!(indice(), 0, "la rotación periódica espera");
        FinalidadOcupada::set(false);
        run_to_block(10);
        assert_eq!(indice(), 1);
        assert_ok!(Validators::forzar_rotacion(RuntimeOrigin::root()));
    });
}

#[test]
fn una_peticion_de_rotar_caduca_si_la_finalidad_se_ocupa_en_su_bloque() {
    new_test_ext(vec![1, 2]).execute_with(|| {
        assert_ok!(Validators::forzar_rotacion(RuntimeOrigin::root()));
        FinalidadOcupada::set(true);
        run_to_block(2);
        assert_eq!(indice(), 0);
        FinalidadOcupada::set(false);
        run_to_block(4);
        assert_eq!(
            indice(),
            0,
            "la petición era para el bloque 2: no queda colgada"
        );
    });
}

#[test]
fn no_se_fuerza_si_la_rotacion_activaria_una_sesion_vacia() {
    // Segunda revisión adversarial: la rotación activa la COLA, no la sesión activa. Con la cola
    // vacía, forzar activaría una sesión sin nadie; con la sesión activa vacía y la cola llena,
    // forzar es justo lo que la recupera.
    new_test_ext(vec![1, 2]).execute_with(|| {
        pallet_session::QueuedKeys::<Test>::put(Vec::<(u64, MockSessionKeys)>::new());
        assert_noop!(
            Validators::forzar_rotacion(RuntimeOrigin::root()),
            Error::<Test>::SesionVacia
        );
    });
    new_test_ext(vec![1, 2]).execute_with(|| {
        assert!(!pallet_session::QueuedKeys::<Test>::get().is_empty());
        pallet_session::Validators::<Test>::put(Vec::<u64>::new());
        assert_ok!(Validators::forzar_rotacion(RuntimeOrigin::root()));
    });
}

#[test]
fn la_migracion_corre_por_el_camino_de_la_cadena_viva() {
    // Revisión adversarial (bloqueante): en un pallet NUEVO, `before_all_runtime_migrations`
    // escribe la versión del código antes de `on_runtime_upgrade`. Una migración condicionada a
    // la versión no corría nunca, y la primera alta dejaba sólo al nuevo. Aquí se recorre el mismo
    // camino que `Executive`, sobre un estado sin NINGUNA clave del pallet.
    new_test_ext(vec![1, 2]).execute_with(|| {
        let prefijo = sp_io::hashing::twox_128(b"Validators");
        let _ = frame_support::storage::unhashed::clear_prefix(&prefijo, None, None);
        assert!(!Conjunto::<Test>::exists());
        // Sin migrar, las altas y bajas se niegan (fallar cerrado): no pueden dejar fuera a nadie.
        poner_llaves(4);
        assert_noop!(
            Validators::add_validator(RuntimeOrigin::root(), 4),
            Error::<Test>::ConjuntoSinIniciar
        );
        assert_noop!(
            Validators::remove_validator(RuntimeOrigin::root(), 1),
            Error::<Test>::ConjuntoSinIniciar
        );

        <AllPalletsWithSystem as BeforeAllRuntimeMigrations>::before_all_runtime_migrations();
        <AllPalletsWithSystem as OnRuntimeUpgrade>::on_runtime_upgrade();
        assert_eq!(conjunto(), vec![1, 2], "parte del conjunto ACTIVO");
        assert_ok!(Validators::add_validator(RuntimeOrigin::root(), 4));
        assert_eq!(conjunto(), vec![1, 2, 4]);
        // Una segunda vez no hace nada: no vuelve a copiar el activo encima del conjunto.
        <AllPalletsWithSystem as OnRuntimeUpgrade>::on_runtime_upgrade();
        assert_eq!(conjunto(), vec![1, 2, 4]);
    });
}

#[test]
fn la_integridad_del_mock_pasa() {
    new_test_ext(vec![1]).execute_with(|| {
        <Validators as Hooks<u64>>::integrity_test();
    });
}
