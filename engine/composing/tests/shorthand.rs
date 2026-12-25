//! Production-lexicon integration tests for Sok-phah (速拍, `input_mode = "sh"`).

use composing::api::{Engine, Intent};
use lexicon::{CustomEntry, EngineHandle as LexiconHandle, LearnedEntry};
use phonetics::InputMode;
use protos::engine::AppConfig;

use crate::common::{
    commit_text, config, default_source_toggles, fetch_cells, production_lexicon_ready, Cell, Fetch,
};

fn sh_config(prefer_poj_output: bool) -> AppConfig {
    AppConfig {
        dictionary_sources: Some(default_source_toggles()),
        prefer_poj_output,
        ..config("sh")
    }
}

fn fetch_sh(raw: &str, prefer_poj_output: bool) -> Vec<Cell> {
    fetch_cells(&sh_config(prefer_poj_output), raw, Fetch::default())
}

fn has_hanji(cells: &[Cell], hanji: &str) -> bool {
    cells.iter().any(|c| c.0.as_deref() == Some(hanji))
}

#[test]
fn syllable_inventory_contains_sh_key() {
    if !production_lexicon_ready() {
        eprintln!("production artifacts absent — run `make dict`; skipping.");
        return;
    }
    let present = LexiconHandle::with_state(|state| {
        Ok(state
            .syllable_inventory
            .as_ref()
            .is_some_and(|inv| inv.contains_in(InputMode::Sh, "td5")))
    })
    .unwrap();
    assert!(present, "syllables.fst must contain sh:td5");
}

#[test]
fn continuous_sokphah_core_nasals_dialectals_and_boundaries() {
    if !production_lexicon_ready() {
        return;
    }
    for (raw, expected) in [
        ("tdgi", "台語"),
        ("td5gi2", "台語"),
        ("czh", "食"),
        (";m", "毋"),
        (";y", "黃"),
        (";gy", "用"),
        (";zu", "妖"),
        (";xi", "歪"),
    ] {
        let cells = fetch_sh(raw, false);
        assert!(
            has_hanji(&cells, expected),
            "{raw}: expected {expected}; got {cells:?}"
        );
    }

    // D1 Option A: `-nnh` primary `jh` plus short alias `j`.
    for raw in ["hoj", "hoj4", "hojh", "hojh4"] {
        let cells = fetch_sh(raw, false);
        assert!(
            has_hanji(&cells, "乎"),
            "{raw}: expected 乎 (honnh); got {cells:?}"
        );
    }
    let hoj5_cells = fetch_sh("hoj5", false);
    assert!(
        !has_hanji(&hoj5_cells, "乎"),
        "hoj5 must not surface honnh (乎); got {hoj5_cells:?}"
    );
    let hoj_cells = fetch_sh("hoj", false);
    assert!(
        hoj_cells
            .iter()
            .any(|c| c.1.contains("nn") && !c.1.contains("nnh")),
        "hoj should also surface -nn candidates alongside honnh; got {hoj_cells:?}"
    );
    let hxjhi_cells = fetch_sh("hxjhi", false);
    assert!(
        has_hanji(&hxjhi_cells, "歡喜"),
        "hxjhi should surface 歡喜; got {hxjhi_cells:?}"
    );

    // Explicit dialectal `<v>+r` resolves without panicking or dropping lookup.
    let er_cells = fetch_sh(";er", false);
    assert!(!er_cells.is_empty(), ";er should return candidates");

    // Explicit `-` and `--` boundaries are honored.
    let plain_split = fetch_sh("td5-gi2", false);
    assert!(
        has_hanji(&plain_split, "台語"),
        "td5-gi2 should keep 台語; got {plain_split:?}"
    );
    let khinsiann_split = fetch_sh("di--;ah", false);
    assert!(
        khinsiann_split
            .iter()
            .any(|c| c.1.contains("--") && c.0.as_deref() == Some("去啊")),
        "di--;ah should keep 去啊 with --; got {khinsiann_split:?}"
    );
}

