# modql

**modql** is a set of types and utilities designed to structurally express model query filters (e.g., `$eq: ..` `$startsWith: ..`, `$containsIn: [..]`) and list options (e.g., `offset`, `limit`, `order_bys`). These can be easily represented in JSON.

In essence, it offers a MongoDB-like filter syntax that is storage-agnostic, has built-in support for [sea-query](https://crates.io/crates/sea-query), and can be expressed either in JSON or Rust types.

**IMPORTANT** Use the same `rusqlite` "top" version from the [Cargo.toml](Cargo.toml) of this crate.

[Overview](#quick-overview) · [Conditional Operators](#conditional-operators) · [Running Examples](#running-examples) · [More Info](#more-info) · [Changelog](CHANGELOG.md)

## Quick Overview

```rs
/// This is the model entity, annotated with Fields.
#[derive(Debug, Clone, modql::field::Fields, FromRow, Serialize)]
pub struct Task {
    pub id: i64,
    pub project_id: i64,

    pub title: String,
    pub done: bool,
}

/// This is a Filter, with the modql::filter::OpVals... properties
#[derive(modql::filter::FilterNodes, Deserialize, Default, Debug)]
pub struct TaskFilter {
    project_id: Option<OpValsInt64>,
    title: Option<OpValsString>,
    done: Option<OpValsBool>,
}

// -- Parsing JSON representation to TaskFilter
// This condition requires all of these rules to match (AND).
let list_filter: TaskFilter = serde_json::from_value(json! ({
    "project_id": 123,
    "title": {"$startsWith": "Hello", "$contains": "World"} ,
}))?;

// -- modql ListOptions
let list_options: modql::filter::ListOptions =
    serde_json::from_value(json! ({
        "offset": 0,
        "limit": 2,
        "order_bys": "!title" // ! for descending
    }))?;

// -- Building a sea-query select query with those condition
// Convert the TaskFilter into sea-query condition
let cond: sea_query::Condition = filter.try_into()?;
let mut query = sea_query::Query::select();

// Select only the columns corresponding to the task type.
// This is determined by the modql::field::Fields annotation.
query.from(task_table).columns(Task::sea_column_refs());

// Add the condition from the filter
query.cond_where(cond);

// Apply the list options
list_options.apply_to_sea_query(&mut query);

// and execute query
let (sql, values) = query.build_sqlx(PostgresQueryBuilder);
let entities = sqlx::query_as_with::<_, E, _>(&sql, values)
    .fetch_all(db)
    .await?;
```

This crate is instrumental for JSON-RPC or other types of model APIs (e.g., the [joql pattern](https://joql.org)).

**IMPORTANT** v0.4.x is the current stable version of modql, featuring the `with-sea-query` feature set and decoupled `HasFields`. v0.5.x is currently in alpha and is being used to refine the metadata system.

[changelog](CHANGELOG.md)

## Conditional Operators

`OpVal[Type]` is a filter unit that allows the expression of an operator on a given value for a specified type.

The corresponding `OpVals[Type]`, with an "s", is typically used in filter properties, as it permits multiple operators for the same field.

The basic JSON representation of an `OpVal[Type]` follows the `{field_name: {$operator1: value1, $operator2: value2}}` format. For example:

```js
{
    "title": {"$startsWith": "Hello", "$contains": "World"}
}
```

This expresses the conditions that both "startsWith" and "contains" must be met.

The following tables show the list of possible operators for each type.

### String Operators

| Operator            | Meaning                                                                                                | Example                                                  |
| ------------------- | ------------------------------------------------------------------------------------------------------ | -------------------------------------------------------- |
| `$eq`               | Exact match with one value                                                                             | `{name: {"$eq": "Jon Doe"}}` same as `{name: "Jon Doe"}` |
| `$in`               | Exact match within a list of values (or)                                                               | `{name: {"$in": ["Alice", "Jon Doe"]}}`                  |
| `$not`              | Exclude any exact match                                                                                | `{name: {"$not": "Jon Doe"}}`                            |
| `$notIn`            | Exclude any exact within a list                                                                        | `{name: {"$notIn": ["Jon Doe"]}}`                        |
| `$contains`         | For string, does a contains                                                                            | `{name: {"$contains": "Doe"}}`                           |
| `$containsAny`      | For string, match if contained in any of the items                                                     | `{name: {"$containsAny": ["Doe", "Ali"]}}`               |
| `$containsAll`      | For string, match if all items are in the src                                                          | `{name: {"$containsAll": ["Hello", "World"]}}`           |
| `$notContains`      | Does not contain                                                                                       | `{name: {"$notContains": "Doe"}}`                        |
| `$notContainsAny`   | Does not contain any of the items (none is contained)                                                  | `{name: {"$notContainsAny": ["Doe", "Ali"]}}`            |
| `$startsWith`       | For string, does a startsWith                                                                          | `{name: {"$startsWith": "Jon"}}`                         |
| `$startsWithAny`    | For string, match if startsWith in any of items                                                        | `{name: {"$startsWithAny": ["Jon", "Al"]}}`              |
| `$notStartsWith`    | Does not start with                                                                                    | `{name: {"$notStartsWith": "Jon"}}`                      |
| `$notStartsWithAny` | Does not start with any of the items                                                                   | `{name: {"$notStartsWithAny": ["Jon", "Al"]}}`           |
| `$endsWith`         | For string, does an endsWith                                                                           | `{name: {"$endsWith": "Doe"}}`                           |
| `$endsWithAny`      | For string, does an endsWith (or)                                                                      | `{name: {"$endsWithAny": ["Doe", "ice"]}}`               |
| `$notEndsWith`      | Does not end with                                                                                      | `{name: {"$notEndsWith": "Doe"}}`                        |
| `$notEndsWithAny`   | Does not end with any of the items                                                                     | `{name: {"$notEndsWithAny": ["Doe", "ice"]}}`            |
| `$lt`               | Lesser Than                                                                                            | `{name: {"$lt": "C"}}`                                   |
| `$lte`              | Lesser Than or =                                                                                       | `{name: {"$lte": "C"}}`                                  |
| `$gt`               | Greater Than                                                                                           | `{name: {"$gt": "J"}}`                                   |
| `$gte`              | Greater Than or =                                                                                      | `{name: {"$gte": "J"}}`                                  |
| `$null`             | If the value is null                                                                                   | `{name: {"$null": true}}`                                |
| `$containsCi`       | For string, does a contains in a case-insensitive way                                                  | `{name: {"$containsCi": "doe"}}`                         |
| `$notContainsCi`    | Does not contain in a case-insensitive way                                                             | `{name: {"$notContainsCi": "doe"}}`                      |
| `$startsWithCi`     | For string, does a startsWith in a case-insensitive way                                                | `{name: {"$startsWithCi": "jon"}}`                       |
| `$notStartsWithCi`  | Does not start with in a case-insensitive way                                                          | `{name: {"$notStartsWithCi": "jon"}}`                    |
| `$endsWithCi`       | For string, does an endsWith in a case-insensitive way                                                 | `{name: {"$endsWithCi": "doe"}}`                         |
| `$notEndsWithCi`    | Does not end with in a case-insensitive way                                                            | `{name: {"$notEndsWithCi": "doe"}}`                      |
| `$ilike`            | For string, does a contains in a case-insensitive way. Needs `with-ilike` flag enabled in `Cargo.toml` | `{name: {"$ilike": "DoE"}}`                              |

### Number Operators

`OpValInt32`, `OpValInt64`, `OpValFloat64`

| Operator | Meaning                                  | Example                                  |
| -------- | ---------------------------------------- | ---------------------------------------- |
| `$eq`    | Exact match with one value               | `{age: {"$eq": 24}}` same as `{age: 24}` |
| `$in`    | Exact match within a list of values (or) | `{age: {"$in": [23, 24]}}`               |
| `$not`   | Exclude any exact match                  | `{age: {"$not": 24}}`                    |
| `$notIn` | Exclude any exact within a list          | `{age: {"$notIn": [24]}}`                |
| `$lt`    | Lesser Than                              | `{age: {"$lt": 30}}`                     |
| `$lte`   | Lesser Than or =                         | `{age: {"$lte": 30}}`                    |
| `$gt`    | Greater Than                             | `{age: {"$gt": 30}}`                     |
| `$gte`   | Greater Than or =                        | `{age: {"$gte": 30}}`                    |
| `$null`  | If the value is null                     | `{name: {"$null": true}}`                |

### Bool Operators

`OpValBool`

| Operator | Meaning                    | Example                                      |
| -------- | -------------------------- | -------------------------------------------- |
| `$eq`    | Exact match with one value | `{dev: {"$eq": true}}` same as `{dev: true}` |
| `$not`   | Exclude any exact match    | `{dev: {"$not": false}}`                     |
| `$null`  | If the value is null       | `{dev: {"$null": true}}`                     |

## Running Examples

The `examples/` folder contains runnable examples that go from plain `rusqlite` usage to `rusqlite` + `sea-query`. Each example declares the features it needs through the `[[example]] required-features` entries in [Cargo.toml](Cargo.toml), so the matching `--features` flag below is required.

| Example                         | What it shows                                                        | Features                       |
| ------------------------------- | -------------------------------------------------------------------- | ------------------------------ |
| `c01-rusqlite-query-select`     | Raw `SELECT` built from `Task::field_metas().sql_col_refs()`         | `with-rusqlite`                |
| `c01-rusqlite-join`             | Raw SQL `LEFT JOIN`, with a column mapped via `#[field(rel = "..")]` | `with-rusqlite`                |
| `c02-rusqlite-sea-query-select` | Select built with `sea-query` and bound with `build_rusqlite`        | `with-rusqlite,with-sea-query` |
| `c02-rusqlite-sea-query-join`   | Join built with `sea-query` and bound with `build_rusqlite`          | `with-rusqlite,with-sea-query` |

```sh
# From the repository root

# c01 - plain rusqlite
cargo run --example c01-rusqlite-query-select --features with-rusqlite
cargo run --example c01-rusqlite-join --features with-rusqlite

# c02 - rusqlite + sea-query
cargo run --example c02-rusqlite-sea-query-select --features with-rusqlite,with-sea-query
cargo run --example c02-rusqlite-sea-query-join --features with-rusqlite,with-sea-query
```

The examples run against an in-memory SQLite database (`Connection::open_in_memory()`), created and seeded at startup, so there is nothing to prepare beforehand. The `c03-sqlx-sea-query-join` example is currently disabled (`.off` file extension), since `sqlx` is out of scope for now.

## More Info

- `modql::filter` - Delivers a declarative structure that can be deserialized from JSON.
- `modql::field` - Provides a method get field information on a struct. The `with-sea-query` feature add `sea-query` compatible data structure from standard structs and derive.

## `#[derive(modql::field::Fields)]` provides the following

- `Task::field_names()` returns the property names of the struct. It can be overridden with the `#[field(name="another_name")]` property attribute.
- `Task::field_refs()` returns `FieldRef { name: &'static str, rel: Option<&'static str>}` for the properties. `rel` acts like the table name. It can be set as `#[modql(rel="some_table_name")]` at the struct level, or `#[field(rel="special_rel_name")]` at the field level.

When compiled with the `with-sea-query` feature, these additional functions are available on the struct:

- `Task::sea_column_refs() -> Vec<ColumnRef>`: Constructs `sea-query` select queries (with `rel` as the table, and `name` as the column name).
- `Task::sea_idens() -> Vec<DynIden>`: Constructs `sea-query` select queries, suited for simpler cases. (similar to `::field_names()` but returns the sea-query `DynIden`).
- `task.all_sea_fields().for_sea_insert() -> (Vec<DynIden>, Vec<SimpleExpr>)`: Used for `sea-query` inserts.
- `task.all_sea_fields().for_sea_update() -> impl Iterator<Item = (DynIden, SimpleExpr)>`: Used for `sea-query` updates.

Additionally, it offers:

- `task.not_none_fields()`: Operates similarly to the above, but only for fields where their `Option` is not `None`.

### Rust types

On the Rust side, this can be expressed like this:

```rs
pub type Result<T> = core::result::Result<T, Error>;
pub type Error = Box<dyn std::error::Error>; // For early dev.
use modql::filter::{FilterGroups, FilterNode, OpValString};

fn main() -> Result<()> {
    let filter_nodes: Vec<FilterNode> = vec![
        (
            "title",
            OpValString::ContainsAny(vec!["Hello".to_string(), "welcome".to_string()]),
        )
            .into(),
        ("done", true).into(),
    ];
    let filter_groups: FilterGroups = filter_nodes.into();

    println!("filter_groups:\n{filter_groups:#?}");

    Ok(())
}
```

A Model or Store layer can take the `filter_groups` and serialize them into their DSL (e.g., SQL for databases).

The Filter structure is as follows:

- `FilterGroups` is the top level and consists of multiple `FilterGroup` elements. `FilterGroup` elements are intended to be executed with an `OR` operation between them.
- Each `FilterGroup` contains a vector of `FilterNode` elements, which are intended to be executed with an `AND` operation.
- `FilterNode` contains a `rel` (not used yet), `name` which represents the property name from where the value originates, and a `Vec<OpVal>`, representing the Operator Value.
- `OpVal` is an enum for type-specific `OpVal[Type]` entities, such as `OpValString` that holds the specific operation for that type along with the associated pattern value.

---

[GitHub Repo](https://github.com/jeremychone/rust-modql)
