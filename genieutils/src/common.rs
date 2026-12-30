use crate::versions::Version;
use binrw::{binrw, BinRead, BinResult, BinWrite};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

#[cfg(feature = "pyo3")]
use pyo3::prelude::*;

pub(crate) const TILE_TYPE_COUNT: usize = 19;
pub(crate) const TERRAIN_COUNT: usize = 200;
pub(crate) const TERRAIN_UNITS_SIZE: usize = 30;

/// Writes a field that dat files have since version `since`. Before that it must have its
/// default value, so that no data is lost.
#[binrw::writer(writer, endian)]
pub(crate) fn write_since<T>(
    value: &T,
    version: Version,
    since: Version,
    name: &str,
    default: T,
) -> BinResult<()>
where
    T: for<'a> BinWrite<Args<'a> = ()> + PartialEq + std::fmt::Display,
{
    if version >= since {
        return value.write_options(writer, endian, ());
    }
    if *value == default {
        return Ok(());
    }
    Err(binrw::Error::AssertFail {
        pos: writer.stream_position()?,
        message: format!(
            "{name} is {value}, but {version} can only store {default} (settable since {since})"
        ),
    })
}

/// Reads the id of a string in the language files, which older versions store in 16 bits
#[binrw::parser(reader, endian)]
pub(crate) fn read_string_id(wide: bool) -> BinResult<i32> {
    if wide {
        i32::read_options(reader, endian, ())
    } else {
        i16::read_options(reader, endian, ()).map(i32::from)
    }
}

#[binrw::writer(writer, endian)]
pub(crate) fn write_string_id(id: &i32, wide: bool) -> BinResult<()> {
    if wide {
        return id.write_options(writer, endian, ());
    }
    let pos = writer.stream_position()?;
    i16::try_from(*id)
        .map_err(|err| binrw::Error::Custom {
            pos,
            err: Box::new(err),
        })?
        .write_options(writer, endian, ())
}

#[derive(Clone, Copy, PartialEq, PartialOrd)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
//#[cfg_attr( feature = "pyo3", derive(IntoPyObject, FromPyObject))]
#[cfg_attr(
    feature = "pyo3",
    pyclass(module = "genieutils_rspy", eq, eq_int, from_py_object)
)]
/// Genie engine unit type
pub enum UnitType {
    EyeCandy = 10,
    Trees = 15,
    Flag = 20,
    DeadFish = 30,
    Bird = 40,
    Combatant = 50,
    Projectile = 60,
    Creatable = 70,
    Building = 80,
    AoeTrees = 90,
}

impl PartialEq<u8> for UnitType {
    fn eq(&self, other: &u8) -> bool {
        (*self as u8).eq(other)
    }
}

impl PartialEq<UnitType> for u8 {
    fn eq(&self, other: &UnitType) -> bool {
        self.eq(&(*other as u8))
    }
}

impl PartialOrd<u8> for UnitType {
    fn partial_cmp(&self, other: &u8) -> Option<std::cmp::Ordering> {
        Some((*self as u8).cmp(other))
    }
}

impl PartialOrd<UnitType> for u8 {
    fn partial_cmp(&self, other: &UnitType) -> Option<std::cmp::Ordering> {
        Some(self.cmp(&(*other as u8)))
    }
}

#[binrw]
#[brw(little)]
#[br(assert(temp_size == 0x0A60, "DebugString temp_size invalid: {}", temp_size))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
/// A human-readable string for an object
pub struct DebugString {
    #[br(temp)]
    #[bw(calc = 0x0A60)]
    temp_size: u16,

    #[br(temp)]
    #[bw(try_calc = int_str.len().try_into())]
    pub size: u16,

    #[br(count = size)]
    #[br(try_map = |x: Vec<u8>| String::from_utf8(x))]
    #[bw(map = |x: &String| x.as_bytes())]
    /// The actual string value
    pub int_str: String,
}

#[cfg(feature = "pyo3")]
pub(crate) mod python {
    use super::DebugString;
    use pyo3::conversion::FromPyObjectOwned;
    use pyo3::exceptions::PyTypeError;
    use pyo3::prelude::*;
    use pyo3::types::PyString;

