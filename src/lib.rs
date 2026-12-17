//  LIB.rs
//    by Lut99
//
//  Description:
//!   A simple logger for the [log](https://https://docs.rs/log/latest/log/) crate that aims to have a simple user mode and a comprehensive debug mode.
//!   
//!   
//!   # Installation
//!   To use this crate in your project, add the following lines to `[dependencies]` in your `Cargo.toml` file:
//!   ```toml
//!   humanlog = "0.3.0"
//!   log = "0.4"
//!   ```
//!   
//!   
//!   ## Documentation
//!   You can generate the Rustdocs by cloning the repository, and the running `cargo doc`:
//!   ```bash
//!   git clone https://github.com/Lut99/humanlog-rs && cd humanlog-rs
//!   cargo doc
//!   ```
//!   
//!   You can then open `target/doc/humanlog/index.html` in your favourite browser.
//!   
//!   
//!   # Usage
//!   The following will setup the logger to work with the default settings:
//!   ```rust
//!   use humanlog::{DebugMode, HumanLogger};
//!   use log::{debug, info};
//!   
//!   fn main() {
//!       // This will enable it to the verbose debugging mode
//!       if let Err(err) = HumanLogger::terminal(DebugMode::Debug).init() {
//!           eprintln!("WARNING: Failed to setup logger: {err} (no logging enabled for this session)");
//!       }
//!       info!("Successfully setup HumanLogger!");
//!       debug!("Time to crime...");
//!   }
//!   ```
//!   
//!   You can select between three modes by choosing different values of the `DebugMode`-enum:
//!   - `DebugMode::HumanFriendly`: Only shows `warn`- and `error`-level logging messages, suitable for command-line tools used by humans.
//!   - `DebugMode::Debug`: Shows `debug`-, `info`-, `warn`- and `error`-level logging messages, where each message is more like a log-line stating the time of logging, the module where it originated from, etc.
//!   - `DebugMode::Full`: The same as `DebugMode::Debug`, except that `trace`-level logging messages are also logged, and information given per message is even more precise.
//!   
//!   Typically, this crate is used in combination with command-line arguments to let the user switch between the various modes of logging. A common mode of usage is providing the user with the `HumanFriendly` mode by default, and providing them with flags `--debug` and `--trace` to enable those modes, respectively.
//!   ```rust
//!   // We use [clap](https://docs.rs/clap/latest/clap/) to parse command-line arguments
//!   // Enable the `derive` feature
//!   use clap::Parser;
//!   use humanlog::{DebugMode, HumanLogger};
//!   use log::{debug, info};
//!   
//!   /// Defines the command-line arguments for this executable.
//!   #[derive(Parser)]
//!   struct Arguments {
//!       /// Will change to `DebugMode::Debug`
//!       #[clap(long, global=true)]
//!       debug: bool,
//!       /// Will change to `DebugMode::Full`
//!       #[clap(long, global=true)]
//!       trace: bool,
//!   }
//!   
//!   fn main() {
//!       // Parse the arguments
//!       let args = Arguments::parse();
//!   
//!       // Enable the correct debugging mode based on the values
//!       if let Err(err) = HumanLogger::terminal(DebugMode::from_flags(args.debug, args.trace)).init() {
//!           eprintln!("WARNING: Failed to setup logger: {err} (no logging enabled for this session)");
//!       }
//!       info!("Successfully setup HumanLogger!");
//!       debug!("Time to crime...");
//!   }
//!   ```
//!   
//!   Another way might be to accept a `--verbose` option, where `0` is `HumanFriendly` (default), `1` is `Debug` and `2` is `Full`:
//!   ```rust
//!   // We use [clap](https://docs.rs/clap/latest/clap/) to parse command-line arguments
//!   // Enable the `derive` feature
//!   use clap::Parser;
//!   use humanlog::{DebugMode, HumanLogger};
//!   use log::{debug, info};
//!   
//!   /// Defines the command-line arguments for this executable.
//!   #[derive(Parser)]
//!   struct Arguments {
//!       /// Defines the level to parse.
//!       #[clap(short, long, default_value="0")]
//!       verbosity : u32,
//!   }
//!   
//!   fn main() {
//!       // Parse the arguments
//!       let args = Arguments::parse();
//!   
//!       // Enable the correct debugging mode based on the values
//!       if let Err(err) = HumanLogger::terminal(DebugMode::from_num(args.verbosity)).init() {
//!           eprintln!("WARNING: Failed to setup logger: {err} (no logging enabled for this session)");
//!       }
//!       info!("Successfully setup HumanLogger!");
//!       debug!("Time to crime...");
//!   }
//!   ```
//!   
//!   
//!   ## `LogWriter`s
//!   By default, the `HumanLogger` logs `error` and `warn` messages to stdout, and the rest to stderr. However, you can change this behaviour by defining one or more `LogWriter`s that define output channels for the logger.
//!   
//!   To create a `LogWriter`, use the `LogWriter::new()`-method. This takes in the output `Write`r to write to, a `ColourChoice` which determines if ANSI-colours are used, and a filter that is used to determine which log levels to send to this writer. Note that multiple writers can have the same log level, to log to multiple writers.
//!   
//!   For example, the following snippets will write everything to stdout:
//!   ```rust
//!   use humanlog::{ColorChoice, DebugMode, HumanLogger, LogWriter};
//!   use log::Level;
//!   
//!   // Will only ever write to stdout, regardless of the log type
//!   let logger: LogWriter = LogWriter::new(std::io::stdout(), ColorChoice::Auto, vec![ Level::Error, Level::Warn, Level::Info, Level::Debug, Level::Trace ], "stdout");
//!   if let Err(err) = HumanLogger::new(vec![ logger ], DebugMode::Debug).init() {
//!       eprintln!("WARNING: Failed to initialize logger: {err} (no logging enabled for this session)");
//!   }
//!   ```
//!   
//!   For more information, you can consult the [documentation](#documentation) or check some examples in the [`examples`](/examples) directory of this repository. For example, you can also filter out log messages from certain modules (or only allow those).
//!   
//!   
//!   ## Contribution
//!   Feel free to open up an [issue](https://github.com/Lut99/humanlog-rs/issues) or a [pull request](https://github.com/Lut99/humanlog-rs/pulls) if you encounter bugs, have any suggestions or feedback. I'll look at them as soon as I can.
//!   
//!   
//!   ## License
//!   This project is now licensed under Apache 2.0. You can find more information in the [`LICENSE`](/LICENSE) file.
//

