//! Regenerates the client oracle using only public, verified engine operations.

use std::{error::Error, path::PathBuf};

use openholdem_backend::engine::{
    chips::{
        BuyInBounds, ChangeTable, ChipConfig, ChipError, CirculatingCap, Denominations, Inventory,
        Payment, pay_numeric,
    },
    money::ChipAmount,
};
use serde_json::{Value, json};

fn inventory(value: &Inventory) -> Value {
    json!({"values": value.denominations().values().iter().map(u64::to_string).collect::<Vec<_>>(),
        "counts": value.counts(), "value": value.value().to_string()})
}

fn outcome(result: Result<Inventory, ChipError>) -> Value {
    match result {
        Ok(value) => json!({"ok": inventory(&value)}),
        Err(error) => json!({"error": format!("{error:?}")}),
    }
}

fn bounds(starting: u64) -> Result<BuyInBounds, ChipError> {
    Ok(BuyInBounds {
        small_blind: ChipAmount::new(1)?,
        big_blind: ChipAmount::new(2)?,
        minimum: ChipAmount::new(2)?,
        starting: ChipAmount::new(starting)?,
        maximum: ChipAmount::new(100_000)?,
    })
}

fn fixtures() -> Result<Value, Box<dyn Error>> {
    let cap = CirculatingCap::new(1_000_000)?;
    let mut changes = Vec::new();
    for values in [
        &[1, 3, 4][..],
        &[1, 2, 5, 7],
        &[1, 9_223_372_036_854_775_807],
    ] {
        let denominations = Denominations::new(values)?;
        let table = ChangeTable::custom(&denominations, CirculatingCap::new(100)?)?;
        for amount in [0, 1, 6, 11, 36, 100] {
            changes.push(json!({"values": values.iter().map(u64::to_string).collect::<Vec<_>>(),
                "cap": "100", "amount": amount.to_string(), "counts": table.counts(ChipAmount::new(amount)?)?}));
        }
    }
    let config = ChipConfig::automatic(bounds(2000)?, cap)?;
    let playable_config = ChipConfig::automatic(
        BuyInBounds {
            big_blind: ChipAmount::new(20)?,
            minimum: ChipAmount::new(20)?,
            ..bounds(2000)?
        },
        cap,
    )?;
    let playable = [20, 50, 1000, 2000, 10000, 100_000].into_iter().map(|buy_in| {
        Ok(json!({"buyIn": buy_in.to_string(), "result": outcome(playable_config.admit(ChipAmount::new(buy_in)?, ChipAmount::ZERO))}))
    }).collect::<Result<Vec<_>, ChipError>>()?;
    let mut admissions = Vec::new();
    for (buy_in, circulating) in [
        (2, 0),
        (19, 0),
        (20, 0),
        (2000, 0),
        (100_000, 900_000),
        (1, 0),
        (100_001, 0),
        (2, 999_999),
    ] {
        admissions.push(json!({"buyIn": buy_in.to_string(), "circulating": circulating.to_string(),
            "result": outcome(config.admit(ChipAmount::new(buy_in)?, ChipAmount::new(circulating)?))}));
    }
    let template = [(4, 3), (1, 0), (3, 0)];
    let custom = ChipConfig::custom(bounds(12)?, &template, cap)?;
    let mut custom_admissions = Vec::new();
    for buy_in in [11, 12, 13] {
        custom_admissions.push(json!({"buyIn": buy_in.to_string(),
            "result": outcome(custom.admit(ChipAmount::new(buy_in)?, ChipAmount::ZERO))}));
    }
    let denominations = Denominations::new(&[1, 3, 4])?;
    let table = ChangeTable::custom(&denominations, cap)?;
    let owned = Inventory::new(&denominations, &[0, 0, 3], cap)?;
    let mut payments = Vec::new();
    for (debit, selection) in [
        (2, None),
        (2, Some(vec![0, 0, 2])),
        (0, Some(vec![0, 0, 0])),
        (12, None),
        (13, None),
        (2, Some(vec![0, 1, 0])),
        (9, Some(vec![0, 0, 2])),
        (1, Some(vec![])),
    ] {
        let debit_amount = ChipAmount::new(debit)?;
        let payment = selection
            .as_ref()
            .map_or(Payment::Automatic(debit_amount), |counts| Payment::Manual {
                debit: debit_amount,
                counts,
            });
        let numeric = match pay_numeric(owned.value(), payment, cap) {
            Ok(value) => json!({"ok": value.to_string()}),
            Err(error) => json!({"error": format!("{error:?}")}),
        };
        payments.push(json!({"debit": debit.to_string(), "selection": selection,
            "physical": outcome(owned.pay(payment, &table)), "numeric": numeric}));
    }
    let transfers = transfer_fixtures()?;
    let amounts = [
        "0",
        "9223372036854775807",
        "9007199254740993",
        "9223372036854775808",
        "01",
        "-1",
        "+1",
        "1.0",
        "1e2",
        "",
        " 1",
    ]
    .map(|text| json!({"text": text, "valid": text.parse::<ChipAmount>().is_ok()}));
    let invalid_denominations = [vec![], vec![0, 1], vec![1, 1], vec![3, 4], vec![1, 2, 3, 4, 5, 6, 7, 8, 9]]
        .map(|values| json!({"values": values.iter().map(u64::to_string).collect::<Vec<_>>(), "valid": Denominations::new(&values).is_ok()}));
    Ok(
        json!({"changes": changes, "admissions": admissions, "playable": playable, "customAdmissions": custom_admissions,
        "payments": payments, "transfers": transfers, "amounts": amounts, "invalidDenominations": invalid_denominations,
        "maximumChange": {"values": ["1", "3", "4"], "cap": "1000000", "amount": "1000000", "counts": table.counts(ChipAmount::new(1_000_000)?)?}}),
    )
}