    impl<'py> FromPyObject<'_, 'py> for DebugString {
        type Error = PyErr;

        fn extract(ob: Borrowed<'_, 'py, PyAny>) -> PyResult<Self> {
            let res = DebugString {
                int_str: ob.extract()?,
            };
            Ok(res)
        }
    }

    impl<'py> IntoPyObject<'py> for DebugString {
        type Target = PyString;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            Ok(PyString::intern(py, &self.int_str))
        }
    }

    /// Converts a field of a Python class to its type in the Rust struct
    pub(crate) trait PythonField<T> {
        fn to_rust(&self, py: Python<'_>) -> PyResult<T>;
    }

    macro_rules! impl_plain_field {
        ($($ty:ty),+) => {
            $(impl PythonField<$ty> for $ty {
                fn to_rust(&self, _py: Python<'_>) -> PyResult<$ty> {
                    Ok(self.clone())
                }
            })+
        };
    }

    impl_plain_field!(
        u8,
        i8,
        u16,
        i16,
        u32,
        i32,
        f32,
        Option<i32>,
        Option<f32>,
        Vec<i32>,
        (u8, u8),
        (u8, u8, u8),
        (u8, u8, u8, u8, u8),
        (u8, u8, u8, u8, u8, u8, u8, u8, u8, u8),
        (i16, i16, i16, i16),
        (i16, i16, i16, i16, i16, i16),
        (i32, i32, i32, i32, i32, i32, i32, i32, i32, i32)
    );

    impl PythonField<DebugString> for String {
        fn to_rust(&self, _py: Python<'_>) -> PyResult<DebugString> {
            Ok(DebugString {
                int_str: self.clone(),
            })
        }
    }

    impl<T, P> PythonField<T> for Py<P>
    where
        T: for<'py> FromPyObjectOwned<'py>,
    {
        fn to_rust(&self, py: Python<'_>) -> PyResult<T> {
            self.as_any()
                .bind_borrowed(py)
                .extract()
                .map_err(Into::into)
        }
    }

    fn field_error(py: Python<'_>, field: &str, cause: PyErr) -> PyErr {
        let err = PyTypeError::new_err(format!("failed to extract field {field}"));
        err.set_cause(py, Some(cause));
        err
    }

    pub(crate) fn copy_field<T>(
        py: Python<'_>,
        value: &impl PythonField<T>,
        field: &str,
    ) -> PyResult<T> {
        value.to_rust(py).map_err(|err| field_error(py, field, err))
    }

    pub(crate) fn extract_attribute<'py, T>(
        object: Borrowed<'_, 'py, PyAny>,
        name: &Bound<'py, PyString>,
        field: &str,
    ) -> PyResult<T>
    where
        T: FromPyObjectOwned<'py>,
    {
        object
            .getattr(name)?
            .extract()
            .map_err(Into::into)
            .map_err(|err| field_error(object.py(), field, err))
    }

    /// Implements `FromPyObject` for a struct by copying the fields of its Python class.
    /// Other objects are accepted if they have the same attributes, which is much slower.
    macro_rules! impl_from_python {
        ($rust:ident, $python:ident { $($field:ident),+ $(,)? }) => {
            impl<'py> pyo3::FromPyObject<'_, 'py> for $rust {
                type Error = pyo3::PyErr;

                fn extract(object: pyo3::Borrowed<'_, 'py, pyo3::PyAny>) -> pyo3::PyResult<Self> {
                    use $crate::common::python::{copy_field, extract_attribute};

                    let py = object.py();
                    if let Ok(object) = object.cast::<$python>() {
                        let object = object.try_borrow()?;
                        return Ok(Self {
                            $($field: copy_field(
                                py,
                                &object.$field,
                                concat!(stringify!($rust), ".", stringify!($field)),
                            )?,)+
                        });
                    }
                    Ok(Self {
                        $($field: extract_attribute(
                            object,
                            pyo3::intern!(py, stringify!($field)),
                            concat!(stringify!($rust), ".", stringify!($field)),
                        )?,)+
                    })
                }
            }
        };
    }
    pub(crate) use impl_from_python;
}