use std::any::Any;
use std::io::{IsTerminal, Stderr, Stdin, Stdout, Write};
use std::ops::DerefMut as _;
use std::sync::Arc;

use console::{Style, style};
use jiff::ZonedDateTime;
use log::{Level, LevelFilter, Log, SetLoggerError};
use parking_lot::{Mutex, MutexGuard};


/***** HELPER MACROS *****/
/// Writes something to the given LogWriter.
macro_rules! log_write {
    ($enabled:ident, $writer:ident, $($t:tt)*) => {
        if let Err(err) = write!($writer.writer, $($t)*) {
            eprintln!("{}: Failed to write to writer '{}': {} (will not attempt again)", style("WARNING").yellow().bold(), $writer.label, err);
            *$enabled = false;
            continue;
        }
    };
}

/// Writes something to the given LogWriter but with a newline
macro_rules! log_writeln {
    ($enabled:ident, $writer:ident, $($t:tt)*) => {
        if let Err(err) = writeln!($writer.writer, $($t)*) {
            eprintln!("{}: Failed to write to writer '{}': {} (will not attempt again)", style("WARNING").yellow().bold(), $writer.label, err);
            *$enabled = false;
            continue;
        }
    };
}

/// Flushes a given list of log writers.
macro_rules! log_flush {
    ($writers:expr) => {
        for w in $writers {
            let mut lock: MutexGuard<(bool, InternalLogWriter)> = w.lock();
            let (enabled, writer): &mut (bool, InternalLogWriter) = lock.deref_mut();

            // Skip if not enabled
            if !*enabled {
                continue;
            }

            // Flush the writer (or at least, try to)
            if let Err(err) = writer.writer.flush() {
                eprintln!("{}: Failed to flush writer '{}': {} (will not attempt again)", style("WARNING").yellow().bold(), writer.label, err);
                *enabled = false;
                continue;
            }
        }
    };
}





