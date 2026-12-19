//! Check the first district's reference register independently of Bevy.
use shadow_model_viewer::history::{M01_REGISTER, Placement, Register};
use std::{env, process::ExitCode};

fn main() -> Result<ExitCode, String> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    let [mode, review_date] = args.as_slice() else {
        return Err("Expected development|release YYYY-MM-DD".into());
    };
    if !matches!(mode.as_str(), "development" | "release") {
        return Err("Unknown screening mode".into());
    }
    let register = Register::parse(M01_REGISTER)?;
    let mut blocked = 0;
    for p in &register.profiles {
        let report = register.screen(&Placement {
            asset: &p.asset_id,
            variant: &p.variant_id,
            year: 1990,
            region: "DE-Harz",
            scenario: "CH01",
            review_date,
        });
        let permitted = if mode == "release" {
            report.release_ready()
        } else {
            report.development_allowed()
        };
        if !permitted {
            blocked += 1;
        }
        println!(
            "{} / {}   release blockers {:?}   warnings {:?}",
            p.asset_id, p.variant_id, report.blockers, report.warnings
        );
    }
    println!(
        "{} profiles, {blocked} blocked in {mode} mode",
        register.profiles.len()
    );
    Ok(if blocked == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}
