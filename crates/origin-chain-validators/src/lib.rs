//! # El conjunto de validadores de Origin Chain
//!
//! Quién produce y finaliza los bloques. Lo administra un origen de gobierno: hoy Root, la llave
//! de transición, y la DAO cuando se retire sudo (`docs/GOVERNANCE_SUNSET_V1.md`). Es el
//! `SessionManager` de `pallet-session` y sustituye a `SessionManager = ()`, que dejaba para
//! siempre los validadores del génesis. Spec 22, a pedido de David (3-nov-2026), para sumar
//! validadores en casas de la organización sin alquilar servidores.
//!
//! ## Cómo entra un validador
//!
//! 1. Su nodo corre, está sincronizado y tiene sus llaves de sesión (`author_rotateKeys`).
//! 2. Su cuenta firma `session.set_keys(llaves, prueba)`.
//! 3. El origen de gobierno llama a `add_validator(cuenta)`. Sin llaves de sesión se rechaza:
//!    `pallet-session` descarta en silencio a un validador sin llaves.
//! 4. En la rotación de sesión siguiente el conjunto nuevo se ENCOLA, y en la otra se ACTIVA. Aura
//!    cambia al empezar esa sesión; GRANDPA, cuando se finaliza el bloque que lo anuncia. Con
//!    sesiones de 4 h, entre 4 y 8 h. `forzar_rotacion` adelanta una rotación.
//!
//! Para salir: `remove_validator`, y el nodo se apaga cuando la baja esté FINALIZADA. Nunca con
//! `session.purge_keys`: el runtime la filtra (revisión adversarial del spec 22: borrar las llaves
//! del último del conjunto no lo sacaba de Aura ni de GRANDPA).
//!
//! ## Lo que nunca hace
//!
//! - **Entregar a la sesión un conjunto vacío o menor que `MinValidators`.**
//! - **Rotar mientras la finalidad está ocupada**: con un cambio de autoridades de GRANDPA pendiente,
//!   o con un cambio forzado pedido (`note_stalled`) antes de que GRANDPA lo admita. GRANDPA
//!   ignora en silencio el cambio que llega entonces (`ChangePending`, `TooSoon`) y Aura no: los dos
//!   quedarían con conjuntos distintos. La rotación, periódica o forzada, espera.
//! - **Quitar al último validador** (por debajo de `MinValidators`).
//!
//! ## Lo que hay que saber antes de usarlo
//!
//! - **GRANDPA finaliza con más de 2/3 de los validadores en línea.** Con 4 se tolera que caiga 1;
//!   con 7, 2. Añadir un validador cuyo nodo no corre puede parar la finalidad. La salida es, en
//!   este orden: `remove_validator`, `forzar_rotacion` (encola), `grandpa.note_stalled` con el
//!   último bloque FINALIZADO de verdad, y `forzar_rotacion` (activa por un cambio forzado).
//! - **Las llaves de sesión no llevan prueba de propiedad** (`ownership_proof_is_valid` devuelve
//!   `true` en `impl_opaque_keys!`): una cuenta puede registrar llaves públicas ajenas. Antes de un
//!   alta hay que comprobar en el nodo de la casa que tiene esas llaves (`author_hasSessionKeys`).

#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

pub use pallet::*;

#[cfg(test)]
mod mock;
#[cfg(test)]
mod tests;

#[cfg(feature = "runtime-benchmarks")]
mod benchmarking;

pub mod weights;
pub use weights::WeightInfo;

/// Lo que este pallet necesita saber de la finalidad para no romperla.
pub trait Finalidad<BlockNumber> {
    /// ¿Rotar ahora haría que GRANDPA ignorase un cambio de autoridades que Aura sí aplicaría?
    fn ocupada(ahora: BlockNumber) -> bool;
    /// Cuántas lecturas de storage cuesta `ocupada`, para cobrarlas en cada bloque.
    fn lecturas() -> u64;
    /// Para los benchmarks: deja el estado en el peor caso en que `ocupada` recorre todas sus
    /// lecturas y aun así da `false`, para que el banco mida la guarda entera.
    #[cfg(feature = "runtime-benchmarks")]
    fn peor_caso_libre(_ahora: BlockNumber) {}
}

impl<B> Finalidad<B> for () {
    fn ocupada(_: B) -> bool {
        false
    }
    fn lecturas() -> u64 {
        0
    }
}