/***** AUXILLARY *****/
/// Defines the mode to print the log messages in the HumanLogger.
///
/// Note that it applies both a change in _what_ is logged, as well as _how_ it is logged (i.e., the formatting changes too).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum DebugMode {
    /// No debugging, only warnings (`Level::Warn`) and errors (`Level::Error`).
    ///
    /// # Examples
    /// ```rust
    /// use humanlog::{DebugMode, HumanLogger};
    /// use log::{debug, error, info, trace, warn};
    ///
    /// // Setup the logger to write to the terminal with default settings and the prettiest (and least informative) debug mode
    /// if let Err(err) = HumanLogger::terminal(DebugMode::HumanFriendly).init() {
    ///     eprintln!("WARNING: Failed to initialize logger: {err} (no logging enabled for this session)");
    /// }
    ///
    /// error!("This is an error!");
    /// warn!("This is a warning!");
    /// info!("This is an info message!");
    /// debug!("This is a debug message!");
    /// trace!("This is a trace message!");
    /// ```
    ///
    /// This will show:
    /// ```bash
    /// ERROR: This is an error!
    /// WARNING: This is a warning!
    /// ```
    HumanFriendly,
    /// Debugs `Level::Info` and `Level::Debug` in addition to those of `DebugMode::HumanFriendly`.
    ///
    /// # Examples
    /// ```rust
    /// use humanlog::{DebugMode, HumanLogger};
    /// use log::{debug, error, info, trace, warn};
    ///
    /// // Setup the logger to write to the terminal with a server-level verbosity and formatting
    /// if let Err(err) = HumanLogger::terminal(DebugMode::Debug).init() {
    ///     eprintln!(
    ///         "WARNING: Failed to initialize logger: {err} (no logging enabled for this session)"
    ///     );
    /// }
    ///
    /// error!("This is an error!");
    /// warn!("This is a warning!");
    /// info!("This is an info message!");
    /// debug!("This is a debug message!");
    /// trace!("This is a trace message!");
    /// ```
    ///
    /// This will show:
    /// ```bash
    /// [2023-03-03T18:10:13Z ERROR debug] This is an error!
    /// [2023-03-03T18:10:13Z WARNING debug] This is a warning!
    /// [2023-03-03T18:10:13Z INFO debug] This is an info message!
    /// [2023-03-03T18:10:13Z DEBUG debug] This is a debug message!
    /// ```
    Debug,
    /// Debugs everything, which is everything `DebugLevel::Debug` does, plus `Level::Trace`.
    ///
    /// # Examples
    /// ```rust
    /// use humanlog::{DebugMode, HumanLogger};
    /// use log::{debug, error, info, trace, warn};
    ///
    /// // Setup the logger to write to the terminal with the most verbose and extensive mode available.
    /// if let Err(err) = HumanLogger::terminal(DebugMode::Full).init() {
    ///     eprintln!(
    ///         "WARNING: Failed to initialize logger: {err} (no logging enabled for this session)"
    ///     );
    /// }
    ///
    /// error!("This is an error!");
    /// warn!("This is a warning!");
    /// info!("This is an info message!");
    /// debug!("This is a debug message!");
    /// trace!("This is a trace message!");
    /// ```
    ///
    /// This will show:
    /// ```bash
    /// [2023-03-03T18:11:37.853292702+01:00 ERROR examples/full.rs:27 full] This is an error!
    /// [2023-03-03T18:11:37.853450438+01:00 WARNING examples/full.rs:28 full] This is a warning!
    /// [2023-03-03T18:11:37.853482929+01:00 INFO examples/full.rs:29 full] This is an info message!
    /// [2023-03-03T18:11:37.853495693+01:00 DEBUG examples/full.rs:30 full] This is a debug message!
    /// [2023-03-03T18:11:37.853507184+01:00 TRACE examples/full.rs:31 full] This is a trace message!
    /// ```
    Full,
}

// Constructors
impl DebugMode {
    /// Converts two flags (i.e., boolean values) to a suitable DebugMode.
    ///
    /// Assumes that `trace` outplays `debug`, i.e., if `trace` is true, then `debug` is ignored.
    ///
    /// # Arguments
    /// - `trace`: If true, will return `DebugMode::Full`.
    /// - `debug`: If `trace` is false and `debug` is true, will return `DebugMode::Debug`.
    ///
    /// # Returns
    /// A new `DebugMode` that matches the given boolean values, or else `DebugMode::HumanFriendly`.
    ///
    /// # Examples
    /// ```rust
    /// // We use [clap](https://docs.rs/clap/latest/clap/) to parse command-line arguments
    /// // Enable the `derive` feature
    /// use clap::Parser;
    /// use humanlog::{DebugMode, HumanLogger};
    /// use log::{debug, info};
    ///
    /// /// Defines the command-line arguments for this executable.
    /// #[derive(Parser)]
    /// struct Arguments {
    ///     /// Will change to `DebugMode::Debug`
    ///     #[clap(long, global = true)]
    ///     debug: bool,
    ///     /// Will change to `DebugMode::Full`
    ///     #[clap(long, global = true)]
    ///     trace: bool,
    /// }
    ///
    /// fn main() {
    ///     // Parse the arguments
    ///     let args = Arguments::parse();
    ///
    ///     // Enable the correct debugging mode based on the values
    ///     if let Err(err) =
    ///         HumanLogger::terminal(DebugMode::from_flags(args.debug, args.trace)).init()
    ///     {
    ///         eprintln!(
    ///             "WARNING: Failed to setup logger: {err} (no logging enabled for this session)"
    ///         );
    ///     }
    ///     info!("Successfully setup HumanLogger!");
    ///     debug!("Time to crime...");
    /// }
    /// ```
    #[inline]
    pub fn from_flags(trace: bool, debug: bool) -> Self {
        match (trace, debug) {
            (true, _) => Self::Full,
            (false, true) => Self::Debug,
            (false, false) => Self::HumanFriendly,
        }
    }