#[test]
fn abbreviations_are_disabled_in_sokphah() {
    if !production_lexicon_ready() {
        return;
    }
    // `ss` is a valid TL abbreviation for 鎖匙 (`só-sî`), but Sok-phah disables abbrev lookup.
    let cells = fetch_sh("ss", false);
    assert!(
        !has_hanji(&cells, "鎖匙"),
        "ss must not match TL abbreviation 鎖匙 in Sok-phah; got {cells:?}"
    );
    let tl_cells = fetch_cells(&config("tl"), "ss", Fetch::default());
    assert!(
        has_hanji(&tl_cells, "鎖匙"),
        "control: tl ss still matches 鎖匙"
    );
}

#[test]
fn d7c_tl_vs_poj_output_and_d10_recasing() {
    if !production_lexicon_ready() {
        return;
    }
    let tl_czh = fetch_sh("czh", false);
    let poj_czh = fetch_sh("czh", true);
    assert!(
        tl_czh
            .iter()
            .any(|c| c.0.as_deref() == Some("食") && c.1 == "tsia̍h"),
        "TL output should render tsia̍h; got {tl_czh:?}"
    );
    assert!(
        poj_czh
            .iter()
            .any(|c| c.0.as_deref() == Some("食") && c.1 == "chia̍h"),
        "POJ output should render chia̍h; got {poj_czh:?}"
    );

    // D10 recasing: per-syllable and all-caps.
    assert!(fetch_sh("Czh", false).iter().any(|c| c.1 == "Tsia̍h"));
    assert!(fetch_sh("CZH", false).iter().any(|c| c.1 == "TSIA̍H"));
    assert!(fetch_sh("Td;xn", false).iter().any(|c| c.1 == "Tâi-uân"));
    assert!(fetch_sh("Td;Xn", false).iter().any(|c| c.1 == "Tâi-Uân"));
    assert!(fetch_sh("Td;Xn", true).iter().any(|c| c.1 == "Tâi-Oân"));
}

#[test]
fn zero_initial_disambiguation_and_custom_learned_rows() {
    if !production_lexicon_ready() {
        return;
    }
    let td_xn = fetch_sh("td;xn", false);
    assert!(
        has_hanji(&td_xn, "台灣"),
        "td;xn should surface 台灣; got {td_xn:?}"
    );
    let beh_u = fetch_sh("beh;u", false);
    assert!(
        beh_u
            .iter()
            .any(|c| c.1.contains("beh") && c.1.contains("ū")),
        "beh;u should parse as beh + u (zero-initial); got {beh_u:?}"
    );
    let behu = fetch_sh("behu", false);
    assert!(
        !behu.iter().any(|c| c.1 == "beh-ū"),
        "behu must not split into zero-initial beh-ū without `;`; got {behu:?}"
    );

    let custom_cells = fetch_cells(
        &sh_config(false),
        "td;xn",
        Fetch {
            custom: vec![CustomEntry {
                roman: "tâi-uân".into(),
                hanji: Some("自訂台灣".into()),
            }],
            ..Default::default()
        },
    );
    assert!(
        has_hanji(&custom_cells, "自訂台灣"),
        "custom tâi-uân should surface under sh td;xn; got {custom_cells:?}"
    );

    let learned_cells = fetch_cells(
        &sh_config(false),
        "td;xn",
        Fetch {
            learned: vec![LearnedEntry {
                canonical_tl: "tâi-uân".into(),
                hanji: "學過台灣".into(),
            }],
            ..Default::default()
        },
    );
    assert!(
        has_hanji(&learned_cells, "學過台灣"),
        "learned tâi-uân should surface under sh td;xn; got {learned_cells:?}"
    );
}

#[test]
fn packed_closed_finals_surface_expected_hanji() {
    if !production_lexicon_ready() {
        return;
    }
    for (raw, expected) in [
        ("ls5", "人"),
        ("kp2", "講"),
        (";s5", "紅"),
        (";l1", "𪜶"),
        ("kn1", "經"),
        ("kc1", "間"),
        ("kt1", "君"),
        ("td;xn", "台灣"),
    ] {
        let cells = fetch_sh(raw, false);
        assert!(
            has_hanji(&cells, expected),
            "{raw}: expected {expected}; got {cells:?}"
        );
    }
}

