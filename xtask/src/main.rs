mod task;

use std::env;
use std::process;

use task::Task;

const RESET: &str = "\x1b[0m";

fn paint_main(text: &str, r: u8, g: u8, b: u8, bold: bool) -> String {
    if bold {
        format!("\x1b[1;38;2;{r};{g};{b}m{text}{RESET}")
    } else {
        format!("\x1b[38;2;{r};{g};{b}m{text}{RESET}")
    }
}

fn parse_runs(arg: Option<&str>, default: usize) -> Result<usize, String> {
    match arg {
        None => Ok(default),
        Some(raw) => {
            let n = raw
                .parse::<usize>()
                .map_err(|_| format!("Invalid run count `{raw}`: expected a positive integer"))?;
            if n == 0 {
                Err("Run count must be at least 1".to_string())
            } else {
                Ok(n)
            }
        }
    }
}

fn print_usage() -> Result<(), String> {
    eprintln!("{}", paint_main("Usage:", 224, 175, 104, true));
    eprintln!("  cargo xtask asm <example_name|all> [runs]");
    eprintln!("  cargo xtask clock <example_name|all>");
    eprintln!("  cargo xtask cpu [watch] [interval=<ms>]");
    eprintln!("  cargo xtask test <filter|all>");
    eprintln!("  cargo xtask kani <package> [harness|solver] [solver] [export.json]");
    eprintln!("  cargo xtask fuzz <target> [dict=<path>] [time=<sec>] [runs=<n>]");
    eprintln!("  cargo xtask bench <filter|all>");
    eprintln!();
    eprintln!("{}", paint_main("Examples:", 125, 207, 255, true));
    eprintln!("  cargo xtask asm uq8 3");
    eprintln!("  cargo xtask clock all");
    eprintln!("  cargo xtask cpu");
    eprintln!("  cargo xtask cpu watch interval=500");
    eprintln!("  cargo xtask test uq8");
    eprintln!("  cargo xtask kani kyaaa uq8::verification::check_sat_add_and_sub");
    eprintln!("  cargo xtask kani math_proof cadical mproof.json");
    eprintln!("  cargo xtask fuzz uq8 dict=fuzz/text_num.dict time=15");
    eprintln!();
    eprintln!("{}", paint_main("Env:", 187, 154, 247, true));
    eprintln!("  KYAAA_CPU=<n>   Pin clock runs / mark pinned core in `cpu`");
    process::exit(1);
}

fn dispatch<I>(args: &mut I) -> Result<(), String>
where
    I: Iterator<Item = String>,
{
    let subcommand = args.next();
    let target = args.next();
    let extra = args.next();

    match subcommand.as_deref() {
        Some("asm") => {
            let runs = parse_runs(extra.as_deref(), 1)?;
            let cfg = Task::asm_config(runs);
            match target.as_deref() {
                Some("all") | None => Task::run_all_examples(&cfg),
                Some(example) => Task::run_example(example, &cfg),
            }
        }
        Some("clock") => {
            let cfg = Task::clock_config(1);
            match target.as_deref() {
                Some("all") | None => Task::run_all_examples(&cfg),
                Some(example) => Task::run_example(example, &cfg),
            }
        }
        Some("cpu") => {
            let mut watch = false;
            let mut interval: u64 = 1000;

            for arg in target.into_iter().chain(extra).chain(args) {
                match arg.as_str() {
                    "watch" | "--watch" => watch = true,
                    _ => {
                        let raw = arg
                            .strip_prefix("interval=")
                            .or_else(|| arg.strip_prefix("--interval="));
                        if let Some(val) = raw {
                            interval = val.parse::<u64>().map_err(|_| {
                                format!(
                                    "Invalid interval `{val}`: expected a positive integer (ms)"
                                )
                            })?;
                            if interval == 0 {
                                return Err("Interval must be at least 1 ms".to_string());
                            }
                        } else {
                            return Err(format!("Unknown cpu argument `{arg}`"));
                        }
                    }
                }
            }

            if watch {
                Task::watch_cpu_profile(interval)
            } else {
                Task::show_cpu_profile()
            }
        }
        Some("test") => Task::run_test(target.as_deref().unwrap_or("all")),
        Some("kani") => {
            let Some(package) = target.as_deref() else {
                return print_usage();
            };
            let arg2 = extra.as_deref();
            let arg3 = args.next();
            let arg4 = args.next();

            let (harness, solver, export_json) = match arg2 {
                Some("cadical" | "kissat" | "minisat" | "z3" | "cvc5") => {
                    (None, arg2.unwrap_or("cadical"), arg3.as_deref())
                }
                Some(h) => (
                    Some(h),
                    arg3.as_deref().unwrap_or("cadical"),
                    arg4.as_deref(),
                ),
                None => (None, "cadical", None),
            };

            Task::run_kani(package, harness, solver, export_json)
        }
        Some("bench") => Task::run_bench(target.as_deref().unwrap_or("all")),
        Some("fuzz") => {
            let Some(fuzz_target) = target.as_deref() else {
                return print_usage();
            };

            let mut dict: Option<String> = None;
            let mut max_total_time: usize = 0;
            let mut runs: Option<usize> = None;

            for arg in extra.into_iter().chain(args) {
                if let Some(val) = arg.strip_prefix("dict=") {
                    dict = Some(val.to_string());
                } else if let Some(val) = arg
                    .strip_prefix("time=")
                    .or_else(|| arg.strip_prefix("max_total_time="))
                {
                    max_total_time = val.parse::<usize>().map_err(|_| {
                        format!("Invalid fuzz time `{val}`: expected a non-negative integer")
                    })?;
                } else if let Some(val) = arg.strip_prefix("runs=") {
                    let n = val.parse::<usize>().map_err(|_| {
                        format!("Invalid fuzz runs `{val}`: expected a positive integer")
                    })?;
                    if n == 0 {
                        return Err("Fuzz runs must be at least 1".to_string());
                    }
                    runs = Some(n);
                } else if let Ok(sec) = arg.parse::<usize>() {
                    max_total_time = sec;
                } else {
                    return Err(format!("Unknown fuzz argument `{arg}`"));
                }
            }

            Task::run_fuzz(fuzz_target, dict.as_deref(), max_total_time, runs)
        }
        _ => print_usage(),
    }
}

fn main() {
    let mut args = env::args().skip(1);

    if let Err(err) = dispatch(&mut args) {
        eprintln!(
            "{} {}",
            paint_main("Error:", 247, 118, 142, true),
            paint_main(&err, 247, 118, 142, false)
        );
        process::exit(1);
    }
}