    /// Converts a numerical value to a suitable DebugMode.
    ///
    /// # Arguments
    /// - `num`: The numerical value to parse from.
    ///
    /// # Returns
    /// A new `DebugMode` matching the value. Specifically:
    /// - if `num == 0`, then `DebugMode::HumanFriendly` is returned.
    /// - if `num == 1`, then `DebugMode::Debug` is returned.
    /// - if `num >= 2`, then `DebugMode::Full` is returned.
    ///
    /// # Examples
    /// ```rust
    /// // We use [clap](https://docs.rs/clap/latest/clap/) to parse command-line arguments
    /// // Enable the `derive` feature
    /// use clap::Parser;
    /// use humanlog::{DebugMode, HumanLogger};
    /// use log::{debug, info};
    ///
    /// /// Defines the command-line arguments for this executable.
    /// #[derive(Parser)]
    /// struct Arguments {
    ///     /// Defines the level to parse.
    ///     #[clap(short, long, default_value = "0")]
    ///     verbosity: u32,
    /// }
    ///
    /// fn main() {
    ///     // Parse the arguments
    ///     let args = Arguments::parse();
    ///
    ///     // Enable the correct debugging mode based on the values
    ///     if let Err(err) = HumanLogger::terminal(DebugMode::from_num(args.verbosity)).init() {
    ///         eprintln!(
    ///             "WARNING: Failed to setup logger: {err} (no logging enabled for this session)"
    ///         );
    ///     }
    ///     info!("Successfully setup HumanLogger!");
    ///     debug!("Time to crime...");
    /// }
    /// ```
    #[inline]
    pub fn from_num(num: u32) -> Self {
        match num {
            0 => DebugMode::HumanFriendly,
            1 => DebugMode::Debug,
            _ => DebugMode::Full,
        }
    }
}



/// Enum that can be used to choose whether colour should be enabled in the HumanLogger's log messages.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum ColorChoice {
    /// ANSI colours are always written, regardless of what we write to.
    Yes,
    /// ANSI colours are never written, regardless of what we write to.
    No,
    /// ANSI colours are written depending on whether we are writing to a TTY (in which case we will), or some other output (in which case we won't).
    Auto,
}

