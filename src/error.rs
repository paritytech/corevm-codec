// Errors common to all submodules.
errors! {
    (OutOfMemory "Out of memory")
}

macro_rules! errors {
    ($(($error: ident $description: literal))+) => {
        $(
            #[doc = $description]
            #[derive(Debug)]
            pub struct $error;

            impl core::error::Error for $error {}

            impl core::fmt::Display for $error {
                fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                    f.write_str($description)
                }
            }
        )+
    };
}

pub(crate) use errors;

macro_rules! errors_enum {
    ($enum: ident $enum_description: literal $(($error: ident))+) => {
        #[doc = $enum_description]
        #[derive(Debug)]
        pub enum $enum {
            $($error,)+
        }

        impl core::error::Error for $enum {}

        impl core::fmt::Display for $enum {
            fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                match self {
                    $($enum::$error => core::fmt::Display::fmt(&$error, f),)+
                }
            }
        }

        $(
            impl From<$error> for $enum {
                fn from(_: $error) -> $enum {
                    $enum::$error
                }
            }
        )+
    };
}

pub(crate) use errors_enum;
