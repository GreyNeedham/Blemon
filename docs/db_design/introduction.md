# <span style="color:orange">Blemon</span> PostgreSQL Database
This document describes the <span style="color:orange">**Blemon**</span> database backend creation and set up.

<span style="color: lightgreen">Last Updated: Davey Ottino Oct. 3, 2026 12:54</span>

## SQLite
**SQLite** is a **Relational Database Management System** (RDBMS) that uses relational tables to store and manage data. It is lightweight and self-contained to the application, meaning you do not need to install an entire DBM.

## Defining the Database
What does it mean to define a database? Defining a database is the official term for creating tables, functions, procedures, etc. for a **schema**<span style="color: red">(1)</span>. 

Since we are using SQLite, the only part of the database that we are defining are the tables, indexes, and views. SQLite does not support schema creation, functions, and procedures.

You will be asked to run `cargo run` in the terminal. This will run the application and **migrate**<span style="color: red">(2)</span> the database to a binary file called `blemon.db`.

### <span style="color: red">(1)</span> What is a Schema?
A schema is the structure that defines how data is organized in a database. A schema is not the database itself as a database can contain more than one schema.

Think of it like this: There is a database called **parent_company**. **Parent_company** may own more than one company, but that does not mean that all owned companies are the same. These owned companies, or **child_companies**, have different structures that can overlap or conflict with each other. A schema separates those structures, allowing for individual structures within the same database.

### <span style="color: red">(2)</span> What is a Migration?
Migrations are used primarily for **version control** and **systematic changes**. SQLite does not have a dedicated migration framework and instead relies on the application or ORM to manage migrations. In this case, SQLx handles the migrations by doing the following:

1. When the initial database is first migrated, SQLx automatically creates a **migration history table** (`_sqlx_migrations`) in the database file.
2. SQLx then scans the local codebase for a `/migrations` folder for migration files. It will compare the migration files in the folder to the files recorded in the migration history table. SQLx then determines which files exist only in the codebase and not the migrations table.
   1. Note that migration file names are highly suggested to have either sequential numbering or a timestamp in them for better handling (i.e. `001_update_table.sql`, `002_delete_function.sql`, `20260921131700_add_procedure.sql`)
3. SQLx will wrap the migration in a **transaction** (syntax that allows multiple SQL statements to be executed as a single unit) and run the script. 
   1. If any part fails, the system will **rollback** (stops the transaction and reverts any changes made from the transaction), leaving the database unharmed.
   2. Upon a successful transaction, the SQLx will insert a new row into the migration history table with the filename, version number, and execution timestamp.
   3. Note that SQLx limits the `ALTER TABLE` functionality. `ALTER TABLE` only allows `RENAME TO`, `RENAME COLUMN`, `ADD COLUMN`, and `DROP COLUMN`.
4. SQLx then **commits** all changes and closes the connection.

## SQLx
 <span style="color:orange">**Blemon**</span> uses **SQLx** to connect to the SQLite database in Rust. SQLx is an pure-Rust, asynchronous-only toolkit and database driver (a component that allows the application to access a database). It is **not** an **Object-Relational Mapper**<span style="color: red">(3)</span> in that it abstracts or hides the database. In SQLx, you are directly writing the SQLx statements.

 ### <span style="color: red">(3)</span> What is ORM?
An Object-Relational Mapper (ORM) is a toolkit for code that allows you to interact with database tables as if they were native programming objects. When you don't use an ORM, you are interacting with database tables in native SQL. ORMs do a lot for the user, but at the cost of hiding what exactly it does.

## Connection
The connection to the database is represented by `pool` in the following code:
```go
let db_path = database_path()?;
let database = Database::open(&db_path).await?;

// Where database_path() is defined as the following function:
fn database_path() -> Result<String> {
  let dirs = ProjectDirs::from("", "", "blemon")
    .context("could not locate the OS data directory")?;

  let db_dir = dirs.data_dir();
  
  fs::create_dir_all(db_dir)
    .context("failed to create database directory")?;

  db_dir
    .join("blemon.db")
    .to_str()
    .map(str::to_string)
    .context("database path contains invalid UTF-8")
}

// Where Database::open refers to the following function:
pub struct Database{
  pub(crate) pool: SqlitePool,
}

impl Database {
  pub async fn open(database_url: &str) -> Result<Self> {
    let options = SqliteConnectOptions::new()
      .filename(database_url)
      .create_if_missing(true)
      .foreign_keys(true);

    let pool = SqlitePool::connect_with(options).await?;

    sqlx::migrate!("./migrations").run(&pool).await?;

    Ok(Self{ pool })
  }
}
```
### Pools
The first thing to understand is why the variable binding is called `pool`. A **pool**, in database, is short for **connection pool**. It is a cache of open, resuable database connections kept in memory that an application can share. But what does that mean?

Think of a database **connection** like a login page. Every time the application wants to access the database (i.e. run queries, fetch information, or call procedures), the application has to login to the database. A **connection pool** is the little "remember me" option that allows you to effectively bypass logging in, to a certain degree.

### `SqliteConnectOptions`
`SqliteConnectOptions` allows you to create a connection pool and **limit** how many connections are allowed at one time. In this case, limiting connections limits how many functions that **request** access to the database can be run by the application at any one time. The <span style="color:orange">**Blemon**</span> project currently limits the number of connections to **5**. Another request function would be put into a **queue** until a prior request is completed and the connection is freed.

#### `.filename()`
Manually specifies the filepath to the SQLite database file (`blemon.db`).

#### `.create_if_missing()`
Creates the `blemon.db` file if it does not exist.

#### `foreign_keys()`
Toggles foreign key functionality on.

### `migrate!`
`migrate!` is a SQLx **macro**. A macro is a lot like a function that is never visible to the coder. 

A macro requires the coder to pass code into it. This code is then put into a **pattern-matching system** that determines what code should replace the macro. 

I equate the macros **concept** to be very similar to how **C header files** work. In C, when you import a header file, the compiler, loosely speaking, injects the code within that header file wherever you are implementing it. This is why, if you have multiple files using the same header that are imported into one `main.c`, you must use `#define` and `#ifdef` to prevent the compiler from repeatedly injecting the same code into `main.c`. 

Granted! This is NOT the exact system that Rust uses for it's macros. Rust is much safer than C and does not run into repetition issues. However, I believe this is a good comparison for a top-level understanding of Rust macros.