// Colors
impl ColorChoice {
    /// Resolves this ColorChoice based on the given writer.
    ///
    /// # Arguments
    /// - `writer`: The writer to resolve the ColorChoice with.
    ///
    /// # Returns
    /// True if self was (`ColorChoice::Yes` || (`ColorChoice::Auto` && `writer` is TTY)), or else false.
    fn resolve(&self, writer: &(impl 'static + Write)) -> bool {
        match self {
            // Easy cases first
            ColorChoice::Yes => true,
            ColorChoice::No => false,

            // Then the hard one
            ColorChoice::Auto => {
                if (writer as &dyn Any).downcast_ref::<Stdin>().is_some() {
                    std::io::stdin().is_terminal()
                } else if (writer as &dyn Any).downcast_ref::<Stderr>().is_some() {
                    std::io::stderr().is_terminal()
                } else if (writer as &dyn Any).downcast_ref::<Stdout>().is_some() {
                    std::io::stdout().is_terminal()
                } else {
                    false
                }
            },
        }
    }
}



/// Defines a possible way to filter out modules.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum ModulePathFilter<'a> {
    /// Shows only module paths starting with this string.
    ///
    /// Note that allow lists are applied first, and then denylists are applied later.
    Allow(&'a str),
    /// Hides any module path starting with this string.
    ///
    /// Note that allow lists are applied first, and then denylists are applied later.
    Deny(&'a str),
}



/// Wrapper around a Write-capable type that filters the types of messages that are written to it.
///
/// This can be used to customize the output source of the HumanLogger.
///
/// # Examples
///
/// A logger that writes to stdout only, instead of mixed stdout/stderr (like usual).
/// ```rust
/// use humanlog::{ColorChoice, DebugMode, HumanLogger, LogWriter};
/// use log::{Level, debug, error, info};
///
/// let logger: LogWriter = LogWriter::new(
///     std::io::stdout(),
///     ColorChoice::Auto,
///     vec![Level::Error, Level::Warn, Level::Info, Level::Debug, Level::Trace],
///     "stdout",
/// );
/// if let Err(err) = HumanLogger::new(vec![logger], DebugMode::Debug).init() {
///     eprintln!(
///         "WARNING: Failed to initialize logger: {err} (no logging enabled for this session)"
///     );
/// }
/// ```
///
/// A logger that writes to a file instead of stdout/stderr.
/// ```rust
/// use std::fs::File;
///
/// use humanlog::{ColorChoice, DebugMode, HumanLogger, LogWriter};
/// use log::{Level, debug, error, info};
///
/// // Open a file
/// match File::create("output.log") {
///     Ok(handle) => {
///         // Use that to create a writer that receives everything
///         let logger: LogWriter = LogWriter::new(
///             handle,
///             ColorChoice::No,
///             vec![Level::Error, Level::Warn, Level::Info, Level::Debug, Level::Trace],
///             "file",
///         );
///         if let Err(err) = HumanLogger::new(vec![logger], DebugMode::Debug).init() {
///             eprintln!(
///                 "WARNING: Failed to initialize logger: {err} (no logging enabled for this \
///                  session)"
///             );
///         }
///     },
///
///     Err(err) => {
///         eprintln!(
///             "WARNING: Failed to initialize logger: Failed to create file 'output.log': {err} \
///              (no logging enabled for this session)"
///         );
///     },
/// }
/// ```
///
/// A logger that writes to a file _in addition to_ the standard stdout/stderr logging.
/// ```rust
/// use std::fs::File;
/// use humanlog::{ColorChoice, DebugMode, HumanLogger, LogWriter};
/// use log::{debug, info, error, Level};
///
/// // Open a file
/// match File::create("output.log") {
///     Ok(handle) => {
///         // Create three LogWriters: one per output stream
///         let stdout_logger: LogWriter = LogWriter::stdout();
///         let stderr_logger: LogWriter = LogWriter::stderr();
///         // Note the repeated levels; the logger will simply log to all LogWriters that want that particular level
///         let file_logger: LogWriter = LogWriter::new(handle, ColorChoice::No, vec![ Level::Error, Level::Warn, Level::Info, Level::Debug, Level::Trace ], "file");
///
///         // Finally, we put it all in one logger
///         if let Err(err) = HumanLogger::new(vec![ stdout_logger, stderr_logger, file_logger ], DebugMode::Debug).init() {
///             eprintln!("WARNING: Failed to initialize logger: {err} (no logging enabled for this session)");
///         }
///     },
///
///     Err(err) => {
///         eprintln!("WARNING: Failed to initialize logger: Failed to create file 'output.log': {err} (no logging enabled for this session)");
///     },
/// }
/// ```
pub struct LogWriter<'a> {
    /// The debug label of this writer.
    label:      String,
    /// The writer to write to.
    writer:     Box<dyn Send + Sync + Write>,
    /// Whether to write to this writer with ANSI.
    colour:     bool,
    /// The set of filters to allow.
    filter:     Vec<Level>,
    /// The set of module filters to allow/deny.
    modfilters: Vec<ModulePathFilter<'a>>,
}

// Constructors
impl<'a> LogWriter<'a> {
    /// Default constructor for the LogWriter that initializes it for stdout.
    ///
    /// By default, will use automatic colour selection and only logs trace, debug and info-messages.
    ///
    /// # Returns
    /// A new LogWriter instance that can be used to log to stdout.
    ///
    /// # Examples
    /// ```rust
    /// use humanlog::{DebugMode, HumanLogger, LogWriter};
    ///
    /// // Will emulate the default behaviour of writing `Level::Error` and `Level::Warn` to stderr, the rest to stdout.
    /// if let Err(err) = HumanLogger::new(vec![ LogWriter::stdout(), LogWriter::stderr() ], DebugMode::Debug).init() {
    ///     eprintln!("WARNING: Failed to initialize logger: {err} (no logging enabled for this session)");
    /// }
    /// ```
    #[inline]
    pub fn stdout() -> Self { Self::new(std::io::stdout(), ColorChoice::Auto, vec![Level::Trace, Level::Debug, Level::Info], "stdout") }

    /// Default constructor for the LogWriter that initializes it for stderr.
    ///
    /// By default, will use automatic colour selection and only logs warning and error message.
    ///
    /// # Returns
    /// A new LogWriter instance that can be used to log to stderr.
    ///
    /// # Examples
    /// ```rust
    /// use humanlog::{DebugMode, HumanLogger, LogWriter};
    ///
    /// // Will emulate the default behaviour of writing `Level::Error` and `Level::Warn` to stderr, the rest to stdout.
    /// if let Err(err) = HumanLogger::new(vec![ LogWriter::stdout(), LogWriter::stderr() ], DebugMode::Debug).init() {
    ///     eprintln!("WARNING: Failed to initialize logger: {err} (no logging enabled for this session)");
    /// }
    /// ```
    #[inline]
    pub fn stderr() -> Self { Self::new(std::io::stderr(), ColorChoice::Auto, vec![Level::Warn, Level::Error], "stderr") }

