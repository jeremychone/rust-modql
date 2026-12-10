#![cfg(feature = "with-rusqlite")]
#![allow(unused)]

mod support;

pub type Result<T> = core::result::Result<T, Error>;
pub type Error = Box<dyn std::error::Error>; // For early dev.

use modql::field::Fields;
use modql::{SqliteFromValue, SqliteToValue};
use rusqlite::Connection;

/// Simple enum with From/To SqliteValue
#[derive(SqliteFromValue, SqliteToValue)]
pub enum DItemKind {
	Md,
	Pdf,
	Unknown,
}

/// Simple tuple struct with From/To SqliteValue
#[derive(SqliteFromValue, SqliteToValue)]
pub struct SimpleId(i64);

#[derive(Debug, Clone, Fields)]
pub struct Agent {
	pub id: i64,
	pub name: Option<String>,
	pub level: Option<u32>,
	pub module_id: Option<i64>,
}

#[test]
fn test_rust_sqlite_derives() -> Result<()> {
	// -- Setup & Fixtures
	let kind = DItemKind::Md;
	let sid = SimpleId(123);

	// For now just making sure it compiles above.
	// Later can do the exec in sqlite and check

	Ok(())
}

#[test]
fn test_sqlite_to_value_bind_derived_values() -> Result<()> {
	// -- Setup & Fixtures
	#[derive(Clone, Copy)]
	struct ConversionOnly(i64);

	/// Converts the wrapped field without requiring it to implement `ToSql`.
	impl From<ConversionOnly> for rusqlite::types::Value {
		fn from(value: ConversionOnly) -> Self {
			Self::Integer(value.0)
		}
	}

	#[derive(SqliteToValue)]
	struct WrappedConversionOnly(ConversionOnly);

	let conn = Connection::open_in_memory()?;
	let id = SimpleId(123);
	let kind = DItemKind::Md;
	let wrapped = WrappedConversionOnly(ConversionOnly(456));

	// -- Exec
	let (id, kind, wrapped): (i64, String, i64) =
		conn.query_row("SELECT ?1, ?2, ?3", (&id, &kind, &wrapped), |row| {
			Ok((row.get(0)?, row.get(1)?, row.get(2)?))
		})?;

	// -- Check
	assert_eq!(id, 123);
	assert_eq!(kind, "Md");
	assert_eq!(wrapped, 456);

	Ok(())
}
