//! Spec 120 worker C: offline identity tests for the curated Plutonia Revisited
//! Community Project, 1x1, Community Chest 3, Unholy Realms, Congestion 1024,
//! Jenesis and Epic 2 recipes.
//!
//! Every expected byte count and SHA-256 here came from the archives inspected
//! in `docs/research/reference-120-c.md`. The tests only read the embedded
//! catalog and never touch the network (`AGENTS.md`).

use ddl_core::catalog::{
    Catalog, Complevel, ComplevelAlias, Game, PackageKind, PortFamily, Recipe, Role,
    VerificationStatus,
};

const ASSIGNED: [&str; 7] = [
    "1x1",
    "community-chest-3",
    "congestion-1024",
    "epic-2",
    "jenesis",
    "plutonia-revisited-community-project",
    "unholy-realms",
];

fn resolved(alias: ComplevelAlias, game: Game) -> u8 {
    match alias {
        ComplevelAlias::Vanilla => game.vanilla_complevel(),
        ComplevelAlias::Boom => 9,
        ComplevelAlias::Mbf => 11,
        ComplevelAlias::Mbf21 => 21,
    }
}

fn recipe<'a>(catalog: &'a Catalog, id: &str) -> &'a Recipe {
    catalog
        .recipe(id)
        .unwrap_or_else(|| panic!("{id} must be embedded"))
}

struct ExpectedMember {
    id: &'static str,
    path: &'static str,
    size: u64,
    sha256: &'static str,
    keep: bool,
}

struct Expected {
    id: &'static str,
    package_size: u64,
    package_sha256: &'static str,
    idgames_path: &'static str,
    urls: [&'static str; 3],
    members: Vec<ExpectedMember>,
    game: Game,
    family: PortFamily,
    alias: ComplevelAlias,
    resolved_complevel: u8,
    tags: &'static [&'static str],
    cacowards_year: &'static str,
    release_date: (u16, u8, u8),
    pistol_start: Option<bool>,
    evidence_term: &'static str,
}