    /// Constructor for the LogWriter that wraps it around the given `Write`r.
    ///
    /// # Arguments
    /// - `writer`: The handle or other object that implement `Write` and we will write to.
    /// - `colour_choice`: Whether to enable ANSI colours for this file or not.
    /// - `filter`: The list of Levels that are only allowed to be written to this writer.
    /// - `label`: Some description of the writer for debugging purposes.
    ///
    /// # Returns
    /// A new LogWriter instance that wraps around the given `writer`.
    ///
    /// # Examples
    /// ```rust
    /// use humanlog::{ColorChoice, DebugMode, HumanLogger, LogWriter};
    /// use log::Level;
    ///
    /// // Will only ever write to stdout, regardless of the log type
    /// let logger: LogWriter = LogWriter::new(
    ///     std::io::stdout(),
    ///     ColorChoice::Auto,
    ///     vec![Level::Error, Level::Warn, Level::Info, Level::Debug, Level::Trace],
    ///     "stdout",
    /// );
    /// if let Err(err) = HumanLogger::new(vec![logger], DebugMode::Debug).init() {
    ///     eprintln!(
    ///         "WARNING: Failed to initialize logger: {err} (no logging enabled for this session)"
    ///     );
    /// }
    /// ```
    #[inline]
    pub fn new(writer: impl 'static + Send + Sync + Write, colour: ColorChoice, filter: impl Into<Vec<Level>>, label: impl Into<String>) -> Self {
        // Resolve the colour first
        let colour: bool = colour.resolve(&writer);

        // Return ourselves with that colour
        Self { label: label.into(), writer: Box::new(writer), colour, filter: filter.into(), modfilters: Vec::new() }
    }
}

// Factory methods
impl<'a> LogWriter<'a> {
    /// Adds a filter for module paths.
    ///
    /// This can be used to filter out other crates' log messages, for example.
    ///
    /// # Arguments
    /// - `filter`: The [`ModulePathFilter`] to add to this writer.
    ///
    /// # Returns
    /// Self for chaining.
    pub fn add_module_path_filter(&mut self, filter: ModulePathFilter<'a>) -> &mut Self {
        self.modfilters.push(filter);
        self
    }
}



/// An inner counterpart of LogWriter that does not carry level filter information anymore.
struct InternalLogWriter {
    /// The debug label of this writer.
    label: String,
    /// The writer to write to.
    writer: Box<dyn Send + Sync + Write>,
    /// Whether to write to this writer with ANSI.
    colour: bool,
    /// Any allow module filters to apply.
    allowmodpaths: Vec<String>,
    /// Any deny module filters to apply.
    denymodpaths: Vec<String>,
}

// Conversion
impl<'a> From<LogWriter<'a>> for InternalLogWriter {
    #[inline]
    fn from(value: LogWriter) -> Self {
        // Sort the module paths
        let mut allowmodpaths = Vec::new();
        let mut denymodpaths = Vec::new();
        for modpath in value.modfilters {
            match modpath {
                ModulePathFilter::Allow(a) => allowmodpaths.push(a.into()),
                ModulePathFilter::Deny(d) => denymodpaths.push(d.into()),
            }
        }

        // Build self
        Self { label: value.label, writer: value.writer, colour: value.colour, allowmodpaths, denymodpaths }
    }
}





/***** LIBRARY *****/
/// Defines a logger that has a pretty, user-friendly mode, and a comprehensive, dev-friendly  _debug_ mode.
pub struct HumanLogger {
    /// All writers that write `Level::Error`.
    error_writers: Vec<Arc<Mutex<(bool, InternalLogWriter)>>>,
    /// All writers that write `Level::Warn`.
    warn_writers:  Vec<Arc<Mutex<(bool, InternalLogWriter)>>>,
    /// All writers that write `Level::Info`.
    info_writers:  Vec<Arc<Mutex<(bool, InternalLogWriter)>>>,
    /// All writers that write `Level::Debug`.
    debug_writers: Vec<Arc<Mutex<(bool, InternalLogWriter)>>>,
    /// All writers that write `Level::Trace`.
    trace_writers: Vec<Arc<Mutex<(bool, InternalLogWriter)>>>,