/// `ShouldEndSession` del runtime: rota cuando toca por periodo (`P`) o en el bloque que pidió
/// `forzar_rotacion`, y NUNCA mientras la finalidad está ocupada. Sólo lee; no escribe nada.
pub struct PeriodicaOForzada<T, P>(core::marker::PhantomData<(T, P)>);

impl<T, P> pallet_session::ShouldEndSession<frame_system::pallet_prelude::BlockNumberFor<T>>
    for PeriodicaOForzada<T, P>
where
    T: Config,
    P: pallet_session::ShouldEndSession<frame_system::pallet_prelude::BlockNumberFor<T>>,
{
    fn should_end_session(now: frame_system::pallet_prelude::BlockNumberFor<T>) -> bool {
        if T::Finalidad::ocupada(now) {
            return false;
        }
        P::should_end_session(now) || RotacionForzadaEn::<T>::get() == Some(now)
    }
}

#[frame_support::pallet]
pub mod pallet {
    use super::{Finalidad, WeightInfo};
    use alloc::vec::Vec;
    use frame_support::pallet_prelude::*;
    use frame_system::pallet_prelude::*;
    use sp_runtime::traits::{One, Saturating};

    const STORAGE_VERSION: StorageVersion = StorageVersion::new(1);

    #[pallet::pallet]
    #[pallet::storage_version(STORAGE_VERSION)]
    pub struct Pallet<T>(_);

    #[pallet::config]
    pub trait Config:
        frame_system::Config
        + pallet_session::Config<ValidatorId = <Self as frame_system::Config>::AccountId>
    {
        /// El evento del runtime.
        #[allow(deprecated)]
        type RuntimeEvent: From<Event<Self>> + IsType<<Self as frame_system::Config>::RuntimeEvent>;

        /// Quién añade y quita validadores y adelanta una rotación. Hoy Root; la DAO cuando se
        /// retire sudo.
        type AdminOrigin: EnsureOrigin<Self::RuntimeOrigin>;

        /// Máximo de validadores. No puede superar el `MaxAuthorities` de Aura ni el de GRANDPA
        /// (lo comprueba un test del runtime).
        #[pallet::constant]
        type MaxValidators: Get<u32>;

        /// Mínimo de validadores con llaves: nunca se entrega ni se queda un conjunto menor.
        /// Al menos 1.
        #[pallet::constant]
        type MinValidators: Get<u32>;

        /// El estado de la finalidad (en el runtime, el de `pallet_grandpa`).
        type Finalidad: Finalidad<BlockNumberFor<Self>>;

        /// Los pesos de las llamadas, medidos.
        type WeightInfo: WeightInfo;
    }

    /// El conjunto de validadores que quiere el gobierno. Puede diferir del ACTIVO
    /// (`pallet_session::Validators`) mientras un cambio no se aplica.
    #[pallet::storage]
    pub type Validators<T: Config> =
        StorageValue<_, BoundedVec<T::AccountId, T::MaxValidators>, ValueQuery>;

    /// Hay un cambio del conjunto que la próxima rotación tiene que entregar a la sesión.
    #[pallet::storage]
    pub type CambioPendiente<T: Config> = StorageValue<_, bool, ValueQuery>;

    /// El bloque en que el gobierno pidió rotar (el siguiente al de `forzar_rotacion`). Si en ese
    /// bloque la finalidad está ocupada, la petición caduca: no queda ninguna marca colgada.
    #[pallet::storage]
    pub type RotacionForzadaEn<T: Config> = StorageValue<_, BlockNumberFor<T>, OptionQuery>;

    #[pallet::event]
    #[pallet::generate_deposit(pub(super) fn deposit_event)]
    pub enum Event<T: Config> {
        /// Un validador entra en el conjunto. Se activa en dos rotaciones.
        ValidatorAdded { who: T::AccountId },
        /// Un validador sale del conjunto. Deja de validar en dos rotaciones.
        ValidatorRemoved { who: T::AccountId },
        /// El gobierno pidió rotar en este bloque.
        RotacionAdelantada { en: BlockNumberFor<T> },
        /// Se entregó a la sesión el conjunto nuevo, con estos validadores con llaves.
        ConjuntoEntregado { validadores: u32 },
        /// El conjunto nuevo NO se entregó: los que tienen llaves no llegan al mínimo. Se queda
        /// el actual, y el cambio sigue pendiente.
        ConjuntoRetenido { con_llaves: u32 },
    }

