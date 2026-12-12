//! Spec 120 worker F: offline identity tests for Pagodia, Deus Vult, Bloodstain,
//! Fractured Worlds, Piña Colada, Firefly and In the Doghouse.
//!
//! Every expected byte count and SHA-256 here came from the archives inspected
//! in `docs/research/reference-120-f.md`. The tests only read the embedded
//! catalog and never touch the network (`AGENTS.md`).

use ddl_core::catalog::{
    Catalog, Complevel, ComplevelAlias, Game, PackageKind, PortFamily, Recipe, Role,
    VerificationStatus,
};

const ASSIGNED: [&str; 7] = [
    "bloodstain",
    "deus-vult",
    "firefly",
    "fractured-worlds",
    "in-the-doghouse",
    "pagodia",
    "pina-colada",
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

/// The seven assigned recipes load from the embedded catalog with no skipped
/// entry and no duplicate id.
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

/// Package and member identities are frozen from the inspected bytes.
#[test]
fn assigned_packages_and_members_keep_their_inspected_bytes() {
    struct Member {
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
        members: &'static [Member],
    }

    let expected = [
        Expected {
            id: "pagodia",
            package_size: 4_654_693,
            package_sha256: "7be3b98cb9f5982a3ecb61e42841b3c46a692dd35dc4a0ea90242f239be4a3e9",
            idgames_path: "levels/doom2/p-r/pagodia.zip",
            urls: [
                "https://www.gamers.org/pub/idgames/levels/doom2/p-r/pagodia.zip",
                "https://mirrors.lug.mtu.edu/idgames/levels/doom2/p-r/pagodia.zip",
                "https://ftp.fu-berlin.de/pc/games/idgames/levels/doom2/p-r/pagodia.zip",
            ],
            members: &[
                Member {
                    id: "maps",
                    path: "pagodia.wad",
                    size: 13_070_465,
                    sha256: "63ab0f44907c6ce40360ad7476c9d15aa7a366d66ff53d6d238a8feacc55907d",
                    keep: false,
                },
                Member {
                    id: "credits",
                    path: "pagodia.txt",
                    size: 2_908,
                    sha256: "7835895c72e412c01aa73bc574285931d6c901d1fcadb5e91850565afa98a8d0",
                    keep: true,
                },
                Member {
                    id: "readme",
                    path: "README.TXT",
                    size: 17_640,
                    sha256: "e947cd6616352c6113bda4027332d80fd4ebec981377d5f1ef8cafc9a7b2236d",
                    keep: true,
                },
            ],
        },
        Expected {
            id: "deus-vult",
            package_size: 6_346_017,
            package_sha256: "754c07bd4193c3ddaa2615e5ec61962b00fe4e18dfbc8d356b3d7c773cce590d",
            idgames_path: "levels/doom2/Ports/d-f/dv.zip",
            urls: [
                "https://www.gamers.org/pub/idgames/levels/doom2/Ports/d-f/dv.zip",
                "https://mirrors.lug.mtu.edu/idgames/levels/doom2/Ports/d-f/dv.zip",
                "https://ftp.fu-berlin.de/pc/games/idgames/levels/doom2/Ports/d-f/dv.zip",
            ],
            members: &[
                Member {
                    id: "maps",
                    path: "DV.wad",
                    size: 15_579_841,
                    sha256: "7590204a40e84051e351700b41b87e01a9ddfadd5541498a0114173b74b97deb",
                    keep: false,
                },
                Member {
                    id: "credits",
                    path: "DV.txt",
                    size: 13_641,
                    sha256: "629f47e4a38529aee943f178c7de2bdcb9f73ea91d2121b09661a5b8c8ec8a10",
                    keep: true,
                },
            ],
        },
        Expected {
            id: "bloodstain",
            package_size: 11_661_669,
            package_sha256: "ba5f3d0fcb34ac23f0a6addccb67a246583fe69f10edc663f7c960724e66de8a",
            idgames_path: "levels/doom2/Ports/megawads/bstain.zip",
            urls: [
                "https://www.gamers.org/pub/idgames/levels/doom2/Ports/megawads/bstain.zip",
                "https://mirrors.lug.mtu.edu/idgames/levels/doom2/Ports/megawads/bstain.zip",
                "https://ftp.fu-berlin.de/pc/games/idgames/levels/doom2/Ports/megawads/bstain.zip",
            ],
            members: &[
                Member {
                    id: "maps",
                    path: "BStain.wad",
                    size: 32_573_881,
                    sha256: "78515ea8a0e95eab3baeeafcc13741bd4953875b192c7df1143196a04e5599a1",
                    keep: false,
                },
                Member {
                    id: "credits",
                    path: "BStain.txt",
                    size: 2_462,
                    sha256: "3b46548914545627e61ad908b87c005e8c8920bdb8c596ea438a9226ecac93db",
                    keep: true,
                },
                Member {
                    id: "manual",
                    path: "BStainfo.txt",
                    size: 35_711,
                    sha256: "35f879ba8cbe3f86a0b0173f3d9d724476fb56be7456dd2b5b8326dfa03aeffa",
                    keep: true,
                },
            ],
        },
        Expected {
            id: "fractured-worlds",
            package_size: 14_298_788,
            package_sha256: "18db2647518c8bac62a29249d320ae4120ccc4ea6055251c9a865037aa1799bc",
            idgames_path: "levels/doom2/Ports/d-f/fw.zip",
            urls: [
                "https://www.gamers.org/pub/idgames/levels/doom2/Ports/d-f/fw.zip",
                "https://mirrors.lug.mtu.edu/idgames/levels/doom2/Ports/d-f/fw.zip",
                "https://ftp.fu-berlin.de/pc/games/idgames/levels/doom2/Ports/d-f/fw.zip",
            ],
            members: &[
                Member {
                    id: "maps",
                    path: "FW.wad",
                    size: 40_185_265,
                    sha256: "d5fbaa34d0bf0f7980806d0e8666349958633419a1d81d5d08a666bf00d58ddf",
                    keep: false,
                },
                Member {
                    id: "credits",
                    path: "FW.txt",
                    size: 4_761,
                    sha256: "dacfd9d61f5b48eb7c4a1ac95d10f47338961c9a14c39eec6c94b41856b32261",
                    keep: true,
                },
                Member {
                    id: "readme",
                    path: "FW_Extra_Info.txt",
                    size: 17_716,
                    sha256: "c32dcd5bc41e2177ca4e5b1cbe28eab28374c6175f1356d3b12fb55333b65245",
                    keep: true,
                },
            ],
        },
        Expected {
            id: "pina-colada",
            package_size: 29_946_482,
            package_sha256: "eb6c53f87bf7c799e92c2ae69f032f8571660632bc633d14f38d5aed281a387a",
            idgames_path: "levels/doom2/Ports/megawads/pinacola.zip",
            urls: [
                "https://www.gamers.org/pub/idgames/levels/doom2/Ports/megawads/pinacola.zip",
                "https://mirrors.lug.mtu.edu/idgames/levels/doom2/Ports/megawads/pinacola.zip",
                "https://ftp.fu-berlin.de/pc/games/idgames/levels/doom2/Ports/megawads/pinacola.zip",
            ],
            members: &[
                Member {
                    id: "maps",
                    path: "pinacola.wad",
                    size: 94_669_498,
                    sha256: "3d2cc918c17b69b07115c18bdb7f162de5dfce68839f0282524c5f0e10638830",
                    keep: false,
                },
                Member {
                    id: "credits",
                    path: "pinacola.txt",
                    size: 3_015,
                    sha256: "c46b6e6312ea97c039e67ee8cdd4866a08e0a2a9e8253d663cc0a975d42ea65f",
                    keep: true,
                },
            ],
        },
        Expected {
            id: "firefly",
            package_size: 10_690_116,
            package_sha256: "b8061bb552461f97afe9078d658707007c85bce55daccfdbb994b75140aabf3e",
            idgames_path: "levels/doom2/Ports/d-f/firefly.zip",
            urls: [
                "https://www.gamers.org/pub/idgames/levels/doom2/Ports/d-f/firefly.zip",
                "https://mirrors.lug.mtu.edu/idgames/levels/doom2/Ports/d-f/firefly.zip",
                "https://ftp.fu-berlin.de/pc/games/idgames/levels/doom2/Ports/d-f/firefly.zip",
            ],
            members: &[
                Member {
                    id: "maps",
                    path: "firefly.wad",
                    size: 30_713_252,
                    sha256: "57d8a6ce730f08468bec63c6292aab43e9e614ed20f717a88bab26ca2c5bec00",
                    keep: false,
                },
                Member {
                    id: "credits",
                    path: "firefly.txt",
                    size: 3_381,
                    sha256: "e86970b7710cd10c410e39a159d5bfb524bb138fc1254f61bf1cee665ee09c37",
                    keep: true,
                },
                Member {
                    id: "readme",
                    path: "firefly_credits.txt",
                    size: 12_239,
                    sha256: "dfbad4ac9bf42bf0814e0859fc8212e54616aec9a1f05ed226fcfe56a5faf6b0",
                    keep: true,
                },
            ],
        },
        Expected {
            id: "in-the-doghouse",
            package_size: 22_511_684,
            package_sha256: "58b478652f4275bb9ee87d05e2b0755a0a41f099782b04ee961292a6cb297ca8",
            idgames_path: "levels/doom2/Ports/megawads/doghouse.zip",
            urls: [
                "https://www.gamers.org/pub/idgames/levels/doom2/Ports/megawads/doghouse.zip",
                "https://mirrors.lug.mtu.edu/idgames/levels/doom2/Ports/megawads/doghouse.zip",
                "https://ftp.fu-berlin.de/pc/games/idgames/levels/doom2/Ports/megawads/doghouse.zip",
            ],
            members: &[
                Member {
                    id: "maps",
                    path: "doghouse.wad",
                    size: 53_559_313,
                    sha256: "a928aab84574c84ad781fc34178ebe86ef2b30efc94fa1e42294e5f35e3b9f2f",
                    keep: false,
                },
                Member {
                    id: "credits",
                    path: "doghouse.txt",
                    size: 4_018,
                    sha256: "1c34883e2b08bf8e9e55687558186d3457f59f361ce9073b30509d2b3928098f",
                    keep: true,
                },
                Member {
                    id: "readme",
                    path: "Info.txt",
                    size: 21_991,
                    sha256: "d1a2577321aef05cd4f674f71a74db464f93830be79b400eddedf29da78879ce",
                    keep: true,
                },
            ],
        },
    ];

    let catalog = Catalog::embedded();
    for expected in expected {
        let recipe = recipe(&catalog, expected.id);
        assert_eq!(recipe.packages.len(), 1, "{}", expected.id);
        let package = &recipe.packages[0];
        assert_eq!(package.id, "free", "{}", expected.id);
        assert_eq!(package.kind, PackageKind::Zip, "{}", expected.id);
        assert_eq!(package.size, expected.package_size, "{}", expected.id);
        assert_eq!(package.sha256, expected.package_sha256, "{}", expected.id);
        assert_eq!(
            package.idgames_path.as_deref(),
            Some(expected.idgames_path),
            "{}",
            expected.id
        );
        assert_eq!(package.urls, expected.urls, "{}", expected.id);
        assert_eq!(
            package.members.len(),
            expected.members.len(),
            "{}",
            expected.id
        );
        for (member, want) in package.members.iter().zip(expected.members.iter()) {
            assert_eq!(member.id, want.id, "{}", expected.id);
            assert_eq!(member.path, want.path, "{}", expected.id);
            assert_eq!(member.size, want.size, "{}", expected.id);
            assert_eq!(member.sha256, want.sha256, "{}", expected.id);
            assert_eq!(member.keep, want.keep, "{}", expected.id);
        }
        assert!(
            package
                .members
                .iter()
                .all(|member| !member.path.to_ascii_lowercase().ends_with(".deh")),
            "{} loads DEHACKED only from the WAD's embedded lump",
            expected.id
        );
    }
}

/// Base game and complevel come from the release text and lumps, not the
/// /idgames directory. Every title here is Doom II.
#[test]
fn assigned_recipes_pin_base_game_and_complevel() {
    let catalog = Catalog::embedded();
    let cases = [
        ("pagodia", PortFamily::Vanilla, ComplevelAlias::Vanilla, 2),
        (
            "deus-vult",
            PortFamily::LimitRemoving,
            ComplevelAlias::Vanilla,
            2,
        ),
        (
            "bloodstain",
            PortFamily::LimitRemoving,
            ComplevelAlias::Vanilla,
            2,
        ),
        (
            "fractured-worlds",
            PortFamily::Boom,
            ComplevelAlias::Boom,
            9,
        ),
        ("pina-colada", PortFamily::Boom, ComplevelAlias::Boom, 9),
        ("firefly", PortFamily::Mbf21, ComplevelAlias::Mbf21, 21),
        ("in-the-doghouse", PortFamily::Boom, ComplevelAlias::Boom, 9),
    ];

    for (id, family, alias, resolved_complevel) in cases {
        let recipe = recipe(&catalog, id);
        assert_eq!(recipe.base_game.game, Game::Doom2, "{id} base game");
        assert!(
            recipe.base_game.variants.is_empty(),
            "{id} targets any Doom II variant"
        );
        assert_eq!(recipe.compatibility.family, family, "{id} port family");
        assert_eq!(
            recipe.compatibility.complevel,
            Complevel::Alias(alias),
            "{id} names the correct DSDA-Doom alias"
        );
        assert_eq!(
            resolved(alias, Game::Doom2),
            resolved_complevel,
            "{id} resolves the alias on Doom II"
        );
        assert_eq!(
            recipe.compatibility.engine.range, "=0.30.1",
            "{id} pins the inspected engine"
        );
        assert_eq!(
            recipe.compatibility.engine.status,
            VerificationStatus::Inspected,
            "{id} does not overclaim engine support"
        );
        assert_eq!(recipe.verification.status, VerificationStatus::Inspected);
        assert!(!recipe.verification.inspected.is_empty(), "{id}");
        assert!(!recipe.verification.limitations.is_empty(), "{id}");
    }
}

/// Main is the only component and loads exactly one WAD, in order.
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
        assert_eq!(order.files[0].package.as_deref(), Some("free"), "{id}");
        assert_eq!(order.files[0].member.as_deref(), Some("maps"), "{id}");
        assert!(
            order.deh.is_empty(),
            "{id} must not load an external DEHACKED patch twice"
        );
    }
}