    /// Which debug mode to log with.
    debug: DebugMode,
}

impl HumanLogger {
    /// Constructor for the HumanLogger that will log to the given set of `Write`rs.
    ///
    /// Don't forget to also install the Logger at some point using `HumanLogger::init()`.
    ///
    /// # Arguments
    /// - `writers`: A list of writers to write to. You can configure for each of them if they should add ANSI colours to their output or not, and which log levels need to be written to them.
    /// - `debug`: Whether to enable debug mode or not.
    ///
    /// # Returns
    /// A new HumanLogger instance that can then be installed in the `log`-crate.
    ///
    /// # Examples
    /// ```rust
    /// use humanlog::{DebugMode, HumanLogger, LogWriter};
    ///
    /// // Will emulate the default behaviour of writing `Level::Error` and `Level::Warn` to stderr, the rest to stdout.
    /// if let Err(err) = HumanLogger::new(vec![ LogWriter::stdout(), LogWriter::stderr() ], DebugMode::Debug).init() {
    ///     eprintln!("WARNING: Failed to initialize logger: {err} (no logging enabled for this session)");
    /// }
    /// ```
    pub fn new<'a>(writers: impl IntoIterator<Item = LogWriter<'a>>, debug: DebugMode) -> Self {
        // Sort the given writers into the given lists
        let mut error_writers: Vec<Arc<Mutex<(bool, InternalLogWriter)>>> = vec![];
        let mut warn_writers: Vec<Arc<Mutex<(bool, InternalLogWriter)>>> = vec![];
        let mut info_writers: Vec<Arc<Mutex<(bool, InternalLogWriter)>>> = vec![];
        let mut debug_writers: Vec<Arc<Mutex<(bool, InternalLogWriter)>>> = vec![];
        let mut trace_writers: Vec<Arc<Mutex<(bool, InternalLogWriter)>>> = vec![];
        for writer in writers.into_iter() {
            // Create the base arc
            let filters: Vec<Level> = writer.filter.clone();
            let writer: Arc<Mutex<(bool, InternalLogWriter)>> = Arc::new(Mutex::new((true, writer.into())));

            // Add it to any list it wants
            for filter in filters {
                match filter {
                    Level::Error => error_writers.push(writer.clone()),
                    Level::Warn => warn_writers.push(writer.clone()),
                    Level::Info => info_writers.push(writer.clone()),
                    Level::Debug => debug_writers.push(writer.clone()),
                    Level::Trace => trace_writers.push(writer.clone()),
                }
            }
        }

        // We can now store this
        Self { error_writers, warn_writers, info_writers, debug_writers, trace_writers, debug }
    }

    /// Default constructor for the HumanLogger that prepares it for logging to the terminal.
    ///
    /// Logs to both stdout and stderr (errors and warnings to the latter, the rest to the first), and uses automatic colour selection.
    ///
    /// For more customization options, use `HumanLogger::new()` with a list of `LogWriter`s.
    ///
    /// Don't forget to also install the Logger at some point using `HumanLogger::init()`.
    ///
    /// # Arguments
    /// - `mode`: The mode of debugging to use for this session. Decides both which `Level`s to apply, and how to format the resulting messages.
    ///
    /// # Returns
    /// A new HumanLogger that will log to stdout and stderr.
    ///
    /// # Examples
    /// ```rust
    /// use humanlog::{DebugMode, HumanLogger};
    ///
    /// // Will emulate the default behaviour of writing `Level::Error` and `Level::Warn` to stderr, the rest to stdout.
    /// if let Err(err) = HumanLogger::terminal(DebugMode::Debug).init() {
    ///     eprintln!("WARNING: Failed to initialize logger: {err} (no logging enabled for this session)");
    /// }
    /// ```
    #[inline]
    pub fn terminal(mode: DebugMode) -> Self { Self::new(vec![LogWriter::stdout(), LogWriter::stderr()], mode) }



    /// Initializes this logger as the `log`-crate's logger.
    ///
    /// # Errors
    /// Tihs function may error if we failed to setup the logger. This can happen if there already was one or any other reason that `log` crashes.
    ///
    /// # Examples
    /// ```rust
    /// use humanlog::{DebugMode, HumanLogger};
    ///
    /// // Let's create a logger
    /// let logger: HumanLogger = HumanLogger::terminal(DebugMode::HumanFriendly);
    ///
    /// // Enable it
    /// if let Err(err) = logger.init() {
    ///     eprintln!(
    ///         "WARNING: Failed to initialize logger: {err} (no logging enabled for this session)"
    ///     );
    /// }
    /// ```
    pub fn init(self) -> Result<(), SetLoggerError> {
        // Set the logger
        let debug = self.debug;
        log::set_boxed_logger(Box::new(self))?;

        // Set the maximum level based on the debug
        log::set_max_level(match debug {
            DebugMode::HumanFriendly => LevelFilter::Warn,
            DebugMode::Debug => LevelFilter::Debug,
            DebugMode::Full => LevelFilter::Trace,
        });

        // Done
        Ok(())
    }
}