    #[pallet::error]
    pub enum Error<T> {
        /// La cuenta ya está en el conjunto.
        AlreadyValidator,
        /// La cuenta no está en el conjunto.
        NotValidator,
        /// El conjunto ya tiene `MaxValidators`.
        TooManyValidators,
        /// Quitarla dejaría menos de `MinValidators` con llaves.
        TooFewValidators,
        /// La cuenta no tiene llaves de sesión: primero tiene que firmar `session.set_keys`.
        SinLlavesDeSesion,
        /// La finalidad está ocupada (un cambio de GRANDPA pendiente o uno forzado que aún no
        /// admite): rotar ahora dejaría a Aura y a GRANDPA con conjuntos distintos.
        FinalidadOcupada,
        /// El conjunto no está iniciado en el storage (la migración no corrió): tocarlo ahora
        /// dejaría fuera a los validadores activos.
        ConjuntoSinIniciar,
        /// La rotación activaría una sesión sin validadores: la cola de la sesión
        /// (`pallet_session::QueuedKeys`) está vacía. Se mira la cola y no la sesión activa,
        /// porque la rotación activa la cola.
        SesionVacia,
    }

    #[pallet::genesis_config]
    #[derive(frame_support::DefaultNoBound)]
    pub struct GenesisConfig<T: Config> {
        #[serde(skip)]
        pub _config: core::marker::PhantomData<T>,
    }

    #[pallet::genesis_build]
    impl<T: Config> BuildGenesisConfig for GenesisConfig<T> {
        /// El conjunto de partida es el que instaló `pallet-session` desde sus llaves de génesis
        /// (va antes en el runtime). Así no hay dos listas de validadores que mantener iguales.
        fn build(&self) {
            let actuales = pallet_session::Validators::<T>::get();
            let acotados = BoundedVec::<T::AccountId, T::MaxValidators>::try_from(actuales)
                .expect("el génesis tiene más validadores que MaxValidators");
            Validators::<T>::put(acotados);
        }
    }

    #[pallet::hooks]
    impl<T: Config> Hooks<BlockNumberFor<T>> for Pallet<T> {
        /// `PeriodicaOForzada` lee en cada bloque la petición de rotar y el estado de la finalidad;
        /// `pallet-session` no lo cobra cuando no rota. Se cobra aquí.
        fn on_initialize(_n: BlockNumberFor<T>) -> Weight {
            T::DbWeight::get().reads(1u64.saturating_add(T::Finalidad::lecturas()))
        }

        /// La cadena viva no tiene el storage de este pallet: el conjunto de partida es el ACTIVO.
        /// Se decide por el CONTENIDO, no por la versión: en un pallet nuevo,
        /// `before_all_runtime_migrations` ya escribe la versión del código antes de este hook, y
        /// una migración condicionada a la versión no correría nunca (revisión adversarial del
        /// spec 22: la primera alta habría dejado fuera a la Pi).
        fn on_runtime_upgrade() -> Weight {
            let db = T::DbWeight::get();
            if Validators::<T>::exists() {
                return db.reads(1);
            }
            let actuales = pallet_session::Validators::<T>::get();
            match BoundedVec::<T::AccountId, T::MaxValidators>::try_from(actuales) {
                Ok(v) => Validators::<T>::put(v),
                Err(v) => log::error!(
                    target: "origin-chain-validators",
                    "migración: {} validadores activos superan MaxValidators; el conjunto no se inicia y las altas y bajas se niegan",
                    v.len()
                ),
            }
            db.reads_writes(2, 1)
        }

        fn integrity_test() {
            assert!(
                T::MinValidators::get() >= 1,
                "MinValidators tiene que ser al menos 1"
            );
            assert!(
                T::MinValidators::get() <= T::MaxValidators::get(),
                "MinValidators no puede superar MaxValidators"
            );
        }
    }

    #[pallet::call]
    impl<T: Config> Pallet<T> {
        /// Añade un validador. Tiene que haber firmado ya `session.set_keys`. Se activa en dos
        /// rotaciones de sesión.
        #[pallet::call_index(0)]
        #[pallet::weight(<T as Config>::WeightInfo::add_validator())]
        pub fn add_validator(origin: OriginFor<T>, who: T::AccountId) -> DispatchResult {
            T::AdminOrigin::ensure_origin(origin)?;
            ensure!(Validators::<T>::exists(), Error::<T>::ConjuntoSinIniciar);
            ensure!(
                pallet_session::NextKeys::<T>::contains_key(&who),
                Error::<T>::SinLlavesDeSesion
            );
            Validators::<T>::try_mutate(|v| -> DispatchResult {
                ensure!(!v.contains(&who), Error::<T>::AlreadyValidator);
                v.try_push(who.clone())
                    .map_err(|_| Error::<T>::TooManyValidators)?;
                Ok(())
            })?;
            CambioPendiente::<T>::put(true);
            Self::deposit_event(Event::ValidatorAdded { who });
            Ok(())
        }