#[test]
fn d7a_raw_preedit_vs_d7b_design_x_commit_raw_and_punctuation() {
    if !production_lexicon_ready() {
        return;
    }
    let tl_cfg = sh_config(false);
    let poj_cfg = sh_config(true);

    for (raw, cfg, expected_commit) in [
        ("fik5", &tl_cfg, "phîk"),
        ("fik5", &poj_cfg, "phêk"),
        ("td5-fik5", &tl_cfg, "tâi-phîk"),
        ("hkr", &tl_cfg, "hkr"),
        ("hoj", &tl_cfg, "honn"),
        ("hoj4", &tl_cfg, "honnh"),
        ("hoj8", &tl_cfg, "ho\u{030d}nnh"),
        ("hojh", &tl_cfg, "honnh"),
        ("hojh4", &tl_cfg, "honnh"),
        ("hojh8", &tl_cfg, "ho\u{030d}nnh"),
        ("hxjhi", &poj_cfg, "hoa\u{207f}hi"),
        ("szjhb", &poj_cfg, "sia\u{207f}hoe"),
        ("HxjHi", &tl_cfg, "HuannHi"),
    ] {
        let mut engine = Engine::new();
        let start = engine.apply(Intent::Start { text: raw.into() }, cfg);
        assert_eq!(start.preedit.unwrap().display_text, raw, "D7a raw preedit");
        let commit = engine.apply(Intent::CommitRaw, cfg);
        assert_eq!(
            commit_text(&commit).as_deref(),
            Some(expected_commit),
            "D7b CommitRaw for {raw}"
        );
    }

    // OOV + punctuation commits decoded text followed by punctuation.
    let mut engine = Engine::new();
    let start = engine.apply(
        Intent::Start {
            text: "fik5".into(),
        },
        &tl_cfg,
    );
    assert_eq!(start.preedit.unwrap().display_text, "fik5");
    let finished = engine.apply(
        Intent::ConfirmCompositionThenInsert {
            candidate: None,
            text: ".".into(),
        },
        &tl_cfg,
    );
    assert_eq!(commit_text(&finished).as_deref(), Some("phîk."));
}

#[test]
fn custom_and_learned_rows_surface_under_sokphah() {
    if !production_lexicon_ready() {
        return;
    }
    let custom_cells = fetch_cells(
        &sh_config(false),
        "tdgi",
        Fetch {
            custom: vec![CustomEntry {
                roman: "tâi-gí".into(),
                hanji: Some("自訂台語".into()),
            }],
            ..Default::default()
        },
    );
    assert!(
        has_hanji(&custom_cells, "自訂台語"),
        "custom entry should surface under sh tdgi; got {custom_cells:?}"
    );

    let learned_cells = fetch_cells(
        &sh_config(false),
        "tdgi",
        Fetch {
            learned: vec![LearnedEntry {
                canonical_tl: "tâi-gí".into(),
                hanji: "學過台語".into(),
            }],
            ..Default::default()
        },
    );
    assert!(
        has_hanji(&learned_cells, "學過台語"),
        "learned entry should surface under sh tdgi; got {learned_cells:?}"
    );

    // D1 Option A: custom -nnh entries surface under both `j` and `jh` (toneless and toned).
    for query in ["hoj", "hojh", "hoj4", "hojh4"] {
        let nnh_custom = fetch_cells(
            &sh_config(false),
            query,
            Fetch {
                custom: vec![CustomEntry {
                    roman: "honnh".into(),
                    hanji: Some("呼呼自訂".into()),
                }],
                ..Default::default()
            },
        );
        assert!(
            has_hanji(&nnh_custom, "呼呼自訂"),
            "custom honnh should surface under sh {query}; got {nnh_custom:?}"
        );
    }
}