fn assigned() -> Vec<Expected> {
    vec![
        Expected {
            id: "plutonia-revisited-community-project",
            package_size: 5_180_022,
            package_sha256: "f4c836d17edf5842ae22bb52a92649b31cd102b92b0640845150d2dd528bce6f",
            idgames_path: "levels/doom2/Ports/megawads/prcp.zip",
            urls: [
                "https://www.gamers.org/pub/idgames/levels/doom2/Ports/megawads/prcp.zip",
                "https://mirrors.lug.mtu.edu/idgames/levels/doom2/Ports/megawads/prcp.zip",
                "https://ftp.fu-berlin.de/pc/games/idgames/levels/doom2/Ports/megawads/prcp.zip",
            ],
            members: vec![
                ExpectedMember {
                    id: "maps",
                    path: "PRCP.wad",
                    size: 15_409_097,
                    sha256: "42225da303861573cf70752be6e3f374e5fcb09a084763cbb40b95705a0e523b",
                    keep: false,
                },
                ExpectedMember {
                    id: "credits",
                    path: "PRCP.txt",
                    size: 2_041,
                    sha256: "e92c192f78ead663178dec70daef992d5dd251f8ddc3ecd5b6f8a76b69cd0c8c",
                    keep: true,
                },
                ExpectedMember {
                    id: "manual",
                    path: "PRCPINFO.txt",
                    size: 50_103,
                    sha256: "27fd3e0c1176b3fd2980135c71dc1a8498092f858b1f46736213860f2f1a5e01",
                    keep: true,
                },
            ],
            game: Game::Plutonia,
            family: PortFamily::Vanilla,
            alias: ComplevelAlias::Vanilla,
            resolved_complevel: 4,
            tags: &["cacowards", "classics", "community-projects", "megawad"],
            cacowards_year: "cacowards/2011",
            release_date: (2011, 4, 19),
            pistol_start: None,
            evidence_term: "dehacked",
        },
        Expected {
            id: "1x1",
            package_size: 45_414_309,
            package_sha256: "2c26583c8de1d0e699dbc2764f381456c2abd0d74a1bc138ad67c38d3616ff0f",
            idgames_path: "levels/doom2/Ports/megawads/1x1.zip",
            urls: [
                "https://www.gamers.org/pub/idgames/levels/doom2/Ports/megawads/1x1.zip",
                "https://mirrors.lug.mtu.edu/idgames/levels/doom2/Ports/megawads/1x1.zip",
                "https://ftp.fu-berlin.de/pc/games/idgames/levels/doom2/Ports/megawads/1x1.zip",
            ],
            members: vec![
                ExpectedMember {
                    id: "maps",
                    path: "1x1.wad",
                    size: 108_047_266,
                    sha256: "7b8c4b72f9815971ed35a7a6c6c9f7784a718d2e654b59d7c8639f1a329a1305",
                    keep: false,
                },
                ExpectedMember {
                    id: "credits",
                    path: "1x1.txt",
                    size: 4_069,
                    sha256: "6dbf001576a63e4fa4bcdc727b6425ff7e4f0b5efe7a5d6a504ea7bca43d0530",
                    keep: true,
                },
                ExpectedMember {
                    id: "guide",
                    path: "1x1_extra_info.txt",
                    size: 42_635,
                    sha256: "13f4a9228c60bb7a381b7a9abbd261c311df8b732ecc9ff0ea0a0e92303f2505",
                    keep: true,
                },
            ],
            game: Game::Doom2,
            family: PortFamily::Mbf21,
            alias: ComplevelAlias::Mbf21,
            resolved_complevel: 21,
            tags: &["cacowards", "challenging", "community-projects", "gimmick"],
            cacowards_year: "cacowards/2023",
            release_date: (2023, 9, 24),
            pistol_start: Some(true),
            evidence_term: "umapinfo",
        },
        Expected {
            id: "community-chest-3",
            package_size: 12_386_203,
            package_sha256: "d23c6ad4a59e48e89b914510d783e767bc1fd92f74d85bd2b0aad0769faaedb1",
            idgames_path: "levels/doom2/Ports/megawads/cchest3.zip",
            urls: [
                "https://www.gamers.org/pub/idgames/levels/doom2/Ports/megawads/cchest3.zip",
                "https://mirrors.lug.mtu.edu/idgames/levels/doom2/Ports/megawads/cchest3.zip",
                "https://ftp.fu-berlin.de/pc/games/idgames/levels/doom2/Ports/megawads/cchest3.zip",
            ],
            members: vec![
                ExpectedMember {
                    id: "maps",
                    path: "cchest3.wad",
                    size: 42_056_792,
                    sha256: "9d1791ed52424a7ae6f7979cf437cf4e9d5c0d5df37d24569bf378c9ff4c136b",
                    keep: false,
                },
                ExpectedMember {
                    id: "credits",
                    path: "cchest3.txt",
                    size: 13_501,
                    sha256: "3c8d490a6547e4eac238db3e6f301d87aea7595ac995ffd162846f032c71925d",
                    keep: true,
                },
                ExpectedMember {
                    id: "changelog",
                    path: "changes.txt",
                    size: 1_570,
                    sha256: "b1f84ba87b7872fac2ad0fc4b8895fdfb38a17d05cc33767df8c2d98cb5b9bbc",
                    keep: true,
                },
            ],
            game: Game::Doom2,
            family: PortFamily::Boom,
            alias: ComplevelAlias::Boom,
            resolved_complevel: 9,
            tags: &["cacowards", "classics", "community-projects", "megawad"],
            cacowards_year: "cacowards/2007",
            release_date: (2007, 11, 22),
            pistol_start: None,
            evidence_term: "dehacked",
        },
        Expected {
            id: "unholy-realms",
            package_size: 9_292_587,
            package_sha256: "44db4e81a785031cbad4b32531debf9e51847515ff8a1103592dc6f87b93b117",
            idgames_path: "levels/doom2/megawads/ur.zip",
            urls: [
                "https://www.gamers.org/pub/idgames/levels/doom2/megawads/ur.zip",
                "https://mirrors.lug.mtu.edu/idgames/levels/doom2/megawads/ur.zip",
                "https://ftp.fu-berlin.de/pc/games/idgames/levels/doom2/megawads/ur.zip",
            ],
            members: vec![
                ExpectedMember {
                    id: "maps",
                    path: "ur_final.wad",
                    size: 29_236_097,
                    sha256: "a1fdde9c087b700f24ed6f7911ef910ce09eb748ac21aaf75c5e962f42c368ed",
                    keep: false,
                },
                ExpectedMember {
                    id: "credits",
                    path: "ur.txt",
                    size: 2_869,
                    sha256: "e1512543fe9b8adc25682c3e513f4b7cd426a216ddcdcde5eeb482f449ab8f03",
                    keep: true,
                },
                ExpectedMember {
                    id: "manual",
                    path: "urinfo.txt",
                    size: 19_921,
                    sha256: "61ebb325400a08f57905548bd9da98a9ff9493e34335ffbfc2cbee955aa9013f",
                    keep: true,
                },
                ExpectedMember {
                    id: "texture-credits",
                    path: "cc4-tex.txt",
                    size: 1_092,
                    sha256: "343865bb496efa59adac928ff313572e58c7e732c777c80ec1be16ebd2242b42",
                    keep: true,
                },
            ],
            game: Game::Doom2,
            family: PortFamily::LimitRemoving,
            alias: ComplevelAlias::Vanilla,
            resolved_complevel: 2,
            tags: &["cacowards", "challenging", "classics", "megawad"],
            cacowards_year: "cacowards/2013",
            release_date: (2013, 11, 16),
            pistol_start: None,
            evidence_term: "complevel",
        },
        Expected {
            id: "congestion-1024",
            package_size: 3_757_369,
            package_sha256: "20a96780cf6162036170aa82a3c3513e13e0747516d5bb5b320b7b821d856765",
            idgames_path: "levels/doom2/Ports/megawads/1024.zip",
            urls: [
                "https://www.gamers.org/pub/idgames/levels/doom2/Ports/megawads/1024.zip",
                "https://mirrors.lug.mtu.edu/idgames/levels/doom2/Ports/megawads/1024.zip",
                "https://ftp.fu-berlin.de/pc/games/idgames/levels/doom2/Ports/megawads/1024.zip",
            ],
            members: vec![
                ExpectedMember {
                    id: "maps",
                    path: "1024.WAD",
                    size: 11_469_954,
                    sha256: "6d3cd2475642fa483830722c5657b39d58962594d96e4cce3e6aa60a6fc22a35",
                    keep: false,
                },
                ExpectedMember {
                    id: "credits",
                    path: "1024.txt",
                    size: 15_121,
                    sha256: "e9a6fa20b87ca30c23b8904de3e419fe7e3c10b5c00b1b738cf32ce1a947e951",
                    keep: true,
                },
            ],
            game: Game::Doom2,
            family: PortFamily::LimitRemoving,
            alias: ComplevelAlias::Vanilla,
            resolved_complevel: 2,
            tags: &[
                "cacowards",
                "classics",
                "community-projects",
                "gimmick",
                "megawad",
            ],
            cacowards_year: "cacowards/2005",
            release_date: (2005, 11, 25),
            pistol_start: Some(true),
            evidence_term: "complevel",
        },
        Expected {
            id: "jenesis",
            package_size: 6_665_129,
            package_sha256: "8ab8f60fc3a92bdd7d819932abfe9eacb8e3bdbe0cf2dfc38ce70fe6fa0a26c0",
            idgames_path: "levels/doom2/Ports/megawads/jenesis.zip",
            urls: [
                "https://www.gamers.org/pub/idgames/levels/doom2/Ports/megawads/jenesis.zip",
                "https://mirrors.lug.mtu.edu/idgames/levels/doom2/Ports/megawads/jenesis.zip",
                "https://ftp.fu-berlin.de/pc/games/idgames/levels/doom2/Ports/megawads/jenesis.zip",
            ],
            members: vec![
                ExpectedMember {
                    id: "maps",
                    path: "jenesis.wad",
                    size: 21_026_425,
                    sha256: "0d7d8705515aa7316ee7d8b09dfb93cad2b2607564b0bf03ef3fb6dfe7d89620",
                    keep: false,
                },
                ExpectedMember {
                    id: "credits",
                    path: "jenesis.txt",
                    size: 18_476,
                    sha256: "4b06ca94cdec6b66a78725683923e93a2c18395a832fa452f27ef8e3a5e7bf94",
                    keep: true,
                },
            ],
            game: Game::Doom2,
            family: PortFamily::Boom,
            alias: ComplevelAlias::Boom,
            resolved_complevel: 9,
            tags: &["cacowards", "classics", "megawad"],
            cacowards_year: "cacowards/2011",
            release_date: (2011, 11, 28),
            pistol_start: None,
            evidence_term: "dehacked",
        },
        Expected {
            id: "epic-2",
            package_size: 17_293_561,
            package_sha256: "678c6dc804687f1bd68f82b739ed75ae3fde0c867be4abbf3311908ee945de4c",
            idgames_path: "levels/doom2/megawads/epic2.zip",
            urls: [
                "https://www.gamers.org/pub/idgames/levels/doom2/megawads/epic2.zip",
                "https://mirrors.lug.mtu.edu/idgames/levels/doom2/megawads/epic2.zip",
                "https://ftp.fu-berlin.de/pc/games/idgames/levels/doom2/megawads/epic2.zip",
            ],
            members: vec![
                ExpectedMember {
                    id: "maps",
                    path: "epic2.wad",
                    size: 37_243_712,
                    sha256: "d0a0b34fb6f718f381a77b883bdf248395eea1c9291f59b498431488f159f35a",
                    keep: false,
                },
                ExpectedMember {
                    id: "credits",
                    path: "epic2.txt",
                    size: 4_413,
                    sha256: "c7fd2e4c07cb2ead8ccc0c2ee01c9c5eeccf57b48193dd891c77eea16fd9335a",
                    keep: true,
                },
            ],
            game: Game::Doom2,
            family: PortFamily::Vanilla,
            alias: ComplevelAlias::Vanilla,
            resolved_complevel: 2,
            tags: &["cacowards", "classics", "megawad"],
            cacowards_year: "cacowards/2010",
            release_date: (2010, 11, 25),
            pistol_start: None,
            evidence_term: "dehacked",
        },
    ]
}

