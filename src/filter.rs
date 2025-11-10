use core::slice::Iter;
use std::collections::HashMap;

use tap::prelude::*;
use tracing_subscriber::filter::Targets;

pub use crate::common::Verbosity;

/// Filters what crate get traced, and at what level.
///
/// By default, every trace and log is recorded at [`Verbosity::Trace`].
/// This struct allows you to tweak the level of specifc crate, so that you can,
/// for example, silence particularly verbose one.
///
/// ## Examples
///
/// ```
/// use ez_tracing::filter::{Filter, Verbosity};
///
/// Filter {
///     crate_name: "noisy_crate".to_owned(),
///     verbosity: Verbosity::Off,
/// };
///
/// // Builder syntax, using the `bon` feature
/// #[cfg(feature = "bon")]
/// Filter::builder()
///     .crate_name("noisy_crate")
///     .verbosity(Verbosity::Off)
///     .build();
/// ```
#[derive(Debug, Clone, Eq, PartialEq)]
#[cfg_attr(
    feature = "bon",
    derive(bon::Builder),
    builder(on(_, setters(doc(default(skip)))))
)]
#[cfg_attr(feature = "serde", derive(serde::Deserialize, serde::Serialize))]
#[cfg_attr(feature = "json-schema", derive(schemars::JsonSchema))]
pub struct Filter {
    #[cfg_attr(feature = "bon", builder(into))]
    pub crate_name: String,
    /// Level at which to filter the given crate.
    ///
    /// Default to [`Verbosity::Trace`]
    #[cfg_attr(feature = "bon", builder(default = Filter::default_verbosity()))]
    pub verbosity: Verbosity,
}

impl Default for Filter {
    #[inline]
    fn default() -> Self {
        Self {
            crate_name: String::default(),
            verbosity: Self::default_verbosity(),
        }
    }
}

#[expect(
    clippy::implicit_hasher,
    reason = "We're never going to use another Hasher"
)]
impl From<Filter> for HashMap<String, Verbosity> {
    #[inline]
    fn from(val: Filter) -> Self {
        Self::from([(val.crate_name, val.verbosity)])
    }
}

impl Filter {
    const fn default_verbosity() -> Verbosity {
        Verbosity::Trace
    }
}

/// Extension trait for any type that can be converted [`Into`]
/// [`Iter<Filter>`].
pub(crate) trait IterFilter {
    /// Log all message at the [`Verbosity::Trace`] level, except for those
    /// defined in [`Self`].
    ///
    /// This makes it possible to filter message from specific crate.
    /// This is useful to silence especially verbose dependencies.
    ///
    /// The reason why we log everything is that we only want the console layer
    /// to have it's verbosity level changed.
    fn create_filter_layer<'filter>(self) -> Targets
    where
        Self: Into<Iter<'filter, Filter>>,
    {
        fn inner(filters: Iter<'_, Filter>) -> Targets {
            TranslateFilter::debug_success_verbosity(filters.as_slice());

            let mut final_filter = HashMap::default();
            for filter in filters
                .cloned()
                .map(Into::<HashMap<String, Verbosity>>::into)
            {
                final_filter.extend(filter);
            }

            Targets::default()
                .with_default(Verbosity::Trace)
                .with_targets(Into::<HashMap<String, Verbosity>>::into(final_filter))
        }
        inner(self.into())
    }
}

impl<'filter, T: Into<Iter<'filter, Filter>>> IterFilter for T {}

struct TranslateFilter;
#[cfg_attr(test, mutants::skip)]
impl TranslateFilter {
    fn debug_success_verbosity(filters: &[Filter]) {
        filters
            .iter()
            .map(|filter| format!("{filter:?}"))
            .collect::<Box<[_]>>()
            .join("\n")
            .tap(|filtered| tracing::debug!("Filtered crate: '{filtered}'"));
    }
}
