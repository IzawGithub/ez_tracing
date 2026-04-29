#[macro_export]
macro_rules! error_enum {
    (
            $(
                $visibility:vis $error_enum:ident: $($error:ident),* $(,)?;
            )*
    ) => {
        $(
            #[derive(Debug, Clone, Eq, PartialEq)]
            #[non_exhaustive]
            $visibility enum $error_enum {
                $(
                    #[doc = concat!("See: [", stringify!($error), "]")]
                    $error($error),
                )*
            }

            $(
                impl From<$error> for $error_enum {
                    #[inline]
                    fn from(value: $error) -> Self {
                        $error_enum::$error(value)
                    }
                }
            )*

            impl core::fmt::Display for $error_enum {
                #[inline]
                fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                    writeln!(f, "{} error", stringify!($error_enum))
                }
            }

            impl core::error::Error for $error_enum {
                #[inline]
                fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
                    match self {
                        $(
                            Self::$error(error) => Some(error),
                        )*
                    }
                }
            }

            impl miette::Diagnostic for $error_enum {
                #[inline]
                fn code<'a>(&'a self) -> Option<Box<dyn core::fmt::Display + 'a>> {
                    match self {
                        $(
                            Self::$error(_) => Some(
                                Box::new(
                                    format!(
                                        "{type}::{variant}",
                                        type = core::any::type_name::<Self>(),
                                        variant = stringify!($error)
                                    )
                                )
                            ),
                        )*
                    }
                }

                #[inline]
                fn diagnostic_source(&self) -> Option<&dyn miette::Diagnostic> {
                    match self {
                        $(
                            Self::$error(error) => Some(error),
                        )*
                    }
                }

                #[inline]
                fn help<'a>(&'a self) -> Option<Box<dyn core::fmt::Display + 'a>> {
                    match self {
                        $(
                            Self::$error(error) => error.help(),
                        )*
                    }
                }

                #[inline]
                fn severity(&self) -> Option<miette::Severity> {
                    match self {
                        $(
                            Self::$error(error) => error.severity(),
                        )*
                    }
                }
            }
        )*
    };
}