/// A1 for this worker: the seven assigned recipes load from the embedded
/// catalog with no skipped entry and no duplicate id.
#[test]
fn assigned_recipes_embed_without_skips() {
    let catalog = Catalog::embedded();
    assert!(
        catalog.skipped.is_empty(),
        "the shipped catalog must be clean: {:?}",
        catalog.skipped
    );

    for id in ASSIGNED {
        let matches = catalog
            .recipes
            .iter()
            .filter(|held| held.recipe.id == id)
            .count();
        assert_eq!(matches, 1, "{id} must appear exactly once");
    }
}

/// R2: package and member identities are frozen from the inspected bytes.
#[test]
fn assigned_packages_and_members_keep_their_inspected_bytes() {
    let catalog = Catalog::embedded();
    for expected in assigned() {
        let recipe = recipe(&catalog, expected.id);
        assert_eq!(recipe.packages.len(), 1, "{}", expected.id);
        let package = &recipe.packages[0];
        assert_eq!(package.id, "free");
        assert_eq!(package.kind, PackageKind::Zip);
        assert_eq!(package.size, expected.package_size, "{}", expected.id);
        assert_eq!(package.sha256, expected.package_sha256, "{}", expected.id);
        assert_eq!(
            package.idgames_path.as_deref(),
            Some(expected.idgames_path),
            "{}",
            expected.id
        );
        assert_eq!(
            package.urls.iter().map(String::as_str).collect::<Vec<_>>(),
            expected.urls,
            "{} mirrors",
            expected.id
        );
        assert_eq!(
            package.members.len(),
            expected.members.len(),
            "{}",
            expected.id
        );
        for (got, want) in package.members.iter().zip(expected.members.iter()) {
            assert_eq!(got.id, want.id, "{}", expected.id);
            assert_eq!(got.path, want.path, "{}", expected.id);
            assert_eq!(got.size, want.size, "{}", expected.id);
            assert_eq!(got.sha256, want.sha256, "{}", expected.id);
            assert_eq!(got.keep, want.keep, "{}", expected.id);
        }
        assert!(
            package.members.iter().all(|member| !member
                .path
                .to_ascii_lowercase()
                .ends_with(".deh")
                && !member.path.to_ascii_lowercase().ends_with(".bex")),
            "{} loads DEHACKED only from the WAD's embedded lump",
            expected.id
        );
    }
}