        /// Quita un validador. Nunca deja menos de `MinValidators` CON LLAVES. Deja de validar en
        /// dos rotaciones de sesión.
        #[pallet::call_index(1)]
        #[pallet::weight(<T as Config>::WeightInfo::remove_validator())]
        pub fn remove_validator(origin: OriginFor<T>, who: T::AccountId) -> DispatchResult {
            T::AdminOrigin::ensure_origin(origin)?;
            ensure!(Validators::<T>::exists(), Error::<T>::ConjuntoSinIniciar);
            Validators::<T>::try_mutate(|v| -> DispatchResult {
                let i = v
                    .iter()
                    .position(|x| x == &who)
                    .ok_or(Error::<T>::NotValidator)?;
                let quedan_con_llaves = v
                    .iter()
                    .filter(|x| *x != &who && pallet_session::NextKeys::<T>::contains_key(*x))
                    .count() as u32;
                ensure!(
                    quedan_con_llaves >= T::MinValidators::get(),
                    Error::<T>::TooFewValidators
                );
                v.remove(i);
                Ok(())
            })?;
            CambioPendiente::<T>::put(true);
            Self::deposit_event(Event::ValidatorRemoved { who });
            Ok(())
        }

        /// Pide rotar la sesión en el bloque siguiente. Se niega si la finalidad está ocupada o si
        /// la rotación activaría una sesión vacía (la cola de la sesión no tiene a nadie). Si en
        /// ese bloque la finalidad se ocupa, la petición caduca.
        #[pallet::call_index(2)]
        #[pallet::weight(<T as Config>::WeightInfo::forzar_rotacion())]
        pub fn forzar_rotacion(origin: OriginFor<T>) -> DispatchResult {
            T::AdminOrigin::ensure_origin(origin)?;
            let ahora = frame_system::Pallet::<T>::block_number();
            ensure!(!T::Finalidad::ocupada(ahora), Error::<T>::FinalidadOcupada);
            ensure!(
                pallet_session::QueuedKeys::<T>::decode_len().unwrap_or(0) > 0,
                Error::<T>::SesionVacia
            );
            let en = ahora.saturating_add(One::one());
            RotacionForzadaEn::<T>::put(en);
            Self::deposit_event(Event::RotacionAdelantada { en });
            Ok(())
        }
    }

    // El índice de sesión es `sp_staking::SessionIndex`, un `u32`.
    impl<T: Config> pallet_session::SessionManager<T::AccountId> for Pallet<T> {
        /// Entrega el conjunto con llaves cuando hay un cambio pendiente O cuando difiere del
        /// activo. Lo segundo cubre lo que `pallet-session` haría a solas: si un validador se queda
        /// sin llaves y es el último de la lista, la sesión lo descarta con `changed = false`, y
        /// Aura y GRANDPA lo conservarían. Entregar el conjunto fuerza `changed = true`.
        /// Si los que tienen llaves no llegan al mínimo, `None`: se queda el actual.
        fn new_session(_new_index: u32) -> Option<Vec<T::AccountId>> {
            let deseado = Validators::<T>::get();
            if deseado.is_empty() {
                return None;
            }
            let con_llaves: Vec<T::AccountId> = deseado
                .into_iter()
                .filter(|v| pallet_session::NextKeys::<T>::contains_key(v))
                .collect();
            let n = con_llaves.len() as u32;
            let pendiente = CambioPendiente::<T>::get();
            let difiere = con_llaves != pallet_session::Validators::<T>::get();
            if !pendiente && !difiere {
                return None;
            }
            if n == 0 || n < T::MinValidators::get() {
                Self::deposit_event(Event::ConjuntoRetenido { con_llaves: n });
                return None;
            }
            CambioPendiente::<T>::kill();
            Self::deposit_event(Event::ConjuntoEntregado { validadores: n });
            Some(con_llaves)
        }

        /// En el génesis manda `pallet-session` con sus llaves de génesis.
        fn new_session_genesis(_: u32) -> Option<Vec<T::AccountId>> {
            None
        }

        fn end_session(_: u32) {}

        /// La rotación pedida ya ocurrió.
        fn start_session(_: u32) {
            RotacionForzadaEn::<T>::kill();
        }
    }
}