fn transfer_fixtures() -> Result<Vec<Value>, ChipError> {
    let mut transfers = Vec::new();
    for (values, counts, debit, selection) in [
        (&[1, 4, 6, 9, 20][..], &[0, 3, 0, 1, 0][..], 12, None),
        (&[1, 4, 6, 9, 20][..], &[0, 2, 2, 1, 0][..], 14, None),
        (
            &[1, 4, 6, 9, 20][..],
            &[7, 3, 0, 2, 0][..],
            12,
            Some(vec![0, 3, 0, 1, 0]),
        ),
        (&[1, 3, 4][..], &[7, 2, 3][..], 6, Some(vec![6, 0, 2])),
        (&[1, 3, 4][..], &[7, 2, 3][..], 0, Some(vec![3, 0, 1])),
        (&[1, 3, 4][..], &[0, 0, 3][..], 2, Some(vec![0, 0, 2])),
    ] {
        let denominations = Denominations::new(values)?;
        let transfer_cap = CirculatingCap::new(1000)?;
        let solver = ChangeTable::custom(&denominations, transfer_cap)?;
        let owned = Inventory::new(&denominations, counts, transfer_cap)?;
        let debit_amount = ChipAmount::new(debit)?;
        let payment = selection
            .as_ref()
            .map_or(Payment::Automatic(debit_amount), |counts| Payment::Manual {
                debit: debit_amount,
                counts,
            });
        transfers.push(
            json!({"values": values.iter().map(u64::to_string).collect::<Vec<_>>(),
            "counts": counts, "cap": "1000", "debit": debit.to_string(), "selection": selection,
            "result": outcome(owned.pay(payment, &solver))}),
        );
    }
    Ok(transfers)
}

fn main() -> Result<(), Box<dyn Error>> {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../frontend/src/utils/fixtures/chips.json");
    let bytes = format!("{}\n", serde_json::to_string_pretty(&fixtures()?)?);
    if std::env::args().any(|argument| argument == "--check") {
        if std::fs::read(&path)? != bytes.as_bytes() {
            return Err(std::io::Error::other(
                "chip fixture drift; regenerate with export_chip_fixtures",
            )
            .into());
        }
        println!("Chip fixture bytes match verified engine output");
    } else {
        std::fs::create_dir_all(
            path.parent()
                .ok_or_else(|| std::io::Error::other("fixture parent"))?,
        )?;
        std::fs::write(path, bytes)?;
    }
    Ok(())
}