/// Tags are evidence-backed, and each Cacoward cites its year page.
#[test]
fn assigned_recipes_keep_their_reviewed_tags() {
    let catalog = Catalog::embedded();
    let cases: [(&str, &[&str], &str); 7] = [
        (
            "pagodia",
            &["cacowards", "community-projects", "episode"],
            "cacowards/2022",
        ),
        (
            "deus-vult",
            &["cacowards", "challenging", "classics", "episode"],
            "cacowards/2004",
        ),
        (
            "bloodstain",
            &["cacowards", "classics", "megawad"],
            "cacowards/2016",
        ),
        (
            "fractured-worlds",
            &["cacowards", "classics", "episode"],
            "cacowards/2021",
        ),
        (
            "pina-colada",
            &["cacowards", "community-projects", "gimmick"],
            "cacowards/2023",
        ),
        (
            "firefly",
            &["cacowards", "challenging", "episode"],
            "cacowards/2024",
        ),
        (
            "in-the-doghouse",
            &["cacowards", "challenging"],
            "cacowards/2025",
        ),
    ];

    for (id, expected, year) in cases {
        let recipe = recipe(&catalog, id);
        let mut tags = recipe.tags.clone();
        tags.sort_unstable();
        assert_eq!(
            tags.iter().map(String::as_str).collect::<Vec<_>>(),
            expected,
            "{id} tags"
        );
        assert!(
            recipe.verification.notes.contains(year),
            "{id} cites its Cacowards page ({year})"
        );
        for tag in &recipe.tags {
            assert!(
                catalog.tags.get(tag).is_some(),
                "{id} uses reviewed vocabulary only"
            );
        }
    }
}