impl Log for HumanLogger {
    fn enabled(&self, metadata: &log::Metadata) -> bool {
        // Match on the level of the message to get the list of writers to write to
        let writers: &[Arc<Mutex<(bool, InternalLogWriter)>>] = match metadata.level() {
            Level::Error => &self.error_writers,
            Level::Warn => &self.warn_writers,
            Level::Info => &self.info_writers,
            Level::Debug => &self.debug_writers,
            Level::Trace => &self.trace_writers,
        };

        // Search those writers for _any_ non-enabled one
        writers.iter().any(|w| w.lock().0)
    }

    fn log(&self, record: &log::Record) {
        // Match on the level of the message to get the list of writers to write to
        let writers: &[Arc<Mutex<(bool, InternalLogWriter)>>] = match record.level() {
            Level::Error => &self.error_writers,
            Level::Warn => &self.warn_writers,
            Level::Info => &self.info_writers,
            Level::Debug => &self.debug_writers,
            Level::Trace => &self.trace_writers,
        };

        // Write it to all writers who like this message
        'w: for w in writers {
            let mut lock: MutexGuard<(bool, InternalLogWriter)> = w.lock();
            let (enabled, writer): &mut (bool, InternalLogWriter) = lock.deref_mut();

            // Skip if the writer is no longer enabled (because of an error)
            if !*enabled {
                continue 'w;
            }

            // Check if we need to filter this out based on modpaths
            let to_filter = record.module_path().unwrap_or(record.target());
            for allow in &writer.allowmodpaths {
                if !to_filter.starts_with(allow) {
                    continue 'w;
                }
            }
            for deny in &writer.denymodpaths {
                if to_filter.starts_with(deny) {
                    continue 'w;
                }
            }

            // Write the time, if debug logging
            if self.debug == DebugMode::Debug {
                log_write!(
                    enabled,
                    writer,
                    "[{} ",
                    Style::new().force_styling(writer.colour).dim().apply_to(ZonedDateTime::now().strftime("%Y-%m-%dT%H:%M:%SZ"))
                );
            } else if self.debug == DebugMode::Full {
                log_write!(
                    enabled,
                    writer,
                    "[{} ",
                    Style::new().force_styling(writer.colour).dim().apply_to(ZonedDateTime::now().strftime("%Y-%m-%dT%H:%M:%S%:z"))
                );
            }
            // Write the verbosity level
            log_write!(enabled, writer, "{}", match record.level() {
                Level::Trace => Style::new().force_styling(writer.colour).bold().apply_to("TRACE"),
                Level::Debug => Style::new().force_styling(writer.colour).bold().blue().apply_to("DEBUG"),
                Level::Info => Style::new().force_styling(writer.colour).bold().green().apply_to("INFO"),
                Level::Warn => Style::new().force_styling(writer.colour).bold().yellow().apply_to("WARNING"),
                Level::Error => Style::new().force_styling(writer.colour).bold().red().apply_to("ERROR"),
            });
            // Write the module
            if self.debug == DebugMode::Debug {
                let target: &str = record.target();
                if let Some(module_path) = record.module_path() {
                    // We only add if they actually differ
                    if module_path != target {
                        log_write!(enabled, writer, " {}", Style::new().force_styling(writer.colour).dim().apply_to(module_path));
                    }
                }
                log_write!(enabled, writer, " {}]", Style::new().force_styling(writer.colour).bold().apply_to(target));
            } else if self.debug == DebugMode::Full {
                if let Some(file) = record.file() {
                    log_write!(
                        enabled,
                        writer,
                        " {}{}",
                        Style::new().force_styling(writer.colour).dim().apply_to(file),
                        if let Some(line) = record.line() {
                            format!("{}", Style::new().force_styling(writer.colour).dim().apply_to(format!(":{}", line)))
                        } else {
                            String::new()
                        },
                    );
                }
                log_write!(enabled, writer, " {}]", Style::new().force_styling(writer.colour).bold().apply_to(record.target()));
            }

            // Now write the message
            log_writeln!(enabled, writer, "{}{}", if self.debug == DebugMode::HumanFriendly { ": " } else { " " }, record.args());
        }
    }

    fn flush(&self) {
        // Flush all the writers if they are enabled
        log_flush!(&self.error_writers);
        log_flush!(&self.warn_writers);
        log_flush!(&self.info_writers);
        log_flush!(&self.debug_writers);
        log_flush!(&self.trace_writers);
    }
}