/// R2: base game and complevel come from the release text and lumps, not the
/// /idgames directory. Plutonia Revisited is Plutonia, not Doom II.
#[test]
fn assigned_recipes_pin_base_game_and_complevel() {
    let catalog = Catalog::embedded();
    for expected in assigned() {
        let recipe = recipe(&catalog, expected.id);
        assert_eq!(recipe.base_game.game, expected.game, "{}", expected.id);
        assert!(
            recipe.base_game.variants.is_empty(),
            "{} targets any variant of its game",
            expected.id
        );
        assert_eq!(
            recipe.compatibility.family, expected.family,
            "{}",
            expected.id
        );
        assert_eq!(
            recipe.compatibility.complevel,
            Complevel::Alias(expected.alias),
            "{}",
            expected.id
        );
        assert_eq!(
            resolved(expected.alias, expected.game),
            expected.resolved_complevel,
            "{}",
            expected.id
        );
        assert_eq!(recipe.compatibility.engine.range, "=0.30.1");
        assert_eq!(
            recipe.compatibility.engine.status,
            VerificationStatus::Inspected
        );
        assert_eq!(recipe.verification.status, VerificationStatus::Inspected);
        assert!(!recipe.verification.inspected.is_empty());
        assert!(!recipe.verification.limitations.is_empty());
        assert_eq!(
            recipe.compatibility.runtime.pistol_start, expected.pistol_start,
            "{}",
            expected.id
        );
        let date = recipe
            .original_release
            .unwrap_or_else(|| panic!("{} has a release date", expected.id));
        assert_eq!(
            (date.year, date.month, date.day),
            (
                expected.release_date.0,
                Some(expected.release_date.1),
                Some(expected.release_date.2)
            ),
            "{}",
            expected.id
        );
    }
}