/// Root and component descriptions stay plain English.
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
    ];

    for id in ASSIGNED {
        let recipe = recipe(&catalog, id);
        let mut copy = vec![recipe.description.as_str()];
        copy.extend(recipe.components.iter().map(|c| c.description.as_str()));
        for text in &copy {
            assert!(!text.trim().is_empty(), "{id} copy is not empty");
            let lower = text.to_ascii_lowercase();
            for term in banned {
                assert!(
                    !lower.contains(term),
                    "{id} product copy leaks `{term}`: {text}"
                );
            }
        }
    }
}

/// Ending rooms that a player cannot finish as a map are left out of progress.
/// Playable exits and credits fights stay in.
#[test]
fn progress_excludes_only_unfinishable_ending_rooms() {
    let catalog = Catalog::embedded();
    let excluded: [(&str, &[&str]); 2] = [("pagodia", &["MAP10"]), ("in-the-doghouse", &["MAP25"])];
    for (id, maps) in excluded {
        let progress = recipe(&catalog, id)
            .progress
            .as_ref()
            .unwrap_or_else(|| panic!("{id} excludes an ending room"));
        assert_eq!(progress.exclude_maps, maps, "{id}");
    }
    for id in ASSIGNED {
        if id == "pagodia" || id == "in-the-doghouse" {
            continue;
        }
        assert!(
            recipe(&catalog, id).progress.is_none(),
            "{id} counts every detected map"
        );
    }
}

/// Firefly is the only assigned set whose author requires pistol starts.
#[test]
fn firefly_suggests_pistol_starts() {
    let catalog = Catalog::embedded();
    assert_eq!(
        recipe(&catalog, "firefly")
            .compatibility
            .runtime
            .pistol_start,
        Some(true)
    );
    for id in ASSIGNED.iter().filter(|id| **id != "firefly") {
        assert_eq!(
            recipe(&catalog, id).compatibility.runtime.pistol_start,
            None,
            "{id} has no author-stated pistol-start default"
        );
    }
}

/// Piña Colada is the only assigned set with a downloaded in-game screenshot.
#[test]
fn only_pina_colada_bundles_screenshots() {
    let catalog = Catalog::embedded();
    let pina = recipe(&catalog, "pina-colada");
    assert_eq!(pina.screenshots.len(), 2);
    assert_eq!(pina.screenshots[0].asset, "pina-colada/01.jpg");
    assert_eq!(pina.screenshots[1].asset, "pina-colada/02.jpg");
    assert!(
        pina.screenshots
            .iter()
            .all(|shot| shot.credit == "Piña Colada team")
    );
    for id in ASSIGNED.iter().filter(|id| **id != "pina-colada") {
        assert!(
            recipe(&catalog, id).screenshots.is_empty(),
            "{id} has no obtainable screenshot"
        );
    }
}

/// The gimmick tag rests on the author's three stated design requirements.
#[test]
fn pina_colada_documents_its_gimmick() {
    let catalog = Catalog::embedded();
    let pina = recipe(&catalog, "pina-colada");
    let evidence = pina.verification.notes.to_ascii_lowercase();
    for expected in ["75 monsters", "death exit", "short, dense"] {
        assert!(
            evidence.contains(expected),
            "verification keeps the author's `{expected}` requirement"
        );
    }
}