/// R2: main is the only component and loads exactly one WAD. Embedded
/// DEHACKED is never a separate loaded member.
#[test]
fn assigned_recipes_load_one_main_wad_in_order() {
    let catalog = Catalog::embedded();
    for id in ASSIGNED {
        let recipe = recipe(&catalog, id);
        assert_eq!(recipe.components.len(), 1, "{id}");
        let main = &recipe.components[0];
        assert_eq!(main.id, "main");
        assert!(!main.optional && main.default, "{id} main is required");
        assert_eq!(main.position, 1, "{id}");
        assert_eq!(main.members.len(), 1, "{id}");
        assert_eq!(main.members[0].package.as_deref(), Some("free"));
        assert_eq!(main.members[0].member.as_deref(), Some("maps"));
        assert_eq!(main.members[0].role, Role::Maps);

        let order = recipe
            .load_order(&[])
            .unwrap_or_else(|error| panic!("{id} default order: {error}"));
        assert_eq!(order.files.len(), 1, "{id}");
        assert_eq!(order.files[0].role, Role::Maps, "{id}");
        assert!(
            order.deh.is_empty(),
            "{id} must not load an external DEHACKED patch twice"
        );
    }
}

/// R3: tags are evidence-backed, and each Cacowards citation names its year.
#[test]
fn assigned_recipes_keep_their_reviewed_tags() {
    let catalog = Catalog::embedded();
    for expected in assigned() {
        let recipe = recipe(&catalog, expected.id);
        let mut tags = recipe.tags.clone();
        tags.sort_unstable();
        assert_eq!(
            tags.iter().map(String::as_str).collect::<Vec<_>>(),
            expected.tags,
            "{}",
            expected.id
        );
        assert!(
            recipe.verification.notes.contains(expected.cacowards_year),
            "{} cites {}",
            expected.id,
            expected.cacowards_year
        );
        for tag in &recipe.tags {
            assert!(
                catalog.tags.get(tag).is_some(),
                "{} uses reviewed vocabulary only",
                expected.id
            );
        }
    }
}

/// R3 product copy stays in plain English. Engine and lump words stay in
/// verification, where players do not read them.
#[test]
fn product_copy_stays_plain_english() {
    let catalog = Catalog::embedded();
    let banned = [
        "dehacked",
        "mapinfo",
        "complevel",
        "umapinfo",
        "lump",
        "boom",
        "vanilla",
        "limit-removing",
        "bex",
        "mbf",
    ];
    for expected in assigned() {
        let recipe = recipe(&catalog, expected.id);
        let mut copy = vec![recipe.description.as_str()];
        copy.extend(
            recipe
                .components
                .iter()
                .map(|component| component.description.as_str()),
        );
        for text in &copy {
            assert!(!text.trim().is_empty(), "{}", expected.id);
            let lower = text.to_ascii_lowercase();
            for term in banned {
                assert!(
                    !lower.contains(term),
                    "{} product copy leaks `{term}`: {text}",
                    expected.id
                );
            }
        }
        let evidence = format!(
            "{} {}",
            recipe.verification.notes,
            recipe.verification.limitations.join(" ")
        )
        .to_ascii_lowercase();
        assert!(
            evidence.contains(expected.evidence_term),
            "{} keeps `{}` in verification",
            expected.id,
            expected.evidence_term
        );
    }
}

/// Spec 091: 1x1 and Congestion 1024 earn `gimmick` from the authors' own
/// design constraints, quoted in verification.
#[test]
fn gimmick_recipes_quote_the_authors_constraint() {
    let catalog = Catalog::embedded();
    let cases = [
        ("1x1", "1 texture and 1 flat"),
        ("congestion-1024", "1024 x 1024"),
    ];
    for (id, phrase) in cases {
        let recipe = recipe(&catalog, id);
        assert!(recipe.tags.iter().any(|tag| tag == "gimmick"), "{id}");
        assert!(
            recipe
                .verification
                .notes
                .to_ascii_lowercase()
                .contains(phrase),
            "{id} quotes `{phrase}`"
        );
    }
}